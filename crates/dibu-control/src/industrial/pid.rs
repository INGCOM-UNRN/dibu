use super::*;

// --- P&ID (ISA-5.1) ------------------------------------------------------------------------

pub(super) const EQUIPOS: &[&str] = &[
    "tank",
    "vessel",
    "reactor",
    "column",
    "pump",
    "compressor",
    "air_cooler",
    "safety_valve",
    "filter",
    "orifice",
    "offpage",
    "control_valve",
    "valve",
    "heat_exchanger",
];
pub(super) const UBICACIONES: &[&str] = &["field", "panel", "panel_back", "dcs", "plc"];
pub(super) const LINEAS: &[&str] = &["process", "electric", "pneumatic", "data", "capillary"];

pub(super) struct Pieza {
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) mw: f64,
    pub(super) mh: f64,
    pub(super) circular: bool,
    pub(super) descarga: Option<Punto>,
    pub(super) actuador: Option<Punto>,
}

impl Pieza {
    pub(super) fn borde(&self, hacia: Punto) -> Punto {
        let (dx, dy) = (hacia.0 - self.x, hacia.1 - self.y);
        if dx == 0.0 && dy == 0.0 {
            return (self.x, self.y);
        }
        if self.circular {
            let n = dx.hypot(dy);
            return (self.x + dx / n * self.mw, self.y + dy / n * self.mw);
        }
        let tx = if dx != 0.0 {
            self.mw / dx.abs()
        } else {
            f64::INFINITY
        };
        let ty = if dy != 0.0 {
            self.mh / dy.abs()
        } else {
            f64::INFINITY
        };
        let t = tx.min(ty);
        (self.x + dx * t, self.y + dy * t)
    }
}

// --- Disposición automática -------------------------------------------------------------------

/// Tamaño en unidades de la grilla (ancho, alto) de un equipo, como lo dibuja `dibujar_equipo`.
pub(super) fn tam_equipo(e: &Bloque) -> Punto {
    let tipo = str_opt(e, "kind").unwrap_or("");
    let vertical = str_opt(e, "orientation") == Some("v");
    let tam = |def: Punto| -> Punto {
        e.get("size")
            .and_then(Value::as_array)
            .filter(|a| a.len() == 2)
            .and_then(|a| Some((a[0].as_f64()?, a[1].as_f64()?)))
            .unwrap_or(def)
    };
    match tipo {
        "tank" => tam((2.0, 2.4)),
        "vessel" => tam((1.4, 2.6)),
        "reactor" => tam((1.8, 2.4)),
        "column" => tam((1.0, 4.0)),
        "pump" => (0.84, 0.84),
        "compressor" => (1.0, 1.0),
        "air_cooler" => (1.8, 0.7),
        "safety_valve" => (0.6, 0.6),
        "filter" => (0.8, 1.2),
        "orifice" => (0.3, 0.5),
        "offpage" => (1.6, 0.5),
        "control_valve" | "valve" if vertical => (0.43, 0.72),
        "control_valve" | "valve" => (0.72, 0.43),
        _ => (0.9, 0.9),
    }
}

