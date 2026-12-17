use super::*;

// ---------------------------------------------------------------------------
// Pila de llamadas (`call_stack`): marcos de activación y su evolución
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub(super) struct Var {
    pub(super) nombre: String,
    pub(super) valor: String,
    pub(super) tipo: String,
    pub(super) direccion: Option<i64>,
    pub(super) en_blanco: bool,
    pub(super) param: bool,
    pub(super) tamano: Option<i64>,
}

#[derive(Debug, Clone)]
pub(super) struct Marco {
    pub(super) funcion: String,
    pub(super) variables: Vec<Var>,
    pub(super) retorno: Option<String>,
    pub(super) terminado: bool,
    pub(super) linea: Option<String>,
}

pub(super) type Flecha = (usize, usize, usize, usize);

pub(super) fn repr_simple(v: &Value) -> String {
    match v {
        Value::String(s) => format!("'{s}'"),
        _ => v.to_string(),
    }
}

pub(super) fn parsear_variables(
    dato: Option<&Value>,
    param: bool,
    donde: &str,
) -> Result<Vec<Var>, ErrorDiagrama> {
    let Some(val) = dato else {
        return Ok(Vec::new());
    };
    match val {
        Value::Null => Ok(Vec::new()),
        Value::Object(map) => Ok(map
            .iter()
            .map(|(k, v)| Var {
                nombre: k.clone(),
                valor: texto(v),
                tipo: String::new(),
                direccion: None,
                en_blanco: false,
                param,
                tamano: None,
            })
            .collect()),
        Value::Array(arr) => {
            let mut salida = Vec::with_capacity(arr.len());
            for v in arr {
                if let Some(s) = v.as_str() {
                    if let Some((nombre, valor)) = s.split_once('=') {
                        salida.push(Var {
                            nombre: nombre.trim().to_string(),
                            valor: valor.trim().to_string(),
                            tipo: String::new(),
                            direccion: None,
                            en_blanco: false,
                            param,
                            tamano: None,
                        });
                        continue;
                    }
                }
                if let Some(obj) = v.as_object() {
                    if let Some(nombre_val) = obj.get("name") {
                        let direccion = match obj.get("addr") {
                            None | Some(Value::Null) => None,
                            Some(Value::String(s)) if s.is_empty() => None,
                            Some(addr) => Some(hex(Some(addr), 0x1000).max(0)),
                        };
                        let tamano = obj
                            .get("size")
                            .filter(|s| !s.is_null())
                            .map(|s| entero(Some(s), 4, 1, 4096));
                        salida.push(Var {
                            nombre: texto(nombre_val),
                            valor: obj.get("value").map(texto).unwrap_or_default(),
                            tipo: obj
                                .get("type")
                                .filter(|t| es_truthy(t))
                                .map(texto)
                                .unwrap_or_default(),
                            direccion,
                            en_blanco: obj.get("blank").is_some_and(es_truthy),
                            param,
                            tamano,
                        });
                        continue;
                    }
                }
                return Err(ErrorDiagrama::new(format!(
                    "{donde}: variable inválida {} (se espera 'x = 5' o name/value)",
                    repr_simple(v)
                )));
            }
            Ok(salida)
        }
        _ => Err(ErrorDiagrama::new(format!(
            "{donde}: las variables van como diccionario o lista"
        ))),
    }
}

