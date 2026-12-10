//! Descriptores tipados de esquema (`EsquemaTipo`), validación nativa (`Aviso`) y exportación
//! a JSON Schema (Draft 2020-12).

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Map, Value};

use crate::{plano, Bloque, BloqueConSpan, Registro, Ubicacion};

/// Campos comunes admitidos en todos los diagramas de `dibu`.
pub const CAMPOS_COMUNES: &[(&str, TipoValor, &str)] = &[
    ("title", TipoValor::Texto, "Título del diagrama."),
    ("subtitle", TipoValor::Texto, "Subtítulo del diagrama."),
    (
        "id",
        TipoValor::Texto,
        "Nombre del archivo al exportar (`dibu render` escribe `<id>.svg`).",
    ),
    (
        "inkSaver",
        TipoValor::Booleano,
        "`true` usa el theme `ink` y `false` el `color`.",
    ),
    (
        "theme",
        TipoValor::Cualquiera,
        "Preset de theme (`ink`, `color`, `high-contrast`, `dark`) o parche `{extends, colors, typography}`.",
    ),
    (
        "page",
        TipoValor::Cualquiera,
        "Formato de página completa (`A4`, o `{size, orientation, titleBlock, ...}`).",
    ),
    (
        "extends",
        TipoValor::Texto,
        "Id de un bloque previo del documento del cual heredar campos.",
    ),
    (
        "fromModel",
        TipoValor::Cualquiera,
        "Proyección desde un modelo compartido en `defs` (`#/defs/...` o `{source, ...}`).",
    ),
];

/// Tipo JSON esperado para un campo de bloque.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoValor {
    Texto,
    Numero,
    Booleano,
    Lista,
    Objeto,
    Cualquiera,
}

impl TipoValor {
    /// Etiqueta usada en la documentación en español.
    pub const fn etiqueta_es(self) -> &'static str {
        match self {
            Self::Texto => "texto",
            Self::Numero => "número",
            Self::Booleano => "sí/no",
            Self::Lista => "lista",
            Self::Objeto => "objeto",
            Self::Cualquiera => "valor",
        }
    }

    /// Tipo JSON Schema correspondiente, o `None` si admite múltiples tipos.
    pub const fn json_schema_type(self) -> Option<&'static str> {
        match self {
            Self::Texto => Some("string"),
            Self::Numero => Some("number"),
            Self::Booleano => Some("boolean"),
            Self::Lista => Some("array"),
            Self::Objeto => Some("object"),
            Self::Cualquiera => None,
        }
    }
}

/// Descriptor estático de un campo de primer nivel en un tipo de diagrama.
#[derive(Debug, Clone, Copy)]
pub struct CampoEsquema {
    pub nombre: &'static str,
    pub tipo: TipoValor,
    pub valores: &'static [&'static str],
    pub defecto: Option<&'static str>,
}

/// Descriptor estático del esquema de un tipo de diagrama registrado en [`Registro`].
#[derive(Debug, Clone, Copy)]
pub struct EsquemaTipo {
    pub tipo: &'static str,
    pub campos: &'static [CampoEsquema],
    /// Campos adicionales aceptados internamente por compatibilidad (sin advertir).
    pub aceptados: &'static [&'static str],
}

/// Severidad de un hallazgo de validación.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NivelAviso {
    Error,
    Aviso,
}

impl NivelAviso {
    pub const fn como_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Aviso => "aviso",
        }
    }
}

/// Resultado de validar un bloque contra su [`EsquemaTipo`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aviso {
    pub nivel: NivelAviso,
    pub mensaje: String,
    pub clave: Option<String>,
    pub ubicacion: Option<Ubicacion>,
}

impl Aviso {
    pub fn error(mensaje: impl Into<String>, clave: Option<String>) -> Self {
        Self {
            nivel: NivelAviso::Error,
            mensaje: mensaje.into(),
            clave,
            ubicacion: None,
        }
    }

    pub fn advertencia(mensaje: impl Into<String>, clave: Option<String>) -> Self {
        Self {
            nivel: NivelAviso::Aviso,
            mensaje: mensaje.into(),
            clave,
            ubicacion: None,
        }
    }

