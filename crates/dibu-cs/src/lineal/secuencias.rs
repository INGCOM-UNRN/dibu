use super::*;

// ---------------------------------------------------------------------------
// Secuencia de Python (`array` con `variant: python_sequence`): índices y cortes
// ---------------------------------------------------------------------------

pub(super) const MAX_SECUENCIA: usize = 16;

/// Un valor como lo escribe `repr()` de Python.
pub(super) fn repr_python(v: &Value) -> String {
    match v {
        Value::Null => "None".to_string(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::String(s) => repr_cadena_python(s),
        Value::Array(a) => format!(
            "[{}]",
            a.iter().map(repr_python).collect::<Vec<_>>().join(", ")
        ),
        otro => texto(otro),
    }
}

pub(super) fn repr_cadena_python(s: &str) -> String {
    if s.contains('\'') && !s.contains('"') {
        format!("\"{}\"", s.replace('\\', "\\\\"))
    } else {
        format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'"))
    }
}

/// Un límite de un corte: entero o ausente (`null`).
pub(super) fn limite_corte(
    corte: &serde_json::Map<String, Value>,
    clave: &str,
) -> Result<Option<i64>, ErrorDiagrama> {
    match corte.get(clave) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(n)) if n.as_i64().is_some() => Ok(n.as_i64()),
        Some(Value::String(t)) if t.trim().is_empty() => Ok(None),
        Some(Value::String(t)) => t.trim().parse::<i64>().map(Some).map_err(|_| {
            ErrorDiagrama::new(format!(
                "'{clave}' del corte tiene que ser un entero: '{t}'"
            ))
        }),
        Some(otro) => Err(ErrorDiagrama::new(format!(
            "'{clave}' del corte tiene que ser un entero: {}",
            repr_val(otro)
        ))),
    }
}

/// `slice(inicio, fin, paso).indices(n)` de Python y los índices que selecciona.
pub(super) fn indices_corte(
    n: usize,
    inicio: Option<i64>,
    fin: Option<i64>,
    paso: Option<i64>,
) -> Result<(i64, i64, i64, Vec<usize>), ErrorDiagrama> {
    let paso = paso.unwrap_or(1);
    if paso == 0 {
        return Err(ErrorDiagrama::new("el paso de un corte no puede ser 0"));
    }
    let n = n as i64;
    let (inferior, superior) = if paso > 0 { (0, n) } else { (-1, n - 1) };
    let ajustar = |v: Option<i64>, defecto: i64| match v {
        None => defecto,
        Some(v) if v < 0 => (v + n).max(inferior),
        Some(v) => v.min(superior),
    };
    let i0 = ajustar(inicio, if paso > 0 { inferior } else { superior });
    let i1 = ajustar(fin, if paso > 0 { superior } else { inferior });
    let mut elegidos = Vec::new();
    let mut i = i0;
    while (paso > 0 && i < i1) || (paso < 0 && i > i1) {
        elegidos.push(i as usize);
        i += paso;
    }
    Ok((i0, i1, paso, elegidos))
}

