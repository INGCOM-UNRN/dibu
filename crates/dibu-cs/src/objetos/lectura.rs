use super::*;

// ---------------------------------------------------------------------------
// Lectura
// ---------------------------------------------------------------------------

pub(super) fn error(msg: impl Into<String>) -> ErrorDiagrama {
    ErrorDiagrama::new(msg)
}

/// Una variable, un campo o una celda: `{name, type, value | ref, blank}`; en las celdas, también
/// un valor suelto (`3`, `"x"`). En C, además `id` e `indeterminate`.
pub(super) fn leer_ranura(
    dato: &Value,
    nombre_por_omision: &str,
    donde: &str,
    lang: Lenguaje,
) -> Result<Ranura, ErrorDiagrama> {
    let Some(obj) = dato.as_object() else {
        return Ok(Ranura {
            nombre: nombre_por_omision.to_string(),
            tipo: None,
            valor: Valor::Dato(if dato.is_null() {
                dato_nulo(lang)
            } else {
                mostrar_celda(dato, lang)
            }),
            en_blanco: false,
            id: None,
            indeterminado: false,
            direccion: None,
            const_puntero: false,
            const_destino: false,
        });
    };
    let nombre = obj
        .get("name")
        .map(texto)
        .unwrap_or_else(|| nombre_por_omision.to_string());
    if nombre.is_empty() {
        return Err(error(format!("{donde}: falta 'name'")));
    }
    let tipo = obj.get("type").filter(|v| !v.is_null()).map(texto);
    let c = lang == Lenguaje::C;
    let indeterminado = c && obj.get("indeterminate").is_some_and(es_truthy);
    let valor = match (obj.get("value"), obj.contains_key("ref")) {
        (Some(_), true) => {
            return Err(error(format!(
                "{donde}: '{nombre}' tiene 'value' y 'ref' (un valor o una referencia, no los dos)"
            )));
        }
        _ if indeterminado && (obj.contains_key("value") || obj.contains_key("ref")) => {
            return Err(error(format!(
                "{donde}: '{nombre}' es 'indeterminate': no lleva 'value' ni 'ref'"
            )));
        }
        (_, true) => match obj.get("ref") {
            Some(Value::Null) | None => Valor::Ref(None),
            Some(r) => Valor::Ref(Some(texto(r))),
        },
        (Some(v), false) => Valor::Dato(if v.is_null() {
            dato_nulo(lang)
        } else {
            mostrar_dato(v, lang)
        }),
        (None, false) => Valor::Dato(String::new()),
    };
    let id = if c {
        obj.get("id")
            .filter(|v| !v.is_null())
            .map(texto)
            .filter(|s| !s.is_empty())
    } else {
        None
    };
    Ok(Ranura {
        nombre,
        tipo,
        valor,
        en_blanco: obj.get("blank").is_some_and(es_truthy),
        id,
        indeterminado,
        direccion: if c {
            obj.get("address")
                .filter(|v| !v.is_null())
                .map(texto)
                .filter(|s| !s.is_empty())
        } else {
            None
        },
        const_puntero: obj.get("constPointer").is_some_and(es_truthy)
            || obj.get("final").is_some_and(es_truthy)
            || obj.get("isFinal").is_some_and(es_truthy),
        const_destino: obj.get("constTarget").is_some_and(es_truthy),
    })
}

/// Un texto se muestra entre comillas, como en el código; los números y booleanos, tal cual. En
/// C, todo tal cual (`'a'`, `0x10`, `"hola"`): el valor se escribe como en el código.
pub(super) fn mostrar_dato(v: &Value, lang: Lenguaje) -> String {
    match lang {
        Lenguaje::Python => match v {
            Value::Null => "None".to_string(),
            Value::Bool(true) => "True".to_string(),
            Value::Bool(false) => "False".to_string(),
            Value::String(s) if s.contains('\'') && !s.contains('"') => format!("\"{s}\""),
            Value::String(s) => format!("'{}'", s.replace('\'', "\\'")),
            otro => texto(otro),
        },
        Lenguaje::C => texto(v),
        Lenguaje::Java => match v {
            Value::String(s) => format!("\"{s}\""),
            otro => texto(otro),
        },
    }
}

/// Un valor suelto de una celda (`elements: [1, "a"]`): tal cual en Java y C, como `repr` en Python.
pub(super) fn mostrar_celda(v: &Value, lang: Lenguaje) -> String {
    if lang == Lenguaje::Python {
        mostrar_dato(v, lang)
    } else {
        texto(v)
    }
}

