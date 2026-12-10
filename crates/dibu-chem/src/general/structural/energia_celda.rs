use super::*;

// --- 5. Perfil de energía --------------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct EstadoEnergia {
    pub label: String,
    pub energy: f64,
    pub ts: bool,
}

/// Modelo resuelto (sin SVG) del diagrama `energy_profile`.
#[derive(Debug, Clone)]
pub struct ModeloPerfilEnergia {
    pub estados: Vec<EstadoEnergia>,
    pub catal: Option<Vec<EstadoEnergia>>,
    pub lo: f64,
    pub hi: f64,
    pub margen: f64,
    pub span: f64,
    pub delta_h: f64,
    pub ea: Option<f64>,
    pub ea_catal: Option<f64>,
    pub unidad: String,
    pub x_label: String,
    pub y_label: String,
}

/// Parsea estados y resuelve rango vertical, ΔH y Ea (directa y catalizada) sin `Lienzo`.
pub fn resolver_perfil_energia(b: &Bloque) -> Result<ModeloPerfilEnergia, ErrorDiagrama> {
    let estados = parse_estados(b.get("states"), "states")?;
    let catal = match b.get("catalyzed") {
        None | Some(Value::Null) => None,
        Some(Value::Array(arr)) if arr.is_empty() => None,
        Some(v) => Some(parse_estados(Some(v), "catalyzed")?),
    };
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for e in estados.iter().chain(catal.as_deref().unwrap_or(&[]).iter()) {
        lo = lo.min(e.energy);
        hi = hi.max(e.energy);
    }
    let rango = hi - lo;
    if !rango.is_finite() {
        return Err(ErrorDiagrama::new(
            "energy_profile: rango de energías fuera de rango",
        ));
    }
    let margen = {
        let m = rango * 0.15;
        if m == 0.0 {
            10.0
        } else {
            m
        }
    };
    let span = rango + 2.0 * margen;
    if !margen.is_finite() || !span.is_finite() || span == 0.0 {
        return Err(ErrorDiagrama::new(
            "energy_profile: escala vertical fuera de rango",
        ));
    }
    let Some(ultimo_estado) = estados.last() else {
        return Err(ErrorDiagrama::new(
            "energy_profile: falta al menos un estado",
        ));
    };
    let delta_h = ultimo_estado.energy - estados[0].energy;
    let ea_de = |lista: &[EstadoEnergia]| -> Option<f64> {
        lista[1..lista.len() - 1]
            .iter()
            .map(|e| e.energy - lista[0].energy)
            .reduce(f64::max)
    };
    let ea = ea_de(&estados);
    let ea_catal = catal.as_deref().and_then(ea_de);
    let unidad = b
        .get("unit")
        .filter(|v| !v.is_null())
        .map(valor_str)
        .unwrap_or_else(|| "kJ/mol".to_string());
    let y_label = opt_texto(b, "yLabel").unwrap_or_else(|| format!("Energía ({unidad})"));
    let x_label = opt_texto(b, "xLabel").unwrap_or_else(|| "Coordenada de reacción".to_string());
    Ok(ModeloPerfilEnergia {
        estados,
        catal,
        lo,
        hi,
        margen,
        span,
        delta_h,
        ea,
        ea_catal,
        unidad,
        x_label,
        y_label,
    })
}

pub(super) fn parse_estados(
    val: Option<&Value>,
    donde: &str,
) -> Result<Vec<EstadoEnergia>, ErrorDiagrama> {
    let Some(arr) = val.and_then(Value::as_array) else {
        return Err(ErrorDiagrama::new(format!(
            "energy_profile: {donde} es una lista de al menos dos estados {{label, energy}}"
        )));
    };
    if arr.len() < 2 {
        return Err(ErrorDiagrama::new(format!(
            "energy_profile: {donde} es una lista de al menos dos estados {{label, energy}}"
        )));
    }
    let mut salida = Vec::with_capacity(arr.len());
    for (i, item) in arr.iter().enumerate() {
        let Some(map) = item.as_object() else {
            return Err(ErrorDiagrama::new(format!(
                "energy_profile: {donde}[{i}] es {{label, energy, ts}}"
            )));
        };
        let Some(e_val) = map.get("energy").filter(|v| !v.is_null()) else {
            return Err(ErrorDiagrama::new(format!(
                "energy_profile: {donde}[{i}] es {{label, energy, ts}}"
            )));
        };
        let energy = num(e_val, &format!("energy_profile.{donde}[{i}].energy"))?;
        let label = map
            .get("label")
            .filter(|v| !v.is_null())
            .map(valor_str)
            .unwrap_or_default();
        let ts = booleano(map, "ts", false);
        salida.push(EstadoEnergia { label, energy, ts });
    }
    Ok(salida)
}

