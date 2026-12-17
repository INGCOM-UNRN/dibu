use super::*;

// ---------------------------------------------------------------------------
// Matriz (`matrix`: static, dynamic, pointers, jagged, flat)
// ---------------------------------------------------------------------------

pub(super) fn dimension(
    b: &Bloque,
    clave: &str,
    defecto: usize,
    maximo: usize,
) -> Result<usize, ErrorDiagrama> {
    let Some(valor) = b.get(clave).filter(|v| !v.is_null()) else {
        let n = defecto as i64;
        if !(1..=maximo as i64).contains(&n) {
            return Err(ErrorDiagrama::new(format!(
                "'{clave}' de una matriz tiene que estar entre 1 y {maximo}: {n}"
            )));
        }
        return Ok(defecto);
    };

    let n: i64 = match valor {
        Value::Bool(v) => i64::from(*v),
        Value::Number(num) => {
            if let Some(i) = num.as_i64() {
                i
            } else if let Some(u) = num.as_u64() {
                if u <= maximo as u64 {
                    u as i64
                } else {
                    return Err(ErrorDiagrama::new(format!(
                        "'{clave}' de una matriz tiene que estar entre 1 y {maximo}: {u}"
                    )));
                }
            } else if let Some(f) = num.as_f64() {
                if !f.is_finite() {
                    return Err(ErrorDiagrama::new(format!(
                        "'{clave}' de una matriz tiene que ser un entero: {valor}"
                    )));
                }
                let t = f.trunc();
                if t < 1.0 || t > maximo as f64 {
                    return Err(ErrorDiagrama::new(format!(
                        "'{clave}' de una matriz tiene que estar entre 1 y {maximo}: {t}"
                    )));
                }
                t as i64
            } else {
                return Err(ErrorDiagrama::new(format!(
                    "'{clave}' de una matriz tiene que ser un entero: {valor}"
                )));
            }
        }
        Value::String(s) => match s.trim().parse::<i64>() {
            Ok(i) => i,
            Err(e)
                if matches!(
                    e.kind(),
                    IntErrorKind::PosOverflow | IntErrorKind::NegOverflow
                ) =>
            {
                return Err(ErrorDiagrama::new(format!(
                    "'{clave}' de una matriz tiene que estar entre 1 y {maximo}: {}",
                    s.trim()
                )));
            }
            Err(_) => {
                return Err(ErrorDiagrama::new(format!(
                    "'{clave}' de una matriz tiene que ser un entero: '{}'",
                    s
                )));
            }
        },
        _ => {
            return Err(ErrorDiagrama::new(format!(
                "'{clave}' de una matriz tiene que ser un entero: {}",
                repr_val(valor)
            )));
        }
    };

    if !(1..=maximo as i64).contains(&n) {
        return Err(ErrorDiagrama::new(format!(
            "'{clave}' de una matriz tiene que estar entre 1 y {maximo}: {n}"
        )));
    }
    Ok(n as usize)
}

pub(super) fn filas_matriz(b: &Bloque) -> Result<Vec<Option<Vec<String>>>, ErrorDiagrama> {
    let Some(raw) = b.get("values").filter(|v| es_truthy(v)) else {
        return Ok(Vec::new());
    };
    let Some(arr) = raw.as_array() else {
        return Err(ErrorDiagrama::new(
            "'values' de una matriz tiene que ser una lista de filas",
        ));
    };

    if !arr.is_empty() && !arr.iter().any(Value::is_array) {
        let cols = dimension(b, "cols", arr.len().min(MAX_COLUMNAS), MAX_COLUMNAS)?;
        let num_filas = arr.len().div_ceil(cols);
        if num_filas > MAX_FILAS {
            return Err(ErrorDiagrama::new(format!(
                "la matriz tiene {num_filas} filas; el máximo es {MAX_FILAS}"
            )));
        }
        let mut filas = Vec::with_capacity(num_filas);
        for chunk in arr.chunks(cols) {
            let fila = chunk
                .iter()
                .map(|v| if v.is_null() { String::new() } else { texto(v) })
                .collect();
            filas.push(Some(fila));
        }
        return Ok(filas);
    }

    if arr.len() > MAX_FILAS {
        return Err(ErrorDiagrama::new(format!(
            "la matriz tiene {} filas; el máximo es {MAX_FILAS}",
            arr.len()
        )));
    }

    let mut filas = Vec::with_capacity(arr.len());
    for (i, item) in arr.iter().enumerate() {
        match item {
            Value::Null => filas.push(None),
            Value::Array(fila) => {
                if fila.len() > MAX_COLUMNAS {
                    return Err(ErrorDiagrama::new(format!(
                        "la fila {i} de la matriz tiene {} columnas; el máximo es {MAX_COLUMNAS}",
                        fila.len()
                    )));
                }
                filas.push(Some(
                    fila.iter()
                        .map(|v| if v.is_null() { String::new() } else { texto(v) })
                        .collect(),
                ));
            }
            _ => {
                return Err(ErrorDiagrama::new(
                    "cada fila de una matriz tiene que ser una lista (o null)",
                ));
            }
        }
    }
    Ok(filas)
}

pub(super) fn parse_int_par(v: &Value) -> Option<i64> {
    match v {
        Value::Number(n) => n
            .as_i64()
            .or_else(|| n.as_u64().and_then(|u| i64::try_from(u).ok())),
        Value::String(s) => s.trim().parse::<i64>().ok(),
        _ => None,
    }
}

pub(super) fn pares_highlight(b: &Bloque) -> Result<HashSet<(i64, i64)>, ErrorDiagrama> {
    Ok(pares_celdas(b, "highlight")?.into_iter().collect())
}

