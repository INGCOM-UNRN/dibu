//! Núcleo de dibujo SVG y utilidades compartidas para todas las familias de diagramas de `dibu`.

#![warn(clippy::missing_safety_doc)]

use serde_json::Value;
use sha1::{Digest, Sha1};
use std::collections::BTreeMap;
use std::fmt::Write as _;

pub mod arbol;
pub mod composicion;
pub mod disposicion;
pub mod esquema;
pub mod integridad;
pub mod lectura;
pub mod simbolos;
pub mod tabla;
pub mod theme;
pub mod yaml;
pub use composicion::{
    expandir_documento, nombre_svg_canonico, DocumentoExpandido, DocumentoFuente, ProyectorFn,
};
pub use esquema::{Aviso, CampoEsquema, EsquemaTipo, NivelAviso, TipoValor};
pub use integridad::{validar_conjunto, OpcIntegridad};
pub use theme::{
    Paleta, Theme, Tipografia, PALETA_COLOR, PALETA_DARK, PALETA_HIGH_CONTRAST, PALETA_TINTA,
    PRESETS,
};
pub use yaml::{
    leer_bloques_con_span, leer_documento_con_span, parsear_yaml_a_json, yaml_a_json_ordenado,
    BloqueConSpan, Ubicacion,
};

pub const MONO: &str = "DejaVu Sans Mono, Menlo, Consolas, Courier New, monospace";
pub const SANS: &str = "DejaVu Sans, Inter, Segoe UI, Roboto, Helvetica, Arial, sans-serif";
pub const MAX_SVG_DIM: f64 = 1_000_000.0;
const MAX_SVG_DIM_I64: i64 = 1_000_000;

pub type Punto = (f64, f64);
pub type Bloque = serde_json::Map<String, Value>;
pub type RenderFn = fn(&mut Lienzo, &Bloque) -> Result<Punto, ErrorDiagrama>;
pub type DisponerFn = fn(&Bloque, bool) -> Result<Vec<disposicion::Posicion>, ErrorDiagrama>;
pub type RutasAutoFn = fn(&Bloque, bool) -> Result<Vec<usize>, ErrorDiagrama>;

/// Resultado de la disposición automática para un bloque con `DisponerFn`:
/// posiciones, índices de líneas cuya ruta debe fijarse y el valor de `route` correspondiente.
pub type DisposicionResultado = (Vec<disposicion::Posicion>, Vec<usize>, &'static str);

// ---------------------------------------------------------------- modo de página completa
//
// Un bloque con `page` (por ejemplo `page: A3`) se dibuja en una hoja de tamaño físico: el
// diagrama ocupa el área de dibujo y alrededor van el marco y el cajetín. El núcleo sólo sabe
// pedir las medidas y componer la hoja; las dos funciones las registra quien implementa el modo
// (`Registro::registrar_pagina`). Sin ellas, `page` es un error: así el modo puede quedar fuera
// de una compilación (la de la web) sin que un bloque con `page` salga sin su hoja.

/// Las medidas de una hoja: el tamaño físico y el área de dibujo, en unidades del SVG (px a 96 dpi).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pagina {
    pub ancho_mm: f64,
    pub alto_mm: f64,
    pub ancho: f64,
    pub alto: f64,
    /// x, y, ancho y alto del área de dibujo.
    pub area: (f64, f64, f64, f64),
}

/// Lee `page` del bloque y devuelve las medidas de la hoja.
pub type MedirPaginaFn = fn(&Bloque) -> Result<Pagina, ErrorDiagrama>;
/// Compone la hoja en `hoja`: el marco, el cajetín y `contenido` (de tamaño `tam`) en el área.
pub type ComponerPaginaFn =
    fn(&mut Lienzo, &Bloque, &Pagina, Lienzo, Punto) -> Result<(), ErrorDiagrama>;

/// Contexto explícito de un render en curso, encapsulado dentro de [`Lienzo`] sin estado global
/// ni almacenamiento local de hilo.
#[derive(Debug, Clone)]
pub struct ContextoRender {
    /// El tamaño del área de dibujo si el diagrama se está dibujando en una hoja (`page`).
    pub area_pagina: Option<Punto>,
    /// Los números marcados como `!blank` en el bloque del render en curso.
    pub numeros_en_blanco: Vec<f64>,
    /// Escala tipográfica del theme activo.
    pub escala_tipografia: f64,
    /// Factor de ancho por carácter del theme activo.
    pub factor_ancho: f64,
}

impl Default for ContextoRender {
    fn default() -> Self {
        Self {
            area_pagina: None,
            numeros_en_blanco: Vec::new(),
            escala_tipografia: 1.0,
            factor_ancho: 0.62,
        }
    }
}

impl ContextoRender {
    pub fn para_tema(
        tema: &Theme,
        area_pagina: Option<Punto>,
        numeros_en_blanco: Vec<f64>,
    ) -> Self {
        Self {
            area_pagina,
            numeros_en_blanco,
            escala_tipografia: tema.typography.scale,
            factor_ancho: tema.typography.char_width_factor,
        }
    }

    pub fn numero_en_blanco(&self, x: f64) -> bool {
        x.is_finite()
            && self
                .numeros_en_blanco
                .iter()
                .any(|y| (x - y).abs() <= 1e-9 * x.abs().max(1.0))
    }
}

/// ¿El bloque pide el modo de página completa?
pub fn pide_pagina(bloque: &Bloque) -> bool {
    !matches!(
        bloque.get("page"),
        None | Some(Value::Null) | Some(Value::Bool(false))
    )
}

// ---------------------------------------------------------------- valores en blanco
//
// `!blank 34` (o `34.blank`) es un valor que se usa para calcular el diagrama pero se dibuja como
// un renglón para completar. Viaja como un texto entre marcas invisibles del área de uso privado:
// `BLANCO_TEXTO` o `BLANCO_ESCALAR` al principio (el valor era un texto, o un número o un booleano)
// y `BLANCO_FIN` al final. Los lectores de números lo leen con `plano`; `Lienzo::t` dibuja la parte
// marcada como un renglón del mismo ancho, así el dibujo no delata la respuesta.

/// Comienzo de un valor en blanco que era un texto.
pub const BLANCO_TEXTO: char = '\u{E000}';
/// Fin de un valor en blanco.
pub const BLANCO_FIN: char = '\u{E001}';
/// Comienzo de un valor en blanco que era un número o un booleano.
pub const BLANCO_ESCALAR: char = '\u{E002}';

const SUFIJO_BLANCO: &str = ".blank";

fn es_marca(c: char) -> bool {
    matches!(c, BLANCO_TEXTO | BLANCO_FIN | BLANCO_ESCALAR)
}

/// Si `v` es un valor en blanco (o un texto que contiene uno).
pub fn es_blanco(v: &Value) -> bool {
    matches!(v, Value::String(s) if s.chars().any(es_marca))
}

/// Un texto sin las marcas de blanco, con su contenido.
pub fn sin_marcas(s: &str) -> String {
    s.chars().filter(|c| !es_marca(*c)).collect()
}

