//! Parser YAML 1.2 unificado sobre `saphyr-parser`, con preservación de orden de claves,
//! soporte nativo del tag `!blank` y registro de ubicaciones `línea:columna`.

use std::collections::{BTreeMap, HashMap};

use saphyr_parser::{Event, Parser, ScalarStyle, Span, Tag};
use serde_json::{Map, Number, Value};

use crate::{marcar_json, normalizar_blancos, Bloque, ErrorDiagrama};

/// Límite de expansiones de aliases (`*anchor`) por documento para evitar bombas YAML.
const MAX_EXPANSIONES_ALIAS: usize = 10_000;

/// Ubicación 1-indexada (línea y columna) en el texto YAML/JSON fuente.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ubicacion {
    /// Número de línea empezando en 1.
    pub linea: usize,
    /// Número de columna (en caracteres) empezando en 1.
    pub columna: usize,
}

impl Ubicacion {
    pub const fn new(linea: usize, columna: usize) -> Self {
        Self { linea, columna }
    }

    fn desde_span(sp: Span) -> Self {
        Self {
            linea: sp.start.line(),
            columna: sp.start.col() + 1,
        }
    }
}

/// Bloque YAML/JSON ya normalizado junto con las ubicaciones de sus campos en el texto fuente.
#[derive(Debug, Clone)]
pub struct BloqueConSpan {
    pub bloque: Bloque,
    /// Ubicación del inicio del bloque en el texto fuente.
    pub ubicacion: Ubicacion,
    /// Mapa de ruta de campo (p. ej. `"type"`, `"values"`, `"nodes[0].id"`) a su ubicación.
    pub spans: BTreeMap<String, Ubicacion>,
}

impl BloqueConSpan {
    /// Busca la ubicación de una ruta exacta (p. ej. `"theme.colors.accent"` o `"values"`).
    pub fn ubicacion_de(&self, ruta: &str) -> Option<Ubicacion> {
        self.spans.get(ruta).copied()
    }

    /// Adjunta a `err` la ubicación `línea:columna` del campo referenciado en su mensaje,
    /// o la ubicación del bloque si el error no corresponde a una clave presente.
    pub fn ubicar_error(&self, err: ErrorDiagrama) -> ErrorDiagrama {
        if err.ubicacion().is_some() {
            return err;
        }
        let msg = &err.0;
        for cand in extraer_claves_candidatas(msg) {
            if let Some(&u) = self.spans.get(cand) {
                return err.con_ubicacion(u);
            }
            let sufijo = format!(".{cand}");
            if let Some((_, &u)) = self.spans.iter().find(|(k, _)| k.ends_with(&sufijo)) {
                return err.con_ubicacion(u);
            }
        }
        if msg.contains("tipo desconocido") || msg.contains("tiene que tener 'type'") {
            if let Some(&u) = self.spans.get("type") {
                return err.con_ubicacion(u);
            }
        }
        if msg.contains("theme ") || msg.starts_with("theme") {
            if let Some(&u) = self.spans.get("theme") {
                return err.con_ubicacion(u);
            }
        }
        if msg.starts_with("page:") {
            if let Some(&u) = self.spans.get("page") {
                return err.con_ubicacion(u);
            }
        }
        err.con_ubicacion(self.ubicacion)
    }
}

/// Extrae posibles nombres de clave citados entre `'...'` o `` `...` `` dentro de un mensaje.
fn extraer_claves_candidatas(msg: &str) -> Vec<&str> {
    let mut salida = Vec::new();
    for delim in ['\'', '`'] {
        let mut resto = msg;
        while let Some(i) = resto.find(delim) {
            let despues = &resto[i + 1..];
            if let Some(j) = despues.find(delim) {
                let token = &despues[..j];
                if !token.is_empty()
                    && token.len() <= 64
                    && token.chars().all(|c| {
                        c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '[' | ']')
                    })
                {
                    salida.push(token);
                }
                resto = &despues[j + 1..];
            } else {
                break;
            }
        }
    }
    salida
}

#[derive(Debug, Clone)]
enum ValorYaml {
    Null,
    Bool(bool),
    Int(i64),
    Uint(u64),
    Float(f64),
    Str(String),
    Seq(Vec<NodoYaml>),
    Map(Vec<(NodoYaml, NodoYaml)>),
    Blank(Box<NodoYaml>),
}

