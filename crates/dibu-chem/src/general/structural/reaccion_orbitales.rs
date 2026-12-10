use super::*;

// --- 2. Reacción -----------------------------------------------------------------------------------------

pub(super) fn flecha_reaccion(s: &str) -> Option<&'static str> {
    match s {
        "->" | "→" => Some("forward"),
        "<=>" | "eq" | "⇌" => Some("equilibrium"),
        "<->" | "↔" => Some("resonance"),
        "=>" => Some("retro"),
        _ => None,
    }
}

pub(super) fn pieza_reaccion(
    c: &Lienzo,
    dato: &Value,
    i: usize,
) -> Result<(Lienzo, f64, f64), ErrorDiagrama> {
    let mut sub = c.sub_lienzo();
    let texto_opt = match dato {
        Value::Number(n) => Some(n.to_string()),
        Value::String(s) => Some(s.clone()),
        _ => None,
    };
    if let Some(texto) = texto_opt {
        if texto.trim() == "+" {
            sub.t(9.0, 5.0, "+", 16.0, 600, "textMain", "middle", SANS);
            return Ok((sub, 18.0, 0.0));
        }
        let w = tq(
            &mut sub, 0.0, 5.0, &texto, 13.0, 400, "textMain", "start", SANS, false,
        );
        return Ok((sub, w, 0.0));
    }
    let Some(map) = dato.as_object() else {
        return Err(ErrorDiagrama::new(format!(
            "reaction.steps[{i}]: una fórmula, '+', {{arrow: ...}} o una molécula"
        )));
    };
    if let Some(arrow_val) = map.get("arrow") {
        let arrow_str = valor_str(arrow_val);
        let Some(tipo) = flecha_reaccion(&arrow_str) else {
            return Err(ErrorDiagrama::new(format!(
                "reaction.steps[{i}].arrow: '{arrow_str}' (vale ->, <=>, <->, =>)"
            )));
        };
        let arriba = opt_texto(map, "above");
        let abajo = opt_texto(map, "below");
        let largo = 64.0_f64
            .max(ancho_formula(arriba.as_deref().unwrap_or(""), 10.0) + 16.0)
            .max(ancho_formula(abajo.as_deref().unwrap_or(""), 10.0) + 16.0);
        let (trazo, acento) = (c.pal.stroke_main.clone(), c.pal.accent_primary.clone());
        match tipo {
            "forward" => {
                sub.add(format!(
                    r#"<line x1="4" y1="0" x2="{:.1}" y2="0" stroke="{acento}" stroke-width="1.6" marker-end="url(#flecha-main-{})"/>"#,
                    largo - 4.0,
                    c.sufijo
                ));
            }
            "resonance" => {
                sub.add(format!(
                    r#"<line x1="6" y1="0" x2="{:.1}" y2="0" stroke="{acento}" stroke-width="1.6" marker-start="url(#flecha-main-{})" marker-end="url(#flecha-main-{})"/>"#,
                    largo - 6.0,
                    c.sufijo,
                    c.sufijo
                ));
            }
            "retro" => {
                for o in [-2.5_f64, 2.5_f64] {
                    sub.add(format!(
                        r#"<line x1="4" y1="{o}" x2="{:.1}" y2="{o}" stroke="{trazo}" stroke-width="1.3"/>"#,
                        largo - 10.0
                    ));
                }
                sub.add(format!(
                    r#"<path d="M {:.1} -7 L {:.1} 0 L {:.1} 7" fill="none" stroke="{trazo}" stroke-width="1.3"/>"#,
                    largo - 14.0,
                    largo - 4.0,
                    largo - 14.0
                ));
            }
            _ => {
                sub.add(format!(
                    r#"<path d="M 4 -3 L {:.1} -3 L {:.1} -8" fill="none" stroke="{acento}" stroke-width="1.5"/>"#,
                    largo - 4.0,
                    largo - 11.0
                ));
                sub.add(format!(
                    r#"<path d="M {:.1} 3 L 4 3 L 11 8" fill="none" stroke="{acento}" stroke-width="1.5"/>"#,
                    largo - 4.0
                ));
            }
        }
        if booleano(map, "blank", false) {
            caja_vacia(&mut sub, largo / 2.0, -16.0, 46.0, 14.0);
        } else if let Some(ref arr) = arriba {
            tq(
                &mut sub,
                largo / 2.0,
                -9.0,
                arr,
                10.0,
                400,
                "textSub",
                "middle",
                SANS,
                false,
            );
        }
        if let Some(ref ab) = abajo {
            tq(
                &mut sub,
                largo / 2.0,
                18.0,
                ab,
                10.0,
                400,
                "textSub",
                "middle",
                SANS,
                false,
            );
        }
        return Ok((sub, largo, 0.0));
    }
    if booleano(map, "blank", false)
        && !map.get("atoms").is_some_and(es_truthy_val)
        && !map.get("rings").is_some_and(es_truthy_val)
    {
        let ancho = opt_num(map, "width", &format!("reaction.steps[{i}].width"))?.unwrap_or(70.0);
        if !(ancho > 0.0 && ancho.is_finite()) {
            return Err(ErrorDiagrama::new(format!(
                "reaction: steps[{i}].width tiene que ser positivo"
            )));
        }
        caja_vacia(&mut sub, ancho / 2.0, 0.0, ancho, 26.0);
        return Ok((sub, ancho, 0.0));
    }
    if let Some(f_val) = map.get("formula") {
        let f_str = valor_str(f_val);
        let w = tq(
            &mut sub, 0.0, 5.0, &f_str, 13.0, 400, "textMain", "start", SANS, false,
        );
        return Ok((sub, w, 0.0));
    }
    let mut interior = c.sub_lienzo();
    let (w, h) = dibujar_molecula(&mut interior, map, &format!("reaction.steps[{i}]"))?;
    incrustar(&mut sub, &interior, 0.0, -h / 2.0);
    Ok((sub, w, h))
}

