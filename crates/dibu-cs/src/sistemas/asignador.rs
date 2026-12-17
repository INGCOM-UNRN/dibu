//! Bloques del asignador de heap (`heap_allocator`): franja contigua de bloques con cabeceras
//! (`size|flag`), fragmentación externa, fusión de bloques libres (*coalescing*) y desbordamiento
//! (*buffer overflow*) sobre metadatos vecinos.

use crate::common::{
    encabezado, es_truthy, texto, Bloque, ErrorDiagrama, Lienzo, Punto, MONO, SANS,
};
use crate::pedagogia::color_acento;
use dibu_core::esc;
use serde_json::Value;

const MAX_BLOQUES: usize = 12;
const MAX_PASOS: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq)]
enum EstadoBloque {
    Libre,
    Asignado,
    Corrupto,
}

struct BloqueHeap {
    id: String,
    tam: f64,
    estado: EstadoBloque,
    cabecera: Option<String>,
    etiqueta: Option<String>,
    fusionado: Vec<String>,
}

struct PasoHeap {
    rotulo: Option<String>,
    bloques: Vec<BloqueHeap>,
}

fn leer_bloques_heap(val: Option<&Value>, donde: &str) -> Result<Vec<BloqueHeap>, ErrorDiagrama> {
    let Some(arr) = val.and_then(Value::as_array) else {
        return Err(ErrorDiagrama::new(format!(
            "{donde}: falta 'blocks' (lista de bloques del heap)"
        )));
    };
    if arr.is_empty() {
        return Err(ErrorDiagrama::new(format!(
            "{donde}: 'blocks' no puede estar vacío"
        )));
    }
    if arr.len() > MAX_BLOQUES {
        return Err(ErrorDiagrama::new(format!(
            "{donde}: hay {} bloques; el máximo es {MAX_BLOQUES}",
            arr.len()
        )));
    }
    let mut out = Vec::with_capacity(arr.len());
    for (idx, item) in arr.iter().enumerate() {
        let Some(obj) = item.as_object() else {
            return Err(ErrorDiagrama::new(format!(
                "{donde}, bloque {idx}: debe ser un objeto {{id, size, state, header?}}"
            )));
        };
        let id = obj
            .get("id")
            .filter(|v| !v.is_null())
            .map(texto)
            .unwrap_or_else(|| format!("B{}", idx + 1));
        let tam = obj
            .get("size")
            .and_then(Value::as_f64)
            .unwrap_or(32.0)
            .clamp(8.0, 4096.0);
        let estado = match obj.get("state").and_then(Value::as_str) {
            Some("free") | Some("libre") => EstadoBloque::Libre,
            Some("corrupted") | Some("overflow") | Some("corrupto") => EstadoBloque::Corrupto,
            _ => EstadoBloque::Asignado,
        };
        let fusionado = match obj.get("mergedFrom").and_then(Value::as_array) {
            Some(a) => a.iter().map(texto).collect(),
            None => Vec::new(),
        };
        out.push(BloqueHeap {
            id,
            tam,
            estado,
            cabecera: obj.get("header").filter(|v| !v.is_null()).map(texto),
            etiqueta: obj.get("label").filter(|v| !v.is_null()).map(texto),
            fusionado,
        });
    }
    Ok(out)
}