#[derive(Debug, Clone)]
struct NodoYaml {
    valor: ValorYaml,
    ubicacion: Ubicacion,
    /// Indica si vino de un escalar plain (usado para reconocer merge key `<<`).
    es_plain: bool,
}

impl NodoYaml {
    fn clave_como_string(&self) -> String {
        match &self.valor {
            ValorYaml::Str(s) => s.clone(),
            ValorYaml::Null => "null".to_string(),
            ValorYaml::Bool(b) => b.to_string(),
            ValorYaml::Int(i) => i.to_string(),
            ValorYaml::Uint(u) => u.to_string(),
            ValorYaml::Float(f) => {
                if f.is_finite() {
                    f.to_string()
                } else {
                    "null".to_string()
                }
            }
            ValorYaml::Blank(inner) => inner.clave_como_string(),
            ValorYaml::Seq(_) | ValorYaml::Map(_) => {
                let mut out = String::new();
                escribir_json_ordenado(self, &mut out);
                out
            }
        }
    }
}

struct EstadoParser<'a> {
    eventos: std::iter::Peekable<Parser<'a, saphyr_parser::StrInput<'a>>>,
    anclas: HashMap<usize, NodoYaml>,
    expansiones: usize,
}

impl<'a> EstadoParser<'a> {
    fn nuevo(texto: &'a str) -> Self {
        Self {
            eventos: Parser::new_from_str(texto).peekable(),
            anclas: HashMap::new(),
            expansiones: 0,
        }
    }

    fn siguiente(&mut self) -> Result<Option<(Event<'a>, Span)>, ErrorDiagrama> {
        self.eventos.next().transpose().map_err(|e| {
            let m = e.marker();
            ErrorDiagrama::new(format!("el bloque no es YAML/JSON válido: {}", e.info()))
                .con_ubicacion(Ubicacion::new(m.line(), m.col() + 1))
        })
    }

    fn parsear_documento(&mut self) -> Result<NodoYaml, ErrorDiagrama> {
        let mut raiz: Option<NodoYaml> = None;
        loop {
            match self.siguiente()? {
                None | Some((Event::StreamEnd, _)) => break,
                Some((Event::StreamStart, _)) | Some((Event::DocumentEnd, _)) => {}
                Some((Event::DocumentStart(_), sp_doc)) => {
                    if raiz.is_some() {
                        return Err(ErrorDiagrama::new(
                            "el bloque no es YAML/JSON válido: múltiples documentos YAML no soportados",
                        )
                        .con_ubicacion(Ubicacion::desde_span(sp_doc)));
                    }
                    match self.siguiente()? {
                        None | Some((Event::DocumentEnd, _)) | Some((Event::StreamEnd, _)) => {
                            raiz = Some(NodoYaml {
                                valor: ValorYaml::Null,
                                ubicacion: Ubicacion::desde_span(sp_doc),
                                es_plain: true,
                            });
                        }
                        Some((ev, sp)) => {
                            raiz = Some(self.parsear_nodo(ev, sp)?);
                        }
                    }
                }
                Some((ev, sp)) => {
                    if raiz.is_some() {
                        return Err(ErrorDiagrama::new(
                            "el bloque no es YAML/JSON válido: contenido extra fuera del documento",
                        )
                        .con_ubicacion(Ubicacion::desde_span(sp)));
                    }
                    raiz = Some(self.parsear_nodo(ev, sp)?);
                }
            }
        }
        Ok(raiz.unwrap_or(NodoYaml {
            valor: ValorYaml::Null,
            ubicacion: Ubicacion::new(1, 1),
            es_plain: true,
        }))
    }