/// Una referencia nula: `null` en Java, `None` en Python, `NULL` en C.
pub(super) fn nulo(lang: Lenguaje) -> &'static str {
    match lang {
        Lenguaje::Java => "null",
        Lenguaje::Python => "None",
        Lenguaje::C => "NULL",
    }
}

/// Un valor `null` declarado como dato: vacío en Java y C, `None` en Python.
pub(super) fn dato_nulo(lang: Lenguaje) -> String {
    if lang == Lenguaje::Python {
        "None".to_string()
    } else {
        String::new()
    }
}

pub(super) fn leer_ranuras(
    dato: Option<&Value>,
    donde: &str,
    celdas: bool,
    lang: Lenguaje,
) -> Result<Vec<Ranura>, ErrorDiagrama> {
    let Some(v) = dato.filter(|v| !v.is_null()) else {
        return Ok(Vec::new());
    };
    let ranuras: Vec<Ranura> = match v {
        Value::Array(lista) => lista
            .iter()
            .enumerate()
            .map(|(i, d)| {
                leer_ranura(
                    d,
                    &if celdas {
                        format!("[{i}]")
                    } else {
                        String::new()
                    },
                    donde,
                    lang,
                )
            })
            .collect::<Result<_, _>>()?,
        // `vars: {a: 3, b: 4}`: sólo valores, como en call_stack.
        Value::Object(mapa) if !celdas => mapa
            .iter()
            .map(|(k, val)| {
                Ok(Ranura {
                    nombre: k.clone(),
                    tipo: None,
                    valor: Valor::Dato(if val.is_null() {
                        dato_nulo(lang)
                    } else {
                        mostrar_dato(val, lang)
                    }),
                    en_blanco: false,
                    id: None,
                    indeterminado: false,
                    direccion: None,
                    const_puntero: false,
                    const_destino: false,
                })
            })
            .collect::<Result<_, ErrorDiagrama>>()?,
        _ => {
            return Err(error(format!(
                "{donde}: se espera una lista{}",
                if celdas {
                    ""
                } else {
                    " de {name, value | ref}"
                }
            )));
        }
    };
    if ranuras.len() > MAX_RANURAS {
        return Err(error(format!(
            "{donde}: hay {} entradas; el máximo es {MAX_RANURAS}",
            ranuras.len()
        )));
    }
    Ok(ranuras)
}

pub(super) fn leer_marcos(
    dato: Option<&Value>,
    donde: &str,
    lang: Lenguaje,
) -> Result<Vec<Marco>, ErrorDiagrama> {
    let Some(v) = dato.filter(|v| !v.is_null()) else {
        return Ok(Vec::new());
    };
    let Some(lista) = v.as_array() else {
        return Err(error(format!(
            "{donde}: 'frames' tiene que ser una lista de marcos (de main al tope)"
        )));
    };
    if lista.len() > MAX_MARCOS {
        return Err(error(format!(
            "{donde}: hay {} marcos; el máximo es {MAX_MARCOS}",
            lista.len()
        )));
    }
    lista
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let Some(obj) = m.as_object() else {
                return Err(error(format!(
                    "{donde}: el marco {i} tiene que ser un objeto con 'function'"
                )));
            };
            let funcion = obj.get("function").map(texto).unwrap_or_default();
            if funcion.is_empty() {
                return Err(error(format!("{donde}: el marco {i} no tiene 'function'")));
            }
            let lugar = format!("{donde}, marco {funcion}");
            let mut ranuras = leer_ranuras(obj.get("params"), &lugar, false, lang)?;
            ranuras.extend(leer_ranuras(obj.get("vars"), &lugar, false, lang)?);
            if ranuras.len() > MAX_RANURAS {
                return Err(error(format!(
                    "{lugar}: hay {} variables; el máximo es {MAX_RANURAS}",
                    ranuras.len()
                )));
            }
            Ok(Marco { funcion, ranuras })
        })
        .collect()
}

