//! Renderizadores de gráficos y curvas de química general (M1b2):
//! `titration`, `speciation`, `kinetics`, `phase_diagram`, `heating_curve`, `spectrum`.

use crate::chem;
use crate::common::{
    ancho_formula, booleano, cadena, caja_vacia, coma, encabezado_q, entero, envolver_error,
    leyenda_q, lista, num, opt_lista, opt_num, opt_texto, rotulo_q, tq,
};
use dibu_core::{valor_str, Bloque, ErrorDiagrama, Lienzo, Punto, Registro, SANS};
use dibu_plot::{fmt_g, Ejes, EjesConfig};
use serde_json::{json, Value};
use std::fmt::Write as _;

const MAX_VECINOS_NMR: i64 = 20;
const MAX_PKA: usize = 20;

pub fn registrar(reg: &mut Registro) {
    reg.registrar("titration", render_titration);
    reg.registrar("speciation", render_speciation);
    reg.registrar("kinetics", render_kinetics);
    reg.registrar("phase_diagram", render_phase_diagram);
    reg.registrar("heating_curve", render_heating_curve);
    reg.registrar("spectrum", render_spectrum);
}

fn extraer_rango(val: &Value, donde: &str) -> Result<(f64, f64), ErrorDiagrama> {
    let arr = lista(val, donde)?;
    if arr.len() != 2 {
        return Err(ErrorDiagrama::new(format!(
            "{donde}: tiene que tener exactamente 2 valores"
        )));
    }
    let a = num(&arr[0], &format!("{donde}[0]"))?;
    let b = num(&arr[1], &format!("{donde}[1]"))?;
    Ok((a, b))
}

fn leer_anotaciones(
    b: &Bloque,
    donde: &str,
    defecto: &[&str],
) -> Result<Vec<String>, ErrorDiagrama> {
    match opt_lista(b, "annotations", donde)? {
        None => Ok(defecto.iter().map(|s| (*s).to_string()).collect()),
        Some(arr) => arr
            .iter()
            .enumerate()
            .map(|(i, v)| cadena(v, &format!("{donde}[{i}]")))
            .collect(),
    }
}

fn rango_ejes_valido(lo: f64, hi: f64) -> bool {
    let span = hi - lo;
    lo.is_finite()
        && hi.is_finite()
        && lo != hi
        && span.is_finite()
        && (1000.0 / span).is_finite()
        && (lo * 1e13).is_finite()
        && (hi * 1e13).is_finite()
}

fn curva_segura(
    c: &mut Lienzo,
    ejes: &Ejes,
    puntos: &[Punto],
    estilo: usize,
    ancho: f64,
    color: &str,
) {
    let filtrados: Vec<Punto> = puntos
        .iter()
        .map(|&(x, y)| {
            if x.is_finite() && y.is_finite() && ejes.px(x).is_finite() && ejes.py(y).is_finite() {
                (x, y)
            } else {
                (f64::NAN, f64::NAN)
            }
        })
        .collect();
    ejes.curva(c, &filtrados, estilo, ancho, color);
}

mod equilibrio_cinetica;
mod espectros;
mod fases;

use equilibrio_cinetica::*;
use espectros::*;
use fases::*;

#[cfg(test)]
mod tests;
