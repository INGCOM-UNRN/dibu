//! Especificación y lectura de bloques `process` (equipos, instrumentos, validaciones).

use super::*;

/// Los equipos, con su tamaño por omisión en unidades de la grilla (ancho, alto).
pub(super) const EQUIPOS: &[(&str, f64, f64)] = &[
    ("tank", 2.0, 2.4),
    ("vessel", 1.4, 2.6),
    ("separator_3phase", 2.8, 1.4),
    ("reactor", 1.8, 2.4),
    ("column", 1.0, 5.0),
    ("cooling_tower", 2.0, 2.8),
    ("dryer", 1.2, 3.0),
    ("adsorber", 1.2, 3.0),
    ("flare", 0.9, 3.2),
    ("pump", 0.9, 0.9),
    ("compressor", 1.1, 1.1),
    ("blower", 1.0, 1.0),
    ("heat_exchanger", 2.4, 0.9),
    ("reboiler", 2.6, 1.2),
    ("exchanger", 0.9, 0.9),
    ("air_cooler", 2.0, 0.7),
    ("furnace", 1.8, 2.4),
    ("filter", 0.9, 1.3),
    ("cyclone", 1.0, 2.0),
    ("mixer", 1.4, 0.6),
    ("silo", 1.6, 2.6),
    ("conveyor", 3.0, 0.6),
    ("motor", 0.6, 0.6),
    ("valve", 0.6, 0.36),
    ("globe_valve", 0.6, 0.36),
    ("ball_valve", 0.6, 0.36),
    ("butterfly_valve", 0.6, 0.36),
    ("check_valve", 0.6, 0.36),
    ("control_valve", 0.6, 0.36),
    ("motor_valve", 0.6, 0.36),
    ("solenoid_valve", 0.6, 0.36),
    ("three_way_valve", 0.6, 0.6),
    ("safety_valve", 0.6, 0.6),
    ("orifice", 0.3, 0.5),
    ("flow_meter", 0.7, 0.7),
    ("analyzer", 0.8, 0.8),
    ("steam_trap", 0.55, 0.55),
    ("rupture_disk", 0.4, 0.6),
    ("reducer", 0.55, 0.45),
    ("spectacle_blind", 0.35, 0.75),
    ("offpage", 1.6, 0.5),
    ("offpage_in", 1.6, 0.5),
    ("offpage_out", 1.6, 0.5),
    ("node", 0.0, 0.0),
];

pub(super) const VALVULAS: &[&str] = &[
    "valve",
    "globe_valve",
    "ball_valve",
    "butterfly_valve",
    "check_valve",
    "control_valve",
    "motor_valve",
    "solenoid_valve",
    "three_way_valve",
    "safety_valve",
];

/// Los equipos chicos o de línea: su tag va al lado y no entran en la banda de equipos.
pub(super) fn es_de_linea(kind: &str) -> bool {
    VALVULAS.contains(&kind)
        || matches!(
            kind,
            "orifice"
                | "flow_meter"
                | "analyzer"
                | "steam_trap"
                | "rupture_disk"
                | "reducer"
                | "spectacle_blind"
                | "node"
                | "offpage"
                | "offpage_in"
                | "offpage_out"
                | "motor"
        )
}

pub(super) const UBICACIONES: &[&str] = &[
    "field",
    "panel",
    "panel_back",
    "dcs",
    "plc",
    "computer",
    "interlock",
];

/// Las líneas: (tipo, nombre para la leyenda).
pub(super) const LINEAS: &[(&str, &str)] = &[
    ("process", "cañería de proceso principal"),
    ("minor", "cañería de proceso secundaria"),
    ("utility", "servicio auxiliar (vapor, agua, aire)"),
    ("electric", "señal eléctrica"),
    ("pneumatic", "señal neumática"),
    ("data", "enlace de datos"),
    ("software", "enlace de software"),
    ("capillary", "tubo capilar"),
    ("signal", "señal sin definir"),
];

pub(super) fn es_canieria(kind: &str) -> bool {
    matches!(kind, "process" | "minor" | "utility")
}

