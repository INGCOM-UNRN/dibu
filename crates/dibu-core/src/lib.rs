//! Núcleo de dibujo SVG y utilidades compartidas para todas las familias de diagramas de `dibu`.

#![warn(clippy::missing_safety_doc)]

use serde_json::Value;

pub mod arbol;
pub mod blancos;
pub mod composicion;
#[cfg(feature = "disposicion")]
pub mod disposicion;
pub mod esquema;
pub mod integridad;
pub mod lectura;
pub mod lienzo;
pub mod registro;
pub mod simbolos;
pub mod tabla;
pub mod theme;
pub mod yaml;

pub(crate) use blancos::marcar_json;
pub use blancos::{
    es_blanco, marcar_texto, normalizar_blancos, plano, plano_numerico, sin_marcas, BLANCO_ESCALAR,
    BLANCO_FIN, BLANCO_TEXTO,
};
pub use composicion::{
    expandir_documento, nombre_svg_canonico, DocumentoExpandido, DocumentoFuente, ProyectorFn,
};
pub use esquema::{Aviso, CampoEsquema, EsquemaTipo, NivelAviso, TipoValor};
pub use integridad::{validar_conjunto, OpcIntegridad};
pub use lienzo::{
    ancho_texto, avance_mono, bool_opt, encabezado, esc, fmt_num_clean, nombre_svg, sha1_hex,
    str_opt, valor_str, ContextoRender, Lienzo,
};
pub use registro::{
    alineacion_de_bloque, apilar_svgs, apilar_svgs_con_alineacion, leer_bloques, Alineacion,
    Registro,
};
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
pub(crate) const MAX_SVG_DIM_I64: i64 = 1_000_000;

pub type Punto = (f64, f64);
pub type Bloque = serde_json::Map<String, Value>;
pub type RenderFn = fn(&mut Lienzo, &Bloque) -> Result<Punto, ErrorDiagrama>;
pub type DiagnosticoFn = fn(&Bloque) -> Vec<esquema::Aviso>;
#[cfg(feature = "disposicion")]
pub type DisponerFn = fn(&Bloque, bool) -> Result<Vec<disposicion::Posicion>, ErrorDiagrama>;
#[cfg(feature = "disposicion")]
pub type RutasAutoFn = fn(&Bloque, bool) -> Result<Vec<usize>, ErrorDiagrama>;
#[cfg(feature = "disposicion")]
pub type DisposicionResultado = (Vec<disposicion::Posicion>, Vec<usize>, &'static str);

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

pub type MedirPaginaFn = fn(&Bloque) -> Result<Pagina, ErrorDiagrama>;
pub type ComponerPaginaFn =
    fn(&mut Lienzo, &Bloque, &Pagina, Lienzo, Punto) -> Result<(), ErrorDiagrama>;

/// ¿El bloque pide el modo de página completa?
pub fn pide_pagina(bloque: &Bloque) -> bool {
    !matches!(
        bloque.get("page"),
        None | Some(Value::Null) | Some(Value::Bool(false))
    )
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
