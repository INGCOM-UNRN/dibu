//! Renderizadores de recursión y árboles de `dibu-cs` (`call_stack`, `call_tree`, `tree`).

use crate::common::{
    agregar_sub_lienzo, ancho_texto, encabezado, entero, entero_b, es_truthy, fmt_hex,
    fmt_num_clean, hex, hex_b, strings_set, sub_lienzo, texto, valores, Bloque, ErrorDiagrama,
    Lienzo, Punto, MONO, SANS,
};
use dibu_core::lectura::envolver_tipo;
use dibu_core::Registro;
use serde_json::Value;
use std::cmp::Ordering;
use std::collections::BTreeMap;

const MAX_MARCOS: usize = 10;
const MAX_PASOS: usize = 8;
const MAX_LLAMADAS: usize = 40;
const MAX_NODOS_ARBOL: usize = 512;

pub fn registrar(reg: &mut Registro) {
    reg.registrar("call_stack", |c, b| {
        envolver_tipo("call_stack", pila_llamadas(c, b))
    });
    reg.registrar("call_tree", |c, b| {
        envolver_tipo("call_tree", arbol_llamadas(c, b))
    });
    reg.registrar("tree", |c, b| envolver_tipo("tree", arbol(c, b)));
}

mod arbol;
mod call_stack;
mod call_tree;

use arbol::*;
use call_stack::*;
use call_tree::*;

pub use arbol::{construir_arbol, Nodo};

#[cfg(test)]
mod tests;
