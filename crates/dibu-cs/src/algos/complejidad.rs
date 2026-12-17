use super::*;

// ---------------------------------------------------------------------------
// Complejidad: curvas de crecimiento y clases anidadas
// ---------------------------------------------------------------------------

pub(super) const MAX_CURVAS: usize = 9;
pub(super) const MAX_CLASES: usize = 10;
pub(super) const CLASES_COMUNES: [&str; 6] = ["1", "log n", "n", "n log n", "n^2", "2^n"];
pub(super) const GUIONES: [&str; 4] = ["", "7 3", "2 3", "9 3 2 3"];

#[derive(Clone, Copy)]
pub(super) struct CrecimientoDef {
    pub(super) clave: &'static str,
    pub(super) etiqueta: &'static str,
    pub(super) enteras: bool,
    pub(super) eval: fn(f64) -> f64,
}

pub(super) fn gamma_lanczos(z: f64) -> f64 {
    if !z.is_finite() || z <= 0.0 || z > 172.0 {
        return f64::INFINITY;
    }
    const COEF: [f64; 9] = [
        0.999_999_999_999_809_9,
        676.5203681218851,
        -1259.1392167224028,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507343278686905,
        -0.13857109526572012,
        9.984_369_578_019_572e-6,
        1.5056327351493116e-7,
    ];
    let z = z - 1.0;
    let mut x = COEF[0];
    for (i, &c) in COEF.iter().enumerate().skip(1) {
        x += c / (z + i as f64);
    }
    let t = z + 7.5;
    let res = (2.0 * std::f64::consts::PI).sqrt() * t.powf(z + 0.5) * (-t).exp() * x;
    if res.is_finite() {
        res
    } else {
        f64::INFINITY
    }
}

pub(super) const CRECIMIENTOS: [CrecimientoDef; 9] = [
    CrecimientoDef {
        clave: "1",
        etiqueta: "O(1)",
        enteras: true,
        eval: |_| 1.0,
    },
    CrecimientoDef {
        clave: "log n",
        etiqueta: "O(log n)",
        enteras: false,
        eval: f64::log2,
    },
    CrecimientoDef {
        clave: "sqrt n",
        etiqueta: "O(√n)",
        enteras: true,
        eval: f64::sqrt,
    },
    CrecimientoDef {
        clave: "n",
        etiqueta: "O(n)",
        enteras: true,
        eval: |n| n,
    },
    CrecimientoDef {
        clave: "n log n",
        etiqueta: "O(n log n)",
        enteras: false,
        eval: |n| n * n.log2(),
    },
    CrecimientoDef {
        clave: "n^2",
        etiqueta: "O(n²)",
        enteras: true,
        eval: |n| n * n,
    },
    CrecimientoDef {
        clave: "n^3",
        etiqueta: "O(n³)",
        enteras: true,
        eval: |n| n * n * n,
    },
    CrecimientoDef {
        clave: "2^n",
        etiqueta: "O(2ⁿ)",
        enteras: false,
        eval: |n| 2.0_f64.powf(n),
    },
    CrecimientoDef {
        clave: "n!",
        etiqueta: "O(n!)",
        enteras: false,
        eval: |n| {
            if n > 171.0 {
                f64::INFINITY
            } else {
                gamma_lanczos(n + 1.0)
            }
        },
    },
];

pub(super) fn buscar_crecimiento(val: &Value) -> Result<CrecimientoDef, ErrorDiagrama> {
    let raw = texto(val);
    let clave = raw
        .trim()
        .to_lowercase()
        .replace('²', "^2")
        .replace('³', "^3")
        .replace('ⁿ', "^n")
        .replace("√n", "sqrt n");
    let interior = clave
        .strip_prefix("o(")
        .or_else(|| clave.strip_prefix("θ("))
        .or_else(|| clave.strip_prefix("ω("))
        .and_then(|s| s.strip_suffix(')'))
        .unwrap_or(&clave);
    let norm = interior.split_whitespace().collect::<Vec<_>>().join(" ");
    CRECIMIENTOS
        .iter()
        .copied()
        .find(|c| c.clave == norm)
        .ok_or_else(|| {
            ErrorDiagrama::new(format!(
                "crecimiento desconocido: {raw:?} (disponibles: 1, log n, sqrt n, n, n log n, n^2, n^3, 2^n, n!)"
            ))
        })
}

