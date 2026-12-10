use super::*;

// --- 1. Titulación ---------------------------------------------------------------------------------------

pub(super) fn render_titration(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let titulante = match b.get("titrant") {
        None | Some(Value::Null) => None,
        Some(Value::Object(m)) => Some(m),
        Some(_) => return Err(ErrorDiagrama::new("titration: 'titrant' es {conc, name}")),
    };
    let def_conc = json!(0.1);
    let conc_tit = titulante
        .and_then(|m| m.get("conc"))
        .filter(|v| !v.is_null())
        .unwrap_or(&def_conc);
    let t = envolver_error(
        "titration",
        chem::titulacion(b.get("analyte"), conc_tit, b.get("vMax"), 400),
    )?;
    if !rango_ejes_valido(0.0, t.vmax) || t.vmax <= 0.0 {
        return Err(ErrorDiagrama::new(
            "titration: el volumen máximo vMax tiene que ser positivo y finito",
        ));
    }

    let nombre = titulante
        .and_then(|m| m.get("name"))
        .filter(|v| !v.is_null())
        .map(valor_str)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            if t.analito.es_acido() {
                "NaOH".to_string()
            } else {
                "HCl".to_string()
            }
        });

    let top = encabezado_q(c, b);
    let (x0, y0, w, h) = (58.0, top + 16.0, 460.0, 260.0);
    let ejes = Ejes::dibujar(
        c,
        EjesConfig {
            x0,
            y0,
            w,
            h,
            xr: (0.0, t.vmax),
            yr: (0.0, 14.0),
            xlabel: "",
            ylabel: "pH",
            log: false,
            grilla: true,
            origen: false,
            ypaso: Some(2.0),
        },
    );
    tq(
        c,
        x0 + w / 2.0,
        y0 + h + 30.0,
        &format!("V {nombre} (mL)"),
        10.0,
        600,
        "textMain",
        "middle",
        SANS,
        false,
    );

    if let Some(ind_val) = b.get("indicator").filter(|v| !v.is_null()) {
        let ind = ind_val.as_object().ok_or_else(|| {
            ErrorDiagrama::new("titration.indicator: tiene que ser un diccionario")
        })?;
        if let Some(rango_val) = ind.get("range").filter(|v| !v.is_null()) {
            let (raw_a, raw_z) = extraer_rango(rango_val, "titration.indicator.range")?;
            let (a, z) = if raw_a <= raw_z {
                (raw_a, raw_z)
            } else {
                (raw_z, raw_a)
            };
            if z >= 0.0 && a <= 14.0 {
                let a_vis = a.clamp(0.0, 14.0);
                let z_vis = z.clamp(0.0, 14.0);
                let y_top = ejes.py(z_vis).clamp(y0, y0 + h);
                let y_bot = ejes.py(a_vis).clamp(y0, y0 + h);
                if !(y_top.is_finite()
                    && y_bot.is_finite()
                    && (y_bot - y_top).is_finite()
                    && (y_top - 3.0).is_finite())
                {
                    return Err(ErrorDiagrama::new(
                        "titration.indicator.range: rango fuera de límites finitos",
                    ));
                }
                let height = (y_bot - y_top).max(0.0);
                c.add(format!(
                    r#"<rect x="{x0:.1}" y="{y_top:.1}" width="{w:.1}" height="{height:.1}" fill="{}" opacity="0.7"/>"#,
                    c.pal.fill_highlight
                ));
                let ind_nombre = ind
                    .get("name")
                    .filter(|v| !v.is_null())
                    .map(valor_str)
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "indicador".to_string());
                let fmt_ph = |v: f64| {
                    if v.abs() < 1e4 {
                        coma(v, 1)
                    } else {
                        fmt_g(Some(v), 3)
                    }
                };
                c.t(
                    x0 + w - 4.0,
                    y_top - 3.0,
                    &format!("{ind_nombre} ({}–{})", fmt_ph(a), fmt_ph(z)),
                    9.0,
                    400,
                    "textSub",
                    "end",
                    SANS,
                );
            }
        }
    }

    let curva: Vec<Punto> = t
        .volumenes
        .iter()
        .copied()
        .zip(t.phs.iter().copied())
        .collect();
    curva_segura(c, &ejes, &curva, 0, 2.0, "strokeMain");

    if let Some(datos) = opt_lista(b, "data", "titration.data")? {
        for (i, item) in datos.iter().enumerate() {
            let (v, ph) = extraer_rango(item, &format!("titration.data[{i}]"))?;
            let cx = ejes.px(v);
            let cy = ejes.py(ph);
            if cx.is_finite()
                && cy.is_finite()
                && cx >= x0 - 2.0
                && cx <= x0 + w + 2.0
                && cy >= y0 - 2.0
                && cy <= y0 + h + 2.0
            {
                c.add(format!(
                    r#"<circle cx="{cx:.1}" cy="{cy:.1}" r="2.6" fill="none" stroke="{}" stroke-width="1.2"/>"#,
                    c.pal.stroke_sub
                ));
            }
        }
    }

    let pedidas = leer_anotaciones(b, "titration.annotations", &["equivalence", "half"])?;
    let blanco = booleano(b, "blankAnnotations", false);
    let varias = t.equivalencias.len() > 1;

    if pedidas.iter().any(|s| s == "equivalence") {
        for (idx, &(v, ph)) in t.equivalencias.iter().enumerate() {
            let k = idx + 1;
            let (px_v, py_ph, py_0) = (ejes.px(v), ejes.py(ph), ejes.py(0.0));
            let x_txt = px_v + 8.0;
            let arriba = t.analito.es_acido();
            let y_txt = py_ph + if arriba { 14.0 } else { -8.0 };
            if !(px_v.is_finite()
                && py_ph.is_finite()
                && py_0.is_finite()
                && x_txt.is_finite()
                && y_txt.is_finite()
                && (y_txt + 13.0).is_finite())
            {
                continue;
            }
            ejes.guia(c, v, 0.0, v, ph, "4 3", "strokeSub");
            ejes.guia(c, 0.0, ph, v, ph, "4 3", "strokeSub");
            c.punto(px_v, py_ph, "accentPrimary", 3.4);
            let sufijo = if varias {
                format!("_{k}")
            } else {
                String::new()
            };
            tq(
                c,
                x_txt,
                y_txt,
                &format!("V_eq{sufijo} = {} mL", fmt_g(Some(v), 3)),
                9.5,
                700,
                "textMain",
                "start",
                SANS,
                true,
            );
            rotulo_q(
                c,
                x_txt,
                y_txt + 13.0,
                "pH",
                Some(&coma(ph, 2)),
                blanco,
                "start",
                9.5,
            );
        }
    }

    if pedidas.iter().any(|s| s == "half") {
        for (idx, &(v, ph, pka)) in t.semi.iter().enumerate() {
            let k = idx + 1;
            let (px_v, py_ph, py_0) = (ejes.px(v), ejes.py(ph), ejes.py(0.0));
            if !(px_v.is_finite() && py_ph.is_finite() && py_0.is_finite()) {
                continue;
            }
            ejes.guia(c, v, 0.0, v, ph, "2 3", "strokeSub");
            c.add(format!(
                r#"<circle cx="{px_v:.1}" cy="{py_ph:.1}" r="3.2" fill="{}" stroke="{}" stroke-width="1.4"/>"#,
                c.pal.fill_cell,
                c.pal.stroke_main
            ));
            let sufijo = if t.semi.len() > 1 {
                format!("_{k}")
            } else {
                String::new()
            };
            let texto = if blanco {
                format!("pK_a{sufijo} =")
            } else {
                format!("pH = pK_a{sufijo} = {}", coma(pka, 2))
            };
            let ancho = ancho_formula(&texto, 9.5) + if blanco { 44.0 } else { 0.0 };
            let y_txt = if t.analito.es_acido() {
                py_ph - 8.0
            } else {
                py_ph + 16.0
            };
            let (x_txt, ancla) = if px_v - 6.0 - ancho >= x0 + 4.0 {
                (px_v - 6.0 - if blanco { 44.0 } else { 0.0 }, "end")
            } else {
                (px_v + 8.0, "start")
            };
            if !(x_txt.is_finite() && y_txt.is_finite()) {
                continue;
            }
            tq(
                c, x_txt, y_txt, &texto, 9.5, 700, "textMain", ancla, SANS, true,
            );
            if blanco {
                let inicio = if ancla == "end" {
                    x_txt + 3.0
                } else {
                    x_txt + ancho_formula(&texto, 9.5) + 3.0
                };
                c.vacio(inicio, inicio + 38.0, y_txt + 2.0);
            }
        }
    }

    if pedidas.iter().any(|s| s == "initial") {
        let valor = if blanco {
            None
        } else {
            Some(coma(t.ph_inicial(), 2))
        };
        rotulo_q(
            c,
            x0 + 8.0,
            y0 + 16.0,
            "pH inicial",
            valor.as_deref(),
            blanco,
            "start",
            9.5,
        );
    }

    Ok((x0 + w + 10.0, y0 + h + 40.0))
}