/// Celdas `(fila, columna)` de `clave`, como `"1,2; 0,0"` o `[[1, 2]]`, en orden y sin repetir.
pub(super) fn pares_celdas(b: &Bloque, clave: &str) -> Result<Vec<(i64, i64)>, ErrorDiagrama> {
    let mut celdas: Vec<(i64, i64)> = Vec::new();
    let Some(valor) = b.get(clave).filter(|v| es_truthy(v)) else {
        return Ok(celdas);
    };
    match valor {
        Value::String(s) => {
            for seg in s.split(';').filter(|p| !p.trim().is_empty()) {
                let partes: Vec<&str> = seg.split(',').collect();
                if partes.len() != 2 {
                    return Err(ErrorDiagrama::new(format!(
                        "celda de '{clave}' inválida: {seg:?} (se espera [fila, columna])"
                    )));
                }
                let Ok(i) = partes[0].trim().parse::<i64>() else {
                    return Err(ErrorDiagrama::new(format!(
                        "celda de '{clave}' inválida: {seg:?} (se espera [fila, columna])"
                    )));
                };
                let Ok(j) = partes[1].trim().parse::<i64>() else {
                    return Err(ErrorDiagrama::new(format!(
                        "celda de '{clave}' inválida: {seg:?} (se espera [fila, columna])"
                    )));
                };
                if !celdas.contains(&(i, j)) {
                    celdas.push((i, j));
                }
            }
        }
        Value::Array(arr) => {
            for par in arr {
                let Some(items) = par.as_array().filter(|a| a.len() == 2) else {
                    return Err(ErrorDiagrama::new(format!(
                        "celda de '{clave}' inválida: {par} (se espera [fila, columna])"
                    )));
                };
                let (Some(i), Some(j)) = (parse_int_par(&items[0]), parse_int_par(&items[1]))
                else {
                    return Err(ErrorDiagrama::new(format!(
                        "celda de '{clave}' inválida: {par} (se espera [fila, columna])"
                    )));
                };
                if !celdas.contains(&(i, j)) {
                    celdas.push((i, j));
                }
            }
        }
        otro => {
            return Err(ErrorDiagrama::new(format!(
                "celda de '{clave}' inválida: {} (se espera [fila, columna])",
                repr_val(otro)
            )));
        }
    }
    Ok(celdas)
}

pub(super) fn render_matrix(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    envolver_tipo("matrix", render_matrix_inner(c, b))
}

pub(super) fn render_matrix_inner(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let variante = match b.get("variant") {
        None => "static",
        Some(Value::String(s)) => s.as_str(),
        Some(otro) => {
            return Err(ErrorDiagrama::new(format!(
                "variante de matriz no soportada: {} (static, dynamic, jagged, flat, mapping, row_pointers o java)",
                repr_val(otro)
            )));
        }
    };

    match variante {
        "dynamic" | "pointers" => render_matrix_dinamica(c, b, false),
        "jagged" => render_matrix_dinamica(c, b, true),
        "flat" => render_matrix_plana(c, b),
        "mapping" => render_matrix_mapeo(c, b),
        "static" => render_matrix_estatica(c, b),
        "java" => render_matrix_java(c, b),
        "row_pointers" => render_matrix_punteros_bloque(c, b),
        "multiply" => render_matrix_multiply(c, b),
        "3d_slice" => render_matrix_3d_slice(c, b),
        otra => Err(ErrorDiagrama::new(format!(
            "variante de matriz no soportada: '{otra}' (static, dynamic, jagged, flat, mapping, row_pointers, java, multiply o 3d_slice)"
        ))),
    }
}

/// Las filas de una matriz de Java: `None` es una referencia `null`; `Some(vec![])`, un arreglo de
/// largo cero. Sin `values`, `rows` filas de `cols` celdas vacías.
pub(super) fn filas_matriz_java(b: &Bloque) -> Result<Vec<Option<Vec<String>>>, ErrorDiagrama> {
    let Some(raw) = b.get("values").filter(|v| !v.is_null()) else {
        let nf = dimension(b, "rows", 3, MAX_FILAS)?;
        let nc = dimension(b, "cols", 3, MAX_COLUMNAS)?;
        return Ok(vec![Some(vec![String::new(); nc]); nf]);
    };
    let Some(arr) = raw.as_array() else {
        return Err(ErrorDiagrama::new(
            "'values' de una matriz de Java tiene que ser una lista de filas (listas o null)",
        ));
    };
    if arr.len() > MAX_FILAS {
        return Err(ErrorDiagrama::new(format!(
            "la matriz tiene {} filas; el máximo es {MAX_FILAS}",
            arr.len()
        )));
    }
    arr.iter()
        .enumerate()
        .map(|(i, item)| match item {
            Value::Null => Ok(None),
            Value::Array(fila) if fila.len() > MAX_COLUMNAS => Err(ErrorDiagrama::new(format!(
                "la fila {i} de la matriz tiene {} columnas; el máximo es {MAX_COLUMNAS}",
                fila.len()
            ))),
            Value::Array(fila) => Ok(Some(
                fila.iter()
                    .map(|v| if v.is_null() { String::new() } else { texto(v) })
                    .collect(),
            )),
            _ => Err(ErrorDiagrama::new(format!(
                "la fila {i} de una matriz de Java tiene que ser una lista (o null)"
            ))),
        })
        .collect()
}