pub fn render(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let variante = b.get("variant").and_then(Value::as_str).unwrap_or("blocks");
    if !matches!(variante, "blocks" | "coalesce" | "overflow") {
        return Err(ErrorDiagrama::new(format!(
            "variante no soportada: '{variante}' (blocks, coalesce u overflow)"
        )));
    }
    let en_blanco = b.get("blank").is_some_and(es_truthy);

    let pasos: Vec<PasoHeap> = if let Some(steps_v) = b.get("steps").and_then(Value::as_array) {
        if steps_v.is_empty() || steps_v.len() > MAX_PASOS {
            return Err(ErrorDiagrama::new(format!(
                "'steps' debe tener entre 1 y {MAX_PASOS} pasos"
            )));
        }
        let mut v = Vec::with_capacity(steps_v.len());
        for (i, s) in steps_v.iter().enumerate() {
            let Some(obj) = s.as_object() else {
                return Err(ErrorDiagrama::new(format!("paso {i}: debe ser un objeto")));
            };
            v.push(PasoHeap {
                rotulo: obj.get("label").filter(|x| !x.is_null()).map(texto),
                bloques: leer_bloques_heap(obj.get("blocks"), &format!("paso {}", i + 1))?,
            });
        }
        v
    } else {
        vec![PasoHeap {
            rotulo: None,
            bloques: leer_bloques_heap(b.get("blocks"), "heap_allocator")?,
        }]
    };

    let ancho_franja = 480.0_f64;
    let alto_bloque = 52.0_f64;
    let cab_w = 42.0_f64;
    let x0 = 14.0;
    let top = encabezado(c, b, "");
    let mut y = top + 12.0;

    let col_libre = color_acento(c, Some("green"), 1);
    let col_asig = color_acento(c, Some("blue"), 0);
    let col_err = color_acento(c, Some("red"), 4);

    for (pi, paso) in pasos.iter().enumerate() {
        if pi > 0 {
            let xm = x0 + ancho_franja / 2.0;
            c.linea(
                xm,
                y - 4.0,
                xm,
                y + 18.0,
                "accentPrimary",
                1.8,
                Some("main"),
                "",
            );
            y += 24.0;
        }
        if let Some(ref rot) = paso.rotulo {
            c.t(x0, y + 10.0, rot, 11.0, 700, "textMain", "start", SANS);
            y += 18.0;
        }

        let suma_tam: f64 = paso.bloques.iter().map(|bl| bl.tam).sum::<f64>().max(1.0);
        let mut bx = x0;
        for bl in &paso.bloques {
            let bw = (bl.tam / suma_tam * ancho_franja).max(cab_w + 36.0);
            let (col, dash, etiq_est) = match bl.estado {
                EstadoBloque::Libre => (&col_libre, "5 3", "libre"),
                EstadoBloque::Asignado => (&col_asig, "", "en uso"),
                EstadoBloque::Corrupto => (&col_err, "", "corrupto"),
            };

            // Cabecera de metadatos (`size|flag`)
            c.r(bx, y, cab_w, alto_bloque, "fillHeader", 1.4, 0.0);
            if !en_blanco {
                let hdr = bl
                    .cabecera
                    .as_deref()
                    .unwrap_or(if bl.estado == EstadoBloque::Libre {
                        "0"
                    } else {
                        "1"
                    });
                c.t(
                    bx + cab_w / 2.0,
                    y + alto_bloque / 2.0 + 4.0,
                    hdr,
                    9.5,
                    700,
                    "textSub",
                    "middle",
                    MONO,
                );
            }

            // Cuerpo / payload del bloque
            let px = bx + cab_w;
            let pw = bw - cab_w;
            let op_fill = if bl.estado == EstadoBloque::Libre {
                "0.08"
            } else {
                "0.16"
            };
            let dash_attr = if dash.is_empty() {
                String::new()
            } else {
                format!(r#" stroke-dasharray="{dash}""#)
            };
            c.add(format!(
                r#"<rect x="{px:.1}" y="{y:.1}" width="{pw:.1}" height="{alto_bloque:.1}" fill="{col}" fill-opacity="{op_fill}" stroke="{col}" stroke-width="1.6"{dash_attr}/>"#
            ));

            if en_blanco {
                c.vacio(px + 8.0, px + pw - 8.0, y + alto_bloque / 2.0 + 4.0);
            } else {
                let tit = format!("{} ({:.0}B)", bl.id, bl.tam);
                c.t(
                    px + pw / 2.0,
                    y + 21.0,
                    &tit,
                    11.0,
                    700,
                    "textMain",
                    "middle",
                    MONO,
                );
                let sub = if !bl.fusionado.is_empty() {
                    format!("fusión: {}", bl.fusionado.join(" + "))
                } else {
                    bl.etiqueta.clone().unwrap_or_else(|| etiq_est.to_string())
                };
                let fam = c.resolver_fuente(SANS).to_string();
                let sz = c.font_size(9.5);
                c.add(format!(
                    r#"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="{sz}" font-weight="600" fill="{col}">{}</text>"#,
                    px + pw / 2.0,
                    y + 39.0,
                    esc(&fam),
                    esc(&sub)
                ));
            }
            bx += bw;
        }

        // En `variant: overflow`, dibujar flecha roja invadiendo el bloque siguiente si se especifica `overflow`
        if variante == "overflow" {
            if let Some(ov) = b.get("overflow").and_then(Value::as_object) {
                let lbl = ov
                    .get("label")
                    .filter(|v| !v.is_null())
                    .map(texto)
                    .unwrap_or_else(|| "escritura fuera de límites (overflow)".to_string());
                let y_ov = y + alto_bloque + 12.0;
                let x_ini = x0 + cab_w + 20.0;
                let x_fin = (bx - 24.0).max(x_ini + 120.0);
                c.add(format!(
                    r#"<line x1="{x_ini:.1}" y1="{y_ov:.1}" x2="{x_fin:.1}" y2="{y_ov:.1}" stroke="{col_err}" stroke-width="2.2" stroke-dasharray="5 3"/>"#
                ));
                c.add(format!(
                    r#"<polygon points="{x_fin:.1},{y_ov:.1} {:.1},{:.1} {:.1},{:.1}" fill="{col_err}"/>"#,
                    x_fin - 8.0,
                    y_ov - 4.0,
                    x_fin - 8.0,
                    y_ov + 4.0
                ));
                let fam = c.resolver_fuente(SANS).to_string();
                let sz = c.font_size(10.0);
                c.add(format!(
                    r#"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="{sz}" font-weight="700" fill="{col_err}">{}</text>"#,
                    (x_ini + x_fin) / 2.0,
                    y_ov + 14.0,
                    esc(&fam),
                    esc(&lbl)
                ));
                y += 30.0;
            }
        }
        y += alto_bloque + 14.0;
    }

    Ok((x0 + ancho_franja + 36.0, y + 6.0))
}