// --- 2. Especiación --------------------------------------------------------------------------------------

pub(super) fn especies_por_defecto(n: usize) -> Vec<String> {
    let mut salida = Vec::with_capacity(n + 1);
    for j in 0..=n {
        let protones = n - j;
        let h = match protones {
            0 => String::new(),
            1 => "H".to_string(),
            p => format!("H{p}"),
        };
        let carga = if j == 0 {
            String::new()
        } else if j == 1 {
            "^-".to_string()
        } else {
            format!("^{j}-")
        };
        salida.push(format!("{h}A{carga}"));
    }
    salida
}

pub(super) fn render_speciation(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let pka_vals = chem::lista(b.get("pKa"));
    if pka_vals.is_empty() {
        return Err(ErrorDiagrama::new(
            "speciation: falta pKa (uno o una lista)",
        ));
    }
    if pka_vals.len() > MAX_PKA {
        return Err(ErrorDiagrama::new(format!(
            "speciation: como máximo se admiten {MAX_PKA} valores de pKa"
        )));
    }
    let mut pkas = Vec::with_capacity(pka_vals.len());
    for (i, v) in pka_vals.into_iter().enumerate() {
        let pka = num(v, &format!("speciation.pKa[{i}]"))?;
        if !(-10.0..=24.0).contains(&pka) {
            return Err(ErrorDiagrama::new(format!(
                "speciation.pKa[{i}]: pKa ({pka}) fuera de rango [-10, 24]"
            )));
        }
        pkas.push(pka);
    }
    pkas.sort_by(|a, b| a.total_cmp(b));

    let especies: Vec<String> = match opt_lista(b, "species", "speciation.species")? {
        Some(arr) if !arr.is_empty() => arr.iter().map(valor_str).collect(),
        _ => especies_por_defecto(pkas.len()),
    };
    if especies.len() != pkas.len() + 1 {
        return Err(ErrorDiagrama::new(format!(
            "speciation: con {} pKa hay {} especies (species tiene {})",
            pkas.len(),
            pkas.len() + 1,
            especies.len()
        )));
    }

    let top = encabezado_q(c, b);
    let (x0, y0, w, h) = (58.0, top + 20.0, 460.0, 230.0);
    let ejes = Ejes::dibujar(
        c,
        EjesConfig {
            x0,
            y0,
            w,
            h,
            xr: (0.0, 14.0),
            yr: (0.0, 1.0),
            xlabel: "pH",
            ylabel: "fracción α",
            log: false,
            grilla: true,
            origen: false,
            ypaso: Some(0.2),
        },
    );

    let kas: Vec<f64> = pkas.iter().map(|&p| 10_f64.powf(-p)).collect();
    let mut curvas: Vec<Vec<Punto>> = vec![Vec::with_capacity(561); especies.len()];
    for i in 0..=560 {
        let ph = 14.0 * i as f64 / 560.0;
        for (j, alfa) in chem::fracciones(10_f64.powf(-ph), &kas)
            .into_iter()
            .enumerate()
        {
            curvas[j].push((ph, alfa));
        }
    }

    let blanco_especies = booleano(b, "blankSpecies", false);
    for (j, curva) in curvas.iter().enumerate() {
        curva_segura(c, &ejes, curva, j, 1.8, "strokeMain");
        // Desempate estricto con `>`: primer máximo, igual que `max()` de Python.
        let mut ph_max = curva[0].0;
        let mut a_max = curva[0].1;
        for &(ph, a) in &curva[1..] {
            if a > a_max {
                ph_max = ph;
                a_max = a;
            }
        }
        let mut x = ejes.px(ph_max);
        let y = ejes.py(a_max) - 6.0;
        if !(x.is_finite() && y.is_finite()) {
            continue;
        }
        if j == 0 {
            x = x.max(x0 + 26.0);
        }
        if j == curvas.len() - 1 {
            x = x.min(x0 + w - 26.0);
        }
        if blanco_especies {
            caja_vacia(c, x, y - 4.0, 40.0, 14.0);
        } else {
            tq(
                c,
                x,
                y,
                &especies[j],
                10.5,
                700,
                "textMain",
                "middle",
                SANS,
                false,
            );
        }
    }

    let blanco = booleano(b, "blankPKa", false);
    for (idx, &pka) in pkas.iter().enumerate() {
        let k = idx + 1;
        let x_pka = ejes.px(pka);
        let y_mid = ejes.py(0.5);
        let y_bot = ejes.py(0.0);
        if !(x_pka.is_finite()
            && y_mid.is_finite()
            && y_bot.is_finite()
            && (x_pka + 3.0).is_finite())
        {
            return Err(ErrorDiagrama::new(
                "speciation: pKa fuera de rango finito del gráfico",
            ));
        }
        ejes.guia(c, pka, 0.0, pka, 0.5, "2 3", "strokeSub");
        c.punto(x_pka, y_mid, "accentPrimary", 2.6);
        let sufijo = if pkas.len() > 1 {
            format!("_{k}")
        } else {
            String::new()
        };
        let y = y0 + h - 8.0 - if k % 2 == 0 { 12.0 } else { 0.0 };
        rotulo_q(
            c,
            x_pka + 3.0,
            y,
            &format!("pK_a{sufijo}"),
            Some(&coma(pka, 2)),
            blanco,
            "start",
            9.0,
        );
    }

    Ok((x0 + w + 10.0, y0 + h + 40.0))
}

