//! Propagación de excepciones (`exception_flow`): marcos de pila apilados con flecha roja
//! mostrando dónde se lanza una excepción (`raise`), qué marcos se desenrollan sin capturarla
//! y dónde queda atrapada (`except`) o si termina en `Traceback`.

use super::color_acento;
use crate::common::{
    encabezado, es_truthy, texto, Bloque, ErrorDiagrama, Lienzo, Punto, MONO, SANS,
};
use serde_json::Value;

const MAX_MARCOS: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq)]
enum EstadoMarco {
    Normal,
    Lanza,
    Desenrolla,
    Captura,
}

struct MarcoExc {
    nombre: String,
    codigo: Option<String>,
    lanza: Option<String>,
    captura: Option<String>,
    estado: EstadoMarco,
}

pub fn render(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let Some(arr) = b.get("frames").and_then(Value::as_array) else {
        return Err(ErrorDiagrama::new(
            "falta 'frames' (lista de marcos de pila desde la base hasta el tope)",
        ));
    };
    if arr.is_empty() {
        return Err(ErrorDiagrama::new("'frames' no puede estar vacío"));
    }
    if arr.len() > MAX_MARCOS {
        return Err(ErrorDiagrama::new(format!(
            "hay {} marcos; el máximo es {MAX_MARCOS}",
            arr.len()
        )));
    }
    let en_blanco = b.get("blank").is_some_and(es_truthy);
    let mut marcos: Vec<MarcoExc> = Vec::with_capacity(arr.len());
    for (idx, item) in arr.iter().enumerate() {
        let Some(obj) = item.as_object() else {
            return Err(ErrorDiagrama::new(format!(
                "marco {idx}: debe ser un objeto {{name, code?, raises?, catches?}}"
            )));
        };
        let nombre = obj
            .get("name")
            .or_else(|| obj.get("function"))
            .filter(|v| !v.is_null())
            .map(texto)
            .unwrap_or_default();
        if nombre.trim().is_empty() {
            return Err(ErrorDiagrama::new(format!("marco {idx}: falta 'name'")));
        }
        let codigo = obj
            .get("code")
            .filter(|v| !v.is_null())
            .map(texto)
            .filter(|s| !s.is_empty());
        let lanza = obj
            .get("raises")
            .filter(|v| !v.is_null())
            .map(texto)
            .filter(|s| !s.is_empty());
        let captura = obj
            .get("catches")
            .filter(|v| !v.is_null())
            .map(texto)
            .filter(|s| !s.is_empty());
        let estado = match obj.get("status").and_then(Value::as_str) {
            Some("raise") | Some("lanza") => EstadoMarco::Lanza,
            Some("unwind") | Some("desenrolla") => EstadoMarco::Desenrolla,
            Some("catch") | Some("captura") => EstadoMarco::Captura,
            Some("normal") => EstadoMarco::Normal,
            None => {
                if lanza.is_some() {
                    EstadoMarco::Lanza
                } else if captura.is_some() {
                    EstadoMarco::Captura
                } else {
                    EstadoMarco::Normal
                }
            }
            Some(otro) => {
                return Err(ErrorDiagrama::new(format!(
                    "marco {idx}: 'status' inválido '{otro}'"
                )));
            }
        };
        marcos.push(MarcoExc {
            nombre,
            codigo,
            lanza,
            captura,
            estado,
        });
    }

    // `frames[0]` es la base (`main`) y `frames.last()` es el tope (`calcular`).
    // Si no se marcó explícitamente quién lanza, asumimos el tope.
    let idx_lanza = marcos
        .iter()
        .rposition(|m| m.estado == EstadoMarco::Lanza)
        .unwrap_or(marcos.len() - 1);
    marcos[idx_lanza].estado = EstadoMarco::Lanza;

    // Buscar primer marco por debajo de `idx_lanza` que capture.
    let idx_captura = marcos[..idx_lanza]
        .iter()
        .rposition(|m| m.estado == EstadoMarco::Captura);
    let limite_inf = idx_captura.map_or(0, |k| k + 1);
    for m in marcos.iter_mut().take(idx_lanza).skip(limite_inf) {
        if m.estado == EstadoMarco::Normal {
            m.estado = EstadoMarco::Desenrolla;
        }
    }

    let nombre_exc = b
        .get("exception")
        .filter(|v| !v.is_null())
        .map(texto)
        .or_else(|| marcos[idx_lanza].lanza.clone())
        .unwrap_or_else(|| "Exception".to_string());
    let no_capturada = idx_captura.is_none() || b.get("unhandled").is_some_and(es_truthy);

    // En pantalla apilamos el tope ARRIBA (y=0) y la base (`main`) ABAJO, como un call_stack.
    let n = marcos.len();
    let frame_w = marcos
        .iter()
        .map(|m| {
            let w1 = c.ancho_texto(&m.nombre, 12.0) + 36.0;
            let w2 = m
                .codigo
                .as_deref()
                .map_or(0.0, |s| c.ancho_texto(s, 10.5) + 28.0);
            w1.max(w2)
        })
        .fold(210.0_f64, f64::max);
    let frame_h = 54.0;
    let gap = 22.0;
    let x_box = 78.0;

    let top = encabezado(c, b, "");
    let y_ini = top + 14.0;

    let col_err = color_acento(c, Some("red"), 4);
    let col_ok = color_acento(c, Some("green"), 1);

    // Posición Y de cada marco (orden visual: tope arriba = n-1, base abajo = 0).
    let y_marco = |idx_logico: usize| -> f64 {
        let pos_visual = (n - 1) - idx_logico;
        y_ini + pos_visual as f64 * (frame_h + gap)
    };

    // Flechas de llamada normales a la izquierda (de base hacia tope: hacia arriba)
    for k in 0..(n - 1) {
        let y_desde = y_marco(k) + frame_h / 2.0;
        let y_hasta = y_marco(k + 1) + frame_h / 2.0;
        let x_izq = x_box - 22.0;
        c.add(format!(
            r#"<path d="M {x_box:.1} {y_desde:.1} L {x_izq:.1} {y_desde:.1} L {x_izq:.1} {y_hasta:.1} L {:.1} {y_hasta:.1}" fill="none" stroke="{}" stroke-width="1.3" marker-end="url(#flecha-sub-{})"/>"#,
            x_box - 3.0,
            c.pal.stroke_sub,
            c.sufijo
        ));
    }
    if n > 1 {
        let y_mid = (y_ini + y_marco(0) + frame_h) / 2.0;
        c.t(
            x_box - 32.0,
            y_mid,
            "llamadas",
            9.5,
            600,
            "textMuted",
            "end",
            SANS,
        );
    }

    // Dibujar marcos
    for (idx, m) in marcos.iter().enumerate() {
        let y = y_marco(idx);
        match m.estado {
            EstadoMarco::Lanza => {
                c.add(format!(
                    r#"<rect x="{x_box:.1}" y="{y:.1}" width="{frame_w:.1}" height="{frame_h:.1}" rx="5" fill="{col_err}" fill-opacity="0.10" stroke="{col_err}" stroke-width="2.0"/>"#
                ));
            }
            EstadoMarco::Desenrolla => {
                c.add(format!(
                    r#"<rect x="{x_box:.1}" y="{y:.1}" width="{frame_w:.1}" height="{frame_h:.1}" rx="5" fill="none" stroke="{}" stroke-width="1.5" stroke-dasharray="5 3"/>"#,
                    c.pal.stroke_muted
                ));
            }
            EstadoMarco::Captura => {
                c.add(format!(
                    r#"<rect x="{x_box:.1}" y="{y:.1}" width="{frame_w:.1}" height="{frame_h:.1}" rx="5" fill="{col_ok}" fill-opacity="0.10" stroke="{col_ok}" stroke-width="2.0"/>"#
                ));
            }
            EstadoMarco::Normal => {
                c.r(x_box, y, frame_w, frame_h, "fillCell", 1.5, 5.0);
            }
        }
        c.t(
            x_box + 12.0,
            y + 20.0,
            &m.nombre,
            12.0,
            700,
            if m.estado == EstadoMarco::Desenrolla {
                "textMuted"
            } else {
                "textMain"
            },
            "start",
            MONO,
        );
        if let Some(ref cod) = m.codigo {
            c.t(
                x_box + 12.0,
                y + 40.0,
                cod,
                10.5,
                500,
                if m.estado == EstadoMarco::Desenrolla {
                    "textMuted"
                } else {
                    "textSub"
                },
                "start",
                MONO,
            );
        }
    }

    // Flecha roja de propagación a la derecha
    let x_prop = x_box + frame_w + 26.0;
    let y_origen = y_marco(idx_lanza) + frame_h / 2.0;
    let y_fin_prop = if let Some(ic) = idx_captura {
        y_marco(ic) + frame_h / 2.0
    } else {
        y_marco(0) + frame_h + 36.0
    };

    c.add(format!(
        r#"<path d="M {:.1} {y_origen:.1} L {x_prop:.1} {y_origen:.1} L {x_prop:.1} {y_fin_prop:.1}" fill="none" stroke="{col_err}" stroke-width="2.2"/>"#,
        x_box + frame_w + 2.0
    ));
    let mut max_x = x_prop + 120.0;
    let mut max_y = y_marco(0) + frame_h + 16.0;

    // Etiqueta del origen (`raise ...`)
    let etiq_raise = format!("raise {nombre_exc}");
    let fam_m = c.resolver_fuente(MONO).to_string();
    let fam_s = c.resolver_fuente(SANS).to_string();
    let sz_m = c.font_size(10.5);
    let sz_s = c.font_size(9.5);
    c.add(format!(
        r#"<text x="{:.1}" y="{:.1}" text-anchor="start" font-family="{}" font-size="{sz_m}" font-weight="700" fill="{col_err}">{}</text>"#,
        x_prop + 10.0,
        y_origen + 4.0,
        dibu_core::esc(&fam_m),
        dibu_core::esc(&etiq_raise)
    ));
    max_x = max_x.max(x_prop + 18.0 + c.ancho_texto(&etiq_raise, 10.5));

    // Marcas de desenrollado en marcos intermedios
    for (idx, m) in marcos.iter().enumerate() {
        if m.estado == EstadoMarco::Desenrolla {
            let ym = y_marco(idx) + frame_h / 2.0;
            c.t(
                x_prop + 10.0,
                ym + 4.0,
                "desenrollado (no captura)",
                9.5,
                600,
                "textMuted",
                "start",
                SANS,
            );
            max_x = max_x.max(x_prop + 160.0);
        }
    }

    if let Some(ic) = idx_captura {
        let y_cap = y_marco(ic) + frame_h / 2.0;
        c.add(format!(
            r#"<line x1="{x_prop:.1}" y1="{y_cap:.1}" x2="{:.1}" y2="{y_cap:.1}" stroke="{col_ok}" stroke-width="2.2"/>"#,
            x_box + frame_w + 8.0
        ));
        c.add(format!(
            r#"<polygon points="{:.1},{y_cap:.1} {:.1},{:.1} {:.1},{:.1}" fill="{col_ok}"/>"#,
            x_box + frame_w + 2.0,
            x_box + frame_w + 10.0,
            y_cap - 4.0,
            x_box + frame_w + 10.0,
            y_cap + 4.0
        ));
        let cap_txt = if en_blanco {
            "except ____".to_string()
        } else {
            format!(
                "capturada: {}",
                marcos[ic].captura.as_deref().unwrap_or(&nombre_exc)
            )
        };
        c.add(format!(
            r#"<text x="{:.1}" y="{:.1}" text-anchor="start" font-family="{}" font-size="{sz_s}" font-weight="700" fill="{col_ok}">{}</text>"#,
            x_prop + 10.0,
            y_cap + 4.0,
            dibu_core::esc(&fam_s),
            dibu_core::esc(&cap_txt)
        ));
        max_x = max_x.max(x_prop + 18.0 + c.ancho_texto(&cap_txt, 9.5));
    } else if no_capturada {
        let y_tb = y_fin_prop;
        c.add(format!(
            r#"<polygon points="{x_prop:.1},{:.1} {:.1},{:.1} {:.1},{:.1}" fill="{col_err}"/>"#,
            y_tb + 4.0,
            x_prop - 4.0,
            y_tb - 4.0,
            x_prop + 4.0,
            y_tb - 4.0
        ));
        let tb_txt = if en_blanco {
            "Resultado: ____________".to_string()
        } else {
            format!("Traceback: {nombre_exc} (no capturada)")
        };
        let tw = (c.ancho_texto(&tb_txt, 10.5) + 22.0).max(frame_w);
        let ry = y_tb + 8.0;
        c.add(format!(
            r#"<rect x="{x_box:.1}" y="{ry:.1}" width="{tw:.1}" height="28.0" rx="5" fill="{col_err}" fill-opacity="0.14" stroke="{col_err}" stroke-width="1.8"/>"#
        ));
        c.add(format!(
            r#"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="{sz_m}" font-weight="700" fill="{col_err}">{}</text>"#,
            x_box + tw / 2.0,
            ry + 18.0,
            dibu_core::esc(&fam_m),
            dibu_core::esc(&tb_txt)
        ));
        max_x = max_x.max(x_box + tw + 16.0);
        max_y = ry + 38.0;
    }

    Ok((max_x, max_y))
}
