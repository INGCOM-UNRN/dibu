use super::*;

// ---------------------------------------------------------------------------
// Análisis de algoritmos: tabla de costos por línea
// ---------------------------------------------------------------------------

/// Modelo resuelto (sin SVG) de una tabla de costos por línea (`cost_table`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModeloCosto {
    pub filas: Vec<Vec<String>>,
    pub total_texto: Option<String>,
}

/// Parsea y resuelve filas y total de `cost_table` independientemente de `Lienzo`.
pub fn resolver_cost_table(b: &Bloque) -> Result<ModeloCosto, ErrorDiagrama> {
    let lineas = lista_de(b, "lines", "una tabla de costos")?;
    if lineas.len() > MAX_LINEAS_COSTO {
        return Err(ErrorDiagrama::new(format!(
            "la tabla de costos tiene {} líneas; el máximo es {MAX_LINEAS_COSTO}",
            lineas.len()
        )));
    }
    let sin_costos = b.get("blankCosts").is_some_and(es_truthy);
    let sin_veces = b.get("blankTimes").is_some_and(es_truthy);

    let mut filas = Vec::with_capacity(lineas.len());
    for (idx, linea) in lineas.iter().enumerate() {
        let n = idx + 1;
        let (cod, costo, veces) = if let Some(obj) = linea.as_object() {
            (
                obj.get("code").map(texto).unwrap_or_default(),
                obj.get("cost").map(texto).unwrap_or_default(),
                obj.get("times").map(texto).unwrap_or_default(),
            )
        } else if let Some(arr) = linea.as_array() {
            if (1..=3).contains(&arr.len()) {
                (
                    arr.first().map(texto).unwrap_or_default(),
                    arr.get(1).map(texto).unwrap_or_default(),
                    arr.get(2).map(texto).unwrap_or_default(),
                )
            } else {
                (texto(linea), String::new(), String::new())
            }
        } else {
            (texto(linea), String::new(), String::new())
        };

        filas.push(vec![
            n.to_string(),
            cod,
            if sin_costos { String::new() } else { costo },
            if sin_veces { String::new() } else { veces },
        ]);
    }

    let total = b.get("total").filter(|v| !v.is_null());
    let blank_total = b.get("blankTotal").is_some_and(es_truthy);
    let total_texto = if total.is_some() || blank_total {
        let sufijo = if blank_total {
            "_".repeat(24)
        } else {
            total.map(texto).unwrap_or_default()
        };
        Some(format!("T(n) = {sufijo}"))
    } else {
        None
    };

    Ok(ModeloCosto { filas, total_texto })
}

pub(super) fn render_cost_table(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let modelo = resolver_cost_table(b)?;

    let top = encabezado(c, b, "");
    let (mut ancho, alto) = tabla(
        c,
        0.0,
        top + 6.0,
        &["#", "código", "costo", "veces"],
        &modelo.filas,
        TablaOpts {
            izquierda: &[1],
            min_w: 30.0,
            ..TablaOpts::default()
        },
    );

    let mut y = top + 6.0 + alto;
    if let Some(ref msg) = modelo.total_texto {
        y += 22.0;
        c.t(0.0, y, msg, 12.0, 700, "textMain", "start", MONO);
        ancho = ancho.max(c.ancho_texto(msg, 12.0));
    }

    Ok((ancho, y + 8.0))
}

// ---------------------------------------------------------------------------
// Tabla de traza: variables o statics (pila / cola)
// ---------------------------------------------------------------------------

/// Una celda de entrada, condición o salida: `—` si no hubo, `''` si fue una cadena vacía, y en
/// blanco (para completar) si es `null` o si se oculta.
pub(super) fn celda_programa(
    fila: &serde_json::Map<String, Value>,
    clave: &str,
    oculta: bool,
) -> String {
    match fila.get(clave) {
        _ if oculta => String::new(),
        None => "—".to_string(),
        Some(Value::Null) => String::new(),
        Some(Value::String(t)) if t.is_empty() => "''".to_string(),
        Some(Value::Bool(true)) => "True".to_string(),
        Some(Value::Bool(false)) => "False".to_string(),
        Some(Value::Array(a)) => a.iter().map(texto).collect::<Vec<_>>().join(", "),
        Some(v) => texto(v),
    }
}