/// Una matriz de C con una tabla de punteros a filas y un solo bloque de datos: `m[i]` apunta al
/// índice `i * C` del bloque. Son dos reservas, y se liberan las dos.
pub(super) fn render_matrix_punteros_bloque(
    c: &mut Lienzo,
    b: &Bloque,
) -> Result<Punto, ErrorDiagrama> {
    let filas = filas_matriz(b)?;
    let nf = dimension(
        b,
        "rows",
        if filas.is_empty() { 2 } else { filas.len() },
        MAX_FILAS,
    )?;
    let nc_datos = filas.iter().flatten().map(Vec::len).max().unwrap_or(0);
    let nc = dimension(
        b,
        "cols",
        if nc_datos == 0 { 3 } else { nc_datos },
        MAX_COLUMNAS,
    )?;
    if let Some((i, f)) = filas
        .iter()
        .enumerate()
        .find(|(_, f)| f.as_ref().is_some_and(|f| f.len() > nc))
    {
        return Err(ErrorDiagrama::new(format!(
            "la fila {i} tiene {} valores y la matriz {nc} columnas",
            f.as_ref().map_or(0, Vec::len)
        )));
    }
    if nf * nc > MAX_CELDAS_PLANA {
        return Err(ErrorDiagrama::new(format!(
            "{nf} × {nc} = {} celdas; el bloque se dibuja con hasta {MAX_CELDAS_PLANA}",
            nf * nc
        )));
    }
    let nombre = str_o(b, "name", "m");
    let tipo = str_o(b, "elementType", "int");
    let sin_valores = flag_f(b, "blankValues");
    let sin_punteros = flag_f(b, "blankPointers");
    let resaltadas = pares_highlight(b)?;
    let top = encabezado(
        c,
        b,
        &format!("{tipo} **{nombre}: {nf} punteros a filas y un bloque de {nf} × {nc}"),
    );

    let x0 = 20.0_f64;
    let celda_w = 44.0_f64;
    let celda_h = 36.0_f64;
    let ptr_w = 64.0_f64;
    // La variable, la tabla de punteros (reserva 1) y el bloque de datos (reserva 2).
    let y_var = top + 10.0;
    c.t(
        x0,
        y_var + 16.0,
        &format!("{tipo} **{nombre}"),
        11.0,
        700,
        "textMain",
        "start",
        MONO,
    );
    let x_var = x0 + c.ancho_texto(&format!("{tipo} **{nombre}"), 11.0) + 10.0;
    c.r(x_var, y_var, 30.0, 24.0, "fillPointerBox", 1.4, 2.0);
    let y_ptr = y_var + 62.0;
    let x_ptr = x0 + 120.0;
    c.punto(x_var + 15.0, y_var + 12.0, "accentPrimary", 3.2);
    c.ruta(&[
        (x_var + 15.0, y_var + 12.0),
        (x_var + 15.0, y_ptr + celda_h / 2.0),
        (x_ptr - 3.0, y_ptr + celda_h / 2.0),
    ]);
    c.t(
        x_ptr,
        y_ptr - 22.0,
        &format!("reserva 1: {nf} × sizeof({tipo} *)"),
        9.5,
        700,
        "textSub",
        "start",
        SANS,
    );
    let y_dat = y_ptr + celda_h + 74.0;
    let x_dat = x0;
    for i in 0..nf {
        let x = x_ptr + i as f64 * ptr_w;
        c.r(x, y_ptr, ptr_w, celda_h, "fillPointerBox", 1.5, 0.0);
        c.t(
            x + ptr_w / 2.0,
            y_ptr - 6.0,
            &format!("{nombre}[{i}]"),
            9.5,
            700,
            "textSub",
            "middle",
            MONO,
        );
        if sin_punteros {
            c.vacio(x + 8.0, x + ptr_w - 8.0, y_ptr + celda_h - 9.0);
            continue;
        }
        let desde = (x + ptr_w / 2.0, y_ptr + celda_h / 2.0);
        c.punto(desde.0, desde.1, "accentPrimary", 3.2);
        let hasta = x_dat + (i * nc) as f64 * celda_w + 6.0;
        c.ruta(&[
            desde,
            (desde.0, y_ptr + celda_h + 16.0 + i as f64 * 6.0),
            (hasta, y_ptr + celda_h + 16.0 + i as f64 * 6.0),
            (hasta, y_dat - 3.0),
        ]);
    }
    let rotulo_datos = format!("reserva 2: {nf} × {nc} × sizeof({tipo}), contiguos");
    for i in 0..nf {
        for j in 0..nc {
            let k = i * nc + j;
            let x = x_dat + k as f64 * celda_w;
            let marcada = resaltadas.contains(&(i as i64, j as i64));
            c.r(
                x,
                y_dat,
                celda_w,
                celda_h,
                if marcada { "fillBadge" } else { "fillCell" },
                if j == 0 { 2.0 } else { 1.3 },
                0.0,
            );
            let valor = filas
                .get(i)
                .and_then(|f| f.as_ref())
                .and_then(|f| f.get(j))
                .map(String::as_str)
                .unwrap_or("");
            if sin_valores || valor.is_empty() {
                c.vacio(x + 8.0, x + celda_w - 8.0, y_dat + celda_h - 9.0);
            } else {
                c.t(
                    x + celda_w / 2.0,
                    y_dat + celda_h / 2.0 + 5.0,
                    valor,
                    13.0,
                    700,
                    "textMain",
                    "middle",
                    MONO,
                );
            }
            c.t(
                x + celda_w / 2.0,
                y_dat + celda_h + 13.0,
                &format!("[{k}]"),
                9.0,
                400,
                "textMuted",
                "middle",
                MONO,
            );
        }
        // La fila i ocupa del índice i*C al (i+1)*C - 1 del bloque.
        let xa = x_dat + (i * nc) as f64 * celda_w + 3.0;
        let xz = x_dat + ((i + 1) * nc) as f64 * celda_w - 3.0;
        let yb = y_dat + celda_h + 20.0;
        c.linea(xa, yb, xa, yb + 5.0, "strokeSub", 1.1, None, "");
        c.linea(xz, yb, xz, yb + 5.0, "strokeSub", 1.1, None, "");
        c.linea(xa, yb + 5.0, xz, yb + 5.0, "strokeSub", 1.1, None, "");
        c.t(
            (xa + xz) / 2.0,
            yb + 18.0,
            &format!("fila {i}: desde [{}]", i * nc),
            9.0,
            600,
            "textSub",
            "middle",
            SANS,
        );
    }
    c.t(
        x_dat,
        y_dat + celda_h + 60.0,
        &rotulo_datos,
        9.5,
        700,
        "textSub",
        "start",
        SANS,
    );
    let y_pie = y_dat + celda_h + 84.0;
    let pie = format!("liberar las dos reservas: free({nombre}[0]); free({nombre});");
    c.t(x0, y_pie, &pie, 10.5, 700, "textMain", "start", MONO);
    let ancho = (x_dat + (nf * nc) as f64 * celda_w)
        .max(x_ptr + nf as f64 * ptr_w)
        .max(x0 + c.ancho_texto(&pie, 10.5))
        .max(x_ptr + c.ancho_texto(&format!("reserva 1: {nf} × sizeof({tipo} *)"), 9.5));
    Ok((ancho + 20.0, y_pie + 10.0))
}