pub(super) fn parsear_marcos(
    dato: Option<&Value>,
    donde: &str,
) -> Result<Vec<Marco>, ErrorDiagrama> {
    let Some(arr) = dato.and_then(Value::as_array) else {
        return Err(ErrorDiagrama::new(format!(
            "{donde}: 'frames' tiene que ser una lista de marcos (de main hacia el tope)"
        )));
    };
    if arr.is_empty() {
        return Err(ErrorDiagrama::new(format!(
            "{donde}: 'frames' tiene que ser una lista de marcos (de main hacia el tope)"
        )));
    }
    if arr.len() > MAX_MARCOS {
        return Err(ErrorDiagrama::new(format!(
            "{donde}: {} marcos; el máximo es {MAX_MARCOS}",
            arr.len()
        )));
    }
    let mut marcos = Vec::with_capacity(arr.len());
    for (i, f) in arr.iter().enumerate() {
        let Some(obj) = f.as_object() else {
            return Err(ErrorDiagrama::new(format!(
                "{donde}: el marco {i} necesita 'function'"
            )));
        };
        let Some(fn_val) = obj.get("function").filter(|v| es_truthy(v)) else {
            return Err(ErrorDiagrama::new(format!(
                "{donde}: el marco {i} necesita 'function'"
            )));
        };
        let funcion = texto(fn_val);
        let donde_var = format!("{donde}, {funcion}");
        let mut variables = parsear_variables(obj.get("params"), true, &donde_var)?;
        variables.extend(parsear_variables(obj.get("vars"), false, &donde_var)?);
        let retorno = obj.get("returns").filter(|v| !v.is_null()).map(texto);
        let terminado = obj.get("popped").is_some_and(es_truthy);
        let linea = obj.get("returnTo").filter(|v| es_truthy(v)).map(texto);
        marcos.push(Marco {
            funcion,
            variables,
            retorno,
            terminado,
            linea,
        });
    }
    Ok(marcos)
}

pub(super) fn ubicar_ref(
    ref_s: &str,
    marcos: &[Marco],
    donde: &str,
) -> Result<(usize, usize), ErrorDiagrama> {
    let trimmed = ref_s.trim();
    let Some((marco, var)) = trimmed.rsplit_once('.') else {
        return Err(ErrorDiagrama::new(format!(
            "{donde}: referencia '{ref_s}' inválida (se espera marco.variable)"
        )));
    };
    if marco.is_empty() || var.is_empty() {
        return Err(ErrorDiagrama::new(format!(
            "{donde}: referencia '{ref_s}' inválida (se espera marco.variable)"
        )));
    }
    let im = if marco.chars().all(|c| c.is_ascii_digit()) {
        marco
            .parse::<usize>()
            .ok()
            .filter(|&idx| idx < marcos.len())
    } else {
        marcos.iter().rposition(|m| m.funcion == marco)
    };
    let Some(im) = im else {
        return Err(ErrorDiagrama::new(format!(
            "{donde}: no hay marco '{marco}'"
        )));
    };
    let Some(iv) = marcos[im].variables.iter().position(|v| v.nombre == var) else {
        return Err(ErrorDiagrama::new(format!(
            "{donde}: el marco {} no tiene la variable '{var}'",
            marcos[im].funcion
        )));
    };
    Ok((im, iv))
}

pub(super) fn parsear_flechas(
    dato: Option<&Value>,
    marcos: &[Marco],
    donde: &str,
) -> Result<Vec<Flecha>, ErrorDiagrama> {
    let Some(val) = dato.filter(|v| es_truthy(v)) else {
        return Ok(Vec::new());
    };
    let partes: Vec<String> = match val {
        Value::String(s) => s
            .split(';')
            .filter(|p| !p.trim().is_empty())
            .map(str::to_string)
            .collect(),
        Value::Array(arr) => arr
            .iter()
            .map(texto)
            .filter(|p| !p.trim().is_empty())
            .collect(),
        _ => {
            return Err(ErrorDiagrama::new(format!(
                "{donde}: 'pointers' tiene que ser un texto o una lista de flechas"
            )));
        }
    };
    let mut flechas = Vec::with_capacity(partes.len());
    for p in partes {
        let Some((origen, destino)) = p.split_once("->") else {
            return Err(ErrorDiagrama::new(format!(
                "{donde}: flecha '{p}' inválida (se espera 'marco.var -> marco.var')"
            )));
        };
        let (im, iv) = ubicar_ref(origen, marcos, donde)?;
        let (jm, jv) = ubicar_ref(destino, marcos, donde)?;
        flechas.push((im, iv, jm, jv));
    }
    Ok(flechas)
}

pub(super) fn rotulo_var(v: &Var, con_tipos: bool) -> String {
    if con_tipos {
        format!("{} {}", v.tipo, v.nombre).trim().to_string()
    } else {
        v.nombre.clone()
    }
}

pub(super) fn nota_marco(m: &Marco) -> String {
    if let Some(ref ret) = m.retorno {
        format!("devolvió {ret}")
    } else if let Some(ref linea) = m.linea {
        format!("vuelve a {linea}")
    } else {
        String::new()
    }
}

