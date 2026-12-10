use super::*;
use dibu_core::Paleta;
use serde_json::json;

#[test]
fn grafcet_rechaza_or_y_and_vacios_sin_panic() {
    for clave in ["or", "and"] {
        let val = json!({
            "type": "grafcet",
            "steps": [{ clave: [] }]
        });
        let bloque = val.as_object().unwrap();
        let mut lienzo = Lienzo::new(Paleta::para(true), "test".to_string());
        let res = render_grafcet(&mut lienzo, bloque);
        assert!(res.is_err(), "grafcet con '{clave}: []' debe devolver Err");
    }
}

#[test]
fn grafcet_rechaza_or_vacio_anidado_sin_panic() {
    let val = json!({
        "type": "grafcet",
        "steps": [
            {"step": 0, "initial": true},
            {"or": [[{"step": 1}], [{"and": []}]]}
        ]
    });
    let bloque = val.as_object().unwrap();
    let mut lienzo = Lienzo::new(Paleta::para(true), "test".to_string());
    let res = render_grafcet(&mut lienzo, bloque);
    assert!(res.is_err());
}

#[test]
fn instrumentation_tank_valida_level_finito_y_rango_0_1() {
    for malo in [
        json!(1e308),
        json!(-1e308),
        json!(1e305),
        json!(-0.1),
        json!(1.2),
        json!("alto"),
        json!(true),
    ] {
        let val = json!({
            "type": "instrumentation",
            "equipment": [{"id": "T1", "kind": "tank", "at": [2, 2], "level": malo}]
        });
        let mut lienzo = Lienzo::new(Paleta::para(true), "test".to_string());
        assert!(
            render_instrumentation(&mut lienzo, val.as_object().unwrap()).is_err(),
            "level={malo} debía rechazarse"
        );
    }
    for bueno in [0.0, 0.6, 1.0] {
        let val = json!({
            "type": "instrumentation",
            "equipment": [{"id": "T1", "kind": "tank", "at": [2, 2], "level": bueno}]
        });
        let mut lienzo = Lienzo::new(Paleta::para(true), "test".to_string());
        render_instrumentation(&mut lienzo, val.as_object().unwrap())
            .unwrap_or_else(|e| panic!("level={bueno} falló: {e}"));
        let svg = lienzo.partes.join("");
        assert!(!svg.contains("inf") && !svg.contains("NaN"));
    }
}
