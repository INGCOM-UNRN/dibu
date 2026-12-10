//! Proyectores de dominio (`fromModel`) para `dibu-control`:
//! - `control_system` → `block_diagram`, `time_response`, `bode`, `nyquist`, `pole_zero`, `root_locus`
//! - `plant_model` → `instrumentation`, `cause_effect`, `loop_diagram`, `single_line`, `fault_tree`, `ics_zone`

use dibu_core::{Bloque, ErrorDiagrama, Registro};
use serde_json::{json, Map, Value};

pub fn registrar(reg: &mut Registro) {
    reg.registrar_proyector("block_diagram", proyectar_block_diagram);
    reg.registrar_proyector("time_response", proyectar_sistema_lti);
    reg.registrar_proyector("bode", proyectar_sistema_lti);
    reg.registrar_proyector("nyquist", proyectar_sistema_lti);
    reg.registrar_proyector("pole_zero", proyectar_sistema_lti);
    reg.registrar_proyector("root_locus", proyectar_sistema_lti);

    reg.registrar_proyector("instrumentation", proyectar_instrumentation);
    reg.registrar_proyector("cause_effect", proyectar_cause_effect);
    reg.registrar_proyector("loop_diagram", proyectar_loop_diagram);
    reg.registrar_proyector("single_line", proyectar_single_line);
    reg.registrar_proyector("fault_tree", proyectar_fault_tree);
    reg.registrar_proyector("ics_zone", proyectar_ics_zone);
}

fn objeto_modelo<'a>(
    modelo: &'a Value,
    nombre: &str,
) -> Result<&'a Map<String, Value>, ErrorDiagrama> {
    modelo.as_object().ok_or_else(|| {
        ErrorDiagrama::new(format!(
            "fromModel ({nombre}): el modelo debe ser un objeto"
        ))
    })
}

fn extraer_num_den(m: &Map<String, Value>) -> Option<(Value, Value)> {
    if let (Some(n), Some(d)) = (m.get("num"), m.get("den")) {
        return Some((n.clone(), d.clone()));
    }
    if let Some(planta) = m.get("plant").and_then(Value::as_object) {
        if let (Some(n), Some(d)) = (planta.get("num"), planta.get("den")) {
            return Some((n.clone(), d.clone()));
        }
    }
    None
}

fn proyectar_sistema_lti(
    modelo: &Value,
    _params: &Bloque,
    bloque: &Bloque,
) -> Result<Bloque, ErrorDiagrama> {
    let m = objeto_modelo(modelo, "control_system")?;
    let (num, den) = extraer_num_den(m).ok_or_else(|| {
        ErrorDiagrama::new("fromModel (control_system): falta 'plant: {num, den}' o '{num, den}'")
    })?;
    let mut sys = Map::new();
    sys.insert("num".into(), num);
    sys.insert("den".into(), den);
    if let Some(lbl) = m
        .get("plant")
        .and_then(|p| p.get("label"))
        .or_else(|| m.get("label"))
    {
        sys.insert("label".into(), lbl.clone());
    }
    let tipo = bloque.get("type").and_then(Value::as_str).unwrap_or("bode");
    let mut out = Map::new();
    out.insert("type".into(), json!(tipo));
    if let Some(t) = m.get("title") {
        out.insert("title".into(), t.clone());
    }
    if matches!(tipo, "pole_zero" | "root_locus") {
        out.insert("system".into(), Value::Object(sys));
    } else {
        out.insert("systems".into(), Value::Array(vec![Value::Object(sys)]));
    }
    Ok(out)
}

fn proyectar_block_diagram(
    modelo: &Value,
    _params: &Bloque,
    _bloque: &Bloque,
) -> Result<Bloque, ErrorDiagrama> {
    let m = objeto_modelo(modelo, "control_system")?;
    let mut out = Map::new();
    out.insert("type".into(), json!("block_diagram"));
    if let Some(t) = m.get("title") {
        out.insert("title".into(), t.clone());
    }
    let ctrl_lbl = m
        .get("controller")
        .and_then(|v| v.get("label"))
        .and_then(Value::as_str)
        .unwrap_or("C(s)");
    let plant_lbl = m
        .get("plant")
        .and_then(|v| v.get("label"))
        .and_then(Value::as_str)
        .unwrap_or("G(s)");
    let sens_lbl = m
        .get("sensor")
        .and_then(|v| v.get("label"))
        .and_then(Value::as_str)
        .unwrap_or("H(s)");
    out.insert("forward".into(), json!([ctrl_lbl, plant_lbl]));
    out.insert("feedback".into(), json!([sens_lbl]));
    Ok(out)
}