/// Un número en blanco del bloque sale en blanco.
pub(super) fn fmt_g_py(x: f64) -> String {
    fmt_g_py_crudo(x)
}

pub(super) fn fmt_g_py_crudo(x: f64) -> String {
    if x == 0.0 {
        return "0".to_string();
    }
    if !x.is_finite() {
        return x.to_string();
    }
    let sci = format!("{:.5e}", x.abs());
    let (mant_part, exp_part) = match sci.split_once('e') {
        Some(p) => p,
        None => return format!("{x}"),
    };
    let exp: i32 = exp_part.parse().unwrap_or(0);
    let digits: String = mant_part.chars().filter(|c| *c != '.').collect();
    let signo = if x < 0.0 { "-" } else { "" };

    if (-4..6).contains(&exp) {
        if exp >= 5 {
            format!("{signo}{digits}")
        } else if exp >= 0 {
            let idx = (exp + 1) as usize;
            let (ent, frac) = digits.split_at(idx.min(digits.len()));
            let frac_trimmed = frac.trim_end_matches('0');
            if frac_trimmed.is_empty() {
                format!("{signo}{ent}")
            } else {
                format!("{signo}{ent}.{frac_trimmed}")
            }
        } else {
            let ceros = (-exp - 1) as usize;
            let full_frac = format!("{}{digits}", "0".repeat(ceros));
            let frac_trimmed = full_frac.trim_end_matches('0');
            format!("{signo}0.{frac_trimmed}")
        }
    } else {
        let first = &digits[..1];
        let rest = digits[1..].trim_end_matches('0');
        let mant = if rest.is_empty() {
            first.to_string()
        } else {
            format!("{first}.{rest}")
        };
        format!("{signo}{mant}e{exp:+03}")
    }
}

pub(super) fn parsear_num_finito(v: &Value) -> Option<f64> {
    match &*dibu_core::plano_numerico(v) {
        Value::Number(n) => n.as_f64().filter(|x| x.is_finite()),
        Value::String(s) => s.trim().parse::<f64>().ok().filter(|x| x.is_finite()),
        _ => None,
    }
}

/// Una curva ya resuelta por [`resolver_complejidad`]: etiqueta, si viene de puntos discretos
/// y muestras `(n, y)`.
#[derive(Debug, Clone)]
pub struct CurvaResuelta {
    pub etiqueta: String,
    pub discreta: bool,
    pub puntos: Vec<(f64, f64)>,
}

/// Modelo resuelto (sin SVG) del diagrama `complexity` (variante `growth`).
#[derive(Debug, Clone)]
pub struct ModeloComplejidad {
    pub max_n: f64,
    pub max_y: f64,
    pub x_label: String,
    pub y_label: String,
    pub curvas: Vec<CurvaResuelta>,
}

