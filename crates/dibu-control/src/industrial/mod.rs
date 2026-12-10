//! Diagramas industriales: `instrumentation` (P&ID ISA-5.1), `ladder` (PLC) y `grafcet`.

use crate::math::numero;
use dibu_core::disposicion::Posicion;
use dibu_core::{
    ancho_texto, bool_opt, encabezado, esc, str_opt, valor_str, Bloque, ErrorDiagrama, Lienzo,
    Punto, MONO, SANS,
};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap};

mod pid;
mod plc;

pub use pid::*;
pub use plc::*;

#[cfg(test)]
mod tests;