    pub fn con_ubicacion(mut self, ubicacion: Ubicacion) -> Self {
        self.ubicacion = Some(ubicacion);
        self
    }

    pub fn a_json(&self) -> Value {
        let mut obj = Map::new();
        obj.insert("level".into(), json!(self.nivel.como_str()));
        obj.insert("message".into(), json!(self.mensaje));
        if let Some(ref k) = self.clave {
            obj.insert("key".into(), json!(k));
        }
        if let Some(u) = self.ubicacion {
            obj.insert("line".into(), json!(u.linea));
            obj.insert("column".into(), json!(u.columna));
        }
        Value::Object(obj)
    }
}

impl std::fmt::Display for Aviso {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.ubicacion {
            Some(u) => write!(
                f,
                "{}:{}: {}: {}",
                u.linea,
                u.columna,
                self.nivel.como_str(),
                self.mensaje
            ),
            None => write!(f, "{}: {}", self.nivel.como_str(), self.mensaje),
        }
    }
}

/// Valida un bloque contra el registro de tipos y sus esquemas registrados.
pub fn validar_bloque(reg: &Registro, bloque: &Bloque) -> Vec<Aviso> {
    let Some(tipo_val) = bloque.get("type") else {
        return vec![Aviso::error("falta el campo 'type'", Some("type".into()))];
    };
    let Some(tipo) = tipo_val.as_str() else {
        return vec![Aviso::error(
            "el campo 'type' tiene que ser un texto",
            Some("type".into()),
        )];
    };
    let Some(tipo_canonico) = reg.resolver_tipo(tipo) else {
        let mut opciones: Vec<String> = reg.tipos().into_iter().map(str::to_string).collect();
        for (cal, _) in reg.tipos_calificados() {
            if !opciones.contains(&cal) {
                opciones.push(cal);
            }
        }
        let refs: Vec<&str> = opciones.iter().map(String::as_str).collect();
        let sugerencia = sugerir_parecidos(tipo, &refs);
        return vec![Aviso::error(
            format!("no existe el tipo '{tipo}'{sugerencia}"),
            Some("type".into()),
        )];
    };

    let Some(esquema) = reg.esquema(tipo_canonico) else {
        return Vec::new();
    };

    let mut validos: BTreeSet<&str> = BTreeSet::new();
    validos.insert("type");
    for &(c, _, _) in CAMPOS_COMUNES {
        validos.insert(c);
    }
    for c in esquema.campos {
        validos.insert(c.nombre);
    }
    for &c in esquema.aceptados {
        validos.insert(c);
    }
    let validos_vec: Vec<&str> = validos.iter().copied().collect();

    let mut mapa_campos: BTreeMap<&str, &CampoEsquema> = BTreeMap::new();
    for c in esquema.campos {
        mapa_campos.insert(c.nombre, c);
    }

    let mut hallazgos = Vec::new();
    for (clave, valor_crudo) in bloque {
        if !validos.contains(clave.as_str()) {
            let sug = sugerir_parecidos(clave, &validos_vec);
            hallazgos.push(Aviso::advertencia(
                format!("{tipo}: dibu ignora el campo '{clave}'{sug}"),
                Some(clave.clone()),
            ));
            continue;
        }
        let valor = plano(valor_crudo);
        if let Some(c) = mapa_campos.get(clave.as_str()) {
            if !c.valores.is_empty() {
                if let Some(s) = valor.as_str() {
                    if !c.valores.contains(&s) {
                        let opciones = c.valores.join(", ");
                        hallazgos.push(Aviso::advertencia(
                            format!("{tipo}: '{clave}: {s}' no es un valor admitido ({opciones})"),
                            Some(clave.clone()),
                        ));
                    }
                }
            }
            if c.tipo == TipoValor::Booleano {
                if let Some(s) = valor.as_str() {
                    hallazgos.push(Aviso::advertencia(
                        format!(
                            "{tipo}: '{clave}' espera true o false, no el texto {}",
                            serde_json::to_string(s).unwrap_or_else(|_| format!("{s:?}"))
                        ),
                        Some(clave.clone()),
                    ));
                }
            }
        }
    }
    validar_anidados(bloque, tipo, &mut hallazgos);
    hallazgos
}

