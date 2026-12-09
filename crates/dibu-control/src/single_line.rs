//! Diagrama Unifilar Eléctrico Simplificado (`single_line` — IEC 60617):
//! barras, transformadores, interruptores, motores, UPS, generadores, relés y cargas.

use crate::math::numero;
use dibu_core::{encabezado, valor_str, Bloque, ErrorDiagrama, Lienzo, Punto, MONO, SANS};
use serde_json::Value;
use std::collections::HashMap;

const ELEMENTOS: &[&str] = &[
    "bus",
    "transformer",
    "breaker",
    "motor",
    "ups",
    "generator",
    "relay",
    "load",
    "feeder",
];

struct Elem {
    kind: &'static str,
    label: String,
    specs: String,
    voltage: String,
    state: String,
    length: f64,
    u: Punto,
    x: f64,
    y: f64,
    hw: f64,
    hh: f64,
}

struct Conex {
    from: String,
    to: String,
    label: String,
}

fn err(msg: impl Into<String>) -> ErrorDiagrama {
    ErrorDiagrama::new(format!("single_line: {}", msg.into()))
}

fn texto_opt(m: &serde_json::Map<String, Value>, k: &str) -> String {
    m.get(k)
        .filter(|v| !v.is_null())
        .map(valor_str)
        .unwrap_or_default()
}

