//! Cálculos químicos para los diagramas de `dibu-chem`: configuraciones electrónicas, orbitales
//! moleculares de diatómicas, titulaciones y especiación ácido-base, cinética, diagramas de fases,
//! curvas de calentamiento, electroquímica, celdas unidad, RMN, orgánica e inorgánica.

use dibu_core::{Bloque, ErrorDiagrama};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::PI;
use std::fmt;

pub const R: f64 = 8.314462618; // J/(mol·K)
pub const F: f64 = 96485.33212; // C/mol
pub const NA: f64 = 6.02214076e23;
pub const KW: f64 = 1e-14; // a 25 °C

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorQuimica(pub String);

impl fmt::Display for ErrorQuimica {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ErrorQuimica {}

impl From<ErrorQuimica> for ErrorDiagrama {
    fn from(e: ErrorQuimica) -> Self {
        ErrorDiagrama::new(e.0)
    }
}

/// Formatea un `f64` al estilo `{x:g}` de Python (6 cifras significativas, sin ceros finales
/// innecesarios y con punto decimal).
/// Un número en blanco del bloque sale en blanco.
pub fn fmt_g_py(x: f64) -> String {
    fmt_g_py_crudo(x)
}

fn fmt_g_py_crudo(x: f64) -> String {
    if !x.is_finite() {
        return x.to_string();
    }
    if x == 0.0 {
        return "0".to_string();
    }
    let s = format!("{x:.5e}");
    let Some((mantisa_raw, exp_raw)) = s.split_once('e') else {
        return s;
    };
    let exp: i32 = exp_raw.parse().unwrap_or(0);
    if (-4..6).contains(&exp) {
        let dec = (5 - exp).max(0) as usize;
        let mut out = format!("{x:.dec$}");
        recortar_ceros_decimales(&mut out);
        if out == "-0" {
            "0".to_string()
        } else {
            out
        }
    } else {
        let mut mantisa = mantisa_raw.to_string();
        recortar_ceros_decimales(&mut mantisa);
        if exp < 0 {
            format!("{mantisa}e-{:02}", -exp)
        } else {
            format!("{mantisa}e+{exp:02}")
        }
    }
}

fn recortar_ceros_decimales(s: &mut String) {
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
}

/// Convierte un `Value` JSON/YAML a `f64` finito con validación opcional de positividad y mínimo.
pub fn num(
    valor: &Value,
    donde: &str,
    positivo: bool,
    minimo: Option<f64>,
) -> Result<f64, ErrorQuimica> {
    let valor = &*dibu_core::plano_numerico(valor);
    let x = match valor {
        Value::Number(n) => n
            .as_f64()
            .ok_or_else(|| ErrorQuimica(format!("{donde}: {valor} no es un número")))?,
        Value::String(s) => s
            .trim()
            .parse::<f64>()
            .map_err(|_| ErrorQuimica(format!("{donde}: '{s}' no es un número")))?,
        _ => {
            return Err(ErrorQuimica(format!("{donde}: {valor} no es un número")));
        }
    };
    if !x.is_finite() {
        return Err(ErrorQuimica(format!(
            "{donde}: tiene que ser un número finito"
        )));
    }
    if positivo && x <= 0.0 {
        return Err(ErrorQuimica(format!("{donde}: tiene que ser positivo")));
    }
    if let Some(m) = minimo {
        if x < m {
            return Err(ErrorQuimica(format!(
                "{donde}: tiene que ser al menos {}",
                fmt_g_py(m)
            )));
        }
    }
    Ok(x)
}

/// Extrae un entero exacto de un `Value` JSON/YAML (rechaza booleanos, NaN, infinitos y decimales no enteros).
pub fn entero_val(valor: &Value, donde: &str) -> Result<i32, ErrorQuimica> {
    let valor = &*dibu_core::plano_numerico(valor);
    match valor {
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i32::try_from(i)
                    .map_err(|_| ErrorQuimica(format!("{donde}: {valor} fuera de rango entero")))
            } else if let Some(u) = n.as_u64() {
                i32::try_from(u)
                    .map_err(|_| ErrorQuimica(format!("{donde}: {valor} fuera de rango entero")))
            } else if let Some(f) = n.as_f64() {
                if f.is_finite()
                    && (f - f.round()).abs() < 1e-12
                    && f >= i32::MIN as f64
                    && f <= i32::MAX as f64
                {
                    Ok(f.round() as i32)
                } else {
                    Err(ErrorQuimica(format!("{donde}: {valor} no es un entero")))
                }
            } else {
                Err(ErrorQuimica(format!("{donde}: {valor} no es un entero")))
            }
        }
        Value::String(s) => s
            .trim()
            .parse::<i32>()
            .map_err(|_| ErrorQuimica(format!("{donde}: '{s}' no es un entero"))),
        _ => Err(ErrorQuimica(format!("{donde}: {valor} no es un entero"))),
    }
}

/// Normaliza un `Option<&Value>` a una lista de referencias: `None`/`Null` → vacío, array → elementos, escalar → `[v]`.
pub fn lista(valor: Option<&Value>) -> Vec<&Value> {
    match valor {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(arr)) => arr.iter().collect(),
        Some(v) => vec![v],
    }
}

fn val_a_texto_raw(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => if *b { "true" } else { "false" }.to_string(),
        _ => v.to_string(),
    }
}

fn es_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(m) => !m.is_empty(),
    }
}

mod electro_rmn_organica;
mod equilibrio_fases;
mod estructura;
mod inorganica_calc;

pub use electro_rmn_organica::*;
pub use equilibrio_fases::*;
pub use estructura::*;
pub use inorganica_calc::*;

#[cfg(test)]
mod tests;
