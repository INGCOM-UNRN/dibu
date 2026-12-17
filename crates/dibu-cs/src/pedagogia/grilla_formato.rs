//! Grilla de formateo de f-strings (`format_grid`): celdas de ancho fijo numeradas `1..width`,
//! diferenciando relleno, signo, dígitos y punto decimal, con llave inferior de alineación.

use super::color_acento;
use crate::common::{
    encabezado, es_truthy, texto, Bloque, ErrorDiagrama, Lienzo, Punto, MONO, SANS,
};
use serde_json::Value;

const MAX_ANCHO: usize = 32;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Alineacion {
    Izquierda,
    Centro,
    Derecha,
}

impl Alineacion {
    fn etiqueta(self) -> &'static str {
        match self {
            Self::Izquierda => "alineación izquierda (<)",
            Self::Centro => "centrado (^)",
            Self::Derecha => "alineación derecha (>)",
        }
    }
}

pub fn render(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let salida_raw = b
        .get("output")
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_default();
    if salida_raw.is_empty() {
        return Err(ErrorDiagrama::new(
            "falta 'output' (cadena resultante formateada)",
        ));
    }
    let mut chars: Vec<char> = salida_raw.chars().collect();
    let width = b
        .get("width")
        .and_then(Value::as_u64)
        .map_or(chars.len(), |n| n as usize)
        .max(chars.len());
    if width == 0 || width > MAX_ANCHO {
        return Err(ErrorDiagrama::new(format!(
            "'width' ({width}) debe estar entre 1 y {MAX_ANCHO}"
        )));
    }
    let fill = b
        .get("fill")
        .filter(|v| !v.is_null())
        .map(texto)
        .and_then(|s| s.chars().next())
        .unwrap_or(' ');
    let align = match b.get("align").and_then(Value::as_str) {
        Some("left") | Some("<") | Some("izquierda") => Some(Alineacion::Izquierda),
        Some("center") | Some("^") | Some("centro") => Some(Alineacion::Centro),
        Some("right") | Some(">") | Some("derecha") => Some(Alineacion::Derecha),
        None => None,
        Some(otra) => {
            return Err(ErrorDiagrama::new(format!(
                "'align' inválido '{otra}' (left/<, center/^ o right/>)"
            )));
        }
    };
    while chars.len() < width {
        chars.push(fill);
    }

    let expr = b
        .get("expr")
        .filter(|v| !v.is_null())
        .map(texto)
        .filter(|s| !s.is_empty());
    let en_blanco = b.get("blank").is_some_and(es_truthy);

    // Determinar rango del contenido real (excluyendo relleno en los extremos)
    let ini_val = chars.iter().position(|&ch| ch != fill).unwrap_or(0);
    let fin_val = chars
        .iter()
        .rposition(|&ch| ch != fill)
        .map_or(0, |p| p + 1);

    let sub = expr.as_deref().unwrap_or("");
    let top = encabezado(c, b, sub);
    let x0 = 14.0;
    let cw = 34.0;
    let ch = 38.0;
    let y0 = top + 24.0;

    let col_punto = color_acento(c, Some("amber"), 2);
    let col_signo = color_acento(c, Some("red"), 4);

    for (i, &ch_val) in chars.iter().enumerate() {
        let cx = x0 + i as f64 * cw;
        let es_relleno = i < ini_val || i >= fin_val;
        let es_punto = !es_relleno && ch_val == '.';
        let es_signo = !es_relleno && (ch_val == '+' || ch_val == '-' || ch_val == '−');

        // Número de posición 1..=width arriba
        c.t(
            cx + cw / 2.0,
            y0 - 7.0,
            &(i + 1).to_string(),
            9.5,
            600,
            "textMuted",
            "middle",
            MONO,
        );

        let fill_celda = if es_relleno {
            "fillBadge"
        } else if es_punto {
            "fillHighlight"
        } else {
            "fillCell"
        };
        c.r(cx, y0, cw, ch, fill_celda, 1.4, 0.0);

        if en_blanco {
            c.vacio(cx + 6.0, cx + cw - 6.0, y0 + ch - 8.0);
        } else {
            let mostrado = if ch_val == ' ' {
                "␣".to_string()
            } else {
                ch_val.to_string()
            };
            if es_punto || es_signo {
                let col = if es_punto { &col_punto } else { &col_signo };
                let fam = c.resolver_fuente(MONO).to_string();
                let sz = c.font_size(15.0);
                c.add(format!(
                    r#"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="{sz}" font-weight="700" fill="{col}">{}</text>"#,
                    cx + cw / 2.0,
                    y0 + ch / 2.0 + 5.5,
                    dibu_core::esc(&fam),
                    dibu_core::esc(&mostrado)
                ));
            } else {
                c.t(
                    cx + cw / 2.0,
                    y0 + ch / 2.0 + 5.5,
                    &mostrado,
                    15.0,
                    if es_relleno { 500 } else { 700 },
                    if es_relleno { "textMuted" } else { "textMain" },
                    "middle",
                    MONO,
                );
            }
        }
    }

    // Borde exterior de la grilla
    let grid_w = width as f64 * cw;
    c.add(format!(
        r#"<rect x="{x0:.1}" y="{y0:.1}" width="{grid_w:.1}" height="{ch:.1}" fill="none" stroke="{}" stroke-width="2.0"/>"#,
        c.pal.stroke_main
    ));

    let mut y = y0 + ch + 10.0;

    // Llave inferior indicando el contenido y la alineación
    if let Some(al) = align {
        let xa = x0 + ini_val as f64 * cw + 2.0;
        let xb = (x0 + fin_val as f64 * cw - 2.0).max(xa + 10.0);
        let xm = (xa + xb) / 2.0;
        c.add(format!(
            r#"<path d="M {xa:.1} {y:.1} L {xa:.1} {:.1} L {xb:.1} {:.1} L {xb:.1} {y:.1}" fill="none" stroke="{}" stroke-width="1.5"/>"#,
            y + 7.0,
            y + 7.0,
            c.pal.accent_primary
        ));
        c.t(
            xm,
            y + 21.0,
            al.etiqueta(),
            10.0,
            700,
            "accentPrimary",
            "middle",
            SANS,
        );
        y += 28.0;
    }

    // Pie con ancho y relleno
    let relleno_lbl = if fill == ' ' {
        "' ' (espacio)".to_string()
    } else {
        format!("'{fill}'")
    };
    let pie = format!("ancho = {width} · relleno = {relleno_lbl}");
    c.t(x0, y + 10.0, &pie, 9.5, 500, "textSub", "start", MONO);

    let max_x = (x0 + grid_w + 16.0).max(x0 + c.ancho_texto(&pie, 9.5) + 16.0);
    Ok((max_x, y + 20.0))
}