pub(super) fn render_energy_profile(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let modelo = resolver_perfil_energia(b)?;
    let estados = &modelo.estados;
    let catal = modelo.catal.as_deref();
    let top = encabezado_q(c, b);
    let (x0, y0, w, h) = (50.0_f64, top + 16.0, 480.0_f64, 250.0_f64);
    let (lo, margen, span) = (modelo.lo, modelo.margen, modelo.span);
    let py = |v: f64| -> f64 { y0 + h - (v - lo + margen) / span * h };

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
    let unidad = &modelo.unidad;
    let y_label = &modelo.y_label;
    let x_label = &modelo.x_label;
    c.add(format!(
        r#"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="{}" font-weight="600" fill="{}" transform="rotate(-90 {:.1} {:.1})">{}</text>"#,
        x0 - 14.0,
        y0 + h / 2.0,
        c.font_sans(),
        fmt_num_clean(c.font_size(10.0)),
        c.pal.text_main,
        x0 - 14.0,
        y0 + h / 2.0,
        dibu_core::esc(y_label)
    ));
    c.t(
        x0 + w / 2.0,
        y0 + h + 18.0,
        x_label,
        10.0,
        600,
        "textMain",
        "middle",
        SANS,
    );

    let dibujar = |lienzo: &mut Lienzo, lista: &[EstadoEnergia], estilo: usize| -> Vec<f64> {
        let n = lista.len() - 1;
        let xs: Vec<f64> = (0..=n)
            .map(|i| x0 + 30.0 + (w - 60.0) * i as f64 / n as f64)
            .collect();
        let mut puntos_str = String::new();
        let _ = write!(
            &mut puntos_str,
            "{:.1},{:.1}",
            xs[0] - 22.0,
            py(lista[0].energy)
        );
        for i in 0..n {
            for k in 0..=24 {
                let t = k as f64 / 24.0;
                let s = (1.0 - (PI * t).cos()) / 2.0;
                let px = xs[i] + (xs[i + 1] - xs[i]) * t;
                let p_y = py(lista[i].energy + (lista[i + 1].energy - lista[i].energy) * s);
                let _ = write!(&mut puntos_str, " {px:.1},{p_y:.1}");
            }
        }
        let _ = write!(
            &mut puntos_str,
            " {:.1},{:.1}",
            xs[n] + 22.0,
            py(lista[n].energy)
        );
        let guiones = GUIONES[estilo % GUIONES.len()];
        let dash = if guiones.is_empty() {
            String::new()
        } else {
            format!(r#" stroke-dasharray="{guiones}""#)
        };
        lienzo.add(format!(
            r#"<polyline points="{puntos_str}" fill="none" stroke="{trazo}" stroke-width="1.9"{dash}/>"#
        ));
        xs
    };

    let xs = dibujar(c, estados, 0);
    let blanco = booleano(b, "blankAnnotations", false);
    let show_energies = booleano(b, "showEnergies", false);
    for (&x, e) in xs.iter().zip(estados.iter()) {
        let y = py(e.energy);
        if !e.label.is_empty() {
            if e.ts {
                tq(
                    c,
                    x,
                    y - 10.0,
                    &e.label,
                    10.0,
                    400,
                    "textMain",
                    "middle",
                    SANS,
                    false,
                );
            } else {
                tq(
                    c,
                    x,
                    y + 18.0,
                    &e.label,
                    10.5,
                    400,
                    "textMain",
                    "middle",
                    SANS,
                    false,
                );
            }
        }
        if show_energies {
            c.t(
                x,
                if e.ts { y - 24.0 } else { y - 6.0 },
                &fmt_g(Some(e.energy), 3),
                9.0,
                400,
                "textSub",
                "middle",
                SANS,
            );
        }
    }
    if let Some(cat) = catal {
        dibujar(c, cat, 1);
        c.t(
            x0 + w - 4.0,
            y0 + 8.0,
            "— sin catalizador",
            9.5,
            400,
            "textMain",
            "end",
            SANS,
        );
        c.t(
            x0 + w - 4.0,
            y0 + 22.0,
            "- - con catalizador",
            9.5,
            400,
            "textMain",
            "end",
            SANS,
        );
    }

    let pedidas: Vec<String> = match opt_lista(b, "annotations", "energy_profile.annotations")? {
        Some(arr) => arr.iter().map(valor_str).collect(),
        None => vec!["Ea".to_string(), "dH".to_string()],
    };
    let mut etapas: Vec<(usize, usize)> = Vec::new();
    let mut minimo_idx = 0usize;
    for (i, e) in estados.iter().enumerate() {
        if e.ts {
            etapas.push((i, minimo_idx));
        } else {
            minimo_idx = i;
        }
    }
    if pedidas.iter().any(|p| p == "Ea") {
        let varias = etapas.len() > 1;
        for (k0, &(i, base_idx)) in etapas.iter().enumerate() {
            let k = k0 + 1;
            let x = xs[i];
            let yb = py(estados[base_idx].energy);
            let yt = py(estados[i].energy);
            let xb = xs[base_idx];
            c.linea(xb, yb, x + 8.0, yb, "strokeSub", 0.9, None, "4 3");
            flecha_doble(c, x + 4.0, yb - 1.0, yt + 1.0, "strokeSub");
            let nombre = if varias {
                format!("Ea_{k}")
            } else {
                "Ea".to_string()
            };
            let valor = format!(
                "{} {unidad}",
                fmt_g(Some(estados[i].energy - estados[base_idx].energy), 3)
            );
            if blanco {
                let eq_txt = format!("{nombre} =");
                tq(
                    c,
                    x + 10.0,
                    (yb + yt) / 2.0 + 4.0,
                    &eq_txt,
                    10.0,
                    700,
                    "textMain",
                    "start",
                    SANS,
                    true,
                );
                c.vacio(
                    x + 10.0 + ancho_formula(&eq_txt, 10.0) + 4.0,
                    x + 10.0 + ancho_formula(&nombre, 10.0) + 60.0,
                    (yb + yt) / 2.0 + 6.0,
                );
            } else {
                tq(
                    c,
                    x + 10.0,
                    (yb + yt) / 2.0 + 4.0,
                    &format!("{nombre} = {valor}"),
                    10.0,
                    700,
                    "textMain",
                    "start",
                    SANS,
                    true,
                );
            }
        }
    }
    if pedidas.iter().any(|p| p == "dH") {
        let ei = estados[0].energy;
        let ef = estados[estados.len() - 1].energy;
        let x = xs[xs.len() - 1] + 36.0;
        c.linea(
            xs[0],
            py(ei),
            x + 6.0,
            py(ei),
            "strokeSub",
            0.9,
            None,
            "4 3",
        );
        flecha_doble(c, x, py(ei), py(ef), "strokeSub");
        let signo = if ef < ei {
            "exotérmica"
        } else {
            "endotérmica"
        };
        let texto = format!("{} {unidad}", fmt_g(Some(ef - ei), 3));
        let y_texto = (py(ei) + py(ef)) / 2.0 + 4.0;
        if blanco {
            c.t(
                x + 6.0,
                y_texto,
                "ΔH =",
                10.0,
                700,
                "textMain",
                "start",
                SANS,
            );
            c.vacio(x + 38.0, x + 100.0, y_texto + 2.0);
        } else {
            c.t(
                x + 6.0,
                y_texto,
                &format!("ΔH = {texto}"),
                10.0,
                700,
                "textMain",
                "start",
                SANS,
            );
            c.t(
                x + 6.0,
                y_texto + 13.0,
                &format!("({signo})"),
                9.0,
                400,
                "textSub",
                "start",
                SANS,
            );
        }
    }
    if booleano(b, "showRateDetermining", false) && etapas.len() > 1 {
        let mut best_k = 1usize;
        let mut best_i = etapas[0].0;
        let mut best_ea = estados[etapas[0].0].energy - estados[etapas[0].1].energy;
        for (idx, &(i, base_idx)) in etapas.iter().enumerate().skip(1) {
            let ea = estados[i].energy - estados[base_idx].energy;
            if ea > best_ea {
                best_ea = ea;
                best_k = idx + 1;
                best_i = i;
            }
        }
        c.t(
            xs[best_i],
            y0 + h - 6.0,
            &format!("etapa {best_k}: determinante"),
            9.0,
            400,
            "textSub",
            "middle",
            SANS,
        );
    }
    Ok((x0 + w + 130.0, y0 + h + 26.0))
}

// --- 6. Pila galvánica ----------------------------------------------------------------------------------

pub(super) fn render_galvanic_cell(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let semis = if let Some(hc_val) = b.get("halfCells").filter(|v| es_truthy_val(v)) {
        let Some(arr) = hc_val.as_array() else {
            return Err(ErrorDiagrama::new(
                "galvanic_cell: halfCells (dos semiceldas {couple, E0, n})",
            ));
        };
        if arr.len() != 2 || arr[0].is_null() || arr[1].is_null() {
            return Err(ErrorDiagrama::new(
                "galvanic_cell: halfCells (dos semiceldas {couple, E0, n})",
            ));
        }
        vec![
            envolver_error("galvanic_cell", chem::semicelda(&arr[0], "halfCells[0]"))?,
            envolver_error("galvanic_cell", chem::semicelda(&arr[1], "halfCells[1]"))?,
        ]
    } else if let (Some(an), Some(ca)) = (
        b.get("anode").filter(|v| !v.is_null()),
        b.get("cathode").filter(|v| !v.is_null()),
    ) {
        vec![
            envolver_error("galvanic_cell", chem::semicelda(an, "halfCells[0]"))?,
            envolver_error("galvanic_cell", chem::semicelda(ca, "halfCells[1]"))?,
        ]
    } else {
        return Err(ErrorDiagrama::new(
            "galvanic_cell: halfCells (dos semiceldas {couple, E0, n})",
        ));
    };

    let p = envolver_error("galvanic_cell", chem::pila(semis))?;
    let show_delta_g = booleano(b, "showDeltaG", false);
    if !p.e0.is_finite()
        || !p.e.is_none_or(f64::is_finite)
        || (show_delta_g && !p.delta_g().is_finite())
    {
        return Err(ErrorDiagrama::new(
            "galvanic_cell: valores fuera de rango numérico",
        ));
    }
    let top = encabezado_q(c, b);
    let trazo = c.pal.stroke_main.clone();
    let (y_cable, y_boca, y_fondo, y_liq) = (top + 34.0, top + 110.0, top + 240.0, top + 140.0);
    let vasos = [
        (50.0_f64, 200.0_f64, &p.anodo),
        (350.0_f64, 500.0_f64, &p.catodo),
    ];
    for &(xa, xb, _) in &vasos {
        c.add(format!(
            r#"<rect x="{xa:.1}" y="{y_liq:.1}" width="{:.1}" height="{:.1}" fill="{}" opacity="0.6"/><path d="M {xa:.1} {y_boca:.1} L {xa:.1} {y_fondo:.1} L {xb:.1} {y_fondo:.1} L {xb:.1} {y_boca:.1}" fill="none" stroke="{trazo}" stroke-width="1.8"/>"#,
            xb - xa,
            y_fondo - y_liq,
            c.pal.fill_highlight
        ));
    }
    let x_elecs = [95.0_f64, 455.0_f64];
    for (&(xa, xb, s), &x_elec) in vasos.iter().zip(x_elecs.iter()) {
        c.r(
            x_elec - 9.0,
            y_cable + 24.0,
            18.0,
            y_fondo - 30.0 - (y_cable + 24.0),
            "fillPointerBox",
            1.4,
            0.0,
        );
        tq(
            c,
            x_elec,
            y_cable + 20.0,
            &s.electrodo,
            11.0,
            700,
            "textMain",
            "middle",
            SANS,
            false,
        );
        tq(
            c,
            (xa + xb) / 2.0 + 22.0,
            y_fondo - 14.0,
            &s.solucion,
            9.5,
            400,
            "textMain",
            "middle",
            SANS,
            false,
        );
    }
    let (xv, rv) = (275.0_f64, 17.0_f64);
    let (c0, c1) = (x_elecs[0], x_elecs[1]);
    c.add(format!(
        r#"<path d="M {c0:.1} {:.1} L {c0:.1} {y_cable:.1} L {:.1} {y_cable:.1} M {:.1} {y_cable:.1} L {c1:.1} {y_cable:.1} L {c1:.1} {:.1}" fill="none" stroke="{trazo}" stroke-width="1.6"/><circle cx="{xv:.1}" cy="{y_cable:.1}" r="{rv:.1}" fill="{}" stroke="{trazo}" stroke-width="1.6"/>"#,
        y_cable + 8.0,
        xv - rv,
        xv + rv,
        y_cable + 8.0,
        c.pal.fill_cell
    ));
    c.t(
        xv,
        y_cable + 5.0,
        "V",
        13.0,
        700,
        "textMain",
        "middle",
        SANS,
    );
    let blanco_e = booleano(b, "blankPotential", false);
    rotulo_q(
        c,
        xv,
        y_cable - 24.0,
        "E°",
        Some(&format!("{} V", coma(p.e0, 2))),
        blanco_e,
        "middle",
        10.0,
    );
    if booleano(b, "blankFlow", false) {
        caja_vacia(c, (c0 + xv) / 2.0, y_cable - 12.0, 54.0, 13.0);
    } else {
        c.linea(
            c0 + 30.0,
            y_cable - 10.0,
            xv - rv - 14.0,
            y_cable - 10.0,
            "accentPrimary",
            1.4,
            Some("main"),
            "",
        );
        c.t(
            (c0 + xv) / 2.0,
            y_cable - 15.0,
            "e⁻",
            10.0,
            700,
            "textMain",
            "middle",
            SANS,
        );
        c.linea(
            xv + rv + 14.0,
            y_cable - 10.0,
            c1 - 30.0,
            y_cable - 10.0,
            "accentPrimary",
            1.4,
            Some("main"),
            "",
        );
    }

    let (sal, cation, anion) = match b.get("saltBridge") {
        Some(Value::Object(sb)) => (
            sb.get("name")
                .filter(|v| !v.is_null())
                .map(valor_str)
                .unwrap_or_else(|| "KNO3".to_string()),
            sb.get("cation")
                .filter(|v| !v.is_null())
                .map(valor_str)
                .unwrap_or_else(|| "K^+".to_string()),
            sb.get("anion")
                .filter(|v| !v.is_null())
                .map(valor_str)
                .unwrap_or_else(|| "NO3^-".to_string()),
        ),
        Some(v) if !v.is_null() => (valor_str(v), "K^+".to_string(), "NO3^-".to_string()),
        _ => ("KNO3".to_string(), "K^+".to_string(), "NO3^-".to_string()),
    };
    let (xi, xd, yb) = (170.0_f64, 380.0_f64, top + 76.0);
    let camino = format!(
        "M {xi:.1} {:.1} L {xi:.1} {yb:.1} L {xd:.1} {yb:.1} L {xd:.1} {:.1}",
        y_liq + 34.0,
        y_liq + 34.0
    );
    c.add(format!(
        r#"<path d="{camino}" fill="none" stroke="{trazo}" stroke-width="15" stroke-linejoin="round"/><path d="{camino}" fill="none" stroke="{}" stroke-width="11.4" stroke-linejoin="round"/>"#,
        c.pal.fill_cell
    ));
    tq(
        c,
        (xi + xd) / 2.0,
        yb + 22.0,
        &format!("puente salino ({sal})"),
        9.5,
        400,
        "textSub",
        "middle",
        SANS,
        false,
    );
    if booleano(b, "showIons", true) {
        c.linea(
            (xi + xd) / 2.0 - 12.0,
            yb,
            xi + 24.0,
            yb,
            "strokeSub",
            1.1,
            Some("sub"),
            "",
        );
        tq(
            c,
            (xi + xd) / 2.0 - 40.0,
            yb - 11.0,
            &anion,
            9.0,
            400,
            "textMain",
            "middle",
            SANS,
            false,
        );
        c.linea(
            (xi + xd) / 2.0 + 12.0,
            yb,
            xd - 24.0,
            yb,
            "strokeSub",
            1.1,
            Some("sub"),
            "",
        );
        tq(
            c,
            (xi + xd) / 2.0 + 40.0,
            yb - 11.0,
            &cation,
            9.0,
            400,
            "textMain",
            "middle",
            SANS,
            false,
        );
    }

    let mut y = y_fondo + 20.0;
    let blanco_p = booleano(b, "blankPolarity", false);
    let blanco_r = booleano(b, "blankReactions", false);
    let lados = [
        (vasos[0], "Ánodo (−)", "oxidación", p.anodo.oxidacion()),
        (
            vasos[1],
            "Cátodo (+)",
            "reducción",
            p.catodo.reduccion.clone(),
        ),
    ];
    for ((xa, xb, s), nombre, proceso, reaccion) in lados {
        let xm = (xa + xb) / 2.0;
        if blanco_p {
            caja_vacia(c, xm, y - 4.0, 90.0, 15.0);
            caja_vacia(c, xm, y + 13.0, 70.0, 13.0);
        } else {
            c.t(xm, y, nombre, 11.0, 700, "textMain", "middle", SANS);
            c.t(xm, y + 15.0, proceso, 10.0, 400, "textSub", "middle", SANS);
        }
        if blanco_r {
            c.vacio(xm - 80.0, xm + 80.0, y + 34.0);
        } else {
            tq(
                c,
                xm,
                y + 32.0,
                &reaccion,
                10.0,
                400,
                "textMain",
                "middle",
                SANS,
                false,
            );
        }
        tq(
            c,
            xm,
            y + 48.0,
            &format!("E° = {} V", coma(s.e0, 2)),
            9.0,
            400,
            "textSub",
            "middle",
            SANS,
            false,
        );
    }
    y += 72.0;
    if booleano(b, "showNotation", true) {
        c.t(0.0, y, "Notación:", 10.0, 700, "textMain", "start", SANS);
        if booleano(b, "blankNotation", false) {
            c.vacio(66.0, 470.0, y + 2.0);
        } else {
            tq(
                c,
                66.0,
                y,
                &p.notacion(),
                10.0,
                400,
                "textMain",
                "start",
                SANS,
                false,
            );
        }
        y += 18.0;
    }
    if let Some(e_nernst) = p.e {
        rotulo_q(
            c,
            0.0,
            y,
            "E (Nernst, 25 °C)",
            Some(&format!("{} V", coma(e_nernst, 3))),
            blanco_e,
            "start",
            10.0,
        );
        y += 18.0;
    }
    if show_delta_g {
        rotulo_q(
            c,
            0.0,
            y,
            "ΔG°",
            Some(&format!("{} kJ/mol", fmt_g(Some(p.delta_g()), 4))),
            blanco_e,
            "start",
            10.0,
        );
        y += 18.0;
    }
    Ok((560.0, y))
}

// --- 7. Celda unidad -------------------------------------------------------------------------------------

pub(super) fn nombre_red(red: &str) -> &'static str {
    match red {
        "sc" => "cúbica simple",
        "bcc" => "cúbica centrada en el cuerpo",
        "fcc" => "cúbica centrada en las caras",
        "nacl" => "tipo NaCl",
        "cscl" => "tipo CsCl",
        _ => "",
    }
}