pub(super) const CLAVES: &[&str] = &[
    "type",
    "id",
    "title",
    "subtitle",
    "theme",
    "inkSaver",
    "page",
    "grid",
    "extent",
    "equipment",
    "instruments",
    "lines",
    "areas",
    "banner",
    "streamTable",
    "legend",
    "hops",
];

// --------------------------------------------------------------------------- lectura

pub(super) fn error_proceso(msg: impl Into<String>) -> ErrorDiagrama {
    ErrorDiagrama::new(format!("process: {}", msg.into()))
}

pub(super) fn num_proceso(v: &Value, donde: &str) -> Result<f64, ErrorDiagrama> {
    let p = dibu_core::plano_numerico(v);
    let x = match p.as_ref() {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse::<f64>().ok(),
        _ => None,
    };
    match x {
        Some(x) if x.is_finite() && x.abs() <= 100_000.0 => Ok(x),
        _ => Err(error_proceso(format!(
            "{donde} tiene que ser un número: {}",
            valor_str(v)
        ))),
    }
}

pub(super) fn par_proceso(v: &Value, donde: &str) -> Result<Punto, ErrorDiagrama> {
    match v.as_array() {
        Some(a) if a.len() == 2 => Ok((num_proceso(&a[0], donde)?, num_proceso(&a[1], donde)?)),
        _ => Err(error_proceso(format!("{donde}: se espera [x, y]"))),
    }
}

pub(super) fn texto_plano(v: &Value) -> String {
    dibu_core::sin_marcas(&valor_str(v))
}

/// Los textos de un campo: un texto (con saltos de línea) o una lista.
pub(super) fn renglones(v: Option<&Value>) -> Vec<String> {
    match v {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(l)) => l.iter().map(valor_str).collect(),
        Some(Value::String(s)) => s.lines().map(str::to_string).collect(),
        Some(otro) => vec![valor_str(otro)],
    }
}

/// Dirección hacia afuera de un puerto.
pub(super) type Dir = (f64, f64);

#[derive(Debug, Clone)]
pub(super) struct Equipo {
    pub(super) id: String,
    pub(super) kind: &'static str,
    pub(super) tag: String,
    pub(super) nombre: Vec<String>,
    pub(super) specs: Vec<String>,
    /// Centro en unidades de la grilla.
    pub(super) u: Punto,
    /// Si el autor dio `at`; si no, la posición es automática.
    pub(super) fijo: bool,
    /// Tamaño en unidades.
    pub(super) tam: Punto,
    pub(super) vertical: bool,
    pub(super) datos: Bloque,
    // En px, una vez elegida la grilla.
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) w: f64,
    pub(super) h: f64,
}

#[derive(Debug, Clone)]
pub(super) struct Instrumento {
    pub(super) id: String,
    pub(super) tag: String,
    pub(super) ubicacion: &'static str,
    pub(super) sil: Option<u8>,
    pub(super) voting: Option<String>,
    pub(super) u: Punto,
    pub(super) fijo: bool,
    pub(super) en_blanco: bool,
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) r: f64,
}

