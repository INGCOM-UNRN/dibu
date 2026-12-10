//! Primitivas de simbología industrial ISA-5.1 e ISO 10628 compartidas entre `instrumentation`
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

// --------------------------------------------------------------------------- ISO 10628

/// Dibuja un tanque ISO 10628 (`tank`) centrado en `(x, y)` de tamaño `w × h`:
/// abierto (en U) si `abierto` es `true`, o con techo cónico si `false`.
pub fn tanque_iso(c: &mut Lienzo, x: f64, y: f64, w: f64, h: f64, abierto: bool, grosor: f64) {
    let (izq, der, arr, aba) = (x - w / 2.0, x + w / 2.0, y - h / 2.0, y + h / 2.0);
    let fondo = c.pal.background.clone();
    let trazo = format!(
        r#"stroke="{}" stroke-width="{}""#,
        c.pal.stroke_main,
        fmt_num_clean(grosor)
    );
    let d = if abierto {
        format!("M {izq:.1} {arr:.1} L {izq:.1} {aba:.1} L {der:.1} {aba:.1} L {der:.1} {arr:.1}")
    } else {
        let techo = h * 0.12;
        format!(
            "M {izq:.1} {:.1} L {izq:.1} {aba:.1} L {der:.1} {aba:.1} L {der:.1} {:.1} L {x:.1} {arr:.1} Z",
            arr + techo,
            arr + techo
        )
    };
    c.add(format!(r#"<path d="{d}" fill="{fondo}" {trazo}/>"#));
}

/// Dibuja el cuerpo de un recipiente ISO 10628 (`vessel` / `reactor` / `column`) con cabezales
/// semielípticos de radios `(rx, ry)`, centrado en `(x, y)` de tamaño `w × h`.
#[allow(clippy::too_many_arguments)]
pub fn recipiente_iso(
    c: &mut Lienzo,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    rx: f64,
    ry: f64,
    grosor: f64,
) {
    let (izq, arr) = (x - w / 2.0, y - h / 2.0);
    let fondo = c.pal.background.clone();
    let trazo = format!(
        r#"stroke="{}" stroke-width="{}""#,
        c.pal.stroke_main,
        fmt_num_clean(grosor)
    );
    c.add(format!(
        r#"<rect x="{izq:.1}" y="{arr:.1}" width="{w:.1}" height="{h:.1}" rx="{rx:.1}" ry="{ry:.1}" fill="{fondo}" {trazo}/>"#
    ));
}

/// Dibuja el cuerpo circular y la descarga tangencial superior de una bomba centrífuga
/// ISO 10628 (`pump`) centrada en `(x, y)` con radio `r` y longitud de descarga `largo_descarga`.
pub fn bomba_iso(c: &mut Lienzo, x: f64, y: f64, r: f64, largo_descarga: f64, grosor: f64) {
    let fondo = c.pal.background.clone();
    let trazo = format!(
        r#"stroke="{}" stroke-width="{}""#,
        c.pal.stroke_main,
        fmt_num_clean(grosor)
    );
    c.add(format!(
        r#"<circle cx="{x:.1}" cy="{y:.1}" r="{r:.1}" fill="{fondo}" {trazo}/>"#
    ));
    c.linea(
        x,
        y - r,
        x + largo_descarga,
        y - r,
        "strokeMain",
        grosor,
        None,
        "",
    );
}

/// Dibuja un intercambiador de calor compacto ISO 10628 (`heat_exchanger` circular con serpentín en Z)
/// centrado en `(x, y)` con radio `r`.
pub fn intercambiador_iso(c: &mut Lienzo, x: f64, y: f64, r: f64, grosor: f64) {
    let fondo = c.pal.background.clone();
    let trazo = format!(
        r#"stroke="{}" stroke-width="{}""#,
        c.pal.stroke_main,
        fmt_num_clean(grosor)
    );
    c.add(format!(
        r#"<circle cx="{x:.1}" cy="{y:.1}" r="{r:.1}" fill="{fondo}" {trazo}/>"#
    ));
    c.add(format!(
        r#"<path d="M {:.1} {y:.1} L {:.1} {y:.1} L {:.1} {:.1} L {:.1} {:.1} L {:.1} {y:.1} L {:.1} {y:.1}" fill="none" {trazo}/>"#,
        x - r,
        x - r * 0.5,
        x - r * 0.25,
        y - r * 0.45,
        x + r * 0.25,
        y + r * 0.45,
        x + r * 0.5,
        x + r
    ));
}

/// Dibuja un intercambiador de carcasa y tubos ISO 10628 (`heat_exchanger` P&ID) centrado en `(x, y)`.
#[allow(clippy::too_many_arguments)]
pub fn intercambiador_carcasa_tubos_iso(
    c: &mut Lienzo,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    tubos_derecha: bool,
    grosor: f64,
    grosor_fino: f64,
) {
    let (izq, der, arr, aba) = (x - w / 2.0, x + w / 2.0, y - h / 2.0, y + h / 2.0);
    let fondo = c.pal.background.clone();
    let trazo = format!(
        r#"stroke="{}" stroke-width="{}""#,
        c.pal.stroke_main,
        fmt_num_clean(grosor)
    );
    let fino = format!(
        r#"stroke="{}" stroke-width="{}""#,
        c.pal.stroke_main,
        fmt_num_clean(grosor_fino)
    );
    let canal = w * 0.16;
    let rr = h / 2.0;
    let (ya, yb) = (y - h * 0.22, y + h * 0.22);
    if tubos_derecha {
        c.add(format!(
            r#"<path d="M {der:.1} {arr:.1} L {:.1} {arr:.1} A {rr:.1} {rr:.1} 0 0 0 {:.1} {aba:.1} L {der:.1} {aba:.1} Z" fill="{fondo}" {trazo}/>"#,
            izq + rr,
            izq + rr
        ));
        c.add(format!(
            r#"<path d="M {:.1} {arr:.1} L {:.1} {aba:.1} M {der:.1} {y:.1} L {:.1} {y:.1}" fill="none" {trazo}/>"#,
            der - canal,
            der - canal,
            der - canal
        ));
        let xt = izq + rr * 0.9;
        c.add(format!(
            r#"<path d="M {:.1} {ya:.1} L {xt:.1} {ya:.1} A {:.1} {:.1} 0 0 0 {xt:.1} {yb:.1} L {:.1} {yb:.1}" fill="none" {fino}/>"#,
            der - canal,
            h * 0.22,
            h * 0.22,
            der - canal
        ));
    } else {
        c.add(format!(
            r#"<path d="M {izq:.1} {arr:.1} L {:.1} {arr:.1} A {rr:.1} {rr:.1} 0 0 1 {:.1} {aba:.1} L {izq:.1} {aba:.1} Z" fill="{fondo}" {trazo}/>"#,
            der - rr,
            der - rr
        ));
        c.add(format!(
            r#"<path d="M {:.1} {arr:.1} L {:.1} {aba:.1} M {izq:.1} {y:.1} L {:.1} {y:.1}" fill="none" {trazo}/>"#,
            izq + canal,
            izq + canal,
            izq + canal
        ));
        let xt = der - rr * 0.9;
        c.add(format!(
            r#"<path d="M {:.1} {ya:.1} L {xt:.1} {ya:.1} A {:.1} {:.1} 0 0 1 {xt:.1} {yb:.1} L {:.1} {yb:.1}" fill="none" {fino}/>"#,
            izq + canal,
            h * 0.22,
            h * 0.22,
            izq + canal
        ));
    }
}

/// Dibuja el cuerpo en moño de una válvula de dos vías ISO 10628 (`valve`) centrada en `(x, y)`
/// con semiancho `a` y semialto `b` (o rotada 90° si `vertical` es `true`).
pub fn valvula_monio_iso(
    c: &mut Lienzo,
    x: f64,
    y: f64,
    a: f64,
    b: f64,
    vertical: bool,
    grosor: f64,
) {
    let fondo = c.pal.background.clone();
    let trazo = format!(
        r#"stroke="{}" stroke-width="{}""#,
        c.pal.stroke_main,
        fmt_num_clean(grosor)
    );
    let d = if vertical {
        format!(
            "M {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} Z",
            x - b,
            y - a,
            x + b,
            y - a,
            x - b,
            y + a,
            x + b,
            y + a
        )
    } else {
        format!(
            "M {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} Z",
            x - a,
            y - b,
            x - a,
            y + b,
            x + a,
            y - b,
            x + a,
            y + b
        )
    };
    c.add(format!(r#"<path d="{d}" fill="{fondo}" {trazo}/>"#));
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

    #[test]
    fn simbolos_iso_10628_emiten_geometria_valida() {
        let mut c = Lienzo::new(crate::PALETA_TINTA, "t".into());
        tanque_iso(&mut c, 40.0, 40.0, 50.0, 60.0, false, 1.8);
        recipiente_iso(&mut c, 100.0, 40.0, 40.0, 70.0, 20.0, 10.0, 1.8);
        bomba_iso(&mut c, 160.0, 40.0, 15.0, 20.0, 1.8);
        intercambiador_iso(&mut c, 220.0, 40.0, 16.0, 1.8);
        intercambiador_carcasa_tubos_iso(&mut c, 280.0, 40.0, 60.0, 24.0, false, 1.8, 1.0);
        valvula_monio_iso(&mut c, 340.0, 40.0, 12.0, 7.0, false, 1.8);
        let s = c.partes.join("");
        assert!(s.contains("<path") && s.contains("<rect") && s.contains("<circle"));
    }
}
