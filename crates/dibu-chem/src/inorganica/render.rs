use super::*;

// --- Campo cristalino ------------------------------------------------------------------------------------

pub(super) fn delta_simbolo(geometria: &str) -> &'static str {
    match geometria {
        "octahedral" => "Δ_o",
        "tetrahedral" => "Δ_t",
        _ => "Δ",
    }
}

pub(super) fn electrones_y_espin(
    b: &Bloque,
    donde: &str,
) -> Result<(i32, bool, String), ErrorDiagrama> {
    let n = if let Some(val) = b.get("electrons") {
        let n_i64 = entero(val, "electrons").map_err(|e| mal_formado(donde, e))?;
        i32::try_from(n_i64)
            .map_err(|_| ErrorDiagrama::new(format!("{donde}: de 0 a 10 electrones d")))?
    } else if let (Some(metal_val), Some(ox_val)) = (b.get("metal"), b.get("oxidation")) {
        let metal = valor_str(metal_val);
        let ox_i64 = entero(ox_val, "oxidation").map_err(|e| mal_formado(donde, e))?;
        let ox = i32::try_from(ox_i64).map_err(|_| {
            ErrorDiagrama::new(format!(
                "{donde}: {metal} con estado de oxidación {ox_i64:+} no queda con 0 a 10 electrones d"
            ))
        })?;
        i32::from(envolver_error(donde, chem::electrones_d(&metal, ox))?)
    } else {
        return Err(ErrorDiagrama::new(format!(
            "{donde}: falta electrons (los d) o metal y oxidation"
        )));
    };

    let geom = match b.get("geometry") {
        None => "octahedral".to_string(),
        Some(v) => valor_str(v),
    };
    let spin_opt: Option<String> = match b.get("spin") {
        None | Some(Value::Null) => None,
        Some(v) => Some(valor_str(v)),
    };
    let mut origen = String::new();
    let espin = if geom == "tetrahedral" && spin_opt.is_none() {
        origen = "Δt chico: siempre alto espín".to_string();
        "high".to_string()
    } else if spin_opt.is_none() && b.contains_key("ligand") {
        let lig = b.get("ligand").map(valor_str).unwrap_or_default();
        let fuerte = envolver_error(donde, chem::es_campo_fuerte(&lig))?;
        origen = format!("{lig}: campo {}", if fuerte { "fuerte" } else { "débil" });
        if fuerte { "low" } else { "high" }.to_string()
    } else if let Some(s) = spin_opt {
        s
    } else if geom == "square_planar" {
        "low".to_string()
    } else {
        "high".to_string()
    };

    if espin != "high" && espin != "low" {
        return Err(ErrorDiagrama::new(format!("{donde}: spin vale high o low")));
    }
    Ok((n, espin == "high", origen))
}

