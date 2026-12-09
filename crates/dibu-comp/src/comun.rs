//! Utilidades compartidas de `dibu-comp`: re-exporta `dibu_core::{lectura, tabla}` y agrega
//! campos de bits (`fila_bits`).

pub use dibu_core::lectura::*;
pub use dibu_core::tabla::*;
pub use dibu_core::{
    ancho_texto, bool_opt, encabezado, esc, fmt_num_clean, str_opt, valor_str, Bloque,
    ErrorDiagrama, Lienzo, Punto, MONO, SANS,
};

// ---------------------------------------------------------------------------
// Campos de bits
// ---------------------------------------------------------------------------

pub struct CampoBits<'a> {
    pub nombre: &'a str,
    pub bits: &'a str,
    pub relleno: &'a str,
    pub blanco: bool,
}

/// Dibuja una fila de bits agrupada en campos con su nombre arriba y el ancho abajo.
/// Devuelve (ancho, alto).
pub fn fila_bits(c: &mut Lienzo, x: f64, y: f64, campos: &[CampoBits<'_>], celda_w: f64) -> Punto {
    let h = 24.0;
    let mut cx = x;
    for campo in campos {
        let n = campo.bits.chars().count().max(1);
        let w = n as f64 * celda_w;
        c.t(
            cx + w / 2.0,
            y + 11.0,
            campo.nombre,
            10.5,
            700,
            "textSub",
            "middle",
            SANS,
        );
        for (i, b) in campo.bits.chars().enumerate() {
            let bx = cx + i as f64 * celda_w;
            c.r(bx, y + 16.0, celda_w, h, campo.relleno, 1.0, 0.0);
            if !campo.blanco {
                c.t(
                    bx + celda_w / 2.0,
                    y + 16.0 + h / 2.0 + 4.0,
                    &b.to_string(),
                    11.0,
                    600,
                    "textMain",
                    "middle",
                    MONO,
                );
            }
        }
        c.add(format!(
            r#"<rect x="{cx:.1}" y="{:.1}" width="{w:.1}" height="{h:.1}" fill="none" stroke="{}" stroke-width="2.2"/>"#,
            y + 16.0,
            c.pal.color("strokeMain")
        ));
        c.t(
            cx + w / 2.0,
            y + 16.0 + h + 13.0,
            &format!("{n} bit{}", if n == 1 { "" } else { "s" }),
            9.5,
            400,
            "textMuted",
            "middle",
            MONO,
        );
        cx += w;
    }
    (cx - x, 16.0 + h + 18.0)
}