/// Las posiciones de los equipos e instrumentos de un bloque `instrumentation`: las que trae y
/// las que elige la disposición automática (`dibu_core::disposicion`) para los que no tienen
/// `at`. Con `todas`, se recalculan también las que trae.
pub fn disponer(b: &Bloque, todas: bool) -> Result<Vec<Posicion>, ErrorDiagrama> {
    use dibu_core::disposicion::{disponer as disponer_nodos, Arista, Clase, Nodo, Tipo};
    /// Un extremo de línea: el nodo, el desplazamiento del puerto y su dirección.
    type Extremo = (usize, Punto, Option<dibu_core::disposicion::Dir>);
    let lista = |clave: &str| -> Vec<Bloque> {
        b.get(clave)
            .and_then(Value::as_array)
            .map(|l| l.iter().filter_map(|v| v.as_object().cloned()).collect())
            .unwrap_or_default()
    };
    let (equipos, instrumentos) = (lista("equipment"), lista("instruments"));
    let fijo = |e: &Bloque, donde: String| -> Result<Option<Punto>, ErrorDiagrama> {
        match e.get("at").filter(|v| !v.is_null()) {
            Some(v) if !todas => Ok(Some(par_coords(v, 1.0, &donde)?)),
            _ => Ok(None),
        }
    };
    let mut nodos = Vec::new();
    let mut ids: Vec<String> = Vec::new();
    for (i, e) in equipos.iter().enumerate() {
        let tam = tam_equipo(e);
        let es_valvula = matches!(str_opt(e, "kind"), Some("control_valve" | "valve"));
        nodos.push(Nodo {
            tam,
            fijo: fijo(e, format!("equipment[{i}].at"))?,
            clase: Clase::Equipo,
            rotulo: if str_opt(e, "label").is_some() && !es_valvula {
                0.4
            } else {
                0.0
            },
            grupo: None,
        });
        ids.push(e.get("id").map(valor_str).unwrap_or_default());
    }
    for (i, e) in instrumentos.iter().enumerate() {
        nodos.push(Nodo {
            tam: (0.9, 0.9),
            fijo: fijo(e, format!("instruments[{i}].at"))?,
            clase: Clase::Instrumento,
            rotulo: 0.0,
            grupo: None,
        });
        ids.push(e.get("id").map(valor_str).unwrap_or_default());
    }
    let n_piezas = nodos.len();
    let mut anclas: Vec<Punto> = Vec::new();
    let mut aristas = Vec::new();
    let lineas = lista("lines");
    for l in &lineas {
        let tipo = str_opt(l, "kind").unwrap_or("process");
        // Un extremo: nodo, desplazamiento del puerto (unidades) y dirección.
        let mut extremo = |clave: &str| -> Option<Extremo> {
            let v = l.get(clave)?;
            if v.is_array() {
                let p = par_coords(v, 1.0, "").ok()?;
                let k = anclas.iter().position(|q| *q == p).unwrap_or_else(|| {
                    anclas.push(p);
                    anclas.len() - 1
                });
                return Some((n_piezas + k, (0.0, 0.0), None));
            }
            let id = valor_str(v);
            let k = ids.iter().position(|x| *x == id)?;
            if k < equipos.len() {
                let e = &equipos[k];
                let kind = str_opt(e, "kind").unwrap_or("");
                // Los mismos puntos que usa el dibujo (ver `lugar` en el render).
                if clave == "from" && kind == "pump" {
                    return Some((k, (0.55, -0.42), Some((1.0, 0.0))));
                }
                let actuador = matches!(kind, "control_valve" | "valve")
                    && if clave == "to" {
                        bool_opt(l, "toActuator", tipo != "process")
                    } else {
                        bool_opt(l, "fromActuator", false)
                    };
                if actuador {
                    return Some(if str_opt(e, "orientation") == Some("v") {
                        (k, (0.79, 0.0), Some((1.0, 0.0)))
                    } else {
                        (k, (0.0, -0.79), Some((0.0, -1.0)))
                    });
                }
            }
            Some((k, (0.0, 0.0), None))
        };
        let (Some((a, off_a, dir_a)), Some((z, off_b, dir_b))) = (extremo("from"), extremo("to"))
        else {
            continue;
        };
        aristas.push(Arista {
            a,
            b: z,
            off_a,
            dir_a,
            off_b,
            dir_b,
            tipo: if tipo == "process" {
                Tipo::Proceso
            } else {
                Tipo::Senial
            },
        });
    }
    nodos.extend(anclas.iter().map(|&p| Nodo {
        tam: (0.0, 0.0),
        fijo: Some(p),
        clase: Clase::Punto,
        rotulo: 0.0,
        grupo: None,
    }));
    let mut pos = disponer_nodos(&nodos, &aristas);
    // `instrumentation` dibuja en `at × grid` desde el origen: lo automático no puede quedar
    // en coordenadas negativas (se cortaría). Se corre todo junto, con un margen.
    let auto: Vec<usize> = (0..n_piezas).filter(|&k| nodos[k].fijo.is_none()).collect();
    let borde = |f: fn(&Punto) -> f64, k: usize, t: f64| f(&pos[k]) - t / 2.0;
    let min_x = auto
        .iter()
        .map(|&k| borde(|p| p.0, k, nodos[k].tam.0))
        .fold(f64::INFINITY, f64::min);
    let min_y = auto
        .iter()
        .map(|&k| borde(|p| p.1, k, nodos[k].tam.1))
        .fold(f64::INFINITY, f64::min);
    let (dx, dy) = ((0.3 - min_x).max(0.0), (0.3 - min_y).max(0.0));
    if (dx > 0.0 || dy > 0.0) && min_x.is_finite() {
        for &k in &auto {
            pos[k] = (
                ((pos[k].0 + dx) * 100.0).round() / 100.0,
                ((pos[k].1 + dy) * 100.0).round() / 100.0,
            );
        }
    }
    let mut salida = Vec::with_capacity(n_piezas);
    for k in 0..n_piezas {
        let (lista, indice) = if k < equipos.len() {
            ("equipment", k)
        } else {
            ("instruments", k - equipos.len())
        };
        salida.push(Posicion {
            lista,
            indice,
            id: ids[k].clone(),
            at: pos[k],
            tam: nodos[k].tam,
            automatica: nodos[k].fijo.is_none(),
        });
    }
    Ok(salida)
}

/// Si el tramo ortogonal `a`–`b` pasa por adentro de la pieza.
pub(super) fn cruza(p: &Pieza, a: Punto, b: Punto) -> bool {
    let (x0, x1) = (a.0.min(b.0), a.0.max(b.0));
    let (y0, y1) = (a.1.min(b.1), a.1.max(b.1));
    x0 < p.x + p.mw && x1 > p.x - p.mw && y0 < p.y + p.mh && y1 > p.y - p.mh
}

/// El bloque con los `at` que faltan completados, o `None` si los tiene todos.
pub(super) fn completar(b: &Bloque) -> Result<Option<Bloque>, ErrorDiagrama> {
    let falta = ["equipment", "instruments"].iter().any(|clave| {
        b.get(*clave).and_then(Value::as_array).is_some_and(|l| {
            l.iter().any(|e| {
                e.as_object()
                    .is_some_and(|o| o.get("at").is_none_or(Value::is_null))
            })
        })
    });
    if !falta {
        return Ok(None);
    }
    let mut nuevo = b.clone();
    for p in disponer(b, false)? {
        if let Some(e) = nuevo
            .get_mut(p.lista)
            .and_then(|l| l.get_mut(p.indice))
            .and_then(Value::as_object_mut)
        {
            e.insert("at".into(), serde_json::json!([p.at.0, p.at.1]));
        }
    }
    Ok(Some(nuevo))
}