    fn parsear_nodo(&mut self, ev: Event<'a>, sp: Span) -> Result<NodoYaml, ErrorDiagrama> {
        let ubicacion = Ubicacion::desde_span(sp);
        match ev {
            Event::Scalar(texto, estilo, ancla, tag) => {
                let es_blank = tag_es_blank(tag.as_deref());
                let valor = resolver_escalar(
                    &texto,
                    estilo,
                    if es_blank { None } else { tag.as_deref() },
                    ubicacion,
                )?;
                let mut nodo = NodoYaml {
                    valor,
                    ubicacion,
                    es_plain: estilo == ScalarStyle::Plain && tag.is_none(),
                };
                if es_blank {
                    nodo = NodoYaml {
                        valor: ValorYaml::Blank(Box::new(nodo)),
                        ubicacion,
                        es_plain: false,
                    };
                }
                if ancla != 0 {
                    self.anclas.insert(ancla, nodo.clone());
                }
                Ok(nodo)
            }
            Event::SequenceStart(ancla, tag) => {
                let es_blank = tag_es_blank(tag.as_deref());
                let mut items = Vec::new();
                loop {
                    match self.siguiente()? {
                        Some((Event::SequenceEnd, _)) => break,
                        Some((e, s)) => items.push(self.parsear_nodo(e, s)?),
                        None => {
                            return Err(ErrorDiagrama::new(
                                "el bloque no es YAML/JSON válido: lista sin cerrar",
                            )
                            .con_ubicacion(ubicacion));
                        }
                    }
                }
                let mut nodo = NodoYaml {
                    valor: ValorYaml::Seq(items),
                    ubicacion,
                    es_plain: false,
                };
                if es_blank {
                    nodo = NodoYaml {
                        valor: ValorYaml::Blank(Box::new(nodo)),
                        ubicacion,
                        es_plain: false,
                    };
                }
                if ancla != 0 {
                    self.anclas.insert(ancla, nodo.clone());
                }
                Ok(nodo)
            }
            Event::MappingStart(ancla, tag) => {
                let es_blank = tag_es_blank(tag.as_deref());
                let mut pares: Vec<(NodoYaml, NodoYaml)> = Vec::new();
                let mut merges: Vec<NodoYaml> = Vec::new();
                loop {
                    match self.siguiente()? {
                        Some((Event::MappingEnd, _)) => break,
                        Some((ek, sk)) => {
                            let clave = self.parsear_nodo(ek, sk)?;
                            let (ev_v, sv) = self.siguiente()?.ok_or_else(|| {
                                ErrorDiagrama::new(
                                    "el bloque no es YAML/JSON válido: diccionario incompleto",
                                )
                                .con_ubicacion(clave.ubicacion)
                            })?;
                            let val = self.parsear_nodo(ev_v, sv)?;
                            if clave.es_plain
                                && matches!(&clave.valor, ValorYaml::Str(s) if s == "<<")
                            {
                                merges.push(val);
                            } else {
                                pares.push((clave, val));
                            }
                        }
                        None => {
                            return Err(ErrorDiagrama::new(
                                "el bloque no es YAML/JSON válido: diccionario sin cerrar",
                            )
                            .con_ubicacion(ubicacion));
                        }
                    }
                }
                if !merges.is_empty() {
                    aplicar_merges(&mut pares, merges);
                }
                let mut nodo = NodoYaml {
                    valor: ValorYaml::Map(pares),
                    ubicacion,
                    es_plain: false,
                };
                if es_blank {
                    nodo = NodoYaml {
                        valor: ValorYaml::Blank(Box::new(nodo)),
                        ubicacion,
                        es_plain: false,
                    };
                }
                if ancla != 0 {
                    self.anclas.insert(ancla, nodo.clone());
                }
                Ok(nodo)
            }
            Event::Alias(id) => {
                self.expansiones += 1;
                if self.expansiones > MAX_EXPANSIONES_ALIAS {
                    return Err(ErrorDiagrama::new(
                        "el bloque no es YAML/JSON válido: demasiadas expansiones de alias",
                    )
                    .con_ubicacion(ubicacion));
                }
                let mut clon = self.anclas.get(&id).cloned().ok_or_else(|| {
                    ErrorDiagrama::new("el bloque no es YAML/JSON válido: alias desconocido")
                        .con_ubicacion(ubicacion)
                })?;
                clon.ubicacion = ubicacion;
                Ok(clon)
            }
            _ => Ok(NodoYaml {
                valor: ValorYaml::Null,
                ubicacion,
                es_plain: false,
            }),
        }
    }
}

fn tag_es_blank(tag: Option<&Tag>) -> bool {
    matches!(tag, Some(t) if t.handle == "!" && t.suffix == "blank")
}