// --- 3. Cinética -----------------------------------------------------------------------------------------

pub(super) fn chem_pos_o_def(
    b: &Bloque,
    clave: &str,
    donde: &str,
    defecto: f64,
) -> Result<f64, ErrorDiagrama> {
    let def_val = json!(defecto);
    let val = b.get(clave).filter(|v| !v.is_null()).unwrap_or(&def_val);
    envolver_error("kinetics", chem::num(val, donde, true, None))
}

pub(super) fn leer_t_end(b: &Bloque, defecto: f64) -> Result<f64, ErrorDiagrama> {
    let t_fin = match opt_num(b, "tEnd", "kinetics.tEnd")? {
        Some(v) => {
            if v <= 0.0 {
                return Err(ErrorDiagrama::new("kinetics.tEnd: tiene que ser positivo"));
            }
            v
        }
        None => defecto,
    };
    if !t_fin.is_finite() || t_fin <= 0.0 {
        return Err(ErrorDiagrama::new(
            "kinetics: tEnd resultante tiene que ser positivo y finito",
        ));
    }
    Ok(t_fin)
}

pub(super) fn render_kinetics(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let top = encabezado_q(c, b);
    let (x0, y0, w, h) = (64.0, top + 16.0, 450.0, 240.0);
    let modelo = opt_texto(b, "model").unwrap_or_else(|| "simple".to_string());
    let grafico = opt_texto(b, "plot").unwrap_or_else(|| "concentration".to_string());
    let blanco = booleano(b, "blankAnnotations", false);
    let pedidas = leer_anotaciones(b, "kinetics.annotations", &[])?;

    if grafico == "arrhenius" {
        return render_kinetics_arrhenius(c, b, x0, y0, w, h, blanco);
    }
    match modelo.as_str() {
        "consecutive" => render_kinetics_consecutive(c, b, x0, y0, w, h, blanco),
        "reversible" => render_kinetics_reversible(c, b, x0, y0, w, h, blanco),
        "simple" => render_kinetics_simple(c, b, x0, y0, w, h, &grafico, blanco, &pedidas),
        otro => Err(ErrorDiagrama::new(format!(
            "kinetics: model '{otro}' (vale simple, consecutive o reversible)"
        ))),
    }
}