/// El valor con el que se calcula: un valor en blanco sin sus marcas, con su tipo original
/// (`!blank 34` es el número 34); cualquier otro, tal cual.
pub fn plano(v: &Value) -> std::borrow::Cow<'_, Value> {
    let Value::String(s) = v else {
        return std::borrow::Cow::Borrowed(v);
    };
    let mut cs = s.chars();
    match (cs.next(), s.chars().last()) {
        (Some(BLANCO_ESCALAR), Some(BLANCO_FIN)) => {
            let adentro = sin_marcas(s);
            let val = yaml::parsear_escalar_blanco(&adentro);
            std::borrow::Cow::Owned(val)
        }
        (Some(BLANCO_TEXTO), Some(BLANCO_FIN)) => {
            std::borrow::Cow::Owned(Value::String(sin_marcas(s)))
        }
        _ => std::borrow::Cow::Borrowed(v),
    }
}

/// Para los lectores de números: devuelve el valor sin marcas `!blank`, con su tipo original.
pub fn plano_numerico(v: &Value) -> std::borrow::Cow<'_, Value> {
    plano(v)
}

/// Recolecta todos los números marcados como `!blank` dentro de un árbol JSON.
fn recolectar_numeros_en_blanco(v: &Value, out: &mut Vec<f64>) {
    match v {
        Value::String(_) if es_blanco(v) => {
            if let Some(x) = plano(v).as_f64().filter(|x| x.is_finite()) {
                out.push(x);
            }
        }
        Value::Array(arr) => {
            for item in arr {
                recolectar_numeros_en_blanco(item, out);
            }
        }
        Value::Object(map) => {
            for val in map.values() {
                recolectar_numeros_en_blanco(val, out);
            }
        }
        _ => {}
    }
}

/// `texto` como un valor en blanco (para escribirlo con `Lienzo::t`).
pub fn marcar_texto(texto: &str) -> String {
    format!("{BLANCO_TEXTO}{texto}{BLANCO_FIN}")
}

/// Reemplaza en `texto` cualquier subcadena numérica cuyo valor coincida con `blancos` por un
/// tramo marcado con `BLANCO_TEXTO..BLANCO_FIN`.
fn ocultar_numeros_en_blanco(blancos: &[f64], texto: &str) -> Option<String> {
    let coincide = |x: f64| {
        x.is_finite()
            && blancos
                .iter()
                .any(|y| (x - y).abs() <= 1e-9 * x.abs().max(1.0))
    };
    let bytes = texto.as_bytes();
    let mut salida = String::with_capacity(texto.len() + 8);
    let mut cambio = false;
    let mut i = 0usize;
    let mut ultimo = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        let inicio_num = b.is_ascii_digit()
            || ((b == b'-' || b == b'+')
                && i + 1 < bytes.len()
                && bytes[i + 1].is_ascii_digit()
                && (i == 0 || !bytes[i - 1].is_ascii_alphanumeric()));
        if inicio_num && (i == 0 || !bytes[i - 1].is_ascii_alphabetic()) {
            let mut j = i + usize::from(b == b'-' || b == b'+');
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            if j + 1 < bytes.len()
                && (bytes[j] == b'.' || bytes[j] == b',')
                && bytes[j + 1].is_ascii_digit()
            {
                j += 1;
                while j < bytes.len() && bytes[j].is_ascii_digit() {
                    j += 1;
                }
            }
            if j < bytes.len() && (bytes[j] == b'e' || bytes[j] == b'E') {
                let mut k = j + 1;
                if k < bytes.len() && (bytes[k] == b'+' || bytes[k] == b'-') {
                    k += 1;
                }
                if k < bytes.len() && bytes[k].is_ascii_digit() {
                    while k < bytes.len() && bytes[k].is_ascii_digit() {
                        k += 1;
                    }
                    j = k;
                }
            }
            let seguido_de_letra = j < bytes.len() && bytes[j].is_ascii_alphabetic();
            if !seguido_de_letra {
                let tok = &texto[i..j];
                let norm = tok.replace(',', ".");
                if let Ok(x) = norm.parse::<f64>() {
                    if coincide(x) {
                        salida.push_str(&texto[ultimo..i]);
                        salida.push(BLANCO_TEXTO);
                        salida.push_str(tok);
                        salida.push(BLANCO_FIN);
                        ultimo = j;
                        cambio = true;
                        i = j;
                        continue;
                    }
                }
            }
            i = j;
            continue;
        }
        i += 1;
    }
    if cambio {
        salida.push_str(&texto[ultimo..]);
        Some(salida)
    } else {
        None
    }
}

fn marcar_json(v: &Value) -> Value {
    match v {
        Value::String(s) => Value::String(format!("{BLANCO_TEXTO}{}{BLANCO_FIN}", sin_marcas(s))),
        Value::Number(n) => Value::String(format!("{BLANCO_ESCALAR}{n}{BLANCO_FIN}")),
        Value::Bool(b) => Value::String(format!("{BLANCO_ESCALAR}{b}{BLANCO_FIN}")),
        Value::Null => Value::String(format!("{BLANCO_TEXTO}{BLANCO_FIN}")),
        Value::Array(l) => Value::Array(l.iter().map(marcar_json).collect()),
        Value::Object(m) => {
            Value::Object(m.iter().map(|(k, x)| (k.clone(), marcar_json(x))).collect())
        }
    }
}

/// `X.blank` → el valor `X` en blanco, con el tipo que tendría `X` en YAML (`34.blank` es el
/// número 34). Recorre listas y objetos. Las claves no se tocan.
pub fn normalizar_blancos(v: Value) -> Value {
    match v {
        Value::String(s)
            if s.len() > SUFIJO_BLANCO.len()
                && s.ends_with(SUFIJO_BLANCO)
                && !s.chars().any(es_marca) =>
        {
            let adentro = &s[..s.len() - SUFIJO_BLANCO.len()];
            let val = yaml::parsear_escalar_blanco(adentro);
            marcar_json(&val)
        }
        Value::Array(l) => Value::Array(l.into_iter().map(normalizar_blancos).collect()),
        Value::Object(m) => Value::Object(
            m.into_iter()
                .map(|(k, x)| (k, normalizar_blancos(x)))
                .collect(),
        ),
        otro => otro,
    }
}

fn contiene_sufijo_blanco(v: &Value) -> bool {
    match v {
        Value::String(s) => s.ends_with(SUFIJO_BLANCO),
        Value::Array(l) => l.iter().any(contiene_sufijo_blanco),
        Value::Object(m) => m.values().any(contiene_sufijo_blanco),
        _ => false,
    }
}

/// Las rutas (punteros JSON) de los valores en blanco de `v`.
fn rutas_en_blanco(v: &Value, base: &str, salida: &mut Vec<String>) {
    match v {
        Value::Object(m) => {
            for (k, x) in m {
                rutas_en_blanco(
                    x,
                    &format!("{base}/{}", k.replace('~', "~0").replace('/', "~1")),
                    salida,
                );
            }
        }
        Value::Array(l) => {
            for (i, x) in l.iter().enumerate() {
                rutas_en_blanco(x, &format!("{base}/{i}"), salida);
            }
        }
        otro if es_blanco(otro) => salida.push(base.to_string()),
        _ => {}
    }
}