/// `trace_table` con `variant: program`: la prueba de escritorio de un programa, con la entrada
/// que consume, la condición que evalúa y la salida que emite, además de las variables.
pub(super) fn render_traza_programa(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let columnas: Vec<String> = match b.get("columns") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(a)) => a.iter().map(texto).collect(),
        Some(_) => {
            return Err(ErrorDiagrama::new(
                "'columns' de una traza tiene que ser una lista",
            ))
        }
    };
    let filas_v: &[Value] = match b.get("rows") {
        Some(Value::Array(a)) if !a.is_empty() => a,
        _ => return Err(ErrorDiagrama::new("la traza no tiene filas ('rows')")),
    };
    if filas_v.len() > MAX_FILAS_TRAZA {
        return Err(ErrorDiagrama::new(format!(
            "la traza tiene {} filas; el máximo es {MAX_FILAS_TRAZA}",
            filas_v.len()
        )));
    }
    let vacia = serde_json::Map::new();
    let mut filas: Vec<(&serde_json::Map<String, Value>, Vec<Value>)> = Vec::new();
    for (i, f) in filas_v.iter().enumerate() {
        match f {
            Value::Object(o) => {
                let valores = match o.get("values") {
                    None | Some(Value::Null) => Vec::new(),
                    Some(Value::Array(a)) => a.clone(),
                    Some(_) => {
                        return Err(ErrorDiagrama::new(format!(
                            "fila {i}: 'values' tiene que ser una lista"
                        )))
                    }
                };
                filas.push((o, valores));
            }
            Value::Array(a) => filas.push((&vacia, a.clone())),
            _ => {
                return Err(ErrorDiagrama::new(format!(
                    "fila {i}: cada fila es un objeto ({{step, input, check, values, output}}) o una lista de valores"
                )));
            }
        }
        if filas[i].1.len() > columnas.len() {
            return Err(ErrorDiagrama::new(format!(
                "la fila {i} de la traza tiene {} valores y hay {} columnas",
                filas[i].1.len(),
                columnas.len()
            )));
        }
    }
    let hay = |clave: &str| filas.iter().any(|(o, _)| o.contains_key(clave));
    let (con_etapa, con_paso, con_entrada, con_cond, con_salida) = (
        hay("stage"),
        hay("step"),
        hay("input"),
        hay("check"),
        hay("output"),
    );
    if columnas.len()
        + [con_etapa, con_paso, con_entrada, con_cond, con_salida]
            .iter()
            .filter(|x| **x)
            .count()
        > MAX_COLS_TRAZA + 3
    {
        return Err(ErrorDiagrama::new(format!(
            "la traza tiene demasiadas columnas (máximo {MAX_COLS_TRAZA} variables)"
        )));
    }
    let sin_valores = b.get("blankValues").is_some_and(es_truthy);

    let mut encabezados: Vec<String> = Vec::new();
    let mut izquierda: Vec<usize> = Vec::new();
    if con_etapa {
        izquierda.push(encabezados.len());
        encabezados.push("Etapa".to_string());
    }
    if con_paso {
        izquierda.push(encabezados.len());
        encabezados.push(str_o(b, "stepHeader", "Paso"));
    }
    if con_entrada {
        encabezados.push(str_o(b, "inputHeader", "Entrada"));
    }
    encabezados.extend(columnas.iter().cloned());
    if con_cond {
        encabezados.push(str_o(b, "condition", "Condición"));
    }
    if con_salida {
        encabezados.push(str_o(b, "outputHeader", "Salida"));
    }

    let mut celdas: Vec<Vec<String>> = Vec::with_capacity(filas.len());
    let mut etapa_anterior: Option<String> = None;
    for (o, valores) in &filas {
        let ocultas: Vec<String> = match o.get("blanks") {
            Some(Value::Array(a)) => a.iter().map(texto).collect(),
            Some(Value::String(t)) => vec![t.clone()],
            _ => Vec::new(),
        };
        let oculta = |nombre: &str| ocultas.iter().any(|x| x == nombre);
        let mut fila = Vec::with_capacity(encabezados.len());
        if con_etapa {
            let etapa =
                o.get("stage")
                    .filter(|v| !v.is_null())
                    .map(texto)
                    .map(|e| match e.as_str() {
                        "initial" => "estado inicial".to_string(),
                        "iteration" => "iteración".to_string(),
                        "output" => "salida".to_string(),
                        _ => e,
                    });
            // La etapa se escribe en la primera fila de cada tramo; un espacio no es un casillero.
            let celda = match &etapa {
                Some(e) if etapa_anterior.as_ref() != Some(e) => e.clone(),
                _ => " ".to_string(),
            };
            if etapa.is_some() {
                etapa_anterior = etapa;
            }
            fila.push(if oculta("stage") {
                String::new()
            } else {
                celda
            });
        }
        if con_paso {
            fila.push(if oculta("step") {
                String::new()
            } else {
                o.get("step").map(texto).unwrap_or_else(|| " ".to_string())
            });
        }
        if con_entrada {
            fila.push(celda_programa(o, "input", oculta("input")));
        }
        // Una fila sin `values` no muestra las variables (un espacio no es un casillero); un
        // `null` o una lista corta quedan para completar, como en las filas posicionales.
        let sin_variables = !o.is_empty() && !o.contains_key("values");
        for (j, col) in columnas.iter().enumerate() {
            let v = valores.get(j);
            fila.push(match v {
                _ if oculta(col) => String::new(),
                _ if sin_variables => " ".to_string(),
                _ if sin_valores => String::new(),
                None | Some(Value::Null) => String::new(),
                Some(v) => texto(v),
            });
        }
        if con_cond {
            fila.push(celda_programa(o, "check", sin_valores || oculta("check")));
        }
        if con_salida {
            fila.push(celda_programa(o, "output", sin_valores || oculta("output")));
        }
        celdas.push(fila);
    }

    let top = encabezado(c, b, "");
    let enc_refs: Vec<&str> = encabezados.iter().map(String::as_str).collect();
    let (ancho, alto) = tabla(
        c,
        0.0,
        top + 6.0,
        &enc_refs,
        &celdas,
        TablaOpts {
            izquierda: &izquierda,
            ..TablaOpts::default()
        },
    );
    Ok((ancho, top + 6.0 + alto + 8.0))
}

