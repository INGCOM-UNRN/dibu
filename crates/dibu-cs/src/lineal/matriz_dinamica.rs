use super::*;

/// Una matriz de C como la piensa el programa (filas y columnas) y como está en memoria (un
/// arreglo plano), con el mapeo entre las dos: qué tramo del arreglo ocupa cada fila y, para las
/// celdas de `trace`, una flecha y la cuenta del índice lineal (y de la dirección).
pub(super) fn render_matrix_mapeo(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let filas: Vec<Vec<String>> = filas_matriz(b)?
        .into_iter()
        .map(|f| f.unwrap_or_default())
        .collect();
    let def_rows = if filas.is_empty() { 2 } else { filas.len() };
    let nf = dimension(b, "rows", def_rows, MAX_FILAS)?;
    let max_cols = filas.iter().map(Vec::len).max().unwrap_or(0);
    let def_cols = if max_cols == 0 { 3 } else { max_cols };
    let nc = dimension(b, "cols", def_cols, MAX_COLUMNAS)?;
    let n = nf * nc;
    if n > MAX_CELDAS_PLANA {
        return Err(ErrorDiagrama::new(format!(
            "la matriz tiene {n} celdas; el arreglo plano se dibuja con hasta {MAX_CELDAS_PLANA}"
        )));
    }

    let en_heap = match b
        .get("storage")
        .map(|v| dibu_core::sin_marcas(&dibu_core::valor_str(v)))
    {
        None => false,
        Some(s) if s == "static" => false,
        Some(s) if s == "heap" => true,
        Some(otro) => {
            return Err(ErrorDiagrama::new(format!(
                "'storage' tiene que ser static o heap: {otro:?}"
            )));
        }
    };
    let por_columnas = match b
        .get("order")
        .map(|v| dibu_core::sin_marcas(&dibu_core::valor_str(v)))
    {
        None => false,
        Some(s) if s == "row" => false,
        Some(s) if s == "column" => true,
        Some(otro) => {
            return Err(ErrorDiagrama::new(format!(
                "'order' tiene que ser row o column: {otro:?}"
            )));
        }
    };
    if por_columnas && !en_heap {
        return Err(ErrorDiagrama::new(
            "'order: column' va con 'storage: heap': una matriz de C (int m[F][C]) siempre se guarda por filas",
        ));
    }

    let base = hex_b(b, "baseAddr", 0x1000);
    let paso = entero_b(b, "typeSize", 4, 1, 64);
    let nombre = str_o(b, "name", "m");
    let tipo = str_o(b, "elementType", "int");
    let direcciones = flag_f(b, "showAddresses");
    let sin_valores = flag_f(b, "blankValues");
    let sin_dirs = flag_f(b, "blankAddrs");
    let sin_mapeo = flag_f(b, "blankMapping");
    let coordenadas = flag_t(b, "showCoords");
    let formula = flag_t(b, "showFormula");
    let resaltadas = pares_highlight(b)?;
    let filas_r = enteros_set(b, "highlightRows")?;
    let cols_r = enteros_set(b, "highlightCols")?;
    let traza = pares_celdas(b, "trace")?;
    for &(i, j) in &traza {
        if i < 0 || j < 0 || i as usize >= nf || j as usize >= nc {
            return Err(ErrorDiagrama::new(format!(
                "'trace': la celda ({i}, {j}) está fuera de la matriz de {nf} × {nc}"
            )));
        }
    }

    // El índice lineal de (i, j), y al revés.
    let lineal = |i: usize, j: usize| if por_columnas { j * nf + i } else { i * nc + j };
    let celda = |k: usize| {
        if por_columnas {
            (k % nf, k / nf)
        } else {
            (k / nc, k % nc)
        }
    };
    let grupo = |i: usize, j: usize| if por_columnas { j } else { i };
    let largo_grupo = if por_columnas { nf } else { nc };
    let grupos = if por_columnas { nc } else { nf };
    let relleno = |g: usize| {
        if g.is_multiple_of(2) {
            "fillCell"
        } else {
            "fillHeader"
        }
    };
    let trazada = |i: usize, j: usize| traza.contains(&(i as i64, j as i64));
    let marcada = |i: usize, j: usize| {
        resaltadas.contains(&(i as i64, j as i64))
            || filas_r.contains(&(i as i64))
            || cols_r.contains(&(j as i64))
    };
    let valor = |i: usize, j: usize| -> &str {
        filas
            .get(i)
            .and_then(|f| f.get(j))
            .map(String::as_str)
            .unwrap_or("")
    };

    let decl = if en_heap {
        format!("{tipo} *{nombre} = malloc({nf} * {nc} * sizeof({tipo}))")
    } else {
        format!("{tipo} {nombre}[{nf}][{nc}]")
    };
    let top = encabezado(c, b, &decl);

    let xl = 86.0_f64;
    let cw = 52.0_f64;
    let ch = 38.0_f64;
    let yl = top + 30.0;
    let lw = 46.0_f64;
    let lh = 36.0_f64;
    let yf = yl + nf as f64 * ch + 66.0;

    // Vista lógica.
    c.t(
        0.0,
        yl - 7.0,
        "Vista lógica",
        11.0,
        600,
        "textSub",
        "start",
        SANS,
    );
    for j in 0..nc {
        c.t(
            xl + j as f64 * cw + cw / 2.0,
            yl - 7.0,
            &format!("[{j}]"),
            10.0,
            700,
            "textSub",
            "middle",
            MONO,
        );
    }
    for i in 0..nf {
        let y = yl + i as f64 * ch;
        c.t(
            xl - 8.0,
            y + ch / 2.0 + 4.0,
            &format!("[{i}]"),
            10.0,
            700,
            "textSub",
            "end",
            MONO,
        );
        for j in 0..nc {
            let x = xl + j as f64 * cw;
            let fondo = if marcada(i, j) || trazada(i, j) {
                "fillHighlight"
            } else {
                relleno(grupo(i, j))
            };
            c.r(x, y, cw, ch, fondo, 1.25, 0.0);
            let v = valor(i, j);
            if !v.is_empty() && !sin_valores {
                c.t(
                    x + cw / 2.0,
                    y + ch / 2.0 + 5.0,
                    v,
                    13.0,
                    700,
                    "textMain",
                    "middle",
                    MONO,
                );
            } else {
                c.vacio(x + 9.0, x + cw - 9.0, y + ch - 9.0);
            }
        }
    }
    c.add(format!(
        r#"<rect x="{}" y="{yl:.1}" width="{}" height="{}" fill="none" stroke="{}" stroke-width="2.25"/>"#,
        fmt_num_clean(xl),
        fmt_num_clean(nc as f64 * cw),
        fmt_num_clean(nf as f64 * ch),
        c.pal.stroke_main
    ));

    // En memoria: el arreglo plano.
    c.t(
        0.0,
        yf - 7.0,
        "En memoria",
        11.0,
        600,
        "textSub",
        "start",
        SANS,
    );
    let fila_coord = yf + lh + 13.0;
    let fila_dir = yf + lh + if coordenadas { 26.0 } else { 13.0 };
    for k in 0..n {
        let (i, j) = celda(k);
        let x = xl + k as f64 * lw;
        c.t(
            x + lw / 2.0,
            yf - 7.0,
            &format!("[{k}]"),
            10.0,
            700,
            "textSub",
            "middle",
            MONO,
        );
        let fondo = if marcada(i, j) || (trazada(i, j) && !sin_mapeo) {
            "fillHighlight"
        } else {
            relleno(grupo(i, j))
        };
        c.r(x, yf, lw, lh, fondo, 1.25, 0.0);
        let v = valor(i, j);
        if !v.is_empty() && !sin_valores && !sin_mapeo {
            c.t(
                x + lw / 2.0,
                yf + lh / 2.0 + 5.0,
                v,
                13.0,
                700,
                "textMain",
                "middle",
                MONO,
            );
        } else {
            c.vacio(x + 8.0, x + lw - 8.0, yf + lh - 9.0);
        }
        if coordenadas {
            if sin_mapeo {
                c.vacio(x + 9.0, x + lw - 9.0, fila_coord);
            } else {
                c.t(
                    x + lw / 2.0,
                    fila_coord,
                    &format!("({i},{j})"),
                    9.0,
                    400,
                    "textMain",
                    "middle",
                    MONO,
                );
            }
        }
        if direcciones {
            let dir = if sin_dirs {
                "0x____".to_string()
            } else {
                fmt_hex(base.saturating_add((k as i64).saturating_mul(paso)))
            };
            c.t(
                x + lw / 2.0,
                fila_dir,
                &dir,
                8.5,
                400,
                "textSub",
                "middle",
                MONO,
            );
        }
    }
    c.add(format!(
        r#"<rect x="{}" y="{yf:.1}" width="{}" height="{}" fill="none" stroke="{}" stroke-width="2.25"/>"#,
        fmt_num_clean(xl),
        fmt_num_clean(n as f64 * lw),
        fmt_num_clean(lh),
        c.pal.stroke_main
    ));
    for g in 1..grupos {
        let x = xl + (g * largo_grupo) as f64 * lw;
        c.linea(x, yf - 3.0, x, yf + lh + 3.0, "strokeMain", 2.5, None, "");
    }

    // El tramo de cada fila (o columna) en el arreglo.
    let yb =
        yf + lh + 8.0 + if coordenadas { 13.0 } else { 0.0 } + if direcciones { 13.0 } else { 0.0 };
    let nombre_grupo = if por_columnas { "columna" } else { "fila" };
    let mut dos_renglones = false;
    for g in 0..grupos {
        let x1 = xl + (g * largo_grupo) as f64 * lw + 5.0;
        let x2 = xl + ((g + 1) * largo_grupo) as f64 * lw - 5.0;
        c.add(format!(
            r#"<path d="M {x1:.1} {:.1} L {x1:.1} {yb:.1} L {x2:.1} {yb:.1} L {x2:.1} {:.1}" fill="none" stroke="{}" stroke-width="1.2"/>"#,
            yb - 5.0,
            yb - 5.0,
            c.pal.stroke_sub
        ));
        let medio = (x1 + x2) / 2.0;
        if sin_mapeo {
            c.vacio(medio - 26.0, medio + 26.0, yb + 16.0);
        } else {
            let desde = g * largo_grupo;
            let rango = format!("[{desde}..{}]", desde + largo_grupo - 1);
            let rotulo = format!("{nombre_grupo} {g}: {rango}");
            if c.ancho_texto(&rotulo, 10.0) + 6.0 <= x2 - x1 {
                c.t(
                    medio,
                    yb + 15.0,
                    &rotulo,
                    10.0,
                    600,
                    "textSub",
                    "middle",
                    SANS,
                );
            } else {
                c.t(
                    medio,
                    yb + 15.0,
                    &format!("{nombre_grupo} {g}"),
                    10.0,
                    600,
                    "textSub",
                    "middle",
                    SANS,
                );
                c.t(
                    medio,
                    yb + 28.0,
                    &rango,
                    9.5,
                    400,
                    "textSub",
                    "middle",
                    MONO,
                );
                dos_renglones = true;
            }
        }
    }

    // Las flechas de las celdas de `trace`, de la vista lógica al arreglo.
    if !sin_mapeo {
        for &(i, j) in &traza {
            let (i, j) = (i as usize, j as usize);
            // Sale del costado derecho de la celda, para no tapar los valores de abajo.
            let x1 = xl + j as f64 * cw + cw - 9.0;
            let y1 = yl + i as f64 * ch + ch - 8.0;
            let y_bajo = yl + nf as f64 * ch;
            let k = lineal(i, j);
            let x2 = xl + k as f64 * lw + lw / 2.0;
            let y2 = yf - 20.0;
            c.punto(x1, y1, "accentPrimary", 3.0);
            c.add(format!(
                r#"<path d="M {x1:.1} {y1:.1} C {x1:.1} {:.1} {x2:.1} {:.1} {x2:.1} {y2:.1}" fill="none" stroke="{}" stroke-width="1.6" marker-end="url(#flecha-main-{})"/>"#,
                y_bajo + 26.0,
                y2 - 24.0,
                c.pal.accent_primary,
                c.sufijo
            ));
        }
    }

    // Las cuentas: la fórmula general y la de cada celda de `trace`.
    let mut y = yb + if dos_renglones { 51.0 } else { 38.0 };
    let mut ancho = (xl + n as f64 * lw).max(xl + nc as f64 * cw) + 6.0;
    let mut renglon = |c: &mut Lienzo, texto: &str, peso: u16, color: &str, y: &mut f64| {
        c.t(0.0, *y, texto, 10.5, peso, color, "start", MONO);
        ancho = ancho.max(c.ancho_texto(texto, 10.5) + 6.0);
        *y += 17.0;
    };
    if formula {
        let mut f = if por_columnas {
            format!("k = j * {nf} + i · i = k % {nf}, j = k / {nf}")
        } else {
            format!("k = i * {nc} + j · i = k / {nc}, j = k % {nc}")
        };
        if direcciones {
            f.push_str(&format!(" · dirección = {} + k * {paso}", fmt_hex(base)));
        }
        renglon(c, &f, 400, "textMuted", &mut y);
    }
    for &(i, j) in &traza {
        let (i, j) = (i as usize, j as usize);
        let k = lineal(i, j);
        let cuenta = if por_columnas {
            format!("{j} * {nf} + {i}")
        } else {
            format!("{i} * {nc} + {j}")
        };
        let resultado = if sin_mapeo {
            "____".to_string()
        } else {
            k.to_string()
        };
        let mut linea = if en_heap {
            format!("{nombre}[{cuenta}] = {nombre}[{resultado}]")
        } else {
            format!("{nombre}[{i}][{j}] → k = {cuenta} = {resultado}")
        };
        if direcciones {
            let dir = if sin_mapeo || sin_dirs {
                "0x____".to_string()
            } else {
                fmt_hex(base.saturating_add((k as i64).saturating_mul(paso)))
            };
            linea.push_str(&format!(
                " → {} + {resultado} * {paso} = {dir}",
                fmt_hex(base)
            ));
        }
        renglon(c, &linea, 600, "textMain", &mut y);
    }

    Ok((ancho, y - 6.0))
}