/// `storage` y `frame` de un objeto de C. El marco se busca por su índice (0 es `main`) o por el
/// nombre de la función; un marco que no está es uno que ya terminó.
pub(super) fn leer_almacen(
    obj: &serde_json::Map<String, Value>,
    marcos: &[Marco],
    lugar: &str,
) -> Result<Almacen, ErrorDiagrama> {
    let almacen = obj.get("storage").filter(|v| !v.is_null()).map(texto);
    match almacen.as_deref() {
        None | Some("heap") => {
            if obj.contains_key("frame") {
                return Err(error(format!(
                    "{lugar}: 'frame' es sólo para 'storage: auto'"
                )));
            }
            Ok(Almacen::Heap)
        }
        Some("static") => Ok(Almacen::Estatico),
        Some("auto") => {
            let Some(m) = obj.get("frame").filter(|v| !v.is_null()) else {
                return Err(error(format!(
                    "{lugar}: un objeto 'storage: auto' necesita 'frame' (la función o su índice)"
                )));
            };
            if let Some(i) = m.as_u64() {
                let i = i as usize;
                if i >= marcos.len() {
                    return Err(error(format!(
                        "{lugar}: no hay un marco {i} (hay {})",
                        marcos.len()
                    )));
                }
                return Ok(Almacen::Automatico(Some(i), marcos[i].funcion.clone()));
            }
            let nombre = texto(m);
            // El de más arriba, si la función está más de una vez (recursión).
            let indice = marcos.iter().rposition(|mc| mc.funcion == nombre);
            Ok(Almacen::Automatico(indice, nombre))
        }
        Some(otro) => Err(error(format!(
            "{lugar}: 'storage' es heap, static o auto, no '{otro}'"
        ))),
    }
}

pub(super) fn leer_objetos(
    dato: Option<&Value>,
    marcos: &[Marco],
    donde: &str,
    lang: Lenguaje,
) -> Result<Vec<Objeto>, ErrorDiagrama> {
    let Some(v) = dato.filter(|v| !v.is_null()) else {
        return Ok(Vec::new());
    };
    let Some(lista) = v.as_array() else {
        return Err(error(format!(
            "{donde}: 'objects' tiene que ser una lista de objetos con 'id'"
        )));
    };
    if lista.len() > MAX_OBJETOS {
        return Err(error(format!(
            "{donde}: hay {} objetos; el máximo es {MAX_OBJETOS}",
            lista.len()
        )));
    }
    let c = lang == Lenguaje::C;
    let mut objetos = Vec::with_capacity(lista.len());
    for (i, o) in lista.iter().enumerate() {
        let Some(obj) = o.as_object() else {
            return Err(error(format!(
                "{donde}: el objeto {i} tiene que tener 'id'"
            )));
        };
        let id = obj
            .get("id")
            .filter(|v| !v.is_null())
            .map(texto)
            .unwrap_or_default();
        if id.is_empty() {
            return Err(error(format!("{donde}: el objeto {i} no tiene 'id'")));
        }
        let lugar = format!("{donde}, objeto {id}");
        let claves = ["fields", "elements", "value"]
            .iter()
            .filter(|k| obj.contains_key(**k))
            .count();
        if claves > 1 {
            return Err(error(format!(
                "{lugar}: usar sólo uno de 'fields', 'elements' o 'value'"
            )));
        }
        let contenido = if obj.contains_key("elements") {
            Contenido::Elementos(leer_ranuras(obj.get("elements"), &lugar, true, lang)?)
        } else if let Some(v) = obj.get("value") {
            Contenido::Texto(if v.is_null() {
                dato_nulo(lang)
            } else {
                mostrar_dato(v, lang)
            })
        } else {
            Contenido::Campos(leer_ranuras(obj.get("fields"), &lugar, false, lang)?)
        };
        let almacen = if c {
            leer_almacen(obj, marcos, &lugar)?
        } else {
            Almacen::Heap
        };
        let terminado = (c && obj.get("ended").is_some_and(es_truthy))
            || obj
                .get("gcState")
                .and_then(Value::as_str)
                .is_some_and(|s| s == "collected");
        if let Almacen::Automatico(None, f) = &almacen {
            if !terminado {
                return Err(error(format!(
                    "{lugar}: el marco '{f}' no está en 'frames'; si ya terminó, el objeto lleva 'ended: true'"
                )));
            }
        }
        let grupo = obj.get("group").filter(|v| es_truthy(v)).map(texto);
        let tipo_str = obj
            .get("type")
            .filter(|v| !v.is_null())
            .map(texto)
            .unwrap_or_default();
        let inmutable = match obj.get("immutable").filter(|v| !v.is_null()) {
            Some(v) => es_truthy(v),
            None if lang == Lenguaje::Python => matches!(
                tipo_str.trim(),
                "int" | "float" | "str" | "bool" | "tuple" | "frozenset" | "bytes" | "NoneType"
            ),
            None => false,
        };
        let es_codigo_fn = obj
            .get("kind")
            .and_then(Value::as_str)
            .is_some_and(|k| k == "code_fn" || k == "function");
        let es_metaspace =
            obj.get("static").is_some_and(es_truthy) || obj.get("metaspace").is_some_and(es_truthy);
        let gen_gc = obj.get("gen").filter(|v| !v.is_null()).map(texto);
        objetos.push(Objeto {
            id,
            tipo: tipo_str,
            contenido,
            grupo: if almacen == Almacen::Estatico {
                grupo.or_else(|| Some(ESTATICO.to_string()))
            } else if es_codigo_fn {
                grupo.or_else(|| Some(".text".to_string()))
            } else if es_metaspace {
                grupo.or_else(|| Some("Metaspace / static".to_string()))
            } else if gen_gc.is_some() {
                grupo.or(gen_gc)
            } else {
                grupo
            },
            almacen,
            terminado,
            direccion: if c {
                obj.get("address").filter(|v| !v.is_null()).map(texto)
            } else {
                None
            },
            inmutable,
            es_codigo_fn,
        });
    }
    Ok(objetos)
}

