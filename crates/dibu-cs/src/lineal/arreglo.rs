use super::*;

// ---------------------------------------------------------------------------
// Arreglo (`array`)
// ---------------------------------------------------------------------------

pub(super) fn render_array(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    envolver_tipo("array", render_array_inner(c, b))
}

pub(super) fn render_array_inner(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let es_ptr_arith = match b.get("variant") {
        None | Some(Value::Null) => false,
        Some(Value::String(v)) if v == "python_sequence" => return render_secuencia_python(c, b),
        Some(Value::String(v)) if v == "c_string" => return render_cadena_c(c, b),
        Some(Value::String(v)) if v == "pointer_arith" => true,
        Some(Value::String(v)) if v == "dynamic_array" => return render_dynamic_array(c, b),
        Some(Value::String(v)) if v == "stream_buffer" => return render_stream_buffer(c, b),
        Some(otro) => {
            return Err(ErrorDiagrama::new(format!(
                "variante de arreglo no soportada: {} (python_sequence, c_string, pointer_arith, dynamic_array o stream_buffer)",
                repr_val(otro)
            )));
        }
    };
    let vals = valores(b)?;
    let cap = capacidad(b, vals.len(), 8, 1, 16);
    let base = hex_b(b, "baseAddr", 0x1000);
    let paso = entero_b(b, "typeSize", 4, 1, 64);
    let direcciones = flag_f(b, "showAddresses") || es_ptr_arith;
    let offsets = flag_f(b, "showOffsets") || es_ptr_arith;
    let indices = flag_t(b, "showIndices");
    let dual_indices = flag_f(b, "dualIndices");
    let sin_valores = flag_f(b, "blankValues");
    let sin_dirs = flag_f(b, "blankAddrs");

    // `slice: {start, stop, step}` sobre arreglo estándar
    let corte_arr = match b.get("slice") {
        None | Some(Value::Null) => None,
        Some(Value::Object(obj)) => {
            let (inicio, fin, paso_s) = (
                limite_corte(obj, "start")?,
                limite_corte(obj, "stop")?,
                limite_corte(obj, "step")?,
            );
            let (_, _, p, elegidos) = indices_corte(cap, inicio, fin, paso_s)?;
            Some((p, elegidos))
        }
        Some(otro) => {
            return Err(ErrorDiagrama::new(format!(
                "'slice' tiene que ser un objeto {{start, stop, step}}: {}",
                repr_val(otro)
            )));
        }
    };
    let elegidas_slice: HashSet<usize> = corte_arr
        .as_ref()
        .map(|(_, el)| el.iter().copied().collect())
        .unwrap_or_default();

    // `cursor: {index, label}` o `{before, after, removed, label}`
    let cursor_obj = b.get("cursor").and_then(Value::as_object);
    let hay_cursor = cursor_obj.is_some();

    let extra = if direcciones {
        format!("Base: {} | sizeof: {paso}B", fmt_hex(base))
    } else {
        String::new()
    };
    let top = encabezado(c, b, &extra);
    // Un puntero en `n` señala el límite excluido: el borde derecho, sin una celda `a[n]`.
    let ptrs = punteros(b, cap + 1);
    let rango = leer_rango(b, cap)?;

    let celda_w = 64.0_f64;
    let celda_h = 54.0_f64;
    let mut y = top
        + if !ptrs.is_empty() || hay_cursor {
            64.0
        } else {
            30.0
        };

    // `header`: el struct descriptor a la izquierda (`elementos -> 0`, `tope = 3`), con una flecha
    // desde cada campo puntero a su celda.
    let cabecera_val = b.get("header").filter(|v| !v.is_null());
    let mut campos = Vec::new();
    let mut valores_cabecera = Vec::new();
    let mut destinos_cabecera = Vec::new();
    let mut cabeza_w = 0.0;
    if let Some(cab_val) = cabecera_val {
        campos = campos_cabecera(cab_val, "header")?;
        let Some(cab_obj) = cab_val.as_object() else {
            return Err(ErrorDiagrama::new(
                "'header' necesita 'fields', la lista de sus campos",
            ));
        };
        for campo in &campos {
            let Some(dest) = &campo.destino else {
                valores_cabecera.push(campo.valor.clone());
                destinos_cabecera.push(None);
                continue;
            };
            let idx = dest
                .parse::<usize>()
                .ok()
                .filter(|&i| i < cap && dest.chars().all(|ch| ch.is_ascii_digit()));
            let Some(idx) = idx else {
                return Err(ErrorDiagrama::new(format!(
                    "'header': {} apunta a la celda '{dest}', y hay {cap} celdas (de 0 a {})",
                    campo.nombre,
                    cap - 1
                )));
            };
            valores_cabecera.push(if direcciones && !sin_dirs {
                fmt_hex(base.saturating_add((idx as i64).saturating_mul(paso)))
            } else {
                String::new()
            });
            destinos_cabecera.push(Some(idx));
        }
        cabeza_w = ancho_cabecera(cab_obj, &campos, &valores_cabecera).ceil();
        // El primer campo puntero queda a la altura de las celdas; el título del struct, arriba.
        let k = destinos_cabecera
            .iter()
            .position(Option::is_some)
            .unwrap_or(0) as f64;
        let y_cab = y + celda_h / 2.0 - FILA_CABECERA / 2.0 - k * FILA_CABECERA;
        if y_cab < top + 22.0 {
            y += top + 22.0 - y_cab;
        }
    }
    let x0 = if cabecera_val.is_some() {
        cabeza_w + 56.0
    } else {
        78.0_f64
    };
    let rotulos = cabecera_val.is_none();

    if indices && rotulos {
        c.t(
            x0 - 10.0,
            y - 8.0,
            "Índice [i]:",
            10.0,
            600,
            "textSub",
            "end",
            MONO,
        );
    }
    if rotulos {
        c.t(
            x0 - 10.0,
            y + celda_h / 2.0 + 4.0,
            "Valor:",
            10.5,
            700,
            "textMain",
            "end",
            MONO,
        );
    }
    if direcciones && rotulos {
        c.t(
            x0 - 10.0,
            y + celda_h + 17.0,
            "Dirección:",
            10.0,
            600,
            "textSub",
            "end",
            MONO,
        );
    }
    if offsets && rotulos {
        c.t(
            x0 - 10.0,
            y + celda_h + 32.0,
            "Offset:",
            9.5,
            400,
            "textMuted",
            "end",
            MONO,
        );
    }

    for i in 0..cap {
        let cx = x0 + i as f64 * celda_w;
        let centro = cx + celda_w / 2.0;
        if let Some(etiquetas) = ptrs.get(&i) {
            insignia_puntero(c, centro, y, &etiquetas.join(", "));
        }
        if indices {
            c.t(
                centro,
                y - 7.0,
                &format!("[{i}]"),
                11.0,
                700,
                "textSub",
                "middle",
                MONO,
            );
        }
        let fill_celda = if elegidas_slice.contains(&i) {
            "fillHighlight"
        } else {
            "fillCell"
        };
        c.r(cx, y, celda_w, celda_h, fill_celda, 1.75, 0.0);
        let valor = vals.get(i).map(String::as_str).unwrap_or("");
        if !valor.is_empty() && !sin_valores {
            c.t(
                centro,
                y + celda_h / 2.0 + 5.0,
                valor,
                15.0,
                700,
                "textMain",
                "middle",
                MONO,
            );
        } else {
            c.vacio(cx + 10.0, cx + celda_w - 10.0, y + celda_h - 12.0);
        }
        if direcciones {
            let dir_txt = if sin_dirs {
                "0x____".to_string()
            } else {
                fmt_hex(base.saturating_add((i as i64).saturating_mul(paso)))
            };
            c.t(
                centro,
                y + celda_h + 17.0,
                &dir_txt,
                10.0,
                600,
                "textSub",
                "middle",
                MONO,
            );
        }
        if offsets {
            let off = (i as i64).saturating_mul(paso);
            c.t(
                centro,
                y + celda_h + 32.0,
                &format!("+{off}B"),
                9.0,
                400,
                "textMuted",
                "middle",
                MONO,
            );
        }
    }

    let mut ancho = x0 + cap as f64 * celda_w + 20.0;
    if let Some(etiquetas) = ptrs.get(&cap) {
        ancho = ancho.max(limite_excluido(
            c,
            x0 + cap as f64 * celda_w,
            y,
            celda_h,
            &etiquetas.join(", "),
        ));
    }
    let mut alto = y
        + celda_h
        + if offsets {
            42.0
        } else if direcciones {
            26.0
        } else {
            12.0
        };
    if dual_indices {
        let y_neg = alto + 6.0;
        if rotulos {
            c.t(
                x0 - 10.0,
                y_neg,
                "Negativo:",
                10.0,
                600,
                "textSub",
                "end",
                MONO,
            );
        }
        for i in 0..cap {
            let centro = x0 + i as f64 * celda_w + celda_w / 2.0;
            c.t(
                centro,
                y_neg,
                &format!("[−{}]", cap - i),
                10.5,
                700,
                "textMuted",
                "middle",
                MONO,
            );
        }
        alto = y_neg + 12.0;
    }
    if let Some((p, ref elegidos)) = corte_arr {
        if elegidos.len() >= 2 {
            let y_arco = alto + 4.0;
            for w in elegidos.windows(2) {
                let cx1 = x0 + w[0] as f64 * celda_w + celda_w / 2.0;
                let cx2 = x0 + w[1] as f64 * celda_w + celda_w / 2.0;
                let xm = (cx1 + cx2) / 2.0;
                let arco = ((cx2 - cx1).abs() * 0.22).clamp(14.0, 28.0);
                let y_ctrl = y_arco + arco * 1.4;
                c.add(format!(
                    r#"<path d="M {cx1:.1} {y_arco:.1} Q {xm:.1} {y_ctrl:.1} {cx2:.1} {y_arco:.1}" fill="none" stroke="{}" stroke-width="1.5" marker-end="url(#flecha-main-{})"/>"#,
                    c.pal.accent_primary, c.sufijo
                ));
            }
            let etiq_step = format!("step = {p}");
            let x_mid = x0 + (cap as f64 * celda_w) / 2.0;
            c.t(
                x_mid,
                y_arco + 30.0,
                &etiq_step,
                10.0,
                700,
                "accentPrimary",
                "middle",
                MONO,
            );
            alto = y_arco + 38.0;
        }
    }
    if let Some(cur) = cursor_obj {
        let lbl = cur
            .get("label")
            .filter(|v| !v.is_null())
            .map(texto)
            .unwrap_or_else(|| "cursor".to_string());
        if let Some(idx) = cur.get("index").and_then(Value::as_u64).map(|u| u as usize) {
            if idx < cap {
                let centro = x0 + idx as f64 * celda_w + celda_w / 2.0;
                insignia_puntero(c, centro, y, &lbl);
            }
        }
        if let Some(before) = cur
            .get("before")
            .and_then(Value::as_u64)
            .map(|u| u as usize)
        {
            if before < cap {
                let centro = x0 + before as f64 * celda_w + celda_w / 2.0;
                insignia_puntero(c, centro, y, &format!("{lbl} (antes)"));
            }
        }
        if let Some(after) = cur.get("after").and_then(Value::as_u64).map(|u| u as usize) {
            if after < cap {
                let centro = x0 + after as f64 * celda_w + celda_w / 2.0;
                let w_b = 46.0_f64.max((lbl.len() + 10) as f64 * 6.8 + 10.0);
                let y_ab = alto + 10.0;
                c.add(format!(
                    r#"<rect x="{:.1}" y="{y_ab:.1}" width="{w_b:.1}" height="18.0" rx="3" fill="none" stroke="{}" stroke-width="1.3" stroke-dasharray="4 2"/>"#,
                    centro - w_b / 2.0,
                    c.pal.accent_primary
                ));
                c.t(
                    centro,
                    y_ab + 13.0,
                    &format!("{lbl} (después)"),
                    9.5,
                    700,
                    "accentPrimary",
                    "middle",
                    MONO,
                );
                c.linea(
                    centro,
                    y_ab,
                    centro,
                    y + celda_h + 4.0,
                    "accentPrimary",
                    1.3,
                    Some("main"),
                    "3 2",
                );
                alto = alto.max(y_ab + 24.0);
                ancho = ancho.max(centro + w_b / 2.0 + 12.0);
            }
        }
        if let Some(rem) = cur
            .get("removed")
            .and_then(Value::as_u64)
            .map(|u| u as usize)
        {
            if rem < cap {
                let rx = x0 + rem as f64 * celda_w;
                c.linea(
                    rx + 6.0,
                    y + 6.0,
                    rx + celda_w - 6.0,
                    y + celda_h - 6.0,
                    "strokeMuted",
                    1.8,
                    None,
                    "",
                );
                c.linea(
                    rx + celda_w - 6.0,
                    y + 6.0,
                    rx + 6.0,
                    y + celda_h - 6.0,
                    "strokeMuted",
                    1.8,
                    None,
                    "",
                );
            }
        }
    }
    // `circular`: el arreglo como cola circular; una flecha de la última celda a la primera, `% N`.
    if flag_f(b, "circular") {
        let xa = x0 + cap as f64 * celda_w;
        let yb = alto + 8.0;
        let medio = y + celda_h / 2.0;
        c.add(format!(
            r#"<path d="M {:.1} {medio:.1} L {:.1} {medio:.1} L {:.1} {yb:.1} L {:.1} {yb:.1} L {:.1} {:.1}" fill="none" stroke="{}" stroke-width="1.5" stroke-dasharray="5 3" marker-end="url(#flecha-main-{})"/>"#,
            xa + 2.0,
            xa + 18.0,
            xa + 18.0,
            x0 + celda_w / 2.0,
            x0 + celda_w / 2.0,
            y + celda_h + if direcciones || offsets { alto - y - celda_h - 4.0 } else { 3.0 },
            c.pal.accent_primary,
            c.sufijo
        ));
        let rotulo = format!("[{}] → [0]: índice % {cap}", cap - 1);
        c.t(
            (x0 + xa) / 2.0,
            yb + 14.0,
            &rotulo,
            10.0,
            600,
            "textSub",
            "middle",
            MONO,
        );
        ancho = ancho.max(xa + 26.0);
        alto = yb + 22.0;
    }
    if let Some(cab_obj) = cabecera_val.and_then(Value::as_object) {
        let k0 = destinos_cabecera
            .iter()
            .position(Option::is_some)
            .unwrap_or(0) as f64;
        let y_cab = y + celda_h / 2.0 - FILA_CABECERA / 2.0 - k0 * FILA_CABECERA;
        let centros = cabecera(c, 0.0, y_cab, cabeza_w, cab_obj, &campos, &valores_cabecera)?;
        let mut abajo = alto + 6.0;
        for (k, (dest, centro)) in destinos_cabecera
            .iter()
            .zip(centros.iter().copied())
            .enumerate()
        {
            let Some(idx) = *dest else { continue };
            if idx == 0 && (centro - (y + celda_h / 2.0)).abs() < 0.5 {
                c.linea(
                    cabeza_w,
                    centro,
                    x0 - 3.0,
                    centro,
                    "accentPrimary",
                    1.75,
                    Some("main"),
                    "",
                );
                continue;
            }
            let codo = cabeza_w + 14.0 + 8.0 * k as f64;
            let xc = x0 + idx as f64 * celda_w + celda_w / 2.0;
            c.ruta(&[
                (cabeza_w, centro),
                (codo, centro),
                (codo, abajo),
                (xc, abajo),
                (xc, y + celda_h + 3.0),
            ]);
            abajo += 10.0;
        }
        let fondo_cab = y_cab + campos.len() as f64 * FILA_CABECERA + 8.0;
        alto = alto.max(abajo - 6.0).max(fondo_cab);
    }
    if es_ptr_arith && cap >= 2 {
        let base_ptr = str_o(b, "basePtr", "p");
        let y_arco = alto + 4.0;
        let x_base = x0 + celda_w / 2.0;
        for i in 1..cap {
            let x_dest = x0 + i as f64 * celda_w + celda_w / 2.0;
            let xm = (x_base + x_dest) / 2.0;
            let arco = 14.0 + i as f64 * 12.0;
            let y_ctrl = y_arco + arco * 1.3;
            c.add(format!(
                r#"<path d="M {x_base:.1} {y_arco:.1} Q {xm:.1} {y_ctrl:.1} {x_dest:.1} {y_arco:.1}" fill="none" stroke="{}" stroke-width="1.3" stroke-dasharray="3 2" marker-end="url(#flecha-main-{})"/>"#,
                c.pal.accent_primary, c.sufijo
            ));
            let y_lbl = 0.5 * (y_arco + y_ctrl) + 10.0;
            let txt = format!("{base_ptr}+{i} (+{}B)", i as i64 * paso);
            c.t(xm, y_lbl, &txt, 9.0, 700, "accentPrimary", "middle", MONO);
            alto = alto.max(y_lbl + 10.0);
        }
    }
    if let Some(r) = &rango {
        let (a, w) = dibujar_rango(c, r, x0, celda_w, alto + 4.0);
        alto = a;
        ancho = ancho.max(w);
    }
    Ok((ancho, alto))
}