fn render_kinetics_arrhenius(
    c: &mut Lienzo,
    b: &Bloque,
    x0: f64,
    y0: f64,
    w: f64,
    h: f64,
    blanco: bool,
) -> Result<Punto, ErrorDiagrama> {
    let ea = chem_pos_o_def(b, "Ea", "Ea (kJ/mol)", 50.0)? * 1000.0;
    let a = chem_pos_o_def(b, "A", "A", 1e10)?;
    if !ea.is_finite() || !a.ln().is_finite() {
        return Err(ErrorDiagrama::new(
            "kinetics: parámetros Ea o A fuera de rango finito",
        ));
    }
    let (t1, t2) = match b.get("T").filter(|v| !v.is_null()) {
        Some(v) => extraer_rango(v, "kinetics.T")?,
        None => (280.0, 380.0),
    };
    if !(t1 > 0.0 && t2 > 0.0 && t1 != t2) {
        return Err(ErrorDiagrama::new(
            "kinetics: T requiere dos temperaturas positivas distintas [T1, T2]",
        ));
    }
    let mut xs = Vec::with_capacity(101);
    let mut ys = Vec::with_capacity(101);
    for i in 0..=100 {
        let t_val = t1 + (t2 - t1) * (i as f64 / 100.0);
        let x = 1000.0 / t_val;
        let y = a.ln() - ea / (chem::R * t_val);
        if !x.is_finite() || !y.is_finite() {
            return Err(ErrorDiagrama::new(
                "kinetics: valores de Arrhenius fuera de rango finito",
            ));
        }
        xs.push(x);
        ys.push(y);
    }
    let min_x = xs.iter().copied().fold(f64::INFINITY, f64::min);
    let max_x = xs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let min_y = ys.iter().copied().fold(f64::INFINITY, f64::min);
    let max_y = ys.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let (y_lo, y_hi) = (min_y - 0.5, max_y + 0.5);
    if !(min_x < max_x
        && y_lo < y_hi
        && rango_ejes_valido(min_x, max_x)
        && rango_ejes_valido(y_lo, y_hi))
    {
        return Err(ErrorDiagrama::new(
            "kinetics: rango degenerado en gráfico de Arrhenius",
        ));
    }
    let ejes = Ejes::dibujar(
        c,
        EjesConfig {
            x0,
            y0,
            w,
            h,
            xr: (min_x, max_x),
            yr: (y_lo, y_hi),
            xlabel: "1000/T (K⁻¹)",
            ylabel: "ln k",
            log: false,
            grilla: true,
            origen: false,
            ypaso: None,
        },
    );
    let pts: Vec<Punto> = xs.into_iter().zip(ys).collect();
    for &(x, y) in &pts {
        if !(ejes.px(x).is_finite() && ejes.py(y).is_finite()) {
            return Err(ErrorDiagrama::new(
                "kinetics: coordenadas de Arrhenius fuera de rango finito",
            ));
        }
    }
    curva_segura(c, &ejes, &pts, 0, 2.0, "strokeMain");
    let pendiente = -ea / chem::R;
    if !pendiente.is_finite() {
        return Err(ErrorDiagrama::new(
            "kinetics: pendiente de Arrhenius no finita",
        ));
    }
    let y = y0 + 18.0;
    let val_txt = format!("{pendiente:.0} K").replace('-', "−");
    rotulo_q(
        c,
        x0 + w - 200.0,
        y,
        "pendiente = −Ea/R",
        Some(&val_txt),
        blanco,
        "start",
        10.0,
    );
    c.t(
        x0 + w - 200.0,
        y + 15.0,
        "(el eje x es 1000/T: la recta baja Ea/R por cada 1000)",
        8.5,
        400,
        "textSub",
        "start",
        SANS,
    );
    Ok((x0 + w + 10.0, y0 + h + 40.0))
}