const FORMATOS_PAGE: &[&str] = &["A0", "A1", "A2", "A3", "A4", "A5", "A6"];
const CLAVES_PAGE: &[&str] = &[
    "size",
    "orientation",
    "margin",
    "frame",
    "zones",
    "titleBlock",
    "revisions",
    "notes",
    "scale",
    "maxScale",
];
const CLAVES_TITLEBLOCK: &[&str] = &[
    "company",
    "project",
    "drawing",
    "revision",
    "date",
    "drawnBy",
    "checkedBy",
    "approvedBy",
    "scale",
    "sheet",
    "profile",
    "lang",
    "customFields",
];
const PERFILES_TITLEBLOCK: &[&str] = &["iso", "iram", "ieee", "ansi", "compact", "audit"];
const UBICACIONES_PROCESS: &[&str] = &[
    "field",
    "panel",
    "panel_back",
    "dcs",
    "plc",
    "computer",
    "interlock",
];
const TIPOS_LINEA_PROCESS: &[&str] = &[
    "process",
    "minor",
    "utility",
    "electric",
    "pneumatic",
    "data",
    "software",
    "capillary",
    "signal",
];

fn validar_anidados(bloque: &Bloque, tipo: &str, hallazgos: &mut Vec<Aviso>) {
    // 1. Validación de `page` y `page.titleBlock`.
    let mut fmt_valido: Option<String> = None;
    if let Some(page) = bloque.get("page").filter(|v| !v.is_null()) {
        if let Some(s) = page.as_str() {
            let fmt = s.trim().to_uppercase();
            if FORMATOS_PAGE.contains(&fmt.as_str()) {
                fmt_valido = Some(fmt);
            } else {
                hallazgos.push(Aviso::advertencia(
                    format!(
                        "page: formato '{s}' desconocido ({})",
                        FORMATOS_PAGE.join(", ")
                    ),
                    Some("page".into()),
                ));
            }
        } else if let Some(obj) = page.as_object() {
            let fmt = obj
                .get("size")
                .and_then(Value::as_str)
                .unwrap_or("A4")
                .trim()
                .to_uppercase();
            if FORMATOS_PAGE.contains(&fmt.as_str()) {
                fmt_valido = Some(fmt);
            } else {
                hallazgos.push(Aviso::advertencia(
                    format!("page.size: formato '{fmt}' desconocido"),
                    Some("page".into()),
                ));
            }
            for k in obj.keys() {
                if !CLAVES_PAGE.contains(&k.as_str()) {
                    let sug = sugerir_parecidos(k, CLAVES_PAGE);
                    hallazgos.push(Aviso::advertencia(
                        format!("page: campo desconocido '{k}'{sug}"),
                        Some("page".into()),
                    ));
                }
            }
            if let Some(tb) = obj.get("titleBlock").and_then(Value::as_object) {
                for k in tb.keys() {
                    if !CLAVES_TITLEBLOCK.contains(&k.as_str()) {
                        let sug = sugerir_parecidos(k, CLAVES_TITLEBLOCK);
                        hallazgos.push(Aviso::advertencia(
                            format!("page.titleBlock: campo desconocido '{k}'{sug}"),
                            Some("page".into()),
                        ));
                    }
                }
                if let Some(p) = tb.get("profile").and_then(Value::as_str) {
                    let pl = p.trim().to_ascii_lowercase();
                    if !PERFILES_TITLEBLOCK.contains(&pl.as_str()) {
                        hallazgos.push(Aviso::advertencia(
                            format!(
                                "page.titleBlock.profile: '{p}' desconocido ({})",
                                PERFILES_TITLEBLOCK.join(", ")
                            ),
                            Some("page".into()),
                        ));
                    }
                }
            }
        }
    }
    if let Some(fmt) = fmt_valido {
        let chico = fmt == "A5" || fmt == "A6";
        let max_title = if chico { 42 } else { 76 };
        let max_sub = if chico { 30 } else { 64 };
        if let Some(title) = bloque.get("title").and_then(Value::as_str) {
            let n = title.chars().count();
            if n > max_title {
                hallazgos.push(Aviso::advertencia(
                    format!(
                        "page ({fmt}): title ({n} chars) podría truncarse en el cajetín (límite ~{max_title})"
                    ),
                    Some("title".into()),
                ));
            }
        }
        if let Some(sub) = bloque.get("subtitle").and_then(Value::as_str) {
            let n = sub.chars().count();
            if n > max_sub {
                hallazgos.push(Aviso::advertencia(
                    format!(
                        "page ({fmt}): subtitle ({n} chars) podría truncarse en el cajetín (límite ~{max_sub})"
                    ),
                    Some("subtitle".into()),
                ));
            }
        }
    }

    // 2. Validaciones anidadas básicas para `process`.
    if tipo == "process" {
        if let Some(instrs) = bloque.get("instruments").and_then(Value::as_array) {
            for (i, inst) in instrs.iter().enumerate() {
                if let Some(loc) = inst.get("location").and_then(Value::as_str) {
                    if !UBICACIONES_PROCESS.contains(&loc) {
                        let sug = sugerir_parecidos(loc, UBICACIONES_PROCESS);
                        hallazgos.push(Aviso::advertencia(
                            format!("process.instruments[{i}].location: '{loc}' desconocido{sug}"),
                            Some("instruments".into()),
                        ));
                    }
                }
            }
        }
        if let Some(lines) = bloque.get("lines").and_then(Value::as_array) {
            for (i, ln) in lines.iter().enumerate() {
                if let Some(kind) = ln.get("kind").and_then(Value::as_str) {
                    if !TIPOS_LINEA_PROCESS.contains(&kind) {
                        let sug = sugerir_parecidos(kind, TIPOS_LINEA_PROCESS);
                        hallazgos.push(Aviso::advertencia(
                            format!("process.lines[{i}].kind: '{kind}' desconocido{sug}"),
                            Some("lines".into()),
                        ));
                    }
                }
            }
        }
    }
}