fn aplicar_merges(pares: &mut Vec<(NodoYaml, NodoYaml)>, merges: Vec<NodoYaml>) {
    let mut presentes: Vec<String> = pares.iter().map(|(k, _)| k.clave_como_string()).collect();
    let mut agregar_mapa = |mapa: Vec<(NodoYaml, NodoYaml)>| {
        for (k, v) in mapa {
            let nombre = k.clave_como_string();
            if !presentes.contains(&nombre) {
                presentes.push(nombre);
                pares.push((k, v));
            }
        }
    };
    for m in merges {
        match m.valor {
            ValorYaml::Map(mapa) => agregar_mapa(mapa),
            ValorYaml::Seq(lista) => {
                for elem in lista {
                    if let ValorYaml::Map(mapa) = elem.valor {
                        agregar_mapa(mapa);
                    }
                }
            }
            _ => {}
        }
    }
}

fn resolver_escalar(
    s: &str,
    estilo: ScalarStyle,
    tag: Option<&Tag>,
    ubicacion: Ubicacion,
) -> Result<ValorYaml, ErrorDiagrama> {
    if let Some(t) = tag {
        if t.is_yaml_core_schema() {
            return match t.suffix.as_str() {
                "str" => Ok(ValorYaml::Str(s.to_string())),
                "null" => Ok(ValorYaml::Null),
                "bool" => parse_bool_12(s).map(ValorYaml::Bool).ok_or_else(|| {
                    ErrorDiagrama::new(format!("booleano YAML inválido: {s:?}"))
                        .con_ubicacion(ubicacion)
                }),
                "int" => parse_int_12(s).ok_or_else(|| {
                    ErrorDiagrama::new(format!("entero YAML inválido: {s:?}"))
                        .con_ubicacion(ubicacion)
                }),
                "float" => parse_float_12(s).map(ValorYaml::Float).ok_or_else(|| {
                    ErrorDiagrama::new(format!("flotante YAML inválido: {s:?}"))
                        .con_ubicacion(ubicacion)
                }),
                _ => Ok(ValorYaml::Str(s.to_string())),
            };
        }
    }
    if estilo != ScalarStyle::Plain {
        return Ok(ValorYaml::Str(s.to_string()));
    }
    Ok(resolver_plain_12(s))
}

/// Resuelve un escalar plain según YAML 1.2 Core Schema.
fn resolver_plain_12(s: &str) -> ValorYaml {
    if matches!(s, "" | "~" | "null" | "Null" | "NULL") {
        return ValorYaml::Null;
    }
    if let Some(b) = parse_bool_12(s) {
        return ValorYaml::Bool(b);
    }
    if let Some(n) = parse_int_12(s) {
        return n;
    }
    if let Some(f) = parse_float_12(s) {
        return ValorYaml::Float(f);
    }
    ValorYaml::Str(s.to_string())
}

fn parse_bool_12(s: &str) -> Option<bool> {
    match s {
        "true" | "True" | "TRUE" => Some(true),
        "false" | "False" | "FALSE" => Some(false),
        _ => None,
    }
}

fn parse_int_12(s: &str) -> Option<ValorYaml> {
    if let Some(hex) = s.strip_prefix("0x") {
        if !hex.is_empty() && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return i64::from_str_radix(hex, 16)
                .map(ValorYaml::Int)
                .or_else(|_| u64::from_str_radix(hex, 16).map(ValorYaml::Uint))
                .ok();
        }
        return None;
    }
    if let Some(oct) = s.strip_prefix("0o") {
        if !oct.is_empty() && oct.bytes().all(|b| matches!(b, b'0'..=b'7')) {
            return i64::from_str_radix(oct, 8)
                .map(ValorYaml::Int)
                .or_else(|_| u64::from_str_radix(oct, 8).map(ValorYaml::Uint))
                .ok();
        }
        return None;
    }
    let bytes = s.as_bytes();
    if bytes.is_empty() {
        return None;
    }
    let (neg, digitos) = match bytes[0] {
        b'-' => (true, &s[1..]),
        b'+' => (false, &s[1..]),
        _ => (false, s),
    };
    if digitos.is_empty() || !digitos.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if let Ok(i) = s.parse::<i64>() {
        return Some(ValorYaml::Int(i));
    }
    if !neg {
        if let Ok(u) = digitos.parse::<u64>() {
            return Some(ValorYaml::Uint(u));
        }
    }
    s.parse::<f64>().ok().map(ValorYaml::Float)
}

