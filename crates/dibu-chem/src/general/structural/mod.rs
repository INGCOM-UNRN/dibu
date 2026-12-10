//! Renderizadores estructurales de química general (M1b1):
//! `molecule`, `reaction`, `vsepr`, `orbitals`, `energy_profile`, `galvanic_cell`, `unit_cell`.

use crate::chem;
use crate::common::{
    ancho_formula, booleano, caja_vacia, cajas, carga_sup, coma, encabezado_q, entero,
    envolver_error, es_bool_true, flecha_doble, geometria, incrustar, num, opt_lista, opt_num,
    opt_texto, por_pares, rotulo_q, tq, GEOMETRIAS,
};
use crate::general::disposicion::{self, grados, AnilloDado, Entrada, Plantilla, Relativo};
use dibu_core::{fmt_num_clean, valor_str, Bloque, ErrorDiagrama, Lienzo, Punto, Registro, SANS};
use dibu_plot::{fmt_g, GUIONES};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::f64::consts::PI;
use std::fmt::Write as _;

const MAX_PUNTOS_LEWIS: i64 = 24;
const MAX_FONT_SIZE_MOL: f64 = 200.0;

pub fn registrar(reg: &mut Registro) {
    reg.registrar("molecule", render_molecule);
    reg.registrar("reaction", render_reaction);
    reg.registrar("vsepr", render_vsepr);
    reg.registrar("orbitals", render_orbitals);
    reg.registrar("energy_profile", render_energy_profile);
    reg.registrar("galvanic_cell", render_galvanic_cell);
    reg.registrar("unit_cell", render_unit_cell);
}

fn es_truthy_val(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(m) => !m.is_empty(),
    }
}

fn par_coords(val: &Value, donde: &str) -> Result<Punto, ErrorDiagrama> {
    let arr = val
        .as_array()
        .ok_or_else(|| ErrorDiagrama::new(format!("{donde}: tiene que ser [x, y]")))?;
    if arr.len() != 2 {
        return Err(ErrorDiagrama::new(format!(
            "{donde}: tiene que tener exactamente 2 coordenadas [x, y]"
        )));
    }
    let x = num(&arr[0], donde)?;
    let y = num(&arr[1], donde)?;
    Ok((x, y))
}

mod energia_celda;
mod molecula;
mod reaccion_orbitales;

use energia_celda::*;
use molecula::*;
use reaccion_orbitales::*;

pub use energia_celda::{resolver_perfil_energia, EstadoEnergia, ModeloPerfilEnergia};
pub use molecula::{disponer, ubicar, Ajuste, AtomoUbicado, Enlaces, Valor};
pub use reaccion_orbitales::{resolver_vsepr, ModeloVsepr};

#[cfg(test)]
mod tests;