pub(super) fn render_secuencia_python(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let tipo = str_o(b, "kind", "list");
    let (abre, cierra, nombre_defecto) = match tipo.as_str() {
        "list" => ("[", "]", "a"),
        "tuple" => ("(", ")", "t"),
        "str" => ("'", "'", "s"),
        otro => {
            return Err(ErrorDiagrama::new(format!(
                "'kind' de una secuencia de Python: '{otro}' (list, tuple o str)"
            )));
        }
    };
    // Los elementos, como Value; en una cadena, cada punto de código es un elemento.
    let elementos: Vec<Value> = match b.get("values") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::String(t)) if tipo == "str" => {
            t.chars().map(|ch| Value::String(ch.to_string())).collect()
        }
        Some(Value::Array(a)) => a.clone(),
        Some(otro) => {
            return Err(ErrorDiagrama::new(format!(
                "'values' de una secuencia tiene que ser una lista{}: {}",
                if tipo == "str" { " o un texto" } else { "" },
                repr_val(otro)
            )));
        }
    };
    if elementos.len() > MAX_SECUENCIA {
        return Err(ErrorDiagrama::new(format!(
            "la secuencia tiene {} elementos; el máximo es {MAX_SECUENCIA}",
            elementos.len()
        )));
    }
    let n = elementos.len();
    let nombre = str_o(b, "name", nombre_defecto);
    let indices = flag_t(b, "showIndices");
    let negativos = flag_f(b, "showNegativeIndices") || flag_f(b, "dualIndices");
    let fronteras = flag_f(b, "showBoundaries");
    let sin_valores = flag_f(b, "blankValues");

    let celdas: Vec<String> = elementos
        .iter()
        .map(|v| match (tipo.as_str(), v) {
            ("str", Value::String(t)) => t.clone(),
            ("str", otro) => texto(otro),
            (_, v) => repr_python(v),
        })
        .collect();
    let literal = |seleccion: &[usize]| -> String {
        if tipo == "str" {
            let t: String = seleccion.iter().map(|&i| celdas[i].as_str()).collect();
            repr_cadena_python(&t)
        } else {
            let partes: Vec<&str> = seleccion.iter().map(|&i| celdas[i].as_str()).collect();
            let coma = if tipo == "tuple" && partes.len() == 1 {
                ","
            } else {
                ""
            };
            format!("{abre}{}{coma}{cierra}", partes.join(", "))
        }
    };
    let todos: Vec<usize> = (0..n).collect();
    let declaracion = if sin_valores {
        String::new()
    } else {
        format!("{nombre} = {}", literal(&todos))
    };

    // El corte, si hay.
    let corte = match b.get("slice") {
        None | Some(Value::Null) => None,
        Some(Value::Object(obj)) => {
            let (inicio, fin, paso) = (
                limite_corte(obj, "start")?,
                limite_corte(obj, "stop")?,
                limite_corte(obj, "step")?,
            );
            let (i0, i1, p, elegidos) = indices_corte(n, inicio, fin, paso)?;
            let fmt = |v: Option<i64>| v.map(|v| v.to_string()).unwrap_or_default();
            let mut expr = format!("{nombre}[{}:{}", fmt(inicio), fmt(fin));
            if paso.is_some() {
                expr.push_str(&format!(":{}", fmt(paso)));
            }
            expr.push(']');
            Some((
                expr,
                i0,
                i1,
                p,
                elegidos,
                obj.get("blankSelection").is_some_and(es_truthy),
            ))
        }
        Some(otro) => {
            return Err(ErrorDiagrama::new(format!(
                "'slice' tiene que ser un objeto con start, stop y step: {}",
                repr_val(otro)
            )));
        }
    };

    let top = encabezado(c, b, &declaracion);
    let cw = 46.0_f64;
    let ch = 40.0_f64;
    let x0 = 64.0_f64;
    let y_c = top + if indices { 26.0 } else { 10.0 };
    let elegidas: HashSet<usize> = match &corte {
        Some((_, _, _, _, el, false)) => el.iter().copied().collect(),
        _ => HashSet::new(),
    };
    let orden: HashMap<usize, usize> = match &corte {
        Some((_, _, _, p, el, false)) if *p != 1 => {
            el.iter().enumerate().map(|(k, &i)| (i, k + 1)).collect()
        }
        _ => HashMap::new(),
    };

    if indices {
        c.t(
            x0 - 10.0,
            y_c - 9.0,
            "índice",
            9.5,
            400,
            "textSub",
            "end",
            SANS,
        );
    }
    if n == 0 {
        c.r(x0, y_c, 16.0, ch, "fillCell", 2.0, 0.0);
        c.t(
            x0 + 26.0,
            y_c + ch / 2.0 + 4.0,
            &format!("{abre}{cierra} · len 0"),
            10.0,
            400,
            "textSub",
            "start",
            MONO,
        );
    }
    for (i, celda) in celdas.iter().enumerate() {
        let x = x0 + i as f64 * cw;
        c.r(
            x,
            y_c,
            cw,
            ch,
            if elegidas.contains(&i) {
                "fillHighlight"
            } else {
                "fillCell"
            },
            1.5,
            0.0,
        );
        if indices {
            c.t(
                x + cw / 2.0,
                y_c - 9.0,
                &i.to_string(),
                10.5,
                700,
                "textSub",
                "middle",
                MONO,
            );
        }
        if sin_valores {
            c.vacio(x + 8.0, x + cw - 8.0, y_c + ch - 9.0);
        } else if tipo == "str" && celda == " " {
            // Un espacio se ve: no se confunde con una celda para completar.
            c.t(
                x + cw / 2.0,
                y_c + ch / 2.0 + 5.0,
                "␣",
                14.0,
                700,
                "textMuted",
                "middle",
                MONO,
            );
        } else {
            c.t(
                x + cw / 2.0,
                y_c + ch / 2.0 + 5.0,
                celda,
                13.0,
                700,
                "textMain",
                "middle",
                MONO,
            );
        }
        if let Some(k) = orden.get(&i) {
            c.t(
                x + cw - 4.0,
                y_c + 11.0,
                &format!("{k}º"),
                8.5,
                700,
                "accentPrimary",
                "end",
                SANS,
            );
        }
    }
    if n > 0 {
        c.add(format!(
            r#"<rect x="{x0:.1}" y="{y_c:.1}" width="{:.1}" height="{ch:.1}" fill="none" stroke="{}" stroke-width="2"/>"#,
            n as f64 * cw,
            c.pal.stroke_main
        ));
    }
    let mut y = y_c + ch;
    if negativos && n > 0 {
        c.t(
            x0 - 10.0,
            y + 14.0,
            "negativo",
            9.5,
            400,
            "textSub",
            "end",
            SANS,
        );
        for i in 0..n {
            c.t(
                x0 + i as f64 * cw + cw / 2.0,
                y + 14.0,
                &format!("-{}", n - i),
                10.5,
                700,
                "textMuted",
                "middle",
                MONO,
            );
        }
        y += 18.0;
    }
    let mut y_fronteras = None;
    if fronteras {
        y += 6.0;
        c.t(
            x0 - 10.0,
            y + 18.0,
            "frontera",
            9.5,
            400,
            "textSub",
            "end",
            SANS,
        );
        c.linea(
            x0,
            y + 4.0,
            x0 + n as f64 * cw,
            y + 4.0,
            "strokeMuted",
            1.0,
            None,
            "",
        );
        for k in 0..=n {
            let x = x0 + k as f64 * cw;
            c.linea(x, y, x, y + 8.0, "strokeMain", 1.4, None, "");
        }
        y_fronteras = Some(y + 20.0);
        y += 24.0;
    }
    let mut ancho = x0 + n.max(1) as f64 * cw + 20.0;

    if let Some((expr, i0, i1, p, elegidos, en_blanco)) = &corte {
        // Las fronteras donde empieza y termina el recorrido: con paso negativo, a la derecha
        // de cada índice.
        let frontera = |i: i64| -> f64 { x0 + (if *p > 0 { i } else { i + 1 }) as f64 * cw };
        y += 10.0;
        if !en_blanco {
            let (xa, xb) = (frontera(*i0), frontera(*i1));
            // El fin es el límite excluido: una línea punteada atraviesa las celdas.
            c.linea(
                xb,
                y_c - 4.0,
                xb,
                y + 4.0,
                "accentPrimary",
                1.4,
                None,
                "4 3",
            );
            c.linea(xa, y_c + ch, xa, y + 4.0, "strokeSub", 1.0, None, "2 2");
            if (xa - xb).abs() > 1.0 {
                c.linea(
                    xa,
                    y + 4.0,
                    xb + if *p > 0 { -3.0 } else { 3.0 },
                    y + 4.0,
                    "accentPrimary",
                    1.6,
                    Some("main"),
                    "",
                );
            }
            if *p != 1 && elegidos.len() >= 2 {
                // Arcos direccionales de paso entre celdas consecutivas del slice.
                for w in elegidos.windows(2) {
                    let cx1 = x0 + w[0] as f64 * cw + cw / 2.0;
                    let cx2 = x0 + w[1] as f64 * cw + cw / 2.0;
                    let xm = (cx1 + cx2) / 2.0;
                    let arco = ((cx2 - cx1).abs() * 0.22).clamp(12.0, 24.0);
                    let y_b = y_c + ch + 2.0;
                    let y_ctrl = y_b + arco * 1.4;
                    c.add(format!(
                        r#"<path d="M {cx1:.1} {y_b:.1} Q {xm:.1} {y_ctrl:.1} {cx2:.1} {y_b:.1}" fill="none" stroke="{}" stroke-width="1.2" stroke-dasharray="3 2" marker-end="url(#flecha-main-{})"/>"#,
                        c.pal.accent_primary, c.sufijo
                    ));
                }
            }
            c.t(xa, y + 18.0, "inicio", 9.5, 700, "textSub", "middle", SANS);
            c.t(
                xb,
                y + if (xa - xb).abs() > 1.0 { 18.0 } else { 30.0 },
                "fin (excluido)",
                9.5,
                700,
                "accentPrimary",
                "middle",
                SANS,
            );
            ancho = ancho.max(xb.max(xa) + 50.0);
            y += 30.0;
        }
        y += 14.0;
        c.t(x0, y + 4.0, expr, 12.0, 700, "textMain", "start", MONO);
        let x_res = x0 + c.ancho_texto(expr, 12.0) + 12.0;
        c.t(x_res, y + 4.0, "→", 12.0, 700, "textMain", "start", MONO);
        if *en_blanco {
            c.vacio(x_res + 18.0, x_res + 118.0, y + 6.0);
            ancho = ancho.max(x_res + 130.0);
        } else {
            let resultado = literal(elegidos);
            c.t(
                x_res + 18.0,
                y + 4.0,
                &resultado,
                12.0,
                700,
                "accentPrimary",
                "start",
                MONO,
            );
            ancho = ancho.max(x_res + 18.0 + c.ancho_texto(&resultado, 12.0) + 12.0);
        }
        y += 12.0;
    }
    // Los números de las fronteras van encima de las líneas del corte, con un halo del fondo.
    if let Some(yf) = y_fronteras {
        let fondo = c.pal.color("background").to_string();
        let color = c.pal.color("textSub").to_string();
        let fuente = c.font_mono().to_string();
        for k in 0..=n {
            c.add(format!(
                r#"<text x="{:.1}" y="{yf:.1}" text-anchor="middle" font-family="{fuente}" font-size="{}" font-weight="700" fill="{color}" stroke="{fondo}" stroke-width="3" paint-order="stroke">{k}</text>"#,
                x0 + k as f64 * cw,
                fmt_num_clean(c.font_size(10.0))
            ));
        }
    }
    Ok((ancho, y + 8.0))
}

