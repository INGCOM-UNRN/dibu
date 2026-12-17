//! Recta numérica (`number_line`): notación de intervalos, semirrectas, puntos y filas apiladas
//! con resaltes personalizables.

use crate::expr::{evaluar, parsear};
use dibu_core::lectura::*;
use dibu_core::{
    bool_opt, encabezado, valor_str, Bloque, ErrorDiagrama, Lienzo, Punto, MONO, SANS,
};
use serde_json::Value;
use std::f64::consts::{E, PI, SQRT_2};

const ANCHO_DEFECTO: f64 = 520.0;
const EXT_FLECHA: f64 = 24.0;
const ALTO_FILA_BASE: f64 = 66.0;
const MAX_FILAS: usize = 12;
const MAX_INTERVALOS: usize = 32;
const MAX_PUNTOS: usize = 64;
const MAX_SALTOS: usize = 32;
const MAX_SONDAS: usize = 16;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EscalaRecta {
    Lineal,
    Log,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UnidadSimbolica {
    Pi,
    PiMedios,
    E,
    Sqrt2,
}

impl UnidadSimbolica {
    fn valor(self) -> f64 {
        match self {
            Self::Pi => PI,
            Self::PiMedios => PI / 2.0,
            Self::E => E,
            Self::Sqrt2 => SQRT_2,
        }
    }

    fn formatear(self, v: f64) -> String {
        if v.abs() < 1e-9 {
            return "0".to_string();
        }
        match self {
            Self::Pi | Self::PiMedios => {
                // Formatear como múltiplos de π/2 (si es múltiplo entero de π, simplificar)
                let medios = (v / (PI / 2.0)).round() as i64;
                if (v - medios as f64 * (PI / 2.0)).abs() < 1e-6 {
                    let signo = if medios < 0 { "−" } else { "" };
                    let m = medios.abs();
                    if m % 2 == 0 {
                        let k = m / 2;
                        if k == 1 {
                            return format!("{signo}π");
                        }
                        return format!("{signo}{k}π");
                    }
                    if m == 1 {
                        return format!("{signo}π/2");
                    }
                    return format!("{signo}{m}π/2");
                }
                fmt_num_recta(v)
            }
            Self::E => {
                let k = (v / E).round() as i64;
                if (v - k as f64 * E).abs() < 1e-6 {
                    let signo = if k < 0 { "−" } else { "" };
                    let a = k.abs();
                    return if a == 1 {
                        format!("{signo}e")
                    } else {
                        format!("{signo}{a}e")
                    };
                }
                fmt_num_recta(v)
            }
            Self::Sqrt2 => {
                let k = (v / SQRT_2).round() as i64;
                if (v - k as f64 * SQRT_2).abs() < 1e-6 {
                    let signo = if k < 0 { "−" } else { "" };
                    let a = k.abs();
                    return if a == 1 {
                        format!("{signo}√2")
                    } else {
                        format!("{signo}{a}√2")
                    };
                }
                fmt_num_recta(v)
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct SaltoRecta {
    pub desde: f64,
    pub hasta: f64,
    pub etiqueta: Option<String>,
    pub color: Option<String>,
    pub abajo: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NotacionExtremo {
    Circulos,
    Corchetes,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EstiloResalte {
    Barra,
    Banda,
    Rayado,
    Punteado,
}

#[derive(Clone, Debug)]
pub struct Intervalo {
    pub desde: Option<f64>,
    pub hasta: Option<f64>,
    pub izq_abierto: bool,
    pub der_abierto: bool,
    pub etiqueta: Option<String>,
    pub color: Option<String>,
    pub estilo: EstiloResalte,
    pub nivel: i32,
    pub inalcanzable: bool,
}

#[derive(Clone, Debug)]
pub struct SondaRecta {
    pub valor: f64,
    pub etiqueta: Option<String>,
    pub color: Option<String>,
}

#[derive(Clone, Debug)]
pub struct PuntoRecta {
    pub valor: f64,
    pub etiqueta: Option<String>,
    pub abierto: bool,
    pub color: Option<String>,
    pub abajo: bool,
}

#[derive(Clone, Debug)]
struct FilaRecta {
    etiqueta: Option<String>,
    notacion: NotacionExtremo,
    intervalos: Vec<Intervalo>,
    puntos: Vec<PuntoRecta>,
    saltos: Vec<SaltoRecta>,
}

// ---------------------------------------------------------------------------
// Parseo de extremos, intervalos y colores
// ---------------------------------------------------------------------------

fn evaluar_numero_o_expr(v: &Value, campo: &str) -> Result<f64, ErrorDiagrama> {
    if let Some(n) = num(v) {
        if n.is_finite() {
            return Ok(n);
        }
        return Err(err(format!("'{campo}' debe ser un número finito")));
    }
    if let Some(s) = v.as_str() {
        return evaluar_texto_num(s, campo);
    }
    Err(err(format!("'{campo}' debe ser un número o expresión")))
}

fn evaluar_texto_num(s: &str, campo: &str) -> Result<f64, ErrorDiagrama> {
    let t = s.trim();
    if t.is_empty() {
        return Err(err(format!("'{campo}' está vacío")));
    }
    if let Ok(n) = t.parse::<f64>() {
        if n.is_finite() {
            return Ok(n);
        }
    }
    let expr = parsear(t, "x").map_err(|_| err(format!("'{campo}': valor inválido '{t}'")))?;
    let val = evaluar(&expr, 0.0);
    if !val.is_finite() {
        return Err(err(format!("'{campo}': '{t}' no produce un número finito")));
    }
    Ok(val)
}

fn es_inf_neg(s: &str) -> bool {
    matches!(
        s.trim().to_ascii_lowercase().as_str(),
        "-inf" | "-infinity" | "-∞" | "−inf" | "−∞"
    )
}

fn es_inf_pos(s: &str) -> bool {
    matches!(
        s.trim().to_ascii_lowercase().as_str(),
        "inf" | "+inf" | "infinity" | "+infinity" | "∞" | "+∞"
    )
}

/// Parsea una cadena en notación de intervalos: `[a, b]`, `(a, b)`, `(-∞, 3]`, `[2, +inf)`, etc.
pub fn parsear_notacion_intervalo(s: &str) -> Result<Intervalo, ErrorDiagrama> {
    let t = s.trim();
    let mut chars = t.chars();
    let izq_abierto = match chars.next() {
        Some('(') => true,
        Some('[') => false,
        _ => {
            return Err(err(format!(
                "intervalo inválido '{t}': debe empezar con '[' o '('"
            )));
        }
    };
    let der_abierto = match chars.next_back() {
        Some(')') => true,
        Some(']') => false,
        _ => {
            return Err(err(format!(
                "intervalo inválido '{t}': debe terminar con ']' o ')'"
            )));
        }
    };
    let interior = chars.as_str();
    let sep = if interior.contains(';') { ';' } else { ',' };
    let partes: Vec<&str> = interior.split(sep).collect();
    if partes.len() != 2 {
        return Err(err(format!(
            "intervalo inválido '{t}': se esperan dos extremos separados por ',' o ';'"
        )));
    }
    let p_izq = partes[0].trim();
    let p_der = partes[1].trim();

    let desde = if es_inf_neg(p_izq) {
        if !izq_abierto {
            return Err(err(format!(
                "intervalo inválido '{t}': −∞ debe ir abierto con '('"
            )));
        }
        None
    } else if es_inf_pos(p_izq) {
        return Err(err(format!(
            "intervalo inválido '{t}': el extremo izquierdo no puede ser +∞"
        )));
    } else {
        Some(evaluar_texto_num(p_izq, "interval")?)
    };

    let hasta = if es_inf_pos(p_der) {
        if !der_abierto {
            return Err(err(format!(
                "intervalo inválido '{t}': +∞ debe ir abierto con ')'"
            )));
        }
        None
    } else if es_inf_neg(p_der) {
        return Err(err(format!(
            "intervalo inválido '{t}': el extremo derecho no puede ser −∞"
        )));
    } else {
        Some(evaluar_texto_num(p_der, "interval")?)
    };

    if let (Some(a), Some(b)) = (desde, hasta) {
        if a > b {
            return Err(err(format!(
                "intervalo inválido '{t}': el extremo izquierdo ({a}) es mayor que el derecho ({b})"
            )));
        }
    }

    Ok(Intervalo {
        desde,
        hasta,
        izq_abierto,
        der_abierto,
        etiqueta: None,
        color: None,
        estilo: EstiloResalte::Barra,
        nivel: 0,
        inalcanzable: false,
    })
}

fn normalizar_ineq(s: &str) -> String {
    s.replace('≤', "<=")
        .replace('≥', ">=")
        .replace('−', "-")
        .trim()
        .to_string()
}

fn es_var_unica(s: &str) -> bool {
    let t = s.trim();
    t.len() == 1 && t.chars().all(|c| c.is_ascii_alphabetic())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OpRel {
    Lt,
    Le,
    Gt,
    Ge,
}

fn buscar_ops_rel(s: &str) -> Vec<(usize, usize, OpRel)> {
    let bytes = s.as_bytes();
    let mut ops = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'<' {
            if i + 1 < bytes.len() && bytes[i + 1] == b'=' {
                ops.push((i, i + 2, OpRel::Le));
                i += 2;
                continue;
            }
            ops.push((i, i + 1, OpRel::Lt));
            i += 1;
        } else if bytes[i] == b'>' {
            if i + 1 < bytes.len() && bytes[i + 1] == b'=' {
                ops.push((i, i + 2, OpRel::Ge));
                i += 2;
                continue;
            }
            ops.push((i, i + 1, OpRel::Gt));
            i += 1;
        } else {
            i += 1;
        }
    }
    ops
}

fn iv_nuevo(
    desde: Option<f64>,
    hasta: Option<f64>,
    izq_abierto: bool,
    der_abierto: bool,
) -> Intervalo {
    Intervalo {
        desde,
        hasta,
        izq_abierto: desde.is_none() || izq_abierto,
        der_abierto: hasta.is_none() || der_abierto,
        etiqueta: None,
        color: None,
        estilo: EstiloResalte::Barra,
        nivel: 0,
        inalcanzable: false,
    }
}

/// Parsea el interior de `|x - c|`, `|x + c|` o `|x|` y devuelve el centro `c`.
fn parsear_centro_abs(interior: &str) -> Option<f64> {
    let t = interior.trim();
    if es_var_unica(t) {
        return Some(0.0);
    }
    let mut chars = t.chars();
    let primero = chars.next()?;
    if !primero.is_ascii_alphabetic() {
        return None;
    }
    let resto = chars.as_str().trim();
    if let Some(der) = resto.strip_prefix('-') {
        let c = evaluar_texto_num(der, "inecuación").ok()?;
        Some(c)
    } else if let Some(der) = resto.strip_prefix('+') {
        let c = evaluar_texto_num(der, "inecuación").ok()?;
        Some(-c)
    } else {
        None
    }
}

/// Parsea una inecuación simple (`x >= -2`), doble (`-1 < x <= 4`) o con valor absoluto (`|x - 2| < 3`).
pub fn parsear_inecuacion(s: &str) -> Result<Vec<Intervalo>, ErrorDiagrama> {
    let norm = normalizar_ineq(s);
    let ops = buscar_ops_rel(&norm);
    if ops.is_empty() || ops.len() > 2 {
        return Err(err(format!(
            "inecuación inválida '{s}': usá algo como \"x >= -2\", \"-1 < x <= 4\" o \"|x - 2| < 3\""
        )));
    }
    if ops.len() == 2 {
        let (s1, e1, op1) = ops[0];
        let (s2, e2, op2) = ops[1];
        let izq = norm[..s1].trim();
        let med = norm[e1..s2].trim();
        let der = norm[e2..].trim();
        if !es_var_unica(med) {
            return Err(err(format!(
                "inecuación compuesta inválida '{s}': se espera una variable en el medio"
            )));
        }
        let a = evaluar_texto_num(izq, "inecuación")?;
        let b = evaluar_texto_num(der, "inecuación")?;
        return match (op1, op2) {
            (OpRel::Lt | OpRel::Le, OpRel::Lt | OpRel::Le) => {
                if a > b {
                    return Err(err(format!("inecuación inválida '{s}': {a} > {b}")));
                }
                Ok(vec![iv_nuevo(
                    Some(a),
                    Some(b),
                    op1 == OpRel::Lt,
                    op2 == OpRel::Lt,
                )])
            }
            (OpRel::Gt | OpRel::Ge, OpRel::Gt | OpRel::Ge) => {
                if b > a {
                    return Err(err(format!("inecuación inválida '{s}': {b} > {a}")));
                }
                Ok(vec![iv_nuevo(
                    Some(b),
                    Some(a),
                    op2 == OpRel::Gt,
                    op1 == OpRel::Gt,
                )])
            }
            _ => Err(err(format!("inecuación compuesta inconsistente '{s}'"))),
        };
    }

    let (s1, e1, op) = ops[0];
    let izq = norm[..s1].trim();
    let der = norm[e1..].trim();

    // Caso valor absoluto a la izquierda: |x - c| op r
    if let Some(interior) = izq.strip_prefix('|').and_then(|t| t.strip_suffix('|')) {
        let c = parsear_centro_abs(interior)
            .ok_or_else(|| err(format!("inecuación de valor absoluto inválida '{s}'")))?;
        let r = evaluar_texto_num(der, "inecuación")?;
        return match op {
            OpRel::Lt | OpRel::Le => {
                if r < 0.0 || (r == 0.0 && op == OpRel::Lt) {
                    Ok(Vec::new())
                } else {
                    Ok(vec![iv_nuevo(
                        Some(c - r),
                        Some(c + r),
                        op == OpRel::Lt,
                        op == OpRel::Lt,
                    )])
                }
            }
            OpRel::Gt | OpRel::Ge => {
                if r < 0.0 || (r == 0.0 && op == OpRel::Ge) {
                    Ok(vec![iv_nuevo(None, None, true, true)])
                } else {
                    Ok(vec![
                        iv_nuevo(None, Some(c - r), true, op == OpRel::Gt),
                        iv_nuevo(Some(c + r), None, op == OpRel::Gt, true),
                    ])
                }
            }
        };
    }

    if es_var_unica(izq) {
        let v = evaluar_texto_num(der, "inecuación")?;
        return Ok(vec![match op {
            OpRel::Lt => iv_nuevo(None, Some(v), true, true),
            OpRel::Le => iv_nuevo(None, Some(v), true, false),
            OpRel::Gt => iv_nuevo(Some(v), None, true, true),
            OpRel::Ge => iv_nuevo(Some(v), None, false, true),
        }]);
    }

    if es_var_unica(der) {
        let v = evaluar_texto_num(izq, "inecuación")?;
        return Ok(vec![match op {
            OpRel::Lt => iv_nuevo(Some(v), None, true, true),
            OpRel::Le => iv_nuevo(Some(v), None, false, true),
            OpRel::Gt => iv_nuevo(None, Some(v), true, true),
            OpRel::Ge => iv_nuevo(None, Some(v), true, false),
        }]);
    }

    Err(err(format!("inecuación inválida '{s}'")))
}

/// Parsea una cadena como notación de intervalo (`[-2, 3)`) o como inecuación (`|x - 1| < 2`).
pub fn parsear_notacion_o_inecuacion(s: &str) -> Result<Vec<Intervalo>, ErrorDiagrama> {
    let t = s.trim();
    if t.starts_with('[') || t.starts_with('(') {
        Ok(vec![parsear_notacion_intervalo(t)?])
    } else {
        parsear_inecuacion(t)
    }
}

// ---------------------------------------------------------------------------
// Álgebra de intervalos (unión, intersección, diferencia)
// ---------------------------------------------------------------------------

fn cmp_izq(a: &Intervalo, b: &Intervalo) -> std::cmp::Ordering {
    match (a.desde, b.desde) {
        (None, None) => std::cmp::Ordering::Equal,
        (None, Some(_)) => std::cmp::Ordering::Less,
        (Some(_), None) => std::cmp::Ordering::Greater,
        (Some(va), Some(vb)) => {
            if (va - vb).abs() < 1e-9 {
                a.izq_abierto.cmp(&b.izq_abierto)
            } else {
                va.total_cmp(&vb)
            }
        }
    }
}

fn cmp_der(a: &Intervalo, b: &Intervalo) -> std::cmp::Ordering {
    match (a.hasta, b.hasta) {
        (None, None) => std::cmp::Ordering::Equal,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (Some(_), None) => std::cmp::Ordering::Less,
        (Some(va), Some(vb)) => {
            if (va - vb).abs() < 1e-9 {
                // cerrado > abierto
                b.der_abierto.cmp(&a.der_abierto)
            } else {
                va.total_cmp(&vb)
            }
        }
    }
}

fn es_vacio(iv: &Intervalo) -> bool {
    if let (Some(a), Some(b)) = (iv.desde, iv.hasta) {
        a > b + 1e-9 || ((a - b).abs() < 1e-9 && (iv.izq_abierto || iv.der_abierto))
    } else {
        false
    }
}

fn normalizar_conj(ivs: &[Intervalo]) -> Vec<Intervalo> {
    let mut lista: Vec<Intervalo> = ivs.iter().filter(|iv| !es_vacio(iv)).cloned().collect();
    lista.sort_by(cmp_izq);
    let mut out: Vec<Intervalo> = Vec::new();
    for iv in lista {
        if let Some(ult) = out.last_mut() {
            let toca = match (ult.hasta, iv.desde) {
                (None, _) | (_, None) => true,
                (Some(uh), Some(id)) => {
                    uh > id + 1e-9
                        || ((uh - id).abs() < 1e-9 && (!ult.der_abierto || !iv.izq_abierto))
                }
            };
            if toca {
                if cmp_der(&iv, ult) == std::cmp::Ordering::Greater {
                    ult.hasta = iv.hasta;
                    ult.der_abierto = iv.der_abierto;
                }
                continue;
            }
        }
        out.push(iv);
    }
    out
}

pub fn unir_intervalos(a: &[Intervalo], b: &[Intervalo]) -> Vec<Intervalo> {
    let mut todos = Vec::with_capacity(a.len() + b.len());
    todos.extend_from_slice(a);
    todos.extend_from_slice(b);
    normalizar_conj(&todos)
}

pub fn intersectar_intervalos(a: &[Intervalo], b: &[Intervalo]) -> Vec<Intervalo> {
    let mut out = Vec::new();
    for x in a {
        for y in b {
            let (desde, izq_abierto) = match cmp_izq(x, y) {
                std::cmp::Ordering::Greater => (x.desde, x.izq_abierto),
                _ => (y.desde, y.izq_abierto),
            };
            let (hasta, der_abierto) = match cmp_der(x, y) {
                std::cmp::Ordering::Less => (x.hasta, x.der_abierto),
                _ => (y.hasta, y.der_abierto),
            };
            let iv = iv_nuevo(desde, hasta, izq_abierto, der_abierto);
            if !es_vacio(&iv) {
                out.push(iv);
            }
        }
    }
    normalizar_conj(&out)
}

fn complemento_intervalos(b: &[Intervalo]) -> Vec<Intervalo> {
    let norm = normalizar_conj(b);
    if norm.is_empty() {
        return vec![iv_nuevo(None, None, true, true)];
    }
    let mut out = Vec::new();
    let mut cur_desde: Option<f64> = None;
    let mut cur_izq_ab = true;
    for iv in &norm {
        if let Some(d) = iv.desde {
            let tramo = iv_nuevo(cur_desde, Some(d), cur_izq_ab, !iv.izq_abierto);
            if !es_vacio(&tramo) {
                out.push(tramo);
            }
        }
        match iv.hasta {
            None => return out,
            Some(h) => {
                cur_desde = Some(h);
                cur_izq_ab = !iv.der_abierto;
            }
        }
    }
    out.push(iv_nuevo(cur_desde, None, cur_izq_ab, true));
    out
}

pub fn diferencia_intervalos(a: &[Intervalo], b: &[Intervalo]) -> Vec<Intervalo> {
    let comp = complemento_intervalos(b);
    intersectar_intervalos(a, &comp)
}

fn leer_notacion(
    v: Option<&Value>,
    defecto: NotacionExtremo,
) -> Result<NotacionExtremo, ErrorDiagrama> {
    match v {
        None | Some(Value::Null) => Ok(defecto),
        Some(Value::String(s)) => match s.as_str() {
            "circles" | "circulos" | "dots" => Ok(NotacionExtremo::Circulos),
            "brackets" | "corchetes" => Ok(NotacionExtremo::Corchetes),
            otro => Err(err(format!(
                "'notation' inválido: '{otro}' (valores: circles, brackets)"
            ))),
        },
        _ => Err(err("'notation' debe ser 'circles' o 'brackets'")),
    }
}

fn leer_estilo(v: Option<&Value>) -> Result<EstiloResalte, ErrorDiagrama> {
    match v {
        None | Some(Value::Null) => Ok(EstiloResalte::Barra),
        Some(Value::String(s)) => match s.as_str() {
            "bar" | "barra" | "solid" => Ok(EstiloResalte::Barra),
            "band" | "banda" | "fill" | "shaded" => Ok(EstiloResalte::Banda),
            "hatch" | "rayado" | "striped" => Ok(EstiloResalte::Rayado),
            "dashed" | "punteado" => Ok(EstiloResalte::Punteado),
            otro => Err(err(format!(
                "'style' inválido: '{otro}' (valores: bar, band, hatch, dashed)"
            ))),
        },
        _ => Err(err("'style' debe ser texto (bar, band, hatch, dashed)")),
    }
}

fn validar_hex(s: &str) -> bool {
    let Some(resto) = s.strip_prefix('#') else {
        return false;
    };
    (resto.len() == 3 || resto.len() == 6) && resto.bytes().all(|b| b.is_ascii_hexdigit())
}

fn resolver_color(c: &Lienzo, espec: Option<&str>, indice: usize) -> Result<String, ErrorDiagrama> {
    let es_tinta = c.pal.accent_primary == "#000000";
    let es_oscuro = c.pal.background == "#0f172a";

    let Some(nombre) = espec else {
        if es_tinta {
            const CICLO_TINTA: [&str; 4] = ["#000000", "#334155", "#475569", "#1e293b"];
            return Ok(CICLO_TINTA[indice % CICLO_TINTA.len()].to_string());
        }
        if indice == 0 {
            return Ok(c.pal.accent_primary.to_string());
        }
        const CICLO_CLARO: [&str; 6] = [
            "#1d4ed8", "#dc2626", "#16a34a", "#d97706", "#7c3aed", "#0d9488",
        ];
        const CICLO_OSCURO: [&str; 6] = [
            "#60a5fa", "#f87171", "#4ade80", "#fbbf24", "#a78bfa", "#2dd4bf",
        ];
        let ciclo = if es_oscuro {
            &CICLO_OSCURO
        } else {
            &CICLO_CLARO
        };
        return Ok(ciclo[indice % ciclo.len()].to_string());
    };

    let t = nombre.trim();
    if validar_hex(t) {
        return Ok(t.to_string());
    }
    let low = t.to_ascii_lowercase();
    let hex = match low.as_str() {
        "primary" | "accent" => return Ok(c.pal.accent_primary.to_string()),
        "main" | "black" | "negro" => return Ok(c.pal.stroke_main.to_string()),
        "muted" | "gray" | "grey" | "gris" => return Ok(c.pal.stroke_muted.to_string()),
        "blue" | "azul" => {
            if es_oscuro {
                "#60a5fa"
            } else {
                "#2563eb"
            }
        }
        "red" | "rojo" => {
            if es_oscuro {
                "#f87171"
            } else {
                "#dc2626"
            }
        }
        "green" | "verde" => {
            if es_oscuro {
                "#4ade80"
            } else {
                "#16a34a"
            }
        }
        "amber" | "ambar" | "yellow" | "amarillo" => {
            if es_oscuro {
                "#fbbf24"
            } else {
                "#d97706"
            }
        }
        "orange" | "naranja" => {
            if es_oscuro {
                "#fb923c"
            } else {
                "#ea580c"
            }
        }
        "purple" | "violeta" | "morado" => {
            if es_oscuro {
                "#a78bfa"
            } else {
                "#7c3aed"
            }
        }
        "teal" | "cyan" | "celeste" => {
            if es_oscuro {
                "#2dd4bf"
            } else {
                "#0d9488"
            }
        }
        "pink" | "rosa" => {
            if es_oscuro {
                "#f472b6"
            } else {
                "#db2777"
            }
        }
        _ => {
            return Err(err(format!(
                "color inválido '{t}': usá un nombre (blue, red, green, amber, orange, purple, teal, pink, gray) o #rrggbb"
            )));
        }
    };
    Ok(hex.to_string())
}

fn es_verdad(v: &Value) -> bool {
    match v {
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
        Value::String(s) => !s.is_empty() && s != "false" && s != "0",
        _ => false,
    }
}

fn leer_extremo_obj(v: Option<&Value>, es_izq: bool) -> Result<Option<f64>, ErrorDiagrama> {
    match v {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) if es_izq && es_inf_neg(s) => Ok(None),
        Some(Value::String(s)) if !es_izq && es_inf_pos(s) => Ok(None),
        Some(val) => Ok(Some(evaluar_numero_o_expr(
            val,
            if es_izq { "from" } else { "to" },
        )?)),
    }
}

fn parsear_intervalos(val: Option<&Value>) -> Result<Vec<Intervalo>, ErrorDiagrama> {
    let Some(v) = val else {
        return Ok(Vec::new());
    };
    if v.is_null() {
        return Ok(Vec::new());
    }
    let items: Vec<&Value> = match v {
        Value::Array(a) => a.iter().collect(),
        Value::String(_) | Value::Object(_) => vec![v],
        _ => return Err(err("'intervals' debe ser una lista o un intervalo")),
    };
    if items.len() > MAX_INTERVALOS {
        return Err(err(format!(
            "demasiados intervalos (máximo {MAX_INTERVALOS})"
        )));
    }
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        if let Some(s) = item.as_str() {
            out.extend(parsear_notacion_o_inecuacion(s)?);
        } else if let Some(obj) = item.as_object() {
            let mut ivs = if let Some(iv_v) = obj.get("interval") {
                let s = iv_v.as_str().ok_or_else(|| {
                    err("'interval' debe ser una cadena como \"[-2, 3)\" o \"|x-1| < 2\"")
                })?;
                parsear_notacion_o_inecuacion(s)?
            } else {
                let desde = leer_extremo_obj(obj.get("from"), true)?;
                let hasta = leer_extremo_obj(obj.get("to"), false)?;
                let ambos_abiertos = obj.get("open").is_some_and(es_verdad);
                let izq_abierto = match obj.get("leftOpen") {
                    Some(v) => es_verdad(v),
                    None => desde.is_none() || ambos_abiertos,
                };
                let der_abierto = match obj.get("rightOpen") {
                    Some(v) => es_verdad(v),
                    None => hasta.is_none() || ambos_abiertos,
                };
                if let (Some(a), Some(b)) = (desde, hasta) {
                    if a > b {
                        return Err(err(format!("intervalo inválido: from ({a}) > to ({b})")));
                    }
                }
                vec![Intervalo {
                    desde,
                    hasta,
                    izq_abierto,
                    der_abierto,
                    etiqueta: None,
                    color: None,
                    estilo: EstiloResalte::Barra,
                    nivel: 0,
                    inalcanzable: false,
                }]
            };
            let inalcanzable = obj
                .get("unreachable")
                .or_else(|| obj.get("shadowed"))
                .is_some_and(es_verdad);
            let etiqueta = obj
                .get("label")
                .and_then(|v| {
                    let s = valor_str(v);
                    if s.is_empty() {
                        None
                    } else {
                        Some(s)
                    }
                })
                .or_else(|| inalcanzable.then(|| "inalcanzable".to_string()));
            let color = obj
                .get("color")
                .and_then(|v| v.as_str().map(str::to_string))
                .or_else(|| inalcanzable.then(|| "gray".to_string()));
            let estilo_explicit = obj.get("style").or_else(|| obj.get("fill"));
            let estilo = if estilo_explicit.is_none() && inalcanzable {
                EstiloResalte::Rayado
            } else {
                leer_estilo(estilo_explicit)?
            };
            let nivel = obj
                .get("layer")
                .or_else(|| obj.get("offset"))
                .and_then(num)
                .map_or(0, |n| (n.round() as i32).clamp(-3, 4));
            for iv in &mut ivs {
                iv.etiqueta = etiqueta.clone();
                iv.color = color.clone();
                iv.estilo = estilo;
                iv.nivel = nivel;
                iv.inalcanzable = inalcanzable;
            }
            out.extend(ivs);
        } else {
            return Err(err(
                "cada intervalo debe ser una cadena (\"[-2, 3)\") o un objeto",
            ));
        }
    }
    Ok(out)
}

fn parsear_saltos(val: Option<&Value>) -> Result<Vec<SaltoRecta>, ErrorDiagrama> {
    let Some(v) = val else {
        return Ok(Vec::new());
    };
    if v.is_null() {
        return Ok(Vec::new());
    }
    let Some(arr) = v.as_array() else {
        return Err(err("'jumps' debe ser una lista"));
    };
    if arr.len() > MAX_SALTOS {
        return Err(err(format!("demasiados saltos (máximo {MAX_SALTOS})")));
    }
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let Some(obj) = item.as_object() else {
            return Err(err("cada salto de 'jumps' debe ser un objeto {from, to}"));
        };
        let desde = evaluar_numero_o_expr(
            obj.get("from").ok_or_else(|| err("salto sin 'from'"))?,
            "from",
        )?;
        let hasta =
            evaluar_numero_o_expr(obj.get("to").ok_or_else(|| err("salto sin 'to'"))?, "to")?;
        let etiqueta = obj.get("label").and_then(|v| {
            let s = valor_str(v);
            if s.is_empty() {
                None
            } else {
                Some(s)
            }
        });
        let color = obj
            .get("color")
            .and_then(|v| v.as_str().map(str::to_string));
        let abajo = obj
            .get("position")
            .and_then(|v| v.as_str())
            .is_some_and(|s| s == "below" || s == "abajo");
        out.push(SaltoRecta {
            desde,
            hasta,
            etiqueta,
            color,
            abajo,
        });
    }
    Ok(out)
}

fn leer_escala(v: Option<&Value>) -> Result<EscalaRecta, ErrorDiagrama> {
    match v {
        None | Some(Value::Null) => Ok(EscalaRecta::Lineal),
        Some(Value::String(s)) => match s.as_str() {
            "linear" | "lineal" => Ok(EscalaRecta::Lineal),
            "log" | "logarithmic" | "logaritmica" => Ok(EscalaRecta::Log),
            otro => Err(err(format!(
                "'scale' inválido: '{otro}' (valores: linear, log)"
            ))),
        },
        _ => Err(err("'scale' debe ser 'linear' o 'log'")),
    }
}

fn leer_simbolico(v: Option<&Value>) -> Result<Option<UnidadSimbolica>, ErrorDiagrama> {
    match v {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => match s.trim().to_ascii_lowercase().as_str() {
            "pi" | "π" => Ok(Some(UnidadSimbolica::Pi)),
            "pi/2" | "π/2" => Ok(Some(UnidadSimbolica::PiMedios)),
            "e" => Ok(Some(UnidadSimbolica::E)),
            "sqrt2" | "sqrt(2)" | "√2" => Ok(Some(UnidadSimbolica::Sqrt2)),
            otro => Err(err(format!(
                "'symbolic' inválido: '{otro}' (valores: pi, pi/2, e, sqrt2)"
            ))),
        },
        _ => Err(err("'symbolic' debe ser texto (pi, pi/2, e, sqrt2)")),
    }
}

fn parsear_puntos(val: Option<&Value>) -> Result<Vec<PuntoRecta>, ErrorDiagrama> {
    let Some(v) = val else {
        return Ok(Vec::new());
    };
    if v.is_null() {
        return Ok(Vec::new());
    }
    let Some(arr) = v.as_array() else {
        return Err(err("'points' debe ser una lista"));
    };
    if arr.len() > MAX_PUNTOS {
        return Err(err(format!("demasiados puntos (máximo {MAX_PUNTOS})")));
    }
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        if let Some(obj) = item.as_object() {
            let val_v = obj
                .get("value")
                .or_else(|| obj.get("x"))
                .ok_or_else(|| err("cada punto objeto necesita 'value'"))?;
            let valor = evaluar_numero_o_expr(val_v, "value")?;
            let etiqueta = obj.get("label").and_then(|v| {
                let s = valor_str(v);
                if s.is_empty() {
                    None
                } else {
                    Some(s)
                }
            });
            let abierto = obj.get("open").is_some_and(es_verdad);
            let color = obj
                .get("color")
                .and_then(|v| v.as_str().map(str::to_string));
            let abajo = obj
                .get("position")
                .and_then(|v| v.as_str())
                .is_some_and(|s| s == "below" || s == "abajo");
            out.push(PuntoRecta {
                valor,
                etiqueta,
                abierto,
                color,
                abajo,
            });
        } else {
            let valor = evaluar_numero_o_expr(item, "points")?;
            out.push(PuntoRecta {
                valor,
                etiqueta: None,
                abierto: false,
                color: None,
                abajo: false,
            });
        }
    }
    Ok(out)
}

fn parsear_sondas(val: Option<&Value>) -> Result<Vec<SondaRecta>, ErrorDiagrama> {
    let Some(v) = val else {
        return Ok(Vec::new());
    };
    if v.is_null() {
        return Ok(Vec::new());
    }
    let Some(arr) = v.as_array() else {
        return Err(err("'probes' debe ser una lista"));
    };
    if arr.len() > MAX_SONDAS {
        return Err(err(format!(
            "demasiadas sondas en 'probes' (máximo {MAX_SONDAS})"
        )));
    }
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        if let Some(obj) = item.as_object() {
            let val_v = obj
                .get("value")
                .or_else(|| obj.get("x"))
                .ok_or_else(|| err("cada sonda de 'probes' necesita 'value'"))?;
            let valor = evaluar_numero_o_expr(val_v, "probes.value")?;
            let etiqueta = obj.get("label").and_then(|v| {
                let s = valor_str(v);
                if s.is_empty() {
                    None
                } else {
                    Some(s)
                }
            });
            let color = obj
                .get("color")
                .and_then(|v| v.as_str().map(str::to_string));
            out.push(SondaRecta {
                valor,
                etiqueta,
                color,
            });
        } else {
            let valor = evaluar_numero_o_expr(item, "probes")?;
            out.push(SondaRecta {
                valor,
                etiqueta: Some(fmt_num_recta(valor)),
                color: None,
            });
        }
    }
    Ok(out)
}

fn intervalo_contiene(iv: &Intervalo, v: f64) -> bool {
    if iv.inalcanzable {
        return false;
    }
    let ok_izq = match iv.desde {
        None => true,
        Some(a) if iv.izq_abierto => v > a + 1e-9,
        Some(a) => v >= a - 1e-9,
    };
    let ok_der = match iv.hasta {
        None => true,
        Some(b) if iv.der_abierto => v < b - 1e-9,
        Some(b) => v <= b + 1e-9,
    };
    ok_izq && ok_der
}

fn construir_fila_range(b: &Bloque, notacion: NotacionExtremo) -> Result<FilaRecta, ErrorDiagrama> {
    let start = match b.get("start") {
        None | Some(Value::Null) => 0.0,
        Some(v) => evaluar_numero_o_expr(v, "start")?,
    };
    let stop = evaluar_numero_o_expr(
        b.get("stop")
            .ok_or_else(|| err("'variant: range' requiere el campo 'stop'"))?,
        "stop",
    )?;
    let step = match b.get("step") {
        None | Some(Value::Null) => 1.0,
        Some(v) => evaluar_numero_o_expr(v, "step")?,
    };
    if step.abs() < 1e-9 {
        return Err(err("'step' en 'variant: range' no puede ser 0"));
    }
    let mut visitados = Vec::new();
    let mut cur = start;
    while (step > 0.0 && cur < stop - 1e-9) || (step < 0.0 && cur > stop + 1e-9) {
        if visitados.len() >= MAX_SALTOS {
            return Err(err(format!(
                "'variant: range' genera demasiados valores (máximo {MAX_SALTOS})"
            )));
        }
        visitados.push(cur);
        cur += step;
    }
    let mut puntos: Vec<PuntoRecta> = visitados
        .iter()
        .map(|&v| PuntoRecta {
            valor: v,
            etiqueta: None,
            abierto: false,
            color: Some("primary".to_string()),
            abajo: false,
        })
        .collect();
    puntos.push(PuntoRecta {
        valor: stop,
        etiqueta: Some("stop".to_string()),
        abierto: true,
        color: Some("red".to_string()),
        abajo: true,
    });
    let etiq_paso = if step > 0.0 {
        format!("+{}", fmt_num_recta(step))
    } else {
        fmt_num_recta(step)
    };
    let mut saltos = Vec::new();
    let mostrar_todas_etiq = visitados.len() <= 7;
    for w in visitados.windows(2) {
        let idx = saltos.len();
        saltos.push(SaltoRecta {
            desde: w[0],
            hasta: w[1],
            etiqueta: (mostrar_todas_etiq || idx == 0).then(|| etiq_paso.clone()),
            color: Some("primary".to_string()),
            abajo: false,
        });
    }
    Ok(FilaRecta {
        etiqueta: None,
        notacion,
        intervalos: Vec::new(),
        puntos,
        saltos,
    })
}

// ---------------------------------------------------------------------------
// Escala, formato y geometría
// ---------------------------------------------------------------------------

pub fn fmt_num_recta(v: f64) -> String {
    let v = if v.abs() < 1e-10 { 0.0 } else { v };
    if (v - v.round()).abs() < 1e-9 {
        let n = v.round() as i64;
        if n < 0 {
            format!("−{}", -n)
        } else {
            format!("{n}")
        }
    } else {
        let s = format!("{:.3}", v.abs());
        let s = s.trim_end_matches('0').trim_end_matches('.');
        if v < 0.0 {
            format!("−{s}")
        } else {
            s.to_string()
        }
    }
}

pub fn fmt_intervalo(iv: &Intervalo) -> String {
    let izq = if iv.izq_abierto { '(' } else { '[' };
    let der = if iv.der_abierto { ')' } else { ']' };
    let a = iv.desde.map_or_else(|| "−∞".to_string(), fmt_num_recta);
    let b = iv.hasta.map_or_else(|| "+∞".to_string(), fmt_num_recta);
    format!("{izq}{a}, {b}{der}")
}

fn fmt_union_intervalos(ivs: &[Intervalo]) -> String {
    if ivs.is_empty() {
        return "∅".to_string();
    }
    ivs.iter()
        .map(fmt_intervalo)
        .collect::<Vec<_>>()
        .join(" ∪ ")
}

fn paso_lindo(span: f64) -> f64 {
    let objetivo = (span / 8.0).max(1e-9);
    let mag = 10.0_f64.powf(objetivo.log10().floor());
    let norm = objetivo / mag;
    let base = if norm <= 1.2 {
        1.0
    } else if norm <= 2.5 {
        2.0
    } else if norm <= 6.0 {
        5.0
    } else {
        10.0
    };
    base * mag
}

fn calcular_rango(
    b: &Bloque,
    filas: &[FilaRecta],
    sondas: &[SondaRecta],
) -> Result<Punto, ErrorDiagrama> {
    if let Some(v) = b.get("range") {
        if !v.is_null() {
            let Some(a) = v.as_array() else {
                return Err(err("'range' debe ser [desde, hasta]"));
            };
            if a.len() != 2 {
                return Err(err("'range' debe ser [desde, hasta]"));
            }
            let lo = evaluar_numero_o_expr(&a[0], "range[0]")?;
            let hi = evaluar_numero_o_expr(&a[1], "range[1]")?;
            if hi <= lo {
                return Err(err("'range' necesita desde < hasta"));
            }
            return Ok((lo, hi));
        }
    }
    let mut vals = Vec::new();
    for f in filas {
        for iv in &f.intervalos {
            if let Some(a) = iv.desde {
                vals.push(a);
            }
            if let Some(b) = iv.hasta {
                vals.push(b);
            }
        }
        for p in &f.puntos {
            vals.push(p.valor);
        }
    }
    for s in sondas {
        vals.push(s.valor);
    }
    if vals.is_empty() {
        return Ok((-5.0, 5.0));
    }
    let lo = vals.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = vals.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if (hi - lo).abs() < 1e-9 {
        return Ok(((lo - 3.0).floor(), (hi + 3.0).ceil()));
    }
    let pad = ((hi - lo) * 0.2).max(1.0);
    let p_lo = (lo - pad).floor();
    let p_hi = (hi + pad).ceil();
    Ok((p_lo, p_hi))
}

// ---------------------------------------------------------------------------
// Dibujo SVG
// ---------------------------------------------------------------------------

fn dibujar_flecha_eje(c: &mut Lienzo, x: f64, y: f64, hacia_der: bool, color: &str) {
    let dir = if hacia_der { 1.0 } else { -1.0 };
    c.add(format!(
        r#"<polygon points="{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}" fill="{color}"/>"#,
        x,
        y,
        x - dir * 8.0,
        y - 4.2,
        x - dir * 8.0,
        y + 4.2,
    ));
}

fn dibujar_extremo_circulo(c: &mut Lienzo, x: f64, y: f64, abierto: bool, color: &str) {
    let relleno = if abierto {
        c.pal.background.as_ref()
    } else {
        color
    };
    let grosor = if abierto { "2.2" } else { "1.8" };
    c.add(format!(
        r#"<circle cx="{x:.1}" cy="{y:.1}" r="5.0" fill="{relleno}" stroke="{color}" stroke-width="{grosor}"/>"#
    ));
}

fn dibujar_extremo_corchete(
    c: &mut Lienzo,
    x: f64,
    y: f64,
    es_izq: bool,
    abierto: bool,
    color: &str,
) {
    let h = 9.0;
    let dir = if es_izq { 1.0 } else { -1.0 };
    if abierto {
        // Paréntesis `(` o `)` centrado en x
        let x_punta = x + dir * 3.5;
        let x_ctrl = x - dir * 3.5;
        c.add(format!(
            r#"<path d="M {x_punta:.1} {:.1} Q {x_ctrl:.1} {y:.1} {x_punta:.1} {:.1}" fill="none" stroke="{color}" stroke-width="2.4" stroke-linecap="round"/>"#,
            y - h,
            y + h,
        ));
    } else {
        // Corchete `[` o `]` con su borde vertical en x
        let x_gancho = x + dir * 5.0;
        c.add(format!(
            r#"<path d="M {x_gancho:.1} {:.1} L {x:.1} {:.1} L {x:.1} {:.1} L {x_gancho:.1} {:.1}" fill="none" stroke="{color}" stroke-width="2.4" stroke-linecap="square" stroke-linejoin="miter"/>"#,
            y - h,
            y - h,
            y + h,
            y + h,
        ));
    }
}

#[allow(clippy::too_many_arguments)]
fn dibujar_intervalo(
    c: &mut Lienzo,
    iv: &Intervalo,
    notacion: NotacionExtremo,
    color: &str,
    patron_id: Option<&str>,
    x0: f64,
    w: f64,
    rango: Punto,
    y_eje: f64,
    map_x: &dyn Fn(f64) -> f64,
) {
    let (r_lo, r_hi) = rango;
    let x_flecha_izq = x0 - EXT_FLECHA;
    let x_flecha_der = x0 + w + EXT_FLECHA;

    let x_izq = match iv.desde {
        Some(a) => map_x(a).clamp(x_flecha_izq + 6.0, x_flecha_der - 6.0),
        None => x_flecha_izq + 3.0,
    };
    let x_der = match iv.hasta {
        Some(b) => map_x(b).clamp(x_flecha_izq + 6.0, x_flecha_der - 6.0),
        None => x_flecha_der - 3.0,
    };
    let y = y_eje - f64::from(iv.nivel) * 16.0;

    // Resalte del tramo
    if (x_der - x_izq).abs() > 0.5 {
        match iv.estilo {
            EstiloResalte::Barra => {
                c.add(format!(
                    r#"<line x1="{x_izq:.1}" y1="{y:.1}" x2="{x_der:.1}" y2="{y:.1}" stroke="{color}" stroke-width="4.6" stroke-linecap="butt"/>"#
                ));
            }
            EstiloResalte::Punteado => {
                c.add(format!(
                    r#"<line x1="{x_izq:.1}" y1="{y:.1}" x2="{x_der:.1}" y2="{y:.1}" stroke="{color}" stroke-width="4.4" stroke-dasharray="7 4" stroke-linecap="butt"/>"#
                ));
            }
            EstiloResalte::Banda => {
                let bw = x_der - x_izq;
                c.add(format!(
                    r#"<rect x="{x_izq:.1}" y="{:.1}" width="{bw:.1}" height="16.0" fill="{color}" fill-opacity="0.22"/>"#,
                    y - 8.0
                ));
                c.add(format!(
                    r#"<line x1="{x_izq:.1}" y1="{y:.1}" x2="{x_der:.1}" y2="{y:.1}" stroke="{color}" stroke-width="3.0"/>"#
                ));
            }
            EstiloResalte::Rayado => {
                let bw = x_der - x_izq;
                let opacidad = if iv.inalcanzable { "0.55" } else { "1.0" };
                if let Some(pid) = patron_id {
                    c.add(format!(
                        r#"<rect x="{x_izq:.1}" y="{:.1}" width="{bw:.1}" height="16.0" fill="url(#{pid})" opacity="{opacidad}"/>"#,
                        y - 8.0
                    ));
                }
                let dash = if iv.inalcanzable {
                    r#" stroke-dasharray="5 3""#
                } else {
                    ""
                };
                c.add(format!(
                    r#"<line x1="{x_izq:.1}" y1="{y:.1}" x2="{x_der:.1}" y2="{y:.1}" stroke="{color}" stroke-width="2.6"{dash} opacity="{opacidad}"/>"#
                ));
            }
        }
    }

    // Extremo izquierdo
    match iv.desde {
        None => dibujar_flecha_eje(c, x_flecha_izq, y, false, color),
        Some(a) if a >= r_lo - 1e-9 && a <= r_hi + 1e-9 => match notacion {
            NotacionExtremo::Circulos => {
                dibujar_extremo_circulo(c, x_izq, y, iv.izq_abierto, color)
            }
            NotacionExtremo::Corchetes => {
                dibujar_extremo_corchete(c, x_izq, y, true, iv.izq_abierto, color);
            }
        },
        _ => {}
    }

    // Extremo derecho
    match iv.hasta {
        None => dibujar_flecha_eje(c, x_flecha_der, y, true, color),
        Some(b) if b >= r_lo - 1e-9 && b <= r_hi + 1e-9 => match notacion {
            NotacionExtremo::Circulos => {
                dibujar_extremo_circulo(c, x_der, y, iv.der_abierto, color)
            }
            NotacionExtremo::Corchetes => {
                dibujar_extremo_corchete(c, x_der, y, false, iv.der_abierto, color);
            }
        },
        _ => {}
    }

    // Etiqueta del intervalo
    if let Some(ref etiq) = iv.etiqueta {
        let xm = (x_izq + x_der) / 2.0;
        let y_lbl = y - 13.0;
        let fam = c.resolver_fuente(SANS).to_string();
        let sz = c.font_size(10.5);
        let texto_final = if iv.inalcanzable {
            format!("⊘ {etiq}")
        } else {
            etiq.clone()
        };
        let peso = if iv.inalcanzable { "600" } else { "700" };
        let op = if iv.inalcanzable { "0.85" } else { "1.0" };
        c.add(format!(
            r#"<text x="{xm:.1}" y="{y_lbl:.1}" text-anchor="middle" font-family="{}" font-size="{sz}" font-weight="{peso}" fill="{color}" opacity="{op}">{}</text>"#,
            dibu_core::esc(&fam),
            dibu_core::esc(&texto_final),
        ));
    }
}

fn dibujar_salto(
    c: &mut Lienzo,
    salto: &SaltoRecta,
    color: &str,
    y_eje: f64,
    map_x: &dyn Fn(f64) -> f64,
) {
    let x1 = map_x(salto.desde);
    let x2 = map_x(salto.hasta);
    if (x2 - x1).abs() < 1.0 {
        return;
    }
    let dir_y = if salto.abajo { 1.0 } else { -1.0 };
    let y_base = y_eje + dir_y * 7.0;
    let arco = ((x2 - x1).abs() * 0.25).clamp(18.0, 38.0);
    let xm = (x1 + x2) / 2.0;
    let y_ctrl = y_base + dir_y * arco * 1.5;
    c.add(format!(
        r#"<path d="M {x1:.1} {y_base:.1} Q {xm:.1} {y_ctrl:.1} {x2:.1} {y_base:.1}" fill="none" stroke="{color}" stroke-width="1.8"/>"#
    ));
    // Punta de flecha en (x2, y_base) alineada con la tangente final (desde (xm, y_ctrl) hacia (x2, y_base))
    let dx = x2 - xm;
    let dy = y_base - y_ctrl;
    let len = dx.hypot(dy).max(1e-6);
    let ux = dx / len;
    let uy = dy / len;
    let px = -uy;
    let py = ux;
    let ax = x2 - ux * 7.0 + px * 3.5;
    let ay = y_base - uy * 7.0 + py * 3.5;
    let bx = x2 - ux * 7.0 - px * 3.5;
    let by = y_base - uy * 7.0 - py * 3.5;
    c.add(format!(
        r#"<polygon points="{x2:.1},{y_base:.1} {ax:.1},{ay:.1} {bx:.1},{by:.1}" fill="{color}"/>"#
    ));
    if let Some(ref etiq) = salto.etiqueta {
        // Ápice de la curva cuadrática está en t=0.5: y = 0.5*y_base + 0.5*y_ctrl
        let y_apice = 0.5 * (y_base + y_ctrl) + dir_y * if salto.abajo { 12.0 } else { 5.0 };
        let fam = c.resolver_fuente(MONO).to_string();
        let sz = c.font_size(10.0);
        c.add(format!(
            r#"<text x="{xm:.1}" y="{y_apice:.1}" text-anchor="middle" font-family="{}" font-size="{sz}" font-weight="700" fill="{color}">{}</text>"#,
            dibu_core::esc(&fam),
            dibu_core::esc(etiq),
        ));
    }
}

fn resolver_operando_fila(
    filas: &[FilaRecta],
    v: &Value,
    idx_actual: usize,
) -> Result<usize, ErrorDiagrama> {
    if let Some(n) = num(v) {
        let i = n.round() as isize;
        if i >= 0 && (i as usize) < idx_actual {
            return Ok(i as usize);
        }
        return Err(err(format!("índice de fila fuera de rango en 'of': {i}")));
    }
    if let Some(s) = v.as_str() {
        if let Some(pos) = filas[..idx_actual]
            .iter()
            .position(|f| f.etiqueta.as_deref() == Some(s))
        {
            return Ok(pos);
        }
        return Err(err(format!("fila '{s}' no encontrada en 'of'")));
    }
    Err(err(
        "cada elemento de 'of' debe ser un índice o la etiqueta de una fila anterior",
    ))
}

/// Renderiza el diagrama `number_line`.
pub fn render_number_line(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let notacion_global = leer_notacion(b.get("notation"), NotacionExtremo::Circulos)?;
    let escala = leer_escala(b.get("scale"))?;
    let simbolico = leer_simbolico(b.get("symbolic"))?;
    let en_blanco = bool_opt(b, "blank", false);
    let mostrar_notacion = bool_opt(b, "showNotation", false);
    let etiqueta_eje = b.get("label").and_then(|v| {
        let s = valor_str(v);
        if s.is_empty() {
            None
        } else {
            Some(s)
        }
    });
    let ancho_eje = b
        .get("width")
        .and_then(num)
        .map_or(ANCHO_DEFECTO, |w| w.clamp(240.0, 1200.0));

    let es_range =
        b.get("variant").and_then(Value::as_str) == Some("range") || bool_opt(b, "discrete", false);
    let sondas = parsear_sondas(b.get("probes"))?;

    let mut filas: Vec<FilaRecta> = Vec::new();
    if es_range {
        filas.push(construir_fila_range(b, notacion_global)?);
    } else if let Some(lines_v) = b.get("lines").or_else(|| b.get("rows")) {
        let Some(arr) = lines_v.as_array() else {
            return Err(err("'lines' debe ser una lista de filas"));
        };
        if arr.is_empty() {
            return Err(err("'lines' no puede estar vacía"));
        }
        if arr.len() > MAX_FILAS {
            return Err(err(format!("demasiadas filas (máximo {MAX_FILAS})")));
        }
        for item in arr {
            let Some(obj) = item.as_object() else {
                return Err(err("cada fila de 'lines' debe ser un objeto"));
            };
            let etiqueta = obj.get("label").and_then(|v| {
                let s = valor_str(v);
                if s.is_empty() {
                    None
                } else {
                    Some(s)
                }
            });
            let notacion = leer_notacion(obj.get("notation"), notacion_global)?;
            let mut intervalos = if let Some(op_v) = obj.get("op") {
                let op = op_v
                    .as_str()
                    .ok_or_else(|| err("'op' debe ser union, intersection o difference"))?;
                let idx_actual = filas.len();
                let (i1, i2) = if let Some(of_v) = obj.get("of").or_else(|| obj.get("operands")) {
                    let Some(of_arr) = of_v.as_array() else {
                        return Err(err("'of' debe ser una lista de 2 filas"));
                    };
                    if of_arr.len() != 2 {
                        return Err(err("'of' requiere exactamente 2 operandos"));
                    }
                    (
                        resolver_operando_fila(&filas, &of_arr[0], idx_actual)?,
                        resolver_operando_fila(&filas, &of_arr[1], idx_actual)?,
                    )
                } else {
                    if idx_actual < 2 {
                        return Err(err("'op' sin 'of' necesita al menos 2 filas anteriores"));
                    }
                    (idx_actual - 2, idx_actual - 1)
                };
                let mut res = match op.trim().to_ascii_lowercase().as_str() {
                    "union" | "unión" | "or" | "|" => {
                        unir_intervalos(&filas[i1].intervalos, &filas[i2].intervalos)
                    }
                    "intersection" | "interseccion" | "intersección" | "and" | "&" => {
                        intersectar_intervalos(&filas[i1].intervalos, &filas[i2].intervalos)
                    }
                    "difference" | "diferencia" | "diff" | "-" => {
                        diferencia_intervalos(&filas[i1].intervalos, &filas[i2].intervalos)
                    }
                    otro => {
                        return Err(err(format!(
                            "'op' inválido: '{otro}' (valores: union, intersection, difference)"
                        )));
                    }
                };
                let col_fila = obj
                    .get("color")
                    .and_then(|v| v.as_str().map(str::to_string));
                let est_fila = leer_estilo(obj.get("style").or_else(|| obj.get("fill")))?;
                for iv in &mut res {
                    iv.color = col_fila.clone();
                    iv.estilo = est_fila;
                }
                res
            } else {
                parsear_intervalos(obj.get("intervals").or_else(|| obj.get("interval")))?
            };
            if obj.get("op").is_some()
                && (obj.contains_key("intervals") || obj.contains_key("interval"))
            {
                intervalos.extend(parsear_intervalos(
                    obj.get("intervals").or_else(|| obj.get("interval")),
                )?);
            }
            let puntos = parsear_puntos(obj.get("points"))?;
            let saltos = parsear_saltos(obj.get("jumps").or_else(|| obj.get("arcs")))?;
            filas.push(FilaRecta {
                etiqueta,
                notacion,
                intervalos,
                puntos,
                saltos,
            });
        }
    } else {
        let intervalos = parsear_intervalos(b.get("intervals").or_else(|| b.get("interval")))?;
        let puntos = parsear_puntos(b.get("points"))?;
        let saltos = parsear_saltos(b.get("jumps").or_else(|| b.get("arcs")))?;
        filas.push(FilaRecta {
            etiqueta: None,
            notacion: notacion_global,
            intervalos,
            puntos,
            saltos,
        });
    }

    let rango = calcular_rango(b, &filas, &sondas)?;
    if escala == EscalaRecta::Log && rango.0 <= 0.0 {
        return Err(err(
            "con 'scale: log', el rango debe ser estrictamente positivo (desde > 0)",
        ));
    }
    let span = rango.1 - rango.0;
    let paso_campo = if es_range {
        b.get("tickStep")
    } else {
        b.get("step")
    };
    let paso = match paso_campo {
        None | Some(Value::Null) => {
            if let Some(u) = simbolico {
                u.valor()
            } else if es_range && span <= 16.0 {
                1.0
            } else {
                paso_lindo(span)
            }
        }
        Some(v) => {
            let s = evaluar_numero_o_expr(v, "step")?;
            if s <= 0.0 {
                return Err(err("'step' debe ser positivo"));
            }
            if escala == EscalaRecta::Lineal && span / s > 100.0 {
                return Err(err("'step' demasiado chico para el rango dado"));
            }
            s
        }
    };
    let subticks = b
        .get("subticks")
        .and_then(num)
        .map_or(0usize, |n| (n.round() as usize).clamp(0, 10));

    let mostrar_guias = bool_opt(b, "guides", filas.len() > 1);

    // Pre-resolver colores y patrones de rayado
    let mut colores_filas: Vec<Vec<String>> = Vec::with_capacity(filas.len());
    let mut patrones: Vec<(String, String, bool)> = Vec::new(); // (id, color, invertido)
    let mut patron_ids: Vec<Vec<Option<String>>> = Vec::with_capacity(filas.len());
    let mut idx_color = 0usize;
    for (fi, fila) in filas.iter().enumerate() {
        let mut cols = Vec::with_capacity(fila.intervalos.len());
        let mut pids = Vec::with_capacity(fila.intervalos.len());
        for (ii, iv) in fila.intervalos.iter().enumerate() {
            let col = resolver_color(c, iv.color.as_deref(), idx_color)?;
            let pid = if iv.estilo == EstiloResalte::Rayado {
                let id = format!("nl-hatch-{}-{fi}-{ii}", c.sufijo);
                let invertido = (fi + ii) % 2 == 1;
                patrones.push((id.clone(), col.clone(), invertido));
                Some(id)
            } else {
                None
            };
            cols.push(col);
            pids.push(pid);
            idx_color += 1;
        }
        colores_filas.push(cols);
        patron_ids.push(pids);
    }

    let mut colores_puntos: Vec<Vec<String>> = Vec::with_capacity(filas.len());
    let mut colores_saltos: Vec<Vec<String>> = Vec::with_capacity(filas.len());
    for fila in &filas {
        let mut cols = Vec::with_capacity(fila.puntos.len());
        for p in &fila.puntos {
            let col = resolver_color(c, p.color.as_deref(), 0)?;
            cols.push(col);
        }
        colores_puntos.push(cols);
        let mut scols = Vec::with_capacity(fila.saltos.len());
        for (si, s) in fila.saltos.iter().enumerate() {
            let col = resolver_color(c, s.color.as_deref(), si)?;
            scols.push(col);
        }
        colores_saltos.push(scols);
    }

    if !patrones.is_empty() && !en_blanco {
        let mut defs = String::from("<defs>");
        for (id, color, invertido) in &patrones {
            let rot = if *invertido { -45 } else { 45 };
            defs.push_str(&format!(
                r#"<pattern id="{id}" width="7" height="7" patternUnits="userSpaceOnUse" patternTransform="rotate({rot})"><line x1="0" y1="0" x2="0" y2="7" stroke="{color}" stroke-width="2.0" stroke-opacity="0.75"/></pattern>"#
            ));
        }
        defs.push_str("</defs>");
        c.add(defs);
    }

    // Cálculo de márgenes izquierdo y derecho
    let max_etiq_izq = filas
        .iter()
        .filter_map(|f| f.etiqueta.as_deref())
        .map(|s| c.ancho_texto(s, 11.5) + 14.0)
        .fold(0.0_f64, f64::max);
    let x0 = 12.0 + max_etiq_izq + EXT_FLECHA;

    let notaciones_texto: Vec<String> = if mostrar_notacion && !en_blanco {
        filas
            .iter()
            .map(|f| fmt_union_intervalos(&f.intervalos))
            .collect()
    } else {
        Vec::new()
    };
    let ancho_der_notacion = notaciones_texto
        .iter()
        .map(|s| c.ancho_texto(s, 10.5) + 16.0)
        .fold(0.0_f64, f64::max);
    let ancho_der_eje = etiqueta_eje
        .as_deref()
        .map_or(0.0, |s| c.ancho_texto(s, 11.0) + 12.0);
    let margen_der = EXT_FLECHA + ancho_der_notacion.max(ancho_der_eje) + 14.0;

    let top = encabezado(c, b, "");
    let mut y_cursor = top
        + if !sondas.is_empty() && !en_blanco {
            30.0
        } else {
            12.0
        };

    // Calcular posiciones Y de cada fila (teniendo en cuenta niveles superiores)
    let mut ys_eje = Vec::with_capacity(filas.len());
    for fila in &filas {
        let max_nivel = fila
            .intervalos
            .iter()
            .map(|iv| iv.nivel.max(0))
            .max()
            .unwrap_or(0);
        let hay_etiq_arriba = fila.intervalos.iter().any(|iv| iv.etiqueta.is_some())
            || fila.puntos.iter().any(|p| p.etiqueta.is_some() && !p.abajo);
        let hay_salto_arriba = fila.saltos.iter().any(|s| !s.abajo);
        let hay_salto_abajo = fila.saltos.iter().any(|s| s.abajo);
        let extra_arriba = f64::from(max_nivel) * 16.0
            + if hay_salto_arriba {
                34.0
            } else if hay_etiq_arriba {
                14.0
            } else {
                0.0
            };
        let y_eje = y_cursor + 22.0 + extra_arriba;
        ys_eje.push(y_eje);
        let hay_etiq_abajo = fila.puntos.iter().any(|p| p.etiqueta.is_some() && p.abajo);
        y_cursor = y_eje + ALTO_FILA_BASE - 22.0
            + if hay_salto_abajo {
                32.0
            } else if hay_etiq_abajo {
                14.0
            } else {
                0.0
            };
    }

    let log_lo = if escala == EscalaRecta::Log {
        rango.0.log10()
    } else {
        0.0
    };
    let log_span = if escala == EscalaRecta::Log {
        (rango.1.log10() - log_lo).max(1e-9)
    } else {
        1.0
    };
    let map_x = |v: f64| {
        if escala == EscalaRecta::Log {
            let lv = v.max(1e-12).log10();
            x0 + (lv - log_lo) / log_span * ancho_eje
        } else {
            x0 + (v - rango.0) / span * ancho_eje
        }
    };

    // Guías verticales punteadas entre filas (debajo de las rectas)
    if mostrar_guias && !en_blanco {
        if let (Some(&y_first), Some(&y_last)) = (ys_eje.first(), ys_eje.last()) {
            let mut extremos: Vec<f64> = Vec::new();
            for f in &filas {
                for iv in &f.intervalos {
                    if let Some(a) = iv.desde {
                        if a >= rango.0 && a <= rango.1 {
                            extremos.push(a);
                        }
                    }
                    if let Some(b_val) = iv.hasta {
                        if b_val >= rango.0 && b_val <= rango.1 {
                            extremos.push(b_val);
                        }
                    }
                }
            }
            extremos.sort_by(|a, b| a.total_cmp(b));
            extremos.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
            let y_top = y_first - 14.0;
            let y_bot = y_last + 14.0;
            let col_guia = c.pal.stroke_muted.to_string();
            for ex in extremos {
                let px = map_x(ex);
                c.add(format!(
                    r#"<line x1="{px:.1}" y1="{y_top:.1}" x2="{px:.1}" y2="{y_bot:.1}" stroke="{col_guia}" stroke-width="1.0" stroke-dasharray="3 3" stroke-opacity="0.65"/>"#
                ));
            }
        }
    }

    // Marcas principales compartidas
    let mut ticks = Vec::new();
    let mut subticks_log = Vec::new();
    if escala == EscalaRecta::Log {
        let e_ini = rango.0.log10().floor() as i32;
        let e_fin = rango.1.log10().ceil() as i32;
        for e in e_ini..=e_fin {
            let base = 10.0_f64.powi(e);
            if base >= rango.0 * (1.0 - 1e-9) && base <= rango.1 * (1.0 + 1e-9) {
                ticks.push(base);
            }
            for m in 2..=9 {
                let sv = base * f64::from(m);
                if sv >= rango.0 * (1.0 - 1e-9) && sv <= rango.1 * (1.0 + 1e-9) {
                    subticks_log.push(sv);
                }
            }
        }
    } else {
        let k_ini = (rango.0 / paso).ceil() as i64;
        let k_fin = (rango.1 / paso).floor() as i64;
        for k in k_ini..=k_fin {
            let v = k as f64 * paso;
            if v >= rango.0 - 1e-9 && v <= rango.1 + 1e-9 {
                ticks.push(v);
            }
        }
    }

    // Dibujar cada fila
    let col_eje = c.pal.stroke_main.to_string();
    let col_sub = c.pal.stroke_muted.to_string();
    for (fi, fila) in filas.iter().enumerate() {
        let y_eje = ys_eje[fi];
        let x_izq = x0 - EXT_FLECHA;
        let x_der = x0 + ancho_eje + EXT_FLECHA;

        // Etiqueta de la fila a la izquierda
        if let Some(ref etiq) = fila.etiqueta {
            c.t(
                x_izq - 10.0,
                y_eje + 4.0,
                etiq,
                11.5,
                700,
                "textMain",
                "end",
                SANS,
            );
        }

        // Eje horizontal con flechas en ambos extremos
        c.add(format!(
            r#"<line x1="{:.1}" y1="{y_eje:.1}" x2="{:.1}" y2="{y_eje:.1}" stroke="{col_eje}" stroke-width="1.5"/>"#,
            x_izq + 3.0,
            x_der - 3.0
        ));
        dibujar_flecha_eje(c, x_izq, y_eje, false, &col_eje);
        dibujar_flecha_eje(c, x_der, y_eje, true, &col_eje);

        // Subticks
        if escala == EscalaRecta::Log {
            for &sv in &subticks_log {
                let px = map_x(sv);
                c.add(format!(
                    r#"<line x1="{px:.1}" y1="{:.1}" x2="{px:.1}" y2="{:.1}" stroke="{col_sub}" stroke-width="1.0"/>"#,
                    y_eje - 3.0,
                    y_eje + 3.0
                ));
            }
        } else if subticks >= 2 {
            let sub_paso = paso / subticks as f64;
            let sk_ini = (rango.0 / sub_paso).ceil() as i64;
            let sk_fin = (rango.1 / sub_paso).floor() as i64;
            for sk in sk_ini..=sk_fin {
                let v = sk as f64 * sub_paso;
                if v < rango.0 - 1e-9 || v > rango.1 + 1e-9 {
                    continue;
                }
                if ticks.iter().any(|t| (t - v).abs() < 1e-9) {
                    continue;
                }
                let px = map_x(v);
                c.add(format!(
                    r#"<line x1="{px:.1}" y1="{:.1}" x2="{px:.1}" y2="{:.1}" stroke="{col_sub}" stroke-width="1.0"/>"#,
                    y_eje - 3.0,
                    y_eje + 3.0
                ));
            }
        }

        // Ticks principales y sus valores
        for &tv in &ticks {
            let px = map_x(tv);
            let es_cero = tv.abs() < 1e-9;
            let alto_t = if es_cero { 6.5 } else { 5.0 };
            let grosor_t = if es_cero { "1.6" } else { "1.2" };
            c.add(format!(
                r#"<line x1="{px:.1}" y1="{:.1}" x2="{px:.1}" y2="{:.1}" stroke="{col_eje}" stroke-width="{grosor_t}"/>"#,
                y_eje - alto_t,
                y_eje + alto_t
            ));
            let peso = if es_cero { 700 } else { 500 };
            let etiq_tick = match simbolico {
                Some(u) => u.formatear(tv),
                None => fmt_num_recta(tv),
            };
            c.t(
                px,
                y_eje + 20.0,
                &etiq_tick,
                10.0,
                peso,
                "textMain",
                "middle",
                MONO,
            );
        }

        // Etiqueta del eje a la derecha (solo en la última fila o en recta única)
        if fi + 1 == filas.len() {
            if let Some(ref etiq_eje) = etiqueta_eje {
                if !mostrar_notacion || en_blanco {
                    c.t(
                        x_der + 8.0,
                        y_eje + 4.0,
                        etiq_eje,
                        11.0,
                        700,
                        "textSub",
                        "start",
                        SANS,
                    );
                }
            }
        }

        if !en_blanco {
            // Intervalos de la fila
            for (ii, iv) in fila.intervalos.iter().enumerate() {
                dibujar_intervalo(
                    c,
                    iv,
                    fila.notacion,
                    &colores_filas[fi][ii],
                    patron_ids[fi][ii].as_deref(),
                    x0,
                    ancho_eje,
                    rango,
                    y_eje,
                    &map_x,
                );
            }

            // Saltos / arcos dirigidos
            for (si, s) in fila.saltos.iter().enumerate() {
                dibujar_salto(c, s, &colores_saltos[fi][si], y_eje, &map_x);
            }

            // Puntos marcados
            for (pi, p) in fila.puntos.iter().enumerate() {
                if p.valor < rango.0 - 1e-9 || p.valor > rango.1 + 1e-9 {
                    continue;
                }
                let px = map_x(p.valor);
                let col = &colores_puntos[fi][pi];
                dibujar_extremo_circulo(c, px, y_eje, p.abierto, col);
                if let Some(ref etiq) = p.etiqueta {
                    let y_lbl = if p.abajo { y_eje + 33.0 } else { y_eje - 11.0 };
                    let fam = c.resolver_fuente(MONO).to_string();
                    let sz = c.font_size(10.0);
                    c.add(format!(
                        r#"<text x="{px:.1}" y="{y_lbl:.1}" text-anchor="middle" font-family="{}" font-size="{sz}" font-weight="700" fill="{col}">{}</text>"#,
                        dibu_core::esc(&fam),
                        dibu_core::esc(etiq),
                    ));
                }
            }

            // Notación de intervalos a la derecha si se pidió
            if mostrar_notacion {
                c.t(
                    x_der + 12.0,
                    y_eje + 4.0,
                    &notaciones_texto[fi],
                    10.5,
                    600,
                    "textSub",
                    "start",
                    MONO,
                );
            }
        }
    }

    // Sondas transversales (`probes`): línea vertical punteada + resaltado en filas coincidentes
    if !sondas.is_empty() && !en_blanco {
        if let (Some(&y_first), Some(&y_last)) = (ys_eje.first(), ys_eje.last()) {
            let y_top = y_first - 22.0;
            let y_bot = y_last + 18.0;
            for (si, sonda) in sondas.iter().enumerate() {
                if sonda.valor < rango.0 - 1e-9 || sonda.valor > rango.1 + 1e-9 {
                    continue;
                }
                let px = map_x(sonda.valor);
                let col = resolver_color(c, sonda.color.as_deref().or(Some("amber")), si)?;
                c.add(format!(
                    r#"<line x1="{px:.1}" y1="{y_top:.1}" x2="{px:.1}" y2="{y_bot:.1}" stroke="{col}" stroke-width="1.8" stroke-dasharray="4 3"/>"#
                ));
                if let Some(ref etiq) = sonda.etiqueta {
                    let tw = c.ancho_texto(etiq, 10.0) + 12.0;
                    let rx = px - tw / 2.0;
                    let ry = y_top - 18.0;
                    c.add(format!(
                        r#"<rect x="{rx:.1}" y="{ry:.1}" width="{tw:.1}" height="17.0" rx="4" fill="{}" stroke="{col}" stroke-width="1.3"/>"#,
                        c.pal.background
                    ));
                    let fam = c.resolver_fuente(MONO).to_string();
                    let sz = c.font_size(10.0);
                    c.add(format!(
                        r#"<text x="{px:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="{sz}" font-weight="700" fill="{col}">{}</text>"#,
                        ry + 12.0,
                        dibu_core::esc(&fam),
                        dibu_core::esc(etiq),
                    ));
                }
                for (fi, fila) in filas.iter().enumerate() {
                    let y_eje = ys_eje[fi];
                    let coincide = fila
                        .intervalos
                        .iter()
                        .any(|iv| intervalo_contiene(iv, sonda.valor));
                    if coincide {
                        c.add(format!(
                            r#"<circle cx="{px:.1}" cy="{y_eje:.1}" r="8.0" fill="{col}" fill-opacity="0.22" stroke="{col}" stroke-width="1.8"/>"#
                        ));
                        c.add(format!(
                            r#"<circle cx="{px:.1}" cy="{y_eje:.1}" r="3.5" fill="{col}"/>"#
                        ));
                    } else {
                        c.add(format!(
                            r#"<circle cx="{px:.1}" cy="{y_eje:.1}" r="3.2" fill="{}" stroke="{col}" stroke-width="1.2" stroke-opacity="0.6"/>"#,
                            c.pal.background
                        ));
                    }
                }
            }
        }
    }

    let ancho_total = x0 + ancho_eje + margen_der;
    let alto_total = y_cursor + 6.0;
    Ok((ancho_total, alto_total))
}
