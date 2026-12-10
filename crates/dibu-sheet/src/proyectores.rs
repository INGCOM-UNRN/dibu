//! Proyector de dominio (`fromModel`) para `dibu-sheet`:
//! `plant_model` → `process` (con filtro opcional por `area`).

use dibu_core::{Bloque, ErrorDiagrama, Registro};
use serde_json::{json, Map, Value};

pub fn registrar(reg: &mut Registro) {
    reg.registrar_proyector("process", proyectar_process);
}

fn filtrar_area(lista: Option<&Value>, area: Option<&str>) -> Value {
    let Some(arr) = lista.and_then(Value::as_array) else {
        return Value::Array(Vec::new());
    };
    let Some(a) = area else {
        return Value::Array(arr.clone());
    };
    Value::Array(
        arr.iter()
            .filter(|it| {
                it.get("area")
                    .and_then(Value::as_str)
                    .is_none_or(|x| x == a)
            })
            .cloned()
            .collect(),
    )
}

fn proyectar_process(
    modelo: &Value,
    params: &Bloque,
    _bloque: &Bloque,
) -> Result<Bloque, ErrorDiagrama> {
    let m = modelo.as_object().ok_or_else(|| {
        ErrorDiagrama::new("fromModel (plant_model → process): el modelo debe ser un objeto")
    })?;
    let area = params.get("area").and_then(Value::as_str);

    let mut out = Map::new();
    out.insert("type".into(), json!("process"));
    if let Some(t) = m.get("title") {
        out.insert("title".into(), t.clone());
    }
    let eq = filtrar_area(m.get("equipment"), area);
    let inst = filtrar_area(m.get("instruments"), area);
    out.insert("equipment".into(), eq);
    if inst.as_array().is_some_and(|a| !a.is_empty()) {
        out.insert("instruments".into(), inst);
    }
    if let Some(lines) = m.get("lines") {
        out.insert("lines".into(), lines.clone());
    }
    if let Some(areas) = m.get("areas") {
        out.insert("areas".into(), areas.clone());
    }
    if let Some(st) = m.get("streamTable") {
        out.insert("streamTable".into(), st.clone());
    }
    Ok(out)
}