fn parse_float_12(s: &str) -> Option<f64> {
    match s {
        ".inf" | ".Inf" | ".INF" | "+.inf" | "+.Inf" | "+.INF" => return Some(f64::INFINITY),
        "-.inf" | "-.Inf" | "-.INF" => return Some(f64::NEG_INFINITY),
        ".nan" | ".NaN" | ".NAN" => return Some(f64::NAN),
        _ => {}
    }
    let bytes = s.as_bytes();
    if bytes.is_empty() {
        return None;
    }
    let mut i = usize::from(bytes[0] == b'+' || bytes[0] == b'-');
    let mut digitos_antes = 0usize;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        digitos_antes += 1;
        i += 1;
    }
    let mut tiene_punto = false;
    let mut digitos_despues = 0usize;
    if i < bytes.len() && bytes[i] == b'.' {
        tiene_punto = true;
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            digitos_despues += 1;
            i += 1;
        }
    }
    if digitos_antes == 0 && digitos_despues == 0 {
        return None;
    }
    let mut tiene_exp = false;
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        tiene_exp = true;
        i += 1;
        if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
            i += 1;
        }
        let inicio_exp = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i == inicio_exp {
            return None;
        }
    }
    if i != bytes.len() || (!tiene_punto && !tiene_exp) {
        return None;
    }
    s.parse::<f64>().ok()
}

/// Parsea un escalar plain YAML 1.2 como `Value` (solo número o booleano; si no, `String`).
/// Usado por `plano` y `normalizar_blancos` para `!blank 34` / `34.blank`.
pub(crate) fn parsear_escalar_blanco(adentro: &str) -> Value {
    match resolver_plain_12(adentro.trim()) {
        ValorYaml::Bool(b) => Value::Bool(b),
        ValorYaml::Int(i) => Value::Number(i.into()),
        ValorYaml::Uint(u) => Value::Number(u.into()),
        ValorYaml::Float(f) => Number::from_f64(f)
            .map(Value::Number)
            .unwrap_or_else(|| Value::String(adentro.to_string())),
        _ => Value::String(adentro.to_string()),
    }
}

fn nodo_a_json(
    nodo: &NodoYaml,
    ruta: &str,
    spans: Option<&mut BTreeMap<String, Ubicacion>>,
) -> Value {
    match &nodo.valor {
        ValorYaml::Null => Value::Null,
        ValorYaml::Bool(b) => Value::Bool(*b),
        ValorYaml::Int(i) => Value::Number((*i).into()),
        ValorYaml::Uint(u) => Value::Number((*u).into()),
        ValorYaml::Float(f) => Number::from_f64(*f).map_or(Value::Null, Value::Number),
        ValorYaml::Str(s) => Value::String(s.clone()),
        ValorYaml::Blank(inner) => {
            let v = nodo_a_json(inner, ruta, spans);
            marcar_json(&v)
        }
        ValorYaml::Seq(items) => {
            let mut arr = Vec::with_capacity(items.len());
            match spans {
                Some(mapa) => {
                    for (i, item) in items.iter().enumerate() {
                        let sub = if ruta.is_empty() {
                            format!("[{i}]")
                        } else {
                            format!("{ruta}[{i}]")
                        };
                        mapa.entry(sub.clone()).or_insert(item.ubicacion);
                        arr.push(nodo_a_json(item, &sub, Some(mapa)));
                    }
                }
                None => {
                    for item in items {
                        arr.push(nodo_a_json(item, "", None));
                    }
                }
            }
            Value::Array(arr)
        }
        ValorYaml::Map(pares) => {
            let mut obj = Map::new();
            match spans {
                Some(mapa) => {
                    for (k, v) in pares {
                        let clave = k.clave_como_string();
                        let sub = if ruta.is_empty() {
                            clave.clone()
                        } else {
                            format!("{ruta}.{clave}")
                        };
                        mapa.insert(sub.clone(), k.ubicacion);
                        obj.insert(clave, nodo_a_json(v, &sub, Some(mapa)));
                    }
                }
                None => {
                    for (k, v) in pares {
                        let clave = k.clave_como_string();
                        obj.insert(clave, nodo_a_json(v, "", None));
                    }
                }
            }
            Value::Object(obj)
        }
    }
}