pub(super) fn titulo_marco(m: &Marco) -> String {
    let params: Vec<&str> = m
        .variables
        .iter()
        .filter(|v| v.param)
        .map(|v| v.nombre.as_str())
        .collect();
    format!("{}({})", m.funcion, params.join(", "))
}

pub(super) fn pila_llamadas(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    if b.get("variant").and_then(Value::as_str) == Some("exception_unwinding") {
        return render_exception_unwinding(c, b);
    }
    let pasos: Vec<(String, Vec<Marco>, Vec<Flecha>)> =
        if let Some(steps_val) = b.get("steps").filter(|v| !v.is_null()) {
            let Some(pasos_dato) = steps_val.as_array() else {
                return Err(ErrorDiagrama::new(
                    "'steps' tiene que ser una lista de momentos, cada uno con 'frames'",
                ));
            };
            if pasos_dato.is_empty() {
                return Err(ErrorDiagrama::new(
                    "'steps' tiene que ser una lista de momentos, cada uno con 'frames'",
                ));
            }
            if pasos_dato.len() > MAX_PASOS {
                return Err(ErrorDiagrama::new(format!(
                    "{} pasos; el máximo es {MAX_PASOS}",
                    pasos_dato.len()
                )));
            }
            let mut acc = Vec::with_capacity(pasos_dato.len());
            for (k, p) in pasos_dato.iter().enumerate() {
                let Some(p_obj) = p.as_object() else {
                    return Err(ErrorDiagrama::new(format!(
                        "el paso {k} tiene que tener 'frames'"
                    )));
                };
                let donde = format!("paso {k}");
                let marcos = parsear_marcos(p_obj.get("frames"), &donde)?;
                let label = p_obj
                    .get("label")
                    .filter(|v| es_truthy(v))
                    .map(texto)
                    .unwrap_or_else(|| format!("Paso {}", k + 1));
                let flechas = parsear_flechas(p_obj.get("pointers"), &marcos, &donde)?;
                acc.push((label, marcos, flechas));
            }
            acc
        } else {
            let marcos = parsear_marcos(b.get("frames"), "pila de llamadas")?;
            let label = b
                .get("label")
                .filter(|v| es_truthy(v))
                .map(texto)
                .unwrap_or_default();
            let flechas = parsear_flechas(b.get("pointers"), &marcos, "pila de llamadas")?;
            vec![(label, marcos, flechas)]
        };

    let direcciones = b.get("showAddresses").is_some_and(es_truthy);
    let base = hex_b(b, "baseAddr", 0x7FFC);
    let paso_dir = entero_b(b, "typeSize", 4, 1, 64);
    let sin_valores = b.get("blankValues").is_some_and(es_truthy);
    let con_tipos = b.get("showTypes").is_some_and(es_truthy);
    let blank_addrs = b.get("blankAddrs").is_some_and(es_truthy);
    let top = encabezado(c, b, "");

    let max_nombre_chars = pasos
        .iter()
        .flat_map(|(_, ms, _)| ms.iter())
        .flat_map(|m| m.variables.iter())
        .map(|v| rotulo_var(v, con_tipos).chars().count())
        .max()
        .unwrap_or(0)
        .max(4);
    let nombre_w = max_nombre_chars as f64 * 7.4 + 18.0;

    let max_valor_chars = pasos
        .iter()
        .flat_map(|(_, ms, _)| ms.iter())
        .flat_map(|m| m.variables.iter())
        .map(|v| v.valor.chars().count())
        .max()
        .unwrap_or(0)
        .max(1);
    let valor_w = (max_valor_chars as f64 * 8.2 + 22.0).max(58.0);
    let dir_w = if direcciones { 62.0 } else { 0.0 };
    let cab_h = 24.0_f64;
    let fila_h = 26.0_f64;
    let sep = 6.0_f64;

    let mut marco_w = dir_w + nombre_w + valor_w + 8.0;
    for (_, ms, _) in &pasos {
        for m in ms {
            let tw = titulo_marco(m).chars().count() as f64 * 7.6
                + 24.0
                + nota_marco(m).chars().count() as f64 * 6.4 * c.ctx.escala_tipografia;
            marco_w = marco_w.max(tw);
        }
    }

    let max_flechas = pasos.iter().map(|(_, _, f)| f.len()).max().unwrap_or(0);
    let margen_flechas = if max_flechas > 0 {
        16.0 + 10.0 * max_flechas as f64
    } else {
        0.0
    };

    let alto_marco = |m: &Marco| -> f64 { cab_h + m.variables.len().max(1) as f64 * fila_h + 6.0 };

    let alto_pila = pasos
        .iter()
        .map(|(_, ms, _)| ms.iter().map(|m| alto_marco(m) + sep).sum::<f64>())
        .fold(0.0_f64, f64::max);

    let hay_etiquetas = pasos.iter().any(|(et, _, _)| !et.is_empty());
    let y_base = top + if hay_etiquetas { 24.0 } else { 8.0 } + alto_pila;
    let rotulo_w = pasos
        .iter()
        .map(|(et, _, _)| et.chars().count())
        .max()
        .unwrap_or(0) as f64
        * 7.0;
    let col_w = (marco_w + margen_flechas + 40.0).max(rotulo_w + 24.0);
    c.ancho_min = c
        .ancho_min
        .max((pasos.len().saturating_sub(1)) as f64 * col_w + rotulo_w);

    for (col, (etiqueta, marcos, flechas)) in pasos.iter().enumerate() {
        let x0 = col as f64 * col_w;
        if !etiqueta.is_empty() {
            c.t(
                x0,
                top + 14.0,
                etiqueta,
                11.0,
                700,
                "textSub",
                "start",
                SANS,
            );
        }
        let activo = marcos.iter().rposition(|m| !m.terminado);
        let mut filas_y: BTreeMap<(usize, usize), f64> = BTreeMap::new();
        let mut dir_actual: Option<i64> = None;
        let mut y = y_base;
        for (k, m) in marcos.iter().enumerate() {
            let h = alto_marco(m);
            y -= h;
            let es_activo = activo == Some(k);
            let borde = if es_activo { 2.5 } else { 1.5 };
            if m.terminado {
                c.add(format!(
                    r#"<rect x="{x0:.1}" y="{y:.1}" width="{marco_w:.1}" height="{h:.1}" rx="4" fill="none" stroke="{}" stroke-width="1.5" stroke-dasharray="5 3"/>"#,
                    c.pal.stroke_muted
                ));
            } else {
                c.r(x0, y, marco_w, h, "fillCell", borde, 4.0);
            }
            let cab_fill = if es_activo {
                c.pal.fill_highlight.as_ref()
            } else {
                c.pal.fill_header.as_ref()
            }
            .to_string();
            c.add(format!(
                r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{}" rx="3" fill="{cab_fill}"/>"#,
                x0 + 1.0,
                y + 1.0,
                marco_w - 2.0,
                fmt_num_clean(cab_h - 1.0)
            ));
            let div_color = if m.terminado {
                "strokeMuted"
            } else {
                "strokeMain"
            };
            c.linea(
                x0,
                y + cab_h,
                x0 + marco_w,
                y + cab_h,
                div_color,
                1.0,
                None,
                "",
            );
            let color_txt = if m.terminado { "textMuted" } else { "textMain" };
            let titulo = titulo_marco(m);
            c.t(
                x0 + 8.0,
                y + 16.0,
                &titulo,
                11.5,
                700,
                color_txt,
                "start",
                MONO,
            );
            let nota = nota_marco(m);
            if !nota.is_empty() {
                let peso_nota = if m.retorno.is_some() { 700 } else { 400 };
                c.t(
                    x0 + marco_w - 8.0,
                    y + 16.0,
                    &nota,
                    9.5,
                    peso_nota,
                    "textSub",
                    "end",
                    MONO,
                );
            }
            if m.variables.is_empty() {
                c.t(
                    x0 + 10.0,
                    y + cab_h + 18.0,
                    "(sin variables)",
                    9.5,
                    400,
                    "textMuted",
                    "start",
                    MONO,
                );
            }
            for (iv, v) in m.variables.iter().enumerate() {
                let fy = y + cab_h + 3.0 + iv as f64 * fila_h;
                if direcciones {
                    let tam =
                        v.tamano
                            .unwrap_or_else(|| if v.tipo.contains('*') { 8 } else { paso_dir });
                    let siguiente = match dir_actual {
                        None => base,
                        Some(d) => d.saturating_sub(tam),
                    };
                    let val_dir = v.direccion.unwrap_or(siguiente);
                    dir_actual = Some(val_dir);
                    let dir_str = if blank_addrs {
                        "0x____".to_string()
                    } else {
                        fmt_hex(val_dir)
                    };
                    c.t(
                        x0 + 8.0,
                        fy + 16.0,
                        &dir_str,
                        8.5,
                        400,
                        "textSub",
                        "start",
                        MONO,
                    );
                }
                let rot = rotulo_var(v, con_tipos);
                let peso_var = if v.param { 600 } else { 400 };
                c.t(
                    x0 + dir_w + 10.0,
                    fy + 16.0,
                    &rot,
                    11.0,
                    peso_var,
                    color_txt,
                    "start",
                    MONO,
                );
                let vx = x0 + dir_w + nombre_w;
                c.r(
                    vx,
                    fy + 2.0,
                    valor_w - 8.0,
                    fila_h - 6.0,
                    "fillCell",
                    1.2,
                    2.0,
                );
                if !v.valor.is_empty() && !(sin_valores || v.en_blanco) {
                    c.t(
                        vx + (valor_w - 8.0) / 2.0,
                        fy + 17.0,
                        &v.valor,
                        12.0,
                        700,
                        color_txt,
                        "middle",
                        MONO,
                    );
                } else {
                    c.vacio(vx + 6.0, vx + valor_w - 14.0, fy + fila_h - 7.0);
                }
                filas_y.insert((k, iv), fy + fila_h / 2.0 - 1.0);
            }
            y -= sep;
        }
        c.linea(
            x0 - 6.0,
            y_base + 2.0,
            x0 + marco_w + 6.0,
            y_base + 2.0,
            "strokeMain",
            2.5,
            None,
            "",
        );
        let borde_valor = x0 + dir_w + nombre_w + valor_w - 8.0;
        for (n, &(im, iv, jm, jv)) in flechas.iter().enumerate() {
            let (Some(&y1), Some(&y2)) = (filas_y.get(&(im, iv)), filas_y.get(&(jm, jv))) else {
                continue;
            };
            let xm = x0 + marco_w + 12.0 + n as f64 * 10.0;
            c.punto(borde_valor - 8.0, y1, "accentPrimary", 2.8);
            c.ruta(&[
                (borde_valor - 8.0, y1),
                (xm, y1),
                (xm, y2),
                (borde_valor + 3.0, y2),
            ]);
        }
        // Flechas tipadas entre frames (`links: [{from, to, kind: copy|pointer|return, label?}]`)
        if let Some(links_arr) = b.get("links").and_then(Value::as_array) {
            for (li, item) in links_arr.iter().enumerate() {
                let Some(obj) = item.as_object() else {
                    continue;
                };
                let (Some(from_s), Some(to_s)) = (
                    obj.get("from").and_then(Value::as_str),
                    obj.get("to").and_then(Value::as_str),
                ) else {
                    continue;
                };
                let (Ok((im, iv)), Ok((jm, jv))) = (
                    ubicar_ref(from_s, marcos, "links.from"),
                    ubicar_ref(to_s, marcos, "links.to"),
                ) else {
                    continue;
                };
                let (Some(&y1), Some(&y2)) = (filas_y.get(&(im, iv)), filas_y.get(&(jm, jv)))
                else {
                    continue;
                };
                let kind = obj.get("kind").and_then(Value::as_str).unwrap_or("pointer");
                let dash = if kind == "copy" { "4 3" } else { "" };
                let color = if kind == "copy" {
                    "strokeSub"
                } else {
                    "accentPrimary"
                };
                let xm = x0 + marco_w + 18.0 + (flechas.len() + li) as f64 * 16.0;
                c.add(format!(
                    r#"<path d="M {:.1} {y1:.1} L {xm:.1} {y1:.1} L {xm:.1} {y2:.1} L {:.1} {y2:.1}" fill="none" stroke="{}" stroke-width="1.6"{} marker-end="url(#flecha-{}-{})"/>"#,
                    borde_valor - 4.0,
                    borde_valor + 3.0,
                    if kind == "copy" {
                        c.pal.stroke_sub.as_ref()
                    } else {
                        c.pal.accent_primary.as_ref()
                    },
                    if dash.is_empty() {
                        String::new()
                    } else {
                        format!(r#" stroke-dasharray="{dash}""#)
                    },
                    if kind == "copy" { "sub" } else { "main" },
                    c.sufijo
                ));
                let etiq = obj
                    .get("label")
                    .filter(|v| !v.is_null())
                    .map(texto)
                    .unwrap_or_else(|| match kind {
                        "copy" => "copia".to_string(),
                        "return" => "retorno".to_string(),
                        _ => "puntero".to_string(),
                    });
                c.t(
                    xm + 4.0,
                    (y1 + y2) / 2.0 + 3.0,
                    &etiq,
                    8.5,
                    700,
                    color,
                    "start",
                    SANS,
                );
            }
        }
    }
    c.t(
        0.0,
        y_base + 18.0,
        "base de la pila",
        9.0,
        400,
        "textMuted",
        "start",
        MONO,
    );
    let extra_links = b.get("links").and_then(Value::as_array).map_or(0.0, |a| {
        if a.is_empty() {
            0.0
        } else {
            58.0 + a.len() as f64 * 16.0
        }
    });
    Ok((
        pasos.len() as f64 * col_w - 40.0 + 4.0 + extra_links,
        y_base + 24.0,
    ))
}

/// Variante `exception_unwinding`: pila de marcos anotados con `try`/`catch`/`finally`,
/// estado `unwound`, flecha roja de propagación y objeto excepción lateral en el heap.
fn render_exception_unwinding(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let Some(arr) = b.get("frames").and_then(Value::as_array) else {
        return Err(ErrorDiagrama::new(
            "'variant: exception_unwinding' requiere 'frames'",
        ));
    };
    if arr.is_empty() || arr.len() > MAX_MARCOS {
        return Err(ErrorDiagrama::new(format!(
            "'frames' debe tener entre 1 y {MAX_MARCOS} marcos"
        )));
    }
    let top = encabezado(c, b, "");
    let n = arr.len();
    let frame_w = 240.0;
    let frame_h = 56.0;
    let gap = 18.0;
    let x0 = 16.0;
    let y_ini = top + 14.0;
    let col_err = crate::pedagogia::color_acento(c, Some("red"), 4);
    let col_ok = crate::pedagogia::color_acento(c, Some("green"), 1);

    let mut idx_throw = n - 1;
    let mut idx_catch: Option<usize> = None;
    let mut exc_name = b
        .get("exception")
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_else(|| "IOException".to_string());

    for (i, item) in arr.iter().enumerate() {
        if let Some(obj) = item.as_object() {
            if let Some(th) = obj.get("throws").filter(|v| !v.is_null()).map(texto) {
                idx_throw = i;
                exc_name = th;
            }
            if obj.get("catchBlock").is_some_and(|v| !v.is_null()) {
                idx_catch = Some(i);
            }
        }
    }

    let y_marco = |idx: usize| y_ini + ((n - 1 - idx) as f64) * (frame_h + gap);
    for (i, item) in arr.iter().enumerate() {
        let obj = item.as_object();
        let func = obj
            .and_then(|o| o.get("function").or_else(|| o.get("name")))
            .map(texto)
            .unwrap_or_else(|| format!("frame{i}"));
        let unwound = obj.is_some_and(|o| o.get("unwound").is_some_and(es_truthy))
            || (i < idx_throw && idx_catch.is_none_or(|ic| i > ic));
        let catches = idx_catch == Some(i);
        let throws = i == idx_throw;
        let y = y_marco(i);

        if throws {
            c.add(format!(
                r#"<rect x="{x0:.1}" y="{y:.1}" width="{frame_w:.1}" height="{frame_h:.1}" rx="5" fill="{col_err}" fill-opacity="0.12" stroke="{col_err}" stroke-width="2.0"/>"#
            ));
        } else if catches {
            c.add(format!(
                r#"<rect x="{x0:.1}" y="{y:.1}" width="{frame_w:.1}" height="{frame_h:.1}" rx="5" fill="{col_ok}" fill-opacity="0.12" stroke="{col_ok}" stroke-width="2.0"/>"#
            ));
        } else if unwound {
            c.add(format!(
                r#"<rect x="{x0:.1}" y="{y:.1}" width="{frame_w:.1}" height="{frame_h:.1}" rx="5" fill="none" stroke="{}" stroke-width="1.4" stroke-dasharray="5 3"/>"#,
                c.pal.stroke_muted
            ));
        } else {
            c.r(x0, y, frame_w, frame_h, "fillCell", 1.5, 5.0);
        }

        c.t(
            x0 + 10.0,
            y + 20.0,
            &func,
            11.5,
            700,
            if unwound { "textMuted" } else { "textMain" },
            "start",
            MONO,
        );
        let mut badges = Vec::new();
        if let Some(o) = obj {
            if let Some(tb) = o.get("tryBlock").filter(|v| !v.is_null()).map(texto) {
                badges.push(format!("try {{ {tb} }}"));
            }
            if let Some(cb) = o.get("catchBlock").filter(|v| !v.is_null()).map(texto) {
                badges.push(format!("catch ({cb})"));
            }
            if let Some(fb) = o.get("finallyBlock").filter(|v| !v.is_null()).map(texto) {
                badges.push(format!("finally {{ {fb} }}"));
            }
        }
        if badges.is_empty() && unwound {
            badges.push("unwound (descartado)".to_string());
        }
        let sub = badges.join(" · ");
        if !sub.is_empty() {
            c.t(
                x0 + 10.0,
                y + 40.0,
                &sub,
                9.5,
                600,
                if unwound { "textMuted" } else { "textSub" },
                "start",
                MONO,
            );
        }
    }

    // Flecha de propagación + objeto excepción en el heap
    let x_prop = x0 + frame_w + 22.0;
    let y_src = y_marco(idx_throw) + frame_h / 2.0;
    let y_dst = idx_catch
        .map(|ic| y_marco(ic) + frame_h / 2.0)
        .unwrap_or_else(|| y_marco(0) + frame_h + 12.0);
    c.add(format!(
        r#"<path d="M {:.1} {y_src:.1} L {x_prop:.1} {y_src:.1} L {x_prop:.1} {y_dst:.1}" fill="none" stroke="{col_err}" stroke-width="2.0"/>"#,
        x0 + frame_w + 2.0
    ));
    if idx_catch.is_some() {
        c.add(format!(
            r#"<line x1="{x_prop:.1}" y1="{y_dst:.1}" x2="{:.1}" y2="{y_dst:.1}" stroke="{col_ok}" stroke-width="2.0"/>"#,
            x0 + frame_w + 8.0
        ));
        c.add(format!(
            r#"<polygon points="{:.1},{y_dst:.1} {:.1},{:.1} {:.1},{:.1}" fill="{col_ok}"/>"#,
            x0 + frame_w + 2.0,
            x0 + frame_w + 10.0,
            y_dst - 4.0,
            x0 + frame_w + 10.0,
            y_dst + 4.0
        ));
    }

    // Caja lateral del objeto excepción en el heap
    let x_exc = x_prop + 18.0;
    let exc_w = (c.ancho_texto(&exc_name, 10.5) + 34.0).max(126.0);
    c.add(format!(
        r#"<rect x="{x_exc:.1}" y="{:.1}" width="{exc_w:.1}" height="42.0" rx="5" fill="{col_err}" fill-opacity="0.10" stroke="{col_err}" stroke-width="1.5"/>"#,
        y_src - 21.0
    ));
    c.t(
        x_exc + exc_w / 2.0,
        y_src - 5.0,
        "Heap: excepción",
        8.5,
        700,
        "textSub",
        "middle",
        SANS,
    );
    c.t(
        x_exc + exc_w / 2.0,
        y_src + 12.0,
        &exc_name,
        10.5,
        700,
        "textMain",
        "middle",
        MONO,
    );

    Ok((x_exc + exc_w + 16.0, y_marco(0) + frame_h + 24.0))
}
