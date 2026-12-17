use super::*;

// ---------------------------------------------------------------------------
// Pila (`stack`: simple y `vertical_multi`)
// ---------------------------------------------------------------------------

fn lineas_etiqueta(valor: &str) -> Vec<&str> {
    valor.split('\n').flat_map(|s| s.split("\\n")).collect()
}

pub(super) fn render_stack(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    envolver_tipo("stack", render_stack_inner(c, b))
}

pub(super) fn render_stack_inner(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let vals = valores(b)?;
    let cap = capacidad(b, vals.len(), 5, 2, 10);
    let base = hex_b(b, "baseAddr", 0x1000);
    let paso = entero_b(b, "typeSize", 4, 1, 64);
    let tope_str = match b.get("topIndex") {
        Some(v) => valor_py(v),
        None => {
            let no_vacios = vals.iter().filter(|v| !v.is_empty()).count() as i64;
            (no_vacios - 1).to_string()
        }
    };
    let sin_valores = flag_f(b, "blankValues");
    let sin_ptrs = flag_f(b, "blankPointers");
    let top_label = str_o(b, "topLabel", "TOPE");
    let dirs = flag_t(b, "showAddresses");

    let top = encabezado(c, b, "");
    let interlineado = 16.0_f64;
    let mut altos_celda = vec![34.0_f64; cap];
    let mut max_linea_w = 0.0_f64;
    if !sin_valores {
        for (idx, val) in vals.iter().enumerate().take(cap) {
            if !val.is_empty() {
                let lineas = lineas_etiqueta(val);
                if lineas.len() > 1 {
                    altos_celda[idx] = 18.0 + lineas.len() as f64 * interlineado;
                }
                for l in lineas {
                    max_linea_w = max_linea_w.max(c.ancho_texto(l, 13.0));
                }
            }
        }
    }
    let celda_w = (max_linea_w + 24.0).ceil().max(104.0);
    let alto_pila: f64 = altos_celda.iter().sum();
    let y0 = top + 26.0;
    let izq = if dirs { 84.0_f64 } else { 36.0_f64 };

    let dibujar_instancia = |c: &mut Lienzo, x: f64, etiqueta: &str, inicial: bool| {
        let caja = x + izq;
        let fondo = y0 + alto_pila;
        if !etiqueta.is_empty() {
            c.t(x, y0 - 8.0, etiqueta, 11.0, 700, "textSub", "start", SANS);
        }
        let mut cy = y0;
        for idx in (0..cap).rev() {
            let ch = altos_celda[idx];
            let valor = if inicial {
                vals.get(idx).map(String::as_str).unwrap_or("")
            } else {
                ""
            };
            c.t(
                caja - 8.0,
                cy + ch / 2.0 + 4.0,
                &format!("[{idx}]"),
                10.0,
                600,
                "textSub",
                "end",
                MONO,
            );
            if inicial && dirs {
                let dir_txt = fmt_hex(base.saturating_add((idx as i64).saturating_mul(paso)));
                c.t(
                    caja - 34.0,
                    cy + ch / 2.0 + 3.0,
                    &dir_txt,
                    9.0,
                    400,
                    "textMuted",
                    "end",
                    MONO,
                );
            }
            c.r(caja, cy, celda_w, ch, "fillCell", 1.5, 0.0);
            if !valor.is_empty() && !sin_valores {
                let lineas = lineas_etiqueta(valor);
                if lineas.len() == 1 {
                    c.t(
                        caja + celda_w / 2.0,
                        cy + ch / 2.0 + 5.0,
                        lineas[0],
                        13.0,
                        700,
                        "textMain",
                        "middle",
                        MONO,
                    );
                } else {
                    let y_base =
                        cy + ch / 2.0 + 4.5 - ((lineas.len() - 1) as f64 * interlineado) / 2.0;
                    for (k, linea) in lineas.iter().enumerate() {
                        c.t(
                            caja + celda_w / 2.0,
                            y_base + k as f64 * interlineado,
                            linea,
                            13.0,
                            700,
                            "textMain",
                            "middle",
                            MONO,
                        );
                    }
                }
            } else {
                c.vacio(caja + 14.0, caja + celda_w - 14.0, cy + ch - 8.0);
            }
            if inicial && !sin_ptrs && idx.to_string() == tope_str {
                let sx = caja + celda_w + 30.0;
                let sy = cy + ch / 2.0;
                c.r(sx, sy - 10.0, 64.0, 20.0, "fillBadge", 1.3, 3.0);
                c.t(
                    sx + 32.0,
                    sy + 4.0,
                    &top_label,
                    9.5,
                    700,
                    "textMain",
                    "middle",
                    MONO,
                );
                c.linea(
                    sx,
                    sy,
                    caja + celda_w + 3.0,
                    sy,
                    "accentPrimary",
                    1.6,
                    Some("main"),
                    "",
                );
            }
            cy += ch;
        }
        c.add(format!(
            r#"<path d="M {} {} L {} {} L {} {} L {} {}" fill="none" stroke="{}" stroke-width="2.5"/>"#,
            fmt_num_clean(caja - 3.0),
            fmt_num_clean(y0 - 4.0),
            fmt_num_clean(caja - 3.0),
            fmt_num_clean(fondo + 3.0),
            fmt_num_clean(caja + celda_w + 3.0),
            fmt_num_clean(fondo + 3.0),
            fmt_num_clean(caja + celda_w + 3.0),
            fmt_num_clean(y0 - 4.0),
            c.pal.stroke_main
        ));
        let tope_txt = if inicial && !sin_ptrs {
            tope_str.as_str()
        } else {
            "___"
        };
        c.t(
            caja + celda_w / 2.0,
            fondo + 18.0,
            &format!("BASE | tope = {tope_txt}"),
            9.5,
            600,
            "textMuted",
            "middle",
            MONO,
        );
    };

    let ancho = if b.get("layout").and_then(Value::as_str) == Some("vertical_multi") {
        let raw_labels = lista_o_vacia(b, "traceLabels")?;
        let etiquetas: Vec<String> = raw_labels.iter().map(valor_py).collect();
        let cuantas = if etiquetas.is_empty() {
            2
        } else {
            etiquetas.len().clamp(2, 4)
        };
        let max_lbl = etiquetas
            .iter()
            .map(|e| e.chars().count())
            .max()
            .unwrap_or(0) as f64;
        let paso_x = (izq + celda_w + 110.0).max(max_lbl * 6.2 + 40.0);
        for t in 0..cuantas {
            let etiq = etiquetas
                .get(t)
                .cloned()
                .unwrap_or_else(|| format!("Paso {}", t + 1));
            dibujar_instancia(c, t as f64 * paso_x, &etiq, t == 0);
        }
        cuantas as f64 * paso_x
    } else {
        let label = str_o(b, "label", "");
        dibujar_instancia(c, 0.0, &label, true);
        izq + celda_w + 30.0 + 64.0 + 10.0
    };

    Ok((ancho, y0 + alto_pila + 28.0))
}