pub(super) fn render_reaction(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let Some(pasos) = b.get("steps").and_then(Value::as_array) else {
        return Err(ErrorDiagrama::new(
            "reaction: 'steps' es una lista de fórmulas, '+', flechas y moléculas",
        ));
    };
    if pasos.is_empty() {
        return Err(ErrorDiagrama::new(
            "reaction: 'steps' es una lista de fórmulas, '+', flechas y moléculas",
        ));
    }
    let top = encabezado_q(c, b);
    let maximo = opt_num(b, "maxWidth", "reaction.maxWidth")?.unwrap_or(640.0);
    if !(maximo > 0.0 && maximo.is_finite()) {
        return Err(ErrorDiagrama::new(
            "reaction: maxWidth tiene que ser positivo",
        ));
    }
    let mut piezas = Vec::with_capacity(pasos.len());
    for (i, p) in pasos.iter().enumerate() {
        piezas.push(pieza_reaccion(c, p, i)?);
    }
    let mut filas: Vec<Vec<(Lienzo, f64, f64)>> = vec![Vec::new()];
    let mut ancho_fila = 0.0_f64;
    for pieza in piezas {
        if filas.last().is_some_and(|f| !f.is_empty()) && ancho_fila + pieza.1 > maximo {
            filas.push(Vec::new());
            ancho_fila = 0.0;
        }
        ancho_fila += pieza.1 + 10.0;
        if let Some(ultima) = filas.last_mut() {
            ultima.push(pieza);
        }
    }
    let mut y = top;
    let mut ancho = 0.0_f64;
    for fila in filas {
        let alto = fila.iter().map(|p| p.2).fold(40.0_f64, f64::max);
        let centro = y + alto / 2.0;
        let mut x = 0.0_f64;
        for (sub, w, _h) in fila {
            if !x.is_finite() || !centro.is_finite() || !(x + w + 10.0).is_finite() {
                return Err(ErrorDiagrama::new(
                    "reaction: dimensiones del diagrama fuera de rango",
                ));
            }
            incrustar(c, &sub, x, centro);
            x += w + 10.0;
        }
        ancho = ancho.max(x);
        y += alto + 14.0;
        if !ancho.is_finite() || !y.is_finite() {
            return Err(ErrorDiagrama::new(
                "reaction: dimensiones del diagrama fuera de rango",
            ));
        }
    }
    Ok((ancho, y - 14.0))
}