/// La insignia de un puntero sobre la celda centrada en `centro`, con su flecha.
pub(super) fn insignia_puntero(c: &mut Lienzo, centro: f64, y: f64, txt: &str) -> f64 {
    let ancho = 40.0_f64.max(txt.chars().count() as f64 * 7.5 + 12.0);
    c.r(
        centro - ancho / 2.0,
        y - 48.0,
        ancho,
        18.0,
        "fillBadge",
        1.2,
        3.0,
    );
    c.t(centro, y - 35.0, txt, 10.0, 700, "textMain", "middle", MONO);
    c.linea(
        centro,
        y - 30.0,
        centro,
        y - 19.0,
        "accentPrimary",
        1.5,
        Some("main"),
        "",
    );
    centro + ancho / 2.0
}

/// Un puntero al límite excluido: la insignia sobre el borde derecho y una marca punteada, sin
/// celda. Devuelve hasta dónde llega a la derecha.
pub(super) fn limite_excluido(c: &mut Lienzo, x: f64, y: f64, alto: f64, txt: &str) -> f64 {
    c.linea(
        x,
        y - 16.0,
        x,
        y + alto + 6.0,
        "strokeMain",
        1.6,
        None,
        "4 2",
    );
    insignia_puntero(c, x, y, txt) + 6.0
}