fn render_kinetics_consecutive(
    c: &mut Lienzo,
    b: &Bloque,
    x0: f64,
    y0: f64,
    w: f64,
    h: f64,
    blanco: bool,
) -> Result<Punto, ErrorDiagrama> {
    let k1 = chem_pos_o_def(b, "k1", "k1", 1.0)?;
    let k2 = chem_pos_o_def(b, "k2", "k2", 0.5)?;
    let a0 = chem_pos_o_def(b, "A0", "A0", 1.0)?;
    let t_fin = leer_t_end(b, 5.0 / k1.min(k2))?;
    let y_top = a0 * 1.08;
    if !rango_ejes_valido(0.0, t_fin) || !rango_ejes_valido(0.0, y_top) || y_top <= 0.0 {
        return Err(ErrorDiagrama::new(
            "kinetics: parámetros fuera de rango finito",
        ));
    }
    let ts: Vec<f64> = (0..=300).map(|i| t_fin * (i as f64 / 300.0)).collect();
    let valores: Vec<(f64, f64, f64)> = ts
        .iter()
        .map(|&t| chem::consecutiva(k1, k2, a0, t))
        .collect();
    let xlabel = opt_texto(b, "xLabel").unwrap_or_else(|| "t (s)".to_string());
    let ylabel = opt_texto(b, "yLabel").unwrap_or_else(|| "concentración (M)".to_string());
    let ejes = Ejes::dibujar(
        c,
        EjesConfig {
            x0,
            y0,
            w,
            h,
            xr: (0.0, t_fin),
            yr: (0.0, y_top),
            xlabel: &xlabel,
            ylabel: &ylabel,
            log: false,
            grilla: true,
            origen: false,
            ypaso: None,
        },
    );
    let nombres: Vec<String> = match opt_lista(b, "species", "kinetics.species")? {
        Some(arr) if !arr.is_empty() => arr.iter().map(valor_str).collect(),
        _ => vec!["A".to_string(), "B".to_string(), "C".to_string()],
    };
    for j in 0..3 {
        let pts: Vec<Punto> = ts
            .iter()
            .copied()
            .zip(valores.iter().map(|v| match j {
                0 => v.0,
                1 => v.1,
                _ => v.2,
            }))
            .collect();
        curva_segura(c, &ejes, &pts, j, 1.8, "strokeMain");
    }
    let etiquetas: Vec<String> = nombres.iter().map(|n| format!("[{n}]")).collect();
    leyenda_q(c, x0 + w - 70.0, y0 + 14.0, &etiquetas);
    let tmax = chem::t_maximo_intermediario(k1, k2);
    if tmax.is_finite() && tmax <= t_fin {
        let bmax = chem::consecutiva(k1, k2, a0, tmax).1;
        let (px_t, py_b, py_0) = (ejes.px(tmax), ejes.py(bmax), ejes.py(0.0));
        if bmax.is_finite()
            && px_t.is_finite()
            && py_b.is_finite()
            && py_0.is_finite()
            && (px_t + 6.0).is_finite()
            && (py_b - 8.0).is_finite()
        {
            ejes.guia(c, tmax, 0.0, tmax, bmax, "4 3", "strokeSub");
            c.punto(px_t, py_b, "accentPrimary", 3.0);
            rotulo_q(
                c,
                px_t + 6.0,
                py_b - 8.0,
                "t máx",
                Some(&fmt_g(Some(tmax), 3)),
                blanco,
                "start",
                9.5,
            );
        }
    }
    Ok((x0 + w + 10.0, y0 + h + 40.0))
}

