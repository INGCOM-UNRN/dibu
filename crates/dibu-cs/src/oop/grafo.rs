//! Grafo genérico (`graph`): dirigido o no dirigido, ponderado o no, con estados por nodo y
//! arista (`unvisited`, `frontier`, `visited`, `tree`, `cycle`) y `snapshots` opcionales.

use crate::common::{
    encabezado, es_truthy, texto, Bloque, ErrorDiagrama, Lienzo, Punto, MONO, SANS,
};
use crate::pedagogia::color_acento;
use serde_json::Value;
use std::collections::HashMap;
use std::f64::consts::PI;

const MAX_NODOS: usize = 16;
const MAX_ARISTAS: usize = 32;

struct NodoGrafo {
    id: String,
    estado: String,
    pos: Option<(f64, f64)>,
}

struct AristaGrafo {
    desde: String,
    hasta: String,
    peso: Option<String>,
    estado: String,
    dirigida: bool,
}

pub fn render(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let dirigido = b.get("directed").is_some_and(es_truthy);
    let en_blanco = b.get("blank").is_some_and(es_truthy);

    let mut nodos: Vec<NodoGrafo> = Vec::new();
    if let Some(arr) = b.get("nodes").and_then(Value::as_array) {
        if arr.len() > MAX_NODOS {
            return Err(ErrorDiagrama::new(format!(
                "hay {} nodos; el máximo es {MAX_NODOS}",
                arr.len()
            )));
        }
        for item in arr {
            if let Some(o) = item.as_object() {
                let id = o.get("id").map(texto).unwrap_or_default();
                let estado = o
                    .get("state")
                    .and_then(Value::as_str)
                    .unwrap_or("unvisited")
                    .to_string();
                let pos = match (
                    o.get("x").and_then(Value::as_f64),
                    o.get("y").and_then(Value::as_f64),
                ) {
                    (Some(x), Some(y)) => Some((x, y)),
                    _ => None,
                };
                if !id.is_empty() {
                    nodos.push(NodoGrafo { id, estado, pos });
                }
            } else {
                let id = texto(item);
                if !id.is_empty() {
                    nodos.push(NodoGrafo {
                        id,
                        estado: "unvisited".into(),
                        pos: None,
                    });
                }
            }
        }
    }

    let mut aristas: Vec<AristaGrafo> = Vec::new();
    if let Some(arr) = b.get("edges").and_then(Value::as_array) {
        if arr.len() > MAX_ARISTAS {
            return Err(ErrorDiagrama::new(format!(
                "hay {} aristas; el máximo es {MAX_ARISTAS}",
                arr.len()
            )));
        }
        for item in arr {
            if let Some(o) = item.as_object() {
                let desde = o.get("from").map(texto).unwrap_or_default();
                let hasta = o.get("to").map(texto).unwrap_or_default();
                let peso = o
                    .get("weight")
                    .or_else(|| o.get("w"))
                    .filter(|v| !v.is_null())
                    .map(texto);
                let estado = o
                    .get("state")
                    .and_then(Value::as_str)
                    .unwrap_or("normal")
                    .to_string();
                let dir = o.get("directed").map(es_truthy).unwrap_or(dirigido);
                if !desde.is_empty() && !hasta.is_empty() {
                    aristas.push(AristaGrafo {
                        desde,
                        hasta,
                        peso,
                        estado,
                        dirigida: dir,
                    });
                }
            } else if let Some(s) = item.as_str() {
                let (partes, dir) = if let Some((a, rest)) = s.split_once("->") {
                    ((a, rest), true)
                } else if let Some((a, rest)) = s.split_once('-') {
                    ((a, rest), dirigido)
                } else {
                    continue;
                };
                let (hasta, peso) = match partes.1.split_once(':') {
                    Some((h, w)) => (h.trim().to_string(), Some(w.trim().to_string())),
                    None => (partes.1.trim().to_string(), None),
                };
                aristas.push(AristaGrafo {
                    desde: partes.0.trim().to_string(),
                    hasta,
                    peso,
                    estado: "normal".into(),
                    dirigida: dir,
                });
            }
        }
    }

    // Agregar nodos implícitos desde las aristas
    for ar in &aristas {
        for id in [&ar.desde, &ar.hasta] {
            if !nodos.iter().any(|n| &n.id == id) && nodos.len() < MAX_NODOS {
                nodos.push(NodoGrafo {
                    id: id.clone(),
                    estado: "unvisited".into(),
                    pos: None,
                });
            }
        }
    }
    if nodos.is_empty() {
        return Err(ErrorDiagrama::new("falta 'nodes' o 'edges'"));
    }

    let top = encabezado(c, b, "");
    let r_nodo = 18.0_f64;
    let cx = 170.0_f64;
    let cy = top + 120.0;
    let radio = (76.0 + nodos.len() as f64 * 4.0).min(106.0);

    let mut coords: HashMap<&str, (f64, f64)> = HashMap::new();
    let n_tot = nodos.len();
    for (i, nd) in nodos.iter().enumerate() {
        let (x, y) = if let Some((px, py)) = nd.pos {
            (28.0 + px, top + 28.0 + py)
        } else {
            let ang = -PI / 2.0 + 2.0 * PI * (i as f64) / (n_tot as f64);
            (cx + radio * ang.cos(), cy + radio * ang.sin())
        };
        coords.insert(nd.id.as_str(), (x, y));
    }

    let col_vis = color_acento(c, Some("green"), 1);
    let col_front = color_acento(c, Some("amber"), 2);
    let col_cyc = color_acento(c, Some("red"), 4);

    // Aristas
    for ar in &aristas {
        let (Some(&(x1, y1)), Some(&(x2, y2))) =
            (coords.get(ar.desde.as_str()), coords.get(ar.hasta.as_str()))
        else {
            continue;
        };
        let dx = x2 - x1;
        let dy = y2 - y1;
        let dist = dx.hypot(dy).max(1.0);
        let ux = dx / dist;
        let uy = dy / dist;
        let sx = x1 + ux * r_nodo;
        let sy = y1 + uy * r_nodo;
        let ex = x2 - ux * (r_nodo + if ar.dirigida { 3.0 } else { 0.0 });
        let ey = y2 - uy * (r_nodo + if ar.dirigida { 3.0 } else { 0.0 });

        let (col, grosor, dash) = match ar.estado.as_str() {
            "tree" | "tree-edge" => (c.pal.accent_primary.as_ref(), 2.4, ""),
            "cycle" => (col_cyc.as_str(), 2.4, "5 3"),
            _ => (c.pal.stroke_sub.as_ref(), 1.5, ""),
        };
        let dash_attr = if dash.is_empty() {
            String::new()
        } else {
            format!(r#" stroke-dasharray="{dash}""#)
        };
        let marker = if ar.dirigida {
            format!(
                r#" marker-end="url(#flecha-{}-{})""#,
                if ar.estado == "tree" || ar.estado == "tree-edge" {
                    "main"
                } else {
                    "sub"
                },
                c.sufijo
            )
        } else {
            String::new()
        };
        c.add(format!(
            r#"<line x1="{sx:.1}" y1="{sy:.1}" x2="{ex:.1}" y2="{ey:.1}" stroke="{col}" stroke-width="{grosor:.1}"{dash_attr}{marker}/>"#
        ));
        if let Some(ref w) = ar.peso {
            let mx = (sx + ex) / 2.0 - uy * 11.0;
            let my = (sy + ey) / 2.0 + ux * 11.0;
            c.t(mx, my + 3.0, w, 9.5, 700, "textMain", "middle", MONO);
        }
    }

    // Nodos
    let mut max_x = 0.0_f64;
    let mut max_y = 0.0_f64;
    for nd in &nodos {
        let (x, y) = coords[nd.id.as_str()];
        let (stroke, fill_op, stroke_w) = match nd.estado.as_str() {
            "visited" => (col_vis.clone(), "0.22", 2.0),
            "frontier" => (col_front.clone(), "0.24", 2.0),
            "cycle" => (col_cyc.clone(), "0.22", 2.0),
            _ => (c.pal.stroke_main.to_string(), "0.0", 1.6),
        };
        c.add(format!(
            r#"<circle cx="{x:.1}" cy="{y:.1}" r="{r_nodo:.1}" fill="{}" stroke="{stroke}" stroke-width="{stroke_w:.1}"/>"#,
            c.pal.background
        ));
        if fill_op != "0.0" {
            c.add(format!(
                r#"<circle cx="{x:.1}" cy="{y:.1}" r="{r_nodo:.1}" fill="{stroke}" fill-opacity="{fill_op}"/>"#
            ));
        }
        if !en_blanco {
            c.t(x, y + 4.5, &nd.id, 11.5, 700, "textMain", "middle", MONO);
        }
        max_x = max_x.max(x + r_nodo + 20.0);
        max_y = max_y.max(y + r_nodo + 22.0);
    }

    // Leyenda compacta si hay estados
    let hay_estados = nodos.iter().any(|n| n.estado != "unvisited");
    if hay_estados {
        c.t(
            14.0,
            max_y + 4.0,
            "verde: visited · ámbar: frontier · sin relleno: unvisited",
            9.0,
            500,
            "textSub",
            "start",
            SANS,
        );
        max_y += 14.0;
    }

    Ok((max_x.max(300.0), max_y))
}
