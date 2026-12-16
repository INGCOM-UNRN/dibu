//! Recta numérica (`number_line`): notación de intervalos, semirrectas, puntos y filas apiladas
//! con resaltes personalizables.

use crate::expr::{evaluar, parsear};
use dibu_core::lectura::*;
use dibu_core::{
    bool_opt, encabezado, valor_str, Bloque, ErrorDiagrama, Lienzo, Punto, MONO, SANS,
};
use serde_json::Value;

const ANCHO_DEFECTO: f64 = 520.0;
const EXT_FLECHA: f64 = 24.0;
const ALTO_FILA_BASE: f64 = 66.0;
const MAX_FILAS: usize = 12;
const MAX_INTERVALOS: usize = 32;
const MAX_PUNTOS: usize = 64;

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
    })
}

fn leer_notacion(v: Option<&Value>, defecto: NotacionExtremo) -> Result<NotacionExtremo, ErrorDiagrama> {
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
        let ciclo = if es_oscuro { &CICLO_OSCURO } else { &CICLO_CLARO };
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
        "blue" | "azul" => if es_oscuro { "#60a5fa" } else { "#2563eb" },
        "red" | "rojo" => if es_oscuro { "#f87171" } else { "#dc2626" },
        "green" | "verde" => if es_oscuro { "#4ade80" } else { "#16a34a" },
        "amber" | "ambar" | "yellow" | "amarillo" => if es_oscuro { "#fbbf24" } else { "#d97706" },
        "orange" | "naranja" => if es_oscuro { "#fb923c" } else { "#ea580c" },
        "purple" | "violeta" | "morado" => if es_oscuro { "#a78bfa" } else { "#7c3aed" },
        "teal" | "cyan" | "celeste" => if es_oscuro { "#2dd4bf" } else { "#0d9488" },
        "pink" | "rosa" => if es_oscuro { "#f472b6" } else { "#db2777" },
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
            out.push(parsear_notacion_intervalo(s)?);
        } else if let Some(obj) = item.as_object() {
            let mut iv = if let Some(iv_v) = obj.get("interval") {
                let s = iv_v
                    .as_str()
                    .ok_or_else(|| err("'interval' debe ser una cadena como \"[-2, 3)\""))?;
                parsear_notacion_intervalo(s)?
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
                        return Err(err(format!(
                            "intervalo inválido: from ({a}) > to ({b})"
                        )));
                    }
                }
                Intervalo {
                    desde,
                    hasta,
                    izq_abierto,
                    der_abierto,
                    etiqueta: None,
                    color: None,
                    estilo: EstiloResalte::Barra,
                    nivel: 0,
                }
            };
            iv.etiqueta = obj.get("label").and_then(|v| {
                let s = valor_str(v);
                if s.is_empty() { None } else { Some(s) }
            });
            iv.color = obj
                .get("color")
                .and_then(|v| v.as_str().map(str::to_string));
            iv.estilo = leer_estilo(obj.get("style").or_else(|| obj.get("fill")))?;
            iv.nivel = obj
                .get("layer")
                .or_else(|| obj.get("offset"))
                .and_then(num)
                .map_or(0, |n| (n.round() as i32).clamp(-3, 4));
            out.push(iv);
        } else {
            return Err(err(
                "cada intervalo debe ser una cadena (\"[-2, 3)\") o un objeto",
            ));
        }
    }
    Ok(out)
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
                if s.is_empty() { None } else { Some(s) }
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

fn calcular_rango(b: &Bloque, filas: &[FilaRecta]) -> Result<Punto, ErrorDiagrama> {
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
) {
    let (r_lo, r_hi) = rango;
    let map_x = |v: f64| x0 + (v - r_lo) / (r_hi - r_lo) * w;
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
                if let Some(pid) = patron_id {
                    c.add(format!(
                        r#"<rect x="{x_izq:.1}" y="{:.1}" width="{bw:.1}" height="16.0" fill="url(#{pid})"/>"#,
                        y - 8.0
                    ));
                }
                c.add(format!(
                    r#"<line x1="{x_izq:.1}" y1="{y:.1}" x2="{x_der:.1}" y2="{y:.1}" stroke="{color}" stroke-width="2.6"/>"#
                ));
            }
        }
    }

    // Extremo izquierdo
    match iv.desde {
        None => dibujar_flecha_eje(c, x_flecha_izq, y, false, color),
        Some(a) if a >= r_lo - 1e-9 && a <= r_hi + 1e-9 => match notacion {
            NotacionExtremo::Circulos => dibujar_extremo_circulo(c, x_izq, y, iv.izq_abierto, color),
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
            NotacionExtremo::Circulos => dibujar_extremo_circulo(c, x_der, y, iv.der_abierto, color),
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
        c.add(format!(
            r#"<text x="{xm:.1}" y="{y_lbl:.1}" text-anchor="middle" font-family="{}" font-size="{sz}" font-weight="700" fill="{color}">{}</text>"#,
            dibu_core::esc(&fam),
            dibu_core::esc(etiq),
        ));
    }
}