// ---------------------------------------------------------------------------
// Cola (`queue`: lineal y circular)
// ---------------------------------------------------------------------------

pub(super) fn render_queue(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    envolver_tipo("queue", render_queue_inner(c, b))
}

pub(super) fn render_queue_inner(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    match b.get("variant").and_then(Value::as_str) {
        Some("ring") | Some("circular_buffer") => return render_cola_anillo(c, b, false),
        Some("deque") => return render_cola_anillo(c, b, true),
        // Cualquier otra variante se dibuja como siempre: lineal (o circular).
        _ => {}
    }
    let vals = valores(b)?;
    let cap = capacidad(b, vals.len(), 8, 4, 12);
    let frente = b.get("frontIndex").map(valor_py).unwrap_or_default();
    let final_ = b.get("rearIndex").map(valor_py).unwrap_or_default();
    let sin_valores = flag_f(b, "blankValues");
    let sin_ptrs = flag_f(b, "blankPointers");
    let top = encabezado(c, b, "");

    if b.get("variant").and_then(Value::as_str) == Some("circular") {
        let cx = 150.0_f64;
        let cy = top + 130.0;
        let r_ext = 96.0_f64;
        let r_int = 52.0_f64;
        let r_texto = (r_ext + r_int) / 2.0;
        let r_indice = r_int - 13.0;
        let pt = |radio: f64, ang: f64| -> String {
            format!(
                "{:.2} {:.2}",
                cx + radio * ang.cos(),
                cy + radio * ang.sin()
            )
        };

        for i in 0..cap {
            let a0 = (i as f64 / cap as f64) * 2.0 * PI - FRAC_PI_2;
            let a1 = ((i + 1) as f64 / cap as f64) * 2.0 * PI - FRAC_PI_2;
            let am = (a0 + a1) / 2.0;
            c.add(format!(
                r#"<path d="M {} A 96 96 0 0 1 {} L {} A 52 52 0 0 0 {} Z" fill="{}" stroke="{}" stroke-width="1.6"/>"#,
                pt(r_ext, a0),
                pt(r_ext, a1),
                pt(r_int, a1),
                pt(r_int, a0),
                c.pal.fill_cell,
                c.pal.stroke_main
            ));
            c.t(
                cx + r_indice * am.cos(),
                cy + r_indice * am.sin() + 3.5,
                &format!("[{i}]"),
                10.0,
                700,
                "textSub",
                "middle",
                MONO,
            );
            let valor = vals.get(i).map(String::as_str).unwrap_or("");
            if !valor.is_empty() && !sin_valores {
                c.t(
                    cx + r_texto * am.cos(),
                    cy + r_texto * am.sin() + 4.0,
                    valor,
                    12.5,
                    700,
                    "textMain",
                    "middle",
                    MONO,
                );
            }
            let i_str = i.to_string();
            if !sin_ptrs && (i_str == frente || i_str == final_) {
                c.linea(
                    cx + (r_ext + 28.0) * am.cos(),
                    cy + (r_ext + 28.0) * am.sin(),
                    cx + (r_ext + 4.0) * am.cos(),
                    cy + (r_ext + 4.0) * am.sin(),
                    "accentPrimary",
                    1.75,
                    Some("main"),
                    "",
                );
                let etiqueta = if frente == final_ {
                    "FRENTE=FINAL"
                } else if i_str == frente {
                    "FRENTE"
                } else {
                    "FINAL"
                };
                c.t(
                    cx + (r_ext + 42.0) * am.cos(),
                    cy + (r_ext + 42.0) * am.sin() + 4.0,
                    etiqueta,
                    10.0,
                    700,
                    "textMain",
                    "middle",
                    MONO,
                );
            }
        }
        c.t(
            cx,
            cy + 4.0,
            &format!("N = {cap}"),
            10.0,
            700,
            "textMuted",
            "middle",
            MONO,
        );
        if !flag_t(b, "showPanel") {
            return Ok((320.0, top + 270.0));
        }
        let px = 330.0_f64;
        let pw = 400.0_f64;
        c.add(format!(
            r#"<g transform="translate(330, {})">"#,
            fmt_num_clean(top + 30.0)
        ));
        c.r(0.0, 0.0, pw, 190.0, "fillHeader", 1.4, 4.0);
        c.t(
            14.0,
            24.0,
            &format!("Índices de la cola circular (módulo N = {cap})"),
            12.0,
            700,
            "textMain",
            "start",
            SANS,
        );
        c.linea(0.0, 34.0, pw, 34.0, "strokeMain", 1.0, None, "");
        let f_txt = if sin_ptrs { "______" } else { &frente };
        let r_txt = if sin_ptrs { "______" } else { &final_ };
        c.t(
            14.0,
            56.0,
            &format!("• FRENTE = {f_txt}   (próximo a salir)"),
            11.0,
            600,
            "textMain",
            "start",
            MONO,
        );
        c.t(
            14.0,
            78.0,
            &format!("• FINAL  = {r_txt}   (último insertado)"),
            11.0,
            600,
            "textMain",
            "start",
            MONO,
        );
        c.t(
            14.0,
            108.0,
            "Aritmética modular:",
            10.5,
            400,
            "textSub",
            "start",
            MONO,
        );
        c.t(
            22.0,
            126.0,
            &format!("Encolar:     final  = (final + 1) % {cap}"),
            10.0,
            400,
            "textMuted",
            "start",
            MONO,
        );
        c.t(
            22.0,
            144.0,
            &format!("Desencolar:  frente = (frente + 1) % {cap}"),
            10.0,
            400,
            "textMuted",
            "start",
            MONO,
        );
        c.t(
            22.0,
            162.0,
            &format!("Llena:       (final + 1) % {cap} == frente"),
            10.0,
            400,
            "textMuted",
            "start",
            MONO,
        );
        c.t(
            22.0,
            180.0,
            "Cantidad:    cant = _________",
            10.0,
            400,
            "textMuted",
            "start",
            MONO,
        );
        c.add("</g>");
        return Ok((px + pw + 10.0, top + 270.0));
    }

    let x0 = 110.0_f64;
    let celda_w = 60.0_f64;
    let celda_h = 50.0_f64;
    let y = top + 58.0;
    let fin_x = x0 + cap as f64 * celda_w;

    c.t(
        x0 - 14.0,
        y + 20.0,
        "DESENCOLAR",
        10.0,
        700,
        "textSub",
        "end",
        MONO,
    );
    c.t(
        x0 - 14.0,
        y + 34.0,
        "← sale frente",
        9.0,
        400,
        "textMuted",
        "end",
        MONO,
    );
    c.t(
        fin_x + 14.0,
        y + 20.0,
        "ENCOLAR(x)",
        10.0,
        700,
        "textSub",
        "start",
        MONO,
    );
    c.t(
        fin_x + 14.0,
        y + 34.0,
        "← entra final",
        9.0,
        400,
        "textMuted",
        "start",
        MONO,
    );
    c.linea(
        x0 - 6.0,
        y - 3.0,
        fin_x + 6.0,
        y - 3.0,
        "strokeMain",
        2.2,
        None,
        "",
    );
    c.linea(
        x0 - 6.0,
        y + celda_h + 3.0,
        fin_x + 6.0,
        y + celda_h + 3.0,
        "strokeMain",
        2.2,
        None,
        "",
    );

    for i in 0..cap {
        let cx = x0 + i as f64 * celda_w;
        let centro = cx + celda_w / 2.0;
        c.t(
            centro,
            y - 9.0,
            &format!("[{i}]"),
            10.5,
            700,
            "textSub",
            "middle",
            MONO,
        );
        c.r(cx, y, celda_w, celda_h, "fillCell", 1.5, 0.0);
        let valor = vals.get(i).map(String::as_str).unwrap_or("");
        if !valor.is_empty() && !sin_valores {
            c.t(
                centro,
                y + celda_h / 2.0 + 5.0,
                valor,
                14.0,
                700,
                "textMain",
                "middle",
                MONO,
            );
        } else {
            c.vacio(cx + 10.0, cx + celda_w - 10.0, y + celda_h - 12.0);
        }
        if sin_ptrs {
            continue;
        }
        let i_str = i.to_string();
        if i_str == frente {
            c.linea(
                centro,
                y + celda_h + 24.0,
                centro,
                y + celda_h + 6.0,
                "accentPrimary",
                1.6,
                Some("main"),
                "",
            );
            c.r(
                centro - 30.0,
                y + celda_h + 24.0,
                60.0,
                18.0,
                "fillBadge",
                1.2,
                3.0,
            );
            c.t(
                centro,
                y + celda_h + 37.0,
                "FRENTE",
                9.5,
                700,
                "textMain",
                "middle",
                MONO,
            );
        }
        if i_str == final_ {
            let cx_fin = if i_str == frente {
                centro + 18.0
            } else {
                centro
            };
            c.linea(
                cx_fin,
                y - 34.0,
                cx_fin,
                y - 21.0,
                "accentPrimary",
                1.6,
                Some("main"),
                "",
            );
            c.r(cx_fin - 28.0, y - 52.0, 56.0, 18.0, "fillBadge", 1.2, 3.0);
            c.t(
                cx_fin,
                y - 39.0,
                "FINAL",
                9.5,
                700,
                "textMain",
                "middle",
                MONO,
            );
        }
    }

    Ok((fin_x + 110.0, y + celda_h + 50.0))
}