/// `int[][]` de Java: la variable en el stack refiere al arreglo exterior, que guarda una
/// referencia por fila; cada fila es un objeto aparte, con su propio largo.
pub(super) fn render_matrix_java(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let filas = filas_matriz_java(b)?;
    let nf = filas.len();
    let nombre = str_o(b, "name", "matriz");
    let tipo = str_o(b, "elementType", "int");
    let indices = flag_t(b, "showIndices");
    let sin_valores = flag_f(b, "blankValues");
    let sin_largos = flag_f(b, "blankLengths");
    let resaltadas = pares_highlight(b)?;
    let zonas = nombres_de_zonas(b);

    let inicio = encabezado(c, b, &format!("{tipo}[][] {nombre}"));
    let top = inicio + if zonas.is_some() { ALTO_ZONA } else { 0.0 };

    let celda_w = 50.0_f64;
    let celda_h = 40.0_f64;
    let paso_fila = 54.0_f64;
    let vacio_w = 14.0_f64;
    let y0 = top + 34.0;

    // La variable, en el stack.
    let var_w = 56.0_f64.max((nombre.chars().count() as f64 * 8.5 + 14.0).ceil());
    c.t(
        var_w / 2.0,
        y0 - 8.0,
        &nombre,
        12.0,
        700,
        "textMain",
        "middle",
        MONO,
    );
    c.r(0.0, y0, var_w, celda_h, "fillPointerBox", 1.75, 3.0);
    c.punto(var_w / 2.0, y0 + celda_h / 2.0, "accentPrimary", 3.2);

    // El arreglo exterior: una referencia por fila.
    let x_ext = var_w + if zonas.is_some() { 76.0 } else { 56.0 };
    let ext_w = 52.0_f64;
    let ext_rotulo = format!(
        "{tipo}[][] · length {}",
        if sin_largos {
            "__".to_string()
        } else {
            nf.to_string()
        }
    );
    c.t(
        x_ext,
        y0 - 8.0,
        &ext_rotulo,
        10.0,
        700,
        "textSub",
        "start",
        MONO,
    );
    let alto_ext = if nf == 0 {
        celda_h
    } else {
        nf as f64 * celda_h
    };
    c.linea(
        var_w / 2.0,
        y0 + celda_h / 2.0,
        x_ext - 3.0,
        y0 + celda_h / 2.0,
        "accentPrimary",
        1.6,
        Some("main"),
        "",
    );
    if nf == 0 {
        c.r(x_ext, y0, vacio_w, celda_h, "fillCell", 2.0, 0.0);
    }
    let ancho_rotulo = ext_rotulo.chars().count() as f64 * 6.2;
    let x_filas = x_ext + (ext_w + 84.0).max(ancho_rotulo + 28.0);
    let mut ancho = x_ext + ancho_rotulo + 10.0;

    if indices {
        let max_l = filas.iter().flatten().map(Vec::len).max().unwrap_or(0);
        for j in 0..max_l {
            c.t(
                x_filas + j as f64 * celda_w + celda_w / 2.0,
                y0 - 8.0,
                &format!("[{j}]"),
                10.5,
                700,
                "textSub",
                "middle",
                MONO,
            );
        }
    }

    for (i, fila) in filas.iter().enumerate() {
        let y = y0 + i as f64 * celda_h;
        let cy = y + celda_h / 2.0;
        c.r(x_ext, y, ext_w, celda_h, "fillPointerBox", 1.5, 0.0);
        c.t(
            x_ext + 6.0,
            y + 12.0,
            &format!("[{i}]"),
            9.0,
            400,
            "textSub",
            "start",
            MONO,
        );
        let Some(fila) = fila else {
            c.t(
                x_ext + ext_w / 2.0,
                cy + 7.0,
                "null",
                10.5,
                700,
                "textMuted",
                "middle",
                MONO,
            );
            continue;
        };
        // Cada fila es un objeto aparte: la posición en el dibujo no es la de la memoria.
        let yf = y0 + i as f64 * paso_fila;
        let cyf = yf + celda_h / 2.0;
        c.punto(x_ext + ext_w / 2.0, cy + 5.0, "accentPrimary", 3.2);
        c.linea(
            x_ext + ext_w / 2.0,
            cy + 5.0,
            x_filas - 3.0,
            cyf,
            "accentPrimary",
            1.6,
            Some("main"),
            "",
        );
        let largo = fila.len();
        if largo == 0 {
            c.r(x_filas, yf, vacio_w, celda_h, "fillCell", 2.0, 0.0);
        }
        for (j, v) in fila.iter().enumerate() {
            let x = x_filas + j as f64 * celda_w;
            let marcada = resaltadas.contains(&(i as i64, j as i64));
            c.r(
                x,
                yf,
                celda_w,
                celda_h,
                if marcada { "fillHighlight" } else { "fillCell" },
                1.5,
                0.0,
            );
            if !v.is_empty() && !sin_valores {
                c.t(
                    x + celda_w / 2.0,
                    cyf + 5.0,
                    v,
                    14.0,
                    700,
                    "textMain",
                    "middle",
                    MONO,
                );
            } else {
                c.vacio(x + 9.0, x + celda_w - 9.0, yf + celda_h - 9.0);
            }
        }
        let fin = x_filas
            + if largo == 0 {
                vacio_w
            } else {
                largo as f64 * celda_w
            };
        if largo > 0 {
            c.add(format!(
                r#"<rect x="{}" y="{yf:.1}" width="{}" height="{}" fill="none" stroke="{}" stroke-width="2"/>"#,
                fmt_num_clean(x_filas),
                fmt_num_clean(largo as f64 * celda_w),
                fmt_num_clean(celda_h),
                c.pal.stroke_main
            ));
        }
        let rotulo = format!(
            "{tipo}[] · length {}",
            if sin_largos {
                "__".to_string()
            } else {
                largo.to_string()
            }
        );
        c.t(
            fin + 8.0,
            cyf + 4.0,
            &rotulo,
            9.5,
            400,
            "textSub",
            "start",
            MONO,
        );
        ancho = ancho.max(fin + 8.0 + rotulo.chars().count() as f64 * 6.0 + 10.0);
    }
    if nf > 0 {
        c.add(format!(
            r#"<rect x="{}" y="{y0:.1}" width="{}" height="{}" fill="none" stroke="{}" stroke-width="2"/>"#,
            fmt_num_clean(x_ext),
            fmt_num_clean(ext_w),
            fmt_num_clean(alto_ext),
            c.pal.stroke_main
        ));
    }

    let ultima_fila = filas
        .iter()
        .rposition(Option::is_some)
        .map_or(0.0, |i| i as f64 * paso_fila + celda_h);
    let mut alto = y0 + alto_ext.max(celda_h).max(ultima_fila) + 10.0;
    if let Some((z_stack, z_heap)) = zonas {
        zona(c, -6.0, var_w + 10.0, inicio + 2.0, alto + 4.0, &z_stack);
        zona(c, x_ext - 16.0, ancho, inicio + 2.0, alto + 4.0, &z_heap);
        alto += 8.0;
    }
    Ok((ancho, alto))
}