/// Un intervalo semiabierto `[start, stop)` sobre un arreglo, con un orden de visita opcional.
pub(super) struct Rango {
    pub(super) inicio: usize,
    pub(super) fin: usize,
    pub(super) rotulo: Option<String>,
    pub(super) orden: Option<bool>,
    pub(super) en_blanco: bool,
}

pub(super) fn leer_rango(b: &Bloque, n: usize) -> Result<Option<Rango>, ErrorDiagrama> {
    let Some(v) = b.get("range").filter(|v| !v.is_null()) else {
        return Ok(None);
    };
    let Some(r) = v.as_object() else {
        return Err(ErrorDiagrama::new(
            "'range' tiene que ser {start, stop, label, order, blank}",
        ));
    };
    let limite = |clave: &str, defecto: usize| -> Result<usize, ErrorDiagrama> {
        match r.get(clave).filter(|v| !v.is_null()) {
            None => Ok(defecto),
            Some(v) => match v.as_i64() {
                Some(i) if i >= 0 && i as usize <= n => Ok(i as usize),
                _ => Err(ErrorDiagrama::new(format!(
                    "'range.{clave}' tiene que ser un entero entre 0 y {n} (el límite excluido): {}",
                    texto(v)
                ))),
            },
        }
    };
    let inicio = limite("start", 0)?;
    let fin = limite("stop", n)?;
    if inicio > fin {
        return Err(ErrorDiagrama::new(format!(
            "'range': start ({inicio}) es mayor que stop ({fin})"
        )));
    }
    let orden = match r.get("order").filter(|v| !v.is_null()) {
        None => None,
        Some(Value::Bool(false)) => None,
        Some(Value::Bool(true)) => Some(true),
        Some(Value::String(s)) if s == "forward" => Some(true),
        Some(Value::String(s)) if s == "reverse" => Some(false),
        Some(otro) => {
            return Err(ErrorDiagrama::new(format!(
                "'range.order' es true, forward o reverse: {}",
                texto(otro)
            )));
        }
    };
    Ok(Some(Rango {
        inicio,
        fin,
        rotulo: r.get("label").filter(|v| es_truthy(v)).map(texto),
        orden,
        en_blanco: r.get("blank").is_some_and(es_truthy),
    }))
}

