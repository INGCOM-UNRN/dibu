use super::*;

// --- Escalera (PLC) ------------------------------------------------------------------------

pub(super) const CONTACTOS: &[&str] = &["no", "nc", "p", "n"];
pub(super) const SALIDAS: &[&str] = &["coil", "set", "reset", "ncoil"];
pub(super) const CAJAS: &[&str] = &["ton", "tof", "tp", "ctu", "ctd"];
pub(super) const FILA: f64 = 58.0;
pub(super) const CONTACTO: f64 = 64.0;
pub(super) const CAJA_W: f64 = 96.0;
pub(super) const CAJA_H: f64 = 48.0;

pub(super) fn clase_ladder(e: &Bloque) -> Result<(&'static str, String), ErrorDiagrama> {
    if let Some(v) = e
        .get("no")
        .or_else(|| e.get("na"))
        .or_else(|| e.get("false"))
    {
        return Ok(("no", valor_str(v)));
    }
    for &k in CONTACTOS.iter().chain(SALIDAS).chain(CAJAS) {
        if let Some(v) = e.get(k) {
            return Ok((k, valor_str(v)));
        }
    }
    if e.contains_key("or") {
        return Ok(("or", String::new()));
    }
    Err(ErrorDiagrama::new(
        "ladder: elemento desconocido (valen no, nc, p, n, coil, set, reset, ncoil, ton, tof, tp, ctu, ctd y or)",
    ))
}

pub(super) fn medir_escalon(serie: &[Value]) -> Result<Punto, ErrorDiagrama> {
    let mut ancho = 0.0;
    let mut alto = FILA;
    for item in serie {
        let Some(e) = item.as_object() else {
            return Err(ErrorDiagrama::new(
                "ladder: cada elemento tiene que ser un objeto",
            ));
        };
        let (k, _) = clase_ladder(e)?;
        if k == "or" {
            let Some(arr) = e["or"].as_array() else {
                return Err(ErrorDiagrama::new(
                    "ladder: 'or' tiene que ser una lista de ramas",
                ));
            };
            let mut max_w = 0.0_f64;
            let mut sum_h = 0.0_f64;
            for r in arr {
                let Some(ra) = r.as_array() else {
                    return Err(ErrorDiagrama::new(
                        "ladder: cada rama de 'or' tiene que ser una lista",
                    ));
                };
                let (rw, rh) = medir_escalon(ra)?;
                max_w = max_w.max(rw);
                sum_h += rh;
            }
            ancho += max_w + 24.0;
            alto = alto.max(sum_h);
        } else if CAJAS.contains(&k) {
            ancho += CAJA_W + 24.0;
            alto = alto.max(CAJA_H + 30.0);
        } else {
            ancho += CONTACTO;
        }
    }
    Ok((ancho, alto))
}