pub(super) fn render_matrix_estatica(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let filas: Vec<Vec<String>> = filas_matriz(b)?
        .into_iter()
        .map(|f| f.unwrap_or_default())
        .collect();
    let def_rows = if filas.is_empty() { 3 } else { filas.len() };
    let nf = dimension(b, "rows", def_rows, MAX_FILAS)?;
    let max_cols = filas.iter().map(Vec::len).max().unwrap_or(0);
    let def_cols = if max_cols == 0 { 3 } else { max_cols };
    let nc = dimension(b, "cols", def_cols, MAX_COLUMNAS)?;

    let base = hex_b(b, "baseAddr", 0x1000);
    let paso = entero_b(b, "typeSize", 4, 1, 64);
    let nombre = str_o(b, "name", "m");
    let tipo = str_o(b, "elementType", "int");
    let direcciones = flag_f(b, "showAddresses");
    let indices = flag_t(b, "showIndices");
    let sin_valores = flag_f(b, "blankValues");
    let sin_dirs = flag_f(b, "blankAddrs");
    let resaltadas = pares_highlight(b)?;
    let filas_r = enteros_set(b, "highlightRows")?;
    let cols_r = enteros_set(b, "highlightCols")?;

    let mut extra = format!("{tipo} {nombre}[{nf}][{nc}]");
    if direcciones {
        extra.push_str(&format!(" | Base: {} | sizeof: {paso}B", fmt_hex(base)));
    }
    let top = encabezado(c, b, &extra);

    let x0 = 46.0_f64;
    let celda_w = 64.0_f64;
    let celda_h = if direcciones { 50.0 } else { 42.0 };
    let y0 = top + if indices { 26.0 } else { 8.0 };

    let valor_celda = |i: usize, j: usize| -> &str {
        filas
            .get(i)
            .and_then(|f| f.get(j))
            .map(String::as_str)
            .unwrap_or("")
    };

    if indices {
        for j in 0..nc {
            c.t(
                x0 + j as f64 * celda_w + celda_w / 2.0,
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

    for i in 0..nf {
        let y = y0 + i as f64 * celda_h;
        if indices {
            c.t(
                x0 - 8.0,
                y + celda_h / 2.0 + 4.0,
                &format!("[{i}]"),
                11.0,
                700,
                "textSub",
                "end",
                MONO,
            );
        }
        for j in 0..nc {
            let x = x0 + j as f64 * celda_w;
            let marcada = resaltadas.contains(&(i as i64, j as i64))
                || filas_r.contains(&(i as i64))
                || cols_r.contains(&(j as i64));
            c.r(
                x,
                y,
                celda_w,
                celda_h,
                if marcada { "fillHighlight" } else { "fillCell" },
                1.5,
                0.0,
            );
            let v = valor_celda(i, j);
            let centro_v = y + if direcciones {
                celda_h / 2.0 - 2.0
            } else {
                celda_h / 2.0 + 5.0
            };
            if !v.is_empty() && !sin_valores {
                c.t(
                    x + celda_w / 2.0,
                    centro_v,
                    v,
                    14.0,
                    700,
                    "textMain",
                    "middle",
                    MONO,
                );
            } else {
                c.vacio(x + 10.0, x + celda_w - 10.0, centro_v + 3.0);
            }
            if direcciones {
                let dir_txt = if sin_dirs {
                    "0x____".to_string()
                } else {
                    let offset_celdas = (i * nc + j) as i64;
                    fmt_hex(base.saturating_add(offset_celdas.saturating_mul(paso)))
                };
                c.t(
                    x + celda_w / 2.0,
                    y + celda_h - 7.0,
                    &dir_txt,
                    9.0,
                    400,
                    "textMain",
                    "middle",
                    MONO,
                );
            }
        }
    }

    c.add(format!(
        r#"<rect x="{}" y="{y0:.1}" width="{}" height="{}" fill="none" stroke="{}" stroke-width="2.25"/>"#,
        fmt_num_clean(x0),
        fmt_num_clean(nc as f64 * celda_w),
        fmt_num_clean(nf as f64 * celda_h),
        c.pal.stroke_main
    ));
    let mut ancho = x0 + nc as f64 * celda_w + 12.0;
    let mut alto = y0 + nf as f64 * celda_h + 8.0;

    if flag_f(b, "showLinear") {
        let lw = 52.0_f64;
        let lh = 36.0_f64;
        let l1 = "En memoria (fila por fila):";
        let l2 = format!("{nombre}[i][j] = *(&{nombre}[0][0] + i*{nc} + j)");
        let y = alto + 46.0;
        c.t(0.0, y - 34.0, l1, 10.0, 600, "textMuted", "start", MONO);
        c.t(0.0, y - 20.0, &l2, 10.0, 400, "textMuted", "start", MONO);
        ancho = ancho
            .max(c.ancho_texto(l1, 10.0) + 8.0)
            .max(c.ancho_texto(&l2, 10.0) + 8.0);
        for k in 0..(nf * nc) {
            let i = k / nc;
            let j = k % nc;
            let x = k as f64 * lw;
            let marcada = resaltadas.contains(&(i as i64, j as i64))
                || filas_r.contains(&(i as i64))
                || cols_r.contains(&(j as i64));
            c.t(
                x + lw / 2.0,
                y - 5.0,
                &format!("[{i}][{j}]"),
                9.0,
                400,
                "textMain",
                "middle",
                MONO,
            );
            c.r(
                x,
                y,
                lw,
                lh,
                if marcada { "fillHighlight" } else { "fillCell" },
                1.25,
                0.0,
            );
            let v = valor_celda(i, j);
            if !v.is_empty() && !sin_valores {
                c.t(
                    x + lw / 2.0,
                    y + lh / 2.0 + 5.0,
                    v,
                    13.0,
                    700,
                    "textMain",
                    "middle",
                    MONO,
                );
            } else {
                c.vacio(x + 8.0, x + lw - 8.0, y + lh - 9.0);
            }
            if direcciones {
                let dir_txt = if sin_dirs {
                    "0x____".to_string()
                } else {
                    fmt_hex(base.saturating_add((k as i64).saturating_mul(paso)))
                };
                c.t(
                    x + lw / 2.0,
                    y + lh + 13.0,
                    &dir_txt,
                    8.5,
                    400,
                    "textSub",
                    "middle",
                    MONO,
                );
            }
        }
        for i in 1..nf {
            let sep_x = i as f64 * nc as f64 * lw;
            c.linea(
                sep_x,
                y - 3.0,
                sep_x,
                y + lh + 3.0,
                "strokeMain",
                2.5,
                None,
                "",
            );
        }
        ancho = ancho.max((nf * nc) as f64 * lw + 4.0);
        alto = y + lh + if direcciones { 20.0 } else { 6.0 };
    }

    Ok((ancho, alto))
}

pub(super) fn render_matrix_plana(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let filas: Vec<Vec<String>> = filas_matriz(b)?
        .into_iter()
        .map(|f| f.unwrap_or_default())
        .collect();
    let def_rows = if filas.is_empty() { 3 } else { filas.len() };
    let nf = dimension(b, "rows", def_rows, MAX_FILAS)?;
    let max_cols = filas.iter().map(Vec::len).max().unwrap_or(0);
    let def_cols = if max_cols == 0 { 3 } else { max_cols };
    let nc = dimension(b, "cols", def_cols, MAX_COLUMNAS)?;

    if nf * nc > MAX_CELDAS_PLANA {
        return Err(ErrorDiagrama::new(format!(
            "la matriz plana tiene {} celdas; el máximo es {MAX_CELDAS_PLANA}",
            nf * nc
        )));
    }

    let base = hex_b(b, "baseAddr", 0x1000);
    let paso = entero_b(b, "typeSize", 4, 1, 64);
    let nombre = str_o(b, "name", "m");
    let tipo = str_o(b, "elementType", "int");
    let direcciones = flag_f(b, "showAddresses");
    let sin_valores = flag_f(b, "blankValues");
    let sin_dirs = flag_f(b, "blankAddrs");
    let indices = flag_t(b, "showIndices");
    let coordenadas = flag_t(b, "showCoords");
    let resaltadas = pares_highlight(b)?;
    let filas_r = enteros_set(b, "highlightRows")?;
    let cols_r = enteros_set(b, "highlightCols")?;

    let top = encabezado(
        c,
        b,
        &format!("{tipo} *{nombre} = malloc({nf} * {nc} * sizeof({tipo}))"),
    );

    let m_w = 56.0_f64.max((nombre.chars().count() as f64 * 8.5 + 14.0).ceil());
    let x0 = m_w + 56.0;
    let lw = 52.0_f64;
    let lh = 40.0_f64;
    let y = top + 32.0;

    c.t(
        m_w / 2.0,
        y - 8.0,
        &nombre,
        12.0,
        700,
        "textMain",
        "middle",
        MONO,
    );
    c.r(0.0, y, m_w, lh, "fillPointerBox", 1.75, 3.0);
    c.punto(m_w / 2.0, y + lh / 2.0, "accentPrimary", 3.2);
    c.linea(
        m_w / 2.0,
        y + lh / 2.0,
        x0 - 3.0,
        y + lh / 2.0,
        "accentPrimary",
        1.6,
        Some("main"),
        "",
    );

    for k in 0..(nf * nc) {
        let i = k / nc;
        let j = k % nc;
        let x = x0 + k as f64 * lw;
        let marcada = resaltadas.contains(&(i as i64, j as i64))
            || filas_r.contains(&(i as i64))
            || cols_r.contains(&(j as i64));
        if indices {
            c.t(
                x + lw / 2.0,
                y - 7.0,
                &format!("[{k}]"),
                10.0,
                700,
                "textSub",
                "middle",
                MONO,
            );
        }
        c.r(
            x,
            y,
            lw,
            lh,
            if marcada { "fillHighlight" } else { "fillCell" },
            1.25,
            0.0,
        );
        let v = filas
            .get(i)
            .and_then(|f| f.get(j))
            .map(String::as_str)
            .unwrap_or("");
        if !v.is_empty() && !sin_valores {
            c.t(
                x + lw / 2.0,
                y + lh / 2.0 + 5.0,
                v,
                13.0,
                700,
                "textMain",
                "middle",
                MONO,
            );
        } else {
            c.vacio(x + 8.0, x + lw - 8.0, y + lh - 9.0);
        }
        if coordenadas {
            c.t(
                x + lw / 2.0,
                y + lh + 13.0,
                &format!("({i},{j})"),
                9.0,
                400,
                "textMain",
                "middle",
                MONO,
            );
        }
        if direcciones {
            let dir_txt = if sin_dirs {
                "0x____".to_string()
            } else {
                fmt_hex(base.saturating_add((k as i64).saturating_mul(paso)))
            };
            c.t(
                x + lw / 2.0,
                y + lh + if coordenadas { 26.0 } else { 13.0 },
                &dir_txt,
                8.5,
                400,
                "textSub",
                "middle",
                MONO,
            );
        }
    }

    c.add(format!(
        r#"<rect x="{}" y="{y:.1}" width="{}" height="{}" fill="none" stroke="{}" stroke-width="2.25"/>"#,
        fmt_num_clean(x0),
        fmt_num_clean((nf * nc) as f64 * lw),
        fmt_num_clean(lh),
        c.pal.stroke_main
    ));
    for i in 1..nf {
        let sep_x = x0 + i as f64 * nc as f64 * lw;
        c.linea(
            sep_x,
            y - 3.0,
            sep_x,
            y + lh + 3.0,
            "strokeMain",
            2.5,
            None,
            "",
        );
    }

    let mut alto =
        y + lh + if coordenadas { 13.0 } else { 0.0 } + if direcciones { 13.0 } else { 0.0 } + 18.0;
    let mut ancho = x0 + (nf * nc) as f64 * lw + 6.0;

    if flag_t(b, "showFormula") {
        let formula = format!("{nombre}[i * {nc} + j] es la celda (i, j)");
        if x0 + c.ancho_texto(&formula, 10.0) + 8.0 > ancho {
            let f1 = format!("{nombre}[i * {nc} + j]");
            let f2 = "es la celda (i, j)";
            c.t(x0, alto, &f1, 10.0, 400, "textMuted", "start", MONO);
            c.t(x0, alto + 14.0, f2, 10.0, 400, "textMuted", "start", MONO);
            ancho = ancho
                .max(x0 + c.ancho_texto(&f1, 10.0) + 8.0)
                .max(x0 + c.ancho_texto(f2, 10.0) + 8.0);
            alto += 20.0;
        } else {
            c.t(x0, alto, &formula, 10.0, 400, "textMuted", "start", MONO);
            alto += 6.0;
        }
    }

    if flag_f(b, "showLogical") {
        let mut sub_bloque = Bloque::new();
        for clave in [
            "values",
            "rows",
            "cols",
            "highlight",
            "highlightRows",
            "highlightCols",
            "blankValues",
        ] {
            if let Some(v) = b.get(clave) {
                sub_bloque.insert(clave.to_string(), v.clone());
            }
        }
        sub_bloque.insert(
            "subtitle".to_string(),
            Value::String("Vista lógica".to_string()),
        );
        let mut sub = sub_lienzo(c);
        let (ancho_m, alto_m) = render_matrix(&mut sub, &sub_bloque)?;
        agregar_sub_lienzo(c, 0.0, alto + 10.0, sub);
        ancho = ancho.max(ancho_m);
        alto = alto + 10.0 + alto_m;
    }

    Ok((ancho, alto))
}

/// Variante `multiply`: `A (m×k) × B (k×n) = C (m×n)` con fila `i`, columna `j` y producto escalar.
fn render_matrix_multiply(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let leer_mat = |clave: &str, defecto: Vec<Vec<i64>>| -> Vec<Vec<i64>> {
        match b.get(clave).and_then(Value::as_array) {
            Some(rows) if !rows.is_empty() => rows
                .iter()
                .filter_map(Value::as_array)
                .map(|r| r.iter().map(|v| v.as_i64().unwrap_or(0)).collect())
                .collect(),
            _ => defecto,
        }
    };
    let a = leer_mat("a", vec![vec![1, 2, 3], vec![4, 5, 6]]);
    let bm = leer_mat("b", vec![vec![7, 8], vec![9, 10], vec![11, 12]]);
    let m = a.len();
    let k = a.first().map_or(0, Vec::len);
    let k2 = bm.len();
    let n = bm.first().map_or(0, Vec::len);
    if m == 0 || k == 0 || n == 0 || k != k2 {
        return Err(ErrorDiagrama::new(format!(
            "dimensiones incompatibles para multiplicación: A({m}×{k}) × B({k2}×{n})"
        )));
    }
    let mut prod = vec![vec![0i64; n]; m];
    for i in 0..m {
        for j in 0..n {
            for t in 0..k {
                prod[i][j] += a[i][t] * bm[t][j];
            }
        }
    }
    let hi_r = b
        .get("highlightRow")
        .and_then(Value::as_u64)
        .map_or(0, |u| (u as usize).min(m - 1));
    let hi_c = b
        .get("highlightCol")
        .and_then(Value::as_u64)
        .map_or(0, |u| (u as usize).min(n - 1));
    let en_blanco = flag_f(b, "blankValues");

    let top = encabezado(c, b, &format!("A ({m}×{k}) × B ({k}×{n}) = C ({m}×{n})"));
    let cw = 36.0;
    let ch = 30.0;
    let y0 = top + 24.0;
    let mut x = 16.0;

    let dibujar_m = |c: &mut Lienzo,
                     mat: &[Vec<i64>],
                     x_ini: f64,
                     etiqueta: &str,
                     resaltar: &dyn Fn(usize, usize) -> bool,
                     ocultar: bool|
     -> f64 {
        let nf = mat.len();
        let nc = mat[0].len();
        let mw = nc as f64 * cw;
        c.t(
            x_ini + mw / 2.0,
            y0 - 8.0,
            &format!("{etiqueta} ({nf}×{nc})"),
            10.5,
            700,
            "textSub",
            "middle",
            MONO,
        );
        for (i, fila) in mat.iter().enumerate() {
            for (j, &val) in fila.iter().enumerate() {
                let cx = x_ini + j as f64 * cw;
                let cy = y0 + i as f64 * ch;
                let hi = resaltar(i, j);
                c.r(
                    cx,
                    cy,
                    cw,
                    ch,
                    if hi { "fillHighlight" } else { "fillCell" },
                    if hi { 1.8 } else { 1.2 },
                    0.0,
                );
                if ocultar {
                    c.vacio(cx + 6.0, cx + cw - 6.0, cy + ch - 7.0);
                } else {
                    c.t(
                        cx + cw / 2.0,
                        cy + ch / 2.0 + 4.0,
                        &val.to_string(),
                        11.5,
                        if hi { 700 } else { 500 },
                        if hi { "accentPrimary" } else { "textMain" },
                        "middle",
                        MONO,
                    );
                }
            }
        }
        x_ini + mw
    };

    let x_a_fin = dibujar_m(c, &a, x, "A", &|i, _| i == hi_r, false);
    let ym = y0 + (m.max(k) as f64 * ch) / 2.0 + 4.0;
    c.t(
        x_a_fin + 16.0,
        ym,
        "×",
        16.0,
        700,
        "textMain",
        "middle",
        SANS,
    );
    x = x_a_fin + 32.0;

    let x_b_fin = dibujar_m(c, &bm, x, "B", &|_, j| j == hi_c, false);
    c.t(
        x_b_fin + 16.0,
        ym,
        "=",
        16.0,
        700,
        "textMain",
        "middle",
        SANS,
    );
    x = x_b_fin + 32.0;

    let x_c_fin = dibujar_m(c, &prod, x, "C", &|i, j| i == hi_r && j == hi_c, en_blanco);

    let y_pie = y0 + m.max(k) as f64 * ch + 22.0;
    let terminos: Vec<String> = (0..k)
        .map(|t| format!("{}·{}", a[hi_r][t], bm[t][hi_c]))
        .collect();
    let formula = if en_blanco {
        format!("C[{hi_r}][{hi_c}] = {} = ____", terminos.join(" + "))
    } else {
        format!(
            "C[{hi_r}][{hi_c}] = {} = {}",
            terminos.join(" + "),
            prod[hi_r][hi_c]
        )
    };
    c.t(
        16.0,
        y_pie,
        &formula,
        10.5,
        700,
        "accentPrimary",
        "start",
        MONO,
    );
    let max_x = (x_c_fin + 16.0).max(16.0 + c.ancho_texto(&formula, 10.5) + 16.0);
    Ok((max_x, y_pie + 14.0))
}

/// Variante `3d_slice`: capas 2D desplazadas representando una matriz tridimensional `m[Z][Y][X]`.
fn render_matrix_3d_slice(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let nombre = str_o(b, "name", "m");
    let capas: Vec<Vec<Vec<String>>> = match b.get("layers").and_then(Value::as_array) {
        Some(arr) if !arr.is_empty() => arr
            .iter()
            .take(5)
            .filter_map(Value::as_array)
            .map(|mat| {
                mat.iter()
                    .filter_map(Value::as_array)
                    .map(|row| row.iter().map(texto).collect())
                    .collect()
            })
            .collect(),
        _ => vec![
            vec![vec!["1".into(), "2".into()], vec!["3".into(), "4".into()]],
            vec![vec!["5".into(), "6".into()], vec!["7".into(), "8".into()]],
            vec![
                vec!["9".into(), "10".into()],
                vec!["11".into(), "12".into()],
            ],
        ],
    };
    let z = capas.len();
    let nf = capas.first().map_or(0, Vec::len);
    let nc = capas.first().and_then(|m| m.first()).map_or(0, Vec::len);
    if z == 0 || nf == 0 || nc == 0 {
        return Err(ErrorDiagrama::new(
            "'layers' debe contener matrices no vacías",
        ));
    }
    let hi_z = b
        .get("highlightLayer")
        .and_then(Value::as_u64)
        .map(|u| u as usize);
    let top = encabezado(c, b, &format!("{nombre}[{z}][{nf}][{nc}]"));
    let cw = 38.0;
    let ch = 30.0;
    let dx = 42.0;
    let dy = 26.0;
    let x0 = 20.0;
    let y0 = top + 24.0;

    // Dibujar de la capa más profunda (z-1) a la frontal (0) para dar sensación de profundidad
    for k in (0..z).rev() {
        let lx = x0 + k as f64 * dx;
        let ly = y0 + (z - 1 - k) as f64 * dy;
        let hi = hi_z == Some(k);
        let mw = nc as f64 * cw;
        let mh = nf as f64 * ch;
        c.r(
            lx - 4.0,
            ly - 18.0,
            mw + 8.0,
            mh + 22.0,
            if hi { "fillHighlight" } else { "fillCell" },
            if hi { 2.0 } else { 1.3 },
            4.0,
        );
        c.t(
            lx,
            ly - 5.0,
            &format!("{nombre}[{k}]"),
            9.5,
            700,
            if hi { "accentPrimary" } else { "textSub" },
            "start",
            MONO,
        );
        for (i, fila) in capas[k].iter().enumerate() {
            for (j, val) in fila.iter().enumerate() {
                let cx = lx + j as f64 * cw;
                let cy = ly + i as f64 * ch;
                c.r(cx, cy, cw, ch, "fillPointerBox", 1.1, 0.0);
                c.t(
                    cx + cw / 2.0,
                    cy + ch / 2.0 + 4.0,
                    val,
                    11.0,
                    700,
                    "textMain",
                    "middle",
                    MONO,
                );
            }
        }
    }

    let max_x = x0 + (z - 1) as f64 * dx + nc as f64 * cw + 24.0;
    let max_y = y0 + (z - 1) as f64 * dy + nf as f64 * ch + 20.0;
    Ok((max_x, max_y))
}