/// Valida un bloque con mapa de spans, adjuntando `línea:columna` a cada aviso.
pub fn validar_bloque_con_span(reg: &Registro, item: &BloqueConSpan) -> Vec<Aviso> {
    validar_bloque(reg, &item.bloque)
        .into_iter()
        .map(|a| {
            let u = a
                .clave
                .as_deref()
                .and_then(|k| item.ubicacion_de(k))
                .unwrap_or(item.ubicacion);
            a.con_ubicacion(u)
        })
        .collect()
}

/// Genera el JSON Schema (Draft 2020-12) para un tipo concreto (sólo alias plano).
pub fn esquema_json_tipo(esquema: &EsquemaTipo) -> Value {
    esquema_json_tipo_calificado(esquema, None)
}

/// Genera el JSON Schema (Draft 2020-12) para un tipo concreto, admitiendo también
/// su nombre calificado `dominio/tipo` en `properties.type` cuando `calificado` es `Some`.
pub fn esquema_json_tipo_calificado(esquema: &EsquemaTipo, calificado: Option<&str>) -> Value {
    let mut props = Map::new();
    let prop_tipo = match calificado {
        Some(cal) if cal != esquema.tipo => json!({
            "enum": [esquema.tipo, cal],
            "description": format!("Tipo de diagrama `{}` (alias de `{cal}`).", esquema.tipo),
        }),
        _ => json!({
            "const": esquema.tipo,
            "description": format!("Tipo de diagrama `{}`.", esquema.tipo),
        }),
    };
    props.insert("type".into(), prop_tipo);

    for &(nombre, tipo_v, desc) in CAMPOS_COMUNES {
        let mut p = Map::new();
        if let Some(t) = tipo_v.json_schema_type() {
            p.insert("type".into(), json!(t));
        }
        p.insert("description".into(), json!(desc));
        props.insert(nombre.into(), Value::Object(p));
    }

    for campo in esquema.campos {
        let mut p = Map::new();
        if !campo.valores.is_empty() {
            p.insert("enum".into(), json!(campo.valores));
        } else if let Some(t) = campo.tipo.json_schema_type() {
            // Un valor `!blank` puede llegar como string en algunos flujos JSON;
            // para el esquema formal declaramos el tipo semántico esperado.
            p.insert("type".into(), json!(t));
        }
        if let Some(def) = campo.defecto {
            p.insert("default".into(), json!(def));
        }
        props.insert(campo.nombre.into(), Value::Object(p));
    }

    for &extra in esquema.aceptados {
        props.entry(extra.to_string()).or_insert_with(|| json!({}));
    }

    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$id": format!("https://ingcom-unrn.github.io/dibu/schemas/{}.schema.json", esquema.tipo),
        "title": format!("dibu: {}", esquema.tipo),
        "type": "object",
        "required": ["type"],
        "properties": props,
        "additionalProperties": false,
    })
}