pub(super) fn leer_vista(
    obj: &Bloque,
    donde: &str,
    lang: Lenguaje,
) -> Result<Vista, ErrorDiagrama> {
    let marcos = leer_marcos(obj.get("frames"), donde, lang)?;
    let objetos = leer_objetos(obj.get("objects"), &marcos, donde, lang)?;
    let mut terminados: Vec<String> = Vec::new();
    for o in &objetos {
        if let Almacen::Automatico(None, f) = &o.almacen {
            if !terminados.contains(f) {
                terminados.push(f.clone());
            }
        }
    }
    let vista = Vista {
        rotulo: obj.get("label").filter(|v| es_truthy(v)).map(texto),
        sentencia: obj
            .get("statement")
            .or_else(|| obj.get("code"))
            .filter(|v| es_truthy(v))
            .map(texto),
        marcos,
        objetos,
        terminados,
    };
    if vista.marcos.is_empty() && vista.objetos.is_empty() {
        return Err(error(format!("{donde}: no hay 'frames' ni 'objects'")));
    }
    validar(&vista, donde, lang)?;
    Ok(vista)
}

/// A qué apunta un destino de C: un objeto o una variable entera, un campo, una celda o el límite
/// excluido de un arreglo (`A[n]`).
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Parte {
    Entero,
    Campo(String),
    Celda(usize),
}

/// `B`, `B.sig` o `A[2]`.
pub(super) fn partir_destino(destino: &str) -> (&str, Option<Parte>) {
    if let Some((base, resto)) = destino.split_once('[') {
        if let Some(n) = resto
            .strip_suffix(']')
            .and_then(|n| n.trim().parse::<usize>().ok())
        {
            return (base.trim(), Some(Parte::Celda(n)));
        }
        return (destino, None);
    }
    if let Some((base, campo)) = destino.split_once('.') {
        return (base.trim(), Some(Parte::Campo(campo.trim().to_string())));
    }
    (destino.trim(), Some(Parte::Entero))
}

