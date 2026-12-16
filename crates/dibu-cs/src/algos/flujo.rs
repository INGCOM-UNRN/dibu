use super::*;

// ---------------------------------------------------------------------------
// Diagrama de flujo: secuencia, decisión y repetición
// ---------------------------------------------------------------------------

pub(super) const SEP_FLUJO: f64 = 26.0;
pub(super) const ALTO_ROMBO: f64 = 60.0;
pub(super) const MAX_PROF_FLUJO: usize = 64;

const ETIQ_SI: &str = "Sí";
const ETIQ_NO: &str = "No";
const ETIQ_PARA_CADA: &str = "para cada";
const ETIQ_SIGUIENTE: &str = "siguiente";
const ETIQ_TERMINO: &str = "terminó";

pub(super) enum PasoFlujo {
    Proceso {
        texto: String,
        en_blanco: bool,
        resaltar: bool,
    },
    Io {
        texto: String,
        en_blanco: bool,
        resaltar: bool,
    },
    Si {
        texto: String,
        a: Vec<PasoFlujo>,
        b: Vec<PasoFlujo>,
        en_blanco: bool,
        resaltar: bool,
    },
    Mientras {
        texto: String,
        a: Vec<PasoFlujo>,
        en_blanco: bool,
        resaltar: bool,
    },
    /// `for`: recorre un iterable. La condición (quedan elementos) y el avance son implícitos.
    Para {
        /// Las variables del recorrido, como en hijitus (`for i, x in ...` tiene dos).
        variables: Vec<String>,
        /// El iterable, tal como lo escribió el autor (`range(3)`, `xs`, `enumerate(palabra)`).
        iterable: String,
        /// El texto original, para los `for` que no se pueden descomponer.
        texto: String,
        a: Vec<PasoFlujo>,
        en_blanco: bool,
        en_blanco_var: bool,
        en_blanco_in: bool,
        resaltar: bool,
    },
    /// `do … while`: el cuerpo se ejecuta antes de evaluar la condición.
    Repetir {
        texto: String,
        a: Vec<PasoFlujo>,
        en_blanco: bool,
        resaltar: bool,
    },
    /// `break`, `continue` o `return`: un salto a la salida o a la condición del lazo más interno,
    /// o al final de la función. `lado` es el hint de `side`: en `return`, por omisión sale por
    /// el lado del eje donde está; en `break` y `continue`, por omisión sale por la derecha.
    Salto {
        tipo: TipoSalto,
        texto: String,
        en_blanco: bool,
        resaltar: bool,
        lado: Option<Lado>,
    },
    /// `try` con sus `except`, `else` y `finally`, y si se propaga una excepción no capturada.
    Intentar {
        cuerpo: Vec<PasoFlujo>,
        manejadores: Vec<(String, Vec<PasoFlujo>)>,
        sino: Vec<PasoFlujo>,
        limpieza: Vec<PasoFlujo>,
        propaga: bool,
        resaltar: bool,
    },
}

/// Hacia qué lado sale un `return`, `break` o `continue` por su carril: `side: left` o
/// `side: right`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Lado {
    Izquierda,
    Derecha,
}

/// `highlight: true` en un paso: la marca de un camino (ver `resaltado`).
fn leer_resaltado(
    obj: &serde_json::Map<String, Value>,
    lugar: &str,
) -> Result<bool, ErrorDiagrama> {
    match obj.get("highlight") {
        None | Some(Value::Null) => Ok(false),
        Some(Value::Bool(b)) => Ok(*b),
        Some(_) => Err(ErrorDiagrama::new(format!(
            "{lugar}: 'highlight' es true o false"
        ))),
    }
}