// ---------------------------------------------------------------------------
// Cadena de C (`array`, `variant: c_string`)
// ---------------------------------------------------------------------------

pub(super) const MAX_CADENA_C: usize = 24;

/// Un byte de una cadena de C: un carácter, el terminador o una posición sin dato declarado.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum ByteC {
    Caracter(String),
    Nul,
    SinDato,
}

/// `'a'`, `"\\0"` o `0` (el terminador), `"\\n"`, un número (el código) o `null` (sin dato).
pub(super) fn byte_c(v: &Value, i: usize) -> Result<ByteC, ErrorDiagrama> {
    let caracter = |codigo: u32| -> ByteC {
        match codigo {
            0 => ByteC::Nul,
            0x0a => ByteC::Caracter("\\n".to_string()),
            0x09 => ByteC::Caracter("\\t".to_string()),
            0x20..=0x7e => ByteC::Caracter((codigo as u8 as char).to_string()),
            _ => ByteC::Caracter(format!("\\x{codigo:02X}")),
        }
    };
    match v {
        Value::Null => Ok(ByteC::SinDato),
        Value::Number(n) => match n.as_u64() {
            Some(k) if k <= 255 => Ok(caracter(k as u32)),
            _ => Err(ErrorDiagrama::new(format!(
                "'bytes[{i}]': un byte va de 0 a 255, no {n}"
            ))),
        },
        Value::String(t) => {
            let t = t
                .strip_prefix('\'')
                .and_then(|r| r.strip_suffix('\''))
                .unwrap_or(t);
            match t {
                "\\0" | "\0" => Ok(ByteC::Nul),
                "\\n" | "\n" => Ok(caracter(0x0a)),
                "\\t" | "\t" => Ok(caracter(0x09)),
                "\\\\" => Ok(ByteC::Caracter("\\\\".to_string())),
                _ => {
                    let mut letras = t.chars();
                    match (letras.next(), letras.next()) {
                        (Some(ch), None) if (ch as u32) < 0x80 => Ok(caracter(ch as u32)),
                        _ => Err(ErrorDiagrama::new(format!(
                            "'bytes[{i}]': se espera un carácter ASCII, '\\0' o un número, no {t:?}"
                        ))),
                    }
                }
            }
        }
        otro => Err(ErrorDiagrama::new(format!(
            "'bytes[{i}]': se espera un carácter, no {}",
            texto(otro)
        ))),
    }
}

