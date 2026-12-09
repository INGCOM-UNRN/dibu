//! Diagrama de Lazo de Control (`loop_diagram` — ISA-5.4):
//! columnas por ubicación física (campo, caja de empalme, marshalling, DCS), dispositivos,
//! borneras y cableado eléctrico/neumático.

use dibu_core::{
    ancho_texto, encabezado, str_opt, valor_str, Bloque, ErrorDiagrama, Lienzo, Punto, MONO, SANS,
};
use serde_json::Value;
use std::collections::HashMap;

struct Zona {
    id: String,
    label: String,
}

struct Dispositivo {
    id: String,
    tag: String,
    label: String,
    zona: usize,
    es_bornera: bool,
    pines: Vec<String>,
}

struct Cable {
    from: String,
    to: String,
    label: String,
    kind: String,
}

fn err(msg: impl Into<String>) -> ErrorDiagrama {
    ErrorDiagrama::new(format!("loop_diagram: {}", msg.into()))
}

fn texto_opt(m: &serde_json::Map<String, Value>, k: &str) -> String {
    m.get(k)
        .filter(|v| !v.is_null())
        .map(valor_str)
        .unwrap_or_default()
}

fn nombre_zona_defecto(id: &str) -> String {
    match id {
        "field" => "Campo".into(),
        "junction_box" => "Caja de Empalme".into(),
        "marshalling" => "Gabinete Marshalling".into(),
        "dcs" => "DCS / Sala de Control".into(),
        "plc" => "PLC / SIS".into(),
        otro => otro.to_string(),
    }
}

