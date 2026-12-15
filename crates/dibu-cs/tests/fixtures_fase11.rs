#![allow(clippy::unwrap_used)]

//! Los fixtures de la fase 11 (`fixtures/diagramas_cs_fase11.yaml`): claves que la referencia
//! de alucarD no implementa, así que no entran en la paridad de `diagramas_cs.yaml`.

use dibu_core::{leer_bloques, Registro};

const FIXTURES_FASE11: &str = include_str!("../../../fixtures/diagramas_cs_fase11.yaml");

fn render(id: &str) -> String {
    let mut reg = Registro::new();
    dibu_cs::registrar(&mut reg);
    let bloques = leer_bloques(FIXTURES_FASE11).unwrap();
    let b = bloques
        .iter()
        .find(|b| b.get("id").and_then(|v| v.as_str()) == Some(id))
        .unwrap_or_else(|| panic!("falta el fixture {id}"));
    reg.renderizar(b, true).unwrap()
}

#[test]
fn resaltado_marca_el_camino_del_ejemplo() {
    let svg = render("flowchart-resaltado-camino");
    assert_eq!(svg.matches("class=\"resaltado\"").count(), 7);
}

#[test]
fn blockly_no_tiene_conectores_y_rotula_en_python() {
    let svg = render("flowchart-blockly-hijitus");
    assert!(!svg.contains("data-arista") && !svg.contains("<line"));
    assert!(svg.contains(">while i &lt; n:<") && svg.contains(">try:<"));
}
