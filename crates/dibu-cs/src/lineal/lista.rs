use super::*;

// ---------------------------------------------------------------------------
// Lista enlazada (`linked_list`: singly, doubly, circular, circular_doubly)
// ---------------------------------------------------------------------------

pub(super) fn render_lista_vacia(c: &mut Lienzo, b: &Bloque) -> Punto {
    let top = encabezado(c, b, "");
    let y = top + 28.0;
    let cabeza_w = 72.0_f64;
    let head_label = str_o(b, "headLabel", "HEAD");
    c.t(
        cabeza_w / 2.0,
        y,
        &head_label,
        10.0,
        700,
        "textMain",
        "middle",
        MONO,
    );
    c.r(0.0, y + 7.0, cabeza_w, 40.0, "fillPointerBox", 1.75, 3.0);
    c.linea(
        5.0,
        y + 42.0,
        cabeza_w - 5.0,
        y + 12.0,
        "strokeMain",
        1.5,
        None,
        "",
    );
    c.linea(
        cabeza_w,
        y + 27.0,
        cabeza_w + 22.0,
        y + 27.0,
        "accentPrimary",
        1.5,
        None,
        "",
    );
    c.null(cabeza_w + 22.0, y + 27.0);
    (cabeza_w + 80.0, y + 56.0)
}

pub(super) fn render_linked_list(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    envolver_tipo("linked_list", render_linked_list_inner(c, b))
}