fn filtrar_por_area(lista: Option<&Value>, area: Option<&str>) -> Value {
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

fn proyectar_instrumentation(
    modelo: &Value,
    params: &Bloque,
    _bloque: &Bloque,
) -> Result<Bloque, ErrorDiagrama> {
    let m = objeto_modelo(modelo, "plant_model")?;
    let area = params.get("area").and_then(Value::as_str);
    let mut out = Map::new();
    out.insert("type".into(), json!("instrumentation"));
    if let Some(t) = m.get("title") {
        out.insert("title".into(), t.clone());
    }
    out.insert(
        "equipment".into(),
        filtrar_por_area(m.get("equipment"), area),
    );
    out.insert(
        "instruments".into(),
        filtrar_por_area(m.get("instruments"), area),
    );
    if let Some(lines) = m.get("lines") {
        out.insert("lines".into(), lines.clone());
    }
    Ok(out)
}

fn proyectar_cause_effect(
    modelo: &Value,
    _params: &Bloque,
    _bloque: &Bloque,
) -> Result<Bloque, ErrorDiagrama> {
    let m = objeto_modelo(modelo, "plant_model")?;
    let mut out = Map::new();
    out.insert("type".into(), json!("cause_effect"));
    if let Some(ce) = m.get("causeEffect").and_then(Value::as_object) {
        for (k, v) in ce {
            out.insert(k.clone(), v.clone());
        }
        return Ok(out);
    }
    let Some(interlocks) = m.get("interlocks").and_then(Value::as_array) else {
        return Err(ErrorDiagrama::new(
            "fromModel (plant_model → cause_effect): falta 'interlocks' o 'causeEffect'",
        ));
    };
    let mut causes = Vec::new();
    let mut effects = Vec::new();
    let mut effects_ids: Vec<String> = Vec::new();
    let mut matrix = Vec::new();
    for il in interlocks {
        let Some(obj) = il.as_object() else {
            continue;
        };
        let cid = obj
            .get("cause")
            .and_then(Value::as_str)
            .unwrap_or("C")
            .to_string();
        let desc = obj
            .get("description")
            .and_then(Value::as_str)
            .unwrap_or(&cid);
        let mut c_obj = json!({"id": cid, "tag": cid, "description": desc});
        if let Some(sil) = obj.get("sil") {
            c_obj["sil"] = sil.clone();
        }
        if let Some(v) = obj.get("voting") {
            c_obj["voting"] = v.clone();
        }
        causes.push(c_obj);
        if let Some(ef_list) = obj.get("effects").and_then(Value::as_array) {
            for ef in ef_list {
                let eid = ef
                    .as_str()
                    .or_else(|| ef.get("id").and_then(Value::as_str))
                    .unwrap_or("E")
                    .to_string();
                let action = ef.get("action").and_then(Value::as_str).unwrap_or("X");
                if !effects_ids.contains(&eid) {
                    effects_ids.push(eid.clone());
                    effects.push(json!({"id": eid, "tag": eid, "description": eid}));
                }
                matrix.push(json!({"cause": cid, "effect": eid, "action": action}));
            }
        }
    }
    out.insert("causes".into(), Value::Array(causes));
    out.insert("effects".into(), Value::Array(effects));
    out.insert("matrix".into(), Value::Array(matrix));
    Ok(out)
}

fn proyectar_loop_diagram(
    modelo: &Value,
    params: &Bloque,
    _bloque: &Bloque,
) -> Result<Bloque, ErrorDiagrama> {
    let m = objeto_modelo(modelo, "plant_model")?;
    let loop_id = params.get("loop").and_then(Value::as_str);
    let loops = m.get("loops").and_then(Value::as_array).ok_or_else(|| {
        ErrorDiagrama::new("fromModel (plant_model → loop_diagram): falta 'loops'")
    })?;
    let elegido = match loop_id {
        Some(id) => loops
            .iter()
            .find(|l| {
                l.get("id").and_then(Value::as_str) == Some(id)
                    || l.get("loop").and_then(Value::as_str) == Some(id)
            })
            .ok_or_else(|| {
                ErrorDiagrama::new(format!(
                    "fromModel (plant_model → loop_diagram): no existe el lazo {id:?}"
                ))
            })?,
        None => loops.first().ok_or_else(|| {
            ErrorDiagrama::new("fromModel (plant_model → loop_diagram): 'loops' está vacío")
        })?,
    };
    let mut out = elegido.as_object().cloned().unwrap_or_default();
    out.insert("type".into(), json!("loop_diagram"));
    Ok(out)
}

fn proyectar_single_line(
    modelo: &Value,
    _params: &Bloque,
    _bloque: &Bloque,
) -> Result<Bloque, ErrorDiagrama> {
    let m = objeto_modelo(modelo, "plant_model")?;
    let mut out = Map::new();
    out.insert("type".into(), json!("single_line"));
    if let Some(sl) = m.get("singleLine").and_then(Value::as_object) {
        for (k, v) in sl {
            out.insert(k.clone(), v.clone());
        }
        return Ok(out);
    }
    if let Some(elements) = m.get("elements") {
        out.insert("elements".into(), elements.clone());
        if let Some(conns) = m.get("connections") {
            out.insert("connections".into(), conns.clone());
        }
        return Ok(out);
    }
    // Derivación automática de `elements` y `connections` desde `buses` y `feeders`.
    let Some(buses) = m.get("buses").and_then(Value::as_array) else {
        return Err(ErrorDiagrama::new(
            "fromModel (plant_model → single_line): falta 'elements', 'buses' o 'singleLine'",
        ));
    };
    let mut elements = Vec::new();
    let mut connections = Vec::new();
    for (bi, b) in buses.iter().enumerate() {
        let bid = b.get("id").and_then(Value::as_str).unwrap_or("B1");
        let blbl = b.get("label").and_then(Value::as_str).unwrap_or(bid);
        let mut bus_el = json!({"id": bid, "kind": "bus", "label": blbl, "length": 4, "at": [3.0, bi as f64 * 3.0 + 1.0]});
        if let Some(v) = b.get("voltage") {
            bus_el["voltage"] = v.clone();
        }
        elements.push(bus_el);
    }
    if let Some(feeders) = m.get("feeders").and_then(Value::as_array) {
        for (fi, f) in feeders.iter().enumerate() {
            let fid = f.get("id").and_then(Value::as_str).unwrap_or("F1");
            let flbl = f.get("label").and_then(Value::as_str).unwrap_or(fid);
            let bus = f.get("bus").and_then(Value::as_str).unwrap_or("B1");
            let x = 1.5 + fi as f64 * 2.0;
            elements.push(json!({"id": fid, "kind": "motor", "label": flbl, "at": [x, 2.8]}));
            connections.push(json!({"from": bus, "to": fid}));
        }
    }
    out.insert("elements".into(), Value::Array(elements));
    out.insert("connections".into(), Value::Array(connections));
    Ok(out)
}

fn proyectar_fault_tree(
    modelo: &Value,
    params: &Bloque,
    _bloque: &Bloque,
) -> Result<Bloque, ErrorDiagrama> {
    let m = objeto_modelo(modelo, "plant_model")?;
    let mut out = Map::new();
    out.insert("type".into(), json!("fault_tree"));
    if let Some(ft) = m.get("faultTree").and_then(Value::as_object) {
        for (k, v) in ft {
            out.insert(k.clone(), v.clone());
        }
        return Ok(out);
    }
    let gate = params.get("gate").and_then(Value::as_str).unwrap_or("or");
    let top_label = params
        .get("topLabel")
        .and_then(Value::as_str)
        .unwrap_or("Falla del sistema");
    let mut hijos = Vec::new();
    if let Some(insts) = m.get("instruments").and_then(Value::as_array) {
        for ins in insts {
            if ins.get("p").is_some() || ins.get("lambda").is_some() {
                let tag = ins
                    .get("tag")
                    .or_else(|| ins.get("id"))
                    .and_then(Value::as_str)
                    .unwrap_or("EV");
                let mut ev = json!({"id": tag, "label": format!("Falla {tag}")});
                if let Some(p) = ins.get("p") {
                    ev["p"] = p.clone();
                }
                if let Some(l) = ins.get("lambda") {
                    ev["lambda"] = l.clone();
                }
                hijos.push(ev);
            }
        }
    }
    if hijos.is_empty() {
        return Err(ErrorDiagrama::new(
            "fromModel (plant_model → fault_tree): falta 'faultTree' o instrumentos con 'p'/'lambda'",
        ));
    }
    out.insert(
        "top".into(),
        json!({"id": "TOP", "label": top_label, "gate": gate, "children": hijos}),
    );
    Ok(out)
}

fn proyectar_ics_zone(
    modelo: &Value,
    _params: &Bloque,
    _bloque: &Bloque,
) -> Result<Bloque, ErrorDiagrama> {
    let m = objeto_modelo(modelo, "plant_model")?;
    let mut out = Map::new();
    out.insert("type".into(), json!("ics_zone"));
    if let Some(zones) = m.get("zones") {
        out.insert("zones".into(), zones.clone());
    } else {
        return Err(ErrorDiagrama::new(
            "fromModel (plant_model → ics_zone): falta 'zones'",
        ));
    }
    if let Some(conduits) = m.get("conduits") {
        out.insert("conduits".into(), conduits.clone());
    }
    Ok(out)
}