/// Parsea y evalúa las curvas de crecimiento de `complexity` (`growth`) sin instanciar `Lienzo`.
pub fn resolver_complejidad(b: &Bloque) -> Result<ModeloComplejidad, ErrorDiagrama> {
    let defecto_curvas: Vec<Value> = CLASES_COMUNES
        .iter()
        .map(|s| Value::String((*s).to_string()))
        .collect();
    let datos: &[Value] = match b.get("curves") {
        None => &defecto_curvas,
        Some(v) if !es_truthy(v) => &defecto_curvas,
        Some(Value::Array(arr)) if arr.len() <= MAX_CURVAS => arr.as_slice(),
        Some(_) => {
            return Err(ErrorDiagrama::new(format!(
                "'curves' tiene que ser una lista de hasta {MAX_CURVAS} curvas"
            )));
        }
    };

    let max_n = entero_b(b, "maxN", 20, 2, 10000) as f64;
    let max_y = entero_b(b, "maxY", 100, 2, 1_000_000_000) as f64;
    let x_label = str_o(b, "xLabel", "n (tamaño de la entrada)");
    let y_label = str_o(b, "yLabel", "operaciones");
    let blank_labels = b.get("blankLabels").is_some_and(es_truthy);

    let mut curvas = Vec::with_capacity(datos.len());
    for (i, dato) in datos.iter().enumerate() {
        let letra = char::from(b'A' + (i as u8));
        let mut etiqueta_opt = if blank_labels {
            Some(letra.to_string())
        } else {
            None
        };
        if let Some(obj) = dato.as_object() {
            let pts_val = obj.get("points");
            let mut pts = match pts_val {
                None => Vec::new(),
                Some(v) if !es_truthy(v) => Vec::new(),
                Some(Value::Array(arr)) => {
                    let mut out = Vec::with_capacity(arr.len());
                    for p in arr {
                        let Some(par) = p.as_array() else {
                            return Err(ErrorDiagrama::new(format!(
                                "curva {i}: 'points' tiene que ser una lista de [n, valor]"
                            )));
                        };
                        if par.len() < 2 {
                            return Err(ErrorDiagrama::new(format!(
                                "curva {i}: 'points' tiene que ser una lista de [n, valor]"
                            )));
                        }
                        let Some(pn) = parsear_num_finito(&par[0]) else {
                            return Err(ErrorDiagrama::new(format!(
                                "curva {i}: 'points' tiene que ser una lista de [n, valor]"
                            )));
                        };
                        let Some(pv) = parsear_num_finito(&par[1]) else {
                            return Err(ErrorDiagrama::new(format!(
                                "curva {i}: 'points' tiene que ser una lista de [n, valor]"
                            )));
                        };
                        out.push((pn, pv));
                    }
                    out
                }
                Some(_) => {
                    return Err(ErrorDiagrama::new(format!(
                        "curva {i}: 'points' tiene que ser una lista de [n, valor]"
                    )));
                }
            };
            if pts.is_empty() {
                return Err(ErrorDiagrama::new(format!(
                    "curva {i}: le falta 'points' (o usar un nombre, como n^2)"
                )));
            }
            pts.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.total_cmp(&b.1)));
            let etiqueta = etiqueta_opt.unwrap_or_else(|| {
                obj.get("label")
                    .filter(|v| es_truthy(v))
                    .map(texto)
                    .unwrap_or_else(|| format!("curva {}", i + 1))
            });
            curvas.push(CurvaResuelta {
                etiqueta,
                discreta: true,
                puntos: pts,
            });
        } else {
            let def = buscar_crecimiento(dato)?;
            if etiqueta_opt.is_none() {
                etiqueta_opt = Some(def.etiqueta.to_string());
            }
            let mut pts = Vec::with_capacity(240);
            for k in 1..=240 {
                let n = max_n * k as f64 / 240.0;
                if n >= 1.0 || def.enteras {
                    pts.push((n, (def.eval)(n)));
                }
            }
            curvas.push(CurvaResuelta {
                etiqueta: etiqueta_opt.unwrap_or_default(),
                discreta: false,
                puntos: pts,
            });
        }
    }

    Ok(ModeloComplejidad {
        max_n,
        max_y,
        x_label,
        y_label,
        curvas,
    })
}