/// Parsea YAML o JSON como un único `serde_json::Value` (sin normalizar blancos).
pub fn parsear_yaml_a_json(texto: &str) -> Result<Value, ErrorDiagrama> {
    let texto = texto.strip_prefix('\u{feff}').unwrap_or(texto);
    let nodo = EstadoParser::nuevo(texto).parsear_documento()?;
    Ok(nodo_a_json(&nodo, "", None))
}

/// Parsea YAML o JSON como un [`crate::DocumentoFuente`] preservando `defaults`, `defs`,
/// `imports` y los `spans` de cada bloque sin expandir todavía.
pub fn leer_documento_con_span(texto: &str) -> Result<crate::DocumentoFuente, ErrorDiagrama> {
    let texto = texto.strip_prefix('\u{feff}').unwrap_or(texto);
    let raiz = EstadoParser::nuevo(texto).parsear_documento()?;

    let mut defaults: Option<Bloque> = None;
    let mut defs = Map::new();
    let mut imports: Vec<String> = Vec::new();
    let mut tiene_contexto_raiz = false;
    let mut align: Option<crate::Alineacion> = None;

    let nodos_bloque: Vec<NodoYaml> = match raiz.valor {
        ValorYaml::Map(ref pares) => {
            let tiene_type = pares.iter().any(|(k, _)| k.clave_como_string() == "type");
            let tiene_blocks = pares.iter().any(|(k, _)| k.clave_como_string() == "blocks");
            let tiene_meta = pares.iter().any(|(k, _)| {
                matches!(
                    k.clave_como_string().as_str(),
                    "defaults" | "defs" | "imports"
                )
            });
            if !tiene_type && (tiene_blocks || tiene_meta) {
                let mut bloques_nodo: Option<Vec<NodoYaml>> = None;
                for (k, v) in pares {
                    match k.clave_como_string().as_str() {
                        "align" => {
                            let val = nodo_a_json(v, "", None);
                            match val {
                                Value::String(s) => {
                                    align = Some(
                                        crate::Alineacion::desde_str(&s)
                                            .map_err(|e| e.con_ubicacion(k.ubicacion))?,
                                    );
                                }
                                Value::Null => {}
                                _ => {
                                    return Err(ErrorDiagrama::new(
                                        "'align' debe ser texto (left, center o right)",
                                    )
                                    .con_ubicacion(k.ubicacion));
                                }
                            }
                        }
                        "defaults" => {
                            tiene_contexto_raiz = true;
                            let val = normalizar_blancos(nodo_a_json(v, "", None));
                            match val {
                                Value::Object(m) => defaults = Some(m),
                                Value::Null => {}
                                _ => {
                                    return Err(ErrorDiagrama::new(
                                        "'defaults' tiene que ser un objeto",
                                    )
                                    .con_ubicacion(k.ubicacion));
                                }
                            }
                        }
                        "defs" => {
                            tiene_contexto_raiz = true;
                            let val = normalizar_blancos(nodo_a_json(v, "", None));
                            match val {
                                Value::Object(m) => defs = m,
                                Value::Null => {}
                                _ => {
                                    return Err(ErrorDiagrama::new(
                                        "'defs' tiene que ser un objeto",
                                    )
                                    .con_ubicacion(k.ubicacion));
                                }
                            }
                        }
                        "imports" => {
                            tiene_contexto_raiz = true;
                            let val = nodo_a_json(v, "", None);
                            match val {
                                Value::Array(arr) => {
                                    for item in arr {
                                        let Some(s) = item.as_str() else {
                                            return Err(ErrorDiagrama::new(
                                                "'imports' tiene que ser una lista de rutas",
                                            )
                                            .con_ubicacion(k.ubicacion));
                                        };
                                        imports.push(s.to_string());
                                    }
                                }
                                Value::String(s) => imports.push(s),
                                Value::Null => {}
                                _ => {
                                    return Err(ErrorDiagrama::new(
                                        "'imports' tiene que ser una lista de rutas",
                                    )
                                    .con_ubicacion(k.ubicacion));
                                }
                            }
                        }
                        "blocks" => {
                            bloques_nodo = Some(match &v.valor {
                                ValorYaml::Seq(items) => items.clone(),
                                _ => vec![v.clone()],
                            });
                        }
                        _ => {}
                    }
                }
                bloques_nodo.unwrap_or_else(|| {
                    if tiene_blocks {
                        Vec::new()
                    } else {
                        vec![raiz.clone()]
                    }
                })
            } else {
                vec![raiz]
            }
        }
        ValorYaml::Seq(items) => items,
        _ => vec![raiz],
    };

    let mut bloques = Vec::with_capacity(nodos_bloque.len());
    for nodo in nodos_bloque {
        let mut spans = BTreeMap::new();
        let json_val = normalizar_blancos(nodo_a_json(&nodo, "", Some(&mut spans)));
        match json_val {
            Value::Object(bloque) => bloques.push(BloqueConSpan {
                bloque,
                ubicacion: nodo.ubicacion,
                spans,
            }),
            _ => {
                return Err(ErrorDiagrama::new(
                    "cada bloque tiene que ser un diccionario con 'type'",
                )
                .con_ubicacion(nodo.ubicacion));
            }
        }
    }

    Ok(crate::DocumentoFuente {
        defaults,
        defs,
        imports,
        bloques,
        tiene_contexto_raiz,
        align,
    })
}

