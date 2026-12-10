//! Proyectores de dominio (`fromModel`) para `dibu-comp`:
//! - `boolean_fn` → `truth_table`, `karnaugh`, `logic_circuit`
//! - `key_sequence` → `avl`, `bplus_tree`, `heap`, `hash_table`

use dibu_core::{Bloque, ErrorDiagrama, Registro};
use serde_json::{json, Map, Value};

pub fn registrar(reg: &mut Registro) {
    reg.registrar_proyector("truth_table", proyectar_booleano);
    reg.registrar_proyector("karnaugh", proyectar_booleano);
    reg.registrar_proyector("logic_circuit", proyectar_booleano);

    reg.registrar_proyector("avl", proyectar_claves);
    reg.registrar_proyector("bplus_tree", proyectar_claves);
    reg.registrar_proyector("heap", proyectar_claves);
    reg.registrar_proyector("hash_table", proyectar_claves);
}

fn proyectar_booleano(
    modelo: &Value,
    _params: &Bloque,
    bloque: &Bloque,
) -> Result<Bloque, ErrorDiagrama> {
    let m = modelo.as_object().ok_or_else(|| {
        ErrorDiagrama::new("fromModel (boolean_fn): el modelo debe ser un objeto")
    })?;
    let tipo = bloque
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or("truth_table");
    let mut out = Map::new();
    out.insert("type".into(), json!(tipo));
    if let Some(t) = m.get("title") {
        out.insert("title".into(), t.clone());
    }
    if let Some(v) = m.get("vars").or_else(|| m.get("variables")) {
        out.insert("vars".into(), v.clone());
    }
    if let Some(e) = m.get("expr").or_else(|| m.get("expression")) {
        out.insert("expr".into(), e.clone());
    }
    if let Some(mt) = m.get("minterms") {
        out.insert("minterms".into(), mt.clone());
    }
    if let Some(dc) = m.get("dontCares") {
        out.insert("dontCares".into(), dc.clone());
    }
    Ok(out)
}

fn proyectar_claves(
    modelo: &Value,
    _params: &Bloque,
    bloque: &Bloque,
) -> Result<Bloque, ErrorDiagrama> {
    let m = modelo.as_object().ok_or_else(|| {
        ErrorDiagrama::new("fromModel (key_sequence): el modelo debe ser un objeto")
    })?;
    let tipo = bloque.get("type").and_then(Value::as_str).unwrap_or("avl");
    let mut out = Map::new();
    out.insert("type".into(), json!(tipo));
    if let Some(t) = m.get("title") {
        out.insert("title".into(), t.clone());
    }
    let claves = m
        .get("keys")
        .or_else(|| m.get("values"))
        .or_else(|| m.get("insert"))
        .ok_or_else(|| {
            ErrorDiagrama::new("fromModel (key_sequence): falta 'keys', 'values' o 'insert'")
        })?;
    match tipo {
        "heap" => {
            out.insert("values".into(), claves.clone());
        }
        "hash_table" => {
            out.insert("keys".into(), claves.clone());
            if let Some(sz) = m.get("size") {
                out.insert("size".into(), sz.clone());
            }
        }
        _ => {
            out.insert("keys".into(), claves.clone());
            if let Some(ord) = m.get("order") {
                out.insert("order".into(), ord.clone());
            }
        }
    }
    Ok(out)
}