pub(super) fn dibujar_simbolo(
    c: &mut Lienzo,
    e: &Bloque,
    x: f64,
    y: f64,
    w: f64,
) -> Result<(), ErrorDiagrama> {
    let (k, tag) = clase_ladder(e)?;
    let cx = x + w / 2.0;
    let blank = bool_opt(e, "blank", false);
    if blank {
        c.linea(x, y, cx - 14.0, y, "strokeMain", 1.5, None, "");
        c.linea(cx + 14.0, y, x + w, y, "strokeMain", 1.5, None, "");
        c.add(format!(
            r#"<rect x="{:.1}" y="{:.1}" width="28" height="26" fill="none" stroke="{}" stroke-width="1.2" stroke-dasharray="3 2"/>"#,
            cx - 14.0, y - 13.0, c.pal.stroke_muted
        ));
    } else if CONTACTOS.contains(&k) {
        c.linea(x, y, cx - 6.0, y, "strokeMain", 1.5, None, "");
        c.linea(cx + 6.0, y, x + w, y, "strokeMain", 1.5, None, "");
        for dx in [-6.0, 6.0] {
            c.linea(
                cx + dx,
                y - 11.0,
                cx + dx,
                y + 11.0,
                "strokeMain",
                2.0,
                None,
                "",
            );
        }
        if k == "nc" {
            c.linea(
                cx - 9.0,
                y + 10.0,
                cx + 9.0,
                y - 10.0,
                "strokeMain",
                1.5,
                None,
                "",
            );
        } else if matches!(k, "p" | "n") {
            c.t(
                cx,
                y + 4.0,
                &k.to_uppercase(),
                9.0,
                700,
                "textMain",
                "middle",
                MONO,
            );
        }
    } else if SALIDAS.contains(&k) {
        c.linea(x, y, cx - 11.0, y, "strokeMain", 1.5, None, "");
        c.linea(cx + 11.0, y, x + w, y, "strokeMain", 1.5, None, "");
        c.add(format!(
            r#"<path d="M {:.1} {:.1} A 12 12 0 0 0 {:.1} {:.1} M {:.1} {:.1} A 12 12 0 0 1 {:.1} {:.1}" fill="none" stroke="{}" stroke-width="2"/>"#,
            cx - 6.0, y - 11.0, cx - 6.0, y + 11.0,
            cx + 6.0, y - 11.0, cx + 6.0, y + 11.0,
            c.pal.stroke_main
        ));
        let letra = match k {
            "set" => Some("S"),
            "reset" => Some("R"),
            "ncoil" => Some("/"),
            _ => None,
        };
        if let Some(l) = letra {
            c.t(cx, y + 4.0, l, 10.0, 700, "textMain", "middle", MONO);
        }
    } else {
        let bx = x + 12.0;
        c.linea(x, y, bx, y, "strokeMain", 1.5, None, "");
        c.linea(bx + CAJA_W, y, x + w, y, "strokeMain", 1.5, None, "");
        c.r(bx, y - 14.0, CAJA_W, CAJA_H, "fillCell", 1.6, 0.0);
        c.t(
            bx + CAJA_W / 2.0,
            y + 2.0,
            &k.to_uppercase(),
            11.0,
            700,
            "textMain",
            "middle",
            MONO,
        );
        if let Some(preset) = e.get("preset").filter(|v| !v.is_null()) {
            let pref = if matches!(k, "ton" | "tof" | "tp") {
                "PT"
            } else {
                "PV"
            };
            c.t(
                bx + 6.0,
                y + 26.0,
                &format!("{pref} {}", valor_str(preset)),
                9.0,
                400,
                "textSub",
                "start",
                MONO,
            );
        }
    }
    if !CAJAS.contains(&k) || blank {
        if !tag.is_empty() {
            c.t(cx, y - 16.0, &tag, 10.0, 700, "textMain", "middle", MONO);
        }
        if let Some(lbl) = str_opt(e, "label") {
            c.t(cx, y + 26.0, lbl, 9.0, 400, "textMuted", "middle", SANS);
        }
    } else {
        c.t(
            x + 12.0 + CAJA_W / 2.0,
            y - 20.0,
            &tag,
            10.0,
            700,
            "textMain",
            "middle",
            MONO,
        );
        if let Some(lbl) = str_opt(e, "label") {
            c.t(
                x + 12.0 + CAJA_W / 2.0,
                y + CAJA_H + 2.0,
                lbl,
                9.0,
                400,
                "textMuted",
                "middle",
                SANS,
            );
        }
    }
    Ok(())
}

pub(super) fn dibujar_serie(
    c: &mut Lienzo,
    serie: &[Value],
    mut x: f64,
    y: f64,
    mut ancho: f64,
) -> Result<(), ErrorDiagrama> {
    for item in serie {
        let e = item
            .as_object()
            .ok_or_else(|| ErrorDiagrama::new("ladder: cada elemento tiene que ser un objeto"))?;
        let (k, _) = clase_ladder(e)?;
        if k == "or" {
            let arr = e["or"]
                .as_array()
                .ok_or_else(|| ErrorDiagrama::new("ladder: 'or' requiere una lista de ramas"))?;
            let mut ramas = Vec::with_capacity(arr.len());
            for r in arr {
                let ra = r
                    .as_array()
                    .ok_or_else(|| ErrorDiagrama::new("ladder: cada rama de 'or' es una lista"))?;
                ramas.push((ra.as_slice(), medir_escalon(ra)?));
            }
            let w = ramas.iter().map(|(_, m)| m.0).fold(0.0_f64, f64::max) + 24.0;
            let mut yy = y;
            let mut ys = Vec::with_capacity(ramas.len());
            for (rama, (_, rh)) in ramas {
                c.linea(x, yy, x + 12.0, yy, "strokeMain", 1.5, None, "");
                dibujar_serie(c, rama, x + 12.0, yy, w - 24.0)?;
                c.linea(x + w - 12.0, yy, x + w, yy, "strokeMain", 1.5, None, "");
                ys.push(yy);
                yy += rh;
            }
            if let (Some(&y0), Some(&y1)) = (ys.first(), ys.last()) {
                c.linea(x, y0, x, y1, "strokeMain", 1.5, None, "");
                c.linea(x + w, y0, x + w, y1, "strokeMain", 1.5, None, "");
            }
            x += w;
            ancho -= w;
        } else {
            let w = if CAJAS.contains(&k) {
                CAJA_W + 24.0
            } else {
                CONTACTO
            };
            dibujar_simbolo(c, e, x, y, w)?;
            x += w;
            ancho -= w;
        }
    }
    if ancho > 0.5 {
        c.linea(x, y, x + ancho, y, "strokeMain", 1.5, None, "");
    }
    Ok(())
}