/// Renderiza el diagrama `number_line`.
pub fn render_number_line(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let notacion_global = leer_notacion(b.get("notation"), NotacionExtremo::Circulos)?;
    let en_blanco = bool_opt(b, "blank", false);
    let mostrar_notacion = bool_opt(b, "showNotation", false);
    let etiqueta_eje = b.get("label").and_then(|v| {
        let s = valor_str(v);
        if s.is_empty() { None } else { Some(s) }
    });
    let ancho_eje = b
        .get("width")
        .and_then(num)
        .map_or(ANCHO_DEFECTO, |w| w.clamp(240.0, 1200.0));

    let mut filas = Vec::new();
    if let Some(lines_v) = b.get("lines").or_else(|| b.get("rows")) {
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
                if s.is_empty() { None } else { Some(s) }
            });
            let notacion = leer_notacion(obj.get("notation"), notacion_global)?;
            let intervalos = parsear_intervalos(
                obj.get("intervals").or_else(|| obj.get("interval")),
            )?;
            let puntos = parsear_puntos(obj.get("points"))?;
            filas.push(FilaRecta {
                etiqueta,
                notacion,
                intervalos,
                puntos,
            });
        }
    } else {
        let intervalos = parsear_intervalos(b.get("intervals").or_else(|| b.get("interval")))?;
        let puntos = parsear_puntos(b.get("points"))?;
        filas.push(FilaRecta {
            etiqueta: None,
            notacion: notacion_global,
            intervalos,
            puntos,
        });
    }

    let rango = calcular_rango(b, &filas)?;
    let span = rango.1 - rango.0;
    let paso = match b.get("step") {
        None | Some(Value::Null) => paso_lindo(span),
        Some(v) => {
            let s = evaluar_numero_o_expr(v, "step")?;
            if s <= 0.0 {
                return Err(err("'step' debe ser positivo"));
            }
            if span / s > 100.0 {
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
    for fila in &filas {
        let mut cols = Vec::with_capacity(fila.puntos.len());
        for p in &fila.puntos {
            let col = resolver_color(c, p.color.as_deref(), 0)?;
            cols.push(col);
        }
        colores_puntos.push(cols);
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
    let mut y_cursor = top + 12.0;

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
            || fila
                .puntos
                .iter()
                .any(|p| p.etiqueta.is_some() && !p.abajo);
        let extra_arriba = f64::from(max_nivel) * 16.0 + if hay_etiq_arriba { 14.0 } else { 0.0 };
        let y_eje = y_cursor + 22.0 + extra_arriba;
        ys_eje.push(y_eje);
        let hay_etiq_abajo = fila.puntos.iter().any(|p| p.etiqueta.is_some() && p.abajo);
        y_cursor = y_eje + ALTO_FILA_BASE - 22.0 + if hay_etiq_abajo { 14.0 } else { 0.0 };
    }

    let map_x = |v: f64| x0 + (v - rango.0) / span * ancho_eje;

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
    let k_ini = (rango.0 / paso).ceil() as i64;
    let k_fin = (rango.1 / paso).floor() as i64;
    let mut ticks = Vec::new();
    for k in k_ini..=k_fin {
        let v = k as f64 * paso;
        if v >= rango.0 - 1e-9 && v <= rango.1 + 1e-9 {
            ticks.push(v);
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
        if subticks >= 2 {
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
            c.t(
                px,
                y_eje + 20.0,
                &fmt_num_recta(tv),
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
                );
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

    let ancho_total = x0 + ancho_eje + margen_der;
    let alto_total = y_cursor + 6.0;
    Ok((ancho_total, alto_total))
}