pub(super) fn leer_equipos(b: &Bloque) -> Result<Vec<Equipo>, ErrorDiagrama> {
    let Some(v) = b.get("equipment").filter(|v| !v.is_null()) else {
        return Ok(Vec::new());
    };
    let Some(lista) = v.as_array() else {
        return Err(error_proceso("equipment tiene que ser una lista"));
    };
    let mut salida = Vec::with_capacity(lista.len());
    for (i, e) in lista.iter().enumerate() {
        let donde = format!("equipment[{i}]");
        let Some(m) = e.as_object() else {
            return Err(error_proceso(format!(
                "{donde}: necesita id y kind (y at: [x, y])"
            )));
        };
        let Some(id) = m.get("id").map(texto_plano) else {
            return Err(error_proceso(format!("{donde}: falta id")));
        };
        let kind_txt = m.get("kind").map(texto_plano).unwrap_or_default();
        let Some(&(kind, dw, dh)) = EQUIPOS.iter().find(|(k, _, _)| *k == kind_txt) else {
            return Err(error_proceso(format!(
                "{donde}.kind: {kind_txt:?} (valen {})",
                EQUIPOS.iter().map(|e| e.0).collect::<Vec<_>>().join(", ")
            )));
        };
        // Sin `at`, la posición la elige la disposición automática.
        let at = m.get("at").filter(|v| !v.is_null());
        let u = match at {
            Some(at) => par_proceso(at, &format!("{donde}.at"))?,
            None => (0.0, 0.0),
        };
        let vertical = match m.get("orientation").map(texto_plano).as_deref() {
            None => false,
            Some("v") | Some("vertical") => true,
            Some("h") | Some("horizontal") => false,
            Some(o) => {
                return Err(error_proceso(format!(
                    "{donde}.orientation: {o:?} (valen h o v)"
                )))
            }
        };
        let mut tam = match m.get("size") {
            Some(s) => par_proceso(s, &format!("{donde}.size"))?,
            None => (dw, dh),
        };
        if tam.0 < 0.0 || tam.1 < 0.0 || tam.0 > 1000.0 || tam.1 > 1000.0 {
            return Err(error_proceso(format!("{donde}.size: fuera de rango")));
        }
        // Un recipiente horizontal (`drum`) y una válvula vertical intercambian ancho y alto.
        let gira = (kind == "vessel"
            && m.get("orientation").map(texto_plano).as_deref() == Some("h"))
            || (vertical && VALVULAS.contains(&kind) || vertical && kind == "orifice");
        if gira && m.get("size").is_none() {
            tam = (tam.1, tam.0);
        }
        let tag = m.get("tag").map(valor_str).unwrap_or_else(|| id.clone());
        salida.push(Equipo {
            id,
            kind,
            tag,
            nombre: renglones(m.get("name")),
            specs: renglones(m.get("specs")),
            u,
            fijo: at.is_some(),
            tam,
            vertical,
            datos: m.clone(),
            x: 0.0,
            y: 0.0,
            w: 0.0,
            h: 0.0,
        });
    }
    Ok(salida)
}

pub(super) fn leer_instrumentos(b: &Bloque) -> Result<Vec<Instrumento>, ErrorDiagrama> {
    let Some(v) = b.get("instruments").filter(|v| !v.is_null()) else {
        return Ok(Vec::new());
    };
    let Some(lista) = v.as_array() else {
        return Err(error_proceso("instruments tiene que ser una lista"));
    };
    let mut salida = Vec::with_capacity(lista.len());
    for (i, e) in lista.iter().enumerate() {
        let donde = format!("instruments[{i}]");
        let Some(m) = e.as_object() else {
            return Err(error_proceso(format!(
                "{donde}: necesita tag (y at: [x, y])"
            )));
        };
        let Some(tag) = m.get("tag").map(valor_str) else {
            return Err(error_proceso(format!("{donde}: falta tag (\"LIC 101\")")));
        };
        let id = m
            .get("id")
            .map(texto_plano)
            .unwrap_or_else(|| dibu_core::sin_marcas(&tag));
        let ub_txt = m
            .get("location")
            .map(texto_plano)
            .unwrap_or_else(|| "field".into());
        let Some(&ubicacion) = UBICACIONES.iter().find(|u| **u == ub_txt) else {
            return Err(error_proceso(format!(
                "{donde}.location: {ub_txt:?} (valen {})",
                UBICACIONES.join(", ")
            )));
        };
        let at = m.get("at").filter(|v| !v.is_null());
        let sil = match m.get("sil").filter(|v| !v.is_null()) {
            None => None,
            Some(v) => {
                let s = num_proceso(v, &format!("{donde}.sil"))? as i64;
                if !(1..=3).contains(&s) {
                    return Err(error_proceso(format!(
                        "{donde}.sil: tiene que ser 1, 2 o 3 (no {s})"
                    )));
                }
                Some(s as u8)
            }
        };
        let voting = m
            .get("voting")
            .filter(|v| !v.is_null())
            .map(valor_str)
            .filter(|s| !s.is_empty());
        salida.push(Instrumento {
            id,
            tag,
            ubicacion,
            sil,
            voting,
            u: match at {
                Some(at) => par_proceso(at, &format!("{donde}.at"))?,
                None => (0.0, 0.0),
            },
            fijo: at.is_some(),
            en_blanco: bool_opt(m, "blank", false),
            x: 0.0,
            y: 0.0,
            r: 0.0,
        });
    }
    Ok(salida)
}