pub(super) fn render_crystal_field(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let geom = match b.get("geometry") {
        None => "octahedral".to_string(),
        Some(v) => valor_str(v),
    };
    let (n, alto, origen) = electrones_y_espin(b, "crystal_field")?;
    let cc = envolver_error("crystal_field", chem::campo_cristalino(&geom, n, alto))?;
    let niveles = chem::niveles_campo(&geom).ok_or_else(|| {
        ErrorDiagrama::new(format!(
            "crystal_field: geometry '{geom}' (vale octahedral, tetrahedral o square_planar)"
        ))
    })?;

    let top = encabezado_q(c, b);
    let lado = 22.0_f64;
    let x_libre = 30.0_f64;
    let x_campo = 210.0_f64;
    let y_base = top + 40.0;
    let alto_px = 150.0_f64;

    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for nc in niveles {
        lo = lo.min(nc.energia);
        hi = hi.max(nc.energia);
    }
    let span = hi - lo;
    let py = |e: f64| -> f64 {
        if span.abs() < 1e-12 {
            y_base + alto_px / 2.0
        } else {
            y_base + alto_px - (e - lo) / span * alto_px
        }
    };

    let mut alturas: Vec<f64> = Vec::with_capacity(niveles.len());
    for nc in niveles {
        let mut y = py(nc.energia);
        if let Some(&prev) = alturas.last() {
            if prev - y < 32.0 {
                y = prev - 32.0;
            }
        }
        alturas.push(y);
    }

    let y_cero = py(0.0);
    let trazo = c.pal.stroke_main.clone();
    for k in 0..5 {
        c.add(format!(
            r#"<rect x="{:.1}" y="{:.1}" width="{lado:.1}" height="{lado:.1}" fill="{}" stroke="{trazo}" stroke-width="1.2"/>"#,
            x_libre + k as f64 * lado,
            y_cero - lado / 2.0,
            c.pal.fill_cell
        ));
    }
    c.t(
        x_libre + 2.5 * lado,
        y_cero + lado / 2.0 + 14.0,
        "ion libre",
        9.5,
        400,
        "textSub",
        "middle",
        SANS,
    );

    let vacio = booleano(b, "blankElectrons", false);
    for (idx, (nc, llenado)) in niveles.iter().zip(cc.llenado.iter()).enumerate() {
        let y = alturas.get(idx).copied().unwrap_or(y_cero);
        let ancho = nc.orbitales.len() as f64 * lado;
        let x0 = x_campo + (3.0 * lado - ancho) / 2.0;
        for (j, &e) in llenado.iter().enumerate() {
            let bx = x0 + j as f64 * lado;
            c.add(format!(
                r#"<rect x="{bx:.1}" y="{:.1}" width="{lado:.1}" height="{lado:.1}" fill="{}" stroke="{trazo}" stroke-width="1.2"/>"#,
                y - lado / 2.0,
                c.pal.fill_cell
            ));
            if vacio {
                continue;
            }
            if e >= 1 {
                let xf = bx + if e == 2 { lado / 2.0 - 4.0 } else { lado / 2.0 };
                flechita(c, xf, y, true, 14.0);
            }
            if e == 2 {
                flechita(c, bx + lado / 2.0 + 4.0, y, false, 14.0);
            }
        }
        c.linea(
            x_libre + 5.0 * lado + 4.0,
            y_cero,
            x0 - 4.0,
            y,
            "strokeMuted",
            0.8,
            None,
            "3 3",
        );
        let etiqueta = if !nc.nombre.is_empty() {
            nc.nombre.to_string()
        } else {
            nc.orbitales.join(", ")
        };
        let etiq_fmt = etiqueta
            .replace("t2g", "t_2g")
            .replace("t2", "t_2")
            .replace("eg", "e_g");
        tq(
            c,
            x_campo + 3.0 * lado + 10.0,
            y + 4.0,
            &etiq_fmt,
            10.5,
            600,
            "textMain",
            "start",
            SANS,
            false,
        );
    }

    let delta = delta_simbolo(&geom);
    if geom != "square_planar" {
        if let (Some(&y_min), Some(&y_max)) = (alturas.first(), alturas.last()) {
            let x_d = x_campo - 22.0;
            flecha_doble(c, x_d, y_min - 2.0, y_max + 2.0, "strokeSub");
            tq(
                c,
                x_d - 6.0,
                (y_min + y_max) / 2.0 + 4.0,
                delta,
                11.0,
                700,
                "textMain",
                "end",
                SANS,
                false,
            );
        }
    }

    if let Some(comp) = opt_texto(b, "complex") {
        tq(
            c,
            0.0,
            top + 14.0,
            &comp,
            12.0,
            700,
            "textMain",
            "start",
            SANS,
            false,
        );
    }

    let reparto = niveles
        .iter()
        .zip(cc.llenado.iter())
        .map(|(nc, llenado)| {
            let base = if !nc.nombre.is_empty() {
                nc.nombre
            } else {
                nc.orbitales.first().copied().unwrap_or("")
            };
            let base_fmt = base
                .replace("t2g", "t_2g")
                .replace("t2", "t_2")
                .replace("eg", "e_g");
            let suma: u8 = llenado.iter().sum();
            format!("{base_fmt}^{suma}")
        })
        .collect::<Vec<_>>()
        .join(" ");

    let blanco = booleano(b, "blank", false);
    let mut datos = vec![
        (
            "Configuración",
            if geom != "square_planar" {
                format!("d^{n}: {reparto}")
            } else {
                format!("d^{n}")
            },
            blanco || booleano(b, "blankConfig", false),
        ),
        (
            "Espín",
            format!(
                "{}{}",
                if alto { "alto" } else { "bajo" },
                if origen.is_empty() {
                    String::new()
                } else {
                    format!(" ({origen})")
                }
            ),
            blanco || booleano(b, "blankSpin", false),
        ),
        (
            "Desapareados",
            cc.desapareados().to_string(),
            blanco || booleano(b, "blankUnpaired", false),
        ),
        (
            "μ (solo espín)",
            format!("{} μB", coma(cc.momento(), 2)),
            blanco || booleano(b, "blankMoment", false),
        ),
    ];

    if geom != "square_planar" {
        let eecc = if cc.eecc().abs() < 1e-9 {
            0.0
        } else {
            cc.eecc()
        };
        datos.push((
            "EECC",
            format!("{} {delta}", coma(eecc, 1).replace('-', "−")),
            blanco || booleano(b, "blankCFSE", false),
        ));
    }

    let y = filas(c, 0.0, y_base + alto_px + 40.0, &datos, 120.0);
    Ok((430.0, y))
}