/// Parsea YAML o JSON en bloques con su mapa `ruta_clave -> Ubicacion` (`línea:columna`),
/// expandiendo `defaults`, `defs`, `$ref`, `extends` y bloques `type: defs`.
pub fn leer_bloques_con_span(texto: &str) -> Result<Vec<BloqueConSpan>, ErrorDiagrama> {
    let doc = leer_documento_con_span(texto)?;
    if doc.usa_composicion() {
        Ok(crate::composicion::expandir_documento(&doc, None, None)?.bloques)
    } else {
        Ok(doc.bloques)
    }
}

/// Parsea YAML/JSON y serializa el documento raíz a JSON conservando el orden de claves
/// original y convirtiendo `!blank X` en `"X.blank"` (usado por `dibu-wasm::parse`).
pub fn yaml_a_json_ordenado(texto: &str) -> Result<String, ErrorDiagrama> {
    let texto = texto.strip_prefix('\u{feff}').unwrap_or(texto);
    let raiz = EstadoParser::nuevo(texto).parsear_documento()?;
    let mut out = String::new();
    escribir_json_ordenado(&raiz, &mut out);
    Ok(out)
}

fn escribir_json_ordenado(nodo: &NodoYaml, out: &mut String) {
    match &nodo.valor {
        ValorYaml::Null => out.push_str("null"),
        ValorYaml::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        ValorYaml::Int(i) => out.push_str(&i.to_string()),
        ValorYaml::Uint(u) => out.push_str(&u.to_string()),
        ValorYaml::Float(f) => {
            if f.is_finite() {
                out.push_str(&serde_json::to_string(f).unwrap_or_else(|_| "null".into()));
            } else {
                out.push_str("null");
            }
        }
        ValorYaml::Str(s) => out.push_str(&serde_json::to_string(s).unwrap_or_default()),
        ValorYaml::Seq(items) => {
            out.push('[');
            for (i, x) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                escribir_json_ordenado(x, out);
            }
            out.push(']');
        }
        ValorYaml::Map(pares) => {
            out.push('{');
            for (i, (k, v)) in pares.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                let clave = k.clave_como_string();
                out.push_str(&serde_json::to_string(&clave).unwrap_or_default());
                out.push(':');
                escribir_json_ordenado(v, out);
            }
            out.push('}');
        }
        ValorYaml::Blank(inner) => escribir_blank_como_sufijo(inner, out),
    }
}