/// Genera un JSON Schema (Draft 2020-12) unión para todos los tipos registrados en `reg`.
/// Admite un bloque único, una lista de bloques o `{ "blocks": [...] }`.
pub fn esquema_json_union(reg: &Registro) -> Value {
    let mut defs = Map::new();
    let mut refs = Vec::new();
    for esquema in reg.esquemas() {
        let cal = reg.nombre_calificado(esquema.tipo);
        let mut sub = esquema_json_tipo_calificado(esquema, cal.as_deref());
        if let Some(obj) = sub.as_object_mut() {
            obj.remove("$schema");
            obj.remove("$id");
        }
        defs.insert(esquema.tipo.to_string(), sub);
        refs.push(json!({ "$ref": format!("#/$defs/{}", esquema.tipo) }));
    }
    let bloque_ref = json!({ "$ref": "#/$defs/Bloque" });
    defs.insert("Bloque".into(), json!({ "oneOf": refs }));

    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$id": "https://ingcom-unrn.github.io/dibu/schemas/dibu.schema.json",
        "title": "Documento dibu",
        "oneOf": [
            bloque_ref,
            {
                "type": "array",
                "items": { "$ref": "#/$defs/Bloque" }
            },
            {
                "type": "object",
                "required": ["blocks"],
                "properties": {
                    "blocks": {
                        "type": "array",
                        "items": { "$ref": "#/$defs/Bloque" }
                    }
                },
                "additionalProperties": false
            }
        ],
        "$defs": defs,
    })
}

/// Exporta el esquema en formato introspectivo (`{tipo: {claves, enums, defs, clases}}`)
/// consumido por `docs/manual/generar.py` en reemplazo del escaneo por regex.
pub fn esquema_introspectivo(reg: &Registro) -> Value {
    let mut salida = Map::new();
    for esquema in reg.esquemas() {
        let mut claves: Vec<&str> =
            Vec::with_capacity(esquema.campos.len() + esquema.aceptados.len());
        let mut enums = Map::new();
        let mut defs = Map::new();
        let mut clases = Map::new();

        for campo in esquema.campos {
            claves.push(campo.nombre);
            if !campo.valores.is_empty() {
                enums.insert(campo.nombre.into(), json!(campo.valores));
            }
            if let Some(def) = campo.defecto {
                defs.insert(campo.nombre.into(), json!(def));
            }
            if campo.tipo != TipoValor::Cualquiera {
                clases.insert(campo.nombre.into(), json!(campo.tipo.etiqueta_es()));
            }
        }
        for &extra in esquema.aceptados {
            if !claves.contains(&extra) {
                claves.push(extra);
            }
        }

        salida.insert(
            esquema.tipo.to_string(),
            json!({
                "claves": claves,
                "enums": enums,
                "defs": defs,
                "clases": clases,
            }),
        );
    }
    Value::Object(salida)
}

