//! Exportación vectorial directa de SVG a PDF (`dibu render --format pdf`), preservando
//! dimensiones físicas exactas en milímetros (`A0`–`A6`).

use std::sync::OnceLock;

use svg2pdf::usvg::{fontdb, Options, Tree};
use svg2pdf::{ConversionOptions, PageOptions};

fn base_fuentes() -> &'static fontdb::Database {
    static DB: OnceLock<fontdb::Database> = OnceLock::new();
    DB.get_or_init(|| {
        let mut db = fontdb::Database::new();
        db.load_system_fonts();
        db
    })
}

/// Convierte un SVG generado por `dibu` en un documento PDF vectorial.
/// Respeta `width`/`height` en `mm` (por ejemplo `A4 = 297×210 mm`, `A3 = 420×297 mm`).
pub fn svg_a_pdf(svg: &str) -> Result<Vec<u8>, String> {
    let mut opt = Options {
        dpi: 96.0,
        ..Options::default()
    };
    opt.fontdb = std::sync::Arc::new(base_fuentes().clone());
    let tree = Tree::from_str(svg, &opt).map_err(|e| format!("SVG inválido para PDF: {e}"))?;
    svg2pdf::to_pdf(
        &tree,
        ConversionOptions::default(),
        PageOptions { dpi: 96.0 },
    )
    .map_err(|e| format!("error generando PDF: {e}"))
}