/// `/frames/0/vars/1/value` → `frames[0].vars[1].value`.
fn ruta_legible(puntero: &str) -> String {
    let mut salida = String::new();
    for parte in puntero.split('/').skip(1) {
        let parte = parte.replace("~1", "/").replace("~0", "~");
        if parte.chars().all(|c| c.is_ascii_digit()) && !parte.is_empty() {
            salida.push_str(&format!("[{parte}]"));
        } else {
            if !salida.is_empty() {
                salida.push('.');
            }
            salida.push_str(&parte);
        }
    }
    salida
}

#[derive(Debug, Clone)]
pub struct ErrorDiagrama(pub String, pub Option<Ubicacion>);

impl std::fmt::Display for ErrorDiagrama {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.1 {
            Some(u) => write!(f, "{}:{}: {}", u.linea, u.columna, self.0),
            None => f.write_str(&self.0),
        }
    }
}

impl std::error::Error for ErrorDiagrama {}

impl ErrorDiagrama {
    pub fn new(msg: impl Into<String>) -> Self {
        Self(msg.into(), None)
    }

    pub fn con_ubicacion(mut self, ubicacion: Ubicacion) -> Self {
        self.1 = Some(ubicacion);
        self
    }

    pub fn ubicacion(&self) -> Option<Ubicacion> {
        self.1
    }

    pub fn linea(&self) -> Option<usize> {
        self.1.map(|u| u.linea)
    }

    pub fn columna(&self) -> Option<usize> {
        self.1.map(|u| u.columna)
    }
}

pub fn esc(texto: &str) -> String {
    let mut out = String::with_capacity(texto.len());
    // Un valor en blanco que llega acá (un texto que no pasa por `Lienzo::t`, o un atributo como
    // `aria-label`) se escribe como `____`: nunca se ve su contenido.
    let mut en_blanco = false;
    for ch in texto.chars() {
        if en_blanco {
            en_blanco = ch != BLANCO_FIN;
            continue;
        }
        match ch {
            BLANCO_TEXTO | BLANCO_ESCALAR => {
                out.push_str("____");
                en_blanco = true;
            }
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#x27;"),
            '\x00'..='\x08' | '\x0b' | '\x0c' | '\x0e'..='\x1f' => {}
            BLANCO_FIN => {}
            _ if (ch as u32 & 0xFFFE) == 0xFFFE => {}
            _ => out.push(ch),
        }
    }
    out
}

/// Ancho estimado de un texto con la tipografía base (`scale = 1.0`, `char_width_factor = 0.62`).
/// Cuando se dispone de un [`Lienzo`], preferir `c.ancho_texto(texto, size)` para respetar el theme.
pub fn ancho_texto(texto: &str, size: f64) -> f64 {
    texto.chars().filter(|c| !es_marca(*c)).count() as f64 * size * 0.62
}

/// Avance de `n` caracteres en la fuente monoespaciada (DejaVu Sans Mono ≈ 0,602 em), para
/// posicionar caracteres sueltos (sangrías, subrayados) dentro de un texto ya dibujado.
pub fn avance_mono(n: f64, size: f64) -> f64 {
    n * size * 0.602
}

pub fn sha1_hex(datos: &[u8]) -> String {
    let mut hasher = Sha1::new();
    hasher.update(datos);
    let digest = hasher.finalize();
    let mut s = String::with_capacity(40);
    for b in digest {
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

/// Nombre del SVG versionado para un bloque Markdown: `estructura-<sha1(cuerpo.strip())[:12]>.svg`.
pub fn nombre_svg(cuerpo: &str) -> String {
    let hash = sha1_hex(cuerpo.trim().as_bytes());
    format!("estructura-{}.svg", &hash[..12])
}

pub fn valor_str(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Bool(b) => if *b { "true" } else { "false" }.to_string(),
        Value::Number(n) => n.to_string(),
        _ => v.to_string(),
    }
}

pub fn fmt_num_clean(x: f64) -> String {
    if (x - x.round()).abs() < 1e-12 && x.abs() < 1e15 {
        format!("{}", x.round() as i64)
    } else {
        format!("{x}")
    }
}

pub fn bool_opt(b: &Bloque, clave: &str, defecto: bool) -> bool {
    b.get(clave).and_then(Value::as_bool).unwrap_or(defecto)
}

pub fn str_opt<'a>(b: &'a Bloque, clave: &str) -> Option<&'a str> {
    b.get(clave)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
}

pub struct Lienzo {
    pub pal: Paleta,
    pub typography: Tipografia,
    pub ctx: ContextoRender,
    pub sufijo: String,
    pub partes: Vec<String>,
    pub ancho_min: f64,
}

impl Lienzo {
    pub fn new(pal: Paleta, sufijo: String) -> Self {
        Self {
            pal,
            typography: Tipografia::default(),
            ctx: ContextoRender::default(),
            sufijo,
            partes: Vec::with_capacity(64),
            ancho_min: 0.0,
        }
    }

    pub fn con_tema(tema: &Theme, sufijo: String) -> Self {
        Self::con_contexto(
            tema,
            sufijo,
            ContextoRender::para_tema(tema, None, Vec::new()),
        )
    }

    pub fn con_contexto(tema: &Theme, sufijo: String, ctx: ContextoRender) -> Self {
        Self {
            pal: tema.colors.clone(),
            typography: tema.typography.clone(),
            ctx,
            sufijo,
            partes: Vec::with_capacity(64),
            ancho_min: 0.0,
        }
    }

    pub fn sub_lienzo(&self) -> Self {
        Self {
            pal: self.pal.clone(),
            typography: self.typography.clone(),
            ctx: self.ctx.clone(),
            sufijo: self.sufijo.clone(),
            partes: Vec::with_capacity(32),
            ancho_min: 0.0,
        }
    }

    /// Área de dibujo de la hoja si el render en curso está en modo `page`.
    pub fn area_pagina(&self) -> Option<Punto> {
        self.ctx.area_pagina
    }

    /// Ancho estimado de un texto respetando la tipografía del contexto activo.
    pub fn ancho_texto(&self, texto: &str, size: f64) -> f64 {
        texto.chars().filter(|c| !es_marca(*c)).count() as f64
            * size
            * self.ctx.escala_tipografia
            * self.ctx.factor_ancho
    }

    /// Avance de `n` caracteres en monoespaciada respetando la tipografía del contexto activo.
    pub fn avance_mono(&self, n: f64, size: f64) -> f64 {
        n * size * self.ctx.escala_tipografia * 0.602 * (self.ctx.factor_ancho / 0.62)
    }

    pub fn numero_en_blanco(&self, x: f64) -> bool {
        self.ctx.numero_en_blanco(x)
    }

