//! Función como caja negra (`func_box`): entradas a la izquierda, caja de proceso al centro,
//! valor de retorno a la derecha (`return` explícito o `None` implícito) y efectos secundarios
//! hacia abajo (por ejemplo `print()` a consola).

use super::color_acento;
use crate::common::{
    encabezado, es_truthy, texto, Bloque, ErrorDiagrama, Lienzo, Punto, MONO, SANS,
};
use serde_json::Value;

const MAX_ENTRADAS: usize = 8;
const MAX_EFECTOS: usize = 4;

struct Entrada {
    nombre: Option<String>,
    valor: String,
    tipo: Option<String>,
}

struct Efecto {
    destino: String,
    etiqueta: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EstiloSalida {
    Explicito,
    Implicito,
    Ninguno,
}

struct Salida {
    valor: String,
    tipo: Option<String>,
    estilo: EstiloSalida,
    etiqueta: Option<String>,
}

pub fn render(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let nombre = b
        .get("name")
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_default();
    if nombre.trim().is_empty() {
        return Err(ErrorDiagrama::new("falta 'name' (nombre de la función)"));
    }
    let cuerpo = b
        .get("body")
        .filter(|v| !v.is_null())
        .map(texto)
        .filter(|s| !s.is_empty());
    let en_blanco = b.get("blank").is_some_and(es_truthy);

    let mut entradas = Vec::new();
    if let Some(arr) = b.get("inputs").and_then(Value::as_array) {
        if arr.len() > MAX_ENTRADAS {
            return Err(ErrorDiagrama::new(format!(
                "hay {} entradas; el máximo es {MAX_ENTRADAS}",
                arr.len()
            )));
        }
        for item in arr {
            if let Some(obj) = item.as_object() {
                let n = obj
                    .get("name")
                    .filter(|v| !v.is_null())
                    .map(texto)
                    .filter(|s| !s.is_empty());
                let v = obj
                    .get("value")
                    .filter(|v| !v.is_null())
                    .map(texto)
                    .unwrap_or_default();
                let t = obj
                    .get("type")
                    .filter(|v| !v.is_null())
                    .map(texto)
                    .filter(|s| !s.is_empty());
                entradas.push(Entrada {
                    nombre: n,
                    valor: v,
                    tipo: t,
                });
            } else {
                entradas.push(Entrada {
                    nombre: None,
                    valor: texto(item),
                    tipo: None,
                });
            }
        }
    }

    let mut efectos = Vec::new();
    if let Some(arr) = b.get("sideEffects").and_then(Value::as_array) {
        if arr.len() > MAX_EFECTOS {
            return Err(ErrorDiagrama::new(format!(
                "hay {} efectos secundarios; el máximo es {MAX_EFECTOS}",
                arr.len()
            )));
        }
        for item in arr {
            if let Some(obj) = item.as_object() {
                let destino = obj
                    .get("target")
                    .filter(|v| !v.is_null())
                    .map(texto)
                    .unwrap_or_else(|| "consola".to_string());
                let etiqueta = obj
                    .get("label")
                    .filter(|v| !v.is_null())
                    .map(texto)
                    .unwrap_or_default();
                efectos.push(Efecto { destino, etiqueta });
            } else {
                efectos.push(Efecto {
                    destino: "consola".to_string(),
                    etiqueta: texto(item),
                });
            }
        }
    }

    let salida = match b.get("output") {
        None | Some(Value::Null) => None,
        Some(Value::Object(obj)) => {
            let valor = obj
                .get("value")
                .filter(|v| !v.is_null())
                .map(texto)
                .unwrap_or_else(|| "None".to_string());
            let tipo = obj
                .get("type")
                .filter(|v| !v.is_null())
                .map(texto)
                .filter(|s| !s.is_empty());
            let estilo = match obj.get("style").and_then(Value::as_str) {
                Some("implicit") | Some("implicito") => EstiloSalida::Implicito,
                Some("none") | Some("ninguno") => EstiloSalida::Ninguno,
                _ => EstiloSalida::Explicito,
            };
            let etiqueta = obj
                .get("label")
                .filter(|v| !v.is_null())
                .map(texto)
                .filter(|s| !s.is_empty());
            Some(Salida {
                valor,
                tipo,
                estilo,
                etiqueta,
            })
        }
        Some(v) => Some(Salida {
            valor: texto(v),
            tipo: None,
            estilo: EstiloSalida::Explicito,
            etiqueta: None,
        }),
    };

    let fmt_entrada = |e: &Entrada| -> String {
        let base = match &e.nombre {
            Some(n) if !e.valor.is_empty() => format!("{n} = {}", e.valor),
            Some(n) => n.clone(),
            None => e.valor.clone(),
        };
        match &e.tipo {
            Some(t) => format!("{base} : {t}"),
            None => base,
        }
    };

    let izq_w = if entradas.is_empty() {
        16.0
    } else {
        let max_t = entradas
            .iter()
            .map(|e| c.ancho_texto(&fmt_entrada(e), 11.0))
            .fold(52.0_f64, f64::max);
        max_t + 64.0
    };
    let box_w = (c.ancho_texto(&nombre, 13.0) + 40.0)
        .max(
            cuerpo
                .as_deref()
                .map_or(0.0, |s| c.ancho_texto(s, 10.5) + 36.0),
        )
        .max(170.0);
    let box_h = (entradas.len().max(1) as f64 * 28.0 + 28.0).max(74.0);

    let top = encabezado(c, b, "");
    let x_box = izq_w;
    let y_box = top + 16.0;

    // Caja principal de la función
    c.r(x_box, y_box, box_w, box_h, "fillHeader", 2.0, 8.0);
    let y_nom = if cuerpo.is_some() {
        y_box + box_h / 2.0 - 4.0
    } else {
        y_box + box_h / 2.0 + 5.0
    };
    c.t(
        x_box + box_w / 2.0,
        y_nom,
        &nombre,
        13.0,
        700,
        "textMain",
        "middle",
        MONO,
    );
    if let Some(ref cpo) = cuerpo {
        c.t(
            x_box + box_w / 2.0,
            y_box + box_h / 2.0 + 16.0,
            cpo,
            10.5,
            500,
            "textSub",
            "middle",
            MONO,
        );
    }

    // Flechas de entrada a la izquierda
    let n_in = entradas.len();
    for (i, e) in entradas.iter().enumerate() {
        let frac = (i as f64 + 1.0) / (n_in as f64 + 1.0);
        let ey = y_box + frac * box_h;
        let lbl = fmt_entrada(e);
        let tw = c.ancho_texto(&lbl, 11.0);
        let x_flecha_ini = x_box - 48.0;
        c.t(
            x_flecha_ini - 8.0,
            ey + 4.0,
            &lbl,
            11.0,
            600,
            "textMain",
            "end",
            MONO,
        );
        let _ = tw;
        c.linea(
            x_flecha_ini,
            ey,
            x_box - 3.0,
            ey,
            "accentPrimary",
            1.8,
            Some("main"),
            "",
        );
    }

    let mut max_x = x_box + box_w + 18.0;
    let mut max_y = y_box + box_h + 18.0;

    // Flecha de salida (`return`) a la derecha
    if let Some(ref out) = salida {
        if out.estilo != EstiloSalida::Ninguno {
            let oy = y_box + box_h / 2.0;
            let x_out_ini = x_box + box_w + 2.0;
            let x_out_fin = x_out_ini + 64.0;
            let es_imp = out.estilo == EstiloSalida::Implicito;
            let dash = if es_imp { "5 3" } else { "" };
            let col_flecha = if es_imp {
                "strokeMuted"
            } else {
                "accentPrimary"
            };
            c.linea(
                x_out_ini,
                oy,
                x_out_fin - 3.0,
                oy,
                col_flecha,
                1.9,
                Some(if es_imp { "sub" } else { "main" }),
                dash,
            );
            let etiq_sup =
                out.etiqueta
                    .as_deref()
                    .unwrap_or(if es_imp { "implícito" } else { "return" });
            c.t(
                (x_out_ini + x_out_fin) / 2.0,
                oy - 7.0,
                etiq_sup,
                9.5,
                600,
                if es_imp { "textMuted" } else { "textSub" },
                "middle",
                SANS,
            );
            let val_txt = match &out.tipo {
                Some(t) => format!("{} : {t}", out.valor),
                None => out.valor.clone(),
            };
            let pw = (c.ancho_texto(&val_txt, 11.5) + 20.0).max(58.0);
            let px = x_out_fin + 4.0;
            let py = oy - 14.0;
            if es_imp {
                c.add(format!(
                    r#"<rect x="{px:.1}" y="{py:.1}" width="{pw:.1}" height="28.0" rx="5" fill="none" stroke="{}" stroke-width="1.5" stroke-dasharray="4 3"/>"#,
                    c.pal.stroke_muted
                ));
            } else {
                c.r(px, py, pw, 28.0, "fillHighlight", 1.7, 5.0);
            }
            if en_blanco {
                c.vacio(px + 8.0, px + pw - 8.0, py + 20.0);
            } else {
                c.t(
                    px + pw / 2.0,
                    oy + 4.5,
                    &val_txt,
                    11.5,
                    700,
                    if es_imp { "textMuted" } else { "accentPrimary" },
                    "middle",
                    MONO,
                );
            }
            max_x = max_x.max(px + pw + 14.0);
        }
    }

    // Efectos secundarios hacia abajo (p. ej. `print()` -> consola)
    if !efectos.is_empty() {
        let col_ef = color_acento(c, Some("amber"), 2);
        let n_ef = efectos.len();
        let y_ef = y_box + box_h + 44.0;
        for (i, ef) in efectos.iter().enumerate() {
            let frac = (i as f64 + 1.0) / (n_ef as f64 + 1.0);
            let ex = x_box + frac * box_w;
            c.add(format!(
                r#"<line x1="{ex:.1}" y1="{:.1}" x2="{ex:.1}" y2="{:.1}" stroke="{col_ef}" stroke-width="1.6" stroke-dasharray="4 3"/>"#,
                y_box + box_h + 2.0,
                y_ef - 5.0
            ));
            c.add(format!(
                r#"<polygon points="{ex:.1},{:.1} {:.1},{:.1} {:.1},{:.1}" fill="{col_ef}"/>"#,
                y_ef - 1.0,
                ex - 3.5,
                y_ef - 8.0,
                ex + 3.5,
                y_ef - 8.0
            ));
            let contenido = if ef.etiqueta.is_empty() {
                ef.destino.clone()
            } else {
                format!("{}: {}", ef.destino, ef.etiqueta)
            };
            let ew = (c.ancho_texto(&contenido, 10.5) + 20.0).max(104.0);
            let rx = ex - ew / 2.0;
            c.add(format!(
                r#"<rect x="{rx:.1}" y="{y_ef:.1}" width="{ew:.1}" height="26.0" rx="5" fill="{}" stroke="{col_ef}" stroke-width="1.4"/>"#,
                c.pal.background
            ));
            if en_blanco {
                c.vacio(rx + 8.0, rx + ew - 8.0, y_ef + 19.0);
            } else {
                c.t(
                    ex,
                    y_ef + 16.5,
                    &contenido,
                    10.5,
                    600,
                    "textMain",
                    "middle",
                    MONO,
                );
            }
            max_x = max_x.max(rx + ew + 14.0);
            max_y = max_y.max(y_ef + 36.0);
        }
    }

    Ok((max_x, max_y))
}