fn render_kinetics_reversible(
    c: &mut Lienzo,
    b: &Bloque,
    x0: f64,
    y0: f64,
    w: f64,
    h: f64,
    blanco: bool,
) -> Result<Punto, ErrorDiagrama> {
    let kf = chem_pos_o_def(b, "kf", "kf", 1.0)?;
    let kb = chem_pos_o_def(b, "kb", "kb", 0.5)?;
    let a0 = chem_pos_o_def(b, "A0", "A0", 1.0)?;
    let k_eq = kf / kb;
    if !(kf + kb).is_finite() || !k_eq.is_finite() {
        return Err(ErrorDiagrama::new(
            "kinetics: constantes kf/kb fuera de rango finito",
        ));
    }
    let t_fin = leer_t_end(b, 5.0 / (kf + kb))?;
    let y_top = a0 * 1.08;
    if !rango_ejes_valido(0.0, t_fin) || !rango_ejes_valido(0.0, y_top) || y_top <= 0.0 {
        return Err(ErrorDiagrama::new(
            "kinetics: parámetros fuera de rango finito",
        ));
    }
    let ts: Vec<f64> = (0..=300).map(|i| t_fin * (i as f64 / 300.0)).collect();
    let valores: Vec<(f64, f64)> = ts
        .iter()
        .map(|&t| chem::reversible(kf, kb, a0, t))
        .collect();
    let xlabel = opt_texto(b, "xLabel").unwrap_or_else(|| "t (s)".to_string());
    let ylabel = opt_texto(b, "yLabel").unwrap_or_else(|| "concentración (M)".to_string());
    let ejes = Ejes::dibujar(
        c,
        EjesConfig {
            x0,
            y0,
            w,
            h,
            xr: (0.0, t_fin),
            yr: (0.0, y_top),
            xlabel: &xlabel,
            ylabel: &ylabel,
            log: false,
            grilla: true,
            origen: false,
            ypaso: None,
        },
    );
    let nombres: Vec<String> = match opt_lista(b, "species", "kinetics.species")? {
        Some(arr) if !arr.is_empty() => arr.iter().map(valor_str).collect(),
        _ => vec!["A".to_string(), "B".to_string()],
    };
    for j in 0..2 {
        let pts: Vec<Punto> = ts
            .iter()
            .copied()
            .zip(valores.iter().map(|v| if j == 0 { v.0 } else { v.1 }))
            .collect();
        curva_segura(c, &ejes, &pts, j, 1.8, "strokeMain");
    }
    let etiquetas: Vec<String> = nombres.iter().map(|n| format!("[{n}]")).collect();
    leyenda_q(c, x0 + w - 70.0, y0 + 14.0, &etiquetas);
    let k_eq = kf / kb;
    rotulo_q(
        c,
        x0 + w - 150.0,
        y0 + h - 14.0,
        "K = kf/kb",
        Some(&fmt_g(Some(k_eq), 3)),
        blanco,
        "start",
        10.0,
    );
    Ok((x0 + w + 10.0, y0 + h + 40.0))
}