// --- Complejos ------------------------------------------------------------------------------------------

pub(super) fn formula_complejo(metal: &str, ligandos: &[String], carga: i64) -> String {
    let mut orden: Vec<&str> = Vec::new();
    for lig in ligandos {
        if !orden.contains(&lig.as_str()) {
            orden.push(lig.as_str());
        }
    }
    let mut partes = Vec::with_capacity(orden.len());
    for lig in orden {
        let limpio = lig.split('^').next().unwrap_or("");
        let n = ligandos.iter().filter(|x| x.as_str() == lig).count();
        let compuesto = limpio.chars().filter(|ch| ch.is_uppercase()).count() > 1
            || limpio.chars().any(|ch| ch.is_ascii_digit())
            || limpio.chars().count() > 2;
        let texto = if compuesto && n > 1 {
            format!("({limpio})")
        } else {
            limpio.to_string()
        };
        if n > 1 {
            partes.push(format!("{texto}{n}"));
        } else {
            partes.push(texto);
        }
    }
    format!("[{metal}{}]{}", partes.concat(), carga_sup(carga))
}

pub(super) fn render_complex(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let geom = match b.get("geometry") {
        None => "octahedral".to_string(),
        Some(v) => valor_str(v),
    };
    if !matches!(
        geom.as_str(),
        "octahedral" | "square_planar" | "tetrahedral"
    ) {
        return Err(ErrorDiagrama::new(
            "complex: geometry vale octahedral, square_planar o tetrahedral",
        ));
    }
    let geom_info = geometria(&geom).ok_or_else(|| {
        ErrorDiagrama::new("complex: geometry vale octahedral, square_planar o tetrahedral")
    })?;
    let sitios = geom_info.ligandos;

    let metal = match b.get("metal") {
        None => "M".to_string(),
        Some(v) => valor_str(v),
    };
    let lig_arr = opt_lista(b, "ligands", "ligands").map_err(|e| mal_formado("complex", e))?;
    let ligandos: Vec<String> = lig_arr
        .map(|a| a.iter().map(valor_str).collect())
        .unwrap_or_default();
    if ligandos.len() != sitios.len() {
        return Err(ErrorDiagrama::new(format!(
            "complex: la geometría {geom} tiene {} sitios (hay {} ligandos); el orden es arriba, abajo, izquierda, derecha, adelante, atrás",
            sitios.len(),
            ligandos.len()
        )));
    }

    let carga = match b.get("charge") {
        None => 0,
        Some(v) => entero(v, "charge").map_err(|e| mal_formado("complex", e))?,
    };

    let top = encabezado_q(c, b);
    let cx = 120.0_f64;
    let cy = top + 96.0;
    let largo = 60.0_f64;
    let trazo = c.pal.stroke_main.clone();

    for (&(ang_g, tipo), etiqueta) in sitios.iter().zip(ligandos.iter()) {
        let ang = ang_g.to_radians();
        let f = if tipo != "p" { 0.8 } else { 1.0 };
        let ux = ang.cos();
        let uy = -ang.sin();
        let ax = cx + ux * 13.0;
        let ay = cy + uy * 13.0;
        let bx = cx + ux * (largo * f - 12.0);
        let by = cy + uy * (largo * f - 12.0);
        let px = -uy;
        let py = ux;

        match tipo {
            "w" => {
                c.add(format!(
                    r#"<polygon points="{ax:.1},{ay:.1} {:.1},{:.1} {:.1},{:.1}" fill="{trazo}"/>"#,
                    bx + px * 4.0,
                    by + py * 4.0,
                    bx - px * 4.0,
                    by - py * 4.0
                ));
            }
            "h" => {
                for k in 1..8 {
                    let t = k as f64 / 7.0;
                    let hx = ax + (bx - ax) * t;
                    let hy = ay + (by - ay) * t;
                    let w = 0.6 + 3.4 * t;
                    c.add(format!(
                        r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{trazo}" stroke-width="1.1"/>"#,
                        hx + px * w,
                        hy + py * w,
                        hx - px * w,
                        hy - py * w
                    ));
                }
            }
            _ => {
                c.add(format!(
                    r#"<line x1="{ax:.1}" y1="{ay:.1}" x2="{bx:.1}" y2="{by:.1}" stroke="{trazo}" stroke-width="1.8"/>"#
                ));
            }
        }
        let etiq = etiqueta.split('^').next().unwrap_or("");
        tq(
            c,
            cx + ux * largo * f,
            cy + uy * largo * f + 4.0,
            etiq,
            11.0,
            500,
            "textMain",
            "middle",
            SANS,
            false,
        );
    }

    tq(
        c,
        cx,
        cy + 5.0,
        &metal,
        13.0,
        700,
        "textMain",
        "middle",
        SANS,
        false,
    );

    let blancos: BTreeSet<String> = match b.get("blank") {
        None | Some(Value::Null) | Some(Value::Bool(false)) => BTreeSet::new(),
        Some(Value::Bool(true)) => ["formula", "oxidation", "coordination", "d", "isomer"]
            .into_iter()
            .map(str::to_string)
            .collect(),
        Some(Value::Array(arr)) => arr.iter().map(valor_str).collect(),
        Some(Value::String(s)) => s.chars().map(|ch| ch.to_string()).collect(),
        Some(other) => {
            return Err(mal_formado(
                "complex",
                ErrorDiagrama::new(format!("blank: {other} no es iterable")),
            ));
        }
    };

    let lig_refs: Vec<&str> = ligandos.iter().map(String::as_str).collect();
    let oxidacion: i64 = match b.get("oxidation") {
        Some(v) => entero(v, "oxidation").map_err(|e| mal_formado("complex", e))?,
        None => {
            let carga_i32 = i32::try_from(carga)
                .map_err(|_| ErrorDiagrama::new("complex: charge fuera de rango"))?;
            i64::from(envolver_error(
                "complex",
                chem::oxidacion_metal(carga_i32, &lig_refs),
            )?)
        }
    };

    let mut datos = vec![
        (
            "Fórmula",
            formula_complejo(&metal, &ligandos, carga),
            blancos.contains("formula"),
        ),
        (
            "Estado de oxidación",
            format!("{metal}({})", romano(oxidacion)),
            blancos.contains("oxidation"),
        ),
        (
            "N.º de coordinación",
            ligandos.len().to_string(),
            blancos.contains("coordination"),
        ),
    ];

    if let Ok(ox_i32) = i32::try_from(oxidacion) {
        if let Ok(de) = chem::electrones_d(&metal, ox_i32) {
            datos.push(("Electrones d", format!("d^{de}"), blancos.contains("d")));
        }
    }

    if let Some(isom) = chem::isomero(&geom, &lig_refs) {
        datos.push(("Isómero", isom.to_string(), blancos.contains("isomer")));
    }

    let y = filas(c, 250.0, top + 46.0, &datos, 150.0);
    Ok((560.0, (top + 190.0).max(y)))
}