pub(super) fn render_complexity(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    match b.get("variant") {
        None => {}
        Some(Value::String(s)) if s == "growth" => {}
        Some(Value::String(s)) if s == "classes" => return render_clases(c, b),
        Some(Value::String(s)) if s == "asymptotic_bound" => return render_cota_asintotica(c, b),
        Some(otro) => {
            return Err(ErrorDiagrama::new(format!(
                "variante de complexity no soportada: {otro:?} (growth, classes o asymptotic_bound)"
            )));
        }
    }

    let modelo = resolver_complejidad(b)?;
    let max_n = modelo.max_n;
    let max_y = modelo.max_y;
    let top = encabezado(c, b, "");
    let x0 = 52.0_f64;
    let w = 420.0_f64;
    let h = 260.0_f64;
    let y0 = top + 38.0;
    let sx = w / max_n;
    let sy = h / max_y;

    let px = |n: f64| -> f64 { x0 + n * sx };
    let py = |valor: f64| -> f64 { y0 + h - valor * sy };

    for k in 0..5 {
        let n = max_n * k as f64 / 4.0;
        let v = max_y * k as f64 / 4.0;
        c.linea(
            px(n),
            y0 + h,
            px(n),
            y0 + h + 4.0,
            "strokeMain",
            1.0,
            None,
            "",
        );
        c.t(
            px(n),
            y0 + h + 16.0,
            &fmt_g_py(n),
            9.0,
            400,
            "textSub",
            "middle",
            MONO,
        );
        c.linea(x0 - 4.0, py(v), x0, py(v), "strokeMain", 1.0, None, "");
        c.t(
            x0 - 7.0,
            py(v) + 3.0,
            &fmt_g_py(v),
            9.0,
            400,
            "textSub",
            "end",
            MONO,
        );
        if k > 0 {
            c.linea(x0, py(v), x0 + w, py(v), "strokeMuted", 0.5, None, "2 4");
        }
    }

    c.linea(
        x0,
        y0 + h,
        x0 + w + 8.0,
        y0 + h,
        "strokeMain",
        1.6,
        Some("main"),
        "",
    );
    c.linea(
        x0,
        y0 + h,
        x0,
        y0 - 8.0,
        "strokeMain",
        1.6,
        Some("main"),
        "",
    );
    c.t(
        x0 + w / 2.0,
        y0 + h + 32.0,
        &modelo.x_label,
        10.0,
        600,
        "textMain",
        "middle",
        MONO,
    );
    c.t(
        0.0,
        y0 - 22.0,
        &modelo.y_label,
        10.0,
        600,
        "textMain",
        "start",
        MONO,
    );

    let mut derecha: Vec<(f64, String)> = Vec::new();
    let mut arriba: Vec<(f64, String)> = Vec::new();
    let mut sueltas: Vec<(f64, f64, String)> = Vec::new();

    for (i, curva) in modelo.curvas.iter().enumerate() {
        let etiqueta = curva.etiqueta.clone();
        let puntos = &curva.puntos;
        if curva.discreta {
            for &(n, v) in puntos {
                if (0.0..=max_n).contains(&n) && (0.0..=max_y).contains(&v) {
                    let x = px(n);
                    let y = py(v);
                    if x.is_finite() && y.is_finite() {
                        c.punto(x, y, "accentPrimary", 2.6);
                    }
                }
            }
        }

        let _ = &etiqueta;
        let recortar_seg = |a: (f64, f64), b: (f64, f64)| -> Option<((f64, f64), (f64, f64))> {
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let (mut t0, mut t1) = (0.0_f64, 1.0_f64);
            for (p, q) in [(-dx, a.0), (dx, max_n - a.0), (-dy, a.1), (dy, max_y - a.1)] {
                if p == 0.0 {
                    if q < 0.0 {
                        return None;
                    }
                    continue;
                }
                let t = q / p;
                if p < 0.0 {
                    t0 = t0.max(t);
                } else {
                    t1 = t1.min(t);
                }
                if t0 > t1 {
                    return None;
                }
            }
            let p0 = (a.0 + t0 * dx, a.1 + t0 * dy);
            let p1 = (a.0 + t1 * dx, a.1 + t1 * dy);
            if p0.0.is_finite() && p0.1.is_finite() && p1.0.is_finite() && p1.1.is_finite() {
                Some((p0, p1))
            } else {
                None
            }
        };

        let mut tramos: Vec<Vec<(f64, f64)>> = Vec::new();
        let mut previo: Option<(f64, f64)> = None;
        for &(n, v) in puntos {
            if !n.is_finite() || !v.is_finite() || !px(n).is_finite() || !py(v).is_finite() {
                previo = None;
                continue;
            }
            let actual = (n, v);
            if let Some(prev) = previo {
                if prev.0 > max_n && actual.0 > max_n {
                    break;
                }
                if let Some((ini, fin)) = recortar_seg(prev, actual) {
                    let unir = tramos
                        .last()
                        .and_then(|t| t.last())
                        .is_some_and(|&(ln, lv)| {
                            (px(ln) - px(ini.0)).hypot(py(lv) - py(ini.1)) < 0.01
                        });
                    if unir {
                        if let Some(ultimo) = tramos.last_mut() {
                            ultimo.push(fin);
                        }
                    } else {
                        tramos.push(vec![ini, fin]);
                    }
                }
            } else if (0.0..=max_n).contains(&n) && (0.0..=max_y).contains(&v) {
                tramos.push(vec![actual]);
            }
            previo = Some(actual);
        }

        let Some(&(n_fin, v_fin)) = tramos.last().and_then(|t| t.last()) else {
            continue;
        };
        let guiones = GUIONES[i % GUIONES.len()];
        let dash = if guiones.is_empty() {
            String::new()
        } else {
            format!(r#" stroke-dasharray="{guiones}""#)
        };
        for tramo in &tramos {
            if tramo.len() < 2 {
                continue;
            }
            let camino: String = tramo
                .iter()
                .map(|&(n, v)| format!("{:.1},{:.1}", px(n), py(v)))
                .collect::<Vec<_>>()
                .join(" ");
            c.add(format!(
                r#"<polyline points="{camino}" fill="none" stroke="{}" stroke-width="1.8"{dash}/>"#,
                c.pal.stroke_main
            ));
        }

        if v_fin >= max_y {
            arriba.push((px(n_fin), etiqueta));
        } else if n_fin >= max_n * 0.98 {
            derecha.push((py(v_fin), etiqueta));
        } else {
            sueltas.push((px(n_fin), py(v_fin), etiqueta));
        }
    }

    let borde = x0 + w + 8.0;
    let mut ancho = borde;
    let mut tope = y0 + h + 14.0;
    derecha.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
    for (y_fin, etiqueta) in derecha {
        tope = (y_fin + 4.0).min(tope - 14.0);
        c.t(borde, tope, &etiqueta, 10.5, 700, "textMain", "start", MONO);
        ancho = ancho.max(borde + c.ancho_texto(&etiqueta, 10.5));
    }
    for (x_fin, y_fin, etiqueta) in sueltas {
        c.t(
            x_fin + 8.0,
            y_fin + 4.0,
            &etiqueta,
            10.5,
            700,
            "textMain",
            "start",
            MONO,
        );
        ancho = ancho.max(x_fin + 8.0 + c.ancho_texto(&etiqueta, 10.5));
    }
    arriba.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    let mut siguiente = 0.0_f64;
    for (x_fin, etiqueta) in arriba {
        let x = x_fin.max(siguiente);
        c.t(
            x,
            y0 - 6.0,
            &etiqueta,
            10.5,
            700,
            "textMain",
            "middle",
            MONO,
        );
        let w_et = c.ancho_texto(&etiqueta, 10.5);
        siguiente = x + w_et + 8.0;
        ancho = ancho.max(x + w_et / 2.0);
    }

    Ok((ancho + 4.0, y0 + h + 40.0))
}

pub(super) fn render_clases(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let defecto_clases: Vec<Value> = CLASES_COMUNES
        .iter()
        .filter_map(|k| CRECIMIENTOS.iter().find(|c| c.clave == *k))
        .map(|def| Value::String(def.etiqueta.to_string()))
        .collect();
    let datos: &[Value] = match b.get("classes") {
        None => &defecto_clases,
        Some(v) if !es_truthy(v) => &defecto_clases,
        Some(Value::Array(arr)) if !arr.is_empty() && arr.len() <= MAX_CLASES => arr.as_slice(),
        Some(_) => {
            return Err(ErrorDiagrama::new(
                "'classes' tiene que ser una lista de hasta 10 clases, de la más chica a la más grande",
            ));
        }
    };
    let clases: Vec<String> = datos.iter().map(texto).collect();

    let mut contenido: BTreeMap<String, Vec<String>> = BTreeMap::new();
    match b.get("items") {
        None => {}
        Some(v) if !es_truthy(v) => {}
        Some(Value::Object(obj)) => {
            for (clase, v) in obj {
                if !clases.iter().any(|cl| cl == clase) {
                    return Err(ErrorDiagrama::new(format!(
                        "'items' nombra una clase que no está en 'classes': {clase:?}"
                    )));
                }
                let lista = match v {
                    Value::Array(arr) => arr.iter().map(texto).collect(),
                    otro => vec![texto(otro)],
                };
                contenido.insert(clase.clone(), lista);
            }
        }
        Some(_) => {
            return Err(ErrorDiagrama::new(
                "'items' tiene que decir qué va en cada clase: {'O(n)': [búsqueda lineal]}",
            ));
        }
    }

    let sin_clases = b.get("blankClasses").is_some_and(es_truthy);
    let top = encabezado(c, b, "");
    let margen = 14.0_f64;
    let renglon = 15.0_f64;
    let cab = 24.0_f64;

    let mut medidas: Vec<(f64, f64)> = Vec::with_capacity(clases.len());
    let mut interior_w = 0.0_f64;
    let mut interior_h = 0.0_f64;
    for clase in &clases {
        let lista = contenido.get(clase).map(Vec::as_slice).unwrap_or(&[]);
        let mut max_txt = c.ancho_texto(clase, 11.5);
        for item in lista {
            max_txt = max_txt.max(c.ancho_texto(&format!("• {item}"), 10.0));
        }
        let texto_w = max_txt + 2.0 * margen;
        let banda = cab + lista.len() as f64 * renglon;
        interior_w = (interior_w + 2.0 * margen).max(texto_w).max(90.0);
        interior_h += banda + if interior_h > 0.0 { margen } else { 6.0 };
        medidas.push((interior_w, interior_h));
    }

    let (ancho_total, alto_total) = medidas.last().copied().unwrap_or((90.0, 30.0));
    let mut y = top + 4.0;
    for (idx_ext, (k, &(w, h))) in medidas.iter().enumerate().rev().enumerate() {
        let x = (ancho_total - w) / 2.0;
        let relleno = if idx_ext % 2 == 0 {
            "fillHeader"
        } else {
            "fillCell"
        };
        c.r(x, y, w, h, relleno, 1.6, 8.0);
        if sin_clases {
            c.vacio(x + margen, x + margen + 70.0, y + 18.0);
        } else {
            c.t(
                x + margen,
                y + 17.0,
                &clases[k],
                11.5,
                700,
                "textMain",
                "start",
                MONO,
            );
        }
        let lista = contenido.get(&clases[k]).map(Vec::as_slice).unwrap_or(&[]);
        for (n, item) in lista.iter().enumerate() {
            c.t(
                x + margen,
                y + cab + 8.0 + n as f64 * renglon,
                &format!("• {item}"),
                10.0,
                400,
                "textMain",
                "start",
                MONO,
            );
        }
        y += cab + lista.len() as f64 * renglon;
    }

    Ok((ancho_total, top + 4.0 + alto_total + 6.0))
}

/// Variante `asymptotic_bound`: umbral vertical `n₀`, banda `c₁·g(n) ≤ f(n) ≤ c₂·g(n)` (para Θ, O u Ω).
fn render_cota_asintotica(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let bound = b.get("bound").and_then(Value::as_str).unwrap_or("Theta");
    let n0 = b
        .get("n0")
        .and_then(Value::as_f64)
        .unwrap_or(4.0)
        .clamp(1.5, 8.0);
    let c1 = b
        .get("c1")
        .and_then(Value::as_f64)
        .unwrap_or(0.55)
        .clamp(0.1, 2.0);
    let c2 = b
        .get("c2")
        .and_then(Value::as_f64)
        .unwrap_or(1.55)
        .clamp(c1 + 0.2, 4.0);
    let f_lbl = str_o(b, "fLabel", "f(n)");
    let g_lbl = str_o(b, "gLabel", "g(n)");
    let es_theta = bound.eq_ignore_ascii_case("theta") || bound == "Θ";
    let es_omega = bound.eq_ignore_ascii_case("omega") || bound == "Ω";
    let con_inf = es_theta || es_omega;
    let con_sup = !es_omega;

    let top = encabezado(c, b, "");
    let x0 = 52.0_f64;
    let y0 = top + 24.0;
    let w = 400.0_f64;
    let h = 230.0_f64;
    let max_n = 10.0_f64;

    let g_val = |n: f64| 0.22 * n * n + 0.6 * n + 1.0;
    let f_val = |n: f64| {
        let base = 1.05 * g_val(n);
        // Oscilación que cruza antes de n0 y se estabiliza dentro de la banda para n >= n0
        let amp = (-(n - 1.0) * 0.45).exp() * 8.0;
        (base + amp * (n * 1.4).cos()).max(0.5)
    };
    let max_y = (c2 * g_val(max_n) * 1.1).max(30.0);
    let px = |n: f64| x0 + (n / max_n) * w;
    let py = |v: f64| y0 + h - (v / max_y).clamp(0.0, 1.0) * h;

    // Ejes
    c.linea(
        x0,
        y0 + h,
        x0 + w + 10.0,
        y0 + h,
        "strokeMain",
        1.5,
        Some("main"),
        "",
    );
    c.linea(
        x0,
        y0 + h,
        x0,
        y0 - 8.0,
        "strokeMain",
        1.5,
        Some("main"),
        "",
    );
    c.t(
        x0 + w + 14.0,
        y0 + h + 4.0,
        "n",
        11.0,
        700,
        "textMain",
        "start",
        MONO,
    );
    c.t(
        x0 - 8.0,
        y0 - 10.0,
        "T(n)",
        11.0,
        700,
        "textMain",
        "end",
        MONO,
    );

    // Banda sombreada para n >= n0
    let pasos = 48usize;
    let mut poly = String::new();
    for i in 0..=pasos {
        let n = n0 + (max_n - n0) * (i as f64 / pasos as f64);
        let y_sup = if con_sup { py(c2 * g_val(n)) } else { y0 };
        if i == 0 {
            poly.push_str(&format!("M {:.1} {:.1}", px(n), y_sup));
        } else {
            poly.push_str(&format!(" L {:.1} {:.1}", px(n), y_sup));
        }
    }
    for i in (0..=pasos).rev() {
        let n = n0 + (max_n - n0) * (i as f64 / pasos as f64);
        let y_inf = if con_inf { py(c1 * g_val(n)) } else { y0 + h };
        poly.push_str(&format!(" L {:.1} {:.1}", px(n), y_inf));
    }
    poly.push_str(" Z");
    c.add(format!(
        r#"<path d="{poly}" fill="{}" fill-opacity="0.14"/>"#,
        c.pal.accent_primary
    ));

    // Umbral vertical n0
    let xn0 = px(n0);
    c.linea(xn0, y0, xn0, y0 + h, "strokeMuted", 1.4, None, "5 3");
    c.t(
        xn0,
        y0 + h + 16.0,
        "n₀",
        11.0,
        700,
        "accentPrimary",
        "middle",
        MONO,
    );

    let trazar = |c: &mut Lienzo, fun: &dyn Fn(f64) -> f64, col: &str, grosor: f64, dash: &str| {
        let mut d = String::new();
        for i in 0..=60 {
            let n = 0.2 + (max_n - 0.2) * (i as f64 / 60.0);
            let x = px(n);
            let y = py(fun(n));
            if i == 0 {
                d.push_str(&format!("M {x:.1} {y:.1}"));
            } else {
                d.push_str(&format!(" L {x:.1} {y:.1}"));
            }
        }
        let dash_attr = if dash.is_empty() {
            String::new()
        } else {
            format!(r#" stroke-dasharray="{dash}""#)
        };
        c.add(format!(
            r#"<path d="{d}" fill="none" stroke="{col}" stroke-width="{grosor:.1}"{dash_attr}/>"#
        ));
    };

    let col_g = c.pal.stroke_sub.to_string();
    let col_f = c.pal.accent_primary.to_string();
    if con_sup {
        trazar(c, &|n| c2 * g_val(n), &col_g, 1.6, "6 3");
        let lbl = if es_theta {
            format!("c₂·{g_lbl}")
        } else {
            format!("c·{g_lbl}")
        };
        c.t(
            px(max_n) + 6.0,
            py(c2 * g_val(max_n)) + 4.0,
            &lbl,
            10.5,
            700,
            "textSub",
            "start",
            MONO,
        );
    }
    if con_inf {
        trazar(c, &|n| c1 * g_val(n), &col_g, 1.6, "6 3");
        let lbl = if es_theta {
            format!("c₁·{g_lbl}")
        } else {
            format!("c·{g_lbl}")
        };
        c.t(
            px(max_n) + 6.0,
            py(c1 * g_val(max_n)) + 4.0,
            &lbl,
            10.5,
            700,
            "textSub",
            "start",
            MONO,
        );
    }
    trazar(c, &f_val, &col_f, 2.4, "");
    c.t(
        px(max_n) + 6.0,
        py(f_val(max_n)) + 4.0,
        &f_lbl,
        11.0,
        700,
        "accentPrimary",
        "start",
        MONO,
    );

    let formula = if es_theta {
        format!("∀ n ≥ n₀:  c₁·{g_lbl} ≤ {f_lbl} ≤ c₂·{g_lbl}   ⇒   {f_lbl} = Θ({g_lbl})")
    } else if es_omega {
        format!("∀ n ≥ n₀:  c·{g_lbl} ≤ {f_lbl}   ⇒   {f_lbl} = Ω({g_lbl})")
    } else {
        format!("∀ n ≥ n₀:  {f_lbl} ≤ c·{g_lbl}   ⇒   {f_lbl} = O({g_lbl})")
    };
    c.t(
        x0,
        y0 + h + 36.0,
        &formula,
        10.5,
        700,
        "textMain",
        "start",
        MONO,
    );

    Ok((x0 + w + 88.0, y0 + h + 46.0))
}
