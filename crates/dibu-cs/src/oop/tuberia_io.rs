//! Tubería de flujos/decoradores (`io_pipeline`): flujo de datos hacia adelante y orden inverso
//! de cierre (`try-with-resources`).

use crate::common::{
    encabezado, es_truthy, texto, Bloque, ErrorDiagrama, Lienzo, Punto, MONO, SANS,
};
use crate::pedagogia::color_acento;
use dibu_core::esc;
use serde_json::Value;

const MAX_ETAPAS: usize = 7;

struct EtapaIo {
    nombre: String,
    detalle: Option<String>,
}

pub fn render(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let etapas: Vec<EtapaIo> = match b.get("stages").and_then(Value::as_array) {
        Some(arr) if !arr.is_empty() => {
            if arr.len() > MAX_ETAPAS {
                return Err(ErrorDiagrama::new(format!(
                    "hay {} etapas; el máximo es {MAX_ETAPAS}",
                    arr.len()
                )));
            }
            arr.iter()
                .map(|item| {
                    if let Some(o) = item.as_object() {
                        EtapaIo {
                            nombre: o.get("name").map(texto).unwrap_or_default(),
                            detalle: o
                                .get("detail")
                                .or_else(|| o.get("kind"))
                                .filter(|v| !v.is_null())
                                .map(texto),
                        }
                    } else {
                        EtapaIo {
                            nombre: texto(item),
                            detalle: None,
                        }
                    }
                })
                .collect()
        }
        _ => vec![
            EtapaIo {
                nombre: "datos.txt".into(),
                detalle: Some("bytes".into()),
            },
            EtapaIo {
                nombre: "FileInputStream".into(),
                detalle: Some("stream".into()),
            },
            EtapaIo {
                nombre: "BufferedReader".into(),
                detalle: Some("buffer".into()),
            },
            EtapaIo {
                nombre: "Programa".into(),
                detalle: Some("String".into()),
            },
        ],
    };
    let mostrar_cierre = b.get("showCloseOrder").map(es_truthy).unwrap_or(true);
    let en_blanco = b.get("blank").is_some_and(es_truthy);

    let top = encabezado(c, b, "");
    let y0 = top + 16.0;
    let box_h = 46.0;
    let gap = 36.0;
    let mut x = 14.0;
    let mut centros = Vec::with_capacity(etapas.len());

    for (i, et) in etapas.iter().enumerate() {
        let w = c
            .ancho_texto(&et.nombre, 10.5)
            .max(et.detalle.as_deref().map_or(0.0, |d| c.ancho_texto(d, 9.0)))
            .max(82.0)
            + 20.0;
        let fill = if i == 0 || i + 1 == etapas.len() {
            "fillHeader"
        } else {
            "fillCell"
        };
        c.r(x, y0, w, box_h, fill, 1.5, 6.0);
        c.t(
            x + w / 2.0,
            y0 + 20.0,
            &et.nombre,
            10.5,
            700,
            "textMain",
            "middle",
            MONO,
        );
        if let Some(ref det) = et.detalle {
            c.t(
                x + w / 2.0,
                y0 + 36.0,
                det,
                9.0,
                500,
                "textSub",
                "middle",
                SANS,
            );
        }
        centros.push(x + w / 2.0);
        if i + 1 < etapas.len() {
            c.linea(
                x + w + 2.0,
                y0 + box_h / 2.0,
                x + w + gap - 3.0,
                y0 + box_h / 2.0,
                "accentPrimary",
                1.8,
                Some("main"),
                "",
            );
        }
        x += w + gap;
    }

    let mut max_y = y0 + box_h + 16.0;
    if mostrar_cierre && etapas.len() >= 2 {
        let col_close = color_acento(c, Some("amber"), 2);
        let y_cl = y0 + box_h + 26.0;
        let x_der = centros[centros.len() - 1];
        let x_izq = centros[0];
        c.add(format!(
            r#"<line x1="{x_der:.1}" y1="{y_cl:.1}" x2="{:.1}" y2="{y_cl:.1}" stroke="{col_close}" stroke-width="1.6" stroke-dasharray="5 3"/>"#,
            x_izq + 6.0
        ));
        c.add(format!(
            r#"<polygon points="{x_izq:.1},{y_cl:.1} {:.1},{:.1} {:.1},{:.1}" fill="{col_close}"/>"#,
            x_izq + 8.0,
            y_cl - 3.5,
            x_izq + 8.0,
            y_cl + 3.5
        ));
        let lbl = if en_blanco {
            "Orden de cierre (try-with-resources): ______"
        } else {
            "close() en orden inverso (try-with-resources)"
        };
        let fam = c.resolver_fuente(SANS).to_string();
        let sz = c.font_size(9.5);
        c.add(format!(
            r#"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="{sz}" font-weight="700" fill="{col_close}">{}</text>"#,
            (x_izq + x_der) / 2.0,
            y_cl + 15.0,
            esc(&fam),
            esc(lbl)
        ));
        max_y = y_cl + 24.0;
    }

    Ok((x - gap + 16.0, max_y))
}