    pub fn font_sans(&self) -> &str {
        &self.typography.sans
    }

    pub fn font_mono(&self) -> &str {
        &self.typography.mono
    }

    pub fn resolver_fuente<'a>(&'a self, fuente: &'a str) -> &'a str {
        if fuente == MONO {
            &self.typography.mono
        } else if fuente == SANS {
            &self.typography.sans
        } else {
            fuente
        }
    }

    pub fn font_size(&self, size: f64) -> f64 {
        size * self.typography.scale
    }

    pub fn add(&mut self, pieza: impl Into<String>) {
        self.partes.push(pieza.into());
    }

    #[allow(clippy::too_many_arguments)]
    pub fn t(
        &mut self,
        x: f64,
        y: f64,
        texto: &str,
        size: f64,
        peso: u16,
        color: &str,
        ancla: &str,
        fuente: &str,
    ) {
        self.t_interno(x, y, texto, size, peso, color, ancla, fuente, None);
    }

    /// Igual que [`Self::t`], pero con un borde del color de fondo (`paint-order="stroke fill"`)
    /// para que el texto siga siendo legible al superponerse con círculos, contornos o líneas.
    #[allow(clippy::too_many_arguments)]
    pub fn t_halo(
        &mut self,
        x: f64,
        y: f64,
        texto: &str,
        size: f64,
        peso: u16,
        color: &str,
        ancla: &str,
        fuente: &str,
        grosor_halo: f64,
    ) {
        self.t_interno(
            x,
            y,
            texto,
            size,
            peso,
            color,
            ancla,
            fuente,
            Some(grosor_halo),
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn t_interno(
        &mut self,
        x: f64,
        y: f64,
        texto: &str,
        size: f64,
        peso: u16,
        color: &str,
        ancla: &str,
        fuente: &str,
        grosor_halo: Option<f64>,
    ) {
        let fam = self.resolver_fuente(fuente).to_string();
        let sz = self.font_size(size);
        let fill = self.pal.color(color).to_string();
        let halo = match grosor_halo {
            Some(w) if w > 0.0 => format!(
                r#" paint-order="stroke fill" stroke="{}" stroke-width="{}" stroke-linejoin="round""#,
                self.pal.background,
                fmt_num_clean(w)
            ),
            _ => String::new(),
        };
        let texto_enmascarado;
        let texto = if !texto.chars().any(es_marca) && !self.ctx.numeros_en_blanco.is_empty() {
            if let Some(m) = ocultar_numeros_en_blanco(&self.ctx.numeros_en_blanco, texto) {
                texto_enmascarado = m;
                texto_enmascarado.as_str()
            } else {
                texto
            }
        } else {
            texto
        };
        if !texto.chars().any(es_marca) {
            self.add(format!(
                r#"<text x="{x:.1}" y="{y:.1}" text-anchor="{ancla}" font-family="{fam}" font-size="{}" font-weight="{peso}" fill="{fill}"{halo}>{}</text>"#,
                fmt_num_clean(sz),
                esc(texto)
            ));
            return;
        }
        // Con valores en blanco: el texto en tramos; cada valor en blanco es un renglón para
        // completar del ancho que tendría (al menos dos caracteres), y el resto se escribe igual.
        let mut tramos: Vec<(String, bool)> = Vec::new();
        let mut actual = String::new();
        let mut en_blanco = false;
        for ch in texto.chars() {
            match ch {
                BLANCO_TEXTO | BLANCO_ESCALAR => {
                    if !actual.is_empty() {
                        tramos.push((std::mem::take(&mut actual), en_blanco));
                    }
                    en_blanco = true;
                }
                BLANCO_FIN => {
                    tramos.push((std::mem::take(&mut actual), true));
                    en_blanco = false;
                }
                _ => actual.push(ch),
            }
        }
        if !actual.is_empty() {
            tramos.push((actual, en_blanco));
        }
        let minimo = self.ancho_texto("000", size);
        let anchos: Vec<f64> = tramos
            .iter()
            .map(|(t, b)| {
                if *b {
                    self.ancho_texto(t, size).max(minimo)
                } else {
                    self.ancho_texto(t, size)
                }
            })
            .collect();
        let total: f64 = anchos.iter().sum();
        let mut xi = match ancla {
            "middle" => x - total / 2.0,
            "end" => x - total,
            _ => x,
        };
        for ((t, blanco), w) in tramos.iter().zip(anchos) {
            if *blanco {
                self.vacio(xi + 1.0, xi + w - 1.0, y + 1.0);
            } else {
                self.add(format!(
                    r#"<text x="{xi:.1}" y="{y:.1}" text-anchor="start" font-family="{fam}" font-size="{}" font-weight="{peso}" fill="{fill}"{halo} xml:space="preserve">{}</text>"#,
                    fmt_num_clean(sz),
                    esc(t)
                ));
            }
            xi += w;
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn r(&mut self, x: f64, y: f64, w: f64, h: f64, relleno: &str, trazo: f64, rx: f64) {
        self.add(format!(
            r#"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="{}" fill="{}" stroke="{}" stroke-width="{}"/>"#,
            fmt_num_clean(rx),
            self.pal.color(relleno),
            self.pal.stroke_main,
            fmt_num_clean(trazo)
        ));
    }

    #[allow(clippy::too_many_arguments)]
    pub fn linea(
        &mut self,
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        color: &str,
        ancho: f64,
        flecha: Option<&str>,
        guiones: &str,
    ) {
        let marca = match flecha {
            Some(f) if !f.is_empty() => {
                format!(r#" marker-end="url(#flecha-{f}-{})""#, self.sufijo)
            }
            _ => String::new(),
        };
        let dash = if guiones.is_empty() {
            String::new()
        } else {
            format!(r#" stroke-dasharray="{guiones}""#)
        };
        self.add(format!(
            r#"<line x1="{x1:.1}" y1="{y1:.1}" x2="{x2:.1}" y2="{y2:.1}" stroke="{}" stroke-width="{}"{dash}{marca}/>"#,
            self.pal.color(color),
            fmt_num_clean(ancho)
        ));
    }

    pub fn vacio(&mut self, x1: f64, x2: f64, y: f64) {
        self.linea(x1, y, x2, y, "strokeMuted", 1.0, None, "3 2");
    }

    pub fn ruta(&mut self, puntos: &[Punto]) {
        if puntos.is_empty() {
            return;
        }
        let camino: String = puntos
            .iter()
            .map(|(x, y)| format!("{x:.1} {y:.1}"))
            .collect::<Vec<_>>()
            .join(" L ");
        self.add(format!(
            r#"<path d="M {camino}" fill="none" stroke="{}" stroke-width="1.6" marker-end="url(#flecha-main-{})"/>"#,
            self.pal.accent_primary, self.sufijo
        ));
    }

    pub fn punto(&mut self, x: f64, y: f64, color: &str, radio: f64) {
        self.add(format!(
            r#"<circle cx="{x:.1}" cy="{y:.1}" r="{}" fill="{}"/>"#,
            fmt_num_clean(radio),
            self.pal.color(color)
        ));
    }

    pub fn null(&mut self, x: f64, y: f64) {
        self.linea(x, y - 10.0, x, y + 10.0, "strokeMain", 2.0, None, "");
        self.linea(
            x + 5.0,
            y - 6.0,
            x + 5.0,
            y + 6.0,
            "strokeMain",
            1.5,
            None,
            "",
        );
        self.t(
            x + 12.0,
            y + 4.0,
            "NULL",
            10.0,
            700,
            "textMuted",
            "start",
            MONO,
        );
    }
}

/// Título y subtítulo estándar; devuelve `y` donde empieza el contenido.
pub fn encabezado(c: &mut Lienzo, bloque: &Bloque, extra: &str) -> f64 {
    let titulo = str_opt(bloque, "title");
    let subtitulo = str_opt(bloque, "subtitle");
    if titulo.is_none() && subtitulo.is_none() && extra.is_empty() {
        return 0.0;
    }
    if let Some(t) = titulo {
        c.t(0.0, 16.0, t, 14.0, 700, "textMain", "start", SANS);
        c.ancho_min = c
            .ancho_min
            .max(t.chars().count() as f64 * 8.6 * c.ctx.escala_tipografia);
    }
    let mut partes = Vec::new();
    if let Some(s) = subtitulo {
        partes.push(s);
    }
    if !extra.is_empty() {
        partes.push(extra);
    }
    if !partes.is_empty() {
        let texto = partes.join(" | ");
        let y = if titulo.is_some() { 32.0 } else { 14.0 };
        c.t(0.0, y, &texto, 10.5, 400, "textMuted", "start", MONO);
        c.ancho_min = c
            .ancho_min
            .max(texto.chars().count() as f64 * 6.4 * c.ctx.escala_tipografia);
    }
    if titulo.is_some() {
        40.0
    } else {
        22.0
    }
}

/// Parsea YAML o JSON en una lista de bloques (admite bloque único, lista o `{blocks: [...]}`).
pub fn leer_bloques(texto: &str) -> Result<Vec<Bloque>, ErrorDiagrama> {
    Ok(leer_bloques_con_span(texto)?
        .into_iter()
        .map(|b| b.bloque)
        .collect())
}

type EntradaDisposicion = (DisponerFn, Option<(RutasAutoFn, &'static str)>);

/// Registro de renderizadores por nombre de `type`.
#[derive(Default)]
pub struct Registro {
    mapa: BTreeMap<&'static str, RenderFn>,
    dominios: BTreeMap<&'static str, &'static str>,
    calificados: BTreeMap<String, &'static str>,
    dominio_actual: Option<&'static str>,
    pagina: Option<(MedirPaginaFn, ComponerPaginaFn)>,
    disposiciones: BTreeMap<&'static str, EntradaDisposicion>,
    esquemas: BTreeMap<&'static str, EsquemaTipo>,
    proyectores: BTreeMap<&'static str, ProyectorFn>,
}

impl Registro {
    pub fn new() -> Self {
        Self::default()
    }

    /// Ejecuta `f` asociando al dominio `dominio` todos los tipos registrados dentro del bloque.
    /// Cada tipo queda accesible tanto por su identificador calificado (`dominio/tipo`) como por
    /// su alias plano retrocompatible (`tipo`).
    pub fn en_dominio(&mut self, dominio: &'static str, f: impl FnOnce(&mut Self)) {
        let anterior = self.dominio_actual.replace(dominio);
        f(self);
        self.dominio_actual = anterior;
    }

    pub fn registrar(&mut self, tipo: &'static str, f: RenderFn) {
        self.mapa.insert(tipo, f);
        if let Some(dom) = self.dominio_actual {
            self.dominios.insert(tipo, dom);
            self.calificados.insert(format!("{dom}/{tipo}"), tipo);
        }
    }

    /// Resuelve un identificador de tipo (alias plano como `"array"` o calificado como
    /// `"cs/array"`) a la clave registrada en el mapa interno.
    pub fn resolver_tipo(&self, tipo: &str) -> Option<&'static str> {
        if let Some((&k, _)) = self.mapa.get_key_value(tipo) {
            return Some(k);
        }
        self.calificados.get(tipo).copied()
    }

    /// Devuelve el identificador calificado `dominio/tipo` de un tipo registrado, si pertenece a un dominio.
    pub fn nombre_calificado(&self, tipo: &str) -> Option<String> {
        let alias = self.resolver_tipo(tipo)?;
        let dom = self.dominios.get(alias)?;
        Some(format!("{dom}/{alias}"))
    }

    /// Pares `(calificado, alias)` ordenados alfabéticamente para todos los tipos registrados.
    pub fn tipos_calificados(&self) -> Vec<(String, &'static str)> {
        self.mapa
            .keys()
            .map(|&alias| {
                let cal = match self.dominios.get(alias) {
                    Some(&dom) => format!("{dom}/{alias}"),
                    None => alias.to_string(),
                };
                (cal, alias)
            })
            .collect()
    }

    /// Registra un motor de disposición automática (`dibu layout`) para un tipo.
    pub fn registrar_disposicion(
        &mut self,
        tipo: &'static str,
        disponer: DisponerFn,
        rutas: Option<(RutasAutoFn, &'static str)>,
    ) {
        self.disposiciones.insert(tipo, (disponer, rutas));
    }

    /// Calcula las posiciones automáticas de un bloque si su `type` tiene disposición registrada.
    pub fn disponer(
        &self,
        bloque: &Bloque,
        todas: bool,
    ) -> Result<Option<DisposicionResultado>, ErrorDiagrama> {
        let Some(tipo_raw) = bloque.get("type").and_then(Value::as_str) else {
            return Ok(None);
        };
        let Some(tipo) = self.resolver_tipo(tipo_raw) else {
            return Ok(None);
        };
        let Some(&(disponer, rutas)) = self.disposiciones.get(tipo) else {
            return Ok(None);
        };
        let posiciones = disponer(bloque, todas)?;
        let (lineas, ruta) = match rutas {
            Some((f, r)) => (f(bloque, todas)?, r),
            None => (Vec::new(), ""),
        };
        Ok(Some((posiciones, lineas, ruta)))
    }

    /// Habilita el modo de página completa (`page`).
    pub fn registrar_pagina(&mut self, medir: MedirPaginaFn, componer: ComponerPaginaFn) {
        self.pagina = Some((medir, componer));
    }

    /// ¿Esta compilación tiene el modo de página completa?
    pub fn tiene_pagina(&self) -> bool {
        self.pagina.is_some()
    }

    pub fn tipos(&self) -> Vec<&'static str> {
        self.mapa.keys().copied().collect()
    }

    pub fn contiene(&self, tipo: &str) -> bool {
        self.resolver_tipo(tipo).is_some()
    }

    /// Registra el descriptor de esquema para un tipo de diagrama.
    pub fn registrar_esquema(&mut self, esquema: EsquemaTipo) {
        self.esquemas.insert(esquema.tipo, esquema);
    }

    /// Registra una lista estática de descriptores de esquema.
    pub fn registrar_esquemas(&mut self, esquemas: &[EsquemaTipo]) {
        for &e in esquemas {
            self.registrar_esquema(e);
        }
    }

    pub fn esquema(&self, tipo: &str) -> Option<&EsquemaTipo> {
        let alias = self.resolver_tipo(tipo)?;
        self.esquemas.get(alias)
    }

    pub fn esquemas(&self) -> impl Iterator<Item = &EsquemaTipo> {
        self.esquemas.values()
    }

    /// Registra un proyector (`fromModel`) para el tipo `tipo`.
    pub fn registrar_proyector(&mut self, tipo: &'static str, f: ProyectorFn) {
        self.proyectores.insert(tipo, f);
    }

    /// Ejecuta el proyector registrado para `tipo` sobre `modelo` y `params`.
    pub fn proyectar(
        &self,
        tipo: &str,
        modelo: &Value,
        params: &Bloque,
        bloque: &Bloque,
    ) -> Result<Bloque, ErrorDiagrama> {
        let canon = self
            .resolver_tipo(tipo)
            .ok_or_else(|| ErrorDiagrama::new(format!("tipo de bloque no soportado: {tipo:?}")))?;
        let f = self.proyectores.get(canon).ok_or_else(|| {
            ErrorDiagrama::new(format!(
                "el tipo '{canon}' no tiene un proyector fromModel registrado"
            ))
        })?;
        f(modelo, params, bloque)
    }

    /// Parsea y expande un texto YAML/JSON (resolviendo `defaults`, `defs`, `$ref`, `extends`,
    /// `type: defs` y `fromModel`) con definiciones externas opcionales.
    pub fn expandir_texto(
        &self,
        texto: &str,
        defs_externos: Option<&Bloque>,
    ) -> Result<DocumentoExpandido, ErrorDiagrama> {
        let doc = leer_documento_con_span(texto)?;
        expandir_documento(&doc, defs_externos, Some(self))
    }

    /// Valida un bloque contra su esquema registrado y devuelve errores/avisos.
    pub fn validar(&self, bloque: &Bloque) -> Vec<Aviso> {
        esquema::validar_bloque(self, bloque)
    }

    /// Valida un bloque con spans, adjuntando `línea:columna` a cada aviso.
    pub fn validar_con_span(&self, item: &BloqueConSpan) -> Vec<Aviso> {
        esquema::validar_bloque_con_span(self, item)
    }

    pub fn renderizar(&self, bloque: &Bloque, tinta: bool) -> Result<String, ErrorDiagrama> {
        self.renderizar_con_tema(bloque, &Theme::para_tinta(tinta))
    }

    pub fn renderizar_con_tema(
        &self,
        bloque: &Bloque,
        tema_base: &Theme,
    ) -> Result<String, ErrorDiagrama> {
        // Un bloque que no pasó por `leer_bloques` (JSON de la API) también admite `X.blank`.
        let normalizado;
        let bloque = if bloque.values().any(contiene_sufijo_blanco) {
            normalizado = match normalizar_blancos(Value::Object(bloque.clone())) {
                Value::Object(m) => m,
                _ => unreachable!("normalizar un objeto da un objeto"),
            };
            &normalizado
        } else {
            bloque
        };
        let raiz = Value::Object(bloque.clone());
        let mut blancos = Vec::new();
        rutas_en_blanco(&raiz, "", &mut blancos);
        if blancos.is_empty() {
            return self
                .renderizar_interno(bloque, tema_base, None)
                .map(|(svg, _)| svg);
        }
        // Con valores en blanco, cada uno tiene que cambiar el dibujo: si sin su marca sale igual,
        // el diagrama no lo dibuja en blanco (lo calcula y lo muestra con otro formato, o no lo
        // muestra), y se avisa en lugar de dejar la respuesta a la vista.
        let sin_marca = |ruta: &str| -> Bloque {
            let mut v = raiz.clone();
            if let Some(x) = v.pointer_mut(ruta) {
                *x = plano(x).into_owned();
            }
            match v {
                Value::Object(m) => m,
                _ => unreachable!(),
            }
        };
        let (svg, sufijo) = match self.renderizar_interno(bloque, tema_base, None) {
            Ok(r) => r,
            Err(e) => {
                for ruta in &blancos {
                    if self
                        .renderizar_interno(&sin_marca(ruta), tema_base, None)
                        .is_ok()
                    {
                        return Err(ErrorDiagrama::new(format!(
                            "{}: este diagrama no admite un valor en blanco ahí ({})",
                            ruta_legible(ruta),
                            sin_marcas(&e.0)
                        )));
                    }
                }
                let mut err = ErrorDiagrama::new(sin_marcas(&e.0));
                err.1 = e.1;
                return Err(err);
            }
        };
        // Lo que deja un valor en blanco en el SVG: un renglón para completar o `____`.
        let huellas = |svg: &str| {
            svg.matches(r#"stroke-dasharray="3 2""#).count() + svg.matches("____").count()
        };
        for ruta in &blancos {
            if let Ok((otro, _)) =
                self.renderizar_interno(&sin_marca(ruta), tema_base, Some(&sufijo))
            {
                if otro == svg {
                    return Err(ErrorDiagrama::new(format!(
                        "{}: este diagrama no dibuja ese valor como texto, así que no se puede dejar en blanco",
                        ruta_legible(ruta)
                    )));
                }
                // Cambió el dibujo sin dejar un renglón: el campo leyó otro valor.
                if huellas(&svg) <= huellas(&otro) {
                    return Err(ErrorDiagrama::new(format!(
                        "{}: este diagrama no admite un valor en blanco ahí",
                        ruta_legible(ruta)
                    )));
                }
            }
        }
        Ok(svg)
    }

    /// El render, sin verificar los valores en blanco; devuelve también el sufijo de los `id`.
    fn renderizar_interno(
        &self,
        bloque: &Bloque,
        tema_base: &Theme,
        sufijo_fijo: Option<&str>,
    ) -> Result<(String, String), ErrorDiagrama> {
        let mut numeros_en_blanco = Vec::new();
        for val in bloque.values() {
            recolectar_numeros_en_blanco(val, &mut numeros_en_blanco);
        }
        let tipo_raw = bloque
            .get("type")
            .and_then(Value::as_str)
            .ok_or_else(|| ErrorDiagrama::new("el bloque tiene que tener 'type'"))?;
        let tipo = self.resolver_tipo(tipo_raw).ok_or_else(|| {
            ErrorDiagrama::new(format!(
                "tipo de bloque no soportado: {tipo_raw:?} (disponibles: {})",
                self.tipos().join(", ")
            ))
        })?;
        // Si el bloque usa un nombre calificado (`dominio/tipo`), normalizamos `type` al alias
        // interno para garantizar salida SVG idéntica byte a byte.
        let bloque_norm;
        let bloque = if tipo_raw != tipo {
            let mut copia = bloque.clone();
            copia.insert("type".into(), Value::String(tipo.to_string()));
            bloque_norm = copia;
            &bloque_norm
        } else {
            bloque
        };
        let render_fn = self.mapa.get(tipo).expect("tipo resuelto presente en mapa");
        let tema = if let Some(val) = bloque.get("theme") {
            Theme::from_value(val, tema_base)?
        } else if let Some(ink_saver) = bloque.get("inkSaver").and_then(Value::as_bool) {
            let mut t = Theme::para_tinta(ink_saver);
            t.typography = tema_base.typography.clone();
            t
        } else {
            tema_base.clone()
        };
        let canon = serde_json::to_string(bloque).unwrap_or_default();
        let sufijo = if let Some(s) = sufijo_fijo {
            s.to_string()
        } else if tema.es_default_clasico() {
            sha1_hex(canon.as_bytes())[..8].to_string()
        } else {
            let mut entrada = canon;
            entrada.push('|');
            entrada.push_str(&tema.huella());
            sha1_hex(entrada.as_bytes())[..8].to_string()
        };
        if pide_pagina(bloque) {
            return self.renderizar_pagina(
                bloque,
                tipo,
                render_fn,
                &tema,
                sufijo,
                numeros_en_blanco,
            );
        }
        let ctx = ContextoRender::para_tema(&tema, None, numeros_en_blanco);
        let mut lienzo = Lienzo::con_contexto(&tema, sufijo.clone(), ctx);
        let (ancho_raw, alto) = render_fn(&mut lienzo, bloque)?;
        if !ancho_raw.is_finite() || !alto.is_finite() || ancho_raw < 0.0 || alto < 0.0 {
            return Err(ErrorDiagrama::new(format!(
                "{tipo}: dimensiones de SVG inválidas ({ancho_raw}×{alto})"
            )));
        }
        let ancho = ancho_raw.max(lienzo.ancho_min);
        if !ancho.is_finite() || ancho < 0.0 {
            return Err(ErrorDiagrama::new(format!(
                "{tipo}: dimensiones de SVG inválidas ({ancho}×{alto})"
            )));
        }
        let m = 8.0_f64;
        let w_f = (ancho + 2.0 * m).ceil();
        let h_f = (alto + 2.0 * m).ceil();
        if !w_f.is_finite()
            || !h_f.is_finite()
            || w_f <= 0.0
            || h_f <= 0.0
            || w_f > MAX_SVG_DIM
            || h_f > MAX_SVG_DIM
        {
            return Err(ErrorDiagrama::new(format!(
                "{tipo}: dimensiones de SVG fuera de rango ({w_f}×{h_f})"
            )));
        }
        let w = w_f as i64;
        let h = h_f as i64;
        let mi = m as i64;
        let aria = bloque
            .get("title")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .unwrap_or(tipo);
        let defs = format!(
            r#"<defs><marker id="flecha-main-{sufijo}" viewBox="0 0 10 10" refX="8.5" refY="5" markerWidth="6.5" markerHeight="6.5" orient="auto-start-reverse"><path d="M 0 1.5 L 9 5 L 0 8.5 z" fill="{}"/></marker><marker id="flecha-sub-{sufijo}" viewBox="0 0 10 10" refX="8.5" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse"><path d="M 0 1.5 L 9 5 L 0 8.5 z" fill="{}"/></marker></defs>"#,
            tema.colors.accent_primary, tema.colors.stroke_sub
        );
        let mut svg = String::with_capacity(512 + lienzo.partes.len() * 80);
        let _ = write!(
            &mut svg,
            r#"<svg xmlns="http://www.w3.org/2000/svg" class="estructura" width="{w}" height="{h}" viewBox="{neg_m} {neg_m} {w} {h}" role="img" aria-label="{}">{defs}<rect x="{neg_m}" y="{neg_m}" width="{w}" height="{h}" fill="{}"/>"#,
            esc(aria),
            tema.colors.background,
            neg_m = -mi
        );
        for p in &lienzo.partes {
            svg.push_str(p);
        }
        svg.push_str("</svg>");
        Ok((svg, sufijo))
    }

    /// Un bloque con `page`: el diagrama (sin su título, que va al cajetín) en el área de dibujo
    /// de una hoja de tamaño físico.
    fn renderizar_pagina(
        &self,
        bloque: &Bloque,
        tipo: &str,
        render_fn: &RenderFn,
        tema: &Theme,
        sufijo: String,
        numeros_en_blanco: Vec<f64>,
    ) -> Result<(String, String), ErrorDiagrama> {
        let Some((medir, componer)) = self.pagina else {
            return Err(ErrorDiagrama::new(
                "el modo de página completa ('page') no está en esta versión de dibu: usá la CLI",
            ));
        };
        let pagina = medir(bloque)?;
        let mut interno = bloque.clone();
        for clave in ["title", "subtitle", "page"] {
            interno.remove(clave);
        }
        let ctx_contenido = ContextoRender::para_tema(
            tema,
            Some((pagina.area.2, pagina.area.3)),
            numeros_en_blanco.clone(),
        );
        let mut contenido = Lienzo::con_contexto(tema, sufijo.clone(), ctx_contenido);
        let (ancho, alto) = render_fn(&mut contenido, &interno)?;
        let ancho = ancho.max(contenido.ancho_min);
        if !ancho.is_finite()
            || !alto.is_finite()
            || ancho < 0.0
            || alto < 0.0
            || ancho > MAX_SVG_DIM
            || alto > MAX_SVG_DIM
        {
            return Err(ErrorDiagrama::new(format!(
                "{tipo}: dimensiones de SVG inválidas ({ancho}×{alto})"
            )));
        }
        let ctx_hoja = ContextoRender::para_tema(tema, None, numeros_en_blanco);
        let mut hoja = Lienzo::con_contexto(tema, sufijo.clone(), ctx_hoja);
        componer(&mut hoja, bloque, &pagina, contenido, (ancho, alto))?;
        let aria = bloque
            .get("title")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .unwrap_or(tipo);
        let defs = format!(
            r#"<defs><marker id="flecha-main-{sufijo}" viewBox="0 0 10 10" refX="8.5" refY="5" markerWidth="6.5" markerHeight="6.5" orient="auto-start-reverse"><path d="M 0 1.5 L 9 5 L 0 8.5 z" fill="{}"/></marker><marker id="flecha-sub-{sufijo}" viewBox="0 0 10 10" refX="8.5" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse"><path d="M 0 1.5 L 9 5 L 0 8.5 z" fill="{}"/></marker></defs>"#,
            tema.colors.accent_primary, tema.colors.stroke_sub
        );
        let (w, h) = (
            fmt_num_clean((pagina.ancho * 100.0).round() / 100.0),
            fmt_num_clean((pagina.alto * 100.0).round() / 100.0),
        );
        let mut svg = String::with_capacity(512 + hoja.partes.len() * 80);
        let _ = write!(
            &mut svg,
            r#"<svg xmlns="http://www.w3.org/2000/svg" class="estructura pagina" width="{}mm" height="{}mm" viewBox="0 0 {w} {h}" role="img" aria-label="{}">{defs}<rect x="0" y="0" width="{w}" height="{h}" fill="{}"/>"#,
            fmt_num_clean(pagina.ancho_mm),
            fmt_num_clean(pagina.alto_mm),
            esc(aria),
            tema.colors.background,
        );
        for p in &hoja.partes {
            svg.push_str(p);
        }
        svg.push_str("</svg>");
        Ok((svg, sufijo))
    }

    pub fn renderizar_bloque_markdown(
        &self,
        cuerpo: &str,
        tinta: bool,
    ) -> Result<String, ErrorDiagrama> {
        self.renderizar_bloque_markdown_con_tema(cuerpo, &Theme::para_tinta(tinta))
    }

    pub fn renderizar_bloque_markdown_con_tema(
        &self,
        cuerpo: &str,
        tema_base: &Theme,
    ) -> Result<String, ErrorDiagrama> {
        let exp = self.expandir_texto(cuerpo, None)?;
        let mut svgs = Vec::with_capacity(exp.bloques.len());
        for item in &exp.bloques {
            let svg = self
                .renderizar_con_tema(&item.bloque, tema_base)
                .map_err(|e| item.ubicar_error(e))?;
            svgs.push(svg);
        }
        apilar_svgs(&svgs)
    }
}

fn extraer_attr_int(svg: &str, nombre: &str) -> Result<i64, ErrorDiagrama> {
    let patron = format!(r#"{nombre}=""#);
    let idx = svg
        .find(&patron)
        .ok_or_else(|| ErrorDiagrama::new(format!("el SVG no tiene {nombre}")))?;
    let resto = &svg[idx + patron.len()..];
    let fin = resto
        .find('"')
        .ok_or_else(|| ErrorDiagrama::new(format!("atributo {nombre} mal formado")))?;
    resto[..fin]
        .parse::<i64>()
        .map_err(|_| ErrorDiagrama::new(format!("atributo {nombre} no es entero")))
}

/// Apila múltiples SVGs verticalmente con separación de 8px (idéntico a `alucarD`).
pub fn apilar_svgs(svgs: &[String]) -> Result<String, ErrorDiagrama> {
    if svgs.is_empty() {
        return Err(ErrorDiagrama::new("no hay bloques para renderizar"));
    }
    if svgs.len() == 1 {
        let w = extraer_attr_int(&svgs[0], "width")?;
        let h = extraer_attr_int(&svgs[0], "height")?;
        if w <= 0 || h <= 0 || w > MAX_SVG_DIM_I64 || h > MAX_SVG_DIM_I64 {
            return Err(ErrorDiagrama::new(format!(
                "dimensiones de SVG inválidas ({w}×{h})"
            )));
        }
        return Ok(svgs[0].clone());
    }
    let mut ancho: i64 = 0;
    let mut y: i64 = 0;
    let mut partes = Vec::with_capacity(svgs.len());
    for svg in svgs {
        let w = extraer_attr_int(svg, "width")?;
        let h = extraer_attr_int(svg, "height")?;
        if w <= 0 || h <= 0 || w > MAX_SVG_DIM_I64 || h > MAX_SVG_DIM_I64 {
            return Err(ErrorDiagrama::new(format!(
                "dimensiones de SVG inválidas al apilar ({w}×{h})"
            )));
        }
        partes.push(svg.replacen("<svg ", &format!(r#"<svg x="0" y="{y}" "#), 1));
        ancho = ancho.max(w);
        y = y
            .checked_add(h)
            .and_then(|v| v.checked_add(8))
            .ok_or_else(|| ErrorDiagrama::new("desbordamiento de altura al apilar SVGs"))?;
    }
    let alto = y.checked_sub(8).unwrap_or(0).max(0);
    if alto > MAX_SVG_DIM_I64 {
        return Err(ErrorDiagrama::new("altura total apilada fuera de rango"));
    }
    Ok(format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{ancho}" height="{alto}" viewBox="0 0 {ancho} {alto}">{}</svg>"#,
        partes.concat()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nombre_svg_coincide_con_sha1_del_cuerpo_recortado() {
        let n1 = nombre_svg("type: array\nvalues: [1, 2]\n");
        let n2 = nombre_svg("  \ntype: array\nvalues: [1, 2]\n  ");
        assert_eq!(n1, n2);
        assert!(n1.starts_with("estructura-"));
        assert!(n1.ends_with(".svg"));
        assert_eq!(n1.len(), "estructura-".len() + 12 + ".svg".len());
    }

    #[test]
    fn leer_bloques_acepta_objeto_lista_y_blocks() {
        assert_eq!(leer_bloques("type: array\nvalues: [1]").unwrap().len(), 1);
        assert_eq!(
            leer_bloques("- type: array\n- type: stack").unwrap().len(),
            2
        );
        assert_eq!(
            leer_bloques("blocks:\n  - type: array\n  - type: tree")
                .unwrap()
                .len(),
            2
        );
    }

    #[test]
    fn escape_xml_basico() {
        assert_eq!(
            esc("a < b & c > \"d\""),
            "a &lt; b &amp; c &gt; &quot;d&quot;"
        );
    }

    #[test]
    fn escape_xml_filtra_c0_y_nonchars() {
        let entrada = "a\x00\x01\x08\x0b\x0c\x0e\x1fb\u{fffe}c\u{ffff}d\t\n\re";
        assert_eq!(esc(entrada), "abcd\t\n\re");
    }

    #[test]
    fn leer_bloques_acepta_bom_utf8() {
        let bloques = leer_bloques("\u{feff}type: array\nvalues: [1, 2]\n").unwrap();
        assert_eq!(bloques.len(), 1);
        assert_eq!(bloques[0]["type"], "array");
    }

    #[test]
    fn renderizar_rechaza_dimensiones_invalidas_o_desbordantes() {
        let mut reg = Registro::new();
        reg.registrar("nan_w", |_, _| Ok((f64::NAN, 10.0)));
        reg.registrar("inf_h", |_, _| Ok((10.0, f64::INFINITY)));
        reg.registrar("neg_h", |_, _| Ok((100.0, -50.0)));
        reg.registrar("huge_h", |_, _| Ok((100.0, 1e30)));
        for t in ["nan_w", "inf_h", "neg_h", "huge_h"] {
            let mut b = Bloque::new();
            b.insert("type".into(), Value::String(t.into()));
            assert!(reg.renderizar(&b, true).is_err(), "{t} debía fallar");
        }
    }

    #[test]
    fn apilar_svgs_rechaza_overflow_i64_sin_panic() {
        let s1 = format!(r#"<svg width="100" height="{}"></svg>"#, i64::MAX);
        let s2 = r#"<svg width="100" height="20"></svg>"#.to_string();
        assert!(apilar_svgs(&[s1.clone(), s2]).is_err());
        assert!(apilar_svgs(&[s1]).is_err());
    }
}