pub fn render_ladder(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let Some(escalones) = b.get("rungs").and_then(Value::as_array) else {
        return Err(ErrorDiagrama::new(
            "ladder: 'rungs' tiene que ser una lista de escalones con logic",
        ));
    };
    if escalones.is_empty() {
        return Err(ErrorDiagrama::new(
            "ladder: 'rungs' tiene que ser una lista de escalones con logic",
        ));
    }
    let mut partes = Vec::with_capacity(escalones.len());
    for (i, rv) in escalones.iter().enumerate() {
        let Some(r) = rv.as_object() else {
            return Err(ErrorDiagrama::new(format!(
                "rungs[{i}].logic: tiene que ser una lista de elementos"
            )));
        };
        let Some(logica) = r.get("logic").and_then(Value::as_array) else {
            return Err(ErrorDiagrama::new(format!(
                "rungs[{i}].logic: tiene que ser una lista de elementos"
            )));
        };
        if logica.is_empty() {
            return Err(ErrorDiagrama::new(format!(
                "rungs[{i}].logic: tiene que ser una lista de elementos"
            )));
        }
        let mut corte = logica.len();
        while corte > 0 {
            let obj = logica[corte - 1]
                .as_object()
                .ok_or_else(|| ErrorDiagrama::new("ladder: elemento inválido"))?;
            let (k, _) = clase_ladder(obj)?;
            if SALIDAS.contains(&k) || CAJAS.contains(&k) {
                corte -= 1;
            } else {
                break;
            }
        }
        if corte == logica.len() {
            return Err(ErrorDiagrama::new(format!(
                "rungs[{i}]: el escalón tiene que terminar en una salida (coil, set, reset, un temporizador o un contador)"
            )));
        }
        if corte == 0 {
            return Err(ErrorDiagrama::new(format!(
                "rungs[{i}]: el escalón necesita al menos un contacto antes de la salida"
            )));
        }
        let entradas = &logica[..corte];
        let salidas = &logica[corte..];
        let me = medir_escalon(entradas)?;
        let ms = medir_escalon(salidas)?;
        partes.push((r, entradas, salidas, me, ms));
    }
    let ancho_util = partes
        .iter()
        .map(|(_, _, _, me, ms)| me.0 + ms.0)
        .fold(0.0_f64, f64::max)
        + 40.0;
    let top = encabezado(c, b, "") + 8.0;
    let (x_izq, x_der) = (30.0, 30.0 + ancho_util);
    let mut y = top;
    for (idx, (r, entradas, salidas, me, ms)) in partes.into_iter().enumerate() {
        if let Some(com) = str_opt(r, "comment") {
            c.t(
                x_izq + 6.0,
                y + 12.0,
                com,
                9.5,
                400,
                "textMuted",
                "start",
                SANS,
            );
            y += 16.0;
        }
        let linea_y = y + 26.0;
        c.t(
            x_izq - 10.0,
            linea_y + 4.0,
            &(idx + 1).to_string(),
            10.0,
            700,
            "textSub",
            "end",
            MONO,
        );
        dibujar_serie(c, entradas, x_izq, linea_y, x_der - x_izq - ms.0)?;
        dibujar_serie(c, salidas, x_der - ms.0, linea_y, ms.0)?;
        y += me.1.max(ms.1) + 6.0;
    }
    c.linea(x_izq, top, x_izq, y, "strokeMain", 3.0, None, "");
    c.linea(x_der, top, x_der, y, "strokeMain", 3.0, None, "");
    Ok((x_der + 10.0, y + 4.0))
}

// --- GRAFCET -------------------------------------------------------------------------------

pub(super) const ETAPA: f64 = 34.0;
pub(super) const ENLACE: f64 = 18.0;