pub fn render_single_line(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let g = match b.get("grid").filter(|v| !v.is_null()) {
        Some(v) => numero(v, "single_line.grid")?.clamp(30.0, 200.0),
        None => 72.0,
    };

    let Some(el_v) = b.get("elements").and_then(Value::as_array) else {
        return Err(err(
            "falta 'elements' (lista de {id, kind, label, at, ...})",
        ));
    };
    if el_v.is_empty() {
        return Err(err("'elements' no puede estar vacía"));
    }

    let mut elems = Vec::with_capacity(el_v.len());
    let mut por_id: HashMap<String, usize> = HashMap::new();
    let mut auto_col = 0usize;

    for (i, v) in el_v.iter().enumerate() {
        let Some(m) = v.as_object() else {
            return Err(err(format!("elements[{i}] tiene que ser un diccionario")));
        };
        let id = texto_opt(m, "id");
        if id.is_empty() {
            return Err(err(format!("elements[{i}]: falta id")));
        }
        let kind_s = texto_opt(m, "kind");
        let Some(&kind) = ELEMENTOS.iter().find(|k| **k == kind_s) else {
            return Err(err(format!(
                "elements[{i}].kind: {kind_s:?} (valen {})",
                ELEMENTOS.join(", ")
            )));
        };
        let u = match m.get("at").filter(|v| !v.is_null()) {
            Some(Value::Array(a)) if a.len() == 2 => (
                numero(&a[0], &format!("elements[{i}].at[0]"))?,
                numero(&a[1], &format!("elements[{i}].at[1]"))?,
            ),
            Some(_) => return Err(err(format!("elements[{i}].at: se espera [x, y]"))),
            None => {
                // Posición automática por nivel según el tipo de equipo eléctrico.
                let fila = match kind {
                    "generator" | "feeder" => 0.0,
                    "transformer" => 1.5,
                    "bus" => 3.0,
                    "breaker" | "relay" => 4.2,
                    _ => 5.6,
                };
                let col = auto_col as f64 * 2.0 + 1.0;
                auto_col += 1;
                (col, fila)
            }
        };
        let length = match m.get("length").filter(|v| !v.is_null()) {
            Some(v) => numero(v, &format!("elements[{i}].length"))?.clamp(1.0, 30.0),
            None => 4.0,
        };
        let label = {
            let l = texto_opt(m, "label");
            if l.is_empty() {
                id.clone()
            } else {
                l
            }
        };
        por_id.insert(id.clone(), i);
        elems.push(Elem {
            kind,
            label,
            specs: texto_opt(m, "specs"),
            voltage: texto_opt(m, "voltage"),
            state: texto_opt(m, "state"),
            length,
            u,
            x: 0.0,
            y: 0.0,
            hw: 0.0,
            hh: 0.0,
        });
    }

    let mut conns = Vec::new();
    if let Some(cv) = b.get("connections").filter(|v| !v.is_null()) {
        let Some(arr) = cv.as_array() else {
            return Err(err(
                "'connections' tiene que ser una lista de {from, to, label?}",
            ));
        };
        for (i, v) in arr.iter().enumerate() {
            let Some(m) = v.as_object() else {
                return Err(err(format!(
                    "connections[{i}] tiene que ser un diccionario"
                )));
            };
            let from = texto_opt(m, "from");
            let to = texto_opt(m, "to");
            if !por_id.contains_key(&from) {
                return Err(err(format!(
                    "connections[{i}].from: elemento desconocido {from:?}"
                )));
            }
            if !por_id.contains_key(&to) {
                return Err(err(format!(
                    "connections[{i}].to: elemento desconocido {to:?}"
                )));
            }
            conns.push(Conex {
                from,
                to,
                label: texto_opt(m, "label"),
            });
        }
    }

    let top = encabezado(c, b, "");
    let min_x = elems
        .iter()
        .map(|e| e.u.0 - if e.kind == "bus" { e.length / 2.0 } else { 0.8 })
        .fold(f64::INFINITY, f64::min);
    let min_y = elems
        .iter()
        .map(|e| e.u.1 - 0.8)
        .fold(f64::INFINITY, f64::min);
    let ox = 28.0 - min_x * g;
    let oy = top + 24.0 - min_y * g;

    for e in &mut elems {
        e.x = ox + e.u.0 * g;
        e.y = oy + e.u.1 * g;
        let (hw, hh) = match e.kind {
            "bus" => (e.length * g / 2.0, 3.0),
            "transformer" => (15.0, 24.0),
            "breaker" => (9.0, 9.0),
            "motor" | "generator" => (17.0, 17.0),
            "ups" => (22.0, 15.0),
            "relay" => (12.0, 12.0),
            _ => (12.0, 12.0),
        };
        e.hw = hw;
        e.hh = hh;
    }

    // Conexiones ortogonales (detrás de los símbolos).
    for con in &conns {
        let a = &elems[por_id[&con.from]];
        let z = &elems[por_id[&con.to]];
        let (ax, ay) = if a.kind == "bus" {
            let cx = z.x.clamp(a.x - a.hw + 8.0, a.x + a.hw - 8.0);
            (cx, a.y)
        } else {
            (a.x, a.y + if z.y >= a.y { a.hh } else { -a.hh })
        };
        let (zx, zy) = if z.kind == "bus" {
            let cx = a.x.clamp(z.x - z.hw + 8.0, z.x + z.hw - 8.0);
            (cx, z.y)
        } else {
            (z.x, z.y + if a.y <= z.y { -z.hh } else { z.hh })
        };
        if (ax - zx).abs() < 0.5 {
            c.linea(ax, ay, zx, zy, "strokeMain", 1.6, None, "");
        } else {
            let ym = (ay + zy) / 2.0;
            c.add(format!(
                r#"<path d="M {ax:.1} {ay:.1} L {ax:.1} {ym:.1} L {zx:.1} {ym:.1} L {zx:.1} {zy:.1}" fill="none" stroke="{}" stroke-width="1.6"/>"#,
                c.pal.stroke_main
            ));
        }
        if a.kind == "bus" {
            c.punto(ax, ay, "strokeMain", 3.0);
        }
        if z.kind == "bus" {
            c.punto(zx, zy, "strokeMain", 3.0);
        }
        if !con.label.is_empty() {
            let mx = (ax + zx) / 2.0 + 6.0;
            let my = (ay + zy) / 2.0;
            c.t(mx, my, &con.label, 8.0, 600, "textSub", "start", MONO);
        }
    }

    // Dibujar elementos eléctricos (IEC 60617).
    let bg = c.pal.background.clone();
    let st = c.pal.stroke_main.clone();
    let mut max_x = 120.0_f64;
    let mut max_y = top + 80.0_f64;

    for e in &elems {
        let (x, y) = (e.x, e.y);
        match e.kind {
            "bus" => {
                c.linea(x - e.hw, y, x + e.hw, y, "strokeMain", 4.5, None, "");
                let titulo = if e.voltage.is_empty() {
                    e.label.clone()
                } else {
                    format!("{} ({})", e.label, e.voltage)
                };
                c.t(
                    x + e.hw + 8.0,
                    y + 3.5,
                    &titulo,
                    9.5,
                    700,
                    "textMain",
                    "start",
                    MONO,
                );
                max_x = max_x.max(x + e.hw + 90.0);
            }
            "transformer" => {
                let r = 13.0;
                c.add(format!(r#"<circle cx="{x:.1}" cy="{:.1}" r="{r}" fill="{bg}" stroke="{st}" stroke-width="1.8"/>"#, y - 8.0));
                c.add(format!(r#"<circle cx="{x:.1}" cy="{:.1}" r="{r}" fill="none" stroke="{st}" stroke-width="1.8"/>"#, y + 8.0));
                c.t(
                    x + 20.0,
                    y - 2.0,
                    &e.label,
                    9.0,
                    700,
                    "textMain",
                    "start",
                    MONO,
                );
                if !e.specs.is_empty() {
                    c.t(
                        x + 20.0,
                        y + 10.0,
                        &e.specs,
                        8.0,
                        400,
                        "textSub",
                        "start",
                        SANS,
                    );
                }
            }
            "breaker" => {
                let s = 9.0;
                let fill: &str = if e.state == "open" {
                    &bg
                } else {
                    &c.pal.fill_header
                };
                c.add(format!(
                    r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" fill="{fill}" stroke="{st}" stroke-width="1.6"/>"#,
                    x - s, y - s, 2.0 * s, 2.0 * s
                ));
                c.linea(
                    x - s * 0.65,
                    y - s * 0.65,
                    x + s * 0.65,
                    y + s * 0.65,
                    "strokeMain",
                    1.2,
                    None,
                    "",
                );
                c.linea(
                    x - s * 0.65,
                    y + s * 0.65,
                    x + s * 0.65,
                    y - s * 0.65,
                    "strokeMain",
                    1.2,
                    None,
                    "",
                );
                c.t(
                    x + s + 5.0,
                    y + 3.5,
                    &e.label,
                    8.5,
                    700,
                    "textMain",
                    "start",
                    MONO,
                );
            }
            "motor" | "generator" => {
                let r = 17.0;
                let letra = if e.kind == "motor" { "M" } else { "G" };
                c.add(format!(r#"<circle cx="{x:.1}" cy="{y:.1}" r="{r}" fill="{bg}" stroke="{st}" stroke-width="1.8"/>"#));
                c.t(x, y + 5.0, letra, 13.0, 700, "textMain", "middle", SANS);
                c.t(
                    x,
                    y + r + 13.0,
                    &e.label,
                    9.0,
                    700,
                    "textMain",
                    "middle",
                    MONO,
                );
                if !e.specs.is_empty() {
                    c.t(
                        x,
                        y + r + 24.0,
                        &e.specs,
                        8.0,
                        400,
                        "textSub",
                        "middle",
                        SANS,
                    );
                }
            }
            "ups" => {
                c.r(
                    x - e.hw,
                    y - e.hh,
                    2.0 * e.hw,
                    2.0 * e.hh,
                    "fillCell",
                    1.6,
                    2.0,
                );
                c.linea(
                    x - e.hw,
                    y + e.hh,
                    x + e.hw,
                    y - e.hh,
                    "strokeMain",
                    1.2,
                    None,
                    "",
                );
                c.t(
                    x - e.hw + 6.0,
                    y - 2.0,
                    "~",
                    10.0,
                    700,
                    "textMain",
                    "start",
                    MONO,
                );
                c.t(
                    x + e.hw - 6.0,
                    y + 10.0,
                    "=",
                    10.0,
                    700,
                    "textMain",
                    "end",
                    MONO,
                );
                c.t(
                    x,
                    y + e.hh + 13.0,
                    &e.label,
                    9.0,
                    700,
                    "textMain",
                    "middle",
                    MONO,
                );
                if !e.specs.is_empty() {
                    c.t(
                        x,
                        y + e.hh + 24.0,
                        &e.specs,
                        8.0,
                        400,
                        "textSub",
                        "middle",
                        SANS,
                    );
                }
            }
            "relay" => {
                let r = 12.0;
                c.add(format!(r#"<circle cx="{x:.1}" cy="{y:.1}" r="{r}" fill="{bg}" stroke="{st}" stroke-width="1.4"/>"#));
                let cod = if e.specs.is_empty() {
                    &e.label
                } else {
                    &e.specs
                };
                c.t(x, y + 3.5, cod, 8.0, 700, "textMain", "middle", MONO);
            }
            _ => {
                // load / feeder
                c.add(format!(
                    r#"<path d="M {x:.1} {:.1} L {x:.1} {:.1} M {:.1} {:.1} L {x:.1} {:.1} L {:.1} {:.1}" fill="none" stroke="{st}" stroke-width="1.8"/>"#,
                    y - 10.0, y + 10.0, x - 6.0, y + 3.0, y + 10.0, x + 6.0, y + 3.0
                ));
                c.t(x, y + 23.0, &e.label, 9.0, 700, "textMain", "middle", MONO);
                if !e.specs.is_empty() {
                    c.t(x, y + 34.0, &e.specs, 8.0, 400, "textSub", "middle", SANS);
                }
            }
        }
        max_x = max_x.max(x + e.hw + 70.0);
        max_y = max_y.max(y + e.hh + 44.0);
    }

    Ok((max_x, max_y))
}

#[cfg(test)]
mod tests {
    use dibu_core::Registro;
    use serde_json::json;

    #[test]
    fn unifilar_electrico_con_barra_transformador_interruptores_y_ups() {
        let mut reg = Registro::new();
        crate::registrar(&mut reg);
        let b = json!({
            "type": "single_line",
            "title": "Unifilar Eléctrico 13.2 kV / 400 V",
            "elements": [
                {"id": "G1", "kind": "generator", "label": "RED 13.2 kV", "at": [3, 0]},
                {"id": "T1", "kind": "transformer", "label": "TR-01", "specs": "1000 kVA", "at": [3, 1.5]},
                {"id": "B1", "kind": "bus", "label": "CCM-01", "voltage": "400 V", "length": 6, "at": [3, 3]},
                {"id": "CB1", "kind": "breaker", "label": "QF-01", "at": [1, 4.2]},
                {"id": "CB2", "kind": "breaker", "label": "QF-02", "at": [3, 4.2]},
                {"id": "CB3", "kind": "breaker", "label": "QF-03", "state": "open", "at": [5, 4.2]},
                {"id": "M1", "kind": "motor", "label": "C-051A", "specs": "250 kW", "at": [1, 5.5]},
                {"id": "M2", "kind": "motor", "label": "P-101A", "specs": "45 kW", "at": [3, 5.5]},
                {"id": "U1", "kind": "ups", "label": "UPS-ESD", "specs": "20 kVA", "at": [5, 5.5]}
            ],
            "connections": [
                {"from": "G1", "to": "T1"},
                {"from": "T1", "to": "B1"},
                {"from": "B1", "to": "CB1"},
                {"from": "B1", "to": "CB2"},
                {"from": "B1", "to": "CB3"},
                {"from": "CB1", "to": "M1"},
                {"from": "CB2", "to": "M2"},
                {"from": "CB3", "to": "U1"}
            ]
        });
        let svg = reg.renderizar(b.as_object().unwrap(), true).unwrap();
        assert!(
            svg.contains("CCM-01 (400 V)") && svg.contains("C-051A") && svg.contains("UPS-ESD")
        );
    }
}