/// Las partes del panel de una cola circular que se pueden dejar en blanco.
pub(super) const BLANCOS_ANILLO: [&str; 6] = ["front", "last", "count", "next", "values", "order"];

/// Una cola circular (o una deque) por su capacidad, el índice del frente y los valores en orden
/// lógico: la cantidad es el largo de los valores; el último ocupado, `(frente + cantidad - 1) % N`
/// y el siguiente para agregar al final, `(frente + cantidad) % N`.
pub(super) fn render_cola_anillo(
    c: &mut Lienzo,
    b: &Bloque,
    deque: bool,
) -> Result<Punto, ErrorDiagrama> {
    let vals = valores(b)?;
    let Some(cap) = b.get("capacity").filter(|v| !v.is_null()) else {
        return Err(ErrorDiagrama::new(
            "falta 'capacity' (la cantidad de celdas del arreglo)",
        ));
    };
    let cap = match cap.as_u64() {
        Some(k) if (1..=12).contains(&k) => k as usize,
        _ => {
            return Err(ErrorDiagrama::new(format!(
                "'capacity' tiene que estar entre 1 y 12: {}",
                texto(cap)
            )))
        }
    };
    let frente = match b.get("frontIndex").filter(|v| !v.is_null()) {
        None => {
            return Err(ErrorDiagrama::new(
                "falta 'frontIndex' (el índice del primer elemento)",
            ))
        }
        Some(v) => match v.as_u64() {
            Some(k) if (k as usize) < cap => k as usize,
            _ => {
                return Err(ErrorDiagrama::new(format!(
                    "'frontIndex' tiene que estar entre 0 y {}: {}",
                    cap - 1,
                    texto(v)
                )));
            }
        },
    };
    let cant = vals.len();
    if cant > cap {
        return Err(ErrorDiagrama::new(format!(
            "hay {cant} valores y la capacidad es {cap}: no entran"
        )));
    }
    let mut blancos: HashSet<String> = HashSet::new();
    for v in lista_o_vacia(b, "blank")? {
        let t = texto(v);
        if !BLANCOS_ANILLO.contains(&t.as_str()) {
            return Err(ErrorDiagrama::new(format!(
                "'blank' admite {}: no '{t}'",
                BLANCOS_ANILLO.join(", ")
            )));
        }
        blancos.insert(t);
    }
    let oculto = |k: &str| blancos.contains(k);
    let ultimo = (cant > 0).then(|| (frente + cant - 1) % cap);
    // Llena, el siguiente coincide con el frente: no hay dónde agregar.
    let siguiente = (frente + cant) % cap;
    let llena = cant == cap;
    let mut fisico: Vec<Option<(usize, &str)>> = vec![None; cap];
    for (k, v) in vals.iter().enumerate() {
        fisico[(frente + k) % cap] = Some((k, v.as_str()));
    }

    let nombre = if deque {
        "Deque circular"
    } else {
        "Cola circular"
    };
    let top = encabezado(c, b, &format!("{nombre}: N = {cap}"));
    let x0 = 30.0_f64;
    let celda_w = 58.0_f64;
    let celda_h = 48.0_f64;
    let y = top + 72.0;
    let fin_x = x0 + cap as f64 * celda_w;

    // La vuelta: del final del arreglo se sigue en la celda 0.
    c.add(format!(
        r#"<path d="M {:.1} {:.1} C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1}" fill="none" stroke="{}" stroke-width="1.3" stroke-dasharray="5 3" marker-end="url(#flecha-sub-{})"/>"#,
        fin_x - 10.0,
        y - 22.0,
        fin_x - 10.0,
        y - 52.0,
        x0 + 10.0,
        y - 52.0,
        x0 + 10.0,
        y - 24.0,
        c.pal.stroke_sub,
        c.sufijo
    ));
    c.t(
        (x0 + fin_x) / 2.0,
        y - 58.0,
        &format!("índice siguiente: (i + 1) % {cap}"),
        9.5,
        400,
        "textMuted",
        "middle",
        MONO,
    );

    for (i, celda) in fisico.iter().enumerate() {
        let cx = x0 + i as f64 * celda_w;
        let centro = cx + celda_w / 2.0;
        c.t(
            centro,
            y - 8.0,
            &format!("[{i}]"),
            10.5,
            700,
            "textSub",
            "middle",
            MONO,
        );
        match celda {
            Some((k, v)) => {
                c.r(cx, y, celda_w, celda_h, "fillCell", 1.6, 0.0);
                if oculto("values") || v.is_empty() {
                    c.vacio(cx + 10.0, cx + celda_w - 10.0, y + celda_h - 12.0);
                } else {
                    c.t(
                        centro,
                        y + celda_h / 2.0 + 3.0,
                        v,
                        14.0,
                        700,
                        "textMain",
                        "middle",
                        MONO,
                    );
                }
                if !oculto("order") {
                    c.t(
                        cx + celda_w - 5.0,
                        y + celda_h - 5.0,
                        &format!("{}º", k + 1),
                        8.5,
                        600,
                        "textMuted",
                        "end",
                        SANS,
                    );
                }
            }
            None => {
                c.add(format!(
                    r#"<rect x="{cx:.1}" y="{y:.1}" width="{celda_w:.1}" height="{celda_h:.1}" fill="none" stroke="{}" stroke-width="1.2" stroke-dasharray="4 3"/>"#,
                    c.pal.stroke_muted
                ));
                if oculto("values") || oculto("order") {
                    c.vacio(cx + 10.0, cx + celda_w - 10.0, y + celda_h - 12.0);
                } else {
                    c.t(
                        centro,
                        y + celda_h / 2.0 + 3.0,
                        "libre",
                        9.5,
                        400,
                        "textMuted",
                        "middle",
                        SANS,
                    );
                }
            }
        }
    }

    // Los índices, debajo de su celda; varios en la misma celda se apilan.
    let mut marcas: Vec<Vec<&str>> = vec![Vec::new(); cap];
    if !oculto("front") {
        marcas[frente].push("frente");
    }
    if let (Some(u), false) = (ultimo, oculto("last")) {
        marcas[u].push("último");
    }
    if !llena && !oculto("next") {
        marcas[siguiente].push("siguiente");
    }
    let mut y_marcas = y + celda_h;
    for (i, m) in marcas.iter().enumerate() {
        if m.is_empty() {
            continue;
        }
        let centro = x0 + i as f64 * celda_w + celda_w / 2.0;
        c.linea(
            centro,
            y + celda_h + 22.0,
            centro,
            y + celda_h + 5.0,
            "accentPrimary",
            1.6,
            Some("main"),
            "",
        );
        for (k, rotulo) in m.iter().enumerate() {
            let yy = y + celda_h + 36.0 + k as f64 * 14.0;
            c.t(centro, yy, rotulo, 10.0, 700, "textMain", "middle", MONO);
            y_marcas = y_marcas.max(yy);
        }
    }

    // El panel: los índices y la cantidad, con lo que hace cada operación.
    let dato = |clave: &str, valor: Option<usize>, sin: &str| -> String {
        if oculto(clave) {
            "____".to_string()
        } else {
            valor
                .map(|v| v.to_string())
                .unwrap_or_else(|| sin.to_string())
        }
    };
    let mut lineas = vec![
        format!("capacidad N = {cap}"),
        format!("frente = {}", dato("front", Some(frente), "")),
        format!("cantidad = {}", dato("count", Some(cant), "")),
        format!("último = {}", dato("last", ultimo, "— (vacía)")),
        format!(
            "siguiente = {}{}",
            dato("next", Some(siguiente), ""),
            if llena && !oculto("next") && !oculto("count") {
                " (= frente, pero llena: no hay lugar)"
            } else {
                ""
            }
        ),
    ];
    lineas.push(String::new());
    if deque {
        lineas.push("agregar al frente: frente = (frente - 1 + N) % N; cantidad++".to_string());
        lineas.push("agregar al final: datos[(frente + cantidad) % N] = x; cantidad++".to_string());
        lineas.push("quitar del frente: frente = (frente + 1) % N; cantidad--".to_string());
        lineas.push("quitar del final: cantidad--".to_string());
    } else {
        lineas.push("encolar: datos[(frente + cantidad) % N] = x; cantidad++".to_string());
        lineas.push("desencolar: frente = (frente + 1) % N; cantidad--".to_string());
    }
    let py = y_marcas + 22.0;
    let ancho_panel = lineas
        .iter()
        .map(|l| c.ancho_texto(l, 10.0))
        .fold(0.0, f64::max)
        + 28.0;
    let alto_panel = lineas.len() as f64 * 16.0 + 14.0;
    c.r(x0, py, ancho_panel, alto_panel, "fillHeader", 1.2, 4.0);
    for (k, l) in lineas.iter().enumerate() {
        let color = if k >= 5 { "textMuted" } else { "textMain" };
        c.t(
            x0 + 14.0,
            py + 20.0 + k as f64 * 16.0,
            l,
            10.0,
            if k < 5 { 700 } else { 400 },
            color,
            "start",
            MONO,
        );
    }
    Ok((
        (fin_x + 20.0).max(x0 + ancho_panel + 10.0),
        py + alto_panel + 8.0,
    ))
}