pub(super) fn medir_grafcet(
    seq: &[Value],
    tip: &dibu_core::Tipografia,
) -> Result<(f64, f64, f64), ErrorDiagrama> {
    let (mut izq, mut der, mut alto) = (ETAPA / 2.0, ETAPA / 2.0, 0.0);
    for (i, item) in seq.iter().enumerate() {
        if i > 0 {
            alto += ENLACE;
        }
        let Some(e) = item.as_object() else {
            return Err(ErrorDiagrama::new("grafcet: elemento inválido"));
        };
        if e.contains_key("step") {
            let acciones = e.get("actions").and_then(Value::as_array);
            let ancho_acc: f64 = match acciones {
                Some(arr) if !arr.is_empty() => {
                    arr.iter()
                        .map(|a| (tip.ancho_texto(&valor_str(a), 10.0) + 18.0).max(70.0))
                        .sum::<f64>()
                        + 24.0
                }
                _ => 0.0,
            };
            der = der.max(ETAPA / 2.0 + ancho_acc);
            alto += ETAPA;
        } else if e.contains_key("transition") {
            let txt = valor_str(&e["transition"]);
            let base = if txt.is_empty() { "XXXXXXXX" } else { &txt };
            der = der.max(18.0 + tip.ancho_texto(base, 10.0));
            alto += 4.0;
        } else if e.contains_key("or") || e.contains_key("and") {
            let doble = e.contains_key("and");
            let ramas_v = e
                .get("or")
                .or_else(|| e.get("and"))
                .and_then(Value::as_array)
                .ok_or_else(|| ErrorDiagrama::new("grafcet: or/and requiere una lista de ramas"))?;
            if ramas_v.is_empty() {
                return Err(ErrorDiagrama::new(
                    "grafcet: or/and requiere al menos una rama",
                ));
            }
            let mut medidas = Vec::with_capacity(ramas_v.len());
            for r in ramas_v {
                let ra = r
                    .as_array()
                    .ok_or_else(|| ErrorDiagrama::new("grafcet: rama inválida"))?;
                medidas.push(medir_grafcet(ra, tip)?);
            }
            let ancho_total: f64 = medidas.iter().map(|(l, r, _)| l + r).sum::<f64>()
                + 30.0 * medidas.len().saturating_sub(1) as f64;
            if let Some(&(l0, _, _)) = medidas.first() {
                izq = izq.max(l0);
                der = der.max(ancho_total - l0);
            }
            let max_h = medidas.iter().map(|(_, _, h)| *h).fold(0.0_f64, f64::max);
            alto += max_h + 2.0 * if doble { 12.0 } else { 6.0 };
        } else {
            return Err(ErrorDiagrama::new(
                "grafcet: elemento desconocido (step, transition, or, and)",
            ));
        }
    }
    Ok((izq, der, alto))
}