pub(super) fn fmt_direccion_simbolica(
    valor: Option<&Value>,
    hexadecimal: i64,
    sin_dirs: bool,
) -> String {
    if sin_dirs {
        return "0x____".to_string();
    }
    if let Some(Value::String(s)) = valor {
        if s.starts_with('@') {
            return s.clone();
        }
    }
    fmt_hex(hexadecimal)
}

pub(super) fn render_matrix_dinamica(
    c: &mut Lienzo,
    b: &Bloque,
    dentada: bool,
) -> Result<Punto, ErrorDiagrama> {
    let mut filas = filas_matriz(b)?;
    let def_rows = if filas.is_empty() { 3 } else { filas.len() };
    let nf = dimension(b, "rows", def_rows, MAX_FILAS)?;
    while filas.len() < nf {
        filas.push(Some(Vec::new()));
    }
    let nc_fijo = if matches!(b.get("cols"), Some(v) if !v.is_null()) {
        Some(dimension(b, "cols", 1, MAX_COLUMNAS)?)
    } else {
        None
    };

    let nombre = str_o(b, "name", "m");
    let tipo = str_o(b, "elementType", "int");
    let direcciones = flag_f(b, "showAddresses");
    let indices = flag_t(b, "showIndices");
    let sin_valores = flag_f(b, "blankValues");
    let sin_dirs = flag_f(b, "blankAddrs");
    let resaltadas = pares_highlight(b)?;
    let base = hex_b(b, "baseAddr", 0x1000);
    let dirs_filas = lista_o_vacia(b, "rowAddresses")?;
    let base_filas = hex_b(b, "rowsBaseAddr", base.saturating_add(0x40));

    let centinela = if dentada {
        texto_opt(b, "sentinel")
    } else {
        None
    };
    let con_largos = dentada
        && b.get("showLengths")
            .map(es_truthy)
            .unwrap_or_else(|| centinela.is_none());
    let nombre_largos = str_o(b, "lengthsName", "largos");
    let tipo_largos = str_o(b, "lengthsType", "size_t");

    let mut extra = format!("{tipo} **{nombre}");
    if con_largos {
        extra.push_str(&format!(" | {tipo_largos} {nombre_largos}[{nf}]"));
    }
    if let Some(ref sent) = centinela {
        extra.push_str(&format!(" | centinela: {sent}"));
    }

    let zonas = nombres_de_zonas(b);
    let inicio = encabezado(c, b, &extra);
    let top = inicio + if zonas.is_some() { ALTO_ZONA } else { 0.0 };

    let dir_fila = |i: usize| -> String {
        if let Some(v) = dirs_filas.get(i) {
            fmt_direccion_simbolica(Some(v), hex(Some(v), 0x1000), sin_dirs)
        } else {
            fmt_direccion_simbolica(
                None,
                base_filas.saturating_add((i as i64).saturating_mul(0x40)),
                sin_dirs,
            )
        }
    };

    let dir_base = fmt_direccion_simbolica(b.get("baseAddr"), base, sin_dirs);
    let dir_largos_val = b.get("lengthsAddr");
    let dir_largos_str = dir_largos_val.filter(|v| es_truthy(v)).map(texto);

    let largos: Vec<usize> = filas[..nf]
        .iter()
        .map(|f| match f {
            None => 0,
            Some(fila) => nc_fijo.unwrap_or(fila.len()),
        })
        .collect();

    let celda_w = 56.0_f64;
    let celda_h = 40.0_f64;
    let paso_y = 54.0_f64;

    let ptr_lbl = format!("{nombre}[{}]", nf - 1);
    let ptr_w = (if direcciones { 72.0_f64 } else { 52.0_f64 })
        .max((ptr_lbl.chars().count() as f64 * 6.2 + 14.0).ceil());
    let mut m_w = 56.0_f64.max((nombre.chars().count() as f64 * 8.5 + 14.0).ceil());
    let largos_w = if con_largos {
        64.0_f64.max((nombre_largos.chars().count() as f64 * 8.5 + 14.0).ceil())
    } else {
        0.0
    };
    let mut x_m = if con_largos { largos_w + 36.0 } else { 0.0 };

    let dueno_val = b.get("owner").filter(|v| !v.is_null());
    let mut campos = Vec::new();
    let mut valores_dueno = Vec::new();
    if let Some(dueno) = dueno_val {
        campos = campos_cabecera(dueno, "owner")?;
        let Some(dueno_obj) = dueno.as_object() else {
            return Err(ErrorDiagrama::new(
                "'owner' necesita 'fields', la lista de sus campos",
            ));
        };
        for campo in &campos {
            match campo.destino.as_deref() {
                None => valores_dueno.push(campo.valor.clone()),
                Some("rows") => {
                    valores_dueno.push(if direcciones {
                        dir_base.clone()
                    } else {
                        String::new()
                    });
                }
                Some("lengths") if con_largos => {
                    if let Some(dl_val) = dir_largos_val.filter(|v| es_truthy(v)) {
                        valores_dueno.push(fmt_direccion_simbolica(
                            Some(dl_val),
                            hex(Some(dl_val), 0x1000),
                            sin_dirs,
                        ));
                    } else {
                        valores_dueno.push(String::new());
                    }
                }
                Some(otro) => {
                    return Err(ErrorDiagrama::new(format!(
                        "'owner': {} apunta a '{otro}' (se espera rows, o lengths con largos)",
                        campo.nombre
                    )));
                }
            }
        }
        m_w = ancho_cabecera(dueno_obj, &campos, &valores_dueno).ceil();
        x_m = 0.0;
    }

    let x_ptr = x_m + m_w + if dueno_val.is_some() { 72.0 } else { 56.0 };
    let x_filas = x_ptr + ptr_w + 70.0;
    let hay_largos = largos.iter().any(|&l| l > 0);
    let mut y0 = top + if indices && hay_largos { 44.0 } else { 30.0 };
    let largo_w = 44.0_f64;
    let largo_h = 30.0_f64;
    let y_largos = top + 22.0;
    if dueno_val.is_some() && con_largos {
        y0 = y_largos + largo_h + 56.0;
    }

    let declarados = lista_o_vacia(b, "lengths")?;
    let blank_lengths = flag_f(b, "blankLengths");

    let mut y_dueno_saved = top + 22.0;
    if let Some(dueno_obj) = dueno_val.and_then(Value::as_object) {
        if con_largos {
            let mut partes_titulo = Vec::new();
            if let Some(ref dl) = dir_largos_str {
                if !dl.is_empty() {
                    partes_titulo.push(dl.clone());
                }
            }
            partes_titulo.push(format!("({nombre_largos}: {tipo_largos}[{nf}])"));
            c.t(
                x_ptr,
                y_largos - 6.0,
                &partes_titulo.join(" "),
                10.5,
                700,
                "textMain",
                "start",
                MONO,
            );
            for (i, &largo_calc) in largos.iter().enumerate() {
                let x = x_ptr + i as f64 * largo_w;
                c.r(x, y_largos, largo_w, largo_h, "fillCell", 1.5, 0.0);
                c.t(
                    x + largo_w / 2.0,
                    y_largos + largo_h + 13.0,
                    &format!("[{i}]"),
                    10.0,
                    400,
                    "textMain",
                    "middle",
                    MONO,
                );
                if blank_lengths {
                    c.vacio(x + 8.0, x + largo_w - 8.0, y_largos + largo_h - 8.0);
                } else {
                    let largo_txt = declarados
                        .get(i)
                        .map(valor_py)
                        .unwrap_or_else(|| largo_calc.to_string());
                    c.t(
                        x + largo_w / 2.0,
                        y_largos + 20.0,
                        &largo_txt,
                        13.0,
                        700,
                        "textMain",
                        "middle",
                        MONO,
                    );
                }
            }
        }
        let fila_filas = campos
            .iter()
            .position(|campo| campo.destino.as_deref() == Some("rows"))
            .unwrap_or(0);
        let y_dueno = (top + 22.0)
            .max(y0 + celda_h / 2.0 - FILA_CABECERA / 2.0 - fila_filas as f64 * FILA_CABECERA);
        y_dueno_saved = y_dueno;
        let centros = cabecera(c, 0.0, y_dueno, m_w, dueno_obj, &campos, &valores_dueno)?;
        for (campo, centro) in campos.iter().zip(centros.iter().copied()) {
            match campo.destino.as_deref() {
                Some("rows") => c.ruta(&[
                    (m_w, centro),
                    (m_w + 30.0, centro),
                    (m_w + 30.0, y0 + celda_h / 2.0),
                    (x_ptr - 3.0, y0 + celda_h / 2.0),
                ]),
                Some("lengths") => c.ruta(&[
                    (m_w, centro),
                    (m_w + 16.0, centro),
                    (m_w + 16.0, y_largos + largo_h / 2.0),
                    (x_ptr - 3.0, y_largos + largo_h / 2.0),
                ]),
                _ => {}
            }
        }
    } else if con_largos {
        c.t(
            largos_w / 2.0,
            y0 - 8.0,
            &nombre_largos,
            12.0,
            700,
            "textMain",
            "middle",
            MONO,
        );
        for (i, &largo_calc) in largos.iter().enumerate() {
            let y = y0 + i as f64 * paso_y;
            c.r(0.0, y, largos_w, celda_h, "fillCell", 1.5, 0.0);
            c.t(
                largos_w / 2.0,
                y + 12.0,
                &format!("[{i}]"),
                9.5,
                400,
                "textMain",
                "middle",
                MONO,
            );
            if blank_lengths {
                c.vacio(10.0, largos_w - 10.0, y + celda_h - 8.0);
            } else {
                let largo_txt = declarados
                    .get(i)
                    .map(valor_py)
                    .unwrap_or_else(|| largo_calc.to_string());
                c.t(
                    largos_w / 2.0,
                    y + 32.0,
                    &largo_txt,
                    13.0,
                    700,
                    "textMain",
                    "middle",
                    MONO,
                );
            }
        }
    }

    if dueno_val.is_none() {
        c.t(
            x_m + m_w / 2.0,
            y0 - 8.0,
            &nombre,
            12.0,
            700,
            "textMain",
            "middle",
            MONO,
        );
        c.r(x_m, y0, m_w, celda_h, "fillPointerBox", 1.75, 3.0);
        if direcciones {
            c.t(
                x_m + m_w / 2.0,
                y0 + celda_h / 2.0 + 4.0,
                &dir_base,
                9.0,
                400,
                "textMain",
                "middle",
                MONO,
            );
            c.linea(
                x_m + m_w,
                y0 + celda_h / 2.0,
                x_ptr - 3.0,
                y0 + celda_h / 2.0,
                "accentPrimary",
                1.6,
                Some("main"),
                "",
            );
        } else {
            c.punto(x_m + m_w / 2.0, y0 + celda_h / 2.0, "accentPrimary", 3.2);
            c.linea(
                x_m + m_w / 2.0,
                y0 + celda_h / 2.0,
                x_ptr - 3.0,
                y0 + celda_h / 2.0,
                "accentPrimary",
                1.6,
                Some("main"),
                "",
            );
        }
    }
    if direcciones {
        c.t(
            x_ptr + ptr_w / 2.0,
            y0 - 8.0,
            &dir_base,
            9.0,
            400,
            "textSub",
            "middle",
            MONO,
        );
    }

    if indices && hay_largos {
        let max_l = largos.iter().copied().max().unwrap_or(0);
        for j in 0..max_l {
            c.t(
                x_filas + j as f64 * celda_w + celda_w / 2.0,
                y0 - 8.0,
                &format!("[{j}]"),
                11.0,
                700,
                "textSub",
                "middle",
                MONO,
            );
        }
    }

    let mut ancho = x_ptr + ptr_w + 60.0;
    for i in 0..nf {
        let y = y0 + i as f64 * paso_y;
        let cy = y + celda_h / 2.0;
        c.r(x_ptr, y, ptr_w, celda_h, "fillPointerBox", 1.5, 0.0);
        c.t(
            x_ptr + ptr_w / 2.0,
            y + 12.0,
            &format!("{nombre}[{i}]"),
            9.5,
            400,
            "textMain",
            "middle",
            MONO,
        );
        let Some(ref fila) = filas[i] else {
            c.linea(
                x_ptr + 5.0,
                y + celda_h - 5.0,
                x_ptr + ptr_w - 5.0,
                y + 16.0,
                "strokeMain",
                1.5,
                None,
                "",
            );
            c.t(
                x_ptr + ptr_w + 10.0,
                cy + 4.0,
                "NULL",
                10.0,
                700,
                "textMuted",
                "start",
                MONO,
            );
            continue;
        };

        let df = dir_fila(i);
        if direcciones {
            c.t(
                x_ptr + ptr_w / 2.0,
                y + 31.0,
                &df,
                9.0,
                400,
                "textMain",
                "middle",
                MONO,
            );
            c.linea(
                x_ptr + ptr_w,
                cy + 5.0,
                x_filas - 3.0,
                cy + 5.0,
                "accentPrimary",
                1.6,
                Some("main"),
                "",
            );
        } else {
            c.punto(x_ptr + ptr_w / 2.0, cy + 5.0, "accentPrimary", 3.2);
            c.linea(
                x_ptr + ptr_w / 2.0,
                cy + 5.0,
                x_filas - 3.0,
                cy + 5.0,
                "accentPrimary",
                1.6,
                Some("main"),
                "",
            );
        }

        let largo = largos[i];
        for j in 0..largo {
            let x = x_filas + j as f64 * celda_w;
            let marcada = resaltadas.contains(&(i as i64, j as i64));
            c.r(
                x,
                y,
                celda_w,
                celda_h,
                if marcada { "fillHighlight" } else { "fillCell" },
                1.5,
                0.0,
            );
            let v = fila.get(j).map(String::as_str).unwrap_or("");
            if !v.is_empty() && !sin_valores {
                c.t(
                    x + celda_w / 2.0,
                    cy + 5.0,
                    v,
                    14.0,
                    700,
                    "textMain",
                    "middle",
                    MONO,
                );
            } else {
                c.vacio(x + 9.0, x + celda_w - 9.0, y + celda_h - 9.0);
            }
        }
        if let Some(ref sent) = centinela {
            let x = x_filas + largo as f64 * celda_w;
            c.r(x, y, celda_w, celda_h, "fillHeader", 1.5, 0.0);
            c.add(format!(
                r#"<rect x="{:.1}" y="{:.1}" width="{}" height="{}" fill="none" stroke="{}" stroke-width="1" stroke-dasharray="3 2"/>"#,
                x + 3.0,
                y + 3.0,
                fmt_num_clean(celda_w - 6.0),
                fmt_num_clean(celda_h - 6.0),
                c.pal.stroke_muted
            ));
            c.t(
                x + celda_w / 2.0,
                cy + 5.0,
                sent,
                13.0,
                700,
                "textSub",
                "middle",
                MONO,
            );
        }
        let total = largo + usize::from(centinela.is_some());
        if total > 0 {
            c.add(format!(
                r#"<rect x="{}" y="{y:.1}" width="{}" height="{}" fill="none" stroke="{}" stroke-width="2"/>"#,
                fmt_num_clean(x_filas),
                fmt_num_clean(total as f64 * celda_w),
                fmt_num_clean(celda_h),
                c.pal.stroke_main
            ));
        }
        if direcciones && !sin_dirs {
            c.t(
                x_filas + total as f64 * celda_w + 8.0,
                cy + 4.0,
                &format!("← {df}"),
                9.0,
                400,
                "textSub",
                "start",
                MONO,
            );
        }
        ancho = ancho.max(x_filas + total as f64 * celda_w + if direcciones { 70.0 } else { 16.0 });
    }

    let mut alto = y0 + (nf - 1) as f64 * paso_y + celda_h + 10.0;
    if dueno_val.is_some() {
        alto = alto.max(y_dueno_saved + campos.len() as f64 * FILA_CABECERA + 10.0);
        if con_largos {
            ancho = ancho.max(x_ptr + nf as f64 * largo_w + 12.0);
        }
    }
    if let Some((z_stack, z_heap)) = zonas {
        zona(c, -6.0, x_m + m_w + 8.0, inicio + 2.0, alto + 4.0, &z_stack);
        zona(c, x_ptr - 14.0, ancho, inicio + 2.0, alto + 4.0, &z_heap);
        alto += 8.0;
    }

    Ok((ancho, alto))
}