pub(super) fn desglose(sitios: &[(f64, f64, f64, &'static str)], especie: &str) -> String {
    // Clave entera proporcional a la fracción: 1/8 -> 1, 1/4 -> 2, 1/2 -> 4, 1 -> 8.
    let mut cuentas: BTreeMap<u8, usize> = BTreeMap::new();
    for &(x, y, z, e) in sitios {
        if e == especie {
            let fr = chem::fraccion(x, y, z);
            let clave = (fr * 8.0).round() as u8;
            *cuentas.entry(clave).or_insert(0) += 1;
        }
    }
    let partes: Vec<String> = cuentas
        .into_iter()
        .map(|(clave, n)| match clave {
            1 => format!("{n} × 1/8"),
            2 => format!("{n} × 1/4"),
            4 => format!("{n} × 1/2"),
            8 => format!("{n}"),
            other => format!("{n} × {other}/8"),
        })
        .collect();
    partes.join(" + ")
}

pub(super) fn render_unit_cell(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let red = b
        .get("lattice")
        .filter(|v| !v.is_null())
        .map(valor_str)
        .unwrap_or_else(|| "fcc".to_string());
    let celda = envolver_error("unit_cell", chem::celda_unidad(&red))?;
    let top = encabezado_q(c, b);
    let a = 150.0_f64;
    let k = 0.42_f64;
    let (ox, oy) = (30.0_f64, top + 30.0 + a + a * k * 0.5);
    let (cos30, sin30) = (30.0_f64.to_radians().cos(), 30.0_f64.to_radians().sin());
    let proy = |x: f64, y: f64, z: f64| -> Punto {
        (
            ox + a * x + a * k * z * cos30,
            oy - a * y - a * k * z * sin30,
        )
    };

    let mut vertices = Vec::with_capacity(8);
    for x in [0u8, 1] {
        for y in [0u8, 1] {
            for z in [0u8, 1] {
                vertices.push((x, y, z));
            }
        }
    }
    let oculto = (0u8, 0u8, 1u8);
    for &p1 in &vertices {
        for &p2 in &vertices {
            let manhattan = p1.0.abs_diff(p2.0) + p1.1.abs_diff(p2.1) + p1.2.abs_diff(p2.2);
            if p1 < p2 && manhattan == 1 {
                let (x1, y1) = proy(f64::from(p1.0), f64::from(p1.1), f64::from(p1.2));
                let (x2, y2) = proy(f64::from(p2.0), f64::from(p2.1), f64::from(p2.2));
                let atras = p1 == oculto || p2 == oculto;
                c.linea(
                    x1,
                    y1,
                    x2,
                    y2,
                    if atras { "strokeMuted" } else { "strokeMain" },
                    if atras { 1.0 } else { 1.4 },
                    None,
                    if atras { "4 3" } else { "" },
                );
            }
        }
    }

    let dos = celda.z.len() > 1;
    let r_a = a * if dos { 0.12 } else { 0.1 };
    let r_b = a * 0.075;
    let mut sitios = celda.sitios.clone();
    sitios.sort_by(|s1, s2| (-s1.2).total_cmp(&(-s2.2)));
    for &(sx, sy, sz, especie) in &sitios {
        let (px, py) = proy(sx, sy, sz);
        let relleno = if especie == "A" {
            c.pal.fill_highlight.clone()
        } else {
            c.pal.stroke_sub.clone()
        };
        let r = if especie == "A" { r_a } else { r_b };
        let opacidad = if sz == 1.0 && (sx, sy) != (1.0, 1.0) {
            0.55
        } else {
            1.0
        };
        c.add(format!(
            r#"<circle cx="{px:.1}" cy="{py:.1}" r="{r:.1}" fill="{relleno}" stroke="{}" stroke-width="1.1" opacity="{}"/>"#,
            c.pal.stroke_main,
            fmt_num_clean(opacidad)
        ));
    }

    let elem = b
        .get("element")
        .filter(|v| !v.is_null())
        .map(valor_str)
        .unwrap_or_else(|| "M".to_string());
    let nombres: Vec<String> = match opt_lista(b, "species", "unit_cell.species")? {
        Some(arr) if !arr.is_empty() => arr.iter().map(valor_str).collect(),
        _ => match celda.red {
            "nacl" => vec!["Cl^-".to_string(), "Na^+".to_string()],
            "cscl" => vec!["Cl^-".to_string(), "Cs^+".to_string()],
            _ => vec![elem],
        },
    };
    let x = 270.0_f64;
    let mut y = top + 34.0;
    let blancos: HashSet<String> = if es_bool_true(b, "blank") {
        ["z", "coordination", "packing", "density"]
            .into_iter()
            .map(str::to_string)
            .collect()
    } else {
        match b.get("blank") {
            Some(Value::Array(arr)) => arr.iter().map(valor_str).collect(),
            _ => HashSet::new(),
        }
    };

    c.t(
        x,
        y,
        &format!("Red {}", nombre_red(celda.red)),
        11.0,
        700,
        "textMain",
        "start",
        SANS,
    );
    y += 22.0;
    for (i, (&especie, &z_val)) in celda.z.iter().enumerate() {
        let nombre = nombres.get(i).map(String::as_str).unwrap_or(especie);
        tq(
            c,
            x,
            y,
            &format!("{nombre}:"),
            10.5,
            700,
            "textMain",
            "start",
            SANS,
            false,
        );
        if blancos.contains("z") {
            c.vacio(x + 44.0, x + 230.0, y + 2.0);
        } else {
            c.t(
                x + 44.0,
                y,
                &format!(
                    "{} = {}",
                    desglose(&celda.sitios, especie),
                    fmt_g(Some(z_val), 3)
                ),
                10.5,
                400,
                "textMain",
                "start",
                SANS,
            );
        }
        y += 18.0;
    }
    if dos {
        let n0 = nombres.first().map(String::as_str).unwrap_or("A");
        let n1 = nombres.get(1).map(String::as_str).unwrap_or("B");
        c.add(format!(
            r#"<circle cx="{:.1}" cy="{:.1}" r="5" fill="{}" stroke="{}"/>"#,
            x + 4.0,
            y - 3.0,
            c.pal.fill_highlight,
            c.pal.stroke_main
        ));
        tq(
            c,
            x + 14.0,
            y + 1.0,
            n0,
            9.5,
            400,
            "textMain",
            "start",
            SANS,
            false,
        );
        c.add(format!(
            r#"<circle cx="{:.1}" cy="{:.1}" r="4" fill="{}" stroke="{}"/>"#,
            x + 64.0,
            y - 3.0,
            c.pal.stroke_sub,
            c.pal.stroke_main
        ));
        tq(
            c,
            x + 74.0,
            y + 1.0,
            n1,
            9.5,
            400,
            "textMain",
            "start",
            SANS,
            false,
        );
        y += 20.0;
    }
    y += 4.0;
    rotulo_q(
        c,
        x,
        y,
        "Número de coordinación",
        Some(celda.coordinacion),
        blancos.contains("coordination"),
        "start",
        10.5,
    );
    y += 18.0;
    if let Some(emp) = celda.empaquetamiento {
        rotulo_q(
            c,
            x,
            y,
            "Empaquetamiento",
            Some(&format!("{} %", fmt_g(Some(100.0 * emp), 3))),
            blancos.contains("packing"),
            "start",
            10.5,
        );
        y += 18.0;
    }
    c.t(x, y, celda.relacion, 10.5, 400, "textSub", "start", SANS);
    y += 18.0;
    if let (Some(a_val), Some(m_val)) = (b.get("a"), b.get("molarMass")) {
        let a_pm = envolver_error("unit_cell", chem::num(a_val, "a (pm)", true, None))?;
        let molar = envolver_error(
            "unit_cell",
            chem::num(m_val, "molarMass (g/mol)", true, None),
        )?;
        let rho = chem::densidad(&celda, a_pm, molar);
        if !rho.is_finite() {
            return Err(ErrorDiagrama::new(
                "unit_cell: densidad fuera de rango numérico",
            ));
        }
        c.t(
            x,
            y,
            &format!(
                "a = {} pm; M = {} g/mol",
                fmt_g(Some(a_pm), 4),
                fmt_g(Some(molar), 4)
            ),
            10.0,
            400,
            "textSub",
            "start",
            SANS,
        );
        y += 18.0;
        rotulo_q(
            c,
            x,
            y,
            "ρ",
            Some(&format!("{} g/cm³", coma(rho, 2))),
            blancos.contains("density"),
            "start",
            10.5,
        );
        y += 18.0;
    }
    Ok((540.0, (oy + 16.0).max(y)))
}