/// Dibuja el intervalo debajo de las celdas, desde `y`; devuelve dónde termina, abajo y a la
/// derecha.
pub(super) fn dibujar_rango(c: &mut Lienzo, r: &Rango, x0: f64, celda_w: f64, y: f64) -> Punto {
    let xa = x0 + r.inicio as f64 * celda_w;
    let xb = x0 + r.fin as f64 * celda_w;
    let mut y = y;
    if let (Some(adelante), false) = (r.orden, r.en_blanco) {
        let k = r.fin - r.inicio;
        for (n, i) in (r.inicio..r.fin).enumerate() {
            let centro = x0 + i as f64 * celda_w + celda_w / 2.0;
            let numero = if adelante { n + 1 } else { k - n };
            c.add(format!(
                r#"<circle cx="{centro:.1}" cy="{:.1}" r="8" fill="none" stroke="{}" stroke-width="1.1"/>"#,
                y + 8.0,
                c.pal.stroke_sub
            ));
            c.t(
                centro,
                y + 11.5,
                &numero.to_string(),
                9.5,
                700,
                "textSub",
                "middle",
                MONO,
            );
        }
        if k > 0 {
            y += 20.0;
        }
    }
    let ym = y + 10.0;
    if r.en_blanco {
        c.vacio(x0, x0 + celda_w * 2.0, ym + 4.0);
    } else {
        // `[` en el inicio (incluido) y `)` en el fin (excluido); vacío si coinciden.
        c.linea(xa, ym, xb.max(xa), ym, "strokeMain", 1.4, None, "");
        c.t(xa, ym + 5.0, "[", 15.0, 700, "textMain", "middle", MONO);
        c.t(
            xb + if xa == xb { 7.0 } else { 0.0 },
            ym + 5.0,
            ")",
            15.0,
            700,
            "textMain",
            "middle",
            MONO,
        );
    }
    let rotulo = match (&r.rotulo, r.inicio == r.fin && !r.en_blanco) {
        _ if r.en_blanco => r.rotulo.clone().unwrap_or_default(),
        (Some(t), true) => format!("{t} (vacío)"),
        (Some(t), false) => t.clone(),
        (None, true) => format!("[{}, {}) vacío", r.inicio, r.fin),
        (None, false) => format!("[{}, {})", r.inicio, r.fin),
    };
    let centro = if r.en_blanco {
        x0 + celda_w
    } else {
        (xa + xb) / 2.0
    };
    c.t(
        centro,
        ym + 22.0,
        &rotulo,
        10.0,
        600,
        "textSub",
        "middle",
        MONO,
    );
    (
        ym + 30.0,
        (centro + c.ancho_texto(&rotulo, 10.0) / 2.0).max(xb + 8.0) + 8.0,
    )
}