pub(super) fn render_trace_table(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    if b.get("variant").and_then(Value::as_str) == Some("program") {
        return render_traza_programa(c, b);
    }
    let ops_raw = lista_o_vacia(b, "operations")?;
    if ops_raw.len() > MAX_FILAS_TRAZA {
        return Err(ErrorDiagrama::new(format!(
            "la traza tiene {} operaciones; el máximo es {MAX_FILAS_TRAZA}",
            ops_raw.len()
        )));
    }
    let operaciones: Vec<String> = ops_raw.iter().map(texto).collect();
    let top = encabezado(c, b, "");

    if let Some(cols_val) = b.get("columns").filter(|v| !v.is_null()) {
        let Some(cols_arr) = cols_val.as_array().filter(|a| !a.is_empty()) else {
            return Err(ErrorDiagrama::new(
                "'columns' de una traza tiene que ser una lista con al menos una columna",
            ));
        };
        if cols_arr.len() > MAX_COLS_TRAZA {
            return Err(ErrorDiagrama::new(format!(
                "la traza tiene {} columnas; el máximo es {MAX_COLS_TRAZA}",
                cols_arr.len()
            )));
        }
        let mut encabezados: Vec<String> = cols_arr.iter().map(texto).collect();
        let filas_dato: &[Value] = match b.get("rows") {
            None => &[],
            Some(v) if !es_truthy(v) => &[],
            Some(Value::Array(arr)) => {
                if arr.len() > MAX_FILAS_TRAZA {
                    return Err(ErrorDiagrama::new(format!(
                        "la traza tiene {} filas; el máximo es {MAX_FILAS_TRAZA}",
                        arr.len()
                    )));
                }
                if !arr.iter().all(Value::is_array) {
                    return Err(ErrorDiagrama::new(
                        "'rows' de una traza tiene que ser una lista de filas",
                    ));
                }
                arr.as_slice()
            }
            Some(_) => {
                return Err(ErrorDiagrama::new(
                    "'rows' de una traza tiene que ser una lista de filas",
                ));
            }
        };

        let sin_valores = b.get("blankValues").is_some_and(es_truthy);
        let row_count = entero_b(b, "rowCount", 0, 0, 30) as usize;
        let cantidad = filas_dato.len().max(operaciones.len()).max(row_count);
        if cantidad == 0 {
            return Err(ErrorDiagrama::new(
                "la traza no tiene filas (usar rows, operations o rowCount)",
            ));
        }

        let num_cols = encabezados.len();
        let mut filas = Vec::with_capacity(cantidad);
        for i in 0..cantidad {
            let dato: &[Value] = filas_dato
                .get(i)
                .and_then(Value::as_array)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            if dato.len() > num_cols {
                return Err(ErrorDiagrama::new(format!(
                    "la fila {i} de la traza tiene {} valores y hay {num_cols} columnas",
                    dato.len()
                )));
            }
            let mut fila = Vec::with_capacity(num_cols + usize::from(!operaciones.is_empty()));
            if !operaciones.is_empty() {
                fila.push(operaciones.get(i).cloned().unwrap_or_default());
            }
            for v in dato {
                fila.push(if sin_valores { String::new() } else { texto(v) });
            }
            while fila.len() < num_cols + usize::from(!operaciones.is_empty()) {
                fila.push(String::new());
            }
            filas.push(fila);
        }

        let izquierda: &[usize] = if !operaciones.is_empty() {
            encabezados.insert(0, str_o(b, "operationHeader", "Instrucción"));
            &[0]
        } else {
            &[]
        };
        let enc_refs: Vec<&str> = encabezados.iter().map(String::as_str).collect();
        let (ancho, alto) = tabla(
            c,
            0.0,
            top + 6.0,
            &enc_refs,
            &filas,
            TablaOpts {
                izquierda,
                ..TablaOpts::default()
            },
        );
        return Ok((ancho, top + 6.0 + alto + 8.0));
    }

    if operaciones.is_empty() {
        return Err(ErrorDiagrama::new(
            "la traza no tiene filas (usar operations, o columns y rows)",
        ));
    }

    let cap = entero_b(b, "capacity", 6, 3, 10) as usize;
    let pila = b.get("variant").and_then(Value::as_str) == Some("stack");
    let puntero = str_o(
        b,
        "pointerHeader",
        if pila {
            "Puntero TOPE"
        } else {
            "Punteros / Índ."
        },
    );
    let marca = str_o(
        b,
        "pointerLabel",
        if pila { "TOPE: ___" } else { "F:___ R:___" },
    );
    let mostrar_indices = b.get("showIndexHeader").map(es_truthy).unwrap_or(true);
    let indices: Vec<String> = if mostrar_indices {
        (0..cap).map(|i| format!("[{i}]")).collect()
    } else {
        vec![" ".to_string(); cap]
    };

    let mut encabezados: Vec<String> = Vec::with_capacity(cap + 2);
    encabezados.push("Operación / Instrucción C".to_string());
    encabezados.extend(indices);
    encabezados.push(puntero);

    let mut filas = Vec::with_capacity(operaciones.len());
    for op in operaciones {
        let mut fila = Vec::with_capacity(cap + 2);
        fila.push(op);
        fila.extend(std::iter::repeat_n(String::new(), cap));
        fila.push(marca.clone());
        filas.push(fila);
    }

    let enc_refs: Vec<&str> = encabezados.iter().map(String::as_str).collect();
    let izq_cols = [0, cap + 1];
    let (ancho, alto) = tabla(
        c,
        0.0,
        top + 6.0,
        &enc_refs,
        &filas,
        TablaOpts {
            izquierda: &izq_cols,
            fila_h: 36.0,
            min_w: 40.0,
            ..TablaOpts::default()
        },
    );
    Ok((ancho, top + 6.0 + alto + 8.0))
}