pub(super) fn render_cadena_c(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let mut bytes: Vec<ByteC> = match (
        b.get("text").filter(|v| !v.is_null()),
        b.get("bytes").filter(|v| !v.is_null()),
    ) {
        (Some(_), Some(_)) => return Err(ErrorDiagrama::new("usar 'text' o 'bytes', no los dos")),
        (Some(t), None) => {
            let t = texto(t);
            if let Some(ch) = t.chars().find(|ch| !ch.is_ascii() || ch.is_ascii_control()) {
                return Err(ErrorDiagrama::new(format!(
                    "'text' admite caracteres ASCII imprimibles; para {ch:?}, usar 'bytes'"
                )));
            }
            let mut v: Vec<ByteC> = t
                .chars()
                .map(|ch| ByteC::Caracter(ch.to_string()))
                .collect();
            v.push(ByteC::Nul);
            v
        }
        (None, Some(Value::Array(lista))) => lista
            .iter()
            .enumerate()
            .map(|(i, v)| byte_c(v, i))
            .collect::<Result<_, _>>()?,
        (None, Some(_)) => return Err(ErrorDiagrama::new("'bytes' tiene que ser una lista")),
        (None, None) => {
            return Err(ErrorDiagrama::new(
                "falta 'text' (la cadena) o 'bytes' (los bytes del arreglo)",
            ))
        }
    };
    let texto_dado = b.contains_key("text");
    let cap = match b.get("capacity").filter(|v| !v.is_null()) {
        None => bytes.len(),
        Some(v) => match v.as_u64() {
            Some(k) if (1..=MAX_CADENA_C as u64).contains(&k) => k as usize,
            _ => {
                return Err(ErrorDiagrama::new(format!(
                    "'capacity' tiene que ser un entero entre 1 y {MAX_CADENA_C}: {}",
                    texto(v)
                )));
            }
        },
    };
    if texto_dado && cap + 1 == bytes.len() {
        // `char s[4] = "hola";` es válido en C: el terminador no entra y el arreglo no lo tiene.
        bytes.pop();
    }
    if bytes.len() > cap {
        return Err(ErrorDiagrama::new(format!(
            "hay {} bytes y la capacidad es {cap}{}",
            bytes.len(),
            if texto_dado {
                " (el texto más su terminador no entran)"
            } else {
                ""
            }
        )));
    }
    if cap > MAX_CADENA_C {
        return Err(ErrorDiagrama::new(format!(
            "hasta {MAX_CADENA_C} bytes; hay {cap}"
        )));
    }
    bytes.resize(cap, ByteC::SinDato);
    // Hasta el último byte con dato: lo que sigue es capacidad sin datos declarados.
    let declarados = bytes
        .iter()
        .rposition(|x| *x != ByteC::SinDato)
        .map_or(0, |k| k + 1);
    let nul = bytes.iter().position(|x| *x == ByteC::Nul);
    let nombre = str_o(b, "name", "s");
    let en_blanco = enteros_set(b, "blank")?;
    let sin_valores = flag_f(b, "blankValues");
    let sin_largo = flag_f(b, "blankLength");
    let indices = flag_t(b, "showIndices");
    let mostrar_basura = flag_f(b, "showGarbage");
    let mostrar_sizeof = flag_f(b, "showSizeof");

    let top = encabezado(c, b, &format!("char {nombre}[{cap}]"));
    let ptrs = punteros(b, cap + 1);
    let rango = leer_rango(b, cap)?;
    let x0 = 20.0_f64;
    let celda_w = 40.0_f64;
    let celda_h = 44.0_f64;
    let y = top + if ptrs.is_empty() { 26.0 } else { 60.0 };

    for (i, byte) in bytes.iter().enumerate() {
        let cx = x0 + i as f64 * celda_w;
        let centro = cx + celda_w / 2.0;
        if let Some(etiquetas) = ptrs.get(&i) {
            insignia_puntero(c, centro, y, &etiquetas.join(", "));
        }
        if indices {
            c.t(
                centro,
                y - 7.0,
                &format!("[{i}]"),
                10.0,
                700,
                "textSub",
                "middle",
                MONO,
            );
        }
        let despues = nul.is_some_and(|k| i > k);
        let oculto = sin_valores || en_blanco.contains(&(i as i64));
        match byte {
            ByteC::SinDato => {
                c.add(format!(
                    r#"<rect x="{cx:.1}" y="{y:.1}" width="{celda_w:.1}" height="{celda_h:.1}" fill="none" stroke="{}" stroke-width="1.2" stroke-dasharray="3 3"/>"#,
                    c.pal.stroke_muted
                ));
                if oculto {
                    c.vacio(cx + 8.0, cx + celda_w - 8.0, y + celda_h - 10.0);
                } else if mostrar_basura {
                    c.t(
                        centro,
                        y + celda_h / 2.0 + 4.5,
                        "?",
                        13.0,
                        700,
                        "textMuted",
                        "middle",
                        MONO,
                    );
                }
            }
            _ => {
                let relleno = if *byte == ByteC::Nul && !oculto {
                    "fillBadge"
                } else {
                    "fillCell"
                };
                c.r(
                    cx,
                    y,
                    celda_w,
                    celda_h,
                    relleno,
                    if despues { 1.1 } else { 1.6 },
                    0.0,
                );
                if oculto {
                    c.vacio(cx + 8.0, cx + celda_w - 8.0, y + celda_h - 10.0);
                } else {
                    let (txt, color) = match byte {
                        ByteC::Nul => ("'\\0'".to_string(), "textMain"),
                        ByteC::Caracter(ch) => (
                            format!("'{ch}'"),
                            if despues { "textMuted" } else { "textMain" },
                        ),
                        ByteC::SinDato => unreachable!(),
                    };
                    let tam = if txt.chars().count() > 4 { 10.5 } else { 13.0 };
                    c.t(
                        centro,
                        y + celda_h / 2.0 + 4.5,
                        &txt,
                        tam,
                        700,
                        color,
                        "middle",
                        MONO,
                    );
                }
            }
        }
    }
    let mut ancho = x0 + cap as f64 * celda_w + 20.0;
    if let Some(etiquetas) = ptrs.get(&cap) {
        ancho = ancho.max(limite_excluido(
            c,
            x0 + cap as f64 * celda_w,
            y,
            celda_h,
            &etiquetas.join(", "),
        ));
    }

    // Las bandas: la cadena, el terminador, lo que sigue después y la capacidad sin datos.
    let mut bandas: Vec<(usize, usize, String)> = Vec::new();
    let oculta_largo = sin_largo || sin_valores;
    if let Some(k) = nul {
        if !oculta_largo {
            if k > 0 {
                bandas.push((0, k, format!("strlen = {k}")));
            }
            bandas.push((k, k + 1, "fin".to_string()));
            if declarados > k + 1 {
                bandas.push((k + 1, declarados, "después del terminador".to_string()));
            }
        }
    }
    if declarados < cap {
        bandas.push((declarados, cap, "sin datos".to_string()));
    }
    let yb = y + celda_h + 8.0;
    for (a, z, rotulo) in &bandas {
        let xa = x0 + *a as f64 * celda_w + 3.0;
        let xz = x0 + *z as f64 * celda_w - 3.0;
        c.linea(xa, yb, xa, yb + 5.0, "strokeSub", 1.1, None, "");
        c.linea(xz, yb, xz, yb + 5.0, "strokeSub", 1.1, None, "");
        c.linea(xa, yb + 5.0, xz, yb + 5.0, "strokeSub", 1.1, None, "");
        let ancho_rotulo = c.ancho_texto(rotulo, 9.0);
        // Un rótulo que no entra en su banda baja un renglón.
        let dy = if ancho_rotulo > xz - xa + 6.0 {
            30.0
        } else {
            18.0
        };
        c.t(
            (xa + xz) / 2.0,
            yb + dy,
            rotulo,
            9.0,
            600,
            "textSub",
            "middle",
            SANS,
        );
        ancho = ancho.max((xa + xz) / 2.0 + ancho_rotulo / 2.0 + 6.0);
    }
    let mut y_fin = yb + if bandas.is_empty() { 4.0 } else { 36.0 };
    if mostrar_sizeof && !oculta_largo {
        let xa = x0 + 3.0;
        let xz = x0 + cap as f64 * celda_w - 3.0;
        c.linea(xa, y_fin, xa, y_fin + 6.0, "accentPrimary", 1.3, None, "");
        c.linea(xz, y_fin, xz, y_fin + 6.0, "accentPrimary", 1.3, None, "");
        c.linea(
            xa,
            y_fin + 6.0,
            xz,
            y_fin + 6.0,
            "accentPrimary",
            1.3,
            None,
            "",
        );
        let rot = format!("sizeof({nombre}) = {cap} bytes");
        c.t(
            (xa + xz) / 2.0,
            y_fin + 19.0,
            &rot,
            9.5,
            700,
            "accentPrimary",
            "middle",
            MONO,
        );
        ancho = ancho.max((xa + xz) / 2.0 + c.ancho_texto(&rot, 9.5) / 2.0 + 10.0);
        y_fin += 26.0;
    }
    if let Some(r) = &rango {
        let (a, w) = dibujar_rango(c, r, x0, celda_w, y_fin);
        y_fin = a;
        ancho = ancho.max(w);
    }

    let pie = match nul {
        _ if oculta_largo => format!("strlen({nombre}) = ______"),
        Some(k) => format!("strlen({nombre}) = {k} · capacidad = {cap}"),
        None => "sin terminador en la capacidad indicada: strlen no está definido".to_string(),
    };
    c.t(x0, y_fin + 14.0, &pie, 11.0, 700, "textMain", "start", MONO);
    ancho = ancho.max(x0 + c.ancho_texto(&pie, 11.0) + 10.0);
    Ok((ancho, y_fin + 22.0))
}