pub(super) fn render_linked_list_inner(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    if matches!(b.get("values"), Some(Value::Array(arr)) if arr.is_empty()) {
        return Ok(render_lista_vacia(c, b));
    }

    let mut vals = valores(b)?;
    if vals.is_empty() {
        vals.push(String::new());
    }
    let n = vals.len().min(7);

    let variante = b.get("variant").and_then(Value::as_str).unwrap_or("singly");
    let doble = matches!(variante, "doubly" | "circular_doubly");
    let circular = matches!(variante, "circular" | "circular_doubly");
    let sin_dirs = flag_f(b, "blankNextAddrs");
    let sin_flechas = b.get("drawArrows") == Some(&Value::Bool(false));
    let sin_valores = flag_f(b, "blankValues");

    let zonas = nombres_de_zonas(b);
    let inicio = encabezado(c, b, "");
    let top = inicio + if zonas.is_some() { ALTO_ZONA } else { 0.0 };

    let raw_dirs = lista_o_vacia(b, "addresses")?;
    let mut direcciones: Vec<String> = raw_dirs
        .iter()
        .map(|d| {
            if let Some(i) = d.as_i64() {
                fmt_hex(i)
            } else if let Some(u) = d.as_u64() {
                fmt_hex(i64::try_from(u).unwrap_or(i64::MAX))
            } else {
                texto(d)
            }
        })
        .collect();
    while direcciones.len() < n {
        let i = direcciones.len() as i64;
        direcciones.push(fmt_hex(0x4000 + i * 0x180));
    }

    let ptrs = punteros(b, n);
    let y = top + if ptrs.is_empty() { 28.0 } else { 62.0 };
    let alto_nodo = 54.0_f64;
    let mut cabeza_w = 72.0_f64;
    let mut x0 = 104.0_f64;
    let nodo_w = if doble { 126.0_f64 } else { 102.0_f64 };
    let gap = 44.0_f64;

    let cabecera_val = b.get("header").filter(|v| !v.is_null());
    let mut campos = Vec::new();
    let mut valores_cabecera = Vec::new();
    if let Some(cab_val) = cabecera_val {
        campos = campos_cabecera(cab_val, "header")?;
        let Some(cab_obj) = cab_val.as_object() else {
            return Err(ErrorDiagrama::new(
                "'header' necesita 'fields', la lista de sus campos",
            ));
        };
        for campo in &campos {
            let Some(ref dest) = campo.destino else {
                valores_cabecera.push(campo.valor.clone());
                continue;
            };
            let ok_digits = !dest.is_empty() && dest.chars().all(|ch| ch.is_ascii_digit());
            let idx = if ok_digits {
                dest.parse::<usize>().ok()
            } else {
                None
            };
            let Some(idx) = idx.filter(|&idx| idx < n) else {
                return Err(ErrorDiagrama::new(format!(
                    "'header': {} apunta al nodo '{}', y hay {} nodos (de 0 a {})",
                    campo.nombre,
                    dest,
                    n,
                    n - 1
                )));
            };
            valores_cabecera.push(if sin_dirs {
                String::new()
            } else {
                direcciones[idx].clone()
            });
        }
        cabeza_w = ancho_cabecera(cab_obj, &campos, &valores_cabecera);
        x0 = cabeza_w + 48.0;
    }

    let tipo_nodo = b.get("nodeType").filter(|v| es_truthy(v)).map(texto);

    for (i, etiquetas) in &ptrs {
        let centro = x0 + *i as f64 * (nodo_w + gap) + nodo_w / 2.0;
        let txt = etiquetas.join(", ");
        let ancho_cursor = 40.0_f64.max(txt.chars().count() as f64 * 7.5 + 12.0);
        c.r(
            centro - ancho_cursor / 2.0,
            y - 50.0,
            ancho_cursor,
            18.0,
            "fillBadge",
            1.2,
            3.0,
        );
        c.t(
            centro,
            y - 37.0,
            &txt,
            10.0,
            700,
            "textMain",
            "middle",
            MONO,
        );
        c.linea(
            centro,
            y - 32.0,
            centro,
            y - 21.0,
            "accentPrimary",
            1.5,
            Some("main"),
            "",
        );
    }

    let mut abajo = y + alto_nodo + if circular { 50.0 } else { 28.0 };
    if let Some(cab_obj) = cabecera_val.and_then(Value::as_object) {
        let centros = cabecera(
            c,
            0.0,
            y + 27.0 - FILA_CABECERA / 2.0,
            cabeza_w,
            cab_obj,
            &campos,
            &valores_cabecera,
        )?;
        for (k, (campo, centro)) in campos.iter().zip(centros.iter().copied()).enumerate() {
            let Some(ref dest_str) = campo.destino else {
                continue;
            };
            if sin_flechas {
                continue;
            }
            let Ok(destino) = dest_str.parse::<usize>() else {
                continue;
            };
            if k == 0 && destino == 0 {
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
            let codo = cabeza_w + 12.0 + 8.0 * k as f64;
            let x_nodo = x0 + destino as f64 * (nodo_w + gap) + 16.0;
            c.ruta(&[
                (cabeza_w, centro),
                (codo, centro),
                (codo, abajo),
                (x_nodo, abajo),
                (x_nodo, y + alto_nodo + 3.0),
            ]);
            abajo += 10.0;
        }
    } else {
        let head_label = str_o(b, "headLabel", "HEAD");
        c.t(
            cabeza_w / 2.0,
            y,
            &head_label,
            10.0,
            700,
            "textMain",
            "middle",
            MONO,
        );
        c.r(0.0, y + 7.0, cabeza_w, 40.0, "fillPointerBox", 1.75, 3.0);
        if !sin_dirs {
            c.t(
                cabeza_w / 2.0,
                y + 31.0,
                &direcciones[0],
                10.0,
                600,
                "textSub",
                "middle",
                MONO,
            );
        }
        if !sin_flechas {
            c.linea(
                cabeza_w,
                y + 27.0,
                x0 - 3.0,
                y + 27.0,
                "accentPrimary",
                1.75,
                Some("main"),
                "",
            );
        }
    }

    for i in 0..n {
        let nx = x0 + i as f64 * (nodo_w + gap);
        let valor = &vals[i];
        let siguiente = if i < n - 1 {
            direcciones[i + 1].as_str()
        } else if circular {
            direcciones[0].as_str()
        } else {
            "NULL"
        };
        let anterior = if i > 0 {
            direcciones[i - 1].as_str()
        } else if circular {
            direcciones[n - 1].as_str()
        } else {
            "NULL"
        };
        let rotulo = match tipo_nodo {
            Some(ref tn) => format!("{} ({tn})", direcciones[i]),
            None => format!("Dir: {}", direcciones[i]),
        };
        c.t(
            nx + nodo_w / 2.0,
            y - 7.0,
            &rotulo,
            10.0,
            700,
            "textSub",
            "middle",
            MONO,
        );

        if !doble {
            let dato_w = 62.0_f64;
            let ptr_w = nodo_w - dato_w;
            c.r(nx, y, nodo_w, alto_nodo, "fillCell", 1.75, 3.0);
            c.r(nx + dato_w, y, ptr_w, alto_nodo, "fillPointerBox", 1.5, 0.0);
            c.t(
                nx + dato_w / 2.0,
                y + 12.0,
                "dato",
                9.5,
                400,
                "textMain",
                "middle",
                MONO,
            );
            c.t(
                nx + dato_w + ptr_w / 2.0,
                y + 12.0,
                "*sig",
                9.5,
                400,
                "textMain",
                "middle",
                MONO,
            );
            if !valor.is_empty() && !sin_valores {
                c.t(
                    nx + dato_w / 2.0,
                    y + 36.0,
                    valor,
                    14.0,
                    700,
                    "textMain",
                    "middle",
                    MONO,
                );
            } else {
                c.vacio(nx + 8.0, nx + dato_w - 8.0, y + 42.0);
            }
            let px = nx + dato_w + ptr_w / 2.0;
            let py = y + 33.0;
            if !sin_flechas {
                if i < n - 1 {
                    c.punto(px, py, "accentPrimary", 3.2);
                    c.linea(
                        px,
                        py,
                        nx + nodo_w + gap - 3.0,
                        py,
                        "accentPrimary",
                        1.75,
                        Some("main"),
                        "",
                    );
                } else if circular {
                    let vuelta = y + alto_nodo + 28.0;
                    c.punto(px, py, "accentPrimary", 3.2);
                    c.ruta(&[
                        (px, py),
                        (nx + nodo_w + 16.0, py),
                        (nx + nodo_w + 16.0, vuelta),
                        (x0 + 20.0, vuelta),
                        (x0 + 20.0, y + alto_nodo + 3.0),
                    ]);
                } else {
                    c.linea(
                        nx + dato_w + 5.0,
                        y + alto_nodo - 5.0,
                        nx + nodo_w - 5.0,
                        y + 16.0,
                        "strokeMain",
                        1.5,
                        None,
                        "",
                    );
                    c.punto(px, py, "accentPrimary", 3.0);
                    c.linea(
                        px,
                        py,
                        nx + nodo_w + 22.0,
                        py,
                        "accentPrimary",
                        1.5,
                        None,
                        "",
                    );
                    c.null(nx + nodo_w + 22.0, py);
                }
            }
            let sig_txt = if sin_dirs { "______" } else { siguiente };
            c.t(
                px,
                y + alto_nodo + 14.0,
                &format!("sig:{sig_txt}"),
                9.5,
                400,
                "textMain",
                "middle",
                MONO,
            );
        } else {
            let ptr_w = 32.0_f64;
            let dato_w = nodo_w - 2.0 * ptr_w;
            c.r(nx, y, nodo_w, alto_nodo, "fillCell", 1.75, 3.0);
            c.r(nx, y, ptr_w, alto_nodo, "fillPointerBox", 1.5, 0.0);
            c.r(
                nx + ptr_w + dato_w,
                y,
                ptr_w,
                alto_nodo,
                "fillPointerBox",
                1.5,
                0.0,
            );
            c.t(
                nx + ptr_w / 2.0,
                y + 12.0,
                "*ant",
                9.0,
                400,
                "textMain",
                "middle",
                MONO,
            );
            c.t(
                nx + ptr_w + dato_w / 2.0,
                y + 12.0,
                "dato",
                9.5,
                400,
                "textMain",
                "middle",
                MONO,
            );
            c.t(
                nx + ptr_w + dato_w + ptr_w / 2.0,
                y + 12.0,
                "*sig",
                9.0,
                400,
                "textMain",
                "middle",
                MONO,
            );
            if !valor.is_empty() && !sin_valores {
                c.t(
                    nx + ptr_w + dato_w / 2.0,
                    y + 36.0,
                    valor,
                    14.0,
                    700,
                    "textMain",
                    "middle",
                    MONO,
                );
            } else {
                c.vacio(nx + ptr_w + 8.0, nx + ptr_w + dato_w - 8.0, y + 42.0);
            }
            if !sin_flechas {
                if i == 0 && !circular {
                    c.linea(
                        nx + 4.0,
                        y + alto_nodo - 5.0,
                        nx + ptr_w - 4.0,
                        y + 16.0,
                        "strokeMain",
                        1.4,
                        None,
                        "",
                    );
                }
                if i == n - 1 && !circular {
                    c.linea(
                        nx + ptr_w + dato_w + 4.0,
                        y + alto_nodo - 5.0,
                        nx + nodo_w - 4.0,
                        y + 16.0,
                        "strokeMain",
                        1.4,
                        None,
                        "",
                    );
                }
                if i < n - 1 {
                    let siguiente_x = nx + nodo_w + gap;
                    let sig_x = nx + ptr_w + dato_w + ptr_w / 2.0;
                    c.punto(sig_x, y + 26.0, "accentPrimary", 2.8);
                    c.linea(
                        sig_x,
                        y + 26.0,
                        siguiente_x - 3.0,
                        y + 26.0,
                        "accentPrimary",
                        1.6,
                        Some("main"),
                        "",
                    );
                    c.punto(siguiente_x + ptr_w / 2.0, y + 40.0, "strokeSub", 2.8);
                    c.linea(
                        siguiente_x + ptr_w / 2.0,
                        y + 40.0,
                        nx + nodo_w + 3.0,
                        y + 40.0,
                        "strokeSub",
                        1.5,
                        Some("sub"),
                        "3 1.5",
                    );
                } else if circular {
                    let vuelta = y + alto_nodo + 28.0;
                    let sig_x = nx + ptr_w + dato_w + ptr_w / 2.0;
                    c.punto(sig_x, y + 26.0, "accentPrimary", 2.8);
                    c.ruta(&[
                        (sig_x, y + 26.0),
                        (nx + nodo_w + 16.0, y + 26.0),
                        (nx + nodo_w + 16.0, vuelta),
                        (x0 + 16.0, vuelta),
                        (x0 + 16.0, y + alto_nodo + 3.0),
                    ]);
                }
            }
            if !sin_dirs {
                c.t(
                    nx + nodo_w / 2.0,
                    y + alto_nodo + 14.0,
                    &format!("ant:{anterior} | sig:{siguiente}"),
                    9.5,
                    400,
                    "textMain",
                    "middle",
                    MONO,
                );
            }
        }
    }

    if circular && !sin_flechas {
        c.t(
            x0 + (n as f64 * (nodo_w + gap)) / 2.0,
            y + alto_nodo + 42.0,
            &format!(
                "Enlace circular: el último apunta a HEAD ({})",
                direcciones[0]
            ),
            9.0,
            600,
            "textSub",
            "middle",
            MONO,
        );
    }

    let ancho = x0 + n as f64 * (nodo_w + gap) - gap + if circular { 30.0 } else { 80.0 };
    let mut alto = y + alto_nodo + if circular { 50.0 } else { 24.0 };
    if cabecera_val.is_some() {
        alto = alto.max(y + 27.0 - FILA_CABECERA / 2.0 + campos.len() as f64 * FILA_CABECERA + 6.0);
        if campos.iter().skip(1).any(|campo| campo.destino.is_some()) {
            alto = alto.max(abajo);
        }
    }
    if let Some((z_stack, z_heap)) = zonas {
        zona(c, -6.0, cabeza_w + 8.0, inicio + 2.0, alto + 6.0, &z_stack);
        zona(c, x0 - 14.0, ancho, inicio + 2.0, alto + 6.0, &z_heap);
        alto += 10.0;
    }

    Ok((ancho, alto))
}