// --- Latimer y Frost ------------------------------------------------------------------------------------

pub(super) fn render_latimer(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let lt = envolver_error("latimer", chem::latimer(b))?;
    let ocultos: BTreeSet<usize> = match opt_lista(b, "blankPotentials", "blankPotentials")
        .map_err(|e| mal_formado("latimer", e))?
    {
        None => BTreeSet::new(),
        Some(arr) => {
            let mut set = BTreeSet::new();
            for (idx, v) in arr.iter().enumerate() {
                let n = entero(v, &format!("blankPotentials[{idx}]"))
                    .map_err(|e| mal_formado("latimer", e))?;
                if let Ok(u) = usize::try_from(n) {
                    set.insert(u);
                }
            }
            set
        }
    };

    let top = encabezado_q(c, b) + 28.0;
    let mut x = 0.0_f64;
    let y = top + 20.0;
    let mut posiciones: Vec<(f64, f64)> = Vec::with_capacity(lt.especies.len());

    for (i, especie) in lt.especies.iter().enumerate() {
        let ancho = ancho_formula(especie, 12.0);
        tq(
            c, x, y, especie, 12.0, 600, "textMain", "start", SANS, false,
        );
        c.t(
            x + ancho / 2.0,
            y - 18.0,
            &romano_signo(lt.oxidacion[i]),
            9.0,
            400,
            "textMuted",
            "middle",
            SANS,
        );
        posiciones.push((x, x + ancho));
        x += ancho;
        if let Some(&pot) = lt.potenciales.get(i) {
            let largo = 66.0_f64;
            c.linea(
                x + 6.0,
                y - 4.0,
                x + largo - 6.0,
                y - 4.0,
                "accentPrimary",
                1.5,
                Some("main"),
                "",
            );
            if ocultos.contains(&i) {
                caja_vacia(c, x + largo / 2.0, y - 18.0, 40.0, 13.0);
            } else {
                c.t(
                    x + largo / 2.0,
                    y - 12.0,
                    &coma(pot, 2),
                    9.5,
                    700,
                    "textMain",
                    "middle",
                    SANS,
                );
            }
            x += largo;
        }
    }

    let ancho_total = x;
    let y_arco = y + 12.0;
    let blanco_calc = booleano(b, "blankComputed", false);
    let pedidos_opt = opt_lista(b, "compute", "compute").map_err(|e| mal_formado("latimer", e))?;
    let pedidos = pedidos_opt.map(Vec::as_slice).unwrap_or(&[]);
    let mut rotulos: Vec<(f64, f64, f64)> = Vec::with_capacity(pedidos.len());
    let n_esp = lt.especies.len() as i64;

    for (k, par_val) in pedidos.iter().enumerate() {
        let par = par_val.as_array().ok_or_else(|| {
            mal_formado(
                "latimer",
                ErrorDiagrama::new(format!("compute[{k}]: tiene que ser una lista")),
            )
        })?;
        if par.len() < 2 {
            return Err(mal_formado(
                "latimer",
                ErrorDiagrama::new(format!("compute[{k}]: faltan dos índices")),
            ));
        }
        let ii =
            entero(&par[0], &format!("compute[{k}][0]")).map_err(|e| mal_formado("latimer", e))?;
        let jj =
            entero(&par[1], &format!("compute[{k}][1]")).map_err(|e| mal_formado("latimer", e))?;
        if ii < 0 || ii >= n_esp || jj < 0 || jj >= n_esp || ii == jj {
            return Err(ErrorDiagrama::new(format!(
                "latimer: compute[{k}] son dos índices distintos de species"
            )));
        }
        let a = ii.min(jj) as usize;
        let b_idx = ii.max(jj) as usize;
        let pot_calc = lt.potencial(a, b_idx);
        if !pot_calc.is_finite() {
            return Err(ErrorDiagrama::new(format!(
                "latimer: compute[{k}] produce un potencial fuera de rango finito"
            )));
        }
        let (Some(&(xa0, xa1)), Some(&(xb0, xb1))) = (posiciones.get(a), posiciones.get(b_idx))
        else {
            continue;
        };
        let xa = (xa0 + xa1) / 2.0;
        let xb = (xb0 + xb1) / 2.0;
        let hondo = 22.0 + 30.0 * k as f64;
        c.add(format!(
            r#"<path d="M {xa:.1} {y_arco:.1} Q {:.1} {:.1} {xb:.1} {y_arco:.1}" fill="none" stroke="{}" stroke-width="1.1" marker-end="url(#flecha-sub-{})"/>"#,
            (xa + xb) / 2.0,
            y_arco + 2.0 * hondo,
            c.pal.stroke_sub,
            c.sufijo
        ));
        rotulos.push(((xa + xb) / 2.0, y_arco + hondo + 13.0, pot_calc));
    }

    for &(x_r, y_r, e) in &rotulos {
        rotulo_q(
            c,
            x_r,
            y_r,
            "E°",
            Some(&format!("{} V", coma(e, 2))),
            blanco_calc,
            "middle",
            9.5,
        );
    }

    let mut y_fin = if !pedidos.is_empty() {
        y_arco + 22.0 + 30.0 * pedidos.len() as f64 + 10.0
    } else {
        y + 20.0
    };

    if booleano(b, "showDisproportionation", false) {
        let des = lt.desproporcionan();
        let texto = if des.is_empty() {
            "ninguna".to_string()
        } else {
            des.iter()
                .filter_map(|&k| lt.especies.get(k).map(String::as_str))
                .collect::<Vec<_>>()
                .join(", ")
        };
        rotulo_q(
            c,
            0.0,
            y_fin + 14.0,
            "Desproporcionan",
            Some(&texto),
            booleano(b, "blankDisproportionation", false),
            "start",
            10.0,
        );
        y_fin += 26.0;
    }

    Ok((ancho_total + 10.0, y_fin))
}

