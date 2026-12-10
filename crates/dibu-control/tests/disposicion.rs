//! La disposición automática de `instrumentation`: sin `at`, se dibuja con las piezas sin
//! superponerse y en coordenadas positivas, y las posiciones dadas se respetan.

#![allow(clippy::unwrap_used)]

use dibu_control::industrial::disponer;
use dibu_core::{leer_bloques, Bloque, Registro};
use serde_json::Value;

const EJEMPLO: &str = r#"
type: instrumentation
title: Control de nivel TK-101
equipment:
  - {id: TK, kind: tank, at: [3, 3], label: "TK-101", level: 0.6}
  - {id: P1, kind: pump, at: [6, 5.2], label: "P-101"}
  - {id: LV, kind: control_valve, at: [8.5, 4.8], label: "LV-101"}
  - {id: HX, kind: heat_exchanger, at: [11, 4.8], label: "E-101"}
instruments:
  - {id: LT, tag: "LT 101", at: [5, 2]}
  - {id: LIC, tag: "LIC 101", at: [7, 1], location: dcs}
  - {id: TT, tag: "TT 101", at: [11, 2.5]}
lines:
  - {from: TK, to: P1}
  - {from: P1, to: LV}
  - {from: LV, to: HX}
  - {from: TK, to: LT, kind: capillary}
  - {from: LT, to: LIC, kind: electric}
  - {from: LIC, to: LV, kind: electric}
  - {from: HX, to: TT, kind: capillary}
"#;

fn bloque() -> Bloque {
    leer_bloques(EJEMPLO).unwrap().remove(0)
}

fn sin_at(mut b: Bloque) -> Bloque {
    for lista in ["equipment", "instruments"] {
        for e in b[lista].as_array_mut().unwrap() {
            e.as_object_mut().unwrap().remove("at");
        }
    }
    b
}

fn registro() -> Registro {
    let mut reg = Registro::new();
    dibu_control::registrar(&mut reg);
    reg
}

#[test]
fn sin_posiciones_se_dibuja_sin_superponer_y_en_positivo() {
    let b = sin_at(bloque());
    let ps = disponer(&b, false).unwrap();
    assert_eq!(ps.len(), 7);
    assert!(ps.iter().all(|p| p.automatica));
    for p in &ps {
        assert!(
            p.at.0 - p.tam.0 / 2.0 >= 0.29 && p.at.1 - p.tam.1 / 2.0 >= 0.29,
            "{p:?}"
        );
    }
    for (k, a) in ps.iter().enumerate() {
        for c in &ps[k + 1..] {
            let separados = (a.at.0 - c.at.0).abs() >= (a.tam.0 + c.tam.0) / 2.0 - 0.01
                || (a.at.1 - c.at.1).abs() >= (a.tam.1 + c.tam.1) / 2.0 - 0.01;
            assert!(separados, "{} y {} se superponen", a.id, c.id);
        }
    }
    let en = |id: &str| ps.iter().find(|p| p.id == id).unwrap().at;
    assert!(en("TK").0 < en("P1").0 && en("P1").0 < en("LV").0 && en("LV").0 < en("HX").0);
    let svg = registro().renderizar(&b, true).unwrap();
    assert!(!svg.contains("NaN") && svg.contains("LV-101"));
}

#[test]
fn las_dadas_se_respetan() {
    let b = bloque();
    let ps = disponer(&b, false).unwrap();
    assert!(ps.iter().all(|p| !p.automatica));
    assert_eq!(ps[0].at, (3.0, 3.0));

    let mut parcial = sin_at(bloque());
    parcial["equipment"][0]["at"] = Value::from(vec![2.0, 4.0]);
    let ps = disponer(&parcial, false).unwrap();
    assert_eq!((ps[0].at, ps[0].automatica), ((2.0, 4.0), false));
    assert!(ps[1..].iter().all(|p| p.automatica));
    assert!(ps.iter().find(|p| p.id == "P1").unwrap().at.0 > 3.0);
    assert!(disponer(&parcial, true)
        .unwrap()
        .iter()
        .all(|p| p.automatica));
}
