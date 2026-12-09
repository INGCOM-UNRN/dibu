//! `process`: diagrama de proceso industrial (PFD / P&ID) pensado para la página completa.
//!
//! Equipos con símbolos de ISO 10628 (tanques, recipientes, reactores, columnas, bombas,
//! compresores, intercambiadores, hornos, filtros, ciclones, silos, cintas, válvulas), instrumentos
//! de ISA-5.1, cañerías y señales con puertos con nombre (`P-101.discharge`), ruteo ortogonal,
//! saltos donde se cruzan dos cañerías, números de línea y de corriente, áreas, la banda de
//! equipos de un PFD, la tabla de corrientes y la leyenda.
//!
//! Las posiciones van en unidades de una grilla. Con `page`, la grilla se elige para que el
//! diagrama llene el área de dibujo; las letras y los trazos mantienen su tamaño.

use dibu_core::{
    ancho_texto, bool_opt, encabezado, esc, fmt_num_clean, valor_str, Bloque, ErrorDiagrama,
    Lienzo, Punto, MONO, SANS,
};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap};

/// Los equipos, con su tamaño por omisión en unidades de la grilla (ancho, alto).
const EQUIPOS: &[(&str, f64, f64)] = &[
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

const VALVULAS: &[&str] = &[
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
fn es_de_linea(kind: &str) -> bool {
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

const UBICACIONES: &[&str] = &[
    "field",
    "panel",
    "panel_back",
    "dcs",
    "plc",
    "computer",
    "interlock",
];

/// Las líneas: (tipo, nombre para la leyenda).
const LINEAS: &[(&str, &str)] = &[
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

fn es_canieria(kind: &str) -> bool {
    matches!(kind, "process" | "minor" | "utility")
}

const CLAVES: &[&str] = &[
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

fn error_proceso(msg: impl Into<String>) -> ErrorDiagrama {
    ErrorDiagrama::new(format!("process: {}", msg.into()))
}

fn num_proceso(v: &Value, donde: &str) -> Result<f64, ErrorDiagrama> {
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

fn par_proceso(v: &Value, donde: &str) -> Result<Punto, ErrorDiagrama> {
    match v.as_array() {
        Some(a) if a.len() == 2 => Ok((num_proceso(&a[0], donde)?, num_proceso(&a[1], donde)?)),
        _ => Err(error_proceso(format!("{donde}: se espera [x, y]"))),
    }
}

fn texto_plano(v: &Value) -> String {
    dibu_core::sin_marcas(&valor_str(v))
}

/// Los textos de un campo: un texto (con saltos de línea) o una lista.
fn renglones(v: Option<&Value>) -> Vec<String> {
    match v {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(l)) => l.iter().map(valor_str).collect(),
        Some(Value::String(s)) => s.lines().map(str::to_string).collect(),
        Some(otro) => vec![valor_str(otro)],
    }
}

/// Dirección hacia afuera de un puerto.
type Dir = (f64, f64);

#[derive(Debug, Clone)]
struct Equipo {
    id: String,
    kind: &'static str,
    tag: String,
    nombre: Vec<String>,
    specs: Vec<String>,
    /// Centro en unidades de la grilla.
    u: Punto,
    /// Si el autor dio `at`; si no, la posición es automática.
    fijo: bool,
    /// Tamaño en unidades.
    tam: Punto,
    vertical: bool,
    datos: Bloque,
    // En px, una vez elegida la grilla.
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

#[derive(Debug, Clone)]
struct Instrumento {
    id: String,
    tag: String,
    ubicacion: &'static str,
    sil: Option<u8>,
    voting: Option<String>,
    u: Punto,
    fijo: bool,
    en_blanco: bool,
    x: f64,
    y: f64,
    r: f64,
}

fn leer_equipos(b: &Bloque) -> Result<Vec<Equipo>, ErrorDiagrama> {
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

fn leer_instrumentos(b: &Bloque) -> Result<Vec<Instrumento>, ErrorDiagrama> {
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

// --------------------------------------------------------------------------- puertos

impl Equipo {
    /// Lo que ocupa el rótulo debajo del símbolo (tag, nombre, especificaciones), en px; 0 si
    /// el rótulo va en otro lado.
    fn alto_rotulo_abajo(&self) -> f64 {
        let lugar = self.datos.get("labelAt").map(texto_plano);
        if es_de_linea(self.kind) || lugar.as_deref().is_some_and(|l| l != "below") {
            return 0.0;
        }
        let extra = match self.kind {
            "pump" => self.h * 0.3,
            "air_cooler" => self.h * 0.9,
            _ => 0.0,
        };
        4.0 + extra + 13.5 + 12.0 * self.nombre.len() as f64 + 11.0 * self.specs.len() as f64
    }

    fn es_circular(&self) -> bool {
        matches!(
            self.kind,
            "pump" | "compressor" | "blower" | "exchanger" | "motor" | "steam_trap"
        )
    }

    /// Un punto de un lado: `n`, `s`, `e` u `o`/`w`, a la fracción `f` del lado (0 a 1, de
    /// izquierda a derecha o de arriba hacia abajo).
    fn lado(&self, lado: char, f: f64) -> (Punto, Dir) {
        let (x, y, w, h) = (self.x, self.y, self.w, self.h);
        if self.es_circular() {
            let r = w / 2.0;
            let d = (2.0 * f - 1.0) * r;
            let c = (r * r - d * d).max(0.0).sqrt();
            return match lado {
                'n' => ((x + d, y - c), (0.0, -1.0)),
                's' => ((x + d, y + c), (0.0, 1.0)),
                'e' => ((x + c, y + d), (1.0, 0.0)),
                _ => ((x - c, y + d), (-1.0, 0.0)),
            };
        }
        // En un tanque con techo cónico, el lado de arriba sigue la pendiente del techo.
        let techo = if self.kind == "tank" && !bool_opt(&self.datos, "open", false) {
            h * 0.12
        } else {
            0.0
        };
        match lado {
            'n' => (
                (
                    x - w / 2.0 + f * w,
                    y - h / 2.0 + techo * (2.0 * f - 1.0).abs(),
                ),
                (0.0, -1.0),
            ),
            's' => ((x - w / 2.0 + f * w, y + h / 2.0), (0.0, 1.0)),
            'e' => ((x + w / 2.0, y - h / 2.0 + f * h), (1.0, 0.0)),
            _ => ((x - w / 2.0, y - h / 2.0 + f * h), (-1.0, 0.0)),
        }
    }

    /// Los puertos con nombre propio de cada equipo.
    fn alias(&self) -> Vec<(&'static str, Punto, Dir)> {
        let (x, y, w, h) = (self.x, self.y, self.w, self.h);
        let lado = |l: char, f: f64| self.lado(l, f);
        let mut v: Vec<(&'static str, Punto, Dir)> = Vec::new();
        let mut con = |n: &'static str, (p, d): (Punto, Dir)| v.push((n, p, d));
        match self.kind {
            "pump" => {
                con("suction", lado('w', 0.5));
                con("discharge", ((x + w * 0.55, y - h / 2.0), (1.0, 0.0)));
            }
            "compressor" | "blower" => {
                con("suction", lado('w', 0.5));
                con("discharge", lado('e', 0.5));
            }
            "heat_exchanger" => {
                if self.datos.get("tubeSide").map(texto_plano).as_deref() == Some("right") {
                    con("tube_in", lado('e', 0.25));
                    con("tube_out", lado('e', 0.75));
                    con("shell_in", lado('n', 0.25));
                    con("shell_out", lado('s', 0.65));
                } else {
                    con("tube_in", lado('w', 0.25));
                    con("tube_out", lado('w', 0.75));
                    con("shell_in", lado('n', 0.75));
                    con("shell_out", lado('s', 0.35));
                }
            }
            "reboiler" => {
                con("inlet", lado('w', 0.65));
                con("vapor_out", lado('n', 0.55));
                con("bottoms", lado('s', 0.85));
                con("utility_in", lado('w', 0.25));
                con("utility_out", lado('w', 0.45));
            }
            "cooling_tower" => {
                con("inlet", lado('w', 0.25));
                con("outlet", lado('s', 0.5));
                con("makeup", lado('e', 0.8));
                con("blowdown", lado('w', 0.85));
            }
            "flare" => {
                con("inlet", lado('s', 0.5));
            }
            "dryer" | "adsorber" => {
                con("inlet", lado('n', 0.5));
                con("outlet", lado('s', 0.5));
                con("regen_in", lado('e', 0.8));
                con("regen_out", lado('e', 0.2));
            }
            "separator_3phase" => {
                con("inlet", lado('w', 0.5));
                con("gas_out", lado('n', 0.75));
                con("oil_out", lado('e', 0.65));
                con(
                    "water_out",
                    ((x + w * 0.28, y + h / 2.0 + h * 0.35), (0.0, 1.0)),
                );
            }
            "column" => {
                con("overhead", lado('n', 0.5));
                con("bottoms", lado('s', 0.5));
                con("feed", lado('w', 0.5));
                con("reflux", lado('e', 0.12));
                con("reboil", lado('e', 0.86));
                con("side_draw", lado('e', 0.5));
            }
            "tank" | "silo" => {
                con("inlet", lado('n', 0.3));
                con(
                    "outlet",
                    if self.kind == "silo" {
                        ((x, y + h / 2.0), (0.0, 1.0))
                    } else {
                        lado('e', 0.9)
                    },
                );
            }
            "vessel" | "reactor" => {
                con("inlet", lado('n', 0.3));
                con("outlet", lado('s', 0.5));
                con("vent", lado('n', 0.7));
                if self.kind == "vessel" && bool_opt(&self.datos, "boot", false) {
                    con("gas_out", lado('n', 0.75));
                    con("oil_out", lado('e', 0.65));
                    con(
                        "water_out",
                        ((x + w * 0.28, y + h / 2.0 + h * 0.35), (0.0, 1.0)),
                    );
                }
                if self.kind == "reactor" {
                    con("jacket_in", ((x + w / 2.0 + 6.0, y + h * 0.3), (1.0, 0.0)));
                    con(
                        "jacket_out",
                        ((x - w / 2.0 - 6.0, y - h * 0.05), (-1.0, 0.0)),
                    );
                }
            }
            "furnace" => {
                con("inlet", lado('w', 0.75));
                con("outlet", lado('e', 0.75));
                con("fuel", lado('s', 0.5));
                con("stack", ((x, y - h / 2.0 - h * 0.25), (0.0, -1.0)));
            }
            "cyclone" => {
                con("inlet", lado('w', 0.12));
                con("gas_out", ((x, y - h / 2.0 - h * 0.12), (0.0, -1.0)));
                con("solids_out", lado('s', 0.5));
            }
            "air_cooler" | "mixer" | "filter" | "conveyor" | "orifice" | "steam_trap"
            | "rupture_disk" | "reducer" | "spectacle_blind" => {
                con("in", lado('w', 0.5));
                con("out", lado('e', 0.5));
            }
            "flow_meter" | "analyzer" => {
                con("in", lado('w', 0.5));
                con("out", lado('e', 0.5));
                con("sample", lado('n', 0.5));
            }
            "safety_valve" => {
                con("in", lado('s', 0.5));
                if self.datos.get("direction").map(texto_plano).as_deref() == Some("left") {
                    con("out", lado('w', 0.5));
                } else {
                    con("out", lado('e', 0.5));
                }
            }
            "three_way_valve" => {
                con("in", lado('w', 0.5));
                con("out1", lado('e', 0.5));
                con("out2", lado('s', 0.5));
                let a = self.w.max(self.h) / 2.0;
                con("actuator", ((x, y - a * 2.2), (0.0, -1.0)));
            }
            k if VALVULAS.contains(&k) => {
                if self.vertical {
                    con("in", lado('s', 0.5));
                    con("out", lado('n', 0.5));
                } else {
                    con("in", lado('w', 0.5));
                    con("out", lado('e', 0.5));
                }
                if matches!(k, "control_valve" | "motor_valve" | "solenoid_valve")
                    || self.datos.get("actuator").is_some()
                {
                    let a = self.w.max(self.h) / 2.0;
                    if self.vertical {
                        con("actuator", ((x + a * 2.4, y), (1.0, 0.0)));
                    } else {
                        con("actuator", ((x, y - a * 2.4), (0.0, -1.0)));
                    }
                }
            }
            "offpage" | "offpage_in" | "offpage_out" => {
                con("in", lado('w', 0.5));
                con("out", lado('e', 0.5));
            }
            _ => {}
        }
        v
    }

    fn puerto(&self, nombre: &str) -> Result<(Punto, Dir), String> {
        if let Some((_, p, d)) = self.alias().into_iter().find(|(n, _, _)| *n == nombre) {
            return Ok((p, d));
        }
        let (lado, frac) = match nombre.split_once('@') {
            Some((l, f)) => (
                l,
                f.trim()
                    .parse::<f64>()
                    .ok()
                    .filter(|f| (0.0..=1.0).contains(f)),
            ),
            None => (nombre, Some(0.5)),
        };
        let l = match lado {
            "n" | "top" => 'n',
            "s" | "bottom" => 's',
            "e" | "right" => 'e',
            "w" | "o" | "left" => 'w',
            _ => {
                let mut nombres: Vec<&str> = self.alias().iter().map(|a| a.0).collect();
                nombres.extend(["n", "s", "e", "w", "n@0.25"]);
                return Err(format!(
                    "{} ({}) no tiene el puerto {nombre:?} (valen {})",
                    self.id,
                    self.kind,
                    nombres.join(", ")
                ));
            }
        };
        let Some(f) = frac else {
            return Err(format!(
                "puerto {nombre:?}: la fracción va de 0 a 1, como n@0.25"
            ));
        };
        Ok(self.lado(l, f))
    }

    /// El punto del borde en dirección a `hacia`.
    fn borde(&self, hacia: Punto) -> Punto {
        let (dx, dy) = (hacia.0 - self.x, hacia.1 - self.y);
        if dx == 0.0 && dy == 0.0 || self.kind == "node" {
            return (self.x, self.y);
        }
        if self.es_circular() {
            let n = dx.hypot(dy);
            return (
                self.x + dx / n * self.w / 2.0,
                self.y + dy / n * self.w / 2.0,
            );
        }
        let tx = if dx != 0.0 {
            self.w / 2.0 / dx.abs()
        } else {
            f64::INFINITY
        };
        let ty = if dy != 0.0 {
            self.h / 2.0 / dy.abs()
        } else {
            f64::INFINITY
        };
        let t = tx.min(ty);
        (self.x + dx * t, self.y + dy * t)
    }
}

impl Instrumento {
    fn borde(&self, hacia: Punto) -> Punto {
        let (dx, dy) = (hacia.0 - self.x, hacia.1 - self.y);
        let n = dx.hypot(dy);
        if n == 0.0 {
            return (self.x, self.y);
        }
        if matches!(self.ubicacion, "dcs" | "plc") {
            let t = (self.r / dx.abs().max(1e-9)).min(self.r / dy.abs().max(1e-9));
            return (self.x + dx * t, self.y + dy * t);
        }
        (self.x + dx / n * self.r, self.y + dy / n * self.r)
    }

    fn puerto(&self, nombre: &str) -> Result<(Punto, Dir), String> {
        let r = self.r;
        match nombre {
            "n" | "top" => Ok(((self.x, self.y - r), (0.0, -1.0))),
            "s" | "bottom" => Ok(((self.x, self.y + r), (0.0, 1.0))),
            "e" | "right" => Ok(((self.x + r, self.y), (1.0, 0.0))),
            "w" | "o" | "left" => Ok(((self.x - r, self.y), (-1.0, 0.0))),
            _ => Err(format!(
                "el instrumento {} no tiene el puerto {nombre:?} (valen n, s, e, w)",
                self.id
            )),
        }
    }
}

// --------------------------------------------------------------------------- disposición

/// Escala con que se miden los puertos para la disposición: algunos se corren unos px fijos
/// del borde, que con esta escala quedan en una fracción chica de unidad.
const G_DISPOSICION: f64 = 40.0;

/// El tamaño de un equipo para la disposición: un conector se estira para que entre su texto
/// (como al dibujarlo, con la grilla por omisión).
fn tam_disposicion(e: &Equipo) -> Punto {
    if e.kind != "offpage" {
        return e.tam;
    }
    let g = G_DISPOSICION;
    let t = e
        .datos
        .get("label")
        .map(valor_str)
        .unwrap_or_else(|| e.tag.clone());
    let ancho = ancho_texto(&dibu_core::sin_marcas(&t), 9.0) + e.tam.1 * g * 0.6 + 14.0;
    (e.tam.0.max(ancho / g), e.tam.1)
}

/// Completa las posiciones de los equipos e instrumentos sin `at` (ver
/// `dibu_core::disposicion`). Las referencias o puertos inválidos se ignoran acá: el error lo
/// da el dibujo de las líneas.
fn completar_posiciones(
    equipos: &mut [Equipo],
    instrumentos: &mut [Instrumento],
    lineas: &[Bloque],
    grupos: &HashMap<String, usize>,
) {
    use dibu_core::disposicion::{disponer, Arista, Clase, Nodo, Tipo};
    if equipos.iter().all(|e| e.fijo) && instrumentos.iter().all(|i| i.fijo) {
        return;
    }
    let g = G_DISPOSICION;
    let medidos: Vec<Equipo> = equipos
        .iter()
        .map(|e| {
            let mut m = e.clone();
            (m.x, m.y, m.w, m.h) = (0.0, 0.0, e.tam.0 * g, e.tam.1 * g);
            m
        })
        .collect();
    let medidos_i: Vec<Instrumento> = instrumentos
        .iter()
        .map(|i| {
            let mut m = i.clone();
            (m.x, m.y, m.r) = (0.0, 0.0, 0.45 * g);
            m
        })
        .collect();
    let n_e = equipos.len();
    let indice: HashMap<&str, usize> = equipos
        .iter()
        .map(|e| e.id.as_str())
        .chain(instrumentos.iter().map(|i| i.id.as_str()))
        .enumerate()
        .map(|(k, id)| (id, k))
        .collect();
    let mut nodos: Vec<Nodo> = equipos
        .iter()
        .map(|e| Nodo {
            tam: tam_disposicion(e),
            fijo: e.fijo.then_some(e.u),
            clase: Clase::Equipo,
            // El tag, el nombre y las especificaciones van debajo, salvo en los equipos de
            // línea (con la grilla típica, unos 14 px por renglón).
            rotulo: if es_de_linea(e.kind) {
                0.0
            } else {
                0.35 * (1 + e.nombre.len() + e.specs.len()) as f64 + 0.2
            },
            grupo: grupos.get(&e.id).copied(),
        })
        .collect();
    nodos.extend(instrumentos.iter().map(|i| Nodo {
        tam: (0.9, 0.9),
        fijo: i.fijo.then_some(i.u),
        clase: Clase::Instrumento,
        rotulo: 0.0,
        grupo: grupos.get(&i.id).copied(),
    }));
    // Los extremos `[x, y]`: puntos fijos, que anclan lo que sólo se conecta con ellos.
    let mut anclas: Vec<Punto> = Vec::new();
    for l in lineas {
        for clave in ["from", "to"] {
            if let Some(p) = l
                .get(clave)
                .filter(|v| v.is_array())
                .and_then(|v| par_proceso(v, "").ok())
            {
                if !anclas.contains(&p) {
                    anclas.push(p);
                }
            }
        }
    }
    let n_piezas = nodos.len();
    nodos.extend(anclas.iter().map(|&p| Nodo {
        tam: (0.0, 0.0),
        fijo: Some(p),
        clase: Clase::Punto,
        rotulo: 0.0,
        grupo: None,
    }));
    // Un extremo: el nodo, el desplazamiento del puerto (en unidades) y su dirección.
    let extremo = |v: Option<&Value>| -> Option<(usize, Punto, Option<Dir>)> {
        let v = v?;
        if v.is_array() {
            let p = par_proceso(v, "").ok()?;
            let k = anclas.iter().position(|q| *q == p)?;
            return Some((n_piezas + k, (0.0, 0.0), None));
        }
        let txt = texto_plano(Some(v).filter(|v| v.is_string() || v.is_number())?);
        let (id, puerto) = partir_ref(&txt, |id| indice.contains_key(id));
        let &k = indice.get(id)?;
        let Some(p) = puerto else {
            return Some((k, (0.0, 0.0), None));
        };
        let (punto, dir) = if k < n_e {
            medidos[k].puerto(p).ok()?
        } else {
            medidos_i[k - n_e].puerto(p).ok()?
        };
        Some((k, (punto.0 / g, punto.1 / g), Some(dir)))
    };
    let aristas: Vec<Arista> = lineas
        .iter()
        .filter_map(|l| {
            let (a, off_a, dir_a) = extremo(l.get("from"))?;
            let (b, off_b, dir_b) = extremo(l.get("to"))?;
            let tipo = l
                .get("kind")
                .map(texto_plano)
                .unwrap_or_else(|| "process".into());
            Some(Arista {
                a,
                b,
                off_a,
                dir_a,
                off_b,
                dir_b,
                tipo: match tipo.as_str() {
                    "process" | "minor" => Tipo::Proceso,
                    "utility" => Tipo::Servicio,
                    _ => Tipo::Senial,
                },
            })
        })
        .collect();
    let pos = disponer(&nodos, &aristas);
    for (e, p) in equipos.iter_mut().zip(&pos) {
        e.u = *p;
    }
    for (i, p) in instrumentos.iter_mut().zip(&pos[n_e..]) {
        i.u = *p;
    }
}

pub use dibu_core::disposicion::Posicion;

/// Un área: un rectángulo dado (`from`, `to`) o el que envuelve a sus miembros (`members`).
enum Area {
    Caja(Punto, Punto),
    Miembros(Vec<String>),
}

fn leer_areas(b: &Bloque) -> Result<Vec<(Area, String)>, ErrorDiagrama> {
    let Some(v) = b.get("areas").filter(|v| !v.is_null()) else {
        return Ok(Vec::new());
    };
    let Some(lista) = v.as_array() else {
        return Err(error_proceso(
            "areas tiene que ser una lista de {label, from, to} o {label, members}",
        ));
    };
    let mut salida = Vec::with_capacity(lista.len());
    for (i, a) in lista.iter().enumerate() {
        let Some(m) = a.as_object() else {
            return Err(error_proceso(format!(
                "areas[{i}] tiene que ser {{label, from, to}} o {{label, members}}"
            )));
        };
        let rotulo = m.get("label").map(valor_str).unwrap_or_default();
        let area = match (m.get("from"), m.get("to"), m.get("members")) {
            (Some(f), Some(t), None) => Area::Caja(
                par_proceso(f, &format!("areas[{i}].from"))?,
                par_proceso(t, &format!("areas[{i}].to"))?,
            ),
            (None, None, Some(Value::Array(ids))) if !ids.is_empty() => {
                Area::Miembros(ids.iter().map(texto_plano).collect())
            }
            (None, None, Some(_)) => {
                return Err(error_proceso(format!(
                    "areas[{i}].members tiene que ser una lista de ids"
                )))
            }
            (_, _, Some(_)) => {
                return Err(error_proceso(format!(
                    "areas[{i}]: from y to, o members (no los dos)"
                )))
            }
            _ => {
                return Err(error_proceso(format!(
                    "areas[{i}]: faltan from y to (o members)"
                )))
            }
        };
        salida.push((area, rotulo));
    }
    Ok(salida)
}

/// El área de cada miembro (por id), para que la disposición los deje juntos.
fn grupos_de(areas: &[(Area, String)]) -> HashMap<String, usize> {
    let mut grupos = HashMap::new();
    for (k, (a, _)) in areas.iter().enumerate() {
        if let Area::Miembros(ids) = a {
            for id in ids {
                grupos.entry(id.clone()).or_insert(k);
            }
        }
    }
    grupos
}

/// Las cajas de las áreas, en unidades: las dadas, y las de `members` envolviendo a sus
/// miembros (con su rótulo de abajo y lugar para el nombre del área arriba).
fn cajas_de_areas(
    areas: &[(Area, String)],
    equipos: &[Equipo],
    instrumentos: &[Instrumento],
) -> Result<Vec<(Punto, Punto, String)>, ErrorDiagrama> {
    let mut salida = Vec::with_capacity(areas.len());
    for (k, (a, rotulo)) in areas.iter().enumerate() {
        match a {
            Area::Caja(f, t) => salida.push((*f, *t, rotulo.clone())),
            Area::Miembros(ids) => {
                let mut c = (
                    f64::INFINITY,
                    f64::INFINITY,
                    f64::NEG_INFINITY,
                    f64::NEG_INFINITY,
                );
                for id in ids {
                    let (x0, y0, x1, y1) = if let Some(e) = equipos.iter().find(|e| &e.id == id) {
                        let abajo = if es_de_linea(e.kind) {
                            0.0
                        } else {
                            0.35 * (1 + e.nombre.len() + e.specs.len()) as f64 + 0.2
                        };
                        (
                            e.u.0 - e.tam.0 / 2.0,
                            e.u.1 - e.tam.1 / 2.0,
                            e.u.0 + e.tam.0 / 2.0,
                            e.u.1 + e.tam.1 / 2.0 + abajo,
                        )
                    } else if let Some(i) = instrumentos.iter().find(|i| &i.id == id) {
                        (i.u.0 - 0.45, i.u.1 - 0.45, i.u.0 + 0.45, i.u.1 + 0.45)
                    } else {
                        return Err(error_proceso(format!(
                            "areas[{k}].members: no hay un equipo ni un instrumento {id:?}"
                        )));
                    };
                    c = (c.0.min(x0), c.1.min(y0), c.2.max(x1), c.3.max(y1));
                }
                let margen_arriba = if rotulo.is_empty() { 0.7 } else { 1.25 };
                salida.push((
                    (c.0 - 0.65, c.1 - margen_arriba),
                    (c.2 + 0.65, c.3 + 0.5),
                    rotulo.clone(),
                ));
            }
        }
    }
    Ok(salida)
}

fn lineas_de(b: &Bloque) -> Result<Vec<Bloque>, ErrorDiagrama> {
    match b.get("lines") {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(l)) => l
            .iter()
            .enumerate()
            .map(|(i, v)| {
                v.as_object().cloned().ok_or_else(|| {
                    error_proceso(format!(
                        "lines[{i}] tiene que ser un diccionario {{from, to}}"
                    ))
                })
            })
            .collect(),
        Some(_) => Err(error_proceso("lines tiene que ser una lista")),
    }
}

/// Las posiciones de todos los equipos e instrumentos de un bloque `process`: las que trae y
/// las que elige la disposición automática para los que no tienen `at`. Con `todas`, se
/// recalculan también las que trae.
pub fn disponer(b: &Bloque, todas: bool) -> Result<Vec<Posicion>, ErrorDiagrama> {
    let mut equipos = leer_equipos(b)?;
    let mut instrumentos = leer_instrumentos(b)?;
    if todas {
        equipos.iter_mut().for_each(|e| e.fijo = false);
        instrumentos.iter_mut().for_each(|i| i.fijo = false);
    }
    let grupos = grupos_de(&leer_areas(b)?);
    completar_posiciones(&mut equipos, &mut instrumentos, &lineas_de(b)?, &grupos);
    let mut salida: Vec<Posicion> = equipos
        .iter()
        .enumerate()
        .map(|(k, e)| Posicion {
            lista: "equipment",
            indice: k,
            id: e.id.clone(),
            at: e.u,
            tam: tam_disposicion(e),
            automatica: !e.fijo,
        })
        .collect();
    salida.extend(instrumentos.iter().enumerate().map(|(k, i)| Posicion {
        lista: "instruments",
        indice: k,
        id: i.id.clone(),
        at: i.u,
        tam: (0.9, 0.9),
        automatica: !i.fijo,
    }));
    Ok(salida)
}

/// Las líneas (índices en `lines`) que hay que marcar con `route: auto` al escribir las
/// posiciones: las que se rutean distinto entre piezas ubicadas solas (rodeo o Z) y dejarían
/// de hacerlo con los `at` escritos. Con `todas`, como si ninguna pieza tuviera `at`.
pub fn rutas_automaticas(b: &Bloque, todas: bool) -> Result<Vec<usize>, ErrorDiagrama> {
    let mut b = b.clone();
    if todas {
        for lista in ["equipment", "instruments"] {
            if let Some(Value::Array(l)) = b.get_mut(lista) {
                l.iter_mut().filter_map(Value::as_object_mut).for_each(|e| {
                    e.remove("at");
                });
            }
        }
    }
    // Con `page`, en el área de la hoja (como al dibujar): la grilla cambia los recorridos.
    let area = if dibu_core::pide_pagina(&b) {
        let p = crate::pagina::medir(&b)?;
        Some((p.area.2, p.area.3))
    } else {
        None
    };
    for clave in ["title", "subtitle", "page"] {
        if area.is_some() {
            b.remove(clave);
        }
    }
    let mut marcas = Vec::new();
    let mut c = Lienzo::new(dibu_core::Paleta::para(true), String::new());
    c.ctx.area_pagina = area;
    dibujar_proceso(&mut c, &b, Some(&mut marcas))?;
    Ok(marcas)
}

// --------------------------------------------------------------------------- símbolos

struct Pluma {
    trazo: String,
    fondo: String,
}

impl Pluma {
    fn de(c: &Lienzo, ancho: f64) -> Self {
        Self {
            trazo: format!(
                r#"stroke="{}" stroke-width="{}""#,
                c.pal.stroke_main,
                fmt_num_clean(ancho)
            ),
            fondo: c.pal.background.to_string(),
        }
    }
}

fn camino(c: &mut Lienzo, d: &str, relleno: &str, p: &Pluma) {
    c.add(format!(r#"<path d="{d}" fill="{relleno}" {}/>"#, p.trazo));
}

fn circulo(c: &mut Lienzo, x: f64, y: f64, r: f64, p: &Pluma) {
    c.add(format!(
        r#"<circle cx="{x:.1}" cy="{y:.1}" r="{r:.1}" fill="{}" {}/>"#,
        p.fondo, p.trazo
    ));
}

/// Una válvula de dos vías horizontal (moño), centrada en (x, y), de ancho 2a.
fn monio(c: &mut Lienzo, x: f64, y: f64, a: f64, b: f64, p: &Pluma) {
    camino(
        c,
        &format!(
            "M {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} Z",
            x - a,
            y - b,
            x - a,
            y + b,
            x + a,
            y - b,
            x + a,
            y + b
        ),
        &p.fondo,
        p,
    );
}

fn dibujar_actuador(c: &mut Lienzo, e: &Equipo, a: f64, p: &Pluma) {
    let (x, y) = (e.x, e.y);
    let act = e
        .datos
        .get("actuator")
        .map(texto_plano)
        .unwrap_or_else(|| match e.kind {
            "motor_valve" => "motor".into(),
            "solenoid_valve" => "solenoid".into(),
            "control_valve" => "diaphragm".into(),
            _ => String::new(),
        });
    if act.is_empty() {
        return;
    }
    let (ax, ay, bx, by) = if e.vertical {
        (x, y, x + a * 1.6, y)
    } else {
        (x, y, x, y - a * 1.6)
    };
    camino(
        c,
        &format!("M {ax:.1} {ay:.1} L {bx:.1} {by:.1}"),
        "none",
        p,
    );
    match act.as_str() {
        "motor" => {
            let r = a * 0.65;
            let (cx, cy) = if e.vertical {
                (bx + r, by)
            } else {
                (bx, by - r)
            };
            circulo(c, cx, cy, r, p);
            c.t(
                cx,
                cy + r * 0.4,
                "M",
                r * 1.15,
                700,
                "textMain",
                "middle",
                SANS,
            );
        }
        "solenoid" => {
            let s = a * 1.1;
            let (rx, ry) = if e.vertical {
                (bx, by - s / 2.0)
            } else {
                (bx - s / 2.0, by - s)
            };
            c.add(format!(
                r#"<rect x="{rx:.1}" y="{ry:.1}" width="{s:.1}" height="{s:.1}" fill="{}" {}/>"#,
                p.fondo, p.trazo
            ));
            c.t(
                rx + s / 2.0,
                ry + s * 0.72,
                "S",
                s * 0.62,
                700,
                "textMain",
                "middle",
                SANS,
            );
        }
        "piston" => {
            let w_p = a * 1.2;
            let h_p = a * 0.9;
            let (rx, ry) = if e.vertical {
                (bx, by - w_p / 2.0)
            } else {
                (bx - w_p / 2.0, by - h_p)
            };
            let (rw, rh) = if e.vertical { (h_p, w_p) } else { (w_p, h_p) };
            c.add(format!(
                r#"<rect x="{rx:.1}" y="{ry:.1}" width="{rw:.1}" height="{rh:.1}" fill="{}" {}/>"#,
                p.fondo, p.trazo
            ));
            if e.vertical {
                camino(
                    c,
                    &format!(
                        "M {:.1} {ry:.1} L {:.1} {:.1}",
                        rx + rw * 0.5,
                        rx + rw * 0.5,
                        ry + rh
                    ),
                    "none",
                    p,
                );
            } else {
                camino(
                    c,
                    &format!(
                        "M {rx:.1} {:.1} L {:.1} {:.1}",
                        ry + rh * 0.5,
                        rx + rw,
                        ry + rh * 0.5
                    ),
                    "none",
                    p,
                );
            }
        }
        "manual" => {
            let hw = a * 0.9;
            if e.vertical {
                camino(
                    c,
                    &format!("M {bx:.1} {:.1} L {bx:.1} {:.1}", by - hw, by + hw),
                    "none",
                    p,
                );
            } else {
                camino(
                    c,
                    &format!("M {:.1} {by:.1} L {:.1} {by:.1}", bx - hw, bx + hw),
                    "none",
                    p,
                );
            }
        }
        _ => {
            // diaphragm (por defecto)
            let d = if e.vertical {
                format!(
                    "M {bx:.1} {:.1} A {:.1} {:.1} 0 0 1 {bx:.1} {:.1} Z",
                    by - a * 0.8,
                    a * 0.6,
                    a * 0.8,
                    by + a * 0.8
                )
            } else {
                format!(
                    "M {:.1} {by:.1} A {:.1} {:.1} 0 0 1 {:.1} {by:.1} Z",
                    bx - a * 0.8,
                    a * 0.8,
                    a * 0.6,
                    bx + a * 0.8
                )
            };
            camino(c, &d, &p.fondo, p);
        }
    }
}

fn dibujar_valvula(c: &mut Lienzo, e: &Equipo, p: &Pluma) {
    let (x, y) = (e.x, e.y);
    let largo = if e.vertical { e.h } else { e.w };
    let a = largo / 2.0;
    let b = a * 0.6;
    if e.kind == "safety_valve" {
        // Válvula de alivio: entra por abajo, sale a la derecha (o izquierda si direction: left), con el resorte arriba.
        let izq_out = e.datos.get("direction").map(texto_plano).as_deref() == Some("left");
        let dir = if izq_out { -1.0 } else { 1.0 };
        let s = e.w.max(e.h) / 2.0;
        camino(
            c,
            &format!(
                "M {:.1} {:.1} L {:.1} {:.1} L {x:.1} {y:.1} Z",
                x - s * 0.55,
                y + s,
                x + s * 0.55,
                y + s
            ),
            &p.fondo,
            p,
        );
        camino(
            c,
            &format!(
                "M {:.1} {:.1} L {:.1} {:.1} L {x:.1} {y:.1} Z",
                x + dir * s,
                y - s * 0.55,
                x + dir * s,
                y + s * 0.55
            ),
            &p.fondo,
            p,
        );
        let mut d = format!("M {x:.1} {y:.1} L {x:.1} {:.1}", y - s * 0.4);
        for k in 0..4 {
            let lado = if k % 2 == 0 { -1.0 } else { 1.0 };
            d.push_str(&format!(
                " L {:.1} {:.1}",
                x + lado * s * 0.3,
                y - s * 0.5 - k as f64 * s * 0.18
            ));
        }
        d.push_str(&format!(" L {x:.1} {:.1}", y - s * 1.3));
        camino(c, &d, "none", p);
        return;
    }
    if e.kind == "three_way_valve" {
        let s = e.w.max(e.h) / 2.0;
        let sb = s * 0.55;
        // Izquierda, derecha y abajo hacia el centro.
        camino(
            c,
            &format!(
                "M {:.1} {:.1} L {:.1} {:.1} L {x:.1} {y:.1} Z M {:.1} {:.1} L {:.1} {:.1} L {x:.1} {y:.1} Z M {:.1} {:.1} L {:.1} {:.1} L {x:.1} {y:.1} Z",
                x - s, y - sb, x - s, y + sb,
                x + s, y - sb, x + s, y + sb,
                x - sb, y + s, x + sb, y + s
            ),
            &p.fondo,
            p,
        );
        dibujar_actuador(c, e, s, p);
    } else {
        let giro = if e.vertical {
            format!(r#"<g transform="rotate(90 {x:.1} {y:.1})">"#)
        } else {
            String::new()
        };
        if e.vertical {
            c.add(giro);
        }
        monio(c, x, y, a, b, p);
        match e.kind {
            "globe_valve" => c.add(format!(
                r#"<circle cx="{x:.1}" cy="{y:.1}" r="{:.1}" fill="{}"/>"#,
                b * 0.35,
                c.pal.stroke_main
            )),
            "ball_valve" => circulo(c, x, y, b * 0.5, p),
            "butterfly_valve" => {
                camino(
                    c,
                    &format!("M {x:.1} {:.1} L {x:.1} {:.1}", y - b, y + b),
                    "none",
                    p,
                );
                c.add(format!(
                    r#"<circle cx="{x:.1}" cy="{y:.1}" r="{:.1}" fill="{}"/>"#,
                    b * 0.25,
                    c.pal.stroke_main
                ));
            }
            "check_valve" => {
                // La mitad de entrada rellena: el flujo va hacia la derecha.
                let negro = c.pal.stroke_main.to_string();
                camino(
                    c,
                    &format!(
                        "M {:.1} {:.1} L {:.1} {:.1} L {x:.1} {y:.1} Z",
                        x - a,
                        y - b,
                        x - a,
                        y + b
                    ),
                    &negro,
                    p,
                );
            }
            _ => {}
        }
        if e.vertical {
            c.add("</g>");
        }
        dibujar_actuador(c, e, a, p);
    }
    let mut extras: Vec<String> = Vec::new();
    if let Some(falla) = e.datos.get("fail").map(texto_plano) {
        let t = match falla.as_str() {
            "open" => "FO",
            "closed" => "FC",
            "last" => "FL",
            otro => otro,
        };
        extras.push(t.to_string());
    }
    if let Some(norm) = e.datos.get("normal").map(texto_plano) {
        let lower = norm.to_ascii_lowercase();
        let t = match lower.as_str() {
            "nc" => "NC",
            "no" => "NO",
            "lo" => "LO",
            "lc" => "LC",
            otro => otro,
        };
        extras.push(t.to_uppercase());
    }
    if !extras.is_empty() {
        let texto = extras.join(" / ");
        let (tx, ty) = if e.vertical {
            (x - a - 3.0, y + a + 10.0)
        } else if e.kind == "three_way_valve" {
            (x + a + 4.0, y + a + 8.0)
        } else {
            (x, y + b + 10.0)
        };
        c.t(tx, ty, &texto, 8.0, 700, "textSub", "middle", SANS);
    }
}

fn trazar_equipo(c: &mut Lienzo, e: &Equipo) -> Result<(), ErrorDiagrama> {
    let p = Pluma::de(c, 1.8);
    let fino = Pluma::de(c, 1.0);
    let (x, y, w, h) = (e.x, e.y, e.w, e.h);
    let (izq, der, arr, aba) = (x - w / 2.0, x + w / 2.0, y - h / 2.0, y + h / 2.0);
    match e.kind {
        "tank" => {
            let abierto = bool_opt(&e.datos, "open", false);
            let techo = if abierto { 0.0 } else { h * 0.12 };
            let d = if abierto {
                format!("M {izq:.1} {arr:.1} L {izq:.1} {aba:.1} L {der:.1} {aba:.1} L {der:.1} {arr:.1}")
            } else {
                format!("M {izq:.1} {:.1} L {izq:.1} {aba:.1} L {der:.1} {aba:.1} L {der:.1} {:.1} L {x:.1} {arr:.1} Z", arr + techo, arr + techo)
            };
            camino(c, &d, &p.fondo, &p);
            nivel(c, e, izq, der, arr + techo, aba)?;
        }
        "vessel" | "reactor" | "column" => {
            let horizontal = w > h;
            let (rx, ry) = if horizontal {
                ((h * 0.25).min(w / 2.0), h / 2.0)
            } else {
                (w / 2.0, (w * 0.25).min(h / 2.0))
            };
            if e.kind == "reactor" && bool_opt(&e.datos, "jacket", false) {
                let m = 6.0;
                c.add(format!(
                    r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{:.1}" ry="{:.1}" fill="{}" {}/>"#,
                    izq - m, y - h * 0.15, w + 2.0 * m, h * 0.65 + m, rx + m, ry + m, p.fondo, fino.trazo
                ));
            }
            c.add(format!(
                r#"<rect x="{izq:.1}" y="{arr:.1}" width="{w:.1}" height="{h:.1}" rx="{rx:.1}" ry="{ry:.1}" fill="{}" {}/>"#,
                p.fondo, p.trazo
            ));
            if e.kind == "column" {
                let (y0, y1) = (arr + ry, aba - ry);
                if bool_opt(&e.datos, "packed", false) {
                    // Dos lechos de relleno.
                    for (a, b) in [(0.12, 0.45), (0.55, 0.88)] {
                        let (ya, yb) = (y0 + (y1 - y0) * a, y0 + (y1 - y0) * b);
                        camino(c, &format!("M {izq:.1} {ya:.1} L {der:.1} {ya:.1} M {izq:.1} {yb:.1} L {der:.1} {yb:.1} M {izq:.1} {ya:.1} L {der:.1} {yb:.1} M {der:.1} {ya:.1} L {izq:.1} {yb:.1}"), "none", &fino);
                    }
                } else {
                    let defecto = ((y1 - y0) / 22.0).clamp(4.0, 30.0) as i64;
                    let n = match e.datos.get("trays") {
                        Some(v) => num_proceso(v, "trays")?.clamp(1.0, 80.0) as i64,
                        None => defecto,
                    };
                    for k in 1..=n {
                        let yk = y0 + k as f64 * (y1 - y0) / (n + 1) as f64;
                        let (xa, xb) = if k % 2 == 0 {
                            (izq, der - w * 0.25)
                        } else {
                            (izq + w * 0.25, der)
                        };
                        camino(
                            c,
                            &format!("M {xa:.1} {yk:.1} L {xb:.1} {yk:.1}"),
                            "none",
                            &fino,
                        );
                    }
                }
            }
            if e.kind == "reactor" && bool_opt(&e.datos, "agitator", true) {
                let r = (w * 0.12).clamp(7.0, 14.0);
                let ym = arr - r - 6.0;
                circulo(c, x, ym, r, &p);
                c.t(
                    x,
                    ym + r * 0.4,
                    "M",
                    r * 1.1,
                    700,
                    "textMain",
                    "middle",
                    SANS,
                );
                camino(
                    c,
                    &format!("M {x:.1} {:.1} L {x:.1} {:.1}", ym + r, y + h * 0.28),
                    "none",
                    &p,
                );
                let (pa, pb) = (w * 0.22, h * 0.06);
                camino(
                    c,
                    &format!(
                        "M {:.1} {:.1} L {:.1} {:.1} M {:.1} {:.1} L {:.1} {:.1}",
                        x - pa,
                        y + h * 0.28 - pb,
                        x + pa,
                        y + h * 0.28 + pb,
                        x - pa,
                        y + h * 0.28 + pb,
                        x + pa,
                        y + h * 0.28 - pb
                    ),
                    "none",
                    &p,
                );
            }
            if e.kind == "vessel" {
                if bool_opt(&e.datos, "boot", false) {
                    let bw = w * 0.22;
                    let bh = h * 0.35;
                    let bx = x + w * 0.28 - bw / 2.0;
                    c.add(format!(
                        r#"<rect x="{bx:.1}" y="{:.1}" width="{bw:.1}" height="{bh:.1}" rx="{:.1}" fill="{}" {}/>"#,
                        aba - 2.0,
                        bw * 0.3,
                        p.fondo,
                        p.trazo
                    ));
                }
                nivel(c, e, izq + rx * 0.3, der - rx * 0.3, arr + ry, aba - ry)?;
            }
        }
        "separator_3phase" => {
            let rx = (h * 0.25).min(w / 2.0);
            let ry = h / 2.0;
            // Bota de agua abajo a la derecha.
            let bw = w * 0.16;
            let bh = h * 0.38;
            let bx = x + w * 0.28 - bw / 2.0;
            c.add(format!(
                r#"<rect x="{bx:.1}" y="{:.1}" width="{bw:.1}" height="{bh:.1}" rx="{:.1}" fill="{}" {}/>"#,
                aba - 2.0,
                bw * 0.3,
                p.fondo,
                p.trazo
            ));
            // Carcasa horizontal.
            c.add(format!(
                r#"<rect x="{izq:.1}" y="{arr:.1}" width="{w:.1}" height="{h:.1}" rx="{rx:.1}" ry="{ry:.1}" fill="{}" {}/>"#,
                p.fondo, p.trazo
            ));
            // Vertedero interno y deflector de entrada.
            let x_weir = x + w * 0.16;
            camino(
                c,
                &format!("M {x_weir:.1} {aba:.1} L {x_weir:.1} {:.1}", y - h * 0.05),
                "none",
                &fino,
            );
            let x_baffle = izq + w * 0.14;
            camino(
                c,
                &format!(
                    "M {x_baffle:.1} {:.1} L {x_baffle:.1} {:.1}",
                    y - h * 0.28,
                    y + h * 0.28
                ),
                "none",
                &fino,
            );
            nivel(
                c,
                e,
                izq + rx * 0.3,
                x_weir - 3.0,
                arr + ry * 0.3,
                aba - 2.0,
            )?;
        }
        "cooling_tower" => {
            // Perfil de torre con ventilador arriba y relleno en cruz.
            let top_in = w * 0.16;
            let neck_y = arr + h * 0.26;
            let basin_y = aba - h * 0.16;
            camino(
                c,
                &format!(
                    "M {:.1} {arr:.1} L {:.1} {arr:.1} L {:.1} {neck_y:.1} L {der:.1} {aba:.1} L {izq:.1} {aba:.1} L {:.1} {neck_y:.1} Z",
                    izq + top_in,
                    der - top_in,
                    der - top_in * 0.5,
                    izq + top_in * 0.5
                ),
                &p.fondo,
                &p,
            );
            // Nivel pileta inferior y relleno en cruz.
            camino(
                c,
                &format!(
                    "M {izq:.1} {basin_y:.1} L {der:.1} {basin_y:.1} M {:.1} {:.1} L {:.1} {:.1} M {:.1} {:.1} L {:.1} {:.1}",
                    izq + w * 0.16, neck_y + h * 0.08, der - w * 0.16, basin_y - h * 0.06,
                    der - w * 0.16, neck_y + h * 0.08, izq + w * 0.16, basin_y - h * 0.06
                ),
                "none",
                &fino,
            );
            // Aspas del ventilador arriba.
            camino(
                c,
                &format!(
                    "M {:.1} {:.1} L {:.1} {:.1}",
                    izq + top_in + 4.0,
                    arr + h * 0.12,
                    der - top_in - 4.0,
                    arr + h * 0.12
                ),
                "none",
                &fino,
            );
        }
        "dryer" | "adsorber" => {
            let (rx, ry) = (w / 2.0, (w * 0.25).min(h / 2.0));
            c.add(format!(
                r#"<rect x="{izq:.1}" y="{arr:.1}" width="{w:.1}" height="{h:.1}" rx="{rx:.1}" ry="{ry:.1}" fill="{}" {}/>"#,
                p.fondo, p.trazo
            ));
            let (y0, y1) = (arr + ry + h * 0.08, aba - ry - h * 0.08);
            c.add(format!(
                r#"<path d="M {izq:.1} {y0:.1} L {der:.1} {y0:.1} M {izq:.1} {y1:.1} L {der:.1} {y1:.1}" {} stroke-dasharray="4 2"/>"#,
                fino.trazo
            ));
            // Malla de lecho adsorbente.
            let ym = (y0 + y1) / 2.0;
            camino(
                c,
                &format!("M {izq:.1} {y0:.1} L {der:.1} {ym:.1} L {izq:.1} {y1:.1} M {der:.1} {y0:.1} L {izq:.1} {ym:.1} L {der:.1} {y1:.1}"),
                "none",
                &fino,
            );
        }
        "flare" => {
            let tw = (w * 0.26).max(6.0);
            let tip_y = arr + h * 0.24;
            // Chimenea vertical.
            camino(
                c,
                &format!(
                    "M {:.1} {aba:.1} L {:.1} {tip_y:.1} L {:.1} {tip_y:.1} L {:.1} {aba:.1} Z",
                    x - tw * 0.65,
                    x - tw * 0.45,
                    x + tw * 0.45,
                    x + tw * 0.65
                ),
                &p.fondo,
                &p,
            );
            // Llama en la punta.
            camino(
                c,
                &format!(
                    "M {:.1} {tip_y:.1} Q {:.1} {:.1} {x:.1} {arr:.1} Q {:.1} {:.1} {:.1} {tip_y:.1}",
                    x - tw * 0.5,
                    x - tw * 0.9,
                    arr + h * 0.12,
                    x + tw * 0.9,
                    arr + h * 0.12,
                    x + tw * 0.5
                ),
                &p.fondo,
                &p,
            );
        }
        "pump" => {
            let r = w / 2.0;
            camino(
                c,
                &format!(
                    "M {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} Z",
                    x - r * 0.75,
                    aba + r * 0.3,
                    x - r * 0.35,
                    y + r * 0.6,
                    x - r * 0.95,
                    aba + r * 0.3
                ),
                "none",
                &p,
            );
            camino(
                c,
                &format!(
                    "M {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} Z",
                    x + r * 0.75,
                    aba + r * 0.3,
                    x + r * 0.35,
                    y + r * 0.6,
                    x + r * 0.95,
                    aba + r * 0.3
                ),
                "none",
                &p,
            );
            circulo(c, x, y, r, &p);
            camino(
                c,
                &format!("M {x:.1} {arr:.1} L {:.1} {arr:.1}", x + w * 0.55),
                "none",
                &p,
            );
            // El rodete: un triángulo que apunta a la descarga.
            camino(
                c,
                &format!(
                    "M {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1}",
                    x - r * 0.5,
                    y - r * 0.6,
                    x + r * 0.7,
                    y,
                    x - r * 0.5,
                    y + r * 0.6
                ),
                "none",
                &fino,
            );
        }
        "compressor" => {
            let r = w / 2.0;
            let sub = e.datos.get("subtype").map(texto_plano).unwrap_or_default();
            match sub.as_str() {
                "reciprocating" => {
                    c.add(format!(
                        r#"<rect x="{izq:.1}" y="{arr:.1}" width="{w:.1}" height="{h:.1}" fill="{}" {}/>"#,
                        p.fondo, p.trazo
                    ));
                    // Pistón y vástago interno.
                    camino(
                        c,
                        &format!(
                            "M {izq:.1} {y:.1} L {:.1} {y:.1} M {:.1} {:.1} L {:.1} {:.1}",
                            x + w * 0.08,
                            x + w * 0.08,
                            arr + h * 0.22,
                            x + w * 0.08,
                            aba - h * 0.22
                        ),
                        "none",
                        &p,
                    );
                }
                "screw" => {
                    circulo(c, x, y, r, &p);
                    circulo(c, x - r * 0.28, y, r * 0.42, &fino);
                    circulo(c, x + r * 0.28, y, r * 0.42, &fino);
                }
                _ => {
                    circulo(c, x, y, r, &p);
                    camino(
                        c,
                        &format!(
                            "M {:.1} {:.1} L {:.1} {:.1} M {:.1} {:.1} L {:.1} {:.1}",
                            x - r * 0.7,
                            y - r * 0.7,
                            x + r * 0.7,
                            y - r * 0.35,
                            x - r * 0.7,
                            y + r * 0.7,
                            x + r * 0.7,
                            y + r * 0.35
                        ),
                        "none",
                        &p,
                    );
                }
            }
        }
        "blower" => {
            let r = w / 2.0;
            circulo(c, x, y, r, &p);
            for k in 0..3 {
                let ang = k as f64 * std::f64::consts::TAU / 3.0 - std::f64::consts::FRAC_PI_2;
                let (cx, cy) = (x + ang.cos() * r * 0.45, y + ang.sin() * r * 0.45);
                c.add(format!(r#"<ellipse cx="{cx:.1}" cy="{cy:.1}" rx="{:.1}" ry="{:.1}" transform="rotate({:.1} {cx:.1} {cy:.1})" fill="none" {}/>"#, r * 0.42, r * 0.16, ang.to_degrees(), fino.trazo));
            }
        }
        "heat_exchanger" => {
            let canal = w * 0.16;
            let rr = h / 2.0;
            if e.datos.get("tubeSide").map(texto_plano).as_deref() == Some("right") {
                camino(c, &format!("M {der:.1} {arr:.1} L {:.1} {arr:.1} A {rr:.1} {rr:.1} 0 0 0 {:.1} {aba:.1} L {der:.1} {aba:.1} Z", izq + rr, izq + rr), &p.fondo, &p);
                camino(
                    c,
                    &format!(
                        "M {:.1} {arr:.1} L {:.1} {aba:.1} M {der:.1} {y:.1} L {:.1} {y:.1}",
                        der - canal,
                        der - canal,
                        der - canal
                    ),
                    "none",
                    &p,
                );
                let (ya, yb) = (y - h * 0.22, y + h * 0.22);
                let xt = izq + rr * 0.9;
                camino(c, &format!("M {:.1} {ya:.1} L {xt:.1} {ya:.1} A {:.1} {:.1} 0 0 0 {xt:.1} {yb:.1} L {:.1} {yb:.1}", der - canal, h * 0.22, h * 0.22, der - canal), "none", &fino);
            } else {
                camino(c, &format!("M {izq:.1} {arr:.1} L {:.1} {arr:.1} A {rr:.1} {rr:.1} 0 0 1 {:.1} {aba:.1} L {izq:.1} {aba:.1} Z", der - rr, der - rr), &p.fondo, &p);
                camino(
                    c,
                    &format!(
                        "M {:.1} {arr:.1} L {:.1} {aba:.1} M {izq:.1} {y:.1} L {:.1} {y:.1}",
                        izq + canal,
                        izq + canal,
                        izq + canal
                    ),
                    "none",
                    &p,
                );
                let (ya, yb) = (y - h * 0.22, y + h * 0.22);
                let xt = der - rr * 0.9;
                camino(c, &format!("M {:.1} {ya:.1} L {xt:.1} {ya:.1} A {:.1} {:.1} 0 0 1 {xt:.1} {yb:.1} L {:.1} {yb:.1}", izq + canal, h * 0.22, h * 0.22, izq + canal), "none", &fino);
            }
        }
        "reboiler" => {
            let estilo = e.datos.get("style").map(texto_plano).unwrap_or_default();
            if estilo == "thermosiphon" {
                let rr = h / 2.0;
                camino(c, &format!("M {izq:.1} {arr:.1} L {:.1} {arr:.1} A {rr:.1} {rr:.1} 0 0 1 {:.1} {aba:.1} L {izq:.1} {aba:.1} Z", der - rr, der - rr), &p.fondo, &p);
                camino(
                    c,
                    &format!(
                        "M {:.1} {y:.1} L {:.1} {y:.1} M {:.1} {:.1} L {:.1} {:.1}",
                        izq + w * 0.18,
                        der - rr * 0.8,
                        izq + w * 0.18,
                        y - h * 0.22,
                        der - rr * 0.8,
                        y - h * 0.22
                    ),
                    "none",
                    &fino,
                );
            } else {
                // Kettle reboiler: cuello angosto a la izquierda expandido a cuerpo mayor con vertedero.
                let cuello_h = h * 0.56;
                let cuello_arr = aba - cuello_h;
                let x_exp = izq + w * 0.24;
                let rr = h * 0.42;
                camino(
                    c,
                    &format!(
                        "M {izq:.1} {cuello_arr:.1} L {x_exp:.1} {cuello_arr:.1} L {:.1} {arr:.1} L {:.1} {arr:.1} A {rr:.1} {rr:.1} 0 0 1 {:.1} {aba:.1} L {izq:.1} {aba:.1} Z",
                        x_exp + w * 0.1,
                        der - rr,
                        der - rr
                    ),
                    &p.fondo,
                    &p,
                );
                // Haz de tubos en U y vertedero.
                let ya = cuello_arr + cuello_h * 0.28;
                let yb = aba - cuello_h * 0.28;
                let xt = der - w * 0.34;
                camino(
                    c,
                    &format!(
                        "M {izq:.1} {ya:.1} L {xt:.1} {ya:.1} A {:.1} {:.1} 0 0 1 {xt:.1} {yb:.1} L {izq:.1} {yb:.1}",
                        (yb - ya) / 2.0,
                        (yb - ya) / 2.0
                    ),
                    "none",
                    &fino,
                );
                let x_weir = der - w * 0.22;
                camino(
                    c,
                    &format!("M {x_weir:.1} {aba:.1} L {x_weir:.1} {:.1}", y - h * 0.05),
                    "none",
                    &fino,
                );
            }
        }
        "exchanger" => {
            let r = w / 2.0;
            circulo(c, x, y, r, &p);
            camino(c, &format!("M {:.1} {y:.1} L {:.1} {y:.1} L {:.1} {:.1} L {:.1} {:.1} L {:.1} {y:.1} L {:.1} {y:.1}", x - r, x - r * 0.5, x - r * 0.25, y - r * 0.45, x + r * 0.25, y + r * 0.45, x + r * 0.5, x + r), "none", &p);
        }
        "air_cooler" => {
            c.add(format!(
                r#"<rect x="{izq:.1}" y="{arr:.1}" width="{w:.1}" height="{h:.1}" fill="{}" {}/>"#,
                p.fondo, p.trazo
            ));
            let n = 6;
            let mut d = format!("M {:.1} {y:.1}", izq + w * 0.06);
            for k in 0..n {
                let xk = izq + w * 0.06 + (k as f64 + 0.5) * w * 0.88 / n as f64;
                let yk = if k % 2 == 0 {
                    arr + h * 0.2
                } else {
                    aba - h * 0.2
                };
                d.push_str(&format!(" L {xk:.1} {yk:.1}"));
            }
            d.push_str(&format!(" L {:.1} {y:.1}", der - w * 0.06));
            camino(c, &d, "none", &fino);
            let r = h * 0.4;
            let yf = aba + r + 2.0;
            circulo(c, x, yf, r, &fino);
            camino(
                c,
                &format!(
                    "M {:.1} {:.1} L {:.1} {:.1} M {:.1} {:.1} L {:.1} {:.1}",
                    x - r * 0.7,
                    yf - r * 0.7,
                    x + r * 0.7,
                    yf + r * 0.7,
                    x - r * 0.7,
                    yf + r * 0.7,
                    x + r * 0.7,
                    yf - r * 0.7
                ),
                "none",
                &fino,
            );
        }
        "furnace" => {
            let cw = w * 0.26;
            let ch = h * 0.25;
            c.add(format!(
                r#"<rect x="{:.1}" y="{:.1}" width="{cw:.1}" height="{ch:.1}" fill="{}" {}/>"#,
                x - cw / 2.0,
                arr - ch,
                p.fondo,
                p.trazo
            ));
            camino(c, &format!("M {izq:.1} {aba:.1} L {izq:.1} {:.1} L {:.1} {arr:.1} L {:.1} {arr:.1} L {der:.1} {:.1} L {der:.1} {aba:.1} Z", arr + h * 0.18, x - cw / 2.0, x + cw / 2.0, arr + h * 0.18), &p.fondo, &p);
            // Serpentín de la carga.
            let mut d = format!("M {izq:.1} {:.1}", y + h * 0.25);
            let n = 5;
            for k in 0..=n {
                let yk = y + h * 0.25 - k as f64 * h * 0.08;
                let (xa, xb) = (izq + w * 0.2, der - w * 0.2);
                if k % 2 == 0 {
                    d.push_str(&format!(" L {xb:.1} {yk:.1}"));
                } else {
                    d.push_str(&format!(" L {xa:.1} {yk:.1}"));
                }
            }
            d.push_str(&format!(
                " L {der:.1} {:.1}",
                y + h * 0.25 - n as f64 * h * 0.08
            ));
            camino(c, &d, "none", &fino);
            // Quemadores.
            for k in [-1.0, 0.0, 1.0] {
                let xq = x + k * w * 0.25;
                camino(
                    c,
                    &format!(
                        "M {:.1} {aba:.1} Q {:.1} {:.1} {xq:.1} {:.1} Q {:.1} {:.1} {:.1} {aba:.1}",
                        xq - w * 0.06,
                        xq - w * 0.08,
                        aba - h * 0.08,
                        aba - h * 0.16,
                        xq + w * 0.08,
                        aba - h * 0.08,
                        xq + w * 0.06
                    ),
                    "none",
                    &fino,
                );
            }
        }
        "filter" => {
            c.add(format!(
                r#"<rect x="{izq:.1}" y="{arr:.1}" width="{w:.1}" height="{h:.1}" fill="{}" {}/>"#,
                p.fondo, p.trazo
            ));
            c.add(format!(
                r#"<path d="M {izq:.1} {arr:.1} L {der:.1} {aba:.1}" {} stroke-dasharray="5 3"/>"#,
                fino.trazo
            ));
        }
        "cyclone" => {
            let alto_cil = h * 0.38;
            let salida = w * 0.18;
            camino(c, &format!("M {izq:.1} {arr:.1} L {der:.1} {arr:.1} L {der:.1} {:.1} L {:.1} {aba:.1} L {:.1} {aba:.1} L {izq:.1} {:.1} Z", arr + alto_cil, x + salida / 2.0, x - salida / 2.0, arr + alto_cil), &p.fondo, &p);
            let tubo = w * 0.22;
            camino(
                c,
                &format!(
                    "M {:.1} {:.1} L {:.1} {:.1} M {:.1} {:.1} L {:.1} {:.1}",
                    x - tubo / 2.0,
                    arr - h * 0.12,
                    x - tubo / 2.0,
                    arr + alto_cil * 0.7,
                    x + tubo / 2.0,
                    arr - h * 0.12,
                    x + tubo / 2.0,
                    arr + alto_cil * 0.7
                ),
                "none",
                &p,
            );
        }
        "mixer" => {
            c.add(format!(
                r#"<rect x="{izq:.1}" y="{arr:.1}" width="{w:.1}" height="{h:.1}" fill="{}" {}/>"#,
                p.fondo, p.trazo
            ));
            let n = 5;
            let mut d = String::new();
            for k in 0..n {
                let xa = izq + k as f64 * w / n as f64;
                let xb = xa + w / n as f64;
                d.push_str(&format!(
                    "M {xa:.1} {arr:.1} L {xb:.1} {aba:.1} M {xa:.1} {aba:.1} L {xb:.1} {arr:.1} "
                ));
            }
            camino(c, d.trim_end(), "none", &fino);
        }
        "silo" => {
            let cono = h * 0.3;
            let boca = w * 0.22;
            camino(c, &format!("M {izq:.1} {arr:.1} L {der:.1} {arr:.1} L {der:.1} {:.1} L {:.1} {aba:.1} L {:.1} {aba:.1} L {izq:.1} {:.1} Z", aba - cono, x + boca / 2.0, x - boca / 2.0, aba - cono), &p.fondo, &p);
            nivel(c, e, izq, der, arr, aba - cono)?;
        }
        "conveyor" => {
            let r = h / 2.0;
            circulo(c, izq + r, y, r, &p);
            circulo(c, der - r, y, r, &p);
            camino(
                c,
                &format!(
                    "M {:.1} {arr:.1} L {:.1} {arr:.1} M {:.1} {aba:.1} L {:.1} {aba:.1}",
                    izq + r,
                    der - r,
                    izq + r,
                    der - r
                ),
                "none",
                &p,
            );
        }
        "motor" => {
            let r = w / 2.0;
            circulo(c, x, y, r, &p);
            c.t(
                x,
                y + r * 0.4,
                "M",
                r * 1.1,
                700,
                "textMain",
                "middle",
                SANS,
            );
        }
        "orifice" => {
            if e.vertical {
                camino(
                    c,
                    &format!(
                        "M {izq:.1} {:.1} L {der:.1} {:.1} M {izq:.1} {:.1} L {der:.1} {:.1}",
                        y - 2.5,
                        y - 2.5,
                        y + 2.5,
                        y + 2.5
                    ),
                    "none",
                    &p,
                );
            } else {
                camino(
                    c,
                    &format!(
                        "M {:.1} {arr:.1} L {:.1} {aba:.1} M {:.1} {arr:.1} L {:.1} {aba:.1}",
                        x - 2.5,
                        x - 2.5,
                        x + 2.5,
                        x + 2.5
                    ),
                    "none",
                    &p,
                );
            }
        }
        "flow_meter" => {
            let r = w.min(h) / 2.0;
            let estilo = e.datos.get("style").map(texto_plano).unwrap_or_default();
            c.add(format!(
                r#"<rect x="{izq:.1}" y="{arr:.1}" width="{w:.1}" height="{h:.1}" fill="{}" {}/>"#,
                p.fondo, p.trazo
            ));
            match estilo.as_str() {
                "coriolis" => {
                    camino(
                        c,
                        &format!("M {izq:.1} {y:.1} Q {x:.1} {:.1} {der:.1} {y:.1} M {izq:.1} {y:.1} Q {x:.1} {:.1} {der:.1} {y:.1}", arr + h * 0.1, aba - h * 0.1),
                        "none",
                        &fino,
                    );
                }
                "turbine" => {
                    circulo(c, x, y, r * 0.65, &fino);
                    camino(
                        c,
                        &format!(
                            "M {:.1} {:.1} L {:.1} {:.1} M {:.1} {:.1} L {:.1} {:.1}",
                            x - r * 0.45,
                            y - r * 0.45,
                            x + r * 0.45,
                            y + r * 0.45,
                            x - r * 0.45,
                            y + r * 0.45,
                            x + r * 0.45,
                            y - r * 0.45
                        ),
                        "none",
                        &fino,
                    );
                }
                "vortex" => {
                    camino(
                        c,
                        &format!(
                            "M {:.1} {:.1} L {:.1} {:.1} L {:.1} {y:.1} Z",
                            x - r * 0.4,
                            y - r * 0.45,
                            x - r * 0.4,
                            y + r * 0.45,
                            x + r * 0.2
                        ),
                        &p.fondo,
                        &fino,
                    );
                }
                _ => {
                    // ultrasonic (por defecto): dos haces diagonales cruzados.
                    camino(
                        c,
                        &format!(
                            "M {:.1} {:.1} L {:.1} {:.1} M {:.1} {:.1} L {:.1} {:.1}",
                            izq + 3.0,
                            arr + 3.0,
                            der - 3.0,
                            aba - 3.0,
                            izq + 3.0,
                            aba - 3.0,
                            der - 3.0,
                            arr + 3.0
                        ),
                        "none",
                        &fino,
                    );
                }
            }
        }
        "analyzer" => {
            c.add(format!(
                r#"<rect x="{izq:.1}" y="{arr:.1}" width="{w:.1}" height="{h:.1}" fill="{}" {}/>"#,
                p.fondo, p.trazo
            ));
            c.t(x, y + 3.5, "AT", 9.0, 700, "textMain", "middle", SANS);
        }
        "steam_trap" => {
            let r = w / 2.0;
            circulo(c, x, y, r, &p);
            c.t(
                x,
                y + r * 0.4,
                "T",
                r * 1.1,
                700,
                "textMain",
                "middle",
                SANS,
            );
        }
        "rupture_disk" => {
            camino(
                c,
                &format!(
                    "M {izq:.1} {arr:.1} L {izq:.1} {aba:.1} M {der:.1} {arr:.1} L {der:.1} {aba:.1} M {izq:.1} {arr:.1} L {x:.1} {y:.1} L {der:.1} {arr:.1} M {izq:.1} {aba:.1} L {x:.1} {y:.1} L {der:.1} {aba:.1}"
                ),
                "none",
                &p,
            );
        }
        "reducer" => {
            camino(
                c,
                &format!(
                    "M {izq:.1} {arr:.1} L {der:.1} {:.1} L {der:.1} {:.1} L {izq:.1} {aba:.1} Z",
                    y - h * 0.25,
                    y + h * 0.25
                ),
                &p.fondo,
                &p,
            );
        }
        "spectacle_blind" => {
            let r = (w * 0.42).max(4.5);
            let cerrado = bool_opt(&e.datos, "closed", false);
            let negro = c.pal.stroke_main.to_string();
            let (fill_top, fill_bot) = if cerrado {
                (p.fondo.as_str(), negro.as_str())
            } else {
                (negro.as_str(), p.fondo.as_str())
            };
            c.add(format!(
                r#"<circle cx="{x:.1}" cy="{:.1}" r="{r:.1}" fill="{fill_top}" {}/>"#,
                y - r * 1.15,
                p.trazo
            ));
            c.add(format!(
                r#"<circle cx="{x:.1}" cy="{:.1}" r="{r:.1}" fill="{fill_bot}" {}/>"#,
                y + r * 1.15,
                p.trazo
            ));
            camino(
                c,
                &format!("M {x:.1} {:.1} L {x:.1} {:.1}", y - r * 0.15, y + r * 0.15),
                "none",
                &p,
            );
        }
        "offpage" | "offpage_in" | "offpage_out" => {
            let izquierda = e.datos.get("direction").map(texto_plano).as_deref() == Some("left");
            let punta = h * 0.6;
            let d = if izquierda {
                format!("M {izq:.1} {y:.1} L {:.1} {arr:.1} L {der:.1} {arr:.1} L {der:.1} {aba:.1} L {:.1} {aba:.1} Z", izq + punta, izq + punta)
            } else {
                format!("M {izq:.1} {arr:.1} L {:.1} {arr:.1} L {der:.1} {y:.1} L {:.1} {aba:.1} L {izq:.1} {aba:.1} Z", der - punta, der - punta)
            };
            camino(c, &d, &p.fondo, &p);
            let t = e
                .datos
                .get("label")
                .map(valor_str)
                .unwrap_or_else(|| e.tag.clone());
            let xm = if izquierda {
                x + punta / 4.0
            } else {
                x - punta / 4.0
            };
            c.t(xm, y + 3.5, &t, 9.0, 700, "textMain", "middle", SANS);
        }
        "node" => {
            c.punto(x, y, "strokeMain", 3.2);
        }
        k if VALVULAS.contains(&k) => dibujar_valvula(c, e, &p),
        _ => {}
    }
    Ok(())
}

/// La línea de nivel (`level`, de 0 a 1) de un tanque, recipiente o silo, con su triángulo.
fn nivel(
    c: &mut Lienzo,
    e: &Equipo,
    izq: f64,
    der: f64,
    arr: f64,
    aba: f64,
) -> Result<(), ErrorDiagrama> {
    let Some(v) = e.datos.get("level").filter(|v| !v.is_null()) else {
        return Ok(());
    };
    let lv = num_proceso(v, &format!("{}.level", e.id))?;
    if !(0.0..=1.0).contains(&lv) {
        return Err(error_proceso(format!(
            "{}.level: tiene que estar entre 0 y 1",
            e.id
        )));
    }
    let yl = aba - lv * (aba - arr);
    c.linea(izq + 4.0, yl, der - 4.0, yl, "strokeSub", 1.0, None, "6 3");
    let xt = der - 12.0;
    c.add(format!(
        r#"<path d="M {:.1} {:.1} L {:.1} {:.1} L {xt:.1} {yl:.1} Z" fill="none" stroke="{}" stroke-width="1"/>"#,
        xt - 5.0,
        yl - 7.0,
        xt + 5.0,
        yl - 7.0,
        c.pal.stroke_sub
    ));
    Ok(())
}

fn trazar_instrumento(c: &mut Lienzo, i: &Instrumento) {
    let (x, y, r) = (i.x, i.y, i.r);
    let p = Pluma::de(c, 1.4);
    match i.ubicacion {
        "dcs" | "plc" => {
            c.add(format!(
                r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" fill="{}" {}/>"#,
                x - r,
                y - r,
                2.0 * r,
                2.0 * r,
                p.fondo,
                p.trazo
            ));
            if i.ubicacion == "plc" {
                camino(
                    c,
                    &format!(
                        "M {x:.1} {:.1} L {:.1} {y:.1} L {x:.1} {:.1} L {:.1} {y:.1} Z",
                        y - r,
                        x + r,
                        y + r,
                        x - r
                    ),
                    &p.fondo,
                    &p,
                );
            } else {
                circulo(c, x, y, r, &p);
            }
        }
        "computer" => {
            let mut d = String::from("M");
            for k in 0..6 {
                let ang = k as f64 * std::f64::consts::TAU / 6.0;
                d.push_str(&format!(
                    " {:.1} {:.1}",
                    x + r * ang.cos(),
                    y + r * ang.sin()
                ));
                if k < 5 {
                    d.push_str(" L");
                }
            }
            d.push_str(" Z");
            camino(c, &d, &p.fondo, &p);
        }
        "interlock" => {
            camino(
                c,
                &format!(
                    "M {x:.1} {:.1} L {:.1} {y:.1} L {x:.1} {:.1} L {:.1} {y:.1} Z",
                    y - r * 1.15,
                    x + r * 1.15,
                    y + r * 1.15,
                    x - r * 1.15
                ),
                &p.fondo,
                &p,
            );
        }
        _ => circulo(c, x, y, r, &p),
    }
    match i.ubicacion {
        "panel" | "dcs" | "computer" => c.linea(x - r, y, x + r, y, "strokeMain", 1.1, None, ""),
        "panel_back" => c.linea(x - r, y, x + r, y, "strokeMain", 1.1, None, "3 2"),
        _ => {}
    }
    let (letras, num) = partir_tag(&i.tag);
    let tam_num = |s: &str| -> f64 {
        let n = s.chars().count();
        if n >= 7 {
            5.8
        } else if n >= 5 {
            6.5
        } else {
            8.0
        }
    };
    if i.en_blanco {
        c.vacio(x - r * 0.6, x + r * 0.6, y - 3.0);
        c.vacio(x - r * 0.6, x + r * 0.6, y + r * 0.62);
    } else if i.ubicacion == "interlock" {
        if num.is_empty() {
            let tam = if letras.chars().count() >= 4 {
                7.5
            } else {
                9.0
            };
            c.t(x, y + 3.0, &letras, tam, 700, "textMain", "middle", SANS);
        } else {
            let tam_l = if letras.chars().count() >= 4 {
                7.2
            } else {
                8.5
            };
            let tam_n = (tam_num(&num) - 0.5).max(5.5);
            c.t(x, y - 1.8, &letras, tam_l, 700, "textMain", "middle", SANS);
            c.t(
                x,
                y + r * 0.58,
                &num,
                tam_n,
                400,
                "textMain",
                "middle",
                SANS,
            );
        }
    } else {
        let tam = if letras.chars().count() > 3 { 7.5 } else { 9.0 };
        c.t(x, y - 2.5, &letras, tam, 700, "textMain", "middle", SANS);
        c.t(
            x,
            y + r * 0.62,
            &num,
            tam_num(&num),
            400,
            "textMain",
            "middle",
            SANS,
        );
    }
    if i.sil.is_some() || i.voting.is_some() {
        let mut partes = Vec::new();
        if let Some(s) = i.sil {
            partes.push(format!("SIL {s}"));
        }
        if let Some(v) = &i.voting {
            partes.push(v.clone());
        }
        let badge = partes.join(" ");
        let bw = ancho_texto(&badge, 7.0) + 6.0;
        let bh = 11.0;
        let bx = x - bw / 2.0;
        let by = y + r + 3.0;
        c.add(format!(
            r#"<rect x="{bx:.1}" y="{by:.1}" width="{bw:.1}" height="{bh:.1}" rx="2" fill="{}" stroke="{}" stroke-width="0.9"/>"#,
            c.pal.fill_header, c.pal.stroke_main
        ));
        c.t(x, by + 8.2, &badge, 7.0, 700, "textMain", "middle", MONO);
    }
}

fn partir_tag(tag: &str) -> (String, String) {
    if let Some((a, b)) = tag.split_once([' ', '-']) {
        return (a.to_string(), b.trim().to_string());
    }
    let l: String = tag.chars().take_while(|ch| !ch.is_ascii_digit()).collect();
    let n = tag[l.len()..].to_string();
    (l, n)
}

// --------------------------------------------------------------------------- líneas

/// Un extremo de una línea: el punto, la dirección del puerto (si tiene) y la pieza (si no tiene
/// puerto, el punto se ajusta al borde al final).
#[derive(Clone, Copy)]
enum Pieza<'a> {
    Equipo(&'a Equipo),
    Instrumento(&'a Instrumento),
}

impl Pieza<'_> {
    /// La caja (x0, y0, x1, y1) en px.
    fn id(&self) -> &str {
        match self {
            Pieza::Equipo(e) => &e.id,
            Pieza::Instrumento(i) => &i.id,
        }
    }

    fn caja(&self) -> (f64, f64, f64, f64) {
        match self {
            Pieza::Equipo(e) => (
                e.x - e.w / 2.0,
                e.y - e.h / 2.0,
                e.x + e.w / 2.0,
                e.y + e.h / 2.0,
            ),
            Pieza::Instrumento(i) => (i.x - i.r, i.y - i.r, i.x + i.r, i.y + i.r),
        }
    }

    /// Si la ubicó la disposición automática.
    fn automatica(&self) -> bool {
        match self {
            Pieza::Equipo(e) => !e.fijo,
            Pieza::Instrumento(i) => !i.fijo,
        }
    }

    fn borde(&self, hacia: Punto) -> Punto {
        match self {
            Pieza::Equipo(e) => e.borde(hacia),
            Pieza::Instrumento(i) => i.borde(hacia),
        }
    }
}

struct Extremo<'a> {
    punto: Punto,
    dir: Option<Dir>,
    pieza: Option<Pieza<'a>>,
}

/// `"P-101.discharge"` en id y puerto. El id termina en el primer punto que deja un id
/// conocido (un puerto puede llevar decimales, como `n@0.25`, y un id puede tener puntos).
fn partir_ref(ref_txt: &str, conocido: impl Fn(&str) -> bool) -> (&str, Option<&str>) {
    if conocido(ref_txt) {
        return (ref_txt, None);
    }
    let corte = ref_txt
        .match_indices('.')
        .map(|(k, _)| k)
        .find(|k| conocido(&ref_txt[..*k]))
        .or_else(|| ref_txt.find('.'));
    match corte {
        Some(k) => (&ref_txt[..k], Some(&ref_txt[k + 1..])),
        None => (ref_txt, None),
    }
}

fn quitar_colineales(puntos: Vec<Punto>) -> Vec<Punto> {
    let mut v: Vec<Punto> = Vec::with_capacity(puntos.len());
    for p in puntos {
        if let Some(u) = v.last() {
            if (u.0 - p.0).abs() < 0.05 && (u.1 - p.1).abs() < 0.05 {
                continue;
            }
        }
        if v.len() >= 2 {
            let a = v[v.len() - 2];
            let b = v[v.len() - 1];
            let cruz = (b.0 - a.0) * (p.1 - b.1) - (b.1 - a.1) * (p.0 - b.0);
            // Alineados: si sigue en el mismo sentido, el punto del medio sobra; si vuelve sobre
            // sus pasos (una espiga, por el tramo de un puerto que mira al otro lado), también.
            if cruz.abs() < 0.01 {
                v.pop();
            }
        }
        v.push(p);
    }
    v
}

/// Si el puerto de `e` (que sale a `s`) mira para el lado contrario a `hacia`, el punto donde
/// la línea termina de rodear la pieza: al costado de la caja, del lado de `hacia` (o del lado
/// del puerto respecto del centro). Sin esto, la línea volvería atravesando el equipo, como en
/// la salida de tubos de un intercambiador, que está del mismo lado que la entrada.
fn rodeo(e: &Extremo, s: Punto, hacia: Punto, tramo: f64, auto: Auto) -> Option<Punto> {
    let (d, pieza) = (e.dir?, e.pieza.as_ref()?);
    // Sólo en piezas ubicadas solas (o con `route: auto`): en un dibujo con `at` el autor ya
    // resolvió el recorrido (y una pieza con relleno tapa el tramo que la cruza). Un equipo de
    // línea (válvula, placa orificio) está sobre la cañería: atravesarlo es lo esperable.
    match pieza {
        Pieza::Equipo(eq) if !es_de_linea(eq.kind) && auto.de(!eq.fijo) => {}
        _ => return None,
    }
    // Sólo si el destino queda detrás del puerto y volver cruzaría la caja: el puerto está
    // dentro de ella en el eje perpendicular (no en una esquina ni en el borde).
    let avance = (hacia.0 - e.punto.0) * d.0 + (hacia.1 - e.punto.1) * d.1;
    if avance >= -1.0 {
        return None;
    }
    let (x0, y0, x1, y1) = pieza.caja();
    let adentro = if d.0 != 0.0 {
        e.punto.1 > y0 + 2.0 && e.punto.1 < y1 - 2.0
    } else {
        e.punto.0 > x0 + 2.0 && e.punto.0 < x1 - 2.0
    };
    if !adentro {
        return None;
    }
    if d.0 != 0.0 {
        let centro = (y0 + y1) / 2.0;
        let abajo = if (hacia.1 - e.punto.1).abs() > 1.0 {
            hacia.1 > e.punto.1
        } else {
            e.punto.1 >= centro
        };
        // Por abajo, también por debajo del rótulo.
        let rotulo = match pieza {
            Pieza::Equipo(eq) => eq.alto_rotulo_abajo(),
            Pieza::Instrumento(_) => 0.0,
        };
        Some((
            s.0,
            if abajo {
                y1 + rotulo + tramo
            } else {
                y0 - tramo
            },
        ))
    } else {
        let centro = (x0 + x1) / 2.0;
        let derecha = if (hacia.0 - e.punto.0).abs() > 1.0 {
            hacia.0 > e.punto.0
        } else {
            e.punto.0 >= centro
        };
        Some((if derecha { x1 + tramo } else { x0 - tramo }, s.1))
    }
}

/// Qué piezas se rutean como ubicadas solas (con rodeo y Z).
#[derive(Clone, Copy, PartialEq)]
enum Auto {
    /// Las que no tienen `at`.
    Normal,
    /// Todas: `route: auto`, que escribe `dibu layout` para que el dibujo no cambie.
    Todas,
    /// Ninguna: como quedaría con los `at` escritos y sin `route`.
    Ninguna,
}

impl Auto {
    fn de(self, automatica: bool) -> bool {
        match self {
            Auto::Normal => automatica,
            Auto::Todas => true,
            Auto::Ninguna => false,
        }
    }
}

/// Una caja en px: x0, y0, x1, y1.
type Caja = (f64, f64, f64, f64);

/// Margen alrededor de una pieza que una línea automática no toca.
const HOLGURA_LINEA: f64 = 2.0;

/// Lo que una línea automática evita: las otras piezas (con su rótulo) y las líneas ya
/// dibujadas.
#[derive(Clone, Copy, Default)]
struct Entorno<'a> {
    piezas: &'a [Caja],
    lineas: &'a [(Punto, Punto)],
}

impl Entorno<'_> {
    /// Lo malo de un recorrido: cada pieza atravesada pesa más que cada tramo encimado sobre
    /// otra línea.
    fn costo(&self, puntos: &[Punto]) -> usize {
        10 * cruces(puntos, self.piezas) + encimados(puntos, self.lineas)
    }
}

/// Cuántos tramos del recorrido van encima de una línea ya dibujada (paralelos, a menos de
/// 2 px, compartiendo más de 4 px).
fn encimados(puntos: &[Punto], lineas: &[(Punto, Punto)]) -> usize {
    puntos
        .windows(2)
        .filter(|t| {
            let (a, b) = (t[0], t[1]);
            lineas.iter().any(|&(c, d)| {
                let horiz = |p: Punto, q: Punto| (p.1 - q.1).abs() < 0.5;
                let vert = |p: Punto, q: Punto| (p.0 - q.0).abs() < 0.5;
                let solape = |a0: f64, a1: f64, b0: f64, b1: f64| {
                    a0.max(a1).min(b0.max(b1)) - a0.min(a1).max(b0.min(b1)) > 4.0
                };
                (horiz(a, b)
                    && horiz(c, d)
                    && (a.1 - c.1).abs() < 2.0
                    && solape(a.0, b.0, c.0, d.0))
                    || (vert(a, b)
                        && vert(c, d)
                        && (a.0 - c.0).abs() < 2.0
                        && solape(a.1, b.1, c.1, d.1))
            })
        })
        .count()
}

/// Cuántas cajas atraviesa (o roza) el recorrido (tramos ortogonales).
fn cruces(puntos: &[Punto], cajas: &[Caja]) -> usize {
    let m = HOLGURA_LINEA;
    cajas
        .iter()
        .filter(|c| {
            let (x0, y0, x1, y1) = (c.0 - m, c.1 - m, c.2 + m, c.3 + m);
            puntos.windows(2).any(|t| {
                let (a, b) = (t[0], t[1]);
                a.0.min(b.0) < x1 && a.0.max(b.0) > x0 && a.1.min(b.1) < y1 && a.1.max(b.1) > y0
            })
        })
        .count()
}

/// El recorrido ortogonal entre dos extremos. Entre piezas ubicadas solas, si el recorrido de
/// siempre atraviesa otra pieza (`otras`), prueba la otra L y una U por debajo o por encima.
fn rutear(
    a: &Extremo,
    z: &Extremo,
    via: &[Punto],
    ruta: Option<&str>,
    tramo: f64,
    auto: Auto,
    entorno: Entorno,
) -> Vec<Punto> {
    let otras = entorno.piezas;
    let auto = if ruta == Some("auto") {
        Auto::Todas
    } else {
        auto
    };
    let ruta = ruta.filter(|r| *r != "auto");
    let sa = a
        .dir
        .map(|d| (a.punto.0 + d.0 * tramo, a.punto.1 + d.1 * tramo));
    let sz = z
        .dir
        .map(|d| (z.punto.0 + d.0 * tramo, z.punto.1 + d.1 * tramo));
    let mut puntos = vec![a.punto];
    if let Some(s) = sa {
        puntos.push(s);
    }
    if !via.is_empty() {
        // Con `via`, cada tramo entre puntos es ortogonal: si dos puntos no están alineados, se
        // dobla primero en la dirección de `route`.
        let mut objetivo: Vec<Punto> = via.to_vec();
        objetivo.push(sz.unwrap_or(z.punto));
        for q in objetivo {
            let u = *puntos.last().unwrap();
            if (u.0 - q.0).abs() > 0.05 && (u.1 - q.1).abs() > 0.05 {
                if ruta == Some("vh") {
                    puntos.push((u.0, q.1));
                } else {
                    puntos.push((q.0, u.1));
                }
            }
            puntos.push(q);
        }
    } else {
        let q = sz.unwrap_or(z.punto);
        // Un puerto que mira al revés rodea su pieza antes de seguir.
        if ruta.is_none() {
            if let Some(r) = sa.and_then(|s| rodeo(a, s, q, tramo, auto)) {
                puntos.push(r);
            }
        }
        let u = *puntos.last().unwrap();
        let rz = if ruta.is_none() {
            sz.and_then(|s| rodeo(z, s, u, tramo, auto))
        } else {
            None
        };
        let q = rz.unwrap_or(q);
        let ambos_auto = a.pieza.as_ref().is_some_and(|p| auto.de(p.automatica()))
            && z.pieza.as_ref().is_some_and(|p| auto.de(p.automatica()));
        let enfrentados = match (a.dir, z.dir) {
            (Some(da), Some(dz)) => {
                da.0 * dz.0 + da.1 * dz.1 < -0.5 && (q.0 - u.0) * da.0 + (q.1 - u.1) * da.1 > 0.0
            }
            _ => false,
        };
        if ruta.is_none()
            && ambos_auto
            && enfrentados
            && rz.is_none()
            && (u.0 - q.0).abs() > 0.05
            && (u.1 - q.1).abs() > 0.05
        {
            // Dos puertos enfrentados, entre piezas ubicadas solas: una Z con el quiebre a
            // mitad de camino.
            let horizontal = a.dir.is_some_and(|d| d.0 != 0.0);
            if horizontal {
                let mx = (u.0 + q.0) / 2.0;
                puntos.push((mx, u.1));
                puntos.push((mx, q.1));
            } else {
                let my = (u.1 + q.1) / 2.0;
                puntos.push((u.0, my));
                puntos.push((q.0, my));
            }
        } else {
            let alineados = (u.0 - q.0).abs() <= 0.05 || (u.1 - q.1).abs() <= 0.05;
            // Por omisión, se sale en la dirección del puerto de salida.
            let primero_h = match ruta {
                Some("hv") => true,
                Some("vh") => false,
                _ => match a.dir {
                    Some(d) => d.0 != 0.0,
                    None => match z.dir {
                        Some(d) => d.0 == 0.0,
                        None => true,
                    },
                },
            };
            let (hv, vh) = ((q.0, u.1), (u.0, q.1));
            let mut opciones: Vec<Vec<Punto>> = vec![if alineados {
                Vec::new()
            } else if primero_h {
                vec![hv]
            } else {
                vec![vh]
            }];
            let tramo_de = |m: &[Punto]| {
                let mut v = vec![u];
                v.extend_from_slice(m);
                v.push(q);
                v
            };
            let alguna_auto = a.pieza.as_ref().is_some_and(|p| auto.de(p.automatica()))
                || z.pieza.as_ref().is_some_and(|p| auto.de(p.automatica()));
            if ruta.is_none() && alguna_auto && entorno.costo(&tramo_de(&opciones[0])) > 0 {
                if !alineados {
                    opciones.push(vec![if primero_h { vh } else { hv }]);
                }
                // Una U por debajo (o por encima) de lo que queda entre los dos extremos.
                let (xa, xb) = (u.0.min(q.0), u.0.max(q.0));
                // Las puntas no cuentan como cruce, pero la U pasa también fuera de ellas y de
                // sus rótulos.
                let propias: Vec<Caja> = [a.pieza.as_ref(), z.pieza.as_ref()]
                    .into_iter()
                    .flatten()
                    .map(|p| {
                        let c = p.caja();
                        let rotulo = match p {
                            Pieza::Equipo(e) => e.alto_rotulo_abajo(),
                            Pieza::Instrumento(_) => 0.0,
                        };
                        (c.0, c.1, c.2, c.3 + rotulo)
                    })
                    .collect();
                let entre: Vec<&Caja> = otras
                    .iter()
                    .chain(&propias)
                    .filter(|c| c.0 < xb && c.2 > xa)
                    .collect();
                let abajo = entre.iter().map(|c| c.3).fold(u.1.max(q.1), f64::max) + tramo;
                let arriba = entre.iter().map(|c| c.1).fold(u.1.min(q.1), f64::min) - tramo;
                // Cada pata de la U, corrida hacia afuera (en la dirección de su puerto) si
                // choca con algo.
                let pata = |x: f64, y0: f64, y1: f64, dir: Option<Dir>| -> f64 {
                    let Some(d) = dir.filter(|d| d.0 != 0.0) else {
                        return x;
                    };
                    let tocadas: Vec<&Caja> = otras
                        .iter()
                        .filter(|c| cruces(&[(x, y0), (x, y1)], std::slice::from_ref(*c)) > 0)
                        .collect();
                    if tocadas.is_empty() {
                        return x;
                    }
                    let m = HOLGURA_LINEA + tramo / 2.0;
                    if d.0 > 0.0 {
                        tocadas.iter().map(|c| c.2 + m).fold(x, f64::max)
                    } else {
                        tocadas.iter().map(|c| c.0 - m).fold(x, f64::min)
                    }
                };
                for nivel in [abajo, arriba] {
                    let xa = pata(u.0, u.1, nivel, a.dir);
                    let xz = pata(q.0, nivel, q.1, z.dir);
                    let mut u_ruta = Vec::new();
                    if xa != u.0 {
                        u_ruta.push((xa, u.1));
                    }
                    u_ruta.extend([(xa, nivel), (xz, nivel)]);
                    if xz != q.0 {
                        u_ruta.push((xz, q.1));
                    }
                    opciones.push(u_ruta);
                }
                let mejor = (0..opciones.len())
                    .min_by_key(|&k| (entorno.costo(&tramo_de(&opciones[k])), k))
                    .unwrap_or(0);
                opciones.swap(0, mejor);
            }
            puntos.extend(opciones.swap_remove(0));
        }
        if let Some(r) = rz {
            puntos.push(r);
        }
        if let Some(s) = sz {
            puntos.push(s);
        }
    }
    puntos.push(z.punto);
    // Sin puerto, el extremo va al borde de la pieza, hacia el punto vecino.
    let n = puntos.len();
    if let (Some(pieza), None) = (a.pieza, a.dir) {
        if n >= 2 {
            puntos[0] = pieza.borde(puntos[1]);
        }
    }
    if let (Some(pieza), None) = (z.pieza, z.dir) {
        if n >= 2 {
            puntos[n - 1] = pieza.borde(puntos[n - 2]);
        }
    }
    quitar_colineales(puntos)
}

/// Un tramo recto de una línea ya dibujada.
struct Tramo {
    a: Punto,
    b: Punto,
}

/// El `d` de la línea, con un salto (medio círculo) donde cruza un tramo de una línea anterior.
fn trazado_con_saltos(puntos: &[Punto], previos: &[Tramo], saltar: bool) -> (String, usize) {
    let r = 4.5;
    let mut d = format!("M {:.1} {:.1}", puntos[0].0, puntos[0].1);
    let mut saltos = 0;
    for w in puntos.windows(2) {
        let (a, b) = (w[0], w[1]);
        let largo = (b.0 - a.0).hypot(b.1 - a.1);
        let horizontal = (a.1 - b.1).abs() < 0.05;
        let vertical = (a.0 - b.0).abs() < 0.05;
        let mut cortes: Vec<f64> = Vec::new();
        if saltar && largo > 0.0 && (horizontal || vertical) {
            for t in previos {
                let t_h = (t.a.1 - t.b.1).abs() < 0.05;
                let t_v = (t.a.0 - t.b.0).abs() < 0.05;
                if horizontal && t_v {
                    let (y0, y1) = (t.a.1.min(t.b.1), t.a.1.max(t.b.1));
                    let (x0, x1) = (a.0.min(b.0), a.0.max(b.0));
                    let xc = t.a.0;
                    if a.1 > y0 + r && a.1 < y1 - r && xc > x0 + 2.0 * r && xc < x1 - 2.0 * r {
                        cortes.push((xc - a.0).abs());
                    }
                } else if vertical && t_h {
                    let (x0, x1) = (t.a.0.min(t.b.0), t.a.0.max(t.b.0));
                    let (y0, y1) = (a.1.min(b.1), a.1.max(b.1));
                    let yc = t.a.1;
                    if a.0 > x0 + r && a.0 < x1 - r && yc > y0 + 2.0 * r && yc < y1 - 2.0 * r {
                        cortes.push((yc - a.1).abs());
                    }
                }
            }
        }
        cortes.sort_by(f64::total_cmp);
        cortes.dedup_by(|x, y| (*x - *y).abs() < 2.5 * r);
        let (ux, uy) = if largo > 0.0 {
            ((b.0 - a.0) / largo, (b.1 - a.1) / largo)
        } else {
            (0.0, 0.0)
        };
        // El salto se curva hacia arriba (en horizontal) o hacia la derecha (en vertical).
        let barrido = if horizontal {
            u8::from(ux > 0.0)
        } else {
            u8::from(uy > 0.0)
        };
        for s in cortes {
            let (p, q) = (
                (a.0 + ux * (s - r), a.1 + uy * (s - r)),
                (a.0 + ux * (s + r), a.1 + uy * (s + r)),
            );
            d.push_str(&format!(
                " L {:.1} {:.1} A {r} {r} 0 0 {barrido} {:.1} {:.1}",
                p.0, p.1, q.0, q.1
            ));
            saltos += 1;
        }
        d.push_str(&format!(" L {:.1} {:.1}", b.0, b.1));
    }
    (d, saltos)
}

fn marcas_senial(c: &mut Lienzo, puntos: &[Punto], tipo: &str) {
    let mut resto = 14.0;
    for w in puntos.windows(2) {
        let ((x1, y1), (x2, y2)) = (w[0], w[1]);
        let largo = (x2 - x1).hypot(y2 - y1);
        if largo == 0.0 {
            continue;
        }
        let (ux, uy) = ((x2 - x1) / largo, (y2 - y1) / largo);
        let mut s = resto;
        while s < largo - 6.0 {
            let (px, py) = (x1 + ux * s, y1 + uy * s);
            match tipo {
                "pneumatic" => {
                    for corrido in [-2.5, 2.5] {
                        let (qx, qy) = (px + ux * corrido, py + uy * corrido);
                        c.linea(
                            qx - uy * 4.5 + ux * 2.5,
                            qy + ux * 4.5 + uy * 2.5,
                            qx + uy * 4.5 - ux * 2.5,
                            qy - ux * 4.5 - uy * 2.5,
                            "strokeMain",
                            1.0,
                            None,
                            "",
                        );
                    }
                }
                "data" | "software" => {
                    c.add(format!(r#"<circle cx="{px:.1}" cy="{py:.1}" r="2.4" fill="{}" stroke="{}" stroke-width="1"/>"#, c.pal.background, c.pal.stroke_main));
                }
                "capillary" => {
                    c.linea(
                        px - 3.0,
                        py - 3.0,
                        px + 3.0,
                        py + 3.0,
                        "strokeMain",
                        1.0,
                        None,
                        "",
                    );
                    c.linea(
                        px - 3.0,
                        py + 3.0,
                        px + 3.0,
                        py - 3.0,
                        "strokeMain",
                        1.0,
                        None,
                        "",
                    );
                }
                _ => {}
            }
            s += if tipo == "software" { 18.0 } else { 26.0 };
        }
        resto = s - largo;
    }
}

fn estilo_linea(tipo: &str) -> (&'static str, &'static str) {
    match tipo {
        "process" => ("2.4", ""),
        "minor" => ("1.4", ""),
        "utility" => ("1.4", "10 4"),
        "electric" => ("1.0", "6 3"),
        "software" => ("1.0", "4 3"),
        _ => ("1.0", ""),
    }
}

fn muestra_linea(c: &mut Lienzo, x: f64, y: f64, largo: f64, tipo: &str) {
    let (ancho, guiones) = estilo_linea(tipo);
    let dash = if guiones.is_empty() {
        String::new()
    } else {
        format!(r#" stroke-dasharray="{guiones}""#)
    };
    c.add(format!(r#"<line x1="{x:.1}" y1="{y:.1}" x2="{:.1}" y2="{y:.1}" stroke="{}" stroke-width="{ancho}"{dash}/>"#, x + largo, c.pal.stroke_main));
    marcas_senial(c, &[(x, y), (x + largo, y)], tipo);
}

/// El rombo con el número de corriente.
fn rombo(c: &mut Lienzo, x: f64, y: f64, n: &str) {
    let s = (ancho_texto(n, 8.5) / 2.0 + 5.0).max(8.5);
    c.add(format!(
        r#"<path d="M {x:.1} {:.1} L {:.1} {y:.1} L {x:.1} {:.1} L {:.1} {y:.1} Z" fill="{}" stroke="{}" stroke-width="1.1"/>"#,
        y - 8.5,
        x + s,
        y + 8.5,
        x - s,
        c.pal.background,
        c.pal.stroke_main
    ));
    c.t(x, y + 3.2, n, 8.5, 700, "textMain", "middle", MONO);
}

// --------------------------------------------------------------------------- banda y tabla

struct ItemBanda {
    x: f64,
    ancho: f64,
    renglones: Vec<(String, f64, u16, &'static str, &'static str)>,
}

fn items_banda(equipos: &[Equipo], en_blanco: bool) -> Vec<ItemBanda> {
    let mut v = Vec::new();
    for e in equipos.iter().filter(|e| !es_de_linea(e.kind)) {
        let mut r = vec![(e.tag.clone(), 11.0, 700u16, "textMain", MONO)];
        for n in e.nombre.iter().flat_map(|n| partir(n, 16)) {
            r.push((n, 9.5, 400, "textMain", SANS));
        }
        for s in e.specs.iter().flat_map(|s| partir(s, 20)) {
            r.push((s, 8.5, 400, "textSub", SANS));
        }
        if en_blanco || bool_opt(&e.datos, "blank", false) {
            r = r
                .into_iter()
                .map(|(t, s, p, col, f)| {
                    (
                        format!("{}{}{}", dibu_core::BLANCO_TEXTO, t, dibu_core::BLANCO_FIN),
                        s,
                        p,
                        col,
                        f,
                    )
                })
                .collect();
        }
        let ancho = r
            .iter()
            .map(|(t, s, ..)| ancho_texto(&dibu_core::sin_marcas(t), *s))
            .fold(0.0, f64::max)
            + 12.0;
        v.push(ItemBanda {
            x: e.x,
            ancho,
            renglones: r,
        });
    }
    v.sort_by(|a, b| a.x.total_cmp(&b.x));
    v
}

/// Parte un texto en renglones de hasta `n` caracteres, por palabras.
fn partir(t: &str, n: usize) -> Vec<String> {
    let mut v = Vec::new();
    let mut actual = String::new();
    for palabra in t.split(' ') {
        if !actual.is_empty() && actual.chars().count() + 1 + palabra.chars().count() > n {
            v.push(std::mem::take(&mut actual));
        }
        if !actual.is_empty() {
            actual.push(' ');
        }
        actual.push_str(palabra);
    }
    if !actual.is_empty() || v.is_empty() {
        v.push(actual);
    }
    v
}

/// Ubica los ítems de la banda: en una fila (o en varias, si no entran), cada uno lo más cerca
/// posible de su equipo sin pisarse con los vecinos. Devuelve (fila, x) de cada ítem y la
/// cantidad de filas.
fn filas_banda(items: &[ItemBanda], ancho: f64) -> (Vec<(usize, f64)>, usize) {
    const AIRE: f64 = 10.0;
    let total: f64 = items.iter().map(|i| i.ancho + AIRE).sum();
    let n_filas = if items.len() < 2 || total <= ancho {
        1
    } else {
        ((total / ancho).ceil() as usize).clamp(2, items.len())
    };
    let mut salida = vec![(0usize, 0.0f64); items.len()];
    for f in 0..n_filas.min(items.len()) {
        let idx: Vec<usize> = (0..items.len()).filter(|k| k % n_filas == f).collect();
        let medio = |k: usize| items[idx[k]].ancho / 2.0;
        let mut xs: Vec<f64> = idx.iter().map(|&k| items[k].x).collect();
        let n = xs.len();
        xs[0] = xs[0].max(medio(0));
        for k in 1..n {
            xs[k] = xs[k].max(xs[k - 1] + medio(k - 1) + AIRE + medio(k));
        }
        // Si la fila se pasa del ancho, se corre hacia la izquierda (sin pasar del borde).
        let tope = ancho.max(total / n_filas as f64);
        if xs[n - 1] + medio(n - 1) > tope {
            xs[n - 1] = tope - medio(n - 1);
            for k in (0..n - 1).rev() {
                xs[k] = xs[k].min(xs[k + 1] - medio(k + 1) - AIRE - medio(k));
            }
            if xs[0] < medio(0) {
                let corrimiento = medio(0) - xs[0];
                for x in &mut xs {
                    *x += corrimiento;
                }
            }
        }
        for (k, &i) in idx.iter().enumerate() {
            salida[i] = (f, xs[k]);
        }
    }
    (salida, n_filas)
}

fn alto_item(it: &ItemBanda) -> f64 {
    it.renglones.iter().map(|r| r.1 + 4.0).sum::<f64>() + 6.0
}

struct Tabla {
    columnas: Vec<String>,
    filas: Vec<Vec<String>>,
    titulo: String,
}

fn leer_tabla(b: &Bloque) -> Result<Option<Tabla>, ErrorDiagrama> {
    let Some(v) = b.get("streamTable").filter(|v| !v.is_null()) else {
        return Ok(None);
    };
    let Some(m) = v.as_object() else {
        return Err(error_proceso("streamTable tiene que ser {columns, rows}"));
    };
    let columnas: Vec<String> = match m.get("columns").and_then(Value::as_array) {
        Some(l) if !l.is_empty() => l.iter().map(valor_str).collect(),
        _ => {
            return Err(error_proceso(
                "streamTable.columns: falta la lista de columnas",
            ))
        }
    };
    let Some(filas_v) = m.get("rows").and_then(Value::as_array) else {
        return Err(error_proceso("streamTable.rows: falta la lista de filas"));
    };
    let mut filas: Vec<Vec<String>> = Vec::with_capacity(filas_v.len());
    for (i, f) in filas_v.iter().enumerate() {
        let Some(celdas) = f.as_array() else {
            return Err(error_proceso(format!(
                "streamTable.rows[{i}] tiene que ser una lista"
            )));
        };
        if celdas.len() > columnas.len() {
            return Err(error_proceso(format!(
                "streamTable.rows[{i}] tiene {} valores y hay {} columnas",
                celdas.len(),
                columnas.len()
            )));
        }
        filas.push(celdas.iter().map(valor_str).collect());
    }
    let layout = m
        .get("layout")
        .filter(|v| !v.is_null())
        .map(texto_plano)
        .unwrap_or_else(|| "rows".into());
    let (columnas, filas) = match layout.as_str() {
        "rows" => (columnas, filas),
        "columns" => {
            // Transpuesta: corrientes como columnas, propiedades como filas.
            let mut cols_t = vec![columnas[0].clone()];
            for (i, f) in filas.iter().enumerate() {
                cols_t.push(f.first().cloned().unwrap_or_else(|| format!("{}", i + 1)));
            }
            let mut filas_t = Vec::with_capacity(columnas.len().saturating_sub(1));
            for (j, col) in columnas.iter().enumerate().skip(1) {
                let mut fila = Vec::with_capacity(filas.len() + 1);
                fila.push(col.clone());
                for f in &filas {
                    fila.push(f.get(j).cloned().unwrap_or_default());
                }
                filas_t.push(fila);
            }
            (cols_t, filas_t)
        }
        otro => {
            return Err(error_proceso(format!(
                "streamTable.layout: {otro:?} (valen rows o columns)"
            )));
        }
    };
    Ok(Some(Tabla {
        columnas,
        filas,
        titulo: m
            .get("title")
            .map(valor_str)
            .unwrap_or_else(|| "Balance de corrientes".into()),
    }))
}

const FILA_TABLA: f64 = 15.0;

fn medir_tabla(t: &Tabla) -> (Vec<f64>, f64, f64) {
    let anchos: Vec<f64> = (0..t.columnas.len())
        .map(|k| {
            let cab = ancho_texto(&t.columnas[k], 8.5);
            let celdas = t
                .filas
                .iter()
                .filter_map(|f| f.get(k))
                .map(|s| ancho_texto(&dibu_core::sin_marcas(s), 8.5))
                .fold(0.0, f64::max);
            cab.max(celdas).max(ancho_texto("000", 8.5)) + 12.0
        })
        .collect();
    let ancho = anchos.iter().sum();
    let alto = 18.0 + FILA_TABLA * (t.filas.len() as f64 + 1.0);
    (anchos, ancho, alto)
}

fn dibujar_tabla(c: &mut Lienzo, t: &Tabla, x0: f64, y0: f64) {
    let (anchos, ancho, _) = medir_tabla(t);
    c.t(
        x0,
        y0 + 10.0,
        &t.titulo,
        10.0,
        700,
        "textMain",
        "start",
        SANS,
    );
    let y = y0 + 16.0;
    c.r(x0, y, ancho, FILA_TABLA, "fillHeader", 1.0, 0.0);
    let mut xc = x0;
    for (k, col) in t.columnas.iter().enumerate() {
        c.t(
            xc + anchos[k] / 2.0,
            y + 10.5,
            col,
            8.5,
            700,
            "textMain",
            "middle",
            SANS,
        );
        xc += anchos[k];
    }
    for (i, f) in t.filas.iter().enumerate() {
        let yf = y + FILA_TABLA * (i as f64 + 1.0);
        if i % 2 == 1 {
            c.add(format!(r#"<rect x="{x0:.1}" y="{yf:.1}" width="{ancho:.1}" height="{FILA_TABLA}" fill="{}"/>"#, c.pal.fill_header));
        }
        let mut xc = x0;
        for (k, v) in f.iter().enumerate() {
            let fuente = if k == 0 { MONO } else { SANS };
            c.t(
                xc + anchos[k] / 2.0,
                yf + 10.5,
                v,
                8.5,
                if k == 0 { 700 } else { 400 },
                "textMain",
                "middle",
                fuente,
            );
            xc += anchos[k];
        }
    }
    let total = FILA_TABLA * (t.filas.len() as f64 + 1.0);
    c.add(format!(r#"<rect x="{x0:.1}" y="{y:.1}" width="{ancho:.1}" height="{total:.1}" fill="none" stroke="{}" stroke-width="1.2"/>"#, c.pal.stroke_main));
    let mut xc = x0;
    for a in &anchos[..anchos.len() - 1] {
        xc += a;
        c.linea(xc, y, xc, y + total, "strokeSub", 0.6, None, "");
    }
}

// --------------------------------------------------------------------------- render

/// Las unidades que ocupa el diagrama: (min x, min y, max x, max y).
fn extension(
    equipos: &[Equipo],
    instrumentos: &[Instrumento],
    vias: &[Punto],
    areas: &[(Punto, Punto, String)],
) -> (f64, f64, f64, f64) {
    let mut ext = (
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    );
    let mut sumar = |x0: f64, y0: f64, x1: f64, y1: f64| {
        ext.0 = ext.0.min(x0);
        ext.1 = ext.1.min(y0);
        ext.2 = ext.2.max(x1);
        ext.3 = ext.3.max(y1);
    };
    for e in equipos {
        let extra_arriba =
            if e.kind == "reactor" || e.kind == "furnace" || e.kind == "control_valve" {
                e.tam.1 * 0.3 + 0.3
            } else {
                0.0
            };
        sumar(
            e.u.0 - e.tam.0 / 2.0,
            e.u.1 - e.tam.1 / 2.0 - extra_arriba,
            e.u.0 + e.tam.0 / 2.0,
            e.u.1 + e.tam.1 / 2.0,
        );
    }
    for i in instrumentos {
        sumar(i.u.0 - 0.45, i.u.1 - 0.45, i.u.0 + 0.45, i.u.1 + 0.45);
    }
    for v in vias {
        sumar(v.0, v.1, v.0, v.1);
    }
    for (a, b, _) in areas {
        sumar(a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1));
    }
    ext
}

pub fn render_process(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    dibujar_proceso(c, b, None)
}

fn dibujar_proceso(
    c: &mut Lienzo,
    b: &Bloque,
    mut marcas: Option<&mut Vec<usize>>,
) -> Result<Punto, ErrorDiagrama> {
    for k in b.keys() {
        if !CLAVES.contains(&k.as_str()) {
            return Err(error_proceso(format!(
                "campo desconocido {k:?} (valen {})",
                CLAVES[3..].join(", ")
            )));
        }
    }
    let mut equipos = leer_equipos(b)?;
    let mut instrumentos = leer_instrumentos(b)?;
    if equipos.is_empty() && instrumentos.is_empty() {
        return Err(error_proceso("falta equipment o instruments"));
    }
    {
        let mut ids = BTreeSet::new();
        for id in equipos
            .iter()
            .map(|e| &e.id)
            .chain(instrumentos.iter().map(|i| &i.id))
        {
            if !ids.insert(id.clone()) {
                return Err(error_proceso(format!("el id {id:?} está repetido")));
            }
        }
    }
    let lineas = lineas_de(b)?;
    let grupos = grupos_de(&leer_areas(b)?);
    completar_posiciones(&mut equipos, &mut instrumentos, &lineas, &grupos);
    let mut vias: Vec<Punto> = Vec::new();
    for (i, l) in lineas.iter().enumerate() {
        if let Some(v) = l.get("via").filter(|v| !v.is_null()) {
            let Some(arr) = v.as_array() else {
                return Err(error_proceso(format!(
                    "lines[{i}].via tiene que ser una lista de [x, y]"
                )));
            };
            for p in arr {
                vias.push(par_proceso(p, &format!("lines[{i}].via"))?);
            }
        }
        for clave in ["from", "to"] {
            if let Some(v) = l.get(clave).filter(|v| v.is_array()) {
                vias.push(par_proceso(v, &format!("lines[{i}].{clave}"))?);
            }
        }
    }
    let areas = cajas_de_areas(&leer_areas(b)?, &equipos, &instrumentos)?;
    let tabla = leer_tabla(b)?;
    let con_banda = bool_opt(b, "banner", false);
    let con_saltos = bool_opt(b, "hops", true);

    // La extensión en unidades, explícita o calculada.
    let (mut x_min, mut y_min, mut x_max, mut y_max) =
        extension(&equipos, &instrumentos, &vias, &areas);
    if let Some(v) = b.get("extent").filter(|v| !v.is_null()) {
        let (w, h) = par_proceso(v, "extent")?;
        if w <= 0.0 || h <= 0.0 {
            return Err(error_proceso(
                "extent: el ancho y el alto tienen que ser positivos",
            ));
        }
        x_min = x_min.min(0.0);
        y_min = y_min.min(0.0);
        x_max = x_max.max(w);
        y_max = y_max.max(h);
    }
    x_min -= 0.4;
    y_min -= 0.4;
    x_max += 0.4;
    y_max += 0.4;
    let (ext_w, ext_h) = (x_max - x_min, y_max - y_min);

    // Lo que no escala con la grilla: título, banda, rótulos, leyenda y tabla.
    let top = encabezado(c, b, "")
        + if b.contains_key("title") || b.contains_key("subtitle") {
            10.0
        } else {
            0.0
        };
    let alto_rotulos = 48.0;
    let tipos_presentes: BTreeSet<&'static str> = lineas
        .iter()
        .filter_map(|l| {
            let t = l
                .get("kind")
                .map(texto_plano)
                .unwrap_or_else(|| "process".into());
            LINEAS.iter().find(|(k, _)| *k == t).map(|(k, _)| *k)
        })
        .collect();
    let con_leyenda = bool_opt(b, "legend", true) && tipos_presentes.len() > 1;
    // La leyenda se parte en renglones para no pasar del ancho disponible.
    let ancho_leyenda_max = c
        .area_pagina()
        .map(|(aw, _)| aw - 16.0)
        .unwrap_or(f64::INFINITY);
    let items_leyenda: Vec<(&'static str, &'static str, f64)> = LINEAS
        .iter()
        .filter(|(k, _)| tipos_presentes.contains(k))
        .map(|(k, n)| (*k, *n, 46.0 + ancho_texto(n, 9.0) + 18.0))
        .collect();
    let renglones_leyenda = {
        let mut n = 1;
        let mut x = 46.0;
        for (_, _, w) in &items_leyenda {
            if x + w > ancho_leyenda_max.max(400.0) && x > 46.0 {
                n += 1;
                x = 46.0;
            }
            x += w;
        }
        n
    };
    let tabla_existe = b.get("streamTable").is_some_and(|v| !v.is_null());
    // Con tabla de corrientes, la leyenda va en columna a su derecha y no suma alto.
    let leyenda_al_lado = tabla_existe;
    let alto_leyenda = if !con_leyenda || leyenda_al_lado {
        0.0
    } else {
        16.0 + 18.0 * renglones_leyenda as f64
    };
    let alto_leyenda_columna = if con_leyenda {
        22.0 + 17.0 * items_leyenda.len() as f64
    } else {
        0.0
    };
    let (ancho_tabla, alto_tabla) = match &tabla {
        Some(t) => {
            let (_, w, h) = medir_tabla(t);
            (
                w,
                (h + 14.0).max(if con_leyenda {
                    alto_leyenda_columna
                } else {
                    0.0
                }),
            )
        }
        None => (0.0, 0.0),
    };

    let ubicar =
        |equipos: &mut Vec<Equipo>, instrumentos: &mut Vec<Instrumento>, g: f64, y0: f64| {
            for e in equipos.iter_mut() {
                e.x = (e.u.0 - x_min) * g;
                e.y = y0 + (e.u.1 - y_min) * g;
                e.w = e.tam.0 * g;
                e.h = e.tam.1 * g;
                if e.kind == "node" {
                    e.w = 0.0;
                    e.h = 0.0;
                }
                if e.kind == "offpage" {
                    // El conector se estira para que entre su texto.
                    let t = e
                        .datos
                        .get("label")
                        .map(valor_str)
                        .unwrap_or_else(|| e.tag.clone());
                    e.w =
                        e.w.max(ancho_texto(&dibu_core::sin_marcas(&t), 9.0) + e.h * 0.6 + 14.0);
                }
            }
            for i in instrumentos.iter_mut() {
                i.x = (i.u.0 - x_min) * g;
                i.y = y0 + (i.u.1 - y_min) * g;
                i.r = (0.4 * g).clamp(12.0, 19.0);
            }
        };

    let grilla_fija = match b.get("grid").filter(|v| !v.is_null()) {
        Some(v) => {
            let g = num_proceso(v, "grid")?;
            if !(4.0..=400.0).contains(&g) {
                return Err(error_proceso(format!(
                    "grid tiene que estar entre 4 y 400 px: {g}"
                )));
            }
            Some(g)
        }
        None => None,
    };
    // Con `page`, la grilla que llena el área; si no, 40 px. La banda depende de la grilla (se
    // reparte según dónde quedan los equipos): se calcula dos veces.
    let mut g = grilla_fija.unwrap_or(40.0);
    let mut alto_banda = 0.0;
    for _ in 0..3 {
        if con_banda {
            ubicar(&mut equipos, &mut instrumentos, g, 0.0);
            let items = items_banda(&equipos, false);
            let ancho_banda = c
                .area_pagina()
                .map(|(aw, _)| aw - 16.0)
                .unwrap_or(ext_w * g);
            let (filas, n) = filas_banda(&items, ancho_banda);
            alto_banda = (0..n)
                .map(|k| {
                    items
                        .iter()
                        .zip(&filas)
                        .filter(|(_, f)| f.0 == k)
                        .map(|(it, _)| alto_item(it))
                        .fold(0.0, f64::max)
                })
                .sum::<f64>()
                + if n > 0 { 16.0 } else { 0.0 };
        }
        if grilla_fija.is_some() {
            break;
        }
        if let Some((aw, ah)) = c.area_pagina() {
            let libre_h = ah - 16.0 - top - alto_banda - alto_rotulos - alto_leyenda - alto_tabla;
            let gw = (aw - 16.0 - 40.0) / ext_w;
            let gh = libre_h / ext_h;
            g = gw.min(gh).clamp(10.0, 300.0);
        } else {
            break;
        }
    }
    let y_dibujo = top + alto_banda;
    ubicar(&mut equipos, &mut instrumentos, g, y_dibujo);
    let ancho_dibujo = ext_w * g;
    let alto_dibujo = ext_h * g;

    // Áreas (límites de batería, unidades).
    for (a, bb, rotulo) in &areas {
        let (x0, y0) = (
            (a.0.min(bb.0) - x_min) * g,
            y_dibujo + (a.1.min(bb.1) - y_min) * g,
        );
        let (x1, y1) = (
            (a.0.max(bb.0) - x_min) * g,
            y_dibujo + (a.1.max(bb.1) - y_min) * g,
        );
        c.add(format!(
            r#"<rect x="{x0:.1}" y="{y0:.1}" width="{:.1}" height="{:.1}" fill="none" stroke="{}" stroke-width="1.2" stroke-dasharray="12 4 3 4"/>"#,
            x1 - x0,
            y1 - y0,
            c.pal.stroke_sub
        ));
        if !rotulo.is_empty() {
            c.t(
                x0 + 6.0,
                y0 + 14.0,
                rotulo,
                10.0,
                700,
                "textSub",
                "start",
                SANS,
            );
        }
    }

    // Líneas.
    let por_id_e: HashMap<&str, &Equipo> = equipos.iter().map(|e| (e.id.as_str(), e)).collect();
    let por_id_i: HashMap<&str, &Instrumento> =
        instrumentos.iter().map(|i| (i.id.as_str(), i)).collect();
    let tramo = (0.5 * g).clamp(10.0, 30.0);
    let obstaculos: Vec<(&str, Caja)> = equipos
        .iter()
        .filter(|e| e.kind != "node")
        .map(|e| {
            (
                e.id.as_str(),
                (
                    e.x - e.w / 2.0,
                    e.y - e.h / 2.0,
                    e.x + e.w / 2.0,
                    e.y + e.h / 2.0 + e.alto_rotulo_abajo(),
                ),
            )
        })
        .chain(
            instrumentos
                .iter()
                .map(|i| (i.id.as_str(), (i.x - i.r, i.y - i.r, i.x + i.r, i.y + i.r))),
        )
        .collect();
    let mut previos: Vec<Tramo> = Vec::new();
    // Todas las líneas ya dibujadas (también las señales), para no encimarse con ellas.
    let mut dibujadas: Vec<(Punto, Punto)> = Vec::new();
    let mut rotulos: Vec<(f64, f64, String, bool)> = Vec::new();
    let mut rombos: Vec<(f64, f64, String)> = Vec::new();
    let mut ancho = ancho_dibujo;
    // Lo más bajo de las líneas: una U por debajo de los rótulos puede salir de la extensión.
    let mut fondo_lineas = f64::NEG_INFINITY;
    for (i, l) in lineas.iter().enumerate() {
        let donde = format!("lines[{i}]");
        let tipo_txt = l
            .get("kind")
            .map(texto_plano)
            .unwrap_or_else(|| "process".into());
        let Some(&(tipo, _)) = LINEAS.iter().find(|(k, _)| *k == tipo_txt) else {
            return Err(error_proceso(format!(
                "{donde}.kind: {tipo_txt:?} (valen {})",
                LINEAS.iter().map(|l| l.0).collect::<Vec<_>>().join(", ")
            )));
        };
        let extremo = |clave: &str| -> Result<Extremo, ErrorDiagrama> {
            let Some(v) = l.get(clave) else {
                return Err(error_proceso(format!("{donde}: falta {clave}")));
            };
            if v.is_array() {
                let (ux, uy) = par_proceso(v, &format!("{donde}.{clave}"))?;
                return Ok(Extremo {
                    punto: ((ux - x_min) * g, y_dibujo + (uy - y_min) * g),
                    dir: None,
                    pieza: None,
                });
            }
            let ref_txt = texto_plano(v);
            let (id, puerto) = partir_ref(&ref_txt, |id| {
                por_id_e.contains_key(id) || por_id_i.contains_key(id)
            });
            if let Some(e) = por_id_e.get(id) {
                return match puerto {
                    Some(p) => {
                        let (punto, dir) = e
                            .puerto(p)
                            .map_err(|m| error_proceso(format!("{donde}.{clave}: {m}")))?;
                        Ok(Extremo {
                            punto,
                            dir: Some(dir),
                            pieza: Some(Pieza::Equipo(e)),
                        })
                    }
                    None => Ok(Extremo {
                        punto: (e.x, e.y),
                        dir: None,
                        pieza: Some(Pieza::Equipo(e)),
                    }),
                };
            }
            if let Some(ins) = por_id_i.get(id) {
                return match puerto {
                    Some(p) => {
                        let (punto, dir) = ins
                            .puerto(p)
                            .map_err(|m| error_proceso(format!("{donde}.{clave}: {m}")))?;
                        Ok(Extremo {
                            punto,
                            dir: Some(dir),
                            pieza: Some(Pieza::Instrumento(ins)),
                        })
                    }
                    None => Ok(Extremo {
                        punto: (ins.x, ins.y),
                        dir: None,
                        pieza: Some(Pieza::Instrumento(ins)),
                    }),
                };
            }
            Err(error_proceso(format!(
                "{donde}.{clave}: no hay un equipo ni un instrumento {id:?}"
            )))
        };
        let a = extremo("from")?;
        let z = extremo("to")?;
        let mut via = Vec::new();
        if let Some(arr) = l.get("via").and_then(Value::as_array) {
            for p in arr {
                let (ux, uy) = par_proceso(p, &format!("{donde}.via"))?;
                via.push(((ux - x_min) * g, y_dibujo + (uy - y_min) * g));
            }
        }
        let ruta = l.get("route").map(texto_plano);
        if let Some(r) = ruta.as_deref() {
            if r != "hv" && r != "vh" && r != "auto" {
                return Err(error_proceso(format!(
                    "{donde}.route: {r:?} (valen hv, vh o auto)"
                )));
            }
        }
        // Las otras piezas (con su rótulo), para no atravesarlas.
        let propias = [a.pieza.as_ref(), z.pieza.as_ref()];
        let otras: Vec<Caja> = obstaculos
            .iter()
            .filter(|(id, _)| !propias.iter().flatten().any(|p| p.id() == *id))
            .map(|(_, c)| *c)
            .collect();
        let entorno = Entorno {
            piezas: &otras,
            lineas: &dibujadas,
        };
        let puntos = rutear(&a, &z, &via, ruta.as_deref(), tramo, Auto::Normal, entorno);
        if let Some(m) = marcas.as_deref_mut() {
            if via.is_empty()
                && ruta.is_none()
                && rutear(&a, &z, &via, None, tramo, Auto::Ninguna, entorno) != puntos
            {
                m.push(i);
            }
        }
        if puntos.len() < 2 {
            continue;
        }
        let (d, _) = trazado_con_saltos(&puntos, &previos, con_saltos && es_canieria(tipo));
        let (grosor, guiones) = estilo_linea(tipo);
        let dash = if guiones.is_empty() {
            String::new()
        } else {
            format!(r#" stroke-dasharray="{guiones}""#)
        };
        let flecha = bool_opt(l, "arrow", es_canieria(tipo));
        let marca = if flecha {
            format!(r#" marker-end="url(#flecha-main-{})""#, c.sufijo)
        } else {
            String::new()
        };
        c.add(format!(r#"<path d="{d}" fill="none" stroke="{}" stroke-width="{grosor}" stroke-linejoin="round"{dash}{marca}/>"#, c.pal.stroke_main));
        if matches!(tipo, "pneumatic" | "data" | "software" | "capillary") {
            marcas_senial(c, &puntos, tipo);
        }
        if es_canieria(tipo) {
            for w in puntos.windows(2) {
                previos.push(Tramo { a: w[0], b: w[1] });
            }
        }
        dibujadas.extend(puntos.windows(2).map(|w| (w[0], w[1])));
        // El tramo más largo lleva el número de línea (a un tercio) y el de corriente (a dos).
        let largo = |w: &[Punto]| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1);
        let seg = puntos
            .windows(2)
            .max_by(|p, q| largo(p).total_cmp(&largo(q)))
            .unwrap();
        let ((x1, y1), (x2, y2)) = (seg[0], seg[1]);
        let vertical = (x2 - x1).abs() < (y2 - y1).abs();
        let hay_rombo = l.get("stream").filter(|v| !v.is_null()).is_some();
        let rotulo_linea: Option<String> = l
            .get("label")
            .filter(|v| !v.is_null())
            .map(valor_str)
            .or_else(|| {
                let partes: Vec<String> = ["size", "service", "number", "spec", "insulation"]
                    .iter()
                    .filter_map(|k| l.get(*k).filter(|v| !v.is_null()).map(valor_str))
                    .filter(|s| !s.is_empty())
                    .collect();
                if partes.is_empty() {
                    None
                } else {
                    Some(partes.join("-"))
                }
            });
        if let Some(rot) = rotulo_linea {
            let f = match l.get("labelAt").filter(|v| !v.is_null()) {
                Some(v) => num_proceso(v, &format!("{donde}.labelAt"))?.clamp(0.05, 0.95),
                None => {
                    if hay_rombo {
                        0.3
                    } else {
                        0.5
                    }
                }
            };
            let (mut lx, mut ly) = (x1 + (x2 - x1) * f, y1 + (y2 - y1) * f);
            // Que el rótulo no se salga del tramo (ni pise el equipo del extremo).
            let medio = ancho_texto(&dibu_core::sin_marcas(&rot), 8.5) / 2.0 + 6.0;
            if vertical {
                let (lo, hi) = (y1.min(y2) + medio, y1.max(y2) - medio);
                if lo <= hi {
                    ly = ly.clamp(lo, hi);
                }
            } else {
                let (lo, hi) = (x1.min(x2) + medio, x1.max(x2) - medio);
                if lo <= hi {
                    lx = lx.clamp(lo, hi);
                }
            }
            if let Some(off) = l.get("labelOffset").filter(|v| !v.is_null()) {
                let (dx, dy) = par_proceso(off, &format!("{donde}.labelOffset"))?;
                lx += dx;
                ly += dy;
            }
            rotulos.push((lx, ly, rot, vertical));
        }
        if let Some(nota) = l.get("note").filter(|v| !v.is_null()).map(valor_str) {
            if !nota.is_empty() {
                let (mx, my) = ((x1 + x2) / 2.0, (y1 + y2) / 2.0);
                let nx = mx + 14.0;
                let ny = my - 18.0;
                c.linea(mx, my, nx, ny + 4.0, "strokeMuted", 0.9, None, "3 2");
                c.t(
                    nx + 2.0,
                    ny + 4.0,
                    &nota,
                    8.0,
                    400,
                    "textSub",
                    "start",
                    SANS,
                );
            }
        }
        if let Some(n) = l.get("stream").filter(|v| !v.is_null()).map(valor_str) {
            let f = if l.contains_key("label")
                || ["size", "service", "number", "spec", "insulation"]
                    .iter()
                    .any(|k| l.get(*k).is_some_and(|v| !v.is_null()))
            {
                0.72
            } else {
                0.5
            };
            let mut rx = x1 + (x2 - x1) * f;
            let mut ry = y1 + (y2 - y1) * f;
            // Evitar colisión con offpage (al menos 0.8 * g del borde de cualquier offpage).
            let margen_off = 0.8 * g;
            let es_off = |p: Option<Pieza>| {
                matches!(
                    p,
                    Some(Pieza::Equipo(e))
                        if matches!(e.kind, "offpage" | "offpage_in" | "offpage_out")
                )
            };
            let largo_seg = (x2 - x1).hypot(y2 - y1);
            if largo_seg > 1.0 && (es_off(a.pieza) || es_off(z.pieza)) {
                let (ux, uy) = ((x2 - x1) / largo_seg, (y2 - y1) / largo_seg);
                let mut dist = f * largo_seg;
                if es_off(a.pieza) && seg[0] == puntos[0] {
                    dist = dist.max(margen_off.min(largo_seg * 0.5));
                }
                if es_off(z.pieza) && seg[1] == *puntos.last().unwrap() {
                    dist = dist.min((largo_seg - margen_off).max(largo_seg * 0.5));
                }
                rx = x1 + ux * dist;
                ry = y1 + uy * dist;
            }
            rombos.push((rx, ry, n));
        }
        for p in &puntos {
            ancho = ancho.max(p.0 + 10.0);
            fondo_lineas = fondo_lineas.max(p.1);
        }
    }

    // Equipos e instrumentos, encima de las líneas.
    for e in &equipos {
        trazar_equipo(c, e)?;
    }
    for i in &instrumentos {
        trazar_instrumento(c, i);
    }

    // Rótulos de los equipos (al lado, o en la banda).
    for e in &equipos {
        let en_blanco = bool_opt(&e.datos, "blank", false);
        let marcar = |t: &str| {
            if en_blanco {
                format!("{}{}{}", dibu_core::BLANCO_TEXTO, t, dibu_core::BLANCO_FIN)
            } else {
                t.to_string()
            }
        };
        if matches!(e.kind, "node" | "offpage" | "offpage_in" | "offpage_out") {
            continue;
        }
        if let Some(nota) = e.datos.get("note").filter(|v| !v.is_null()).map(valor_str) {
            if !nota.is_empty() {
                let ax = e.x + e.w / 2.0;
                let ay = e.y - e.h / 2.0;
                let nx = ax + 14.0;
                let ny = ay - 12.0;
                c.linea(ax, ay, nx, ny, "strokeMuted", 0.9, None, "3 2");
                c.t(
                    nx + 2.0,
                    ny + 3.0,
                    &nota,
                    8.0,
                    400,
                    "textSub",
                    "start",
                    SANS,
                );
            }
        }
        if es_de_linea(e.kind) {
            if e.datos.get("tag").is_none()
                && !matches!(
                    e.kind,
                    "control_valve"
                        | "motor_valve"
                        | "solenoid_valve"
                        | "three_way_valve"
                        | "safety_valve"
                )
            {
                continue;
            }
            let a = e.w.max(e.h) / 2.0;
            let tiene_act = matches!(
                e.kind,
                "control_valve" | "motor_valve" | "solenoid_valve" | "three_way_valve"
            ) || e.datos.get("actuator").is_some();
            let (tx, ty, ancla) = if tiene_act && !e.vertical {
                (e.x + a * 0.95, e.y - a * 2.0, "start")
            } else if e.vertical {
                (e.x - a - 4.0, e.y + 4.0, "end")
            } else {
                (e.x, e.y - a - 5.0, "middle")
            };
            c.t(tx, ty, &marcar(&e.tag), 9.0, 700, "textMain", ancla, MONO);
            continue;
        }
        if con_banda {
            // Con la banda, junto al equipo queda sólo el tag.
            let abajo = match e.kind {
                "pump" => e.h * 0.3,
                "air_cooler" => e.h * 0.9,
                _ => 0.0,
            };
            // Abajo a la derecha: por el centro de abajo suelen salir las cañerías.
            c.t(
                e.x + e.w / 2.0 + 3.0,
                e.y + e.h / 2.0 + abajo + 12.0,
                &marcar(&e.tag),
                9.5,
                700,
                "textMain",
                "start",
                MONO,
            );
            continue;
        }
        let lugar = e
            .datos
            .get("labelAt")
            .map(texto_plano)
            .unwrap_or_else(|| "below".into());
        let mut renglones = vec![(marcar(&e.tag), 10.5, 700u16, MONO)];
        for n in &e.nombre {
            renglones.push((marcar(n), 9.0, 400, SANS));
        }
        for s in &e.specs {
            renglones.push((marcar(s), 8.0, 400, SANS));
        }
        let alto_txt: f64 = renglones.iter().map(|r| r.1 + 3.0).sum();
        let abajo_extra = match e.kind {
            "pump" => e.h * 0.3,
            "air_cooler" => e.h * 0.9,
            _ => 0.0,
        };
        let (tx, mut ty, ancla) = match lugar.as_str() {
            "above" => (
                e.x,
                e.y - e.h / 2.0 - alto_txt - 4.0 - if e.kind == "reactor" { 34.0 } else { 0.0 },
                "middle",
            ),
            "left" => (e.x - e.w / 2.0 - 8.0, e.y - alto_txt / 2.0, "end"),
            "right" => (e.x + e.w / 2.0 + 8.0, e.y - alto_txt / 2.0, "start"),
            "below" => (e.x, e.y + e.h / 2.0 + abajo_extra + 4.0, "middle"),
            otro => {
                return Err(error_proceso(format!(
                    "{}.labelAt: {otro:?} (valen below, above, left o right)",
                    e.id
                )))
            }
        };
        for (t, s, p, f) in renglones {
            ty += s + 3.0;
            c.t(
                tx,
                ty,
                &t,
                s,
                p,
                if s < 8.5 { "textSub" } else { "textMain" },
                ancla,
                f,
            );
        }
    }
    for (x, y, rot, vertical) in rotulos {
        if vertical {
            c.add(format!(
                r#"<text x="{:.1}" y="{y:.1}" transform="rotate(-90 {:.1} {y:.1})" text-anchor="middle" font-family="{}" font-size="{}" fill="{}">{}</text>"#,
                x - 5.0,
                x - 5.0,
                c.font_mono(),
                fmt_num_clean(c.font_size(8.5)),
                c.pal.text_sub,
                esc(&rot)
            ));
        } else {
            c.t(x, y - 5.0, &rot, 8.5, 400, "textSub", "middle", MONO);
        }
    }
    for (x, y, n) in rombos {
        rombo(c, x, y, &n);
    }

    // La banda de equipos, arriba.
    if con_banda {
        let items = items_banda(&equipos, false);
        let ancho_banda = c
            .area_pagina()
            .map(|(aw, _)| aw - 16.0)
            .unwrap_or(ancho_dibujo)
            .max(ancho_dibujo);
        let (filas, n) = filas_banda(&items, ancho_banda);
        let altos: Vec<f64> = (0..n)
            .map(|k| {
                items
                    .iter()
                    .zip(&filas)
                    .filter(|(_, f)| f.0 == k)
                    .map(|(it, _)| alto_item(it))
                    .fold(0.0, f64::max)
            })
            .collect();
        for (it, (fila, x)) in items.iter().zip(&filas) {
            let mut y = top + altos[..*fila].iter().sum::<f64>();
            for (t, s, p, col, f) in &it.renglones {
                y += s + 4.0;
                c.t(*x, y, t, *s, *p, col, "middle", f);
            }
            ancho = ancho.max(x + it.ancho / 2.0);
        }
        c.linea(
            0.0,
            y_dibujo - 8.0,
            ancho_dibujo,
            y_dibujo - 8.0,
            "strokeMuted",
            0.8,
            None,
            "2 3",
        );
    }

    let mut y = (y_dibujo + alto_dibujo + alto_rotulos).max(fondo_lineas + 24.0);
    if con_leyenda && leyenda_al_lado {
        let x0 = ancho_tabla + 40.0;
        c.t(x0, y + 10.0, "Líneas", 10.0, 700, "textMain", "start", SANS);
        for (k, (tipo, nombre, _)) in items_leyenda.iter().enumerate() {
            let yl = y + 28.0 + k as f64 * 17.0;
            muestra_linea(c, x0, yl, 40.0, tipo);
            c.t(
                x0 + 48.0,
                yl + 3.5,
                nombre,
                9.0,
                400,
                "textSub",
                "start",
                SANS,
            );
            ancho = ancho.max(x0 + 48.0 + ancho_texto(nombre, 9.0));
        }
    } else if con_leyenda {
        c.t(0.0, y + 4.0, "Líneas:", 9.0, 700, "textSub", "start", SANS);
        let (mut x, mut yl) = (46.0, y);
        let tope = ancho_leyenda_max.max(400.0);
        for (k, nombre, w) in &items_leyenda {
            if x + w > tope && x > 46.0 {
                x = 46.0;
                yl += 18.0;
            }
            muestra_linea(c, x, yl, 40.0, k);
            c.t(
                x + 46.0,
                yl + 3.5,
                nombre,
                9.0,
                400,
                "textSub",
                "start",
                SANS,
            );
            x += w;
            ancho = ancho.max(x - 18.0);
        }
        y += alto_leyenda;
    }
    if let Some(t) = &tabla {
        dibujar_tabla(c, t, 0.0, y);
        ancho = ancho.max(ancho_tabla);
        y += alto_tabla;
    }
    Ok((ancho.max(ancho_dibujo), y))
}

#[cfg(test)]
mod tests {
    use super::*;
    use dibu_core::Registro;
    use serde_json::json;

    fn registro() -> Registro {
        let mut reg = Registro::new();
        crate::registrar(&mut reg);
        reg
    }

    fn render(v: Value) -> Result<String, String> {
        registro()
            .renderizar(v.as_object().unwrap(), true)
            .map_err(|e| e.0)
    }

    fn lazo() -> Value {
        json!({
            "type": "process",
            "title": "Lazo de nivel",
            "equipment": [
                {"id": "T-101", "kind": "tank", "at": [2, 2], "name": "Tanque", "level": 0.6},
                {"id": "P-101", "kind": "pump", "at": [6, 4]},
                {"id": "LV-101", "kind": "control_valve", "at": [9, 3.55], "fail": "closed"}
            ],
            "instruments": [
                {"tag": "LT 101", "at": [0, 1]},
                {"tag": "LIC 101", "at": [4, 0], "location": "dcs"}
            ],
            "lines": [
                {"from": "T-101", "to": "P-101.suction", "label": "2\"-P-101", "stream": 1},
                {"from": "P-101.discharge", "to": "LV-101.in", "stream": 2},
                {"from": "LV-101.out", "to": [12, 3.55]},
                {"from": "LT 101", "to": "LIC 101", "kind": "electric"},
                {"from": "LIC 101", "to": "LV-101.actuator", "kind": "pneumatic"}
            ]
        })
    }

    #[test]
    fn lazo_simple_sin_pagina() {
        let svg = render(lazo()).unwrap();
        assert!(svg.starts_with("<svg") && !svg.contains("NaN"));
        assert!(svg.contains(">T-101<") && svg.contains(">LIC<") && svg.contains(">FC<"));
        assert!(
            svg.contains("stroke-dasharray=\"6 3\""),
            "la señal eléctrica va a trazos"
        );
        assert!(svg.contains(">señal neumática<"), "la leyenda");
    }

    #[test]
    fn en_pagina_la_grilla_llena_el_area() {
        let mut v = lazo();
        v["page"] = json!("A3");
        let svg = render(v).unwrap();
        assert!(svg.contains(r#"width="420mm" height="297mm""#));
        assert!(svg.contains(">Lazo de nivel<"), "el título va al cajetín");
        // La transformación del contenido no escala (la grilla ya llena el área).
        let i = svg.find("scale(").unwrap();
        let escala: f64 = svg[i + 6..].split(')').next().unwrap().parse().unwrap();
        assert!((0.9..=1.1).contains(&escala), "escala {escala}");
    }

    #[test]
    fn saltos_donde_se_cruzan_las_canierias() {
        let v = json!({
            "type": "process",
            "equipment": [
                {"id": "a", "kind": "node", "at": [0, 2]},
                {"id": "b", "kind": "node", "at": [6, 2]},
                {"id": "c", "kind": "node", "at": [3, 0]},
                {"id": "d", "kind": "node", "at": [3, 4]}
            ],
            "lines": [{"from": "c", "to": "d"}, {"from": "a", "to": "b"}]
        });
        let svg = render(v.clone()).unwrap();
        assert_eq!(svg.matches(" A 4.5 4.5 0 0 1 ").count(), 1);
        let mut sin = v;
        sin["hops"] = json!(false);
        assert!(!render(sin).unwrap().contains(" A 4.5 4.5"));
    }

    #[test]
    fn una_salida_que_mira_al_reves_rodea_la_pieza() {
        let mut e = Equipo {
            id: "E-1".into(),
            kind: "heat_exchanger",
            tag: "E-1".into(),
            nombre: vec!["Calentador".into()],
            specs: vec![],
            u: (0.0, 0.0),
            fijo: false,
            tam: (2.4, 0.9),
            vertical: false,
            datos: Bloque::new(),
            x: 100.0,
            y: 50.0,
            w: 96.0,
            h: 36.0,
        };
        let (punto, dir) = e.puerto("tube_out").unwrap();
        let a = Extremo {
            punto,
            dir: Some(dir),
            pieza: Some(Pieza::Equipo(&e)),
        };
        let z = Extremo {
            punto: (300.0, punto.1),
            dir: None,
            pieza: None,
        };
        let ps = rutear(&a, &z, &[], None, 20.0, Auto::Normal, Entorno::default());
        // Ningún tramo pasa por adentro de la caja (52..148 × 32..68).
        for w in ps.windows(2) {
            let (x0, x1) = (w[0].0.min(w[1].0), w[0].0.max(w[1].0));
            let (y0, y1) = (w[0].1.min(w[1].1), w[0].1.max(w[1].1));
            assert!(
                !(x0 < 147.0 && x1 > 53.0 && y0 < 67.0 && y1 > 33.0),
                "{ps:?}"
            );
        }
        // Por abajo, y por debajo del rótulo (tag y nombre).
        assert!(
            ps.iter().any(|p| p.1 > 68.0 + e.alto_rotulo_abajo()),
            "{ps:?}"
        );
        // Con `route`, el autor manda: no rodea.
        assert!(
            rutear(
                &a,
                &z,
                &[],
                Some("hv"),
                20.0,
                Auto::Normal,
                Entorno::default()
            )
            .len()
                < ps.len()
        );
        // Un equipo de línea no rodea: la cañería lo atraviesa.
        e.kind = "valve";
        let a = Extremo {
            punto,
            dir: Some(dir),
            pieza: Some(Pieza::Equipo(&e)),
        };
        assert_eq!(
            rutear(&a, &z, &[], None, 20.0, Auto::Normal, Entorno::default()).len(),
            2
        );
    }

    #[test]
    fn puertos_y_rutas() {
        let mut reg = Registro::new();
        crate::registrar(&mut reg);
        let e = Equipo {
            id: "E-1".into(),
            kind: "heat_exchanger",
            tag: "E-1".into(),
            nombre: vec![],
            specs: vec![],
            u: (0.0, 0.0),
            fijo: true,
            tam: (2.4, 0.9),
            vertical: false,
            datos: Bloque::new(),
            x: 100.0,
            y: 50.0,
            w: 96.0,
            h: 36.0,
        };
        let ((x, y), d) = e.puerto("tube_in").unwrap();
        assert_eq!((x, d), (52.0, (-1.0, 0.0)));
        assert!((y - 41.0).abs() < 1e-9);
        assert_eq!(e.puerto("n@0.25").unwrap().0, (76.0, 32.0));
        assert!(e.puerto("discharge").unwrap_err().contains("shell_in"));
        assert!(e.puerto("n@3").unwrap_err().contains("de 0 a 1"));
        // Salida por un puerto: el primer tramo sigue su dirección.
        let a = Extremo {
            punto: (0.0, 0.0),
            dir: Some((0.0, -1.0)),
            pieza: None,
        };
        let z = Extremo {
            punto: (100.0, -50.0),
            dir: Some((-1.0, 0.0)),
            pieza: None,
        };
        let r = rutear(&a, &z, &[], None, 10.0, Auto::Normal, Entorno::default());
        assert_eq!(r, vec![(0.0, 0.0), (0.0, -50.0), (100.0, -50.0)]);
    }

    #[test]
    fn errores() {
        let err = |v: Value| render(v).unwrap_err();
        assert!(err(json!({"type": "process"})).contains("falta equipment"));
        assert!(err(
            json!({"type": "process", "equipment": [{"id": "x", "kind": "olla", "at": [0, 0]}]})
        )
        .contains("tank, vessel"));
        assert!(err(json!({"type": "process", "equipment": [{"id": "x", "kind": "tank", "at": [0, 0]}, {"id": "x", "kind": "pump", "at": [3, 0]}]})).contains("repetido"));
        assert!(err(json!({"type": "process", "equipment": [{"id": "x", "kind": "tank", "at": [0, 0]}], "lines": [{"from": "x", "to": "y"}]})).contains("no hay un equipo"));
        assert!(err(json!({"type": "process", "equipment": [{"id": "x", "kind": "pump", "at": [0, 0]}], "lines": [{"from": "x.feed", "to": [3, 0]}]})).contains("suction"));
        assert!(err(json!({"type": "process", "equipment": [{"id": "x", "kind": "tank", "at": [0, 0]}], "lines": [{"from": "x", "to": [3, 3], "kind": "vapor"}]})).contains("utility"));
        assert!(err(json!({"type": "process", "equipment": [{"id": "x", "kind": "tank", "at": [0, 0]}], "colour": 1})).contains("campo desconocido"));
        assert!(err(json!({"type": "process", "instruments": [{"tag": "TI 1", "at": [0, 0], "location": "nube"}]})).contains("panel_back"));
        assert!(err(json!({"type": "process", "equipment": [{"id": "x", "kind": "tank", "at": [0, 0]}], "streamTable": {"columns": ["a"], "rows": [[1, 2]]}})).contains("2 valores"));
    }

    #[test]
    fn todos_los_equipos_e_instrumentos_se_dibujan() {
        let equipos: Vec<Value> = EQUIPOS
            .iter()
            .enumerate()
            .map(|(i, (k, _, _))| json!({"id": format!("E{i}"), "kind": k, "at": [(i % 7) as f64 * 4.0, (i / 7) as f64 * 5.0], "name": "Equipo", "level": 0.5}))
            .collect();
        let instrumentos: Vec<Value> = UBICACIONES
            .iter()
            .enumerate()
            .map(|(i, u)| json!({"tag": format!("TIC {i}"), "at": [i as f64 * 2.0, 22], "location": u}))
            .collect();
        let lineas: Vec<Value> = LINEAS
            .iter()
            .enumerate()
            .map(|(i, (k, _))| json!({"from": [i as f64 * 3.0, 25], "to": [i as f64 * 3.0 + 2.0, 25], "kind": k}))
            .collect();
        for pagina in [
            json!(null),
            json!({"size": "A2", "orientation": "portrait"}),
        ] {
            let mut v = json!({"type": "process", "equipment": equipos, "instruments": instrumentos, "lines": lineas, "banner": true});
            if !pagina.is_null() {
                v["page"] = pagina;
            }
            let svg = render(v).unwrap();
            assert!(!svg.contains("NaN") && !svg.contains("inf"));
        }
    }
}
