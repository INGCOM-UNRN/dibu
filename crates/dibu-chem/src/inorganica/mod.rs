//! Renderizadores de química inorgánica (M1c):
//! `crystal_field`, `complex`, `latimer`, `frost`, `born_haber`.

use crate::chem;
use crate::common::{
    ancho_formula, booleano, caja_vacia, carga_sup, coma, encabezado_q, entero, envolver_error,
    flecha_doble, flechita, geometria, opt_lista, opt_texto, romano, romano_signo, rotulo_q, tq,
};
use dibu_core::{valor_str, Bloque, ErrorDiagrama, Lienzo, Punto, Registro, SANS};
use dibu_plot::{fmt_g, Ejes, EjesConfig};
use serde_json::Value;
use std::collections::BTreeSet;

pub fn registrar(reg: &mut Registro) {
    reg.registrar("crystal_field", render_crystal_field);
    reg.registrar("complex", render_complex);
    reg.registrar("latimer", render_latimer);
    reg.registrar("frost", render_frost);
    reg.registrar("born_haber", render_born_haber);
}

fn mal_formado(tipo: &str, err: ErrorDiagrama) -> ErrorDiagrama {
    ErrorDiagrama::new(format!("bloque {tipo} mal formado: {err}"))
}

fn filas(c: &mut Lienzo, x: f64, mut y: f64, datos: &[(&str, String, bool)], ancho: f64) -> f64 {
    for (nombre, valor, blanco) in datos {
        c.t(
            x,
            y,
            &format!("{nombre}:"),
            10.5,
            700,
            "textMain",
            "start",
            SANS,
        );
        let x_valor = x + ancho;
        if *blanco {
            c.vacio(x_valor, x_valor + 110.0, y + 2.0);
        } else {
            tq(
                c, x_valor, y, valor, 10.5, 400, "textMain", "start", SANS, false,
            );
        }
        y += 20.0;
    }
    y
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

mod render;

use render::*;

#[cfg(test)]
mod tests;