pub fn render_loop_diagram(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let mut zonas: Vec<Zona> = Vec::new();
    if let Some(zv) = b.get("zones").filter(|v| !v.is_null()) {
        let Some(arr) = zv.as_array() else {
            return Err(err(
                "'zones' tiene que ser una lista de nombres o {id, label}",
            ));
        };
        for (i, z) in arr.iter().enumerate() {
            if let Some(s) = z.as_str() {
                zonas.push(Zona {
                    id: s.to_string(),
                    label: nombre_zona_defecto(s),
                });
            } else if let Some(m) = z.as_object() {
                let id = texto_opt(m, "id");
                if id.is_empty() {
                    return Err(err(format!("zones[{i}]: falta id")));
                }
                let label = {
                    let l = texto_opt(m, "label");
                    if l.is_empty() {
                        nombre_zona_defecto(&id)
                    } else {
                        l
                    }
                };
                zonas.push(Zona { id, label });
            } else {
                return Err(err(format!("zones[{i}]: formato inválido")));
            }
        }
    } else {
        for id in ["field", "junction_box", "marshalling", "dcs"] {
            zonas.push(Zona {
                id: id.into(),
                label: nombre_zona_defecto(id),
            });
        }
    }
    if zonas.is_empty() {
        return Err(err("'zones' no puede estar vacía"));
    }
    let idx_zona: HashMap<String, usize> = zonas
        .iter()
        .enumerate()
        .map(|(i, z)| (z.id.clone(), i))
        .collect();

    let mut items: Vec<Dispositivo> = Vec::new();
    let leer_pines = |m: &serde_json::Map<String, Value>, k: &str| -> Vec<String> {
        m.get(k)
            .and_then(Value::as_array)
            .map(|a| a.iter().map(valor_str).collect())
            .unwrap_or_default()
    };

    if let Some(dv) = b.get("devices").filter(|v| !v.is_null()) {
        let Some(arr) = dv.as_array() else {
            return Err(err("'devices' tiene que ser una lista"));
        };
        for (i, v) in arr.iter().enumerate() {
            let Some(m) = v.as_object() else {
                return Err(err(format!("devices[{i}] tiene que ser un diccionario")));
            };
            let id = texto_opt(m, "id");
            if id.is_empty() {
                return Err(err(format!("devices[{i}]: falta id")));
            }
            let z_id = texto_opt(m, "zone");
            let Some(&zi) = idx_zona.get(&z_id) else {
                return Err(err(format!("devices[{i}].zone: zona desconocida {z_id:?}")));
            };
            let tag = {
                let t = texto_opt(m, "tag");
                if t.is_empty() {
                    id.clone()
                } else {
                    t
                }
            };
            let mut pines = leer_pines(m, "terminals");
            if pines.is_empty() {
                pines = leer_pines(m, "pins");
            }
            items.push(Dispositivo {
                id,
                tag,
                label: texto_opt(m, "label"),
                zona: zi,
                es_bornera: false,
                pines,
            });
        }
    }

    if let Some(tv) = b.get("terminals").filter(|v| !v.is_null()) {
        let Some(arr) = tv.as_array() else {
            return Err(err("'terminals' tiene que ser una lista"));
        };
        for (i, v) in arr.iter().enumerate() {
            let Some(m) = v.as_object() else {
                return Err(err(format!("terminals[{i}] tiene que ser un diccionario")));
            };
            let id = texto_opt(m, "id");
            if id.is_empty() {
                return Err(err(format!("terminals[{i}]: falta id")));
            }
            let z_id = texto_opt(m, "zone");
            let Some(&zi) = idx_zona.get(&z_id) else {
                return Err(err(format!(
                    "terminals[{i}].zone: zona desconocida {z_id:?}"
                )));
            };
            let tag = {
                let t = texto_opt(m, "label");
                if t.is_empty() {
                    id.clone()
                } else {
                    t
                }
            };
            let mut pines = leer_pines(m, "pins");
            if pines.is_empty() {
                pines = vec!["+".into(), "-".into()];
            }
            items.push(Dispositivo {
                id,
                tag,
                label: String::new(),
                zona: zi,
                es_bornera: true,
                pines,
            });
        }
    }

    if items.is_empty() {
        return Err(err(
            "se necesita al menos un elemento en 'devices' o 'terminals'",
        ));
    }

    let mut cables: Vec<Cable> = Vec::new();
    if let Some(wv) = b.get("wires").filter(|v| !v.is_null()) {
        let Some(arr) = wv.as_array() else {
            return Err(err("'wires' tiene que ser una lista"));
        };
        for (i, v) in arr.iter().enumerate() {
            let Some(m) = v.as_object() else {
                return Err(err(format!("wires[{i}] tiene que ser un diccionario")));
            };
            let from = texto_opt(m, "from");
            let to = texto_opt(m, "to");
            if from.is_empty() || to.is_empty() {
                return Err(err(format!("wires[{i}]: faltan from y to")));
            }
            let kind = {
                let k = texto_opt(m, "kind");
                if k.is_empty() {
                    "signal".into()
                } else {
                    k
                }
            };
            cables.push(Cable {
                from,
                to,
                label: texto_opt(m, "label"),
                kind,
            });
        }
    }

    let loop_name = str_opt(b, "loop").unwrap_or("");
    let titulo_defecto = if loop_name.is_empty() {
        String::new()
    } else {
        format!("Diagrama de Lazo — {loop_name}")
    };
    let top = encabezado(c, b, &titulo_defecto);

    let col_w = 175.0_f64;
    let x0 = 12.0;
    let y_cab = top + 6.0;
    let cab_h = 26.0;
    let y_body = y_cab + cab_h + 16.0;
    let total_w = col_w * zonas.len() as f64;

    // Agrupar ítems por zona y calcular posiciones.
    let mut por_zona: Vec<Vec<usize>> = vec![Vec::new(); zonas.len()];
    for (idx, it) in items.iter().enumerate() {
        por_zona[it.zona].push(idx);
    }

    // Posición de cada caja (x, y, w, h) y mapa de puntos de conexión (izq, der) por "id" y "id.pin".
    let mut cajas: Vec<(f64, f64, f64, f64)> = vec![(0.0, 0.0, 0.0, 0.0); items.len()];
    let mut puntos_izq: HashMap<String, Punto> = HashMap::new();
    let mut puntos_der: HashMap<String, Punto> = HashMap::new();
    let mut max_y = y_body + 90.0;

    for (zi, lista) in por_zona.iter().enumerate() {
        let cx = x0 + (zi as f64 + 0.5) * col_w;
        let mut y = y_body;
        for &idx in lista {
            let it = &items[idx];
            let (bw, bh) = if it.es_bornera {
                let n = it.pines.len().max(2) as f64;
                (54.0_f64, 20.0 + n * 18.0)
            } else {
                let tw = ancho_texto(&it.tag, 10.0)
                    .max(ancho_texto(&it.label, 8.5))
                    .max(70.0)
                    + 26.0;
                let n_p = it.pines.len();
                let h_base: f64 = if it.label.is_empty() { 34.0 } else { 46.0 };
                let h_pines = if n_p > 0 {
                    16.0 + n_p as f64 * 16.0
                } else {
                    0.0
                };
                (tw.min(col_w - 30.0), h_base.max(h_pines))
            };
            let bx = cx - bw / 2.0;
            cajas[idx] = (bx, y, bw, bh);
            puntos_izq.insert(it.id.clone(), (bx, y + bh / 2.0));
            puntos_der.insert(it.id.clone(), (bx + bw, y + bh / 2.0));

            let pin_y0 = y + 20.0;
            let pin_paso = if it.es_bornera { 18.0 } else { 16.0 };
            for (pi, pin) in it.pines.iter().enumerate() {
                let py = pin_y0 + (pi as f64 + 0.5) * pin_paso;
                let key = format!("{}.{}", it.id, pin);
                puntos_izq.insert(key.clone(), (bx, py));
                puntos_der.insert(key, (bx + bw, py));
            }
            y += bh + 28.0;
            max_y = max_y.max(y);
        }
    }

    let body_h = (max_y - y_cab).max(140.0);

    // Columnas de zonas y cabeceras.
    c.r(x0, y_cab, total_w, cab_h, "fillHeader", 1.2, 0.0);
    for (zi, z) in zonas.iter().enumerate() {
        let zx = x0 + zi as f64 * col_w;
        c.t(
            zx + col_w / 2.0,
            y_cab + 16.5,
            &z.label,
            9.5,
            700,
            "textMain",
            "middle",
            SANS,
        );
        if zi > 0 {
            c.linea(zx, y_cab, zx, y_cab + cab_h, "strokeMain", 1.0, None, "");
            c.linea(
                zx,
                y_cab + cab_h,
                zx,
                y_cab + body_h,
                "strokeMuted",
                1.0,
                None,
                "6 4",
            );
        }
    }
    c.add(format!(
        r#"<rect x="{x0:.1}" y="{y_cab:.1}" width="{total_w:.1}" height="{body_h:.1}" fill="none" stroke="{}" stroke-width="1.2"/>"#,
        c.pal.stroke_main
    ));

    // Dibujar cables antes de los dispositivos.
    for (ci, cab) in cables.iter().enumerate() {
        let Some(&p_from_r) = puntos_der.get(&cab.from) else {
            return Err(err(format!(
                "wires[{ci}].from: borne/dispositivo desconocido {:?}",
                cab.from
            )));
        };
        let Some(&p_to_l) = puntos_izq.get(&cab.to) else {
            return Err(err(format!(
                "wires[{ci}].to: borne/dispositivo desconocido {:?}",
                cab.to
            )));
        };
        let (p1, p2) = if p_from_r.0 <= p_to_l.0 {
            (p_from_r, p_to_l)
        } else {
            let p_from_l = puntos_izq[&cab.from];
            let p_to_r = puntos_der[&cab.to];
            (p_from_l, p_to_r)
        };
        let xm = (p1.0 + p2.0) / 2.0;
        let (grosor, dash) = match cab.kind.as_str() {
            "power" => (1.8, ""),
            "pneumatic" => (1.4, "8 3"),
            "shielded" | "pair" => (1.3, ""),
            _ => (1.2, ""),
        };
        let d = format!(
            "M {:.1} {:.1} L {xm:.1} {:.1} L {xm:.1} {:.1} L {:.1} {:.1}",
            p1.0, p1.1, p1.1, p2.1, p2.0, p2.1
        );
        let dash_attr = if dash.is_empty() {
            String::new()
        } else {
            format!(r#" stroke-dasharray="{dash}""#)
        };
        c.add(format!(
            r#"<path d="{d}" fill="none" stroke="{}" stroke-width="{grosor}"{dash_attr}/>"#,
            c.pal.stroke_main
        ));
        if cab.kind == "shielded" {
            // Óvalo de malla apantallada en el punto medio.
            let my = (p1.1 + p2.1) / 2.0;
            c.add(format!(
                r#"<ellipse cx="{xm:.1}" cy="{my:.1}" rx="4" ry="8" fill="none" stroke="{}" stroke-width="0.9" stroke-dasharray="2 2"/>"#,
                c.pal.stroke_sub
            ));
        }
        if !cab.label.is_empty() {
            let lx = (p1.0 + xm) / 2.0;
            let ly = p1.1 - 5.0;
            c.t(lx, ly, &cab.label, 8.0, 600, "textSub", "middle", MONO);
        }
    }

    // Dibujar dispositivos y borneras.
    for (idx, it) in items.iter().enumerate() {
        let (bx, by, bw, bh) = cajas[idx];
        if it.es_bornera {
            c.r(bx, by, bw, bh, "fillCell", 1.4, 2.0);
            c.r(bx, by, bw, 18.0, "fillHeader", 1.0, 0.0);
            c.t(
                bx + bw / 2.0,
                by + 12.5,
                &it.tag,
                8.5,
                700,
                "textMain",
                "middle",
                MONO,
            );
            for (pi, pin) in it.pines.iter().enumerate() {
                let py = by + 20.0 + (pi as f64 + 0.5) * 18.0;
                if pi > 0 {
                    c.linea(
                        bx,
                        by + 20.0 + pi as f64 * 18.0,
                        bx + bw,
                        by + 20.0 + pi as f64 * 18.0,
                        "strokeSub",
                        0.6,
                        None,
                        "",
                    );
                }
                c.punto(bx, py, "strokeMain", 2.5);
                c.punto(bx + bw, py, "strokeMain", 2.5);
                c.t(
                    bx + bw / 2.0,
                    py + 3.2,
                    pin,
                    8.0,
                    600,
                    "textMain",
                    "middle",
                    MONO,
                );
            }
        } else {
            c.r(bx, by, bw, bh, "fillCell", 1.6, 4.0);
            c.t(
                bx + bw / 2.0,
                by + 15.0,
                &it.tag,
                10.0,
                700,
                "textMain",
                "middle",
                MONO,
            );
            if !it.label.is_empty() {
                c.t(
                    bx + bw / 2.0,
                    by + 28.0,
                    &it.label,
                    8.5,
                    400,
                    "textSub",
                    "middle",
                    SANS,
                );
            }
            for (pi, pin) in it.pines.iter().enumerate() {
                let py = by + 20.0 + (pi as f64 + 0.5) * 16.0;
                c.punto(bx, py, "strokeMain", 2.2);
                c.punto(bx + bw, py, "strokeMain", 2.2);
                c.t(
                    bx + bw - 5.0,
                    py + 3.0,
                    pin,
                    7.5,
                    600,
                    "textSub",
                    "end",
                    MONO,
                );
            }
        }
    }

    Ok((x0 + total_w + 12.0, y_cab + body_h + 12.0))
}

#[cfg(test)]
mod tests {
    use dibu_core::Registro;
    use serde_json::json;

    #[test]
    fn diagrama_de_lazo_isa54_con_zonas_borneras_y_cables() {
        let mut reg = Registro::new();
        crate::registrar(&mut reg);
        let b = json!({
            "type": "loop_diagram",
            "loop": "LIC-101",
            "devices": [
                {"id": "LT101", "tag": "LT-101", "label": "Transmisor Nivel", "zone": "field", "terminals": ["+", "-"]},
                {"id": "AI01", "tag": "AI-01", "label": "Tarjeta DCS", "zone": "dcs", "terminals": ["+", "-"]}
            ],
            "terminals": [
                {"id": "JB1", "label": "JB-101", "zone": "junction_box", "pins": ["1", "2"]},
                {"id": "TB1", "label": "TB-M01", "zone": "marshalling", "pins": ["1", "2"]}
            ],
            "wires": [
                {"from": "LT101.+", "to": "JB1.1", "label": "4-20 mA (+)", "kind": "shielded"},
                {"from": "LT101.-", "to": "JB1.2", "kind": "shielded"},
                {"from": "JB1.1", "to": "TB1.1", "kind": "pair"},
                {"from": "JB1.2", "to": "TB1.2", "kind": "pair"},
                {"from": "TB1.1", "to": "AI01.+", "label": "24 VDC", "kind": "power"},
                {"from": "TB1.2", "to": "AI01.-", "kind": "power"}
            ]
        });
        let svg = reg.renderizar(b.as_object().unwrap(), true).unwrap();
        assert!(svg.contains("LIC-101") && svg.contains("LT-101") && svg.contains("JB-101"));
        assert!(svg.contains("4-20 mA (+)"));
    }
}