/// Distancia de Levenshtein para sugerir claves o tipos parecidos.
fn levenshtein(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut curr = vec![0; b.len() + 1];
    for (i, ca) in a.iter().enumerate() {
        curr[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let costo = usize::from(ca != cb);
            curr[j + 1] = (prev[j + 1] + 1).min(curr[j] + 1).min(prev[j] + costo);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[b.len()]
}

fn sugerir_parecidos(palabra: &str, opciones: &[&str]) -> String {
    let max_dist = (palabra.chars().count() / 3).max(2);
    let mut candidatas: Vec<(usize, &str)> = opciones
        .iter()
        .filter_map(|&opt| {
            let d = levenshtein(palabra, opt);
            (d <= max_dist).then_some((d, opt))
        })
        .collect();
    candidatas.sort_by_key(|&(d, opt)| (d, opt));
    candidatas.truncate(3);
    if candidatas.is_empty() {
        String::new()
    } else {
        let lista = candidatas
            .iter()
            .map(|(_, s)| format!("'{s}'"))
            .collect::<Vec<_>>()
            .join(", ");
        format!(" (¿{lista}?)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{leer_bloques_con_span, Lienzo, Punto};

    fn dummy(_c: &mut Lienzo, _b: &Bloque) -> Result<Punto, crate::ErrorDiagrama> {
        Ok((10.0, 10.0))
    }

    const ESQ_DEMO: EsquemaTipo = EsquemaTipo {
        tipo: "demo",
        campos: &[
            CampoEsquema {
                nombre: "values",
                tipo: TipoValor::Lista,
                valores: &[],
                defecto: None,
            },
            CampoEsquema {
                nombre: "mode",
                tipo: TipoValor::Texto,
                valores: &["a", "b"],
                defecto: Some("a"),
            },
            CampoEsquema {
                nombre: "flag",
                tipo: TipoValor::Booleano,
                valores: &[],
                defecto: None,
            },
        ],
        aceptados: &[],
    };

    #[test]
    fn valida_campos_desconocidos_enums_y_booleanos_con_span() {
        let mut reg = Registro::new();
        reg.registrar("demo", dummy);
        reg.registrar_esquema(ESQ_DEMO);

        let yaml = "type: demo\nvalus: [1]\nmode: z\nflag: \"yes\"\n";
        let item = &leer_bloques_con_span(yaml).unwrap()[0];
        let avisos = reg.validar_con_span(item);
        assert_eq!(avisos.len(), 3);
        assert!(avisos.iter().any(|a| {
            a.clave.as_deref() == Some("valus")
                && a.ubicacion == Some(Ubicacion::new(2, 1))
                && a.mensaje.contains("'values'")
        }));
        assert!(avisos.iter().any(|a| {
            a.clave.as_deref() == Some("mode") && a.ubicacion == Some(Ubicacion::new(3, 1))
        }));
        assert!(avisos.iter().any(|a| {
            a.clave.as_deref() == Some("flag") && a.ubicacion == Some(Ubicacion::new(4, 1))
        }));
    }

    #[test]
    fn genera_json_schema_draft_2020_12() {
        let mut reg = Registro::new();
        reg.en_dominio("cs", |r| {
            r.registrar("demo", dummy);
            r.registrar_esquema(ESQ_DEMO);
        });

        let s = esquema_json_tipo(&ESQ_DEMO);
        assert_eq!(s["$schema"], "https://json-schema.org/draft/2020-12/schema");
        assert_eq!(s["properties"]["type"]["const"], "demo");
        assert_eq!(s["properties"]["mode"]["enum"], json!(["a", "b"]));
        assert_eq!(s["additionalProperties"], false);

        let sc = esquema_json_tipo_calificado(&ESQ_DEMO, Some("cs/demo"));
        assert_eq!(sc["properties"]["type"]["enum"], json!(["demo", "cs/demo"]));

        let u = esquema_json_union(&reg);
        assert_eq!(u["$schema"], "https://json-schema.org/draft/2020-12/schema");
        assert_eq!(
            u["$defs"]["demo"]["properties"]["type"]["enum"],
            json!(["demo", "cs/demo"])
        );
    }

    #[test]
    fn valida_campos_anidados_page_y_titleblock() {
        let mut reg = Registro::new();
        reg.registrar("demo", dummy);
        reg.registrar_esquema(ESQ_DEMO);

        let yaml = r#"
type: demo
page:
  size: A3
  desconocido: 1
  titleBlock:
    profile: iram
    lang: es
    customFields: [{ label: "Norma", value: "IRAM 4508" }]
    campoMalo: x
"#;
        let items = leer_bloques_con_span(yaml).unwrap();
        let avisos = validar_bloque_con_span(&reg, &items[0]);
        assert!(avisos.iter().any(|a| a.mensaje.contains("desconocido")));
        assert!(avisos.iter().any(|a| a.mensaje.contains("campoMalo")));
        assert!(!avisos.iter().any(|a| a.mensaje.contains("profile")));
        assert!(!avisos.iter().any(|a| a.mensaje.contains("customFields")));
    }
}