// --- 3. TRePEV -------------------------------------------------------------------------------------------

pub(super) fn axe_sub(texto: &str) -> String {
    let mut out = String::with_capacity(texto.len() + 4);
    for ch in texto.chars() {
        if ch.is_ascii_digit() {
            out.push('_');
        }
        out.push(ch);
    }
    out
}

pub(super) fn lobulo(c: &mut Lienzo, x: f64, y: f64, ang: f64, largo: f64) {
    let (ux, uy) = (ang.cos(), -ang.sin());
    let (cx, cy) = (x + ux * (11.0 + largo * 0.5), y + uy * (11.0 + largo * 0.5));
    let grados = -ang.to_degrees();
    c.add(format!(
        r#"<ellipse cx="{cx:.1}" cy="{cy:.1}" rx="{:.1}" ry="{:.1}" fill="none" stroke="{}" stroke-width="1" transform="rotate({grados:.1} {cx:.1} {cy:.1})"/>"#,
        largo * 0.5,
        largo * 0.27,
        c.pal.stroke_sub
    ));
    for s in [-2.6_f64, 2.6_f64] {
        c.punto(
            cx + ux * 3.0 - uy * s,
            cy + uy * 3.0 + ux * s,
            "strokeMain",
            1.4,
        );
    }
}

/// Modelo resuelto (sin SVG) del diagrama `vsepr` (TRePEV).
#[derive(Debug, Clone)]
pub struct ModeloVsepr {
    pub central: String,
    pub ligandos: Vec<String>,
    pub geom: &'static crate::common::Geometria,
}

/// Resuelve geometría TRePEV, hibridación, ángulos y ligandos sin instanciar `Lienzo`.
pub fn resolver_vsepr(b: &Bloque) -> Result<ModeloVsepr, ErrorDiagrama> {
    let mut ligandos: Vec<String> = opt_lista(b, "ligands", "vsepr.ligands")?
        .map(|arr| arr.iter().map(valor_str).collect())
        .unwrap_or_default();
    let clave = match b.get("geometry") {
        None | Some(Value::Null) => {
            let lp_i64 = match b.get("lonePairs") {
                None | Some(Value::Null) => 0,
                Some(v) => entero(v, "vsepr.lonePairs")?,
            };
            usize::try_from(lp_i64)
                .ok()
                .and_then(|lp| por_pares(ligandos.len(), lp))
                .ok_or_else(|| {
                    ErrorDiagrama::new(format!(
                        "vsepr: {} ligandos y {} pares libres no forman una geometría conocida (o indicá geometry)",
                        ligandos.len(),
                        lp_i64
                    ))
                })?
                .to_string()
        }
        Some(v) => valor_str(v),
    };
    let geom = geometria(&clave).ok_or_else(|| {
        let disponibles: Vec<&str> = GEOMETRIAS.iter().map(|g| g.clave).collect();
        ErrorDiagrama::new(format!(
            "vsepr: geometry '{clave}' (valen {})",
            disponibles.join(", ")
        ))
    })?;
    if ligandos.is_empty() {
        ligandos = vec!["X".to_string(); geom.ligandos.len()];
    }
    if ligandos.len() != geom.ligandos.len() {
        return Err(ErrorDiagrama::new(format!(
            "vsepr: la geometría {} lleva {} ligandos (hay {})",
            geom.clave,
            geom.ligandos.len(),
            ligandos.len()
        )));
    }
    let central = b
        .get("central")
        .filter(|v| !v.is_null())
        .map(valor_str)
        .unwrap_or_else(|| "A".to_string());
    Ok(ModeloVsepr {
        central,
        ligandos,
        geom,
    })
}