/// Variante `dynamic_array`: distingue zona ocupada (`0..size-1`) de capacidad reservada
/// (`size..capacity-1`), con llaves de `size` y `capacity` y créditos amortizados opcionales.
fn render_dynamic_array(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let vals = valores(b)?;
    let size = b
        .get("size")
        .and_then(Value::as_u64)
        .map_or(vals.len(), |u| u as usize)
        .min(16);
    let cap = capacidad(b, size.max(vals.len()), size.max(4) as i64, 1, 16);
    let sin_valores = flag_f(b, "blankValues");
    let creditos: Vec<u64> = match b.get("credits").and_then(Value::as_array) {
        Some(a) => a.iter().filter_map(Value::as_u64).collect(),
        None => Vec::new(),
    };
    let hay_creditos = !creditos.is_empty();

    let top = encabezado(c, b, &format!("size = {size} · capacity = {cap}"));
    let x0 = 20.0;
    let cw = 52.0;
    let ch = 44.0;
    let y = top + if hay_creditos { 46.0 } else { 26.0 };

    for i in 0..cap {
        let cx = x0 + i as f64 * cw;
        let ocupado = i < size;
        c.t(
            cx + cw / 2.0,
            y - 7.0,
            &format!("[{i}]"),
            10.0,
            700,
            "textSub",
            "middle",
            MONO,
        );
        if let Some(&cred) = creditos.get(i) {
            if cred > 0 {
                let monedas = "●".repeat((cred as usize).min(4));
                c.t(
                    cx + cw / 2.0,
                    y - 22.0,
                    &monedas,
                    9.5,
                    700,
                    "accentPrimary",
                    "middle",
                    SANS,
                );
            }
        }
        if ocupado {
            c.r(cx, y, cw, ch, "fillHighlight", 1.6, 0.0);
            let txt = vals.get(i).map(String::as_str).unwrap_or("");
            if !txt.is_empty() && !sin_valores {
                c.t(
                    cx + cw / 2.0,
                    y + ch / 2.0 + 4.5,
                    txt,
                    13.0,
                    700,
                    "textMain",
                    "middle",
                    MONO,
                );
            } else {
                c.vacio(cx + 8.0, cx + cw - 8.0, y + ch - 10.0);
            }
        } else {
            c.add(format!(
                r#"<rect x="{cx:.1}" y="{y:.1}" width="{cw:.1}" height="{ch:.1}" fill="none" stroke="{}" stroke-width="1.3" stroke-dasharray="4 3"/>"#,
                c.pal.stroke_muted
            ));
            c.t(
                cx + cw / 2.0,
                y + ch / 2.0 + 4.0,
                "libre",
                9.0,
                500,
                "textMuted",
                "middle",
                SANS,
            );
        }
    }

    let mut yb = y + ch + 10.0;
    if size > 0 {
        let xa = x0 + 2.0;
        let xb = x0 + size as f64 * cw - 2.0;
        c.linea(xa, yb, xa, yb + 6.0, "accentPrimary", 1.4, None, "");
        c.linea(xb, yb, xb, yb + 6.0, "accentPrimary", 1.4, None, "");
        c.linea(xa, yb + 6.0, xb, yb + 6.0, "accentPrimary", 1.4, None, "");
        c.t(
            (xa + xb) / 2.0,
            yb + 19.0,
            &format!("size = {size}"),
            9.5,
            700,
            "accentPrimary",
            "middle",
            MONO,
        );
        yb += 26.0;
    }
    let xa = x0 + 2.0;
    let xz = x0 + cap as f64 * cw - 2.0;
    c.linea(xa, yb, xa, yb + 6.0, "strokeSub", 1.2, None, "");
    c.linea(xz, yb, xz, yb + 6.0, "strokeSub", 1.2, None, "");
    c.linea(xa, yb + 6.0, xz, yb + 6.0, "strokeSub", 1.2, None, "");
    c.t(
        (xa + xz) / 2.0,
        yb + 19.0,
        &format!("capacity = {cap}"),
        9.5,
        600,
        "textSub",
        "middle",
        MONO,
    );

    Ok((x0 + cap as f64 * cw + 24.0, yb + 28.0))
}