pub(super) fn render_frost(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let lt = envolver_error("frost", chem::latimer(b))?;
    let puntos: Vec<(f64, f64)> = lt.oxidacion.iter().copied().zip(lt.frost()).collect();
    if puntos
        .iter()
        .any(|&(ox, ne)| !(ox.is_finite() && ne.is_finite()))
    {
        return Err(ErrorDiagrama::new("frost: valores fuera de rango finito"));
    }

    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for &(ox, ne) in &puntos {
        min_x = min_x.min(ox);
        max_x = max_x.max(ox);
        min_y = min_y.min(ne);
        max_y = max_y.max(ne);
    }
    let dy = max_y - min_y;
    if !dy.is_finite() {
        return Err(ErrorDiagrama::new(
            "frost: rango vertical fuera de rango finito",
        ));
    }
    let margen = if (dy * 0.12) == 0.0 { 1.0 } else { dy * 0.12 };
    let xr = (min_x - 0.5, max_x + 0.5);
    let yr = (min_y - margen, max_y + margen);
    if !rango_ejes_valido(xr.0, xr.1) || !rango_ejes_valido(yr.0, yr.1) {
        return Err(ErrorDiagrama::new(
            "frost: rango de ejes fuera de límites finitos",
        ));
    }

    let top = encabezado_q(c, b);
    let (x0, y0, w, h) = (60.0_f64, top + 18.0, 440.0_f64, 250.0_f64);
    let ejes = Ejes::dibujar(
        c,
        EjesConfig {
            x0,
            y0,
            w,
            h,
            xr,
            yr,
            xlabel: "estado de oxidación",
            ylabel: "N·E° (V)",
            log: false,
            grilla: true,
            origen: true,
            ypaso: None,
        },
    );

    for &(ox, ne) in &puntos {
        if !(ejes.px(ox).is_finite() && ejes.py(ne).is_finite()) {
            return Err(ErrorDiagrama::new(
                "frost: proyección fuera de rango finito",
            ));
        }
    }

    let mut orden = puntos.clone();
    orden.sort_by(|a, b_pt| a.0.total_cmp(&b_pt.0).then_with(|| a.1.total_cmp(&b_pt.1)));
    ejes.curva(c, &orden, 0, 1.8, "strokeMain");

    let des: BTreeSet<usize> = if booleano(b, "showDisproportionation", false) {
        lt.desproporcionan().into_iter().collect()
    } else {
        BTreeSet::new()
    };
    let blanco = booleano(b, "blankLabels", false);
    for (k, &(ox, ne)) in puntos.iter().enumerate() {
        let x = ejes.px(ox);
        let y = ejes.py(ne);
        let relleno = if des.contains(&k) {
            c.pal.fill_cell.clone()
        } else {
            c.pal.stroke_main.clone()
        };
        c.add(format!(
            r#"<circle cx="{x:.1}" cy="{y:.1}" r="4" fill="{relleno}" stroke="{}" stroke-width="1.5"/>"#,
            c.pal.stroke_main
        ));
        if blanco {
            caja_vacia(c, x, y - 15.0, 44.0, 13.0);
        } else if let Some(esp) = lt.especies.get(k) {
            tq(
                c,
                x,
                y - 10.0,
                esp,
                10.0,
                600,
                "textMain",
                "middle",
                SANS,
                true,
            );
        }
    }

    if !des.is_empty() {
        for &k in &des {
            if let (Some(&(oa, na)), Some(&(ob, nb))) = (
                k.checked_sub(1).and_then(|idx| puntos.get(idx)),
                puntos.get(k + 1),
            ) {
                ejes.guia(c, oa, na, ob, nb, "3 3", "strokeSub");
            }
        }
        c.t(
            x0 + 8.0,
            y0 + 16.0,
            "○ desproporciona (queda por encima de la recta entre sus vecinas)",
            9.0,
            400,
            "textSub",
            "start",
            SANS,
        );
    }

    Ok((x0 + w + 10.0, y0 + h + 40.0))
}

