//! Primitivas de simbología industrial ISA-5.1 compartidas entre `instrumentation`
//! (`dibu-control`) y `process` (`dibu-sheet`).

use crate::{fmt_num_clean, Lienzo};

/// Divide un tag ISA-5.1 (`"FT-101"`, `"PSHH 201A"`, `"PI IA-001"`) en `(letras, número)`.
pub fn partir_tag_isa(tag: &str) -> (String, String) {
    if let Some((a, b)) = tag.split_once(' ') {
        return (a.to_string(), b.trim().to_string());
    }
    if let Some((a, b)) = tag.split_once('-') {
        return (a.to_string(), b.to_string());
    }
    let idx = tag.find(|c: char| c.is_ascii_digit()).unwrap_or(tag.len());
    (tag[..idx].to_string(), tag[idx..].to_string())
}

/// Dibuja el contorno y la línea divisoria ISA-5.1 de una burbuja de instrumento en `(x, y)`
/// con radio `r`.
///
/// Soporta ubicaciones: `"field"`, `"panel"`, `"panel_back"`, `"dcs"`, `"plc"`,
/// `"computer"` y `"interlock"`.
pub fn burbuja_isa(
    c: &mut Lienzo,
    x: f64,
    y: f64,
    r: f64,
    ubicacion: &str,
    grosor_borde: f64,
    grosor_linea: f64,
) {
    let fondo = c.pal.background.clone();
    let trazo = format!(
        r#"stroke="{}" stroke-width="{}""#,
        c.pal.stroke_main,
        fmt_num_clean(grosor_borde)
    );
    match ubicacion {
        "dcs" | "plc" => {
            c.add(format!(
                r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" fill="{fondo}" {trazo}/>"#,
                x - r,
                y - r,
                2.0 * r,
                2.0 * r,
            ));
            if ubicacion == "plc" {
                c.add(format!(
                    r#"<path d="M {x:.1} {:.1} L {:.1} {y:.1} L {x:.1} {:.1} L {:.1} {y:.1} Z" fill="{fondo}" {trazo}/>"#,
                    y - r,
                    x + r,
                    y + r,
                    x - r,
                ));
            } else {
                c.add(format!(
                    r#"<circle cx="{x:.1}" cy="{y:.1}" r="{r:.1}" fill="{fondo}" {trazo}/>"#
                ));
            }
        }
        "computer" => {
            let mut d = String::from("M");
            for k in 0..6 {
                let ang = k as f64 * std::f64::consts::TAU / 6.0;
                d.push_str(&format!(
                    " {:.1} {:.1}",
                    x + r * ang.cos(),
                    y + r * ang.sin()
                ));
                if k < 5 {
                    d.push_str(" L");
                }
            }
            d.push_str(" Z");
            c.add(format!(r#"<path d="{d}" fill="{fondo}" {trazo}/>"#));
        }
        "interlock" => {
            c.add(format!(
                r#"<path d="M {x:.1} {:.1} L {:.1} {y:.1} L {x:.1} {:.1} L {:.1} {y:.1} Z" fill="{fondo}" {trazo}/>"#,
                y - r * 1.15,
                x + r * 1.15,
                y + r * 1.15,
                x - r * 1.15,
            ));
        }
        _ => {
            c.add(format!(
                r#"<circle cx="{x:.1}" cy="{y:.1}" r="{r:.1}" fill="{fondo}" {trazo}/>"#
            ));
        }
    }
    match ubicacion {
        "panel" | "dcs" | "computer" => {
            c.linea(x - r, y, x + r, y, "strokeMain", grosor_linea, None, "");
        }
        "panel_back" => {
            c.linea(x - r, y, x + r, y, "strokeMain", grosor_linea, None, "3 2");
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parte_tags_isa_estandar() {
        assert_eq!(partir_tag_isa("FT-101"), ("FT".into(), "101".into()));
        assert_eq!(partir_tag_isa("PSHH 201A"), ("PSHH".into(), "201A".into()));
        assert_eq!(partir_tag_isa("PI IA-001"), ("PI".into(), "IA-001".into()));
        assert_eq!(partir_tag_isa("TT051"), ("TT".into(), "051".into()));
    }

    #[test]
    fn burbuja_isa_emite_primitivas_por_ubicacion() {
        let mut c = Lienzo::new(crate::PALETA_TINTA, "t".into());
        burbuja_isa(&mut c, 50.0, 50.0, 14.0, "dcs", 1.4, 1.1);
        let s = c.partes.join("");
        assert!(s.contains("<rect") && s.contains("<circle") && s.contains("<line"));
    }
}
