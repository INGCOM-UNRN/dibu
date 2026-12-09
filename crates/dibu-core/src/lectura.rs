//! Lectores tipados de `Bloque` conscientes de `!blank`, validaciones de rango y utilidades de
//! error compartidas entre todas las familias de diagramas.

use crate::{
    fmt_num_clean, numero_mostrado, plano_numerico, valor_str, Bloque, ErrorDiagrama, Punto,
};
use serde_json::Value;

/// Cotas para que un bloque malicioso o con errores no genere SVG gigantes.
pub const MAX_FILAS: usize = 400;
pub const MAX_ITEMS: usize = 256;

pub fn err(msg: impl Into<String>) -> ErrorDiagrama {
    ErrorDiagrama::new(msg)
}

/// Prefija el mensaje de error con el tipo (`tipo: …`) si todavía no lo tiene.
pub fn envolver_tipo(
    tipo: &str,
    res: Result<Punto, ErrorDiagrama>,
) -> Result<Punto, ErrorDiagrama> {
    res.map_err(|e| {
        if e.0.starts_with(&format!("{tipo}: ")) {
            e
        } else {
            ErrorDiagrama::new(format!("{tipo}: {}", e.0))
        }
    })
}

/// Alias breve de [`envolver_tipo`].
pub fn envolver(tipo: &str, res: Result<Punto, ErrorDiagrama>) -> Result<Punto, ErrorDiagrama> {
    envolver_tipo(tipo, res)
}

/// Lee un número finito desde un `Value`, respetando marcas `!blank` y coma decimal.
pub fn num(v: &Value) -> Option<f64> {
    match &*plano_numerico(v) {
        Value::Number(n) => n.as_f64().filter(|x| x.is_finite()),
        Value::String(s) => s
            .trim()
            .replace(',', ".")
            .parse::<f64>()
            .ok()
            .filter(|x| x.is_finite()),
        _ => None,
    }
}

pub fn num_b(b: &Bloque, clave: &str, defecto: f64) -> f64 {
    b.get(clave).and_then(num).unwrap_or(defecto)
}

/// Número obligatorio dentro de un rango `[lo, hi]`.
pub fn num_req(b: &Bloque, clave: &str, lo: f64, hi: f64) -> Result<f64, ErrorDiagrama> {
    let v = b
        .get(clave)
        .and_then(num)
        .ok_or_else(|| err(format!("falta '{clave}' (número)")))?;
    if v < lo || v > hi {
        return Err(err(format!(
            "'{clave}' tiene que estar entre {} y {}",
            fmt_num_clean(lo),
            fmt_num_clean(hi)
        )));
    }
    Ok(v)
}

pub fn entero_b(
    b: &Bloque,
    clave: &str,
    defecto: i64,
    lo: i64,
    hi: i64,
) -> Result<i64, ErrorDiagrama> {
    match b.get(clave) {
        None | Some(Value::Null) => Ok(defecto),
        Some(v) => {
            let x =
                num(v).ok_or_else(|| err(format!("'{clave}' tiene que ser un número entero")))?;
            if x.fract() != 0.0 {
                return Err(err(format!("'{clave}' tiene que ser un número entero")));
            }
            let x = x as i64;
            if x < lo || x > hi {
                return Err(err(format!("'{clave}' tiene que estar entre {lo} y {hi}")));
            }
            Ok(x)
        }
    }
}

pub fn texto_v(v: &Value) -> String {
    valor_str(v)
}

/// Lee un campo de texto opcional de un `Bloque`, devolviendo cadena vacía si falta o es `null`.
pub fn texto_opt(b: &Bloque, clave: &str) -> String {
    b.get(clave)
        .filter(|v| !v.is_null())
        .map(valor_str)
        .unwrap_or_default()
}

pub fn str_b(b: &Bloque, clave: &str, defecto: &str) -> String {
    b.get(clave)
        .filter(|v| !v.is_null())
        .map(valor_str)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| defecto.to_string())
}

/// Lista obligatoria (o vacía si `opcional`), con cota de largo [`MAX_ITEMS`].
pub fn lista<'a>(b: &'a Bloque, clave: &str, opcional: bool) -> Result<&'a [Value], ErrorDiagrama> {
    match b.get(clave) {
        Some(Value::Array(a)) => {
            if a.len() > MAX_ITEMS {
                return Err(err(format!(
                    "'{clave}' admite como máximo {MAX_ITEMS} elementos"
                )));
            }
            Ok(a.as_slice())
        }
        None | Some(Value::Null) if opcional => Ok(&[]),
        None | Some(Value::Null) => Err(err(format!("falta '{clave}' (lista)"))),
        _ => Err(err(format!("'{clave}' tiene que ser una lista"))),
    }
}

pub fn lista_num(b: &Bloque, clave: &str, opcional: bool) -> Result<Vec<f64>, ErrorDiagrama> {
    lista(b, clave, opcional)?
        .iter()
        .map(|v| num(v).ok_or_else(|| err(format!("'{clave}' tiene que contener números"))))
        .collect()
}

pub fn lista_str(b: &Bloque, clave: &str, opcional: bool) -> Result<Vec<String>, ErrorDiagrama> {
    Ok(lista(b, clave, opcional)?.iter().map(valor_str).collect())
}

/// Elige una opción de un conjunto cerrado (sin distinguir mayúsculas).
pub fn opcion(
    b: &Bloque,
    clave: &str,
    opciones: &[&str],
    defecto: &str,
) -> Result<String, ErrorDiagrama> {
    let v = str_b(b, clave, defecto).to_lowercase();
    if opciones.contains(&v.as_str()) {
        Ok(v)
    } else {
        Err(err(format!(
            "'{clave}' no admite {v:?} (opciones: {})",
            opciones.join(", ")
        )))
    }
}

/// Formato numérico corto con coma decimal. Un número en blanco del bloque sale en blanco.
pub fn fmt(x: f64, decimales: usize) -> String {
    numero_mostrado(x, fmt_sin_blanco(x, decimales))
}

/// `fmt`, sin dejar en blanco los números en blanco (para cálculos con el texto).
pub fn fmt_sin_blanco(x: f64, decimales: usize) -> String {
    if !x.is_finite() {
        return "—".into();
    }
    if (x - x.round()).abs() < 1e-9 {
        return format!("{}", x.round() as i64);
    }
    let s = format!("{x:.decimales$}");
    let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    s.replace('.', ",")
}