/// Variante `stream_buffer`: búfer de entrada/salida con símbolos visibles (`␣`, `\n`, `EOF`),
/// cursor `pos` y resaltado del contenido consumido vs pendiente.
fn render_stream_buffer(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let raw = b
        .get("text")
        .or_else(|| b.get("buffer"))
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_else(|| "25\nJuan\n".to_string());
    let mut simbolos: Vec<String> = Vec::new();
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\\' && chars.peek() == Some(&'n') {
            chars.next();
            simbolos.push("\\n".to_string());
        } else if ch == '\n' {
            simbolos.push("\\n".to_string());
        } else if ch == ' ' {
            simbolos.push("␣".to_string());
        } else {
            simbolos.push(ch.to_string());
        }
        if simbolos.len() >= 18 {
            break;
        }
    }
    simbolos.push("EOF".to_string());
    let n = simbolos.len();
    let pos = b
        .get("pos")
        .or_else(|| b.get("cursor"))
        .and_then(Value::as_u64)
        .map_or(0usize, |u| (u as usize).min(n - 1));
    let pos_lbl = str_o(b, "cursorLabel", "pos");

    let top = encabezado(c, b, "");
    let x0 = 18.0;
    let cw = 36.0;
    let ch = 40.0;
    let y = top + 52.0;

    for (i, sym) in simbolos.iter().enumerate() {
        let cx = x0 + i as f64 * cw;
        let consumido = i < pos;
        let es_eof = i + 1 == n;
        let fill = if consumido {
            "fillBadge"
        } else if i == pos {
            "fillHighlight"
        } else {
            "fillCell"
        };
        c.r(cx, y, cw, ch, fill, 1.3, 0.0);
        c.t(
            cx + cw / 2.0,
            y - 6.0,
            &i.to_string(),
            9.0,
            600,
            "textMuted",
            "middle",
            MONO,
        );
        c.t(
            cx + cw / 2.0,
            y + ch / 2.0 + 4.5,
            sym,
            if es_eof { 9.5 } else { 12.5 },
            if consumido { 400 } else { 700 },
            if consumido {
                "textMuted"
            } else if sym == "\\n" || es_eof {
                "accentPrimary"
            } else {
                "textMain"
            },
            "middle",
            MONO,
        );
    }

    let x_pos = x0 + pos as f64 * cw + cw / 2.0;
    insignia_puntero(c, x_pos, y, &pos_lbl);

    let yb = y + ch + 16.0;
    c.t(
        x0,
        yb,
        "atenuado: consumido · siguiente en cursor: pendiente en el búfer",
        9.5,
        600,
        "textSub",
        "start",
        SANS,
    );
    Ok((x0 + n as f64 * cw + 22.0, yb + 12.0))
}