pub(super) fn render_vsepr(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let modelo = resolver_vsepr(b)?;
    let geom = modelo.geom;
    let ligandos = modelo.ligandos;
    let central = modelo.central;
    let top = encabezado_q(c, b);
    let largo = 56.0_f64;
    let (cx, cy) = (130.0_f64, top + 84.0);
    let trazo = c.pal.stroke_main.clone();

    for &(ang_g, tipo) in geom.ligandos {
        let ang = ang_g.to_radians();
        let f = if tipo != "p" { 0.82 } else { 1.0 };
        let (ux, uy) = (ang.cos(), -ang.sin());
        let (ax, ay) = (cx + ux * 11.0, cy + uy * 11.0);
        let (bx, by) = (
            cx + ux * largo * f - ux * 9.0,
            cy + uy * largo * f - uy * 9.0,
        );
        let (px, py) = (-uy, ux);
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
                for k in 1..=7 {
                    let t = k as f64 / 7.0;
                    let (hx, hy) = (ax + (bx - ax) * t, ay + (by - ay) * t);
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
    }
    for (&(ang_g, tipo), etiqueta) in geom.ligandos.iter().zip(ligandos.iter()) {
        let ang = ang_g.to_radians();
        let f = if tipo != "p" { 0.82 } else { 1.0 };
        tq(
            c,
            cx + ang.cos() * largo * f,
            cy - ang.sin() * largo * f + 4.0,
            etiqueta,
            12.0,
            500,
            "textMain",
            "middle",
            SANS,
            false,
        );
    }
    for &ang_g in geom.pares_libres {
        lobulo(c, cx, cy, ang_g.to_radians(), 26.0);
    }
    tq(
        c,
        cx,
        cy + 4.5,
        &central,
        13.0,
        700,
        "textMain",
        "middle",
        SANS,
        false,
    );

    let todo_blanco = es_bool_true(b, "blank");
    let blancos: HashSet<String> = match b.get("blank") {
        Some(Value::Array(arr)) => arr.iter().map(valor_str).collect(),
        _ => HashSet::new(),
    };
    let (i, j) = geom.par_angulo;
    let diferencia = (geom.ligandos[j].0 - geom.ligandos[i].0 + 180.0).rem_euclid(360.0) - 180.0;
    if booleano(b, "showAngle", true) && diferencia.abs() < 179.0 {
        let a1 = geom.ligandos[i].0.to_radians();
        let a2 = (geom.ligandos[i].0 + diferencia).to_radians();
        let r = 26.0_f64;
        let (x1, y1) = (cx + a1.cos() * r, cy - a1.sin() * r);
        let (x2, y2) = (cx + a2.cos() * r, cy - a2.sin() * r);
        let sweep = if diferencia > 0.0 { 0 } else { 1 };
        c.add(format!(
            r#"<path d="M {x1:.1} {y1:.1} A 26 26 0 0 {sweep} {x2:.1} {y2:.1}" fill="none" stroke="{}" stroke-width="1" stroke-dasharray="2 2"/>"#,
            c.pal.stroke_sub
        ));
        let medio = a1 + (diferencia / 2.0).to_radians();
        let (tx, ty) = (cx + medio.cos() * (r + 15.0), cy - medio.sin() * (r + 15.0));
        if todo_blanco || blancos.contains("angle") {
            caja_vacia(c, tx, ty, 34.0, 13.0);
        } else {
            let ang_corto = geom.angulo.split(" y ").next().unwrap_or(geom.angulo);
            c.t(tx, ty + 3.5, ang_corto, 8.5, 400, "textSub", "middle", SANS);
        }
    }

    let filas = [
        ("Notación", geom.axe, "axe"),
        ("Geometría", geom.nombre, "name"),
        ("Ángulo", geom.angulo, "angle"),
        ("Hibridación", geom.hibridacion, "hybridization"),
    ];
    let x = 270.0_f64;
    let mut y = top + 50.0;
    let show_hyb = booleano(b, "showHybridization", true);
    for (etiqueta, valor, clave_b) in filas {
        if clave_b == "hybridization" && !show_hyb {
            continue;
        }
        c.t(
            x,
            y,
            &format!("{etiqueta}:"),
            10.5,
            700,
            "textMain",
            "start",
            SANS,
        );
        if todo_blanco || blancos.contains(clave_b) {
            c.vacio(x + 88.0, x + 200.0, y + 2.0);
        } else if clave_b == "axe" {
            tq(
                c,
                x + 88.0,
                y,
                &axe_sub(valor),
                10.5,
                400,
                "textMain",
                "start",
                SANS,
                false,
            );
        } else {
            c.t(x + 88.0, y, valor, 10.5, 400, "textMain", "start", SANS);
        }
        y += 22.0;
    }
    Ok((480.0, (top + 168.0).max(y)))
}

// --- 4. Orbitales ----------------------------------------------------------------------------------------

pub(super) fn render_orbitals(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let tipo = b
        .get("kind")
        .filter(|v| !v.is_null())
        .map(valor_str)
        .unwrap_or_else(|| "atomic".to_string());
    match tipo.as_str() {
        "atomic" => orbitales_atomicos(c, b),
        "molecular" => orbitales_moleculares(c, b),
        _ => Err(ErrorDiagrama::new(format!(
            "orbitals: kind '{tipo}' (vale atomic o molecular)"
        ))),
    }
}

pub(super) fn orbitales_atomicos(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let elem_val = b
        .get("element")
        .filter(|v| !v.is_null())
        .ok_or_else(|| ErrorDiagrama::new("orbitals: falta element (símbolo o número atómico)"))?;
    let carga_i64 = match b.get("charge") {
        None | Some(Value::Null) => 0,
        Some(v) => entero(v, "orbitals.charge")?,
    };
    let carga = i32::try_from(carga_i64)
        .map_err(|_| ErrorDiagrama::new("orbitals.charge: fuera de rango entero"))?;
    let conf = envolver_error("orbitals", chem::configuracion(elem_val, carga))?;
    let blanco = booleano(b, "blank", false);
    let use_core = booleano(b, "core", false);
    let nucleo = if use_core { conf.nucleo() } else { None };
    let subniveles: Vec<((u8, u8), u8)> = conf
        .ocupacion
        .iter()
        .copied()
        .filter(|(nl, _)| {
            nucleo
                .as_ref()
                .is_none_or(|(_, llenos)| !llenos.contains(nl))
        })
        .collect();
    let top = encabezado_q(c, b);
    let mut x = 0.0_f64;
    let mut y = top + 22.0;
    let mut ancho = 0.0_f64;
    if let Some((gas, _)) = &nucleo {
        c.r(0.0, y, 44.0, 22.0, "fillHeader", 1.2, 0.0);
        c.t(
            22.0,
            y + 15.0,
            &format!("[{gas}]"),
            11.0,
            700,
            "textMain",
            "middle",
            SANS,
        );
        x = 58.0;
    }
    let maximo = opt_num(b, "maxWidth", "orbitals.maxWidth")?.unwrap_or(600.0);
    for (nl, e) in subniveles {
        let n_cajas = usize::from(2 * nl.1 + 1);
        let w = n_cajas as f64 * 22.0;
        if x + w > maximo && x > 0.0 {
            x = 0.0;
            y += 52.0;
        }
        cajas(c, x, y, usize::from(e), n_cajas, 22.0, blanco);
        c.t(
            x + w / 2.0,
            y + 36.0,
            &chem::nombre_subnivel(nl),
            10.5,
            600,
            "textMain",
            "middle",
            SANS,
        );
        x += w + 14.0;
        ancho = ancho.max(x);
    }
    y += 58.0;
    let especie = format!("{}{}", conf.simbolo, carga_sup(i64::from(carga)));
    if booleano(b, "showConfig", true) {
        c.t(
            0.0,
            y,
            "Configuración:",
            10.5,
            700,
            "textMain",
            "start",
            SANS,
        );
        tq(
            c, 96.0, y, &especie, 10.5, 700, "textMain", "start", SANS, false,
        );
        if blanco || booleano(b, "blankConfig", false) {
            c.vacio(130.0, 430.0, y + 2.0);
        } else {
            c.t(
                130.0,
                y,
                &conf.texto(use_core),
                10.5,
                400,
                "textMain",
                "start",
                SANS,
            );
        }
        y += 20.0;
    }
    if booleano(b, "showUnpaired", false) {
        let ocultar = blanco || booleano(b, "blankUnpaired", false);
        let valor = if ocultar {
            None
        } else {
            Some(conf.desapareados().to_string())
        };
        rotulo_q(
            c,
            0.0,
            y,
            "Electrones desapareados",
            valor.as_deref(),
            ocultar,
            "start",
            10.5,
        );
        y += 20.0;
    }
    Ok((ancho.max(440.0), y))
}

pub(super) fn nombre_om(c: &mut Lienzo, x: f64, y: f64, nombre: &str) {
    let mut chars = nombre.chars();
    let letra = chars.next().unwrap_or('?');
    let resto: String = chars.collect();
    let estrella = resto.starts_with('*');
    let origen = resto.trim_start_matches('*');
    let texto = format!("{letra}{}_{{{origen}}}", if estrella { "^*" } else { "" });
    tq(c, x, y, &texto, 10.0, 400, "textSub", "middle", SANS, false);
}

pub(super) struct PuntoOA<'a> {
    pub(super) es_izq: bool,
    pub(super) orb: &'a str,
    pub(super) x0: f64,
    pub(super) x1: f64,
    pub(super) y: f64,
}