#[allow(clippy::too_many_arguments)]
fn render_kinetics_simple(
    c: &mut Lienzo,
    b: &Bloque,
    x0: f64,
    y0: f64,
    w: f64,
    h: f64,
    grafico: &str,
    blanco: bool,
    pedidas: &[String],
) -> Result<Punto, ErrorDiagrama> {
    let raiz_curva;
    let curvas_refs: Vec<&Bloque> = match opt_lista(b, "curves", "kinetics.curves")? {
        Some(arr) if !arr.is_empty() => {
            let mut v = Vec::with_capacity(arr.len());
            for (i, item) in arr.iter().enumerate() {
                v.push(item.as_object().ok_or_else(|| {
                    ErrorDiagrama::new(format!("kinetics.curves[{i}]: un diccionario"))
                })?);
            }
            v
        }
        _ => {
            let mut m = Bloque::new();
            if let Some(v) = b.get("order") {
                m.insert("order".to_string(), v.clone());
            }
            if let Some(v) = b.get("k") {
                m.insert("k".to_string(), v.clone());
            }
            if let Some(v) = b.get("A0") {
                m.insert("A0".to_string(), v.clone());
            }
            raiz_curva = m;
            vec![&raiz_curva]
        }
    };

    let mut datos: Vec<(i32, f64, f64, String)> = Vec::with_capacity(curvas_refs.len());
    for (i, cv) in curvas_refs.iter().enumerate() {
        let orden_i64 = match cv.get("order").filter(|v| !v.is_null()) {
            Some(v) => entero(v, &format!("kinetics.curves[{i}].order"))?,
            None => 1,
        };
        if !(0..=2).contains(&orden_i64) {
            return Err(ErrorDiagrama::new(format!(
                "kinetics: orden {orden_i64} (vale 0, 1 o 2)"
            )));
        }
        let orden = orden_i64 as i32;
        let k = chem_pos_o_def(cv, "k", &format!("curves[{i}].k"), 0.1)?;
        let a0 = chem_pos_o_def(cv, "A0", &format!("curves[{i}].A0"), 1.0)?;
        let label = opt_texto(cv, "label").unwrap_or_else(|| format!("orden {orden}"));
        datos.push((orden, k, a0, label));
    }

    let mut def_t_fin = 0.0_f64;
    for &(orden, k, a0, _) in &datos {
        let cand = if orden != 0 {
            4.0 * envolver_error("kinetics", chem::vida_media(orden, k, a0))?
        } else {
            a0 / k * 1.1
        };
        if cand > def_t_fin {
            def_t_fin = cand;
        }
    }
    let t_fin = leer_t_end(b, def_t_fin)?;
    if !rango_ejes_valido(0.0, t_fin) {
        return Err(ErrorDiagrama::new(
            "kinetics: tEnd resultante fuera de rango finito",
        ));
    }
    let mut ts: Vec<f64> = (0..=300).map(|i| t_fin * (i as f64 / 300.0)).collect();

    if grafico == "linear" {
        if datos.len() != 1 {
            return Err(ErrorDiagrama::new(
                "kinetics: la linealización es de una sola curva",
            ));
        }
        let (orden, k, a0, _) = datos[0];
        let nombre_y = match orden {
            0 => "[A] (M)",
            1 => "ln [A]",
            _ => "1/[A] (M⁻¹)",
        };
        if orden == 0 {
            ts.retain(|&t| t <= a0 / k);
        }
        let mut ys = Vec::with_capacity(ts.len());
        for &t in &ts {
            let v = envolver_error("kinetics", chem::concentracion(orden, k, a0, t))?;
            let y = match orden {
                0 => v,
                1 => {
                    if v > 0.0 {
                        v.ln()
                    } else {
                        f64::NAN
                    }
                }
                _ => {
                    if v > 0.0 {
                        1.0 / v
                    } else {
                        f64::NAN
                    }
                }
            };
            ys.push(y);
        }
        let validos: Vec<f64> = ys.iter().copied().filter(|y| y.is_finite()).collect();
        if validos.is_empty() {
            return Err(ErrorDiagrama::new(
                "kinetics: la linealización no tiene puntos finitos",
            ));
        }
        let lo = validos.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = validos.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let span = hi - lo;
        if !span.is_finite() {
            return Err(ErrorDiagrama::new(
                "kinetics: rango degenerado en linealización",
            ));
        }
        let margen = if span.abs() == 0.0 { 1.0 } else { span * 0.1 };
        let (y_lo, y_hi) = (lo - margen, hi + margen);
        if !(y_lo < y_hi && rango_ejes_valido(y_lo, y_hi)) {
            return Err(ErrorDiagrama::new(
                "kinetics: rango degenerado en linealización",
            ));
        }
        let xlabel = opt_texto(b, "xLabel").unwrap_or_else(|| "t (s)".to_string());
        let ejes = Ejes::dibujar(
            c,
            EjesConfig {
                x0,
                y0,
                w,
                h,
                xr: (0.0, t_fin),
                yr: (y_lo, y_hi),
                xlabel: &xlabel,
                ylabel: nombre_y,
                log: false,
                grilla: true,
                origen: false,
                ypaso: None,
            },
        );
        let pts: Vec<Punto> = ts.into_iter().zip(ys).collect();
        curva_segura(c, &ejes, &pts, 0, 2.0, "strokeMain");
        let pendiente = if orden == 2 { k } else { -k };
        rotulo_q(
            c,
            x0 + w - 170.0,
            y0 + 18.0,
            "pendiente",
            Some(&fmt_g(Some(pendiente), 3)),
            blanco,
            "start",
            10.0,
        );
        c.t(
            x0 + w - 170.0,
            y0 + 33.0,
            if orden == 2 { "= +k" } else { "= −k" },
            9.0,
            400,
            "textSub",
            "start",
            SANS,
        );
        return Ok((x0 + w + 10.0, y0 + h + 40.0));
    }

    let a_max = datos.iter().map(|d| d.2).fold(0.0_f64, f64::max);
    let y_top = a_max * 1.08;
    if !rango_ejes_valido(0.0, y_top) || y_top <= 0.0 {
        return Err(ErrorDiagrama::new("kinetics: A0 fuera de rango finito"));
    }
    let xlabel = opt_texto(b, "xLabel").unwrap_or_else(|| "t (s)".to_string());
    let ylabel = opt_texto(b, "yLabel").unwrap_or_else(|| "[A] (M)".to_string());
    let ejes = Ejes::dibujar(
        c,
        EjesConfig {
            x0,
            y0,
            w,
            h,
            xr: (0.0, t_fin),
            yr: (0.0, y_top),
            xlabel: &xlabel,
            ylabel: &ylabel,
            log: false,
            grilla: true,
            origen: false,
            ypaso: None,
        },
    );
    for (j, &(orden, k, a0, _)) in datos.iter().enumerate() {
        let mut pts = Vec::with_capacity(ts.len());
        for &t in &ts {
            pts.push((
                t,
                envolver_error("kinetics", chem::concentracion(orden, k, a0, t))?,
            ));
        }
        curva_segura(c, &ejes, &pts, j, 1.8, "strokeMain");
    }
    if booleano(b, "showProduct", false) && datos.len() == 1 {
        let (orden, k, a0, _) = datos[0];
        let mut pts_p = Vec::with_capacity(ts.len());
        for &t in &ts {
            let ca = envolver_error("kinetics", chem::concentracion(orden, k, a0, t))?;
            pts_p.push((t, a0 - ca));
        }
        curva_segura(c, &ejes, &pts_p, 1, 1.4, "strokeSub");
        leyenda_q(
            c,
            x0 + w - 70.0,
            y0 + 14.0,
            &["[A]".to_string(), "[P]".to_string()],
        );
    } else if datos.len() > 1 {
        let etiqs: Vec<String> = datos.iter().map(|d| d.3.clone()).collect();
        leyenda_q(c, x0 + w - 100.0, y0 + 14.0, &etiqs);
    }
    if pedidas.iter().any(|s| s == "halfLife") && datos.len() == 1 {
        let (orden, k, a0, _) = datos[0];
        let t_m = envolver_error("kinetics", chem::vida_media(orden, k, a0))?;
        let marcas = if orden == 1 { 3 } else { 1 };
        for i in 1..=marcas {
            let t = t_m * i as f64;
            if !t.is_finite() || t > t_fin {
                break;
            }
            let v = envolver_error("kinetics", chem::concentracion(orden, k, a0, t))?;
            let (px_t, py_v, px_0, py_0) = (ejes.px(t), ejes.py(v), ejes.px(0.0), ejes.py(0.0));
            if !(px_t.is_finite() && py_v.is_finite() && px_0.is_finite() && py_0.is_finite()) {
                break;
            }
            ejes.guia(c, 0.0, v, t, v, "2 3", "strokeSub");
            ejes.guia(c, t, 0.0, t, v, "2 3", "strokeSub");
            let lbl = if i > 1 {
                format!("{i}·t½")
            } else {
                "t½".to_string()
            };
            c.t(
                px_t,
                y0 + h - 4.0,
                &lbl,
                9.0,
                700,
                "textMain",
                "middle",
                SANS,
            );
        }
        rotulo_q(
            c,
            x0 + w - 150.0,
            y0 + 60.0,
            "t½",
            Some(&fmt_g(Some(t_m), 3)),
            blanco,
            "start",
            10.0,
        );
    }

    Ok((x0 + w + 10.0, y0 + h + 40.0))
}
