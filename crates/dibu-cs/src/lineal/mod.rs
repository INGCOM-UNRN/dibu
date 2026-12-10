//! Renderizadores lineales de `dibu-cs` (`array`, `matrix`, `linked_list`, `stack`, `queue`).

use crate::common::{
    agregar_sub_lienzo, ancho_cabecera, ancho_texto, cabecera, campos_cabecera, encabezado,
    entero_b, enteros_set, es_truthy, fmt_hex, fmt_num_clean, hex, hex_b, lista_o_vacia,
    nombres_de_zonas, punteros, str_o, sub_lienzo, texto, texto_opt, valores, zona, Bloque,
    ErrorDiagrama, Lienzo, Punto, ALTO_ZONA, FILA_CABECERA, MONO, SANS,
};
use dibu_core::lectura::envolver_tipo;
use dibu_core::Registro;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::f64::consts::{FRAC_PI_2, PI};
use std::num::IntErrorKind;

const MAX_FILAS: usize = 10;
const MAX_COLUMNAS: usize = 10;
const MAX_CELDAS_PLANA: usize = 24;

pub fn registrar(reg: &mut Registro) {
    reg.registrar("array", render_array);
    reg.registrar("matrix", render_matrix);
    reg.registrar("linked_list", render_linked_list);
    reg.registrar("stack", render_stack);
    reg.registrar("queue", render_queue);
}

#[inline]
fn flag_f(b: &Bloque, clave: &str) -> bool {
    b.get(clave).is_some_and(es_truthy)
}

#[inline]
fn flag_t(b: &Bloque, clave: &str) -> bool {
    b.get(clave).map(es_truthy).unwrap_or(true)
}

fn capacidad(b: &Bloque, len_valores: usize, defecto: i64, minimo: i64, maximo: i64) -> usize {
    if b.contains_key("capacity") {
        entero_b(b, "capacity", defecto, minimo, maximo) as usize
    } else {
        let base = if len_valores > 0 {
            len_valores as i64
        } else {
            defecto
        };
        base.clamp(minimo, maximo) as usize
    }
}

fn valor_py(v: &Value) -> String {
    if v.is_null() {
        "None".to_string()
    } else {
        texto(v)
    }
}

fn repr_val(v: &Value) -> String {
    match v {
        Value::Null => "None".to_string(),
        Value::String(s) => format!("'{s}'"),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        _ => v.to_string(),
    }
}

mod arreglo;
mod lista;
mod matriz;
mod matriz_dinamica;
mod pila_cola;
mod secuencias;

use arreglo::*;
use lista::*;
use matriz::*;
use matriz_dinamica::*;
use pila_cola::*;
use secuencias::*;

#[cfg(test)]
mod tests;
