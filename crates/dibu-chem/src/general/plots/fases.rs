use super::*;

// --- 4. Diagramas de fases -------------------------------------------------------------------------------

pub(super) fn texto_tp(t: f64, p: f64) -> String {
    format!("{} K; {} atm", fmt_g(Some(t), 4), fmt_g(Some(p), 3))
}

pub(super) fn emitir_polilinea(
    c: &mut Lienzo,
    puntos: &[Punto],
    ancho: f64,
) -> Result<(), ErrorDiagrama> {
    if puntos.is_empty() {
        return Ok(());
    }
    let mut camino = String::new();
    for (i, &(x, y)) in puntos.iter().enumerate() {
        if !(x.is_finite() && y.is_finite()) {
            return Err(ErrorDiagrama::new(
                "phase_diagram: coordenadas no finitas en curva de equilibrio",
            ));
        }
        if i > 0 {
            camino.push(' ');
        }
        let _ = write!(&mut camino, "{x:.1},{y:.1}");
    }
    c.add(format!(
        r#"<polyline points="{camino}" fill="none" stroke="{}" stroke-width="{}"/>"#,
        c.pal.stroke_main,
        dibu_core::fmt_num_clean(ancho)
    ));
    Ok(())
}

pub(super) fn recortar_y_emitir_polilinea(
    c: &mut Lienzo,
    puntos: &[Punto],
    ancho: f64,
    x0: f64,
    y0: f64,
    w: f64,
    h: f64,
) -> Result<(), ErrorDiagrama> {
    if puntos.is_empty() {
        return Ok(());
    }
    let (x1, y1) = (x0 + w, y0 + h);
    let recortar = |a: Punto, b: Punto| -> Option<(Punto, Punto)> {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let (mut t0, mut t1) = (0.0_f64, 1.0_f64);
        for (p, q) in [
            (-dx, a.0 - x0),
            (dx, x1 - a.0),
            (-dy, a.1 - y0),
            (dy, y1 - a.1),
        ] {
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
        Some((
            (a.0 + t0 * dx, a.1 + t0 * dy),
            (a.0 + t1 * dx, a.1 + t1 * dy),
        ))
    };

    let mut tramos: Vec<Vec<Punto>> = Vec::new();
    let mut previo: Option<Punto> = None;
    for &(x, y) in puntos {
        if !(x.is_finite() && y.is_finite()) {
            return Err(ErrorDiagrama::new(
                "phase_diagram: coordenadas no finitas en curva de equilibrio",
            ));
        }
        let actual = (x, y);
        if let Some(prev) = previo {
            if let Some((ini, fin)) = recortar(prev, actual) {
                let unir = tramos
                    .last()
                    .and_then(|t| t.last())
                    .is_some_and(|&(lx, ly)| (lx - ini.0).hypot(ly - ini.1) < 0.01);
                if unir {
                    if let Some(ultimo) = tramos.last_mut() {
                        ultimo.push(fin);
                    }
                } else {
                    tramos.push(vec![ini, fin]);
                }
            }
        }
        previo = Some(actual);
    }
    for tramo in tramos {
        emitir_polilinea(c, &tramo, ancho)?;
    }
    Ok(())
}

pub(super) fn render_phase_diagram(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    if opt_texto(b, "kind").as_deref() == Some("eutectic") {
        return render_eutectico(c, b);
    }
    let f = envolver_error("phase_diagram", chem::fases(b))?;
    let top = encabezado_q(c, b);
    let (x0, y0, w, h) = (60.0, top + 16.0, 440.0, 270.0);
    let esquematico = opt_texto(b, "scale").as_deref() != Some("log");
    let (tt, pt) = f.triple;
    let (tc, pc) = f.critico;
    let (t_min, t_max) = (tt * 0.78, tc * 1.12);
    let p_min = f.p_sublimacion(t_min);
    let p_max = pc * 6.0;
    let lmin = p_min.log10();
    let lmax = p_max.log10();

    if !(t_min < t_max
        && p_min > 0.0
        && p_min.is_finite()
        && p_max.is_finite()
        && lmin < lmax
        && rango_ejes_valido(t_min, t_max)
        && rango_ejes_valido(lmin, lmax))
    {
        return Err(ErrorDiagrama::new(
            "phase_diagram: dominio de temperatura o presión inválido o no finito",
        ));
    }

    let ejes_log = if esquematico {
        let trazo = c.pal.stroke_main.clone();
        c.add(format!(
            r#"<line x1="{x0:.1}" y1="{:.1}" x2="{x0:.1}" y2="{:.1}" stroke="{trazo}" stroke-width="1.3" marker-end="url(#flecha-sub-{})"/><line x1="{x0:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{trazo}" stroke-width="1.3" marker-end="url(#flecha-sub-{})"/>"#,
            y0 + h,
            y0 - 6.0,
            c.sufijo,
            y0 + h,
            x0 + w + 8.0,
            y0 + h,
            c.sufijo
        ));
        c.t(
            x0 + w + 4.0,
            y0 + h + 16.0,
            "T",
            11.0,
            700,
            "textMain",
            "end",
            SANS,
        );
        c.t(x0 - 10.0, y0 + 4.0, "P", 11.0, 700, "textMain", "end", SANS);
        None
    } else {
        Some(Ejes::dibujar(
            c,
            EjesConfig {
                x0,
                y0,
                w,
                h,
                xr: (t_min, t_max),
                yr: (lmin, lmax),
                xlabel: "T (K)",
                ylabel: "log₁₀ P (atm)",
                log: false,
                grilla: true,
                origen: false,
                ypaso: None,
            },
        ))
    };

    let px = |t: f64| -> f64 {
        match &ejes_log {
            Some(e) => e.px(t),
            None => x0 + (t - t_min) / (t_max - t_min) * w,
        }
    };
    let py = |p: f64| -> f64 {
        match &ejes_log {
            Some(e) => e.py(p.log10()),
            None => y0 + h - (p.log10() - lmin) / (lmax - lmin) * h,
        }
    };

    let sub_pts: Vec<Punto> = (0..=60)
        .map(|i| {
            let t = t_min + (tt - t_min) * (i as f64 / 60.0);
            (px(t), py(f.p_sublimacion(t)))
        })
        .collect();
    recortar_y_emitir_polilinea(c, &sub_pts, 2.0, x0, y0, w, h)?;

    let vap_pts: Vec<Punto> = (0..=80)
        .map(|i| {
            let t = tt + (tc - tt) * (i as f64 / 80.0);
            (px(t), py(f.p_vapor(t)))
        })
        .collect();
    recortar_y_emitir_polilinea(c, &vap_pts, 2.0, x0, y0, w, h)?;

    let inclinacion = if f.pendiente_fusion < 0.0 {
        -0.18
    } else {
        0.18
    };
    let (x_tp, y_tp) = (px(tt), py(pt));
    let fusion_pts: Vec<Punto> = if esquematico {
        vec![
            (x_tp + inclinacion * (y_tp - (y0 + 2.0)), y0 + 2.0),
            (x_tp, y_tp),
        ]
    } else {
        (0..=60)
            .map(|i| {
                let p = pt * (p_max / pt).powf(i as f64 / 60.0);
                (px(f.t_fusion(p)), py(p))
            })
            .collect()
    };
    recortar_y_emitir_polilinea(c, &fusion_pts, 2.0, x0, y0, w, h)?;

    let x_fusion = |p: f64| -> f64 {
        if esquematico {
            x_tp + inclinacion * (y_tp - py(p))
        } else {
            px(f.t_fusion(p))
        }
    };

    let blancos = booleano(b, "blankPoints", false);
    for (nombre, (t, p), dx) in [
        ("Punto triple", f.triple, 8.0),
        ("Punto crítico", f.critico, 8.0),
    ] {
        c.punto(px(t), py(p), "strokeMain", 3.6);
        let (x_txt, y_txt) = (px(t) + dx, py(p) + 16.0);
        c.t(x_txt, y_txt, nombre, 9.5, 700, "textMain", "start", SANS);
        if blancos {
            c.vacio(x_txt, x_txt + 110.0, y_txt + 14.0);
        } else {
            c.t(
                x_txt,
                y_txt + 12.0,
                &texto_tp(t, p),
                9.0,
                400,
                "textSub",
                "start",
                SANS,
            );
        }
    }

    if booleano(b, "atm", true) && p_min < 1.0 && 1.0 < p_max {
        let y1 = py(1.0);
        c.linea(x0, y1, x0 + w, y1, "strokeSub", 0.9, None, "5 3");
        c.t(
            x0 + 4.0,
            y1 - 4.0,
            "1 atm",
            9.0,
            400,
            "textSub",
            "start",
            SANS,
        );
        let mut cortes: Vec<(&str, f64, f64)> = Vec::new();
        if pt < 1.0 {
            let tf = f
                .normales
                .get("normalMelting")
                .copied()
                .unwrap_or_else(|| f.t_fusion(1.0));
            cortes.push(("Tf", tf, x_fusion(1.0)));
        }
        let (tipo_p, tb_calc) = f.t_de_p(1.0);
        let clave_norm = if tipo_p == "ebullición" {
            "normalBoiling"
        } else {
            "normalSublimation"
        };
        let tb = f.normales.get(clave_norm).copied().unwrap_or(tb_calc);
        let nombre_corte = if tipo_p == "ebullición" {
            "Teb"
        } else {
            "Tsub"
        };
        cortes.push((nombre_corte, tb, px(tb)));
        for (nombre, t, x) in cortes {
            if x.is_finite() && t.is_finite() && (x0..=x0 + w).contains(&x) {
                c.punto(x, y1, "accentPrimary", 2.8);
                c.linea(x, y1, x, y0 + h, "strokeMuted", 0.7, None, "2 3");
                rotulo_q(
                    c,
                    x + 3.0,
                    y0 + h - 6.0,
                    nombre,
                    Some(&format!("{} K", fmt_g(Some(t), 4))),
                    blancos,
                    "start",
                    9.0,
                );
            }
        }
    }

    let p_de_y = |y: f64| -> f64 { 10_f64.powf(lmin + (y0 + h - y) / h * (lmax - lmin)) };
    let y_solido = y0 + h * 0.3;
    let x_fusion_solido = x_fusion(p_de_y(y_solido)).clamp(x0, x0 + w);
    let x_solido = (x0 + 30.0).max((x0 + x_fusion_solido) / 2.0);
    let x_liq_izq = x_fusion(pc).clamp(x0, x0 + w);
    let mut regiones = vec![
        ("Sólido", x_solido, y_solido),
        ("Líquido", (x_liq_izq + px(tc)) / 2.0 + 14.0, y0 + h * 0.2),
        ("Gas", px(tt + (tc - tt) * 0.7), y0 + h * 0.85),
    ];
    if booleano(b, "supercritical", true) {
        regiones.push(("Fluido supercrítico", px(tc) + 6.0, py(pc) - 12.0));
    }
    let blank_reg = booleano(b, "blankRegions", false);
    for (nombre, x, y) in regiones {
        if !(x.is_finite() && y.is_finite()) {
            continue;
        }
        if blank_reg {
            caja_vacia(c, x, y - 4.0, 64.0, 16.0);
        } else {
            let (size, ancla) = if nombre != "Fluido supercrítico" {
                (11.0, "middle")
            } else {
                (9.0, "start")
            };
            c.t(x, y, nombre, size, 700, "textSub", ancla, SANS);
        }
    }

    if let Some(pts) = opt_lista(b, "points", "phase_diagram.points")? {
        for (i, punto_val) in pts.iter().enumerate() {
            let err_punto =
                || ErrorDiagrama::new(format!("phase_diagram.points[{i}]: {{T, P, label}}"));
            let punto = punto_val.as_object().ok_or_else(err_punto)?;
            let t_val = punto.get("T").ok_or_else(err_punto)?;
            let p_val = punto.get("P").ok_or_else(err_punto)?;
            let t = num(t_val, "T").map_err(|_| err_punto())?;
            let p = num(p_val, "P").map_err(|_| err_punto())?;
            if p <= 0.0 {
                return Err(ErrorDiagrama::new(format!(
                    "phase_diagram.points[{i}]: P tiene que ser positivo"
                )));
            }
            let (x, y) = (px(t), py(p));
            if !x.is_finite() || !y.is_finite() || x.abs() > 1e5 || y.abs() > 1e5 {
                return Err(ErrorDiagrama::new(format!(
                    "phase_diagram.points[{i}]: punto ({t}, {p}) fuera de rango visible"
                )));
            }
            if x >= x0 - 2.0 && x <= x0 + w + 2.0 && y >= y0 - 2.0 && y <= y0 + h + 2.0 {
                c.add(format!(
                    r#"<circle cx="{x:.1}" cy="{y:.1}" r="4" fill="{}" stroke="{}" stroke-width="1.6"/>"#,
                    c.pal.fill_cell, c.pal.stroke_main
                ));
                let label = punto
                    .get("label")
                    .filter(|v| !v.is_null())
                    .map(valor_str)
                    .unwrap_or_else(|| (i + 1).to_string());
                c.t(
                    x + 7.0,
                    y - 6.0,
                    &label,
                    10.0,
                    700,
                    "textMain",
                    "start",
                    SANS,
                );
            }
        }
    }

    if !f.nombre.is_empty() {
        tq(
            c,
            x0 + w - 4.0,
            y0 + h - 8.0,
            &f.nombre,
            11.0,
            700,
            "textMain",
            "end",
            SANS,
            false,
        );
    }

    Ok((x0 + w + 130.0, y0 + h + 40.0))
}

pub(super) fn render_eutectico(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let err_falta = || {
        ErrorDiagrama::new(
            "phase_diagram: el eutéctico necesita meltingA, meltingB y eutectic: [x %, T]",
        )
    };
    let ta = num(b.get("meltingA").ok_or_else(err_falta)?, "meltingA").map_err(|_| err_falta())?;
    let tb = num(b.get("meltingB").ok_or_else(err_falta)?, "meltingB").map_err(|_| err_falta())?;
    let eut_val = b.get("eutectic").ok_or_else(err_falta)?;
    let (xe, te) = extraer_rango(eut_val, "eutectic").map_err(|_| err_falta())?;

    if !(0.0 < xe && xe < 100.0 && te < ta.min(tb)) {
        return Err(ErrorDiagrama::new(
            "phase_diagram: el eutéctico está entre 0 y 100 % y por debajo de los dos puntos de fusión",
        ));
    }

    let (a, z) = match opt_lista(b, "components", "phase_diagram.components")? {
        Some(arr) if !arr.is_empty() => {
            if arr.len() != 2 {
                return Err(ErrorDiagrama::new(
                    "phase_diagram.components: tiene que tener exactamente 2 componentes [A, B]",
                ));
            }
            (valor_str(&arr[0]), valor_str(&arr[1]))
        }
        _ => ("A".to_string(), "B".to_string()),
    };

    let t_max_ab = ta.max(tb);
    let t_lo = te - (t_max_ab - te) * 0.35;
    let t_hi = t_max_ab + (t_max_ab - te) * 0.12;
    if !(t_lo < t_hi && rango_ejes_valido(t_lo, t_hi)) {
        return Err(ErrorDiagrama::new(
            "phase_diagram: rango de temperatura eutéctica no finito",
        ));
    }

    let top = encabezado_q(c, b);
    let (x0, y0, w, h) = (64.0, top + 16.0, 420.0, 260.0);
    let y_label = opt_texto(b, "yLabel").unwrap_or_else(|| "T (°C)".to_string());
    let ejes = Ejes::dibujar(
        c,
        EjesConfig {
            x0,
            y0,
            w,
            h,
            xr: (0.0, 100.0),
            yr: (t_lo, t_hi),
            xlabel: &format!("% {z} (en masa)"),
            ylabel: &y_label,
            log: false,
            grilla: true,
            origen: false,
            ypaso: None,
        },
    );

    let liquidus = |x: f64| -> f64 {
        if x <= xe {
            let s = x / xe;
            ta + (te - ta) * (s * 0.65 + s * s * 0.35)
        } else {
            let s = (100.0 - x) / (100.0 - xe);
            tb + (te - tb) * (s * 0.65 + s * s * 0.35)
        }
    };

    let liq_pts: Vec<Punto> = (0..=200)
        .map(|i| {
            let x = i as f64 / 2.0;
            (x, liquidus(x))
        })
        .collect();
    curva_segura(c, &ejes, &liq_pts, 0, 2.0, "strokeMain");
    curva_segura(c, &ejes, &[(0.0, te), (100.0, te)], 0, 2.0, "strokeMain");
    curva_segura(c, &ejes, &[(0.0, t_lo), (0.0, ta)], 0, 2.0, "strokeMain");
    curva_segura(
        c,
        &ejes,
        &[(100.0, t_lo), (100.0, tb)],
        0,
        2.0,
        "strokeMain",
    );

    c.punto(ejes.px(xe), ejes.py(te), "strokeMain", 3.6);
    let blancos = booleano(b, "blankPoints", false);
    rotulo_q(
        c,
        ejes.px(xe) + 6.0,
        ejes.py(te) + 16.0,
        "E",
        Some(&format!(
            "{} %, {} °C",
            fmt_g(Some(xe), 3),
            fmt_g(Some(te), 3)
        )),
        blancos,
        "start",
        9.5,
    );

    let regiones = [
        (
            "L".to_string(),
            50.0,
            (t_hi + liquidus(50.0).max(te)) / 2.0 + (t_hi - te) * 0.12,
        ),
        (
            format!("L + {a}(s)"),
            xe * 0.38,
            (te + liquidus(xe * 0.5)) / 2.0,
        ),
        (
            format!("L + {z}(s)"),
            xe + (100.0 - xe) * 0.62,
            (te + liquidus(xe + (100.0 - xe) * 0.5)) / 2.0,
        ),
        (format!("{a}(s) + {z}(s)"), 50.0, (te + t_lo) / 2.0),
    ];
    let blank_reg = booleano(b, "blankRegions", false);
    for (nombre, x, t) in regiones {
        let (rx, ry) = (ejes.px(x), ejes.py(t));
        if !(rx.is_finite() && ry.is_finite()) {
            continue;
        }
        if blank_reg {
            caja_vacia(c, rx, ry - 4.0, 64.0, 16.0);
        } else {
            tq(
                c, rx, ry, &nombre, 10.5, 700, "textSub", "middle", SANS, false,
            );
        }
    }

    if let Some(x) = opt_num(b, "cooling", "phase_diagram.cooling")? {
        if !(0.0..=100.0).contains(&x) {
            return Err(ErrorDiagrama::new(
                "phase_diagram.cooling: la composición tiene que estar entre 0 y 100 %",
            ));
        }
        let tl = liquidus(x);
        let px_x = ejes.px(x);
        let py_tl = ejes.py(tl);
        let py_te = ejes.py(te);
        let py_thi = ejes.py(t_hi);
        let py_tlo = ejes.py(t_lo);
        if !(tl.is_finite()
            && px_x.is_finite()
            && py_tl.is_finite()
            && py_te.is_finite()
            && py_thi.is_finite()
            && py_tlo.is_finite()
            && (px_x + 5.0).is_finite()
            && (py_tl - 6.0).is_finite())
        {
            return Err(ErrorDiagrama::new(
                "phase_diagram: cooling produce una temperatura o coordenada no finita",
            ));
        }
        ejes.guia(c, x, t_hi, x, t_lo, "5 3", "strokeSub");
        c.punto(px_x, py_tl, "accentPrimary", 3.0);
        c.punto(px_x, py_te, "accentPrimary", 3.0);
        rotulo_q(
            c,
            px_x + 5.0,
            py_tl - 6.0,
            "T_liq",
            Some(&format!("{} °C", fmt_g(Some(tl), 3))),
            booleano(b, "blankCooling", false),
            "start",
            9.0,
        );
    }

    Ok((x0 + w + 10.0, y0 + h + 40.0))
}

// --- 5. Curva de calentamiento ---------------------------------------------------------------------------

pub(super) fn render_heating_curve(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let tramos = envolver_error("heating_curve", chem::calentamiento(b))?;
    let (Some(primero), Some(ultimo)) = (tramos.first(), tramos.last()) else {
        return Err(ErrorDiagrama::new("heating_curve: sin tramos para dibujar"));
    };
    let q_total = ultimo.q1;
    let (t_lo, t_hi) = (primero.t0, ultimo.t1);
    let t_span = t_hi - t_lo;
    if !(q_total > 0.0 && rango_ejes_valido(0.0, q_total * 1.04)) {
        return Err(ErrorDiagrama::new(
            "heating_curve: el calor total Q tiene que ser positivo y finito",
        ));
    }
    if !(t_span > 0.0 && t_span.is_finite()) {
        return Err(ErrorDiagrama::new(
            "heating_curve: rango de temperatura inválido o no finito",
        ));
    }
    let margen = t_span * 0.1;
    let (y_lo, y_hi) = (t_lo - margen, t_hi + margen);
    if !(y_lo < y_hi && rango_ejes_valido(y_lo, y_hi)) {
        return Err(ErrorDiagrama::new(
            "heating_curve: rango de temperatura fuera de rango finito",
        ));
    }

    let top = encabezado_q(c, b);
    let (x0, y0, w, h) = (60.0, top + 16.0, 470.0, 250.0);
    let ejes = Ejes::dibujar(
        c,
        EjesConfig {
            x0,
            y0,
            w,
            h,
            xr: (0.0, q_total * 1.04),
            yr: (y_lo, y_hi),
            xlabel: "Q (kJ)",
            ylabel: "T (°C)",
            log: false,
            grilla: true,
            origen: false,
            ypaso: None,
        },
    );

    let mut puntos = Vec::with_capacity(tramos.len() + 1);
    puntos.push((primero.q0, primero.t0));
    for t in &tramos {
        puntos.push((t.q1, t.t1));
    }
    for &(q, t) in &puntos {
        if !(ejes.px(q).is_finite() && ejes.py(t).is_finite()) {
            return Err(ErrorDiagrama::new(
                "heating_curve: coordenadas de tramos fuera de rango finito",
            ));
        }
    }
    curva_segura(c, &ejes, &puntos, 0, 2.2, "strokeMain");

    let blanco = booleano(b, "blankHeat", false);
    let blank_phases = booleano(b, "blankPhases", false);
    let show_heat = booleano(b, "showHeat", true);

    for t in &tramos {
        let xm = ejes.px(t.q0 + (t.q1 - t.q0) / 2.0);
        let ym = ejes.py(t.t0 + (t.t1 - t.t0) / 2.0);
        if !(xm.is_finite() && ym.is_finite()) {
            continue;
        }
        let cambio = t.t0 == t.t1;
        let dy = if cambio { -22.0 } else { 16.0 };
        let mut ancla = if cambio { "middle" } else { "start" };
        let mut x_txt = if cambio { xm } else { xm + 10.0 };
        if !cambio && x_txt + 70.0 > x0 + w {
            ancla = "end";
            x_txt = xm - 8.0;
        }
        if cambio {
            x_txt = x_txt.clamp(x0 + 34.0, x0 + w - 34.0);
        }
        if blank_phases {
            let centro = match ancla {
                "start" => x_txt + 29.0,
                "end" => x_txt - 29.0,
                _ => x_txt,
            };
            caja_vacia(c, centro.max(x0 + 31.0), ym + dy - 4.0, 58.0, 13.0);
        } else {
            tq(
                c,
                x_txt,
                ym + dy,
                t.fase,
                9.5,
                700,
                "textSub",
                ancla,
                SANS,
                true,
            );
        }
        if show_heat {
            let y_q = ym + dy + 12.0;
            if blanco {
                let inicio = match ancla {
                    "start" => x_txt,
                    "end" => x_txt - 44.0,
                    _ => x_txt - 22.0,
                };
                let ix = inicio.max(x0 + 4.0);
                c.vacio(ix, ix + 44.0, y_q + 2.0);
            } else {
                tq(
                    c,
                    x_txt,
                    y_q,
                    &format!("{} kJ", fmt_g(Some(t.q()), 3)),
                    9.0,
                    400,
                    "textSub",
                    ancla,
                    SANS,
                    true,
                );
            }
        }
    }

    let sub_clave = opt_texto(b, "substance")
        .unwrap_or_else(|| "water".to_string())
        .to_lowercase();
    let base = chem::sustancia_calentamiento(&sub_clave);
    for (nombre, clave, base_val) in [
        ("Tf", "melting", base.map(|d| d.melting)),
        ("Teb", "boiling", base.map(|d| d.boiling)),
    ] {
        let val_opt = opt_num(b, clave, &format!("heating_curve.{clave}"))?.or(base_val);
        if let Some(tv) = val_opt {
            if t_lo <= tv && tv <= t_hi {
                let py_tv = ejes.py(tv);
                if py_tv.is_finite()
                    && ejes.px(0.0).is_finite()
                    && ejes.px(q_total * 1.04).is_finite()
                {
                    ejes.guia(c, 0.0, tv, q_total * 1.04, tv, "2 4", "strokeSub");
                    let arriba = clave == "melting";
                    c.t(
                        if arriba { x0 + w - 4.0 } else { x0 + 4.0 },
                        py_tv + if arriba { -3.0 } else { 11.0 },
                        &format!("{nombre} = {} °C", fmt_g(Some(tv), 3)),
                        8.5,
                        400,
                        "textSub",
                        if arriba { "end" } else { "start" },
                        SANS,
                    );
                }
            }
        }
    }

    if booleano(b, "showTotal", true) {
        rotulo_q(
            c,
            x0 + w - 150.0,
            y0 + h - 12.0,
            "Q total",
            Some(&format!("{} kJ", fmt_g(Some(q_total), 4))),
            blanco,
            "start",
            10.0,
        );
    }

    Ok((x0 + w + 10.0, y0 + h + 40.0))
}