/// `side: left` o `side: right` en un `return`; en otro paso es un error de lectura.
fn leer_lado(
    obj: &serde_json::Map<String, Value>,
    lugar: &str,
) -> Result<Option<Lado>, ErrorDiagrama> {
    match obj.get("side") {
        None | Some(Value::Null) => Ok(None),
        Some(_)
            if !["return", "break", "continue"]
                .iter()
                .any(|k| obj.contains_key(*k)) =>
        {
            Err(ErrorDiagrama::new(format!(
                "{lugar}: 'side' sólo se usa en un return, break o continue"
            )))
        }
        Some(Value::String(s)) if s == "left" => Ok(Some(Lado::Izquierda)),
        Some(Value::String(s)) if s == "right" => Ok(Some(Lado::Derecha)),
        Some(_) => Err(ErrorDiagrama::new(format!(
            "{lugar}: 'side' es left o right"
        ))),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum TipoSalto {
    Break,
    Continue,
    Return,
}

impl PasoFlujo {
    pub(super) fn es_salto(&self) -> bool {
        matches!(self, Self::Salto { .. })
    }

    pub(super) fn es_lazo(&self) -> bool {
        matches!(
            self,
            Self::Mientras { .. } | Self::Para { .. } | Self::Repetir { .. }
        )
    }

    /// Si el paso forma parte del camino marcado con `highlight: true`.
    pub(super) fn resaltado(&self) -> bool {
        match self {
            Self::Proceso { resaltar, .. }
            | Self::Io { resaltar, .. }
            | Self::Si { resaltar, .. }
            | Self::Mientras { resaltar, .. }
            | Self::Para { resaltar, .. }
            | Self::Repetir { resaltar, .. }
            | Self::Salto { resaltar, .. }
            | Self::Intentar { resaltar, .. } => *resaltar,
        }
    }
}

/// Si la lista termina en un salto: entonces no hay arista hacia lo que sigue.
pub(super) fn termina_en_salto(pasos: &[PasoFlujo]) -> bool {
    pasos.last().is_some_and(PasoFlujo::es_salto)
}

/// Los `break` y `continue` que salen de este lazo (no de uno anidado): uno por carril.
/// Cuántos `break` y `continue` del lazo salen por la derecha y cuántos por la izquierda.
pub(super) fn saltos_por_lado(pasos: &[PasoFlujo]) -> (usize, usize) {
    pasos
        .iter()
        .map(|p| match p {
            PasoFlujo::Salto { tipo, lado, .. } if *tipo != TipoSalto::Return => {
                if *lado == Some(Lado::Izquierda) {
                    (0, 1)
                } else {
                    (1, 0)
                }
            }
            PasoFlujo::Si { a, b, .. } => {
                let (da, ia) = saltos_por_lado(a);
                let (db, ib) = saltos_por_lado(b);
                (da + db, ia + ib)
            }
            p if p.es_lazo() => (0, 0),
            _ => (0, 0),
        })
        .fold((0, 0), |(d, i), (dd, ii)| (d + dd, i + ii))
}

/// Los `return` de todo el diagrama: van al final de la función, por un carril cada uno.
pub(super) fn retornos_flujo(pasos: &[PasoFlujo]) -> usize {
    pasos
        .iter()
        .map(|p| match p {
            PasoFlujo::Salto {
                tipo: TipoSalto::Return,
                ..
            } => 1,
            PasoFlujo::Si { a, b, .. } => retornos_flujo(a) + retornos_flujo(b),
            PasoFlujo::Mientras { a, .. }
            | PasoFlujo::Para { a, .. }
            | PasoFlujo::Repetir { a, .. } => retornos_flujo(a),
            _ => 0,
        })
        .sum()
}

pub(super) const PASO_CARRIL: f64 = 8.0;

/// El ancho extra, a la derecha de un lazo, para los carriles de sus saltos.
pub(super) fn ancho_carriles(n: usize) -> f64 {
    if n == 0 {
        0.0
    } else {
        8.0 + n as f64 * PASO_CARRIL
    }
}

impl PasoFlujo {
    pub(super) fn texto(&self) -> &str {
        match self {
            Self::Proceso { texto, .. }
            | Self::Io { texto, .. }
            | Self::Si { texto, .. }
            | Self::Mientras { texto, .. }
            | Self::Para { texto, .. }
            | Self::Repetir { texto, .. }
            | Self::Salto { texto, .. } => texto,
            Self::Intentar { .. } => "",
        }
    }

    pub(super) fn en_blanco(&self) -> bool {
        match self {
            Self::Proceso { en_blanco, .. }
            | Self::Io { en_blanco, .. }
            | Self::Si { en_blanco, .. }
            | Self::Mientras { en_blanco, .. }
            | Self::Para { en_blanco, .. }
            | Self::Repetir { en_blanco, .. }
            | Self::Salto { en_blanco, .. } => *en_blanco,
            Self::Intentar { .. } => false,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct MedidaFlujo {
    pub(super) izq: f64,
    pub(super) der: f64,
    pub(super) alto: f64,
}

/// Dónde está la lista que se lee: dentro de un lazo (admite `break` y `continue`) o de un `try`.
#[derive(Clone, Copy, Default)]
pub(super) struct Ambito {
    pub(super) en_lazo: bool,
    pub(super) en_try: bool,
}

pub(super) fn parsear_pasos_flujo(
    dato: Option<&Value>,
    donde: &str,
    prof: usize,
    total: &mut usize,
    ambito: Ambito,
) -> Result<Vec<PasoFlujo>, ErrorDiagrama> {
    if prof > MAX_PROF_FLUJO {
        return Err(ErrorDiagrama::new(
            "el diagrama de flujo excede la profundidad máxima permitida",
        ));
    }
    let Some(v) = dato else {
        return Ok(Vec::new());
    };
    if v.is_null() {
        return Ok(Vec::new());
    }
    let Some(lista) = v.as_array() else {
        return Err(ErrorDiagrama::new(format!(
            "{donde}: los pasos van en una lista"
        )));
    };
    let mut pasos = Vec::with_capacity(lista.len().min(MAX_PASOS_FLUJO));
    for (n, p) in lista.iter().enumerate() {
        *total += 1;
        if *total > MAX_PASOS_FLUJO {
            return Err(ErrorDiagrama::new(format!(
                "el diagrama de flujo supera los {MAX_PASOS_FLUJO} pasos máximos"
            )));
        }
        let lugar = format!("{donde}, paso {n}");
        let Some(obj) = p.as_object() else {
            pasos.push(PasoFlujo::Proceso {
                texto: texto(p),
                en_blanco: false,
                resaltar: false,
            });
            continue;
        };
        let en_blanco = obj.get("blank").is_some_and(es_truthy);
        let resaltar = leer_resaltado(obj, &lugar)?;
        let lado = leer_lado(obj, &lugar)?;
        if let Some(cond) = obj.get("if") {
            let entonces = parsear_pasos_flujo(obj.get("then"), &lugar, prof + 1, total, ambito)?;
            let sino = parsear_pasos_flujo(obj.get("else"), &lugar, prof + 1, total, ambito)?;
            pasos.push(PasoFlujo::Si {
                texto: texto(cond),
                a: entonces,
                b: sino,
                en_blanco,
                resaltar,
            });
        } else if obj.contains_key("while") || obj.contains_key("for") {
            let cuerpo = parsear_pasos_flujo(
                obj.get("do"),
                &lugar,
                prof + 1,
                total,
                Ambito {
                    en_lazo: true,
                    ..ambito
                },
            )?;
            if cuerpo.is_empty() {
                return Err(ErrorDiagrama::new(format!(
                    "{lugar}: la repetición no tiene cuerpo ('do')"
                )));
            }
            if let Some(val_for) = obj.get("for") {
                let (variables, iterable, texto_orig) = parsear_for(val_for, &lugar)?;
                let en_blanco_var = obj.get("blankVar").is_some_and(es_truthy);
                let en_blanco_in = obj.get("blankIn").is_some_and(es_truthy);
                pasos.push(PasoFlujo::Para {
                    variables,
                    iterable,
                    texto: texto_orig,
                    a: cuerpo,
                    en_blanco,
                    en_blanco_var,
                    en_blanco_in,
                    resaltar,
                });
            } else {
                let cond = obj.get("while").map(texto).unwrap_or_default();
                pasos.push(PasoFlujo::Mientras {
                    texto: cond,
                    a: cuerpo,
                    en_blanco,
                    resaltar,
                });
            }
        } else if let Some(cond) = obj.get("doWhile") {
            let cuerpo = parsear_pasos_flujo(
                obj.get("do"),
                &lugar,
                prof + 1,
                total,
                Ambito {
                    en_lazo: true,
                    ..ambito
                },
            )?;
            if cuerpo.is_empty() {
                return Err(ErrorDiagrama::new(format!(
                    "{lugar}: la repetición no tiene cuerpo ('do')"
                )));
            }
            pasos.push(PasoFlujo::Repetir {
                texto: texto(cond),
                a: cuerpo,
                en_blanco,
                resaltar,
            });
        } else if obj.contains_key("break") || obj.contains_key("continue") {
            let (tipo, nombre) = if obj.contains_key("break") {
                (TipoSalto::Break, "break")
            } else {
                (TipoSalto::Continue, "continue")
            };
            if ambito.en_try {
                return Err(ErrorDiagrama::new(format!(
                    "{lugar}: '{nombre}' dentro de un try todavía no se dibuja"
                )));
            }
            if !ambito.en_lazo {
                return Err(ErrorDiagrama::new(format!(
                    "{lugar}: '{nombre}' fuera de un lazo"
                )));
            }
            pasos.push(PasoFlujo::Salto {
                tipo,
                texto: nombre.to_string(),
                en_blanco,
                resaltar,
                lado,
            });
        } else if let Some(r) = obj.get("return") {
            if ambito.en_try {
                return Err(ErrorDiagrama::new(format!(
                    "{lugar}: 'return' dentro de un try todavía no se dibuja"
                )));
            }
            let expr = match r {
                Value::Null | Value::Bool(true) => String::new(),
                otro => texto(otro),
            };
            pasos.push(PasoFlujo::Salto {
                tipo: TipoSalto::Return,
                texto: if expr.is_empty() {
                    "return".to_string()
                } else {
                    format!("return {expr}")
                },
                en_blanco,
                resaltar,
                lado,
            });
        } else if obj.contains_key("try") {
            if ambito.en_try {
                return Err(ErrorDiagrama::new(format!(
                    "{lugar}: un try dentro de otro todavía no se dibuja"
                )));
            }
            let dentro = Ambito {
                en_try: true,
                ..ambito
            };
            let cuerpo = parsear_pasos_flujo(obj.get("try"), &lugar, prof + 1, total, dentro)?;
            if cuerpo.is_empty() {
                return Err(ErrorDiagrama::new(format!(
                    "{lugar}: el try no tiene pasos"
                )));
            }
            let mut manejadores = Vec::new();
            match obj.get("except") {
                None | Some(Value::Null) => {}
                Some(Value::Array(lista)) => {
                    for (k, m) in lista.iter().enumerate() {
                        let Some(mo) = m.as_object() else {
                            return Err(ErrorDiagrama::new(format!(
                                "{lugar}: cada except es un objeto con 'matches' y 'do'"
                            )));
                        };
                        let rotulo = match mo.get("matches") {
                            None | Some(Value::Null) => "except".to_string(),
                            Some(Value::Array(tipos)) => {
                                format!(
                                    "except ({})",
                                    tipos.iter().map(texto).collect::<Vec<_>>().join(", ")
                                )
                            }
                            Some(t) => format!("except {}", texto(t)),
                        };
                        let pasos_m = parsear_pasos_flujo(
                            mo.get("do"),
                            &format!("{lugar}, except {k}"),
                            prof + 1,
                            total,
                            dentro,
                        )?;
                        manejadores.push((rotulo, pasos_m));
                    }
                }
                Some(_) => {
                    return Err(ErrorDiagrama::new(format!(
                        "{lugar}: 'except' es una lista de {{matches, do}}"
                    )));
                }
            }
            let sino = parsear_pasos_flujo(obj.get("else"), &lugar, prof + 1, total, dentro)?;
            let limpieza =
                parsear_pasos_flujo(obj.get("finally"), &lugar, prof + 1, total, dentro)?;
            if !sino.is_empty() && manejadores.is_empty() {
                return Err(ErrorDiagrama::new(format!(
                    "{lugar}: un else de try necesita algún except"
                )));
            }
            if manejadores.is_empty() && limpieza.is_empty() {
                return Err(ErrorDiagrama::new(format!(
                    "{lugar}: un try necesita except o finally"
                )));
            }
            pasos.push(PasoFlujo::Intentar {
                cuerpo,
                manejadores,
                sino,
                limpieza,
                propaga: obj.get("propagate").is_some_and(es_truthy),
                resaltar,
            });
        } else if let Some(io_v) = obj.get("io") {
            pasos.push(PasoFlujo::Io {
                texto: texto(io_v),
                en_blanco,
                resaltar,
            });
        } else if let Some(step_v) = obj.get("step") {
            pasos.push(PasoFlujo::Proceso {
                texto: texto(step_v),
                en_blanco,
                resaltar,
            });
        } else {
            return Err(ErrorDiagrama::new(format!(
                "{lugar}: se espera un texto o una clave if, while, for, doWhile, break, continue, return, try, io o step"
            )));
        }
    }
    Ok(pasos)
}

/// Un identificador válido para variables de `for`.
fn es_identificador(s: &str) -> bool {
    let mut chars = s.chars();
    let Some(primero) = chars.next() else {
        return false;
    };
    (primero.is_alphabetic() || primero == '_')
        && chars.all(|ch| ch.is_alphanumeric() || ch == '_')
}

/// Descompone `VARS (in|en) ITERABLE`, cortando en la primera aparición de ` in ` o ` en `.
fn descomponer_for_texto(s: &str) -> Option<(Vec<String>, String)> {
    let mut i = 0;
    while i < s.len() {
        let ch = s[i..].chars().next()?;
        if !ch.is_whitespace() {
            i += ch.len_utf8();
            continue;
        }
        let ws_inicio = i;
        while i < s.len() {
            let c = s[i..].chars().next()?;
            if !c.is_whitespace() {
                break;
            }
            i += c.len_utf8();
        }
        let pal_inicio = i;
        while i < s.len() {
            let c = s[i..].chars().next()?;
            if c.is_whitespace() {
                break;
            }
            i += c.len_utf8();
        }
        let pal_fin = i;
        if pal_fin < s.len() {
            let palabra = &s[pal_inicio..pal_fin];
            if palabra == "in" || palabra == "en" {
                let vars_str = s[..ws_inicio].trim();
                let iterable = s[pal_fin..].trim();
                if iterable.is_empty() || vars_str.is_empty() {
                    return None;
                }
                let vars: Vec<String> = vars_str
                    .split(',')
                    .map(|v| v.trim().to_string())
                    .collect();
                if vars.iter().all(|v| es_identificador(v)) {
                    return Some((vars, iterable.to_string()));
                }
                return None;
            }
        }
    }
    None
}

fn parsear_for(val: &Value, lugar: &str) -> Result<(Vec<String>, String, String), ErrorDiagrama> {
    if let Some(obj) = val.as_object() {
        let iterable = match obj.get("in").or_else(|| obj.get("en")) {
            None | Some(Value::Null) => {
                return Err(ErrorDiagrama::new(format!(
                    "{lugar}: falta 'in', el iterable que se recorre"
                )));
            }
            Some(v) => {
                let s = texto(v).trim().to_string();
                if s.is_empty() {
                    return Err(ErrorDiagrama::new(format!(
                        "{lugar}: falta 'in', el iterable que se recorre"
                    )));
                }
                s
            }
        };
        let vars = match obj.get("var") {
            None | Some(Value::Null) => {
                return Err(ErrorDiagrama::new(format!(
                    "{lugar}: falta 'var' en 'for'"
                )));
            }
            Some(Value::Array(lista)) => {
                if lista.is_empty() {
                    return Err(ErrorDiagrama::new(format!(
                        "{lugar}: 'var' no puede estar vacío"
                    )));
                }
                let mut out = Vec::with_capacity(lista.len());
                for item in lista {
                    let v = texto(item).trim().to_string();
                    if !es_identificador(&v) {
                        return Err(ErrorDiagrama::new(format!(
                            "{lugar}: 'var' inválido: '{v}'"
                        )));
                    }
                    out.push(v);
                }
                out
            }
            Some(v) => {
                let s = texto(v).trim().to_string();
                if !es_identificador(&s) {
                    return Err(ErrorDiagrama::new(format!(
                        "{lugar}: 'var' inválido: '{s}'"
                    )));
                }
                vec![s]
            }
        };
        let orig = format!("{} in {iterable}", vars.join(", "));
        Ok((vars, iterable, orig))
    } else {
        let s = texto(val);
        if let Some((vars, iterable)) = descomponer_for_texto(&s) {
            Ok((vars, iterable, s))
        } else {
            Ok((Vec::new(), String::new(), s))
        }
    }
}

pub(super) fn ancho_caja_flujo(p: &PasoFlujo, tip: &dibu_core::Tipografia) -> f64 {
    (tip.ancho_texto(p.texto(), 10.5) + 26.0).max(110.0)
}

pub(super) fn ancho_salto_flujo(p: &PasoFlujo, tip: &dibu_core::Tipografia) -> f64 {
    (tip.ancho_texto(p.texto(), 10.5) + 30.0).max(90.0)
}

/// Las medidas de un `try`: su región, la de `finally`, las columnas de los `except` (a la
/// derecha) y el carril de la propagación.
pub(super) struct GeometriaTry {
    pub(super) cuerpo: MedidaFlujo,
    pub(super) sino: MedidaFlujo,
    pub(super) limpieza: MedidaFlujo,
    pub(super) region_izq: f64,
    pub(super) region_der: f64,
    pub(super) final_izq: f64,
    pub(super) final_der: f64,
    pub(super) alto_try: f64,
    pub(super) alto_medio: f64,
    pub(super) alto_final: f64,
    /// El centro de cada `except`, desde el eje, y el ancho de su rótulo.
    pub(super) columnas: Vec<(f64, f64)>,
    pub(super) carril: f64,
    pub(super) ancho_aviso: f64,
    pub(super) izq: f64,
    pub(super) der: f64,
    pub(super) alto: f64,
}

pub(super) const ALTO_ROTULO_TRY: f64 = 24.0;

pub(super) fn geometria_try(p: &PasoFlujo, tip: &dibu_core::Tipografia) -> GeometriaTry {
    let PasoFlujo::Intentar {
        cuerpo,
        manejadores,
        sino,
        limpieza,
        propaga,
        ..
    } = p
    else {
        unreachable!("geometria_try sólo recibe un try")
    };
    let cuerpo = medir_lista_flujo(cuerpo, tip);
    let m_sino = medir_lista_flujo(sino, tip);
    let m_limpieza = medir_lista_flujo(limpieza, tip);
    let region_izq = cuerpo.izq.max(50.0) + 14.0;
    let region_der = cuerpo.der.max(50.0) + 14.0;
    let (final_izq, final_der) = if limpieza.is_empty() {
        (0.0, 0.0)
    } else {
        (
            m_limpieza.izq.max(50.0) + 14.0,
            m_limpieza.der.max(50.0) + 14.0,
        )
    };
    let alto_try = 22.0 + cuerpo.alto + 12.0;
    let alto_final = if limpieza.is_empty() {
        0.0
    } else {
        22.0 + m_limpieza.alto + 12.0
    };
    let mut alto_medio = m_sino.alto;
    let mut columnas = Vec::new();
    let mut x = region_der.max(m_sino.der).max(final_der) + 46.0;
    for (k, (rotulo, pasos)) in manejadores.iter().enumerate() {
        let m = medir_lista_flujo(pasos, tip);
        let w_rotulo = tip.ancho_texto(rotulo, 10.0) + 20.0;
        let medio = m.izq.max(m.der).max(w_rotulo / 2.0);
        if k > 0 {
            x += 30.0;
        }
        x += medio;
        columnas.push((x, w_rotulo));
        x += medio;
        let alto = ALTO_ROTULO_TRY
            + if pasos.is_empty() {
                0.0
            } else {
                SEP_FLUJO + m.alto
            };
        alto_medio = alto_medio.max(alto);
    }
    let ancho_aviso = tip.ancho_texto("se propaga", 10.0) + 22.0;
    let carril = x + 24.0;
    let der = if *propaga {
        if limpieza.is_empty() {
            carril + ancho_aviso / 2.0 + 6.0
        } else {
            carril + 12.0 + ancho_aviso + 6.0
        }
    } else {
        x + 6.0
    };
    let medio = if alto_medio > 0.0 {
        SEP_FLUJO + alto_medio
    } else {
        0.0
    };
    let alto = alto_try + medio + SEP_FLUJO + alto_final;
    GeometriaTry {
        cuerpo,
        sino: m_sino,
        limpieza: m_limpieza,
        region_izq,
        region_der,
        final_izq,
        final_der,
        alto_try,
        alto_medio,
        alto_final,
        columnas,
        carril,
        ancho_aviso,
        izq: region_izq.max(m_sino.izq).max(final_izq),
        der,
        alto,
    }
}

/// Un camino con estilo propio (con guiones para las excepciones) y un `data-arista` que
/// nombra el destino, para las pruebas.
pub(super) fn camino_flujo_dato(c: &mut Lienzo, puntos: &[Punto], guiones: bool, arista: &str) {
    camino_flujo_dato_res(c, puntos, guiones, arista, false);
}

/// Un camino con flecha y `data-arista`; resaltado, con el color de acento y la clase `resaltado`.
pub(super) fn camino_flujo_dato_res(
    c: &mut Lienzo,
    puntos: &[Punto],
    guiones: bool,
    arista: &str,
    resaltar: bool,
) {
    let trazo: String = puntos
        .iter()
        .map(|&(x, y)| format!("{x:.1} {y:.1}"))
        .collect::<Vec<_>>()
        .join(" L ");
    let dash = if guiones {
        r#" stroke-dasharray="5 3""#
    } else {
        ""
    };
    let (color, grosor, clase) = trazo_flujo(c, resaltar);
    c.add(format!(
        r#"<path d="M {trazo}" fill="none" stroke="{color}" stroke-width="{grosor}"{dash} marker-end="url(#flecha-main-{})" data-arista="{}"{clase}/>"#,
        c.sufijo,
        dibu_core::esc(arista)
    ));
}

/// Color, grosor y clase de un trazo: el normal o el resaltado.
fn trazo_flujo(c: &Lienzo, resaltar: bool) -> (String, &'static str, &'static str) {
    if resaltar {
        (
            c.pal.accent_primary.to_string(),
            "2.6",
            r#" class="resaltado""#,
        )
    } else {
        (c.pal.stroke_main.to_string(), "1.5", "")
    }
}

/// A dónde salta un `break` o un `continue` del lazo que se está dibujando, y los carriles a
/// su derecha.
pub(super) struct DestinoLazo {
    /// La condición: el punto donde entra un `continue`, desde la derecha (o desde la izquierda,
    /// con `side: left`).
    pub(super) continuar: Punto,
    /// La salida: el punto donde entra un `break`, desde la derecha.
    pub(super) salir: Punto,
    /// La salida por la izquierda: el punto donde entra un `break` con `side: left`.
    pub(super) salir_izq: Punto,
    pub(super) carril: f64,
    pub(super) usados: usize,
    /// Carril a la izquierda del lazo, y cuántos se usaron.
    pub(super) carril_izq: f64,
    pub(super) usados_izq: usize,
}

/// Un `return` a la espera de su carril hacia el fin de la función.
#[derive(Clone, Copy)]
pub(super) struct RetornoFlujo {
    /// La x del centro de su caja, y la mitad de su ancho.
    pub(super) centro: f64,
    pub(super) mitad: f64,
    pub(super) y: f64,
    /// Si sale por la izquierda del diagrama (automático o por `side`).
    pub(super) izquierda: bool,
    pub(super) resaltar: bool,
}

#[derive(Default)]
pub(super) struct CtxFlujo {
    pub(super) lazos: Vec<DestinoLazo>,
    /// Los `return`, de arriba abajo, para unirlos al final de la función.
    pub(super) retornos: Vec<RetornoFlujo>,
    /// La x del eje del diagrama: un `return` que queda a su izquierda sale por la izquierda.
    pub(super) eje: f64,
}

/// Colores de un nodo: el normal (`relleno`) o el de un camino resaltado. Devuelve
/// `(relleno, trazo, grosor, atributo extra)`.
pub(super) fn estilo_nodo(
    c: &Lienzo,
    resaltar: bool,
    relleno: &str,
) -> (String, String, &'static str, &'static str) {
    if resaltar {
        (
            c.pal.fill_highlight.to_string(),
            c.pal.accent_primary.to_string(),
            "2.6",
            r#" class="resaltado""#,
        )
    } else {
        (
            c.pal.color(relleno).to_string(),
            c.pal.stroke_main.to_string(),
            "1.6",
            "",
        )
    }
}

/// Un rectángulo redondeado (`c.r`), o uno resaltado.
#[allow(clippy::too_many_arguments)]
pub(super) fn caja_flujo(
    c: &mut Lienzo,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    relleno: &str,
    trazo: f64,
    rx: f64,
    resaltar: bool,
) {
    if !resaltar {
        c.r(x, y, w, h, relleno, trazo, rx);
        return;
    }
    let (fill, stroke, grosor, clase) = estilo_nodo(c, true, relleno);
    c.add(format!(
        r#"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="{}" fill="{fill}" stroke="{stroke}" stroke-width="{grosor}"{clase}/>"#,
        dibu_core::fmt_num_clean(rx)
    ));
}

/// Una línea vertical, con o sin flecha, resaltada o no. Sin resaltar, es la de siempre.
pub(super) fn linea_flujo(
    c: &mut Lienzo,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
    resaltar: bool,
    con_flecha: bool,
) {
    if resaltar {
        camino_flujo_res(c, &[(x1, y1), (x2, y2)], con_flecha, true);
    } else {
        let flecha = if con_flecha { Some("main") } else { None };
        c.linea(x1, y1, x2, y2, "strokeMain", 1.5, flecha, "");
    }
}

/// Un conector vertical con flecha: el de siempre, o el resaltado.
pub(super) fn conector_flujo(c: &mut Lienzo, x: f64, y1: f64, y2: f64, resaltar: bool) {
    if resaltar {
        camino_flujo_res(c, &[(x, y1), (x, y2)], true, true);
    } else {
        c.linea(x, y1, x, y2, "strokeMain", 1.5, Some("main"), "");
    }
}

pub(super) fn ancho_rombo_flujo(p: &PasoFlujo, tip: &dibu_core::Tipografia) -> f64 {
    (tip.ancho_texto(p.texto(), 10.5) * 1.7 + 30.0).max(130.0)
}

fn rotulo_para_clasico(
    variables: &[String],
    iterable: &str,
    en_blanco_var: bool,
    en_blanco_in: bool,
) -> String {
    let vars = if en_blanco_var {
        "_____".to_string()
    } else {
        variables.join(", ")
    };
    let iter = if en_blanco_in { "_____" } else { iterable };
    format!("{ETIQ_PARA_CADA} {vars} en {iter}")
}

pub(super) fn ancho_hexagono_flujo(rotulo: &str, tip: &dibu_core::Tipografia) -> f64 {
    (tip.ancho_texto(rotulo, 10.5) + 52.0).max(130.0)
}

pub(super) fn medir_lista_flujo(pasos: &[PasoFlujo], tip: &dibu_core::Tipografia) -> MedidaFlujo {
    if pasos.is_empty() {
        return MedidaFlujo {
            izq: 0.0,
            der: 0.0,
            alto: 0.0,
        };
    }
    let mut izq = 0.0_f64;
    let mut der = 0.0_f64;
    let mut suma_alto = 0.0_f64;
    for p in pasos {
        let m = medir_paso_flujo(p, tip);
        izq = izq.max(m.izq);
        der = der.max(m.der);
        suma_alto += m.alto;
    }
    MedidaFlujo {
        izq,
        der,
        alto: suma_alto + SEP_FLUJO * (pasos.len() - 1) as f64,
    }
}

pub(super) fn desvios_flujo(p: &PasoFlujo, tip: &dibu_core::Tipografia) -> (f64, f64) {
    let medio = ancho_rombo_flujo(p, tip) / 2.0;
    match p {
        PasoFlujo::Si { a, b, .. } => {
            let ma = medir_lista_flujo(a, tip);
            let mb = medir_lista_flujo(b, tip);
            (
                (medio + 12.0).max(ma.der + 16.0),
                (medio + 12.0).max(mb.izq + 16.0),
            )
        }
        _ => (medio + 12.0, medio + 12.0),
    }
}

pub(super) fn medir_paso_flujo(p: &PasoFlujo, tip: &dibu_core::Tipografia) -> MedidaFlujo {
    match p {
        PasoFlujo::Proceso { .. } => {
            let w = ancho_caja_flujo(p, tip);
            MedidaFlujo {
                izq: w / 2.0,
                der: w / 2.0,
                alto: 34.0,
            }
        }
        PasoFlujo::Io { .. } => {
            let w = ancho_caja_flujo(p, tip) + 24.0;
            MedidaFlujo {
                izq: w / 2.0,
                der: w / 2.0,
                alto: 34.0,
            }
        }
        PasoFlujo::Mientras { a, .. } => {
            let medio = ancho_rombo_flujo(p, tip) / 2.0;
            let m = medir_lista_flujo(a, tip);
            MedidaFlujo {
                izq: medio.max(m.izq) + 22.0 + ancho_carriles(saltos_por_lado(a).1),
                der: medio.max(m.der) + 34.0 + ancho_carriles(saltos_por_lado(a).0),
                alto: ALTO_ROMBO + SEP_FLUJO + m.alto + 34.0,
            }
        }
        PasoFlujo::Para {
            variables,
            iterable,
            en_blanco_var,
            en_blanco_in,
            a,
            ..
        } => {
            let descompuesto = !variables.is_empty();
            let medio = if descompuesto {
                let rotulo =
                    rotulo_para_clasico(variables, iterable, *en_blanco_var, *en_blanco_in);
                ancho_hexagono_flujo(&rotulo, tip) / 2.0
            } else {
                ancho_rombo_flujo(p, tip) / 2.0
            };
            let der_extra = if descompuesto { 52.0 } else { 34.0 };
            let m = medir_lista_flujo(a, tip);
            MedidaFlujo {
                izq: medio.max(m.izq) + 22.0 + ancho_carriles(saltos_por_lado(a).1),
                der: medio.max(m.der) + der_extra + ancho_carriles(saltos_por_lado(a).0),
                alto: ALTO_ROMBO + SEP_FLUJO + m.alto + 34.0,
            }
        }
        PasoFlujo::Repetir { a, .. } => {
            let medio = ancho_rombo_flujo(p, tip) / 2.0;
            let m = medir_lista_flujo(a, tip);
            MedidaFlujo {
                izq: medio.max(m.izq) + 22.0 + ancho_carriles(saltos_por_lado(a).1),
                der: medio.max(m.der) + ancho_carriles(saltos_por_lado(a).0),
                alto: m.alto + SEP_FLUJO + ALTO_ROMBO,
            }
        }
        PasoFlujo::Salto { .. } => {
            let w = ancho_salto_flujo(p, tip);
            MedidaFlujo {
                izq: w / 2.0,
                der: w / 2.0,
                alto: 30.0,
            }
        }
        PasoFlujo::Intentar { .. } => {
            let g = geometria_try(p, tip);
            MedidaFlujo {
                izq: g.izq,
                der: g.der,
                alto: g.alto,
            }
        }
        PasoFlujo::Si { a, b, .. } => {
            let ma = medir_lista_flujo(a, tip);
            let mb = medir_lista_flujo(b, tip);
            let (dx_a, dx_b) = desvios_flujo(p, tip);
            MedidaFlujo {
                izq: dx_a + ma.izq,
                der: dx_b + mb.der,
                alto: ALTO_ROMBO + SEP_FLUJO + ma.alto.max(mb.alto) + SEP_FLUJO,
            }
        }
    }
}

pub(super) fn texto_flujo(c: &mut Lienzo, p: &PasoFlujo, x: f64, y: f64, sin_valores: bool) {
    if !p.texto().is_empty() && !(p.en_blanco() || sin_valores) {
        c.t(x, y + 4.0, p.texto(), 10.5, 600, "textMain", "middle", MONO);
    } else {
        c.vacio(x - 32.0, x + 32.0, y + 6.0);
    }
}

pub(super) fn camino_flujo_res(c: &mut Lienzo, puntos: &[Punto], flecha: bool, resaltar: bool) {
    if puntos.is_empty() {
        return;
    }
    let trazo: String = puntos
        .iter()
        .map(|&(x, y)| format!("{x:.1} {y:.1}"))
        .collect::<Vec<_>>()
        .join(" L ");
    let marca = if flecha {
        format!(r#" marker-end="url(#flecha-main-{})""#, c.sufijo)
    } else {
        String::new()
    };
    let (color, grosor, clase) = trazo_flujo(c, resaltar);
    c.add(format!(
        r#"<path d="M {trazo}" fill="none" stroke="{color}" stroke-width="{grosor}"{marca}{clase}/>"#,
    ));
}

pub(super) fn rombo_flujo(c: &mut Lienzo, p: &PasoFlujo, x: f64, y: f64, sin_valores: bool) {
    let medio = ancho_rombo_flujo(p, &c.typography) / 2.0;
    let alto = ALTO_ROMBO;
    let (relleno, trazo, grosor, clase) = estilo_nodo(c, p.resaltado(), "fillHeader");
    c.add(format!(
        r#"<polygon points="{:.1},{:.1} {:.1},{:.1} {:.1},{:.1} {:.1},{:.1}" fill="{relleno}" stroke="{trazo}" stroke-width="{grosor}"{clase}/>"#,
        x,
        y,
        x + medio,
        y + alto / 2.0,
        x,
        y + alto,
        x - medio,
        y + alto / 2.0,
    ));
    texto_flujo(c, p, x, y + alto / 2.0, sin_valores);
}

pub(super) fn hexagono_flujo(
    c: &mut Lienzo,
    rotulo: &str,
    en_blanco: bool,
    resaltar: bool,
    x: f64,
    y: f64,
    sin_valores: bool,
) {
    let medio = ancho_hexagono_flujo(rotulo, &c.typography) / 2.0;
    let alto = ALTO_ROMBO;
    let punta = 16.0;
    let (relleno, trazo, grosor, clase) = estilo_nodo(c, resaltar, "fillHeader");
    c.add(format!(
        r#"<polygon points="{:.1},{:.1} {:.1},{:.1} {:.1},{:.1} {:.1},{:.1} {:.1},{:.1} {:.1},{:.1}" fill="{relleno}" stroke="{trazo}" stroke-width="{grosor}"{clase}/>"#,
        x - medio + punta,
        y,
        x + medio - punta,
        y,
        x + medio,
        y + alto / 2.0,
        x + medio - punta,
        y + alto,
        x - medio + punta,
        y + alto,
        x - medio,
        y + alto / 2.0,
    ));
    if !rotulo.is_empty() && !(en_blanco || sin_valores) {
        c.t(
            x,
            y + alto / 2.0 + 4.0,
            rotulo,
            10.5,
            600,
            "textMain",
            "middle",
            MONO,
        );
    } else {
        c.vacio(x - 32.0, x + 32.0, y + alto / 2.0 + 6.0);
    }
}

pub(super) fn dibujar_lista_flujo(
    c: &mut Lienzo,
    pasos: &[PasoFlujo],
    x: f64,
    mut y: f64,
    sin_valores: bool,
    ctx: &mut CtxFlujo,
) -> f64 {
    for (i, p) in pasos.iter().enumerate() {
        // Después de un salto no hay arista: lo que sigue sólo se alcanza por otro camino.
        if i > 0 && pasos[i - 1].es_salto() {
            y += SEP_FLUJO;
        } else if i > 0 {
            let hl = pasos[i - 1].resaltado() && p.resaltado();
            conector_flujo(c, x, y, y + SEP_FLUJO - 3.0, hl);
            y += SEP_FLUJO;
        }
        y = dibujar_paso_flujo(c, p, x, y, sin_valores, ctx);
    }
    y
}

pub(super) fn dibujar_paso_flujo(
    c: &mut Lienzo,
    p: &PasoFlujo,
    x: f64,
    y: f64,
    sin_valores: bool,
    ctx: &mut CtxFlujo,
) -> f64 {
    match p {
        PasoFlujo::Proceso { .. } => {
            let w = ancho_caja_flujo(p, &c.typography);
            caja_flujo(
                c,
                x - w / 2.0,
                y,
                w,
                34.0,
                "fillCell",
                1.6,
                0.0,
                p.resaltado(),
            );
            texto_flujo(c, p, x, y + 17.0, sin_valores);
            y + 34.0
        }
        PasoFlujo::Io { .. } => {
            let w = ancho_caja_flujo(p, &c.typography) + 24.0;
            let inc = 12.0;
            let (relleno, trazo, grosor, clase) = estilo_nodo(c, p.resaltado(), "fillCell");
            c.add(format!(
                r#"<polygon points="{:.1},{:.1} {:.1},{:.1} {:.1},{:.1} {:.1},{:.1}" fill="{relleno}" stroke="{trazo}" stroke-width="{grosor}"{clase}/>"#,
                x - w / 2.0 + inc,
                y,
                x + w / 2.0,
                y,
                x + w / 2.0 - inc,
                y + 34.0,
                x - w / 2.0,
                y + 34.0,
            ));
            texto_flujo(c, p, x, y + 17.0, sin_valores);
            y + 34.0
        }
        PasoFlujo::Mientras { a, .. } | PasoFlujo::Para { a, .. } => {
            let (descompuesto, rotulo_hex, todo_en_blanco) = match p {
                PasoFlujo::Para {
                    variables,
                    iterable,
                    en_blanco,
                    en_blanco_var,
                    en_blanco_in,
                    ..
                } if !variables.is_empty() => (
                    true,
                    Some(rotulo_para_clasico(
                        variables,
                        iterable,
                        *en_blanco_var,
                        *en_blanco_in,
                    )),
                    *en_blanco || (*en_blanco_var && *en_blanco_in),
                ),
                _ => (false, None, p.en_blanco()),
            };
            let medio = match &rotulo_hex {
                Some(r) => ancho_hexagono_flujo(r, &c.typography) / 2.0,
                None => ancho_rombo_flujo(p, &c.typography) / 2.0,
            };
            let medio_y = y + ALTO_ROMBO / 2.0;
            let cuerpo_y = y + ALTO_ROMBO + SEP_FLUJO;
            let mut m = medir_paso_flujo(p, &c.typography);
            let (n_der, n_izq) = saltos_por_lado(a);
            m.der -= ancho_carriles(n_der);
            m.izq -= ancho_carriles(n_izq);
            ctx.lazos.push(DestinoLazo {
                continuar: (x, y - 11.0),
                salir: (x + m.der - 6.0, y + m.alto - 10.0),
                salir_izq: (x, y + m.alto - 10.0),
                carril: x + m.der + 8.0,
                usados: 0,
                carril_izq: x - m.izq - 8.0,
                usados_izq: 0,
            });
            if let Some(ref rotulo) = rotulo_hex {
                hexagono_flujo(c, rotulo, todo_en_blanco, p.resaltado(), x, y, sin_valores);
            } else {
                rombo_flujo(c, p, x, y, sin_valores);
            }
            let (etiq_abajo, etiq_der) = if descompuesto {
                (ETIQ_SIGUIENTE, ETIQ_TERMINO)
            } else {
                (ETIQ_SI, ETIQ_NO)
            };
            let hl = p.resaltado();
            conector_flujo(
                c,
                x,
                y + ALTO_ROMBO,
                cuerpo_y - 3.0,
                hl && a.first().is_some_and(PasoFlujo::resaltado),
            );
            c.t(
                x + 6.0,
                y + ALTO_ROMBO + 15.0,
                etiq_abajo,
                9.5,
                700,
                "textMain",
                "start",
                SANS,
            );
            let fin = dibujar_lista_flujo(c, a, x, cuerpo_y, sin_valores, ctx);
            ctx.lazos.pop();
            let vuelta = fin + 12.0;
            let salida = fin + 34.0;
            if !termina_en_salto(a) {
                camino_flujo_res(
                    c,
                    &[
                        (x, fin),
                        (x, vuelta),
                        (x - m.izq + 4.0, vuelta),
                        (x - m.izq + 4.0, y - 11.0),
                        (x - 3.0, y - 11.0),
                    ],
                    true,
                    hl && a.last().is_some_and(PasoFlujo::resaltado),
                );
            }
            c.t(
                x + medio + 4.0,
                medio_y - 6.0,
                etiq_der,
                9.5,
                700,
                "textMain",
                "start",
                SANS,
            );
            camino_flujo_res(
                c,
                &[
                    (x + medio, medio_y),
                    (x + m.der - 6.0, medio_y),
                    (x + m.der - 6.0, salida),
                    (x, salida),
                ],
                false,
                hl,
            );
            salida
        }
        PasoFlujo::Repetir { a, .. } => {
            // El cuerpo va primero: se entra a él sin pasar por la condición.
            let medio = ancho_rombo_flujo(p, &c.typography) / 2.0;
            let mut m = medir_paso_flujo(p, &c.typography);
            let (n_der, n_izq) = saltos_por_lado(a);
            m.der -= ancho_carriles(n_der);
            m.izq -= ancho_carriles(n_izq);
            let rombo_previsto = y + medir_lista_flujo(a, &c.typography).alto + SEP_FLUJO;
            ctx.lazos.push(DestinoLazo {
                continuar: (x, rombo_previsto - 11.0),
                salir: (x, rombo_previsto + ALTO_ROMBO + 8.0),
                salir_izq: (x, rombo_previsto + ALTO_ROMBO + 8.0),
                carril: x + m.der + 8.0,
                usados: 0,
                carril_izq: x - m.izq - 8.0,
                usados_izq: 0,
            });
            let fin = dibujar_lista_flujo(c, a, x, y, sin_valores, ctx);
            ctx.lazos.pop();
            let rombo_y = fin + SEP_FLUJO;
            let medio_y = rombo_y + ALTO_ROMBO / 2.0;
            let hl = p.resaltado();
            if !termina_en_salto(a) {
                conector_flujo(
                    c,
                    x,
                    fin,
                    rombo_y - 3.0,
                    hl && a.last().is_some_and(PasoFlujo::resaltado),
                );
            }
            rombo_flujo(c, p, x, rombo_y, sin_valores);
            // Verdadero: vuelve a la entrada del cuerpo, por la izquierda.
            c.t(
                x - medio - 4.0,
                medio_y - 6.0,
                ETIQ_SI,
                9.5,
                700,
                "textMain",
                "end",
                SANS,
            );
            camino_flujo_res(
                c,
                &[
                    (x - medio, medio_y),
                    (x - m.izq + 4.0, medio_y),
                    (x - m.izq + 4.0, y - 11.0),
                    (x - 3.0, y - 11.0),
                ],
                true,
                hl && a.first().is_some_and(PasoFlujo::resaltado),
            );
            // Falso: sale por abajo, hacia el paso siguiente.
            c.t(
                x + 6.0,
                rombo_y + ALTO_ROMBO + 15.0,
                ETIQ_NO,
                9.5,
                700,
                "textMain",
                "start",
                SANS,
            );
            rombo_y + ALTO_ROMBO
        }
        PasoFlujo::Salto {
            tipo,
            resaltar,
            lado,
            ..
        } => {
            let w = ancho_salto_flujo(p, &c.typography);
            caja_flujo(
                c,
                x - w / 2.0,
                y,
                w,
                30.0,
                "fillHeader",
                2.0,
                10.0,
                *resaltar,
            );
            texto_flujo(c, p, x, y + 15.0, sin_valores);
            match tipo {
                TipoSalto::Return => {
                    // Por omisión, un return a la izquierda del eje sale por la izquierda: así su
                    // carril no corta las ramas de la derecha. `side` lo fuerza.
                    let izquierda = match lado {
                        Some(Lado::Izquierda) => true,
                        Some(Lado::Derecha) => false,
                        None => x < ctx.eje,
                    };
                    ctx.retornos.push(RetornoFlujo {
                        centro: x,
                        mitad: w / 2.0,
                        y: y + 15.0,
                        izquierda,
                        resaltar: *resaltar,
                    });
                }
                TipoSalto::Break | TipoSalto::Continue => {
                    let lazo = ctx
                        .lazos
                        .last_mut()
                        .expect("validado al leer: break/continue dentro de un lazo");
                    let izquierda = *lado == Some(Lado::Izquierda);
                    // Por la derecha, el carril sale del lazo hacia afuera; por la izquierda, lo
                    // mismo, pero del otro lado. Cada uno entra a su destino por su lado.
                    let (carril, desde, paso) = if izquierda {
                        let carril = lazo.carril_izq - lazo.usados_izq as f64 * PASO_CARRIL;
                        lazo.usados_izq += 1;
                        (carril, (x - w / 2.0, y + 15.0), -3.0)
                    } else {
                        let carril = lazo.carril + lazo.usados as f64 * PASO_CARRIL;
                        lazo.usados += 1;
                        (carril, (x + w / 2.0, y + 15.0), 3.0)
                    };
                    let (destino, nombre) = if *tipo == TipoSalto::Break {
                        let destino = if izquierda {
                            lazo.salir_izq
                        } else {
                            lazo.salir
                        };
                        (destino, "salto:break")
                    } else {
                        (lazo.continuar, "salto:continue")
                    };
                    camino_flujo_dato_res(
                        c,
                        &[
                            desde,
                            (carril, desde.1),
                            (carril, destino.1),
                            (destino.0 + paso, destino.1),
                        ],
                        false,
                        nombre,
                        *resaltar,
                    );
                }
            }
            y + 30.0
        }
        PasoFlujo::Intentar {
            cuerpo,
            manejadores,
            sino,
            limpieza,
            propaga,
            resaltar: _,
        } => dibujar_try(
            c,
            p,
            (cuerpo, manejadores, sino, limpieza, *propaga),
            x,
            y,
            sin_valores,
            ctx,
        ),
        PasoFlujo::Si { a, b, .. } => {
            let medio = ancho_rombo_flujo(p, &c.typography) / 2.0;
            let medio_y = y + ALTO_ROMBO / 2.0;
            let cuerpo_y = y + ALTO_ROMBO + SEP_FLUJO;
            let (dx_a, dx_b) = desvios_flujo(p, &c.typography);
            rombo_flujo(c, p, x, y, sin_valores);
            let fin_a = if a.is_empty() {
                medio_y
            } else {
                dibujar_lista_flujo(c, a, x - dx_a, cuerpo_y, sin_valores, ctx)
            };
            let fin_b = if b.is_empty() {
                medio_y
            } else {
                dibujar_lista_flujo(c, b, x + dx_b, cuerpo_y, sin_valores, ctx)
            };
            let union = fin_a.max(fin_b).max(cuerpo_y) + SEP_FLUJO;
            c.t(
                x - medio - 4.0,
                medio_y - 6.0,
                ETIQ_SI,
                9.5,
                700,
                "textMain",
                "end",
                SANS,
            );
            c.t(
                x + medio + 4.0,
                medio_y - 6.0,
                ETIQ_NO,
                9.5,
                700,
                "textMain",
                "start",
                SANS,
            );

            let hl = p.resaltado();
            let hl_a = hl && a.first().is_some_and(PasoFlujo::resaltado);
            let hl_b = hl && b.first().is_some_and(PasoFlujo::resaltado);
            let hl_a_fin = hl && a.last().is_some_and(PasoFlujo::resaltado);
            let hl_b_fin = hl && b.last().is_some_and(PasoFlujo::resaltado);
            if a.is_empty() {
                camino_flujo_res(
                    c,
                    &[
                        (x - medio, medio_y),
                        (x - dx_a, medio_y),
                        (x - dx_a, union),
                        (x - 3.0, union),
                    ],
                    true,
                    // Una rama vacía no es un paso: no se sabe si es la que se recorre.
                    false,
                );
            } else {
                camino_flujo_res(
                    c,
                    &[
                        (x - medio, medio_y),
                        (x - dx_a, medio_y),
                        (x - dx_a, cuerpo_y - 2.0),
                    ],
                    true,
                    hl_a,
                );
                if !termina_en_salto(a) {
                    camino_flujo_res(
                        c,
                        &[(x - dx_a, fin_a), (x - dx_a, union), (x - 3.0, union)],
                        true,
                        hl_a_fin,
                    );
                }
            }

            if b.is_empty() {
                camino_flujo_res(
                    c,
                    &[
                        (x + medio, medio_y),
                        (x + dx_b, medio_y),
                        (x + dx_b, union),
                        (x + 3.0, union),
                    ],
                    true,
                    false,
                );
            } else {
                camino_flujo_res(
                    c,
                    &[
                        (x + medio, medio_y),
                        (x + dx_b, medio_y),
                        (x + dx_b, cuerpo_y - 2.0),
                    ],
                    true,
                    hl_b,
                );
                if !termina_en_salto(b) {
                    camino_flujo_res(
                        c,
                        &[(x + dx_b, fin_b), (x + dx_b, union), (x + 3.0, union)],
                        true,
                        hl_b_fin,
                    );
                }
            }

            union
        }
    }
}

pub(super) type PartesTry<'a> = (
    &'a [PasoFlujo],
    &'a [(String, Vec<PasoFlujo>)],
    &'a [PasoFlujo],
    &'a [PasoFlujo],
    bool,
);

/// Una región con rótulo (`try`, `finally`) alrededor de sus pasos.
pub(super) fn region_try(
    c: &mut Lienzo,
    x1: f64,
    y: f64,
    w: f64,
    h: f64,
    rotulo: &str,
    resaltar: bool,
) {
    let (trazo, grosor, clase) = if resaltar {
        (
            c.pal.accent_primary.to_string(),
            "2.6",
            r#" class="resaltado""#,
        )
    } else {
        (c.pal.stroke_sub.to_string(), "1.3", "")
    };
    c.add(format!(
        r#"<rect x="{x1:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="6" fill="none" stroke="{trazo}" stroke-width="{grosor}"{clase}/>"#,
    ));
    c.t(
        x1 + 8.0,
        y + 14.0,
        rotulo,
        9.5,
        700,
        "textSub",
        "start",
        MONO,
    );
}

#[allow(clippy::too_many_arguments)]
pub(super) fn dibujar_try(
    c: &mut Lienzo,
    p: &PasoFlujo,
    (cuerpo, manejadores, sino, limpieza, propaga): PartesTry<'_>,
    x: f64,
    y: f64,
    sin_valores: bool,
    ctx: &mut CtxFlujo,
) -> f64 {
    let g = geometria_try(p, &c.typography);
    // Un try se resalta como el resto: su marco, y los conectores entre sus partes marcadas.
    let hl = p.resaltado();
    let hl_entrada = hl && cuerpo.first().is_some_and(PasoFlujo::resaltado);
    // try: la región y su cuerpo.
    region_try(
        c,
        x - g.region_izq,
        y,
        g.region_izq + g.region_der,
        g.alto_try,
        "try",
        hl,
    );
    linea_flujo(c, x, y, x, y + 19.0, hl_entrada, true);
    let fin_try = dibujar_lista_flujo(c, cuerpo, x, y + 22.0, sin_valores, ctx);
    let y_medio = y + g.alto_try + SEP_FLUJO;
    let y_union = if g.alto_medio > 0.0 {
        y_medio + g.alto_medio + SEP_FLUJO
    } else {
        y + g.alto_try + SEP_FLUJO
    };
    let hay_final = !limpieza.is_empty();
    // Donde se juntan los caminos: arriba del finally, o la salida del try.
    let y_junta = if hay_final { y_union - 11.0 } else { y_union };

    // Sin excepción: por el else (si hay) hacia el finally o la salida.
    if !manejadores.is_empty() {
        c.t(
            x + 6.0,
            y + g.alto_try + 13.0,
            "sin excepción",
            9.0,
            700,
            "textSub",
            "start",
            SANS,
        );
    }
    if sino.is_empty() {
        if hay_final {
            camino_flujo_dato_res(
                c,
                &[(x, fin_try), (x, y_union - 3.0)],
                false,
                "exito:finally",
                hl,
            );
        } else {
            linea_flujo(c, x, fin_try, x, y_union, hl, false);
        }
    } else {
        camino_flujo_dato_res(
            c,
            &[(x, fin_try), (x, y_medio - 3.0)],
            false,
            "exito:else",
            hl,
        );
        let fin_sino = dibujar_lista_flujo(c, sino, x, y_medio, sin_valores, ctx);
        if hay_final {
            camino_flujo_dato_res(
                c,
                &[(x, fin_sino), (x, y_union - 3.0)],
                false,
                "else:finally",
                hl,
            );
        } else {
            linea_flujo(c, x, fin_sino, x, y_union, hl, false);
        }
    }

    // Con excepción: desde el borde derecho del try, con guiones, a cada except.
    let origen = (x + g.region_der, y + g.alto_try / 2.0);
    for ((rotulo, pasos), &(cx, w_rotulo)) in manejadores.iter().zip(&g.columnas) {
        let hx = x + cx;
        // Un except se resalta si su primer paso lo está: su entrada y su salida.
        let hl_except = hl && pasos.first().is_some_and(PasoFlujo::resaltado);
        let hl_except_fin = hl && pasos.last().is_some_and(PasoFlujo::resaltado);
        camino_flujo_dato_res(
            c,
            &[origen, (hx, origen.1), (hx, y_medio - 3.0)],
            true,
            &format!("excepcion:{rotulo}"),
            hl_except,
        );
        c.r(
            hx - w_rotulo / 2.0,
            y_medio,
            w_rotulo,
            ALTO_ROTULO_TRY,
            "fillHeader",
            1.5,
            4.0,
        );
        c.t(
            hx,
            y_medio + 16.0,
            rotulo,
            10.0,
            700,
            "textMain",
            "middle",
            MONO,
        );
        let mut fin = y_medio + ALTO_ROTULO_TRY;
        if !pasos.is_empty() {
            linea_flujo(c, hx, fin, hx, fin + SEP_FLUJO - 3.0, hl_except, true);
            fin = dibujar_lista_flujo(c, pasos, hx, fin + SEP_FLUJO, sin_valores, ctx);
        }
        let destino = if hay_final { "finally" } else { "salida" };
        camino_flujo_dato_res(
            c,
            &[(hx, fin), (hx, y_junta), (x + 3.0, y_junta)],
            false,
            &format!("{rotulo}:{destino}"),
            hl_except_fin,
        );
    }

    // finally: recibe todos los caminos.
    let mut salida = y_union;
    if hay_final {
        region_try(
            c,
            x - g.final_izq,
            y_union,
            g.final_izq + g.final_der,
            g.alto_final,
            "finally",
            hl,
        );
        linea_flujo(c, x, y_union, x, y_union + 19.0, hl, true);
        let fin = dibujar_lista_flujo(c, limpieza, x, y_union + 22.0, sin_valores, ctx);
        salida = y_union + g.alto_final;
        linea_flujo(c, x, fin, x, salida, hl, false);
    }

    // Una excepción que ningún except captura: pasa por el finally y se propaga.
    if propaga {
        let carril = x + g.carril;
        c.t(
            carril + 4.0,
            origen.1 - 6.0,
            "otra excepción",
            9.0,
            700,
            "textSub",
            "start",
            SANS,
        );
        if hay_final {
            let entrada = (x + g.final_der + 3.0, y_union + 14.0);
            camino_flujo_dato(
                c,
                &[origen, (carril, origen.1), (carril, entrada.1), entrada],
                true,
                "propagacion:finally",
            );
            let y_sale = salida - 10.0;
            let caja_x = carril + 12.0;
            camino_flujo_dato(
                c,
                &[(x + g.final_der, y_sale), (caja_x - 3.0, y_sale)],
                true,
                "propagacion:afuera",
            );
            c.r(
                caja_x,
                y_sale - 12.0,
                g.ancho_aviso,
                24.0,
                "fillCell",
                1.5,
                12.0,
            );
            c.t(
                caja_x + g.ancho_aviso / 2.0,
                y_sale + 4.0,
                "se propaga",
                10.0,
                700,
                "textMain",
                "middle",
                SANS,
            );
        } else {
            camino_flujo_dato(
                c,
                &[origen, (carril, origen.1), (carril, y_medio - 3.0)],
                true,
                "propagacion:afuera",
            );
            c.r(
                carril - g.ancho_aviso / 2.0,
                y_medio,
                g.ancho_aviso,
                24.0,
                "fillCell",
                1.5,
                12.0,
            );
            c.t(
                carril,
                y_medio + 16.0,
                "se propaga",
                10.0,
                700,
                "textMain",
                "middle",
                SANS,
            );
        }
    }
    let _ = (g.cuerpo, g.sino, g.limpieza);
    salida
}

pub(super) fn etiqueta_terminal(b: &Bloque, clave: &str, defecto: &str) -> Option<String> {
    match b.get(clave) {
        None => Some(defecto.to_string()),
        Some(v) if es_truthy(v) => Some(texto(v)),
        Some(_) => None,
    }
}

/// Estilo del diagrama: `classic` (rombos y flechas) o `blockly` (pilas de bloques).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Estilo {
    Clasico,
    Blockly,
}

fn leer_estilo(b: &Bloque) -> Result<Estilo, ErrorDiagrama> {
    match b.get("style") {
        None | Some(Value::Null) => Ok(Estilo::Clasico),
        Some(Value::String(s)) if s == "blockly" => Ok(Estilo::Blockly),
        Some(otro) => Err(ErrorDiagrama::new(format!(
            "estilo de diagrama de flujo no soportado: {} (valores: blockly)",
            texto(otro)
        ))),
    }
}

pub(super) fn render_flowchart(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let pasos_val = lista_de(b, "steps", "un diagrama de flujo")?;
    let mut total_pasos = 0usize;
    let pasos = parsear_pasos_flujo(
        Some(&Value::Array(pasos_val.to_vec())),
        "diagrama de flujo",
        0,
        &mut total_pasos,
        Ambito::default(),
    )?;
    let estilo = leer_estilo(b)?;
    let top = encabezado(c, b, "");
    let sin_valores = b.get("blankValues").is_some_and(es_truthy);
    let inicio = etiqueta_terminal(b, "start", "Inicio");
    let fin = etiqueta_terminal(b, "end", "Fin");
    if estilo == Estilo::Blockly {
        return Ok(super::flujo_blockly::render_blockly(
            c,
            &pasos,
            top,
            sin_valores,
            inicio.as_deref(),
            fin.as_deref(),
            b.get("monochrome").is_some_and(es_truthy),
        ));
    }
    let m = medir_lista_flujo(&pasos, &c.typography);
    let retornos = retornos_flujo(&pasos);
    if retornos > 0 && fin.is_none() {
        return Err(ErrorDiagrama::new(
            "un return necesita el fin del diagrama ('end')",
        ));
    }
    let izq_ext = m.izq.max(60.0);
    let der_ext = m.der.max(60.0);
    // Pasada de prueba en un lienzo descartable, con el eje en 0: sólo importa de qué lado sale
    // cada `return`, y las posiciones relativas no cambian al correr el eje.
    let mut prueba = CtxFlujo::default();
    let mut descartable = c.sub_lienzo();
    dibujar_lista_flujo(&mut descartable, &pasos, 0.0, 0.0, sin_valores, &mut prueba);
    let n_izq = prueba.retornos.iter().filter(|r| r.izquierda).count();
    let n_der = prueba.retornos.len() - n_izq;
    // Carriles a la izquierda: el más alto queda por fuera, a 10 px del diagrama.
    let margen_izq = if n_izq > 0 {
        10.0 + (n_izq - 1) as f64 * PASO_CARRIL + 6.0
    } else {
        0.0
    };
    let x = margen_izq + izq_ext + 4.0;
    let mut ctx = CtxFlujo {
        eje: x,
        ..CtxFlujo::default()
    };
    let mut y = top + 6.0;

    let terminal = |c: &mut Lienzo, txt: &str, ty: f64, resaltar: bool| {
        let w = (c.ancho_texto(txt, 10.5) + 30.0).max(80.0);
        caja_flujo(
            c,
            x - w / 2.0,
            ty,
            w,
            30.0,
            "fillHeader",
            1.6,
            15.0,
            resaltar,
        );
        c.t(x, ty + 19.0, txt, 10.5, 700, "textMain", "middle", MONO);
    };

    if let Some(ref txt) = inicio {
        let hl = pasos.first().is_some_and(PasoFlujo::resaltado);
        terminal(c, txt, y, hl);
        conector_flujo(c, x, y + 30.0, y + 30.0 + SEP_FLUJO - 3.0, hl);
        y += 30.0 + SEP_FLUJO;
    }
    y = dibujar_lista_flujo(c, &pasos, x, y, sin_valores, &mut ctx);
    let mut ancho = x + m.der.max(60.0) + 4.0;
    if let Some(ref txt) = fin {
        let ultimo = pasos.last().is_some_and(PasoFlujo::resaltado);
        if !termina_en_salto(&pasos) {
            conector_flujo(c, x, y, y + SEP_FLUJO - 3.0, ultimo);
        }
        y += SEP_FLUJO;
        // El fin se resalta si lo está el último paso o algún `return` que llega a él.
        let hl_fin = ultimo || ctx.retornos.iter().any(|r| r.resaltar);
        terminal(c, txt, y, hl_fin);
        // Cada return llega al fin por su carril: los de arriba por fuera, los de abajo por dentro,
        // para que ningún tramo horizontal corte el vertical de un carril más alto.
        let medio_fin = (c.ancho_texto(txt, 10.5) + 30.0).max(80.0) / 2.0;
        let base_izq = x - izq_ext - 10.0 - (n_izq as f64 - 1.0) * PASO_CARRIL;
        let base_der = x + der_ext + 10.0 + (n_der as f64 - 1.0) * PASO_CARRIL;
        let (mut ki, mut kd) = (0usize, 0usize);
        for r in &ctx.retornos {
            let (desde, carril, llegada) = if r.izquierda {
                let carril = base_izq + ki as f64 * PASO_CARRIL;
                ki += 1;
                ((r.centro - r.mitad, r.y), carril, x - medio_fin - 3.0)
            } else {
                let carril = base_der - kd as f64 * PASO_CARRIL;
                kd += 1;
                ancho = ancho.max(carril + 6.0);
                ((r.centro + r.mitad, r.y), carril, x + medio_fin + 3.0)
            };
            camino_flujo_dato_res(
                c,
                &[
                    desde,
                    (carril, desde.1),
                    (carril, y + 15.0),
                    (llegada, y + 15.0),
                ],
                false,
                "salto:return",
                r.resaltar,
            );
        }
        y += 30.0;
    }

    Ok((ancho, y + 4.0))
}

fn hay_resaltado_en(pasos: &[PasoFlujo]) -> bool {
    pasos.iter().any(|p| {
        if p.resaltado() {
            return true;
        }
        match p {
            PasoFlujo::Si { a, b, .. } => hay_resaltado_en(a) || hay_resaltado_en(b),
            PasoFlujo::Mientras { a, .. }
            | PasoFlujo::Para { a, .. }
            | PasoFlujo::Repetir { a, .. } => hay_resaltado_en(a),
            PasoFlujo::Intentar {
                cuerpo,
                manejadores,
                sino,
                limpieza,
                ..
            } => {
                hay_resaltado_en(cuerpo)
                    || manejadores.iter().any(|(_, m)| hay_resaltado_en(m))
                    || hay_resaltado_en(sino)
                    || hay_resaltado_en(limpieza)
            }
            _ => false,
        }
    })
}

fn recorrer_diagnosticos(
    pasos: &[PasoFlujo],
    conectado_inicio: bool,
    verificar_hl: bool,
    out: &mut Vec<dibu_core::Aviso>,
) {
    let mut prev_resaltado = conectado_inicio;
    let mut prev_salto = false;
    for (i, p) in pasos.iter().enumerate() {
        if i > 0 && prev_salto {
            out.push(dibu_core::Aviso::advertencia(
                "flowchart: paso inalcanzable después de un salto (break, continue o return)",
                Some("steps".into()),
            ));
        }
        if verificar_hl && p.resaltado() && !prev_resaltado {
            out.push(dibu_core::Aviso::advertencia(
                "flowchart: paso con highlight: true desconectado del inicio o de pasos adyacentes resaltados",
                Some("steps".into()),
            ));
        }
        match p {
            PasoFlujo::Para {
                variables,
                texto,
                a,
                ..
            } => {
                if variables.is_empty() {
                    out.push(dibu_core::Aviso::advertencia(
                        format!(
                            "flowchart: 'for' con texto no descomponible ({texto:?}); en blockly no produce Python válido"
                        ),
                        Some("steps".into()),
                    ));
                }
                recorrer_diagnosticos(a, p.resaltado(), verificar_hl, out);
            }
            PasoFlujo::Si { a, b, .. } => {
                recorrer_diagnosticos(a, p.resaltado(), verificar_hl, out);
                recorrer_diagnosticos(b, p.resaltado(), verificar_hl, out);
            }
            PasoFlujo::Mientras { a, .. } | PasoFlujo::Repetir { a, .. } => {
                recorrer_diagnosticos(a, p.resaltado(), verificar_hl, out);
            }
            PasoFlujo::Intentar {
                cuerpo,
                manejadores,
                sino,
                limpieza,
                ..
            } => {
                recorrer_diagnosticos(cuerpo, p.resaltado(), verificar_hl, out);
                for (_, m) in manejadores {
                    recorrer_diagnosticos(m, p.resaltado(), verificar_hl, out);
                }
                recorrer_diagnosticos(sino, p.resaltado(), verificar_hl, out);
                recorrer_diagnosticos(limpieza, p.resaltado(), verificar_hl, out);
            }
            _ => {}
        }
        prev_resaltado = p.resaltado();
        prev_salto = p.es_salto();
    }
}

/// Diagnósticos no fatales para `flowchart` (Fase 15: `for` no descomponible, pasos inalcanzables y
/// consistencia de `highlight`).
pub(super) fn diagnosticar_flowchart(b: &Bloque) -> Vec<dibu_core::Aviso> {
    let Ok(pasos_val) = lista_de(b, "steps", "un diagrama de flujo") else {
        return Vec::new();
    };
    let mut total_pasos = 0usize;
    let Ok(pasos) = parsear_pasos_flujo(
        Some(&Value::Array(pasos_val.to_vec())),
        "diagrama de flujo",
        0,
        &mut total_pasos,
        Ambito::default(),
    ) else {
        return Vec::new();
    };
    let mut avisos = Vec::new();
    let verificar_hl = hay_resaltado_en(&pasos);
    recorrer_diagnosticos(&pasos, true, verificar_hl, &mut avisos);
    avisos
}