pub(super) fn par_coords(val: &Value, g: f64, donde: &str) -> Result<Punto, ErrorDiagrama> {
    let Some(arr) = val.as_array() else {
        return Err(ErrorDiagrama::new(format!("{donde}: se espera [x, y]")));
    };
    if arr.len() != 2 {
        return Err(ErrorDiagrama::new(format!("{donde}: se espera [x, y]")));
    }
    let x = numero(&arr[0], donde)? * g;
    let y = numero(&arr[1], donde)? * g;
    if !x.is_finite() || !y.is_finite() || x.abs() > 1_000_000.0 || y.abs() > 1_000_000.0 {
        return Err(ErrorDiagrama::new(format!(
            "{donde}: coordenadas fuera de rango finito"
        )));
    }
    Ok((x, y))
}

pub(super) fn dibujar_equipo(
    c: &mut Lienzo,
    e: &Bloque,
    g: f64,
    donde: &str,
) -> Result<Pieza, ErrorDiagrama> {
    let tipo = str_opt(e, "kind").unwrap_or("");
    if !EQUIPOS.contains(&tipo) {
        return Err(ErrorDiagrama::new(format!(
            "{donde}.kind: {tipo:?} (valen {})",
            EQUIPOS.join(", ")
        )));
    }
    let (x, y) = par_coords(&e["at"], g, &format!("{donde}.at"))?;
    let etiqueta = str_opt(e, "label").unwrap_or("");
    let bg = c.pal.background.clone();
    let trazo = format!(r#"stroke="{}" stroke-width="1.8""#, c.pal.stroke_main);
    match tipo {
        "tank" | "vessel" | "reactor" | "column" => {
            let def = match tipo {
                "tank" => (2.0, 2.4),
                "vessel" => (1.4, 2.6),
                "reactor" => (1.8, 2.4),
                _ => (1.0, 4.0),
            };
            let (w, h) = match e.get("size") {
                Some(v) => par_coords(v, g, &format!("{donde}.size"))?,
                None => (def.0 * g, def.1 * g),
            };
            if w < 0.0 || h < 0.0 {
                return Err(ErrorDiagrama::new(format!(
                    "{donde}.size: las dimensiones no pueden ser negativas"
                )));
            }
            if tipo == "tank" {
                c.add(format!(
                    r##"<path d="M {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1}" fill="{bg}" {trazo}/>"##,
                    x - w / 2.0, y - h / 2.0,
                    x - w / 2.0, y + h / 2.0,
                    x + w / 2.0, y + h / 2.0,
                    x + w / 2.0, y - h / 2.0
                ));
                if let Some(lv_val) = e.get("level").filter(|v| !v.is_null()) {
                    let lv = numero(lv_val, &format!("{donde}.level"))?;
                    if !(0.0..=1.0).contains(&lv) {
                        return Err(ErrorDiagrama::new(format!(
                            "{donde}.level: tiene que estar entre 0 y 1"
                        )));
                    }
                    let yl = y + h / 2.0 - lv * h;
                    if !yl.is_finite() {
                        return Err(ErrorDiagrama::new(format!(
                            "{donde}.level: posición de nivel fuera de rango finito"
                        )));
                    }
                    c.linea(
                        x - w / 2.0 + 4.0,
                        yl,
                        x + w / 2.0 - 4.0,
                        yl,
                        "strokeSub",
                        1.0,
                        None,
                        "5 3",
                    );
                }
            } else {
                let radio = (w / 2.0).min(h / 4.0);
                c.add(format!(
                    r##"<rect x="{:.1}" y="{:.1}" width="{w:.1}" height="{h:.1}" rx="{:.1}" ry="{radio:.1}" fill="{bg}" {trazo}/>"##,
                    x - w / 2.0,
                    y - h / 2.0,
                    w / 2.0
                ));
                if tipo == "column" {
                    for k in 1..8 {
                        let yk = y - h / 2.0 + radio + k as f64 * (h - 2.0 * radio) / 8.0;
                        c.linea(
                            x - w / 2.0,
                            yk,
                            x + w / 2.0 - w * 0.25 * (k % 2) as f64,
                            yk,
                            "strokeSub",
                            0.9,
                            None,
                            "",
                        );
                    }
                }
                if tipo == "reactor" {
                    let tope = y - h / 2.0;
                    c.add(format!(
                        r##"<circle cx="{x:.1}" cy="{:.1}" r="10" fill="{bg}" {trazo}/>"##,
                        tope - 16.0
                    ));
                    c.t(x, tope - 12.0, "M", 10.0, 700, "textMain", "middle", MONO);
                    c.linea(x, tope - 6.0, x, y + h * 0.25, "strokeMain", 1.5, None, "");
                    c.add(format!(
                        r#"<path d="M {:.1} {:.1} L {:.1} {:.1} M {:.1} {:.1} L {:.1} {:.1}" {trazo}/>"#,
                        x - w * 0.28, y + h * 0.18,
                        x + w * 0.28, y + h * 0.32,
                        x - w * 0.28, y + h * 0.32,
                        x + w * 0.28, y + h * 0.18
                    ));
                }
            }
            if !etiqueta.is_empty() {
                c.t(
                    x,
                    y + h / 2.0 + 14.0,
                    etiqueta,
                    10.0,
                    700,
                    "textMain",
                    "middle",
                    MONO,
                );
            }
            Ok(Pieza {
                x,
                y,
                mw: w / 2.0,
                mh: h / 2.0,
                circular: false,
                descarga: None,
                actuador: None,
            })
        }
        "pump" => {
            let r = 0.42 * g;
            c.add(format!(
                r#"<path d="M {:.1} {:.1} L {:.1} {:.1} M {:.1} {:.1} L {:.1} {:.1} M {:.1} {:.1} L {:.1} {:.1}" {trazo}/>"#,
                x - r * 0.8, y + r * 1.25, x - r * 0.45, y + r * 0.7,
                x + r * 0.8, y + r * 1.25, x + r * 0.45, y + r * 0.7,
                x - r, y + r * 1.25, x + r, y + r * 1.25
            ));
            c.add(format!(
                r##"<circle cx="{x:.1}" cy="{y:.1}" r="{r:.1}" fill="{bg}" {trazo}/>"##
            ));
            c.linea(x, y - r, x + r * 1.3, y - r, "strokeMain", 1.8, None, "");
            if !etiqueta.is_empty() {
                c.t(
                    x,
                    y + r * 1.25 + 14.0,
                    etiqueta,
                    10.0,
                    700,
                    "textMain",
                    "middle",
                    MONO,
                );
            }
            Ok(Pieza {
                x,
                y,
                mw: r,
                mh: r,
                circular: true,
                descarga: Some((x + r * 1.3, y - r)),
                actuador: None,
            })
        }
        "control_valve" | "valve" => {
            let a = 0.36 * g;
            let vertical = str_opt(e, "orientation") == Some("v");
            if vertical {
                c.add(format!(
                    r##"<path d="M {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} Z" fill="{bg}" {trazo}/>"##,
                    x - a * 0.6, y - a, x + a * 0.6, y - a, x - a * 0.6, y + a, x + a * 0.6, y + a
                ));
            } else {
                c.add(format!(
                    r##"<path d="M {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} Z" fill="{bg}" {trazo}/>"##,
                    x - a, y - a * 0.6, x - a, y + a * 0.6, x + a, y - a * 0.6, x + a, y + a * 0.6
                ));
            }
            let mut tope = y;
            let mut actuador = (x, y);
            if tipo == "control_valve" {
                if vertical {
                    c.linea(x, y, x + a * 1.6, y, "strokeMain", 1.5, None, "");
                    c.add(format!(
                        r##"<path d="M {:.1} {:.1} A {:.1} {:.1} 0 0 1 {:.1} {:.1} Z" fill="{bg}" {trazo}/>"##,
                        x + a * 1.6, y - a * 0.8, a * 0.6, a * 0.8, x + a * 1.6, y + a * 0.8
                    ));
                    actuador = (x + a * 2.2, y);
                } else {
                    c.linea(x, y, x, y - a * 1.6, "strokeMain", 1.5, None, "");
                    c.add(format!(
                        r##"<path d="M {:.1} {:.1} A {:.1} {:.1} 0 0 1 {:.1} {:.1} Z" fill="{bg}" {trazo}/>"##,
                        x - a * 0.8, y - a * 1.6, a * 0.8, a * 0.6, x + a * 0.8, y - a * 1.6
                    ));
                    tope = y - a * 2.2;
                    actuador = (x, tope);
                }
            }
            if !etiqueta.is_empty() {
                if vertical {
                    c.t(
                        x - a - 4.0,
                        y + 4.0,
                        etiqueta,
                        10.0,
                        700,
                        "textMain",
                        "end",
                        MONO,
                    );
                } else {
                    let ly = if tipo == "control_valve" {
                        tope + 2.0
                    } else {
                        y - a - 4.0
                    };
                    c.t(
                        x + a + 4.0,
                        ly,
                        etiqueta,
                        10.0,
                        700,
                        "textMain",
                        "start",
                        MONO,
                    );
                }
            }
            Ok(Pieza {
                x,
                y,
                mw: if vertical { a * 0.6 } else { a },
                mh: if vertical { a } else { a * 0.6 },
                circular: false,
                descarga: None,
                actuador: Some(actuador),
            })
        }
        "compressor" => {
            let r = 0.5 * g;
            c.add(format!(
                r##"<circle cx="{x:.1}" cy="{y:.1}" r="{r:.1}" fill="{bg}" {trazo}/>"##
            ));
            c.add(format!(
                r#"<path d="M {:.1} {:.1} L {:.1} {:.1} M {:.1} {:.1} L {:.1} {:.1}" fill="none" {trazo}/>"#,
                x - r * 0.7, y - r * 0.7, x + r * 0.7, y - r * 0.35,
                x - r * 0.7, y + r * 0.7, x + r * 0.7, y + r * 0.35
            ));
            if !etiqueta.is_empty() {
                c.t(
                    x,
                    y + r + 14.0,
                    etiqueta,
                    10.0,
                    700,
                    "textMain",
                    "middle",
                    MONO,
                );
            }
            Ok(Pieza {
                x,
                y,
                mw: r,
                mh: r,
                circular: true,
                descarga: None,
                actuador: None,
            })
        }
        "air_cooler" => {
            let (w, h) = (1.8 * g, 0.7 * g);
            c.add(format!(
                r##"<rect x="{:.1}" y="{:.1}" width="{w:.1}" height="{h:.1}" fill="{bg}" {trazo}/>"##,
                x - w / 2.0, y - h / 2.0
            ));
            let r = h * 0.38;
            let yf = y + h / 2.0 + r + 2.0;
            c.add(format!(
                r##"<circle cx="{x:.1}" cy="{yf:.1}" r="{r:.1}" fill="{bg}" {trazo}/>"##
            ));
            if !etiqueta.is_empty() {
                c.t(
                    x,
                    yf + r + 12.0,
                    etiqueta,
                    10.0,
                    700,
                    "textMain",
                    "middle",
                    MONO,
                );
            }
            Ok(Pieza {
                x,
                y,
                mw: w / 2.0,
                mh: h / 2.0,
                circular: false,
                descarga: None,
                actuador: None,
            })
        }
        "safety_valve" => {
            let s = 0.32 * g;
            c.add(format!(
                r##"<path d="M {:.1} {:.1} L {:.1} {:.1} L {x:.1} {y:.1} Z M {:.1} {:.1} L {:.1} {:.1} L {x:.1} {y:.1} Z" fill="{bg}" {trazo}/>"##,
                x - s * 0.55, y + s, x + s * 0.55, y + s,
                x + s, y - s * 0.55, x + s, y + s * 0.55
            ));
            c.linea(x, y, x, y - s * 1.2, "strokeMain", 1.4, None, "");
            if !etiqueta.is_empty() {
                c.t(
                    x,
                    y - s * 1.3 - 4.0,
                    etiqueta,
                    10.0,
                    700,
                    "textMain",
                    "middle",
                    MONO,
                );
            }
            Ok(Pieza {
                x,
                y,
                mw: s,
                mh: s,
                circular: false,
                descarga: None,
                actuador: None,
            })
        }
        "filter" => {
            let (w, h) = (0.8 * g, 1.2 * g);
            c.add(format!(
                r##"<rect x="{:.1}" y="{:.1}" width="{w:.1}" height="{h:.1}" fill="{bg}" {trazo}/>"##,
                x - w / 2.0, y - h / 2.0
            ));
            c.linea(
                x - w / 2.0,
                y - h / 2.0,
                x + w / 2.0,
                y + h / 2.0,
                "strokeMain",
                1.2,
                None,
                "5 3",
            );
            if !etiqueta.is_empty() {
                c.t(
                    x,
                    y + h / 2.0 + 14.0,
                    etiqueta,
                    10.0,
                    700,
                    "textMain",
                    "middle",
                    MONO,
                );
            }
            Ok(Pieza {
                x,
                y,
                mw: w / 2.0,
                mh: h / 2.0,
                circular: false,
                descarga: None,
                actuador: None,
            })
        }
        "orifice" => {
            let h = 0.5 * g;
            c.linea(
                x - 2.5,
                y - h / 2.0,
                x - 2.5,
                y + h / 2.0,
                "strokeMain",
                1.8,
                None,
                "",
            );
            c.linea(
                x + 2.5,
                y - h / 2.0,
                x + 2.5,
                y + h / 2.0,
                "strokeMain",
                1.8,
                None,
                "",
            );
            if !etiqueta.is_empty() {
                c.t(
                    x,
                    y - h / 2.0 - 5.0,
                    etiqueta,
                    10.0,
                    700,
                    "textMain",
                    "middle",
                    MONO,
                );
            }
            Ok(Pieza {
                x,
                y,
                mw: 4.0,
                mh: h / 2.0,
                circular: false,
                descarga: None,
                actuador: None,
            })
        }
        "offpage" => {
            let (w, h) = (1.6 * g, 0.5 * g);
            let punta = h * 0.6;
            let (izq, der, arr, aba) = (x - w / 2.0, x + w / 2.0, y - h / 2.0, y + h / 2.0);
            c.add(format!(
                r##"<path d="M {izq:.1} {arr:.1} L {:.1} {arr:.1} L {der:.1} {y:.1} L {:.1} {aba:.1} L {izq:.1} {aba:.1} Z" fill="{bg}" {trazo}/>"##,
                der - punta, der - punta
            ));
            if !etiqueta.is_empty() {
                c.t(
                    x - punta / 4.0,
                    y + 3.5,
                    etiqueta,
                    9.0,
                    700,
                    "textMain",
                    "middle",
                    SANS,
                );
            }
            Ok(Pieza {
                x,
                y,
                mw: w / 2.0,
                mh: h / 2.0,
                circular: false,
                descarga: None,
                actuador: None,
            })
        }
        _ => {
            // heat_exchanger
            let r = 0.45 * g;
            c.add(format!(
                r##"<circle cx="{x:.1}" cy="{y:.1}" r="{r:.1}" fill="{bg}" {trazo}/>"##
            ));
            c.add(format!(
                r#"<path d="M {:.1} {y:.1} L {:.1} {y:.1} L {:.1} {:.1} L {:.1} {:.1} L {:.1} {y:.1} L {:.1} {y:.1}" fill="none" {trazo}/>"#,
                x - r, x - r * 0.5, x - r * 0.25, y - r * 0.45, x + r * 0.25, y + r * 0.45, x + r * 0.5, x + r
            ));
            if !etiqueta.is_empty() {
                c.t(
                    x,
                    y + r + 14.0,
                    etiqueta,
                    10.0,
                    700,
                    "textMain",
                    "middle",
                    MONO,
                );
            }
            Ok(Pieza {
                x,
                y,
                mw: r,
                mh: r,
                circular: true,
                descarga: None,
                actuador: None,
            })
        }
    }
}

pub(super) fn dibujar_instrumento(
    c: &mut Lienzo,
    e: &Bloque,
    g: f64,
    donde: &str,
) -> Result<Pieza, ErrorDiagrama> {
    let ubicacion = str_opt(e, "location").unwrap_or("field");
    if !UBICACIONES.contains(&ubicacion) {
        return Err(ErrorDiagrama::new(format!(
            "{donde}.location: {ubicacion:?} (valen {})",
            UBICACIONES.join(", ")
        )));
    }
    let (x, y) = par_coords(&e["at"], g, &format!("{donde}.at"))?;
    let r = 0.4 * g;
    let bg = c.pal.background.clone();
    let trazo = format!(r#"stroke="{}" stroke-width="1.5""#, c.pal.stroke_main);
    if matches!(ubicacion, "dcs" | "plc") {
        c.add(format!(
            r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" fill="{bg}" {trazo}/>"##,
            x - r,
            y - r,
            2.0 * r,
            2.0 * r
        ));
    }
    if ubicacion == "plc" {
        c.add(format!(
            r##"<path d="M {x:.1} {:.1} L {:.1} {y:.1} L {x:.1} {:.1} L {:.1} {y:.1} Z" fill="{bg}" {trazo}/>"##,
            y - r, x + r, y + r, x - r
        ));
    } else {
        c.add(format!(
            r##"<circle cx="{x:.1}" cy="{y:.1}" r="{r:.1}" fill="{bg}" {trazo}/>"##
        ));
    }
    if matches!(ubicacion, "panel" | "dcs") {
        c.linea(x - r, y, x + r, y, "strokeMain", 1.2, None, "");
    } else if ubicacion == "panel_back" {
        c.linea(x - r, y, x + r, y, "strokeMain", 1.2, None, "3 2");
    }
    let tag = str_opt(e, "tag").unwrap_or("");
    let (letras, num) = if let Some((a, b)) = tag.split_once(' ') {
        (a, b.trim())
    } else {
        let l = tag.trim_end_matches(|ch: char| ch.is_ascii_digit() || ch == '-');
        (l, tag[l.len()..].trim_matches('-'))
    };
    if bool_opt(e, "blank", false) {
        c.vacio(x - r * 0.6, x + r * 0.6, y - 4.0);
        c.vacio(x - r * 0.6, x + r * 0.6, y + r * 0.6);
    } else {
        let tam_l = if letras.chars().count() > 3 {
            8.0
        } else {
            10.0
        };
        let tam_n = match num.chars().count() {
            0..=4 => 9.0,
            5..=6 => 7.0,
            _ => 6.0,
        };
        c.t(x, y - 4.0, letras, tam_l, 700, "textMain", "middle", SANS);
        c.t(x, y + r * 0.55, num, tam_n, 400, "textMain", "middle", SANS);
    }
    Ok(Pieza {
        x,
        y,
        mw: r,
        mh: r,
        circular: !matches!(ubicacion, "dcs" | "plc"),
        descarga: None,
        actuador: None,
    })
}

pub(super) fn marcas_linea(c: &mut Lienzo, puntos: &[Punto], tipo: &str) {
    let mut resto = 13.0;
    for win in puntos.windows(2) {
        let ((x1, y1), (x2, y2)) = (win[0], win[1]);
        let largo = (x2 - x1).hypot(y2 - y1);
        if largo == 0.0 {
            continue;
        }
        let (ux, uy) = ((x2 - x1) / largo, (y2 - y1) / largo);
        let mut s = resto;
        while s < largo - 6.0 {
            let (px, py) = (x1 + ux * s, y1 + uy * s);
            match tipo {
                "pneumatic" => {
                    for corrido in [-3.0, 3.0] {
                        let (qx, qy) = (px + ux * corrido, py + uy * corrido);
                        c.linea(
                            qx - uy * 5.0 + ux * 3.0,
                            qy + ux * 5.0 + uy * 3.0,
                            qx + uy * 5.0 - ux * 3.0,
                            qy - ux * 5.0 - uy * 3.0,
                            "strokeMain",
                            1.0,
                            None,
                            "",
                        );
                    }
                }
                "data" => {
                    c.add(format!(
                        r#"<circle cx="{px:.1}" cy="{py:.1}" r="2.6" fill="{}" stroke="{}" stroke-width="1"/>"#,
                        c.pal.background,
                        c.pal.stroke_main
                    ));
                }
                "capillary" => {
                    c.linea(
                        px - 3.0,
                        py - 3.0,
                        px + 3.0,
                        py + 3.0,
                        "strokeMain",
                        1.0,
                        None,
                        "",
                    );
                    c.linea(
                        px - 3.0,
                        py + 3.0,
                        px + 3.0,
                        py - 3.0,
                        "strokeMain",
                        1.0,
                        None,
                        "",
                    );
                }
                _ => {}
            }
            s += 26.0;
        }
        resto = s - largo;
    }
}

pub fn render_instrumentation(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    dibujar_instrumentacion(c, b, None)
}

/// Las líneas (índice en `lines`) a las que la disposición automática les eligió la esquina
/// `vh` (la que cruza menos piezas): con los `at` escritos volverían a `hv`, así que
/// `dibu layout` les escribe `route: vh`. Con `todas`, como si ninguna pieza tuviera `at`.
pub fn rutas_automaticas(b: &Bloque, todas: bool) -> Result<Vec<usize>, ErrorDiagrama> {
    let mut b = b.clone();
    if todas {
        for lista in ["equipment", "instruments"] {
            if let Some(Value::Array(l)) = b.get_mut(lista) {
                l.iter_mut().filter_map(Value::as_object_mut).for_each(|e| {
                    e.remove("at");
                });
            }
        }
    }
    let mut marcas = Vec::new();
    let mut c = Lienzo::new(dibu_core::Paleta::para(true), String::new());
    dibujar_instrumentacion(&mut c, &b, Some(&mut marcas))?;
    Ok(marcas)
}

pub(super) fn dibujar_instrumentacion(
    c: &mut Lienzo,
    b: &Bloque,
    mut marcas: Option<&mut Vec<usize>>,
) -> Result<Punto, ErrorDiagrama> {
    // Sin `at`, la posición la elige la disposición automática.
    let completado = completar(b)?;
    let automatica = completado.is_some();
    let b = completado.as_ref().unwrap_or(b);
    let g = match b.get("grid") {
        None | Some(Value::Null) => 50.0,
        Some(v) => numero(v, "instrumentation.grid")?,
    };
    if g < 0.0 {
        return Err(ErrorDiagrama::new(
            "instrumentation: grid no puede ser negativo",
        ));
    }
    let top = encabezado(c, b, "") + 10.0;
    c.add(format!(r#"<g transform="translate(0 {top})">"#));
    let equipos = b
        .get("equipment")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let instrumentos = b
        .get("instruments")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if equipos.is_empty() && instrumentos.is_empty() {
        return Err(ErrorDiagrama::new(
            "instrumentation: falta equipment o instruments",
        ));
    }
    let mut medidas = c.sub_lienzo();
    let mut piezas: HashMap<String, Pieza> = HashMap::new();
    for (i, e) in equipos.iter().enumerate() {
        let Some(obj) = e.as_object() else {
            return Err(ErrorDiagrama::new(format!(
                "equipment[{i}]: necesita id, kind y at: [x, y]"
            )));
        };
        if !obj.contains_key("id") || !obj.contains_key("at") {
            return Err(ErrorDiagrama::new(format!(
                "equipment[{i}]: necesita id, kind y at: [x, y]"
            )));
        }
        let id = valor_str(&obj["id"]);
        piezas.insert(
            id,
            dibujar_equipo(&mut medidas, obj, g, &format!("equipment[{i}]"))?,
        );
    }
    for (i, e) in instrumentos.iter().enumerate() {
        let Some(obj) = e.as_object() else {
            return Err(ErrorDiagrama::new(format!(
                "instruments[{i}]: necesita id, tag y at: [x, y]"
            )));
        };
        if !obj.contains_key("id") || !obj.contains_key("at") {
            return Err(ErrorDiagrama::new(format!(
                "instruments[{i}]: necesita id, tag y at: [x, y]"
            )));
        }
        let id = valor_str(&obj["id"]);
        piezas.insert(
            id,
            dibujar_instrumento(&mut medidas, obj, g, &format!("instruments[{i}]"))?,
        );
    }

    let mut ancho = piezas.values().map(|p| p.x + p.mw).fold(0.0_f64, f64::max) + 60.0;
    let mut alto = piezas.values().map(|p| p.y + p.mh).fold(0.0_f64, f64::max) + 30.0;
    let lineas = b
        .get("lines")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    for (i, lv) in lineas.iter().enumerate() {
        let Some(linea) = lv.as_object() else {
            continue;
        };
        let donde = format!("lines[{i}]");
        let tipo = str_opt(linea, "kind").unwrap_or("process");
        if !LINEAS.contains(&tipo) {
            return Err(ErrorDiagrama::new(format!(
                "{donde}.kind: {tipo:?} (valen {})",
                LINEAS.join(", ")
            )));
        }
        let lugar = |ref_v: Option<&Value>,
                     clave: &str|
         -> Result<(Option<&Pieza>, Punto), ErrorDiagrama> {
            let Some(rv) = ref_v else {
                return Err(ErrorDiagrama::new(format!(
                    "{donde}.{clave}: falta referencia"
                )));
            };
            if rv.is_array() {
                return Ok((None, par_coords(rv, g, &format!("{donde}.{clave}"))?));
            }
            let id = valor_str(rv);
            let Some(pieza) = piezas.get(&id) else {
                return Err(ErrorDiagrama::new(format!(
                    "{donde}.{clave}: no hay un equipo ni un instrumento {id:?}"
                )));
            };
            if clave == "from" {
                if let Some(d) = pieza.descarga {
                    return Ok((None, d));
                }
                if bool_opt(linea, "fromActuator", false) {
                    if let Some(a) = pieza.actuador {
                        return Ok((None, a));
                    }
                }
            }
            if clave == "to" && bool_opt(linea, "toActuator", tipo != "process") {
                if let Some(a) = pieza.actuador {
                    return Ok((None, a));
                }
            }
            Ok((Some(pieza), (pieza.x, pieza.y)))
        };

        let (a, pa) = lugar(linea.get("from"), "from")?;
        let (z, pz) = lugar(linea.get("to"), "to")?;
        let mut intermedios = Vec::new();
        if let Some(arr) = linea.get("via").and_then(Value::as_array) {
            for p in arr {
                intermedios.push(par_coords(p, g, &format!("{donde}.via"))?);
            }
        }
        if intermedios.is_empty() && pa.0 != pz.0 && pa.1 != pz.1 {
            let hv = (pz.0, pa.1);
            let vh = (pa.0, pz.1);
            let esquina = match str_opt(linea, "route") {
                Some("vh") => vh,
                Some(_) => hv,
                // Con la disposición automática, sin `route`: la esquina que hace cruzar
                // menos piezas (sin contar los extremos).
                None if automatica => {
                    let cruces = |q: Punto| {
                        piezas
                            .values()
                            .filter(|p| {
                                !a.is_some_and(|x| std::ptr::eq(x, *p))
                                    && !z.is_some_and(|x| std::ptr::eq(x, *p))
                            })
                            .filter(|p| cruza(p, pa, q) || cruza(p, q, pz))
                            .count()
                    };
                    if cruces(vh) < cruces(hv) {
                        if let Some(m) = marcas.as_deref_mut() {
                            m.push(i);
                        }
                        vh
                    } else {
                        hv
                    }
                }
                None => hv,
            };
            intermedios.push(esquina);
        }
        let mut puntos = Vec::with_capacity(intermedios.len() + 2);
        puntos.push(pa);
        puntos.extend(intermedios);
        puntos.push(pz);
        if let Some(pa_ref) = a {
            puntos[0] = pa_ref.borde(puntos[1]);
        }
        if let Some(pz_ref) = z {
            let n = puntos.len();
            puntos[n - 1] = pz_ref.borde(puntos[n - 2]);
        }
        let camino: String = puntos
            .iter()
            .map(|(x, y)| format!("{x:.1} {y:.1}"))
            .collect::<Vec<_>>()
            .join(" L ");
        let estilo = match tipo {
            "process" => r#"stroke-width="2.2""#,
            "electric" => r#"stroke-width="1.2" stroke-dasharray="7 4""#,
            _ => r#"stroke-width="1.2""#,
        };
        let flecha = bool_opt(linea, "arrow", tipo == "process");
        let marca = if flecha {
            format!(r#" marker-end="url(#flecha-main-{})""#, c.sufijo)
        } else {
            String::new()
        };
        c.add(format!(
            r#"<path d="M {camino}" fill="none" stroke="{}" {estilo}{marca}/>"#,
            c.pal.stroke_main
        ));
        if matches!(tipo, "pneumatic" | "data" | "capillary") {
            marcas_linea(c, &puntos, tipo);
        }
        if let Some(lbl) = str_opt(linea, "label") {
            let seg = puntos
                .windows(2)
                .max_by(|a, b| {
                    let la = (a[1].0 - a[0].0).hypot(a[1].1 - a[0].1);
                    let lb = (b[1].0 - b[0].0).hypot(b[1].1 - b[0].1);
                    la.total_cmp(&lb)
                })
                .unwrap();
            let ((x1, y1), (x2, y2)) = (seg[0], seg[1]);
            let vertical = (x2 - x1).abs() < (y2 - y1).abs();
            let (lx, ly) = if vertical {
                ((x1 + x2) / 2.0 + 7.0, (y1 + y2) / 2.0 + 4.0)
            } else {
                ((x1 + x2) / 2.0, (y1 + y2) / 2.0 - 6.0)
            };
            c.add(format!(
                r#"<text x="{lx:.1}" y="{ly:.1}" text-anchor="{}" font-family="{}" font-size="{}" fill="{}">{}</text>"#,
                if vertical { "start" } else { "middle" },
                c.font_sans(),
                dibu_core::fmt_num_clean(c.font_size(10.0)),
                c.pal.text_sub,
                esc(lbl)
            ));
        }
        for &(x, y) in &puntos {
            ancho = ancho.max(x + 40.0);
            alto = alto.max(y + 20.0);
        }
    }

    for (i, e) in equipos.iter().enumerate() {
        dibujar_equipo(c, e.as_object().unwrap(), g, &format!("equipment[{i}]"))?;
    }
    for (i, e) in instrumentos.iter().enumerate() {
        dibujar_instrumento(c, e.as_object().unwrap(), g, &format!("instruments[{i}]"))?;
    }

    if bool_opt(b, "legend", true) {
        let mut presentes: BTreeSet<&str> = BTreeSet::new();
        for lv in &lineas {
            if let Some(obj) = lv.as_object() {
                let t = str_opt(obj, "kind").unwrap_or("process");
                if t != "process" {
                    presentes.insert(t);
                }
            }
        }
        for (k, tipo) in presentes.iter().enumerate() {
            let ly = alto + 6.0 + k as f64 * 16.0;
            let estilo = if *tipo == "electric" {
                r#"stroke-dasharray="7 4""#
            } else {
                ""
            };
            c.add(format!(
                r#"<line x1="10" y1="{ly:.1}" x2="62" y2="{ly:.1}" stroke="{}" stroke-width="1.2" {estilo}/>"#,
                c.pal.stroke_main
            ));
            if *tipo != "electric" {
                marcas_linea(c, &[(10.0, ly), (62.0, ly)], tipo);
            }
            let nombre = match *tipo {
                "electric" => "señal eléctrica",
                "pneumatic" => "señal neumática",
                "data" => "enlace de datos",
                _ => "tubo capilar",
            };
            c.t(70.0, ly + 4.0, nombre, 9.5, 400, "textSub", "start", SANS);
        }
        alto += 6.0 + presentes.len() as f64 * 16.0;
    }
    c.add("</g>");
    Ok((ancho, alto + top))
}
