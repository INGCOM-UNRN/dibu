use super::*;

// ---------------------------------------------------------------------------
// Struct: disposición en memoria (LP64 GCC x86_64) y tipo opaco
// ---------------------------------------------------------------------------

pub(super) const MAX_CAMPOS: usize = 16;
pub(super) const MAX_OPS_TAD: usize = 256;
pub(super) const MAX_PASOS_FLUJO: usize = 512;
pub(super) const MAX_LINEAS_COSTO: usize = 256;
pub(super) const MAX_FILAS_TRAZA: usize = 256;
pub(super) const MAX_COLS_TRAZA: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CampoStruct {
    pub nombre: String,
    pub tipo: String,
    pub dims: String,
    pub valor: String,
    pub tamano: usize,
    pub alineacion: usize,
    pub offset: usize,
    pub en_blanco: bool,
}

impl CampoStruct {
    /// Parsea y mide una declaración C simple (p. ej. `"char nombre[10]"` o `"int edad = 30"`).
    pub fn desde_str(decl: &str) -> Result<Self, ErrorDiagrama> {
        let mut campo = parsear_campo_str(decl, "campo 0")?;
        medir_campo(&mut campo, None, None, "campo 0")?;
        Ok(campo)
    }

    /// Devuelve la declaración formateada sin el inicializador (`char nombre[10]`, `int *p`).
    pub fn declaracion(&self) -> String {
        let sep = if self.tipo.ends_with('*') { "" } else { " " };
        format!("{}{sep}{}{}", self.tipo, self.nombre, self.dims)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisposicionStruct {
    pub rellenos: Vec<(usize, usize)>,
    pub sizeof: usize,
    pub alineacion: usize,
}

/// Parsea y mide un slice de declaraciones C usando las reglas LP64.
pub fn campos_struct_desde_strs(decls: &[&str]) -> Result<Vec<CampoStruct>, ErrorDiagrama> {
    let mut campos = Vec::with_capacity(decls.len());
    for (n, decl) in decls.iter().enumerate() {
        let donde = format!("campo {n}");
        let mut campo = parsear_campo_str(decl, &donde)?;
        medir_campo(&mut campo, None, None, &donde)?;
        campos.push(campo);
    }
    Ok(campos)
}

/// Calcula los offsets, rellenos internos/finales, `sizeof` y alineación del struct.
pub fn disposicion_struct(campos: &mut [CampoStruct], empaquetado: bool) -> DisposicionStruct {
    let mut rellenos = Vec::new();
    let mut offset: usize = 0;
    let mut alineacion: usize = 1;

    for campo in campos.iter_mut() {
        let al = if empaquetado {
            1
        } else {
            campo.alineacion.max(1)
        };
        alineacion = alineacion.max(al);
        let resto = offset % al;
        if resto != 0 {
            let pad = al - resto;
            rellenos.push((offset, pad));
            offset = offset.saturating_add(pad);
        }
        campo.offset = offset;
        offset = offset.saturating_add(campo.tamano);
    }

    let resto_final = offset % alineacion;
    if resto_final != 0 {
        let pad = alineacion - resto_final;
        rellenos.push((offset, pad));
        offset = offset.saturating_add(pad);
    }

    DisposicionStruct {
        rellenos,
        sizeof: offset,
        alineacion,
    }
}

pub(super) fn tamano_tipo_c(tipo: &str) -> Option<usize> {
    match tipo {
        "char" | "bool" | "_bool" | "int8_t" | "uint8_t" => Some(1),
        "short" | "int16_t" | "uint16_t" => Some(2),
        "int" | "unsigned" | "float" | "int32_t" | "uint32_t" => Some(4),
        "long" | "long long" | "double" | "size_t" | "int64_t" | "uint64_t" => Some(8),
        _ => None,
    }
}

pub(super) fn es_palabra_c(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

pub(super) fn error_no_entiendo(donde: &str, raw: &str) -> ErrorDiagrama {
    ErrorDiagrama::new(format!(
        "{donde}: no entiendo {raw:?} (se espera «char nombre[8]» o «int edad = 30»)"
    ))
}

pub(super) fn parsear_campo_str(raw: &str, donde: &str) -> Result<CampoStruct, ErrorDiagrama> {
    let s = raw.trim().trim_end_matches(';');
    let (izq, valor) = match s.split_once('=') {
        Some((l, r)) => (l.trim_end(), r.trim().to_string()),
        None => (s, String::new()),
    };

    // Extraer sufijos [N] desde el final sin espacios entre grupos.
    let mut dims_rev: Vec<&str> = Vec::new();
    let mut rest = izq;
    while let Some(antes_cierre) = rest.strip_suffix(']') {
        let Some(pos_abre) = antes_cierre.rfind('[') else {
            break;
        };
        let contenido = &antes_cierre[pos_abre + 1..];
        if contenido.is_empty() || !contenido.bytes().all(|b| b.is_ascii_digit()) {
            break;
        }
        dims_rev.push(&rest[pos_abre..]);
        rest = &antes_cierre[..pos_abre];
    }
    dims_rev.reverse();
    let dims = dims_rev.concat();

    // Extraer identificador del campo (`\w+`) desde el final.
    let nombre_inicio = rest
        .char_indices()
        .rev()
        .take_while(|&(_, c)| es_palabra_c(c))
        .map(|(idx, _)| idx)
        .last();
    let Some(nombre_inicio) = nombre_inicio else {
        return Err(error_no_entiendo(donde, raw));
    };
    let nombre = rest[nombre_inicio..].to_string();
    let prefijo = rest[..nombre_inicio].trim_end();
    if prefijo.is_empty() {
        return Err(error_no_entiendo(donde, raw));
    }

    // Separar las estrellas finales (`*`) equivalentes a `(?P<estrella>\**)`.
    let sin_estrellas = prefijo.trim_end_matches('*');
    let estrellas = &prefijo[sin_estrellas.len()..];
    let tipo_base = sin_estrellas.trim_end();
    if tipo_base.is_empty() {
        return Err(error_no_entiendo(donde, raw));
    }

    // Validar que `tipo_base` cumpla `[\w ]*?[\w*]`: último char `\w` o `*`, anteriores `\w` o `' '`.
    let mut chars_tipo = tipo_base.chars();
    let Some(ultimo) = chars_tipo.next_back() else {
        return Err(error_no_entiendo(donde, raw));
    };
    if !(es_palabra_c(ultimo) || ultimo == '*') {
        return Err(error_no_entiendo(donde, raw));
    }
    if !chars_tipo.all(|c| es_palabra_c(c) || c == ' ') {
        return Err(error_no_entiendo(donde, raw));
    }

    let tipo = if estrellas.is_empty() {
        tipo_base.to_string()
    } else {
        format!("{tipo_base} {estrellas}")
    };

    Ok(CampoStruct {
        nombre,
        tipo,
        dims,
        valor,
        tamano: 0,
        alineacion: 1,
        offset: 0,
        en_blanco: false,
    })
}

pub(super) fn extraer_dims_y_elementos(
    texto_dims: &str,
    donde: &str,
) -> Result<(String, usize), ErrorDiagrama> {
    let mut grupos = Vec::new();
    let mut elementos: usize = 1;
    let bytes = texto_dims.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'[' {
            let mut j = i + 1;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            if j > i + 1 && j < bytes.len() && bytes[j] == b']' {
                let num_str = &texto_dims[i + 1..j];
                let d = num_str.parse::<usize>().map_err(|_| {
                    ErrorDiagrama::new(format!("{donde}: dimensión de arreglo fuera de rango"))
                })?;
                elementos = elementos.checked_mul(d).ok_or_else(|| {
                    ErrorDiagrama::new(format!("{donde}: dimensión de arreglo fuera de rango"))
                })?;
                grupos.push(&texto_dims[i..=j]);
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }
    Ok((grupos.concat(), elementos))
}

pub(super) fn normalizar_tipo_c(tipo_orig: &str) -> String {
    let lower = tipo_orig.to_lowercase();
    let mut palabras = Vec::new();
    let mut inicio: Option<usize> = None;
    for (idx, c) in lower.char_indices() {
        if es_palabra_c(c) {
            if inicio.is_none() {
                inicio = Some(idx);
            }
        } else if let Some(s) = inicio.take() {
            let pal = &lower[s..idx];
            if !matches!(pal, "const" | "volatile" | "signed" | "unsigned") {
                palabras.push(pal);
            }
        }
    }
    if let Some(s) = inicio {
        let pal = &lower[s..];
        if !matches!(pal, "const" | "volatile" | "signed" | "unsigned") {
            palabras.push(pal);
        }
    }
    let unido = palabras.join(" ");
    let sin_int = unido.strip_suffix(" int").unwrap_or(&unido);
    if sin_int.is_empty() {
        if lower.contains("unsigned") {
            "unsigned".to_string()
        } else {
            "int".to_string()
        }
    } else {
        sin_int.to_string()
    }
}

pub(super) fn medir_campo(
    campo: &mut CampoStruct,
    tamano_val: Option<&Value>,
    alineacion_val: Option<&Value>,
    donde: &str,
) -> Result<(), ErrorDiagrama> {
    let base = if campo.tipo.contains('*') {
        8
    } else {
        let normalizado = normalizar_tipo_c(&campo.tipo);
        match tamano_tipo_c(&normalizado) {
            Some(sz) => sz,
            None => {
                if tamano_val.is_none() {
                    return Err(ErrorDiagrama::new(format!(
                        "{donde}: no conozco el tamaño de '{}': indicalo con 'size' (y 'align')",
                        campo.tipo
                    )));
                }
                0
            }
        }
    };

    let (_, elementos) = extraer_dims_y_elementos(&campo.dims, donde)?;
    campo.tamano = if let Some(v) = tamano_val {
        entero(Some(v), 0, 1, 1 << 20) as usize
    } else {
        base.checked_mul(elementos).ok_or_else(|| {
            ErrorDiagrama::new(format!("{donde}: tamaño total del arreglo fuera de rango"))
        })?
    };

    campo.alineacion = if let Some(v) = alineacion_val {
        entero(Some(v), 1, 1, 64) as usize
    } else if base != 0 {
        base
    } else {
        campo.tamano.clamp(1, 8)
    };
    Ok(())
}

pub(super) fn parsear_campos_struct(b: &Bloque) -> Result<Vec<CampoStruct>, ErrorDiagrama> {
    let datos = lista_de(b, "fields", "un struct")?;
    if datos.len() > MAX_CAMPOS {
        return Err(ErrorDiagrama::new(format!(
            "el struct tiene {} campos; el máximo es {MAX_CAMPOS}",
            datos.len()
        )));
    }
    let mut campos = Vec::with_capacity(datos.len());
    for (n, dato) in datos.iter().enumerate() {
        let donde = format!("campo {n}");
        if let Some(obj) = dato.as_object() {
            let nombre_raw = obj
                .get("name")
                .filter(|v| es_truthy(v))
                .map(texto)
                .unwrap_or_default();
            let tipo_opt = obj.get("type").filter(|v| es_truthy(v)).map(texto);
            let Some(tipo_raw) = tipo_opt else {
                return Err(ErrorDiagrama::new(format!(
                    "{donde}: le falta 'name' o 'type'"
                )));
            };
            if nombre_raw.is_empty() {
                return Err(ErrorDiagrama::new(format!(
                    "{donde}: le falta 'name' o 'type'"
                )));
            }
            let (dims, _) = extraer_dims_y_elementos(&nombre_raw, &donde)?;
            let nombre = nombre_raw.split('[').next().unwrap_or("").to_string();
            let valor = obj.get("value").map(texto).unwrap_or_default();
            let en_blanco = obj.get("blank").is_some_and(es_truthy);
            let mut campo = CampoStruct {
                nombre,
                tipo: tipo_raw.trim().to_string(),
                dims,
                valor,
                tamano: 0,
                alineacion: 1,
                offset: 0,
                en_blanco,
            };
            let tam_v = obj.get("size").filter(|v| !v.is_null());
            let al_v = obj.get("align").filter(|v| !v.is_null());
            medir_campo(&mut campo, tam_v, al_v, &donde)?;
            campos.push(campo);
        } else {
            let raw = texto(dato);
            let mut campo = parsear_campo_str(&raw, &donde)?;
            medir_campo(&mut campo, None, None, &donde)?;
            campos.push(campo);
        }
    }
    Ok(campos)
}

pub(super) fn render_struct(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    match b.get("variant") {
        None => {}
        Some(Value::String(s)) if s == "layout" => {}
        Some(Value::String(s)) if s == "opaque" => return render_tipo_opaco(c, b),
        Some(Value::String(s)) if s == "union" => return render_union(c, b),
        Some(Value::String(s)) if s == "bitfield" => return render_bitfield(c, b),
        Some(otro) => {
            return Err(ErrorDiagrama::new(format!(
                "variante de struct no soportada: {otro:?} (layout, opaque, union o bitfield)"
            )));
        }
    }

    let mut campos = parsear_campos_struct(b)?;
    let empaquetado = b.get("packed").is_some_and(es_truthy);
    let disp = disposicion_struct(&mut campos, empaquetado);
    let nombre = str_o(b, "name", "struct registro");
    let alias = b.get("typedef").filter(|v| es_truthy(v)).map(texto);
    let extra = match &alias {
        Some(a) => format!("typedef {nombre} {a};"),
        None => nombre.clone(),
    };
    let top = encabezado(c, b, &extra);

    let sin_valores = b.get("blankValues").is_some_and(es_truthy);
    let con_valores = campos.iter().any(|f| !f.valor.is_empty()) || sin_valores;
    let direcciones = b.get("showAddresses").is_some_and(es_truthy);
    let base = hex_b(b, "baseAddr", 0x1000);
    let sin_offsets = b.get("blankOffsets").is_some_and(es_truthy);
    let sin_tamanos = b.get("blankSizes").is_some_and(es_truthy);
    let sin_relleno = b.get("blankPadding").is_some_and(es_truthy);
    let sin_sizeof = b.get("blankSizeof").is_some_and(es_truthy);

    let ubicacion = |off: usize| -> String {
        if sin_offsets {
            String::new()
        } else if direcciones {
            fmt_hex(base.saturating_add(i64::try_from(off).unwrap_or(i64::MAX)))
        } else {
            format!("+{off}")
        }
    };

    let mut entradas: Vec<(usize, Vec<String>, bool)> = Vec::new();
    for f in &campos {
        let mut fila = vec![ubicacion(f.offset), f.declaracion()];
        if con_valores {
            fila.push(if sin_valores || f.en_blanco {
                String::new()
            } else {
                f.valor.clone()
            });
        }
        fila.push(if sin_tamanos {
            String::new()
        } else {
            format!("{} B", f.tamano)
        });
        entradas.push((f.offset, fila, false));
    }
    if !sin_relleno {
        for &(offset, bytes_relleno) in &disp.rellenos {
            let mut fila = vec![ubicacion(offset), "(relleno)".to_string()];
            if con_valores {
                fila.push("—".to_string());
            }
            fila.push(if sin_tamanos {
                String::new()
            } else {
                format!("{bytes_relleno} B")
            });
            entradas.push((offset, fila, true));
        }
    }
    entradas.sort_by_key(|e| e.0);

    let mut encabezados = vec![if direcciones { "dirección" } else { "offset" }, "campo"];
    if con_valores {
        encabezados.push("valor");
    }
    encabezados.push("tamaño");

    let tenues: Vec<usize> = entradas
        .iter()
        .enumerate()
        .filter_map(|(i, e)| if e.2 { Some(i) } else { None })
        .collect();
    let filas: Vec<Vec<String>> = entradas.into_iter().map(|e| e.1).collect();

    let (ancho, alto) = tabla(
        c,
        0.0,
        top + 6.0,
        &encabezados,
        &filas,
        TablaOpts {
            izquierda: &[1],
            tenues: &tenues,
            ..TablaOpts::default()
        },
    );

    let y = top + 6.0 + alto + 20.0;
    let resultado = if sin_sizeof {
        "______".to_string()
    } else {
        format!("{} bytes", disp.sizeof)
    };
    let mut pie = format!("sizeof({}) = {resultado}", alias.unwrap_or(nombre));
    if empaquetado {
        pie.push_str(" (empaquetado)");
    } else if !sin_sizeof {
        pie.push_str(&format!(" | alineación: {}", disp.alineacion));
    }
    c.t(0.0, y, &pie, 11.0, 700, "textMain", "start", MONO);
    Ok((ancho.max(c.ancho_texto(&pie, 11.0)), y + 8.0))
}

/// Una `union`: todos los miembros empiezan en el offset 0 y se superponen; el tamaño es el del
/// mayor, redondeado a la alineación más exigente. Con `tag`, el discriminante del registro
/// exterior que dice qué miembro está activo.
pub(super) fn render_union(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let campos = parsear_campos_struct(b)?;
    let nombre = str_o(b, "name", "union valor");
    let alineacion = campos
        .iter()
        .map(|f| f.alineacion.max(1))
        .max()
        .unwrap_or(1);
    let mayor = campos.iter().map(|f| f.tamano).max().unwrap_or(0);
    let sizeof = mayor.div_ceil(alineacion) * alineacion;
    if sizeof > 32 {
        return Err(ErrorDiagrama::new(format!(
            "la union ocupa {sizeof} bytes; se dibujan hasta 32"
        )));
    }
    let sin_layout = b.get("blankLayout").is_some_and(es_truthy);
    let sin_etiqueta = b.get("blankTag").is_some_and(es_truthy);
    let activo = b.get("active").filter(|v| es_truthy(v)).map(texto);
    if let Some(a) = &activo {
        if !campos.iter().any(|f| &f.nombre == a) {
            return Err(ErrorDiagrama::new(format!(
                "'active': la union no tiene el miembro '{a}'"
            )));
        }
    }
    let top = encabezado(c, b, &nombre);
    let x0 = 20.0_f64;
    let mut y = top + 8.0;
    let mut ancho = 0.0_f64;

    // El registro exterior con su discriminante.
    if let Some(et) = b.get("tag").filter(|v| !v.is_null()) {
        let Some(et) = et.as_object() else {
            return Err(ErrorDiagrama::new("'tag' es {name, type, value, outer}"));
        };
        let exterior = et
            .get("outer")
            .filter(|v| es_truthy(v))
            .map(texto)
            .unwrap_or_else(|| "struct registro".to_string());
        let campo = et
            .get("name")
            .filter(|v| es_truthy(v))
            .map(texto)
            .unwrap_or_else(|| "tipo".to_string());
        let tipo = et
            .get("type")
            .filter(|v| es_truthy(v))
            .map(texto)
            .unwrap_or_else(|| "int".to_string());
        let valor = if sin_etiqueta {
            "______".to_string()
        } else {
            et.get("value").map(texto).unwrap_or_default()
        };
        let lineas = [
            format!("{exterior} {{"),
            format!("{tipo} {campo} = {valor};"),
            format!("{nombre} dato;"),
            "};".to_string(),
        ];
        for (k, l) in lineas.iter().enumerate() {
            let sangria = if k == 1 || k == 2 { 26.0 } else { 0.0 };
            c.t(
                x0 + sangria,
                y + 12.0 + k as f64 * 15.0,
                l,
                10.5,
                if k == 1 { 700 } else { 400 },
                "textMain",
                "start",
                MONO,
            );
            ancho = ancho.max(x0 + sangria + c.ancho_texto(l, 10.5));
        }
        let seleccion = match (&activo, sin_etiqueta) {
            (_, true) => format!("{campo} selecciona el miembro: ______"),
            (Some(a), false) => format!("{campo} selecciona el miembro: {a}"),
            (None, false) => format!("{campo}: el discriminante (lo lee el código, no la union)"),
        };
        c.t(
            x0,
            y + 12.0 + 4.0 * 15.0 + 4.0,
            &seleccion,
            9.5,
            600,
            "textSub",
            "start",
            SANS,
        );
        ancho = ancho.max(x0 + c.ancho_texto(&seleccion, 9.5));
        y += 4.0 * 15.0 + 30.0;
    }

    // La regla de offsets y una barra por miembro, desde el 0.
    let paso = 30.0_f64;
    let x_bytes = x0
        + campos
            .iter()
            .map(|f| c.ancho_texto(&f.declaracion(), 10.5))
            .fold(90.0, f64::max)
        + 18.0;
    for k in 0..sizeof.max(1) {
        let x = x_bytes + k as f64 * paso;
        let txt = if sin_layout {
            String::new()
        } else {
            format!("+{k}")
        };
        c.t(
            x + paso / 2.0,
            y + 10.0,
            &txt,
            8.5,
            400,
            "textMuted",
            "middle",
            MONO,
        );
    }
    y += 16.0;
    let alto_barra = 24.0_f64;
    for f in &campos {
        let es_activo = activo.as_deref() == Some(f.nombre.as_str()) && !sin_etiqueta;
        c.t(
            x0,
            y + 16.0,
            &f.declaracion(),
            10.5,
            if es_activo { 700 } else { 400 },
            "textMain",
            "start",
            MONO,
        );
        // El lugar de la union, para todos los miembros: lo que no cubre el miembro queda punteado.
        c.add(format!(
            r#"<rect x="{x_bytes:.1}" y="{y:.1}" width="{:.1}" height="{alto_barra:.1}" fill="none" stroke="{}" stroke-width="1" stroke-dasharray="3 3"/>"#,
            sizeof as f64 * paso,
            c.pal.stroke_muted
        ));
        if !sin_layout {
            let w = f.tamano as f64 * paso;
            c.r(
                x_bytes,
                y,
                w,
                alto_barra,
                if es_activo { "fillBadge" } else { "fillCell" },
                if es_activo { 2.0 } else { 1.4 },
                2.0,
            );
            let detalle = if es_activo && !f.valor.is_empty() {
                format!("{} B = {}", f.tamano, f.valor)
            } else {
                format!("{} B", f.tamano)
            };
            c.t(
                x_bytes + w / 2.0,
                y + 16.0,
                &detalle,
                9.5,
                700,
                "textMain",
                "middle",
                MONO,
            );
            if es_activo {
                c.t(
                    x_bytes + sizeof as f64 * paso + 8.0,
                    y + 16.0,
                    "activo",
                    9.5,
                    700,
                    "textMain",
                    "start",
                    SANS,
                );
            }
        }
        y += alto_barra + 8.0;
    }
    if !sin_layout && sizeof > mayor {
        let x = x_bytes + mayor as f64 * paso;
        c.t(
            x + (sizeof - mayor) as f64 * paso / 2.0,
            y + 8.0,
            "relleno",
            9.0,
            700,
            "textMuted",
            "middle",
            SANS,
        );
        y += 14.0;
    }
    ancho = ancho.max(x_bytes + sizeof as f64 * paso + 60.0);

    let pie = if sin_layout {
        format!("sizeof({nombre}) = ______")
    } else {
        format!("sizeof({nombre}) = {sizeof} bytes | alineación: {alineacion}")
    };
    let mut lineas_pie = vec![pie];
    if b.get("compareStruct").is_some_and(es_truthy) && !sin_layout {
        let mut copia = campos.clone();
        let disp = disposicion_struct(&mut copia, false);
        lineas_pie.push(format!(
            "una struct con los mismos campos: {} bytes (cada campo en su propio offset)",
            disp.sizeof
        ));
    }
    for (k, l) in lineas_pie.iter().enumerate() {
        c.t(
            x0,
            y + 16.0 + k as f64 * 16.0,
            l,
            10.5,
            if k == 0 { 700 } else { 400 },
            "textMain",
            "start",
            MONO,
        );
        ancho = ancho.max(x0 + c.ancho_texto(l, 10.5));
    }
    Ok((ancho + 10.0, y + 8.0 + lineas_pie.len() as f64 * 16.0))
}

pub(super) fn render_tipo_opaco(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let nombre = str_o(b, "name", "struct pila");
    let etiqueta = nombre.strip_prefix("struct ").unwrap_or(&nombre).trim();
    let alias = str_o(b, "typedef", &format!("{etiqueta}_t"));
    let variable = str_o(b, "variable", "p");
    let cabecera = str_o(b, "header", &format!("{etiqueta}.h"));
    let fuente = str_o(b, "source", &format!("{etiqueta}.c"));
    let cliente = str_o(b, "client", "main.c");
    let oculto = b.get("hidden").is_some_and(es_truthy);
    let top = encabezado(c, b, "");

    let ops = lista_o_vacia(b, "operations")?;
    let mut publico = Vec::with_capacity(1 + ops.len());
    publico.push(format!("typedef {nombre} *{alias};"));
    for o in ops {
        publico.push(format!("{};", texto(o).trim_end_matches(';')));
    }
    let titulo_h = format!("{cabecera} (interfaz pública)");

    let campos = if oculto && !b.get("fields").is_some_and(es_truthy) {
        Vec::new()
    } else {
        parsear_campos_struct(b)?
    };

    let mut privado = Vec::new();
    privado.push(format!("{nombre} {{"));
    if b.get("blankValues").is_some_and(es_truthy) {
        for _ in &campos {
            privado.push(format!("    {}", "_".repeat(16)));
        }
    } else if oculto {
        privado.push("    ¿?".to_string());
    } else {
        for f in &campos {
            privado.push(format!("    {};", f.declaracion()));
        }
    }
    privado.push("};".to_string());
    let titulo_c = format!("{fuente} (implementación)");

    let uso = vec![
        format!("#include \"{cabecera}\""),
        format!("{alias} {variable};"),
    ];
    let titulo_u = format!("{cliente} (cliente)");

    let w_u = ancho_panel(&titulo_u, &uso, &c.typography);
    let w_c_base = ancho_panel(&titulo_c, &privado, &c.typography);
    let sep = 130.0_f64;
    let w_h = ancho_panel(&titulo_h, &publico, &c.typography).max(w_u + sep + w_c_base);
    let w_c = w_h - w_u - sep;

    let y = top + 4.0;
    let alto_h = panel(c, 0.0, y, w_h, &titulo_h, &publico, None);
    let y2 = y + alto_h + 34.0;
    let alto =
        (24.0 + 8.0 + uso.len() as f64 * 17.0 + 46.0).max(24.0 + 8.0 + privado.len() as f64 * 17.0);

    c.linea(
        w_u / 2.0,
        y + alto_h,
        w_u / 2.0,
        y2 - 3.0,
        "strokeSub",
        1.4,
        Some("sub"),
        "4 2",
    );
    c.t(
        w_u / 2.0 + 8.0,
        y + alto_h + 21.0,
        "incluye",
        9.5,
        400,
        "textMuted",
        "start",
        MONO,
    );
    let xc = w_u + sep;
    c.linea(
        xc + w_c / 2.0,
        y + alto_h,
        xc + w_c / 2.0,
        y2 - 3.0,
        "strokeSub",
        1.4,
        Some("sub"),
        "4 2",
    );
    c.t(
        xc + w_c / 2.0 + 8.0,
        y + alto_h + 21.0,
        "incluye",
        9.5,
        400,
        "textMuted",
        "start",
        MONO,
    );
    panel(c, 0.0, y2, w_u, &titulo_u, &uso, Some(alto));
    panel(c, xc, y2, w_c, &titulo_c, &privado, Some(alto));

    let py = y2 + alto - 30.0;
    c.r(10.0, py, w_u - 20.0, 22.0, "fillPointerBox", 1.4, 3.0);
    c.t(
        18.0,
        py + 15.0,
        &variable,
        10.5,
        700,
        "textMain",
        "start",
        MONO,
    );
    c.punto(w_u - 22.0, py + 11.0, "accentPrimary", 3.2);
    c.linea(
        w_u - 22.0,
        py + 11.0,
        xc - 3.0,
        py + 11.0,
        "accentPrimary",
        1.6,
        Some("main"),
        "",
    );

    let muro = w_u + sep / 2.0;
    c.linea(
        muro,
        y2 - 4.0,
        muro,
        y2 + alto + 4.0,
        "strokeMain",
        2.0,
        None,
        "6 4",
    );
    c.t(
        muro,
        y2 + alto + 18.0,
        "el cliente no ve los campos",
        9.5,
        600,
        "textMuted",
        "middle",
        MONO,
    );
    Ok((w_h, y2 + alto + 24.0))
}

// ---------------------------------------------------------------------------
// TAD: operaciones públicas, invariante y representaciones posibles
// ---------------------------------------------------------------------------

pub(super) fn render_adt(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    if b.get("variant").and_then(Value::as_str) == Some("algebraic_contract") {
        return render_adt_algebraico(c, b);
    }
    let nombre = str_o(b, "name", "TAD");
    let operaciones = lista_de(b, "operations", "un TAD")?;
    if operaciones.len() > MAX_OPS_TAD {
        return Err(ErrorDiagrama::new(format!(
            "el TAD tiene {} operaciones; el máximo es {MAX_OPS_TAD}",
            operaciones.len()
        )));
    }
    let sin_ops = b.get("blankOperations").is_some_and(es_truthy);
    let sin_clases = b.get("blankKinds").is_some_and(es_truthy);
    let top = encabezado(c, b, "");

    let mut filas_completas: Vec<[String; 4]> = Vec::with_capacity(operaciones.len());
    let mut con_clase = false;
    let mut con_pre = false;
    let mut con_post = false;

    for op in operaciones {
        let (sig, en_blanco, clase, pre, post) = if let Some(obj) = op.as_object() {
            let Some(sig_v) = obj.get("signature").filter(|v| es_truthy(v)) else {
                return Err(ErrorDiagrama::new(
                    "cada operación de un TAD tiene que tener 'signature'",
                ));
            };
            let en_blanco = sin_ops || obj.get("blank").is_some_and(es_truthy);
            let clase = obj.get("kind").map(texto).unwrap_or_default();
            let pre = obj.get("pre").map(texto).unwrap_or_default();
            let post = obj.get("post").map(texto).unwrap_or_default();
            (texto(sig_v), en_blanco, clase, pre, post)
        } else {
            if !es_truthy(op) {
                return Err(ErrorDiagrama::new(
                    "cada operación de un TAD tiene que tener 'signature'",
                ));
            }
            (
                texto(op),
                sin_ops,
                String::new(),
                String::new(),
                String::new(),
            )
        };

        con_clase |= !clase.is_empty();
        con_pre |= !pre.is_empty();
        con_post |= !post.is_empty();

        filas_completas.push([
            if en_blanco { String::new() } else { sig },
            if sin_clases {
                String::new()
            } else if clase.is_empty() {
                "—".to_string()
            } else {
                clase
            },
            if pre.is_empty() {
                "—".to_string()
            } else {
                pre
            },
            if post.is_empty() {
                "—".to_string()
            } else {
                post
            },
        ]);
    }

    let columnas = [
        ("operación", 0usize, true),
        ("clase", 1, con_clase || sin_clases),
        ("pre", 2, con_pre),
        ("post", 3, con_post),
    ];
    let usadas: Vec<(&str, usize)> = columnas
        .iter()
        .filter(|&&(_, _, usar)| usar)
        .map(|&(t, j, _)| (t, j))
        .collect();
    let encabezados: Vec<&str> = usadas.iter().map(|&(t, _)| t).collect();
    let filas_tabla: Vec<Vec<String>> = filas_completas
        .iter()
        .map(|f| usadas.iter().map(|&(_, j)| f[j].clone()).collect())
        .collect();
    let izq_cols: Vec<usize> = (0..encabezados.len()).collect();

    let mut representaciones: Vec<(String, Vec<String>)> = Vec::new();
    for r in lista_o_vacia(b, "representations")? {
        if let Some(obj) = r.as_object() {
            let lineas = match obj.get("fields") {
                None => Vec::new(),
                Some(v) if !es_truthy(v) => Vec::new(),
                Some(Value::Array(arr)) => arr.iter().map(texto).collect(),
                Some(_) => {
                    return Err(ErrorDiagrama::new("'fields' tiene que ser una lista"));
                }
            };
            let titulo = obj
                .get("name")
                .filter(|v| es_truthy(v))
                .map(texto)
                .unwrap_or_else(|| "representación".to_string());
            representaciones.push((titulo, lineas));
        } else {
            let titulo = if es_truthy(r) {
                texto(r)
            } else {
                "representación".to_string()
            };
            representaciones.push((titulo, Vec::new()));
        }
    }

    let uso: Vec<String> = lista_o_vacia(b, "client")?.iter().map(texto).collect();
    let invariante = b.get("invariant").filter(|v| es_truthy(v)).map(texto);

    let mut y = top + 4.0;
    let ancho_rep = if representaciones.is_empty() {
        0.0
    } else {
        representaciones
            .iter()
            .map(|(t, ls)| ancho_panel(t, ls, &c.typography).max(130.0) + 24.0)
            .sum::<f64>()
            - 24.0
    };
    let mut ancho = ancho_rep;

    if !uso.is_empty() {
        let titulo_u = "Cliente: sólo usa las operaciones";
        let ancho_u = ancho_panel(titulo_u, &uso, &c.typography);
        let alto_u = panel(c, 0.0, y, ancho_u, titulo_u, &uso, None);
        ancho = ancho.max(ancho_u);
        c.linea(
            ancho_u / 2.0,
            y + alto_u,
            ancho_u / 2.0,
            y + alto_u + 26.0,
            "accentPrimary",
            1.5,
            Some("main"),
            "",
        );
        y += alto_u + 29.0;
    }

    c.t(
        0.0,
        y + 13.0,
        &format!("TAD {nombre}: interfaz"),
        11.5,
        700,
        "textMain",
        "start",
        SANS,
    );
    let (w_t, h_t) = tabla(
        c,
        0.0,
        y + 22.0,
        &encabezados,
        &filas_tabla,
        TablaOpts {
            izquierda: &izq_cols,
            min_w: 70.0,
            ..TablaOpts::default()
        },
    );
    ancho = ancho.max(w_t);
    y += 22.0 + h_t;

    if let Some(inv) = invariante {
        y += 18.0;
        let msg = format!("Invariante: {inv}");
        c.t(0.0, y, &msg, 10.5, 600, "textSub", "start", MONO);
        ancho = ancho.max(c.ancho_texto(&msg, 10.5));
    }

    if !representaciones.is_empty() {
        let y_rep = y + 44.0;
        c.t(
            0.0,
            y + 18.0,
            "Representaciones posibles (ocultas para el cliente):",
            10.0,
            600,
            "textMuted",
            "start",
            MONO,
        );
        let alto_rep = representaciones
            .iter()
            .map(|(_, ls)| 24.0 + 8.0 + ls.len().max(1) as f64 * 17.0)
            .fold(0.0_f64, f64::max);
        let mut x = 0.0;
        for (titulo, lineas) in &representaciones {
            let w = ancho_panel(titulo, lineas, &c.typography).max(130.0);
            panel(c, x, y_rep, w, titulo, lineas, Some(alto_rep));
            x += w + 24.0;
        }
        y = y_rep + alto_rep;
    }

    Ok((ancho, y + 8.0))
}

/// Variante `bitfield`: subdivisión de una palabra de `unitBits` (8, 16 o 32) en campos `: N` + relleno.
fn render_bitfield(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let nombre = str_o(b, "name", "struct flags");
    let unit_bits = b
        .get("unitBits")
        .and_then(Value::as_u64)
        .map_or(32usize, |n| (n as usize).clamp(8, 32));
    let Some(fields_arr) = b.get("fields").and_then(Value::as_array) else {
        return Err(ErrorDiagrama::new(
            "'variant: bitfield' requiere 'fields' ([{name, bits}])",
        ));
    };
    let mut campos: Vec<(String, usize)> = Vec::new();
    let mut usados = 0usize;
    for (idx, item) in fields_arr.iter().enumerate() {
        let Some(obj) = item.as_object() else {
            return Err(ErrorDiagrama::new(format!(
                "campo {idx}: debe ser {{name, bits}}"
            )));
        };
        let n = obj
            .get("name")
            .filter(|v| !v.is_null())
            .map(texto)
            .unwrap_or_else(|| format!("f{idx}"));
        let bits = obj
            .get("bits")
            .and_then(Value::as_u64)
            .map_or(1usize, |u| (u as usize).max(1));
        usados += bits;
        campos.push((n, bits));
    }
    if usados > unit_bits {
        return Err(ErrorDiagrama::new(format!(
            "la suma de bits ({usados}) excede unitBits ({unit_bits})"
        )));
    }
    let relleno = unit_bits - usados;
    let en_blanco = b.get("blankValues").is_some_and(es_truthy);

    let top = encabezado(c, b, &format!("{nombre} ({unit_bits} bits)"));
    let x0 = 16.0;
    let y0 = top + 24.0;
    let ancho_total = 480.0_f64;
    let bit_w = ancho_total / unit_bits as f64;
    let bar_h = 44.0;

    // Regla de posiciones de bits (0 .. unit_bits-1)
    let mut bit_pos = 0usize;
    for (idx, (n, bits)) in campos.iter().enumerate() {
        let cx = x0 + bit_pos as f64 * bit_w;
        let cw = *bits as f64 * bit_w;
        let col = crate::pedagogia::color_acento(c, None, idx);
        c.add(format!(
            r#"<rect x="{cx:.1}" y="{y0:.1}" width="{cw:.1}" height="{bar_h:.1}" fill="{col}" fill-opacity="0.16" stroke="{col}" stroke-width="1.6"/>"#
        ));
        c.t(
            cx + 2.0,
            y0 - 6.0,
            &bit_pos.to_string(),
            8.5,
            600,
            "textMuted",
            "start",
            MONO,
        );
        if !en_blanco {
            let lbl = if cw >= 52.0 {
                format!("{n}:{bits}")
            } else {
                format!(":{bits}")
            };
            c.t(
                cx + cw / 2.0,
                y0 + bar_h / 2.0 + 4.0,
                &lbl,
                10.0,
                700,
                "textMain",
                "middle",
                MONO,
            );
        }
        bit_pos += *bits;
    }
    if relleno > 0 {
        let cx = x0 + bit_pos as f64 * bit_w;
        let cw = relleno as f64 * bit_w;
        c.add(format!(
            r#"<rect x="{cx:.1}" y="{y0:.1}" width="{cw:.1}" height="{bar_h:.1}" fill="none" stroke="{}" stroke-width="1.3" stroke-dasharray="4 3"/>"#,
            c.pal.stroke_muted
        ));
        c.t(
            cx + 2.0,
            y0 - 6.0,
            &bit_pos.to_string(),
            8.5,
            600,
            "textMuted",
            "start",
            MONO,
        );
        c.t(
            cx + cw / 2.0,
            y0 + bar_h / 2.0 + 4.0,
            &format!("relleno ({relleno}b)"),
            9.5,
            500,
            "textMuted",
            "middle",
            SANS,
        );
    }
    c.t(
        x0 + ancho_total,
        y0 - 6.0,
        &(unit_bits - 1).to_string(),
        8.5,
        600,
        "textMuted",
        "end",
        MONO,
    );

    let pie = format!(
        "usados: {usados} bits · relleno: {relleno} bits · sizeof = {} bytes",
        unit_bits.div_ceil(8)
    );
    c.t(
        x0,
        y0 + bar_h + 22.0,
        &pie,
        10.0,
        700,
        "textSub",
        "start",
        MONO,
    );
    Ok((x0 + ancho_total + 18.0, y0 + bar_h + 32.0))
}

/// Variante `algebraic_contract` de `adt`: Arquitectura de las Cuatro Fases (Sorts/Σ,
/// Operaciones clasificadas, Axiomas E y Contratos).
fn render_adt_algebraico(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let nombre = str_o(b, "name", "TAD");
    let sorts: Vec<String> = match b.get("sorts").and_then(Value::as_array) {
        Some(a) => a.iter().map(texto).collect(),
        None => vec![nombre.clone(), "Elem".into(), "Boolean".into()],
    };
    let ops = lista_o_vacia(b, "operations")?;
    let axiomas: Vec<String> = match b.get("axioms").and_then(Value::as_array) {
        Some(a) => a.iter().map(texto).collect(),
        None => Vec::new(),
    };
    let invariante = b.get("invariant").filter(|v| !v.is_null()).map(texto);
    let complejidad = b.get("complexity").filter(|v| !v.is_null()).map(texto);
    let en_blanco = b.get("blankOperations").is_some_and(es_truthy);

    let mut op_lineas: Vec<String> = Vec::new();
    for o in ops {
        if let Some(obj) = o.as_object() {
            let sig = obj.get("signature").map(texto).unwrap_or_default();
            let k = obj
                .get("kind")
                .filter(|v| !v.is_null())
                .map(texto)
                .unwrap_or_default();
            if k.is_empty() {
                op_lineas.push(sig);
            } else {
                op_lineas.push(format!("[{k}] {sig}"));
            }
        } else {
            op_lineas.push(texto(o));
        }
    }

    let mut contratos: Vec<String> = Vec::new();
    if let Some(inv) = invariante {
        contratos.push(format!("Invariante: {inv}"));
    }
    if let Some(comp) = complejidad {
        contratos.push(format!("Complejidad: {comp}"));
    }

    let ancho = op_lineas
        .iter()
        .chain(axiomas.iter())
        .chain(contratos.iter())
        .map(|s| c.ancho_texto(s, 10.5) + 32.0)
        .fold(380.0_f64, f64::max);

    let top = encabezado(c, b, &format!("Especificación algebraica · {nombre}"));
    let x0 = 12.0;
    let mut y = top + 10.0;

    let dibujar_fase =
        |c: &mut Lienzo, y_ini: f64, tit: &str, lineas: &[String], ocultar: bool| -> f64 {
            let cab_h = 22.0;
            let row_h = 18.0;
            let h = cab_h + (lineas.len().max(1) as f64) * row_h + 8.0;
            c.r(x0, y_ini, ancho, h, "fillCell", 1.4, 4.0);
            c.r(x0, y_ini, ancho, cab_h, "fillHeader", 1.4, 4.0);
            c.t(
                x0 + 10.0,
                y_ini + 15.0,
                tit,
                10.0,
                700,
                "textMain",
                "start",
                SANS,
            );
            for (i, l) in lineas.iter().enumerate() {
                let ly = y_ini + cab_h + 15.0 + i as f64 * row_h;
                if ocultar {
                    c.vacio(x0 + 12.0, x0 + ancho - 24.0, ly + 2.0);
                } else {
                    c.t(x0 + 12.0, ly, l, 10.5, 600, "textMain", "start", MONO);
                }
            }
            y_ini + h + 8.0
        };

    let s_linea = vec![format!("Sorts: {}", sorts.join(", "))];
    y = dibujar_fase(c, y, "1. Sorts y Signatura (Σ)", &s_linea, false);
    if !op_lineas.is_empty() {
        y = dibujar_fase(
            c,
            y,
            "2. Operaciones (Generadores · Modificadores · Observadores)",
            &op_lineas,
            en_blanco,
        );
    }
    if !axiomas.is_empty() {
        y = dibujar_fase(c, y, "3. Axiomas (E)", &axiomas, false);
    }
    if !contratos.is_empty() {
        y = dibujar_fase(c, y, "4. Contratos e Invariantes", &contratos, false);
    }

    Ok((x0 + ancho + 14.0, y + 4.0))
}