fn escribir_blank_como_sufijo(nodo: &NodoYaml, out: &mut String) {
    match &nodo.valor {
        ValorYaml::Seq(items) => {
            out.push('[');
            for (i, x) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                escribir_blank_como_sufijo(x, out);
            }
            out.push(']');
        }
        ValorYaml::Map(pares) => {
            out.push('{');
            for (i, (k, v)) in pares.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                let clave = k.clave_como_string();
                out.push_str(&serde_json::to_string(&clave).unwrap_or_default());
                out.push(':');
                escribir_blank_como_sufijo(v, out);
            }
            out.push('}');
        }
        ValorYaml::Blank(inner) => escribir_blank_como_sufijo(inner, out),
        ValorYaml::Null => out.push_str("null"),
        ValorYaml::Str(s) => {
            out.push_str(&serde_json::to_string(&format!("{s}.blank")).unwrap_or_default());
        }
        ValorYaml::Bool(b) => {
            out.push_str(&serde_json::to_string(&format!("{b}.blank")).unwrap_or_default());
        }
        ValorYaml::Int(i) => {
            out.push_str(&serde_json::to_string(&format!("{i}.blank")).unwrap_or_default());
        }
        ValorYaml::Uint(u) => {
            out.push_str(&serde_json::to_string(&format!("{u}.blank")).unwrap_or_default());
        }
        ValorYaml::Float(f) => {
            let repr = if f.is_finite() {
                serde_json::to_string(f).unwrap_or_else(|_| "null".into())
            } else {
                "null".to_string()
            };
            out.push_str(&serde_json::to_string(&format!("{repr}.blank")).unwrap_or_default());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leer_bloques_con_span_registra_linea_y_columna() {
        let yaml = "type: array\ntitle: Demo\nvalues:\n  - 10\n  - 20\n";
        let bloques = leer_bloques_con_span(yaml).unwrap();
        assert_eq!(bloques.len(), 1);
        let b = &bloques[0];
        assert_eq!(b.ubicacion, Ubicacion::new(1, 1));
        assert_eq!(b.ubicacion_de("type"), Some(Ubicacion::new(1, 1)));
        assert_eq!(b.ubicacion_de("title"), Some(Ubicacion::new(2, 1)));
        assert_eq!(b.ubicacion_de("values"), Some(Ubicacion::new(3, 1)));
        assert_eq!(b.ubicacion_de("values[0]"), Some(Ubicacion::new(4, 5)));
        assert_eq!(b.ubicacion_de("values[1]"), Some(Ubicacion::new(5, 5)));
    }

    #[test]
    fn ubicar_error_apunta_al_campo_invalido() {
        let yaml = "type: array\nvalues: 42\ntheme: inexistente\n";
        let b = &leer_bloques_con_span(yaml).unwrap()[0];
        let e1 = b.ubicar_error(ErrorDiagrama::new(
            "array: 'values' tiene que ser una lista",
        ));
        assert_eq!(e1.ubicacion(), Some(Ubicacion::new(2, 1)));
        assert!(e1.to_string().starts_with("2:1: "));

        let e2 = b.ubicar_error(ErrorDiagrama::new("theme desconocido: inexistente"));
        assert_eq!(e2.ubicacion(), Some(Ubicacion::new(3, 1)));
        assert!(e2.to_string().starts_with("3:1: "));
    }

    #[test]
    fn error_sintaxis_yaml_informa_ubicacion() {
        let yaml = "type: array\nvalues: [1, 2\n";
        let err = leer_bloques_con_span(yaml).unwrap_err();
        let u = err.ubicacion().expect("debe incluir ubicacion");
        assert!(u.linea >= 2);
        assert!(err
            .to_string()
            .contains(&format!("{}:{}:", u.linea, u.columna)));
    }

    #[test]
    fn soporta_yaml_12_anchors_y_merge() {
        let yaml = r#"
base: &base
  a: 0x10
  b: 0o10
  ok: true
  txt: yes
type: array
<<: *base
values: [1, !blank 40]
"#;
        let b = &leer_bloques_con_span(yaml).unwrap()[0].bloque;
        assert_eq!(b["a"], serde_json::json!(16));
        assert_eq!(b["b"], serde_json::json!(8));
        assert_eq!(b["ok"], serde_json::json!(true));
        // YAML 1.2: `yes` es texto, no booleano.
        assert_eq!(b["txt"], serde_json::json!("yes"));
        assert!(crate::es_blanco(&b["values"][1]));
    }
}