pub(super) fn dibujar_grafcet(
    c: &mut Lienzo,
    seq: &[Value],
    x: f64,
    mut y: f64,
) -> Result<f64, ErrorDiagrama> {
    for (i, item) in seq.iter().enumerate() {
        if i > 0 {
            c.linea(x, y, x, y + ENLACE, "strokeMain", 1.5, None, "");
            y += ENLACE;
        }
        let e = item
            .as_object()
            .ok_or_else(|| ErrorDiagrama::new("grafcet: cada elemento tiene que ser un objeto"))?;
        if e.contains_key("step") {
            let s = ETAPA;
            c.r(x - s / 2.0, y, s, s, "fillCell", 1.6, 0.0);
            if bool_opt(e, "initial", false) {
                c.add(format!(
                    r#"<rect x="{:.1}" y="{:.1}" width="{}" height="{}" fill="none" stroke="{}" stroke-width="1.2"/>"#,
                    x - s / 2.0 + 4.0, y + 4.0, (s - 8.0) as i64, (s - 8.0) as i64, c.pal.stroke_main
                ));
            }
            if bool_opt(e, "blank", false) {
                c.vacio(x - 8.0, x + 8.0, y + s / 2.0 + 6.0);
            } else {
                c.t(
                    x,
                    y + s / 2.0 + 4.0,
                    &valor_str(&e["step"]),
                    11.0,
                    700,
                    "textMain",
                    "middle",
                    MONO,
                );
            }
            let mut ax = x + s / 2.0;
            if let Some(acciones) = e.get("actions").and_then(Value::as_array) {
                if !acciones.is_empty() {
                    c.linea(
                        ax,
                        y + s / 2.0,
                        ax + 24.0,
                        y + s / 2.0,
                        "strokeMain",
                        1.2,
                        None,
                        "",
                    );
                    ax += 24.0;
                    for av in acciones {
                        let accion = valor_str(av);
                        let w = (c.ancho_texto(&accion, 10.0) + 18.0).max(70.0);
                        c.r(ax, y + 4.0, w, s - 8.0, "fillCell", 1.2, 0.0);
                        if accion.is_empty() {
                            c.vacio(ax + 8.0, ax + w - 8.0, y + s / 2.0 + 5.0);
                        } else {
                            c.t(
                                ax + w / 2.0,
                                y + s / 2.0 + 4.0,
                                &accion,
                                10.0,
                                400,
                                "textMain",
                                "middle",
                                MONO,
                            );
                        }
                        ax += w;
                    }
                }
            }
            y += s;
        } else if e.contains_key("transition") {
            c.linea(
                x - 10.0,
                y + 2.0,
                x + 10.0,
                y + 2.0,
                "strokeMain",
                3.0,
                None,
                "",
            );
            let texto = valor_str(&e["transition"]);
            if bool_opt(e, "blank", false) || texto.is_empty() {
                c.vacio(x + 16.0, x + 90.0, y + 6.0);
            } else {
                c.t(
                    x + 16.0,
                    y + 6.0,
                    &texto,
                    10.0,
                    400,
                    "textMain",
                    "start",
                    MONO,
                );
            }
            y += 4.0;
        } else {
            let doble = e.contains_key("and");
            let ramas = e
                .get("or")
                .or_else(|| e.get("and"))
                .and_then(Value::as_array)
                .ok_or_else(|| ErrorDiagrama::new("grafcet: or/and requiere una lista de ramas"))?;
            if ramas.is_empty() {
                return Err(ErrorDiagrama::new(
                    "grafcet: or/and requiere al menos una rama",
                ));
            }
            let mut medidas = Vec::with_capacity(ramas.len());
            for r in ramas {
                let ra = r
                    .as_array()
                    .ok_or_else(|| ErrorDiagrama::new("grafcet: cada rama debe ser una lista"))?;
                medidas.push(medir_grafcet(ra, &c.typography)?);
            }
            let mut ejes = Vec::with_capacity(ramas.len());
            let mut cx = x;
            for (k, &(l, _, _)) in medidas.iter().enumerate() {
                if k > 0 {
                    cx += medidas[k - 1].1 + 30.0 + l;
                }
                ejes.push(cx);
            }
            let sep = if doble { 12.0 } else { 6.0 };
            let x_fin = ejes.last().copied().unwrap_or(ejes[0]);
            let barra = |c: &mut Lienzo, yb: f64| {
                let dys: &[f64] = if doble { &[-2.0, 2.0] } else { &[0.0] };
                for &dy in dys {
                    c.linea(
                        ejes[0],
                        yb + dy,
                        x_fin,
                        yb + dy,
                        "strokeMain",
                        1.5,
                        None,
                        "",
                    );
                }
            };
            barra(c, y);
            let mut fines = Vec::with_capacity(ramas.len());
            for (&ex, rama) in ejes.iter().zip(ramas.iter()) {
                c.linea(ex, y, ex, y + sep, "strokeMain", 1.5, None, "");
                let ra = rama
                    .as_array()
                    .ok_or_else(|| ErrorDiagrama::new("grafcet: cada rama debe ser una lista"))?;
                fines.push(dibujar_grafcet(c, ra, ex, y + sep)?);
            }
            let y_fin = fines.iter().copied().fold(0.0_f64, f64::max) + sep;
            for (&ex, &f) in ejes.iter().zip(fines.iter()) {
                c.linea(ex, f, ex, y_fin, "strokeMain", 1.5, None, "");
            }
            barra(c, y_fin);
            y = y_fin;
        }
    }
    Ok(y)
}

pub fn render_grafcet(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let Some(seq) = b.get("steps").and_then(Value::as_array) else {
        return Err(ErrorDiagrama::new(
            "grafcet: 'steps' tiene que ser una lista de step, transition, or y and",
        ));
    };
    if seq.is_empty() {
        return Err(ErrorDiagrama::new(
            "grafcet: 'steps' tiene que ser una lista de step, transition, or y and",
        ));
    }
    let (izq, der, _) = medir_grafcet(seq, &c.typography)?;
    let top = encabezado(c, b, "") + 18.0;
    let x = izq + 34.0;
    let mut fin = dibujar_grafcet(c, seq, x, top)?;
    if bool_opt(b, "loop", true) {
        let retorno = x - izq - 22.0;
        c.add(format!(
            r#"<path d="M {x:.1} {fin:.1} L {x:.1} {:.1} L {retorno:.1} {:.1} L {retorno:.1} {:.1} L {x:.1} {:.1} L {x:.1} {top:.1}" fill="none" stroke="{}" stroke-width="1.5" marker-end="url(#flecha-main-{})"/>"#,
            fin + 16.0, fin + 16.0, top - 12.0, top - 12.0, c.pal.stroke_main, c.sufijo
        ));
        fin += 16.0;
    }
    Ok((x + der + 10.0, fin + 10.0))
}