// --- Born-Haber -----------------------------------------------------------------------------------------

pub(super) fn nivel_bh(c: &mut Lienzo, x1: f64, x2: f64, ye: f64, texto: &str, al_final: bool) {
    c.linea(x1, ye, x2, ye, "strokeMain", 1.6, None, "");
    if al_final {
        tq(
            c,
            x2 + 4.0,
            ye + 4.0,
            texto,
            10.0,
            400,
            "textMain",
            "start",
            SANS,
            false,
        );
    } else {
        tq(
            c,
            x1 + 2.0,
            ye - 5.0,
            texto,
            9.5,
            400,
            "textMain",
            "start",
            SANS,
            true,
        );
    }
}

pub(super) fn render_born_haber(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let bh = envolver_error("born_haber", chem::born_haber(b))?;

    let mut etiquetas = Vec::with_capacity(bh.pasos.len());
    let mut ocultos = BTreeSet::new();
    if let Some(Value::Array(steps_arr)) = b.get("steps") {
        for (i, p) in steps_arr.iter().enumerate() {
            if let Some(map) = p.as_object() {
                let lbl = map
                    .get("label")
                    .filter(|v| !v.is_null())
                    .map(valor_str)
                    .unwrap_or_default();
                etiquetas.push(lbl);
                if booleano(map, "blank", false) {
                    ocultos.insert(i);
                }
            } else {
                etiquetas.push(String::new());
            }
        }
    }
    while etiquetas.len() < bh.pasos.len() {
        etiquetas.push(String::new());
    }

    let mut niveles = Vec::with_capacity(bh.pasos.len() + 1);
    niveles.push(0.0_f64);
    for (_, dh) in &bh.pasos {
        let ult = niveles.last().copied().unwrap_or(0.0);
        let sig = ult + dh;
        if !sig.is_finite() {
            return Err(ErrorDiagrama::new(
                "born_haber: las energías acumuladas superan el rango finito",
            ));
        }
        niveles.push(sig);
    }

    let energia_red = bh.energia_red();
    if !energia_red.is_finite() || !bh.formacion.is_finite() {
        return Err(ErrorDiagrama::new(
            "born_haber: energías fuera de rango finito",
        ));
    }

    let mut lo = bh.formacion;
    let mut hi = bh.formacion;
    for &e in &niveles {
        lo = lo.min(e);
        hi = hi.max(e);
    }
    let span = hi - lo;
    if !span.is_finite() {
        return Err(ErrorDiagrama::new(
            "born_haber: rango de energías fuera de límites finitos",
        ));
    }

    let top = encabezado_q(c, b);
    let y0 = top + 20.0;
    let alto = 340.0_f64;
    let py = |e: f64| -> f64 {
        if span.abs() < 1e-12 {
            y0 + alto / 2.0
        } else {
            y0 + alto - (e - lo) / span * alto
        }
    };

    let x_inicio = 40.0_f64;
    let paso_x = 112.0_f64;
    let trazo = c.pal.stroke_main.clone();
    let acento = c.pal.accent_primary.clone();

    nivel_bh(
        c,
        x_inicio - 20.0,
        x_inicio + 60.0,
        py(0.0),
        &bh.inicio,
        false,
    );

    for (k, ((estado, dh), etiqueta)) in bh.pasos.iter().zip(etiquetas.iter()).enumerate() {
        let x = x_inicio + 60.0 + paso_x * k as f64;
        let e0 = niveles.get(k).copied().unwrap_or(0.0);
        let e1 = niveles.get(k + 1).copied().unwrap_or(0.0);
        let y_e0 = py(e0);
        let y_e1 = py(e1);
        c.add(format!(
            r#"<line x1="{x:.1}" y1="{y_e0:.1}" x2="{x:.1}" y2="{y_e1:.1}" stroke="{acento}" stroke-width="1.5" marker-end="url(#flecha-main-{})"/>"#,
            c.sufijo
        ));
        nivel_bh(c, x - 14.0, x + paso_x, y_e1, estado, false);
        let texto = if etiqueta.is_empty() {
            String::new()
        } else {
            format!("{etiqueta} ")
        };
        let y_texto = (y_e0 + y_e1) / 2.0 + 4.0;
        if ocultos.contains(&k) {
            let prefijo = format!("{texto}=");
            tq(
                c,
                x + 5.0,
                y_texto,
                &prefijo,
                9.0,
                700,
                "textMain",
                "start",
                SANS,
                true,
            );
            c.vacio(
                x + 6.0 + ancho_formula(&prefijo, 9.0),
                x + 50.0 + ancho_formula(&texto, 9.0),
                y_texto + 2.0,
            );
        } else {
            let signo = if *dh > 0.0 { "+" } else { "" };
            let lbl = format!("{texto}{signo}{}", fmt_g(Some(*dh), 4));
            tq(
                c,
                x + 5.0,
                y_texto,
                &lbl,
                9.0,
                700,
                "textMain",
                "start",
                SANS,
                true,
            );
        }
    }

    let x_red = x_inicio + 60.0 + paso_x * bh.pasos.len() as f64;
    let e_iones = niveles.last().copied().unwrap_or(0.0);
    let y_iones = py(e_iones);
    let y_form = py(bh.formacion);
    let y_cero = py(0.0);

    c.add(format!(
        r#"<line x1="{x_red:.1}" y1="{y_iones:.1}" x2="{x_red:.1}" y2="{y_form:.1}" stroke="{acento}" stroke-width="2" marker-end="url(#flecha-main-{})"/>"#,
        c.sufijo
    ));
    nivel_bh(c, x_inicio - 20.0, x_red + 20.0, y_form, &bh.producto, true);
    let u_str = format!("{} kJ/mol", fmt_g(Some(energia_red), 4));
    rotulo_q(
        c,
        x_red + 6.0,
        (y_iones + y_form) / 2.0,
        "U_red",
        Some(&u_str),
        booleano(b, "blankLattice", false),
        "start",
        10.0,
    );

    c.add(format!(
        r#"<line x1="{x_inicio:.1}" y1="{y_cero:.1}" x2="{x_inicio:.1}" y2="{y_form:.1}" stroke="{trazo}" stroke-width="1.3" stroke-dasharray="4 3" marker-end="url(#flecha-main-{})"/>"#,
        c.sufijo
    ));
    tq(
        c,
        x_inicio + 4.0,
        (y_cero + y_form) / 2.0,
        &format!("ΔH_f = {}", fmt_g(Some(bh.formacion), 4)),
        9.0,
        700,
        "textMain",
        "start",
        SANS,
        true,
    );
    c.t(
        0.0,
        y0 + alto + 24.0,
        "Energías en kJ/mol.",
        9.0,
        400,
        "textSub",
        "start",
        SANS,
    );

    Ok((x_red + 150.0, y0 + alto + 30.0))
}