pub(super) fn orbitales_moleculares(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let atomos_val = b
        .get("atoms")
        .filter(|v| es_truthy_val(v))
        .or_else(|| b.get("molecule").filter(|v| es_truthy_val(v)))
        .ok_or_else(|| {
            ErrorDiagrama::new("orbitals: kind molecular necesita atoms: [O, O] (o molecule: O)")
        })?;
    let carga_i64 = match b.get("charge") {
        None | Some(Value::Null) => 0,
        Some(v) => entero(v, "orbitals.charge")?,
    };
    let carga = i32::try_from(carga_i64)
        .map_err(|_| ErrorDiagrama::new("orbitals.charge: fuera de rango entero"))?;
    let om = envolver_error("orbitals", chem::orbitales_moleculares(atomos_val, carga))?;
    let top = encabezado_q(c, b);
    let (ref izq, ref der) = om.atomos;
    let en_izq = chem::electronegatividad(izq);
    let en_der = chem::electronegatividad(der);
    let (desp_izq, desp_der) = if en_izq != en_der {
        if en_izq > en_der {
            (16.0, 0.0)
        } else {
            (0.0, 16.0)
        }
    } else {
        (0.0, 0.0)
    };
    let paso = 44.0_f64;
    let alto = paso * (om.niveles.len() + 1) as f64;
    let base = top + 30.0 + alto;
    let y_om = |nombre: &str| -> f64 {
        om.niveles
            .iter()
            .position(|n| n.nombre == nombre)
            .map_or(base, |i| base - paso * (i + 1) as f64)
    };
    let (xa, xm, xb) = (40.0_f64, 230.0_f64, 420.0_f64);
    let vacio = booleano(b, "blankElectrons", false);
    let lado = 20.0_f64;
    let orbitales_at: Vec<(&str, usize, f64)> = if om.capa == 1 {
        vec![("1s", 1, (y_om("σ1s") + y_om("σ*1s")) / 2.0)]
    } else {
        let y2s = (y_om("σ2s") + y_om("σ*2s")) / 2.0;
        let y2p = (y_om("π2p").min(y_om("σ2p")) + y_om("π*2p")) / 2.0;
        vec![("2s", 1, y2s), ("2p", 3, y2p)]
    };

    let mut puntos_at: Vec<PuntoOA<'_>> = Vec::new();
    for (lado_x, atomo, desp, es_izq) in [
        (xa, izq.as_str(), desp_izq, true),
        (xb, der.as_str(), desp_der, false),
    ] {
        let conf = envolver_error(
            "orbitals",
            chem::configuracion(&Value::String(atomo.to_string()), 0),
        )?;
        for &(orb, n_cajas, y_base) in &orbitales_at {
            let y = y_base + desp;
            let n_num = orb
                .chars()
                .next()
                .and_then(|ch| ch.to_digit(10))
                .unwrap_or(1) as u8;
            let l_num = orb
                .chars()
                .nth(1)
                .and_then(|ch| chem::LETRAS.find(ch))
                .unwrap_or(0) as u8;
            let electrones = usize::from(conf.ocupacion_de((n_num, l_num)));
            let ancho = n_cajas as f64 * lado;
            let x0 = if es_izq {
                lado_x
            } else {
                lado_x - ancho + lado * 3.0
            };
            cajas(c, x0, y - lado / 2.0, electrones, n_cajas, lado, false);
            tq(
                c,
                x0 + ancho / 2.0,
                y + lado / 2.0 + 13.0,
                orb,
                9.5,
                400,
                "textSub",
                "middle",
                SANS,
                false,
            );
            puntos_at.push(PuntoOA {
                es_izq,
                orb,
                x0,
                x1: x0 + ancho,
                y,
            });
        }
        tq(
            c,
            lado_x + lado * 1.5,
            top + 16.0,
            atomo,
            12.0,
            700,
            "textMain",
            "middle",
            SANS,
            false,
        );
    }

    let mut nombre_molecula = if izq == der {
        format!("{izq}2")
    } else {
        format!("{izq}{der}")
    };
    nombre_molecula.push_str(&carga_sup(i64::from(om.carga)));
    tq(
        c,
        xm + lado,
        top + 16.0,
        &nombre_molecula,
        12.0,
        700,
        "textMain",
        "middle",
        SANS,
        false,
    );

    for nivel in &om.niveles {
        let y = y_om(nivel.nombre);
        let ancho = nivel.degenerado as f64 * lado;
        let x0 = xm + lado - ancho / 2.0;
        cajas(
            c,
            x0,
            y - lado / 2.0,
            nivel.electrones,
            nivel.degenerado,
            lado,
            vacio,
        );
        nombre_om(c, x0 + ancho / 2.0, y + lado / 2.0 + 11.0, nivel.nombre);
        for p_oa in &puntos_at {
            if p_oa.orb != nivel.origen {
                continue;
            }
            if p_oa.es_izq {
                c.linea(
                    p_oa.x1 + 2.0,
                    p_oa.y,
                    x0 - 2.0,
                    y,
                    "strokeMuted",
                    0.8,
                    None,
                    "3 3",
                );
            } else {
                c.linea(
                    p_oa.x0 - 2.0,
                    p_oa.y,
                    x0 + ancho + 2.0,
                    y,
                    "strokeMuted",
                    0.8,
                    None,
                    "3 3",
                );
            }
        }
    }

    c.add(format!(
        r#"<line x1="{:.1}" y1="{base:.1}" x2="{:.1}" y2="{:.1}" stroke="{}" stroke-width="1.2" marker-end="url(#flecha-sub-{})"/>"#,
        xa - 18.0,
        xa - 18.0,
        top + 30.0,
        c.pal.stroke_sub,
        c.sufijo
    ));
    c.add(format!(
        r#"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="{}" fill="{}" transform="rotate(-90 {:.1} {:.1})">Energía</text>"#,
        xa - 24.0,
        (base + top) / 2.0,
        c.font_sans(),
        fmt_num_clean(c.font_size(10.0)),
        c.pal.text_sub,
        xa - 24.0,
        (base + top) / 2.0
    ));

    let mut y = base + 26.0;
    let blanco = es_bool_true(b, "blank");
    let orden = om.orden_enlace();
    let texto_orden = if (orden - orden.round()).abs() < 1e-12 {
        format!("{}", orden.round() as i64)
    } else {
        coma(orden, 1)
    };
    let ocultar_orden = blanco || booleano(b, "blankBondOrder", false);
    rotulo_q(
        c,
        0.0,
        y,
        "Orden de enlace",
        Some(&texto_orden),
        ocultar_orden,
        "start",
        10.5,
    );
    y += 20.0;
    if booleano(b, "blankMagnetism", false) || blanco {
        c.t(0.0, y, "Magnetismo:", 10.5, 700, "textMain", "start", SANS);
        c.vacio(84.0, 220.0, y + 2.0);
    } else {
        c.t(
            0.0,
            y,
            &format!(
                "Magnetismo: {} ({} e⁻ desapareados)",
                om.magnetismo(),
                om.desapareados()
            ),
            10.5,
            700,
            "textMain",
            "start",
            SANS,
        );
    }
    y += 8.0;
    Ok((xb + lado * 3.0 + 10.0, y))
}