/// IDs únicos y referencias a objetos que existen (en C, también a variables, campos y celdas).
pub(super) fn validar(v: &Vista, donde: &str, lang: Lenguaje) -> Result<(), ErrorDiagrama> {
    let c = lang == Lenguaje::C;
    let mut ids = HashSet::new();
    for o in &v.objetos {
        if !ids.insert(o.id.as_str()) {
            return Err(error(format!("{donde}: el ID '{}' está repetido", o.id)));
        }
    }
    let mut variables: HashSet<&str> = HashSet::new();
    for r in v.marcos.iter().flat_map(|m| &m.ranuras) {
        if let Some(id) = &r.id {
            if !ids.insert(id.as_str()) {
                return Err(error(format!("{donde}: el ID '{id}' está repetido")));
            }
            variables.insert(id.as_str());
        }
    }
    if c {
        // Dos objetos vivos no ocupan la misma dirección; un bloque terminado sí puede compartirla
        // con el que la reutiliza, y siguen siendo dos objetos.
        let mut direcciones: HashMap<&str, &str> = HashMap::new();
        for o in v.objetos.iter().filter(|o| !o.terminado) {
            if let Some(d) = &o.direccion {
                if let Some(otro) = direcciones.insert(d.as_str(), o.id.as_str()) {
                    return Err(error(format!(
                        "{donde}: '{otro}' y '{}' están vivos en la misma dirección {d}",
                        o.id
                    )));
                }
            }
        }
    }
    let por_id: HashMap<&str, &Objeto> = v.objetos.iter().map(|o| (o.id.as_str(), o)).collect();
    let ranuras = v
        .marcos
        .iter()
        .flat_map(|m| {
            m.ranuras
                .iter()
                .map(move |r| (format!("{}.{}", m.funcion, r.nombre), r))
        })
        .chain(v.objetos.iter().flat_map(|o| {
            o.ranuras()
                .iter()
                .map(move |r| (format!("{}.{}", o.id, r.nombre), r))
        }));
    for (lugar, r) in ranuras {
        let Valor::Ref(Some(destino)) = &r.valor else {
            continue;
        };
        if !c {
            if !por_id.contains_key(destino.as_str()) {
                return Err(error(format!(
                    "{donde}: {lugar} refiere a '{destino}', que no está en 'objects'"
                )));
            }
            continue;
        }
        let (base, parte) = partir_destino(destino);
        let Some(parte) = parte else {
            return Err(error(format!(
                "{donde}: {lugar} apunta a '{destino}': se espera ID, ID.campo o ID[i]"
            )));
        };
        if variables.contains(base) {
            if parte != Parte::Entero {
                return Err(error(format!(
                    "{donde}: {lugar} apunta a '{destino}', pero '{base}' es una variable simple; declararla como objeto 'storage: auto'"
                )));
            }
            continue;
        }
        let Some(o) = por_id.get(base) else {
            return Err(error(format!(
                "{donde}: {lugar} apunta a '{destino}', y '{base}' no es un objeto ni una variable con 'id'"
            )));
        };
        match (&parte, &o.contenido) {
            (Parte::Entero, _) => {}
            (Parte::Campo(campo), Contenido::Campos(campos)) => {
                if !campos.iter().any(|r| &r.nombre == campo) {
                    return Err(error(format!("{donde}: {lugar} apunta a '{destino}', y '{base}' no tiene el campo '{campo}'")));
                }
            }
            (Parte::Celda(k), Contenido::Elementos(celdas)) => {
                if *k > celdas.len() {
                    return Err(error(format!(
                        "{donde}: {lugar} apunta a '{destino}', fuera de '{base}' (tiene {} celdas; {} es el límite)",
                        celdas.len(),
                        celdas.len()
                    )));
                }
            }
            (Parte::Campo(_), _) => {
                return Err(error(format!(
                    "{donde}: {lugar} apunta a '{destino}', pero '{base}' no tiene campos"
                )));
            }
            (Parte::Celda(_), _) => {
                return Err(error(format!(
                    "{donde}: {lugar} apunta a '{destino}', pero '{base}' no es un arreglo"
                )));
            }
        }
    }
    Ok(())
}

/// Los objetos a los que se llega desde el stack (y, en C, desde los objetos estáticos y
/// automáticos), siguiendo referencias. Un bloque con la vida terminada no lleva a ningún lado.
pub(super) fn alcanzables(v: &Vista) -> HashSet<String> {
    let por_id: HashMap<&str, &Objeto> = v.objetos.iter().map(|o| (o.id.as_str(), o)).collect();
    let base = |d: &str| -> String { partir_destino(d).0.to_string() };
    let mut vistos = HashSet::new();
    let mut cola: VecDeque<String> = v
        .marcos
        .iter()
        .flat_map(|m| &m.ranuras)
        .chain(
            v.objetos
                .iter()
                .filter(|o| o.almacen != Almacen::Heap && !o.terminado)
                .flat_map(|o| o.ranuras()),
        )
        .filter_map(|r| match &r.valor {
            Valor::Ref(Some(d)) => Some(base(d)),
            _ => None,
        })
        .collect();
    while let Some(id) = cola.pop_front() {
        if !vistos.insert(id.clone()) {
            continue;
        }
        if let Some(o) = por_id.get(id.as_str()).filter(|o| !o.terminado) {
            for r in o.ranuras() {
                if let Valor::Ref(Some(d)) = &r.valor {
                    cola.push_back(base(d));
                }
            }
        }
    }
    vistos
}
