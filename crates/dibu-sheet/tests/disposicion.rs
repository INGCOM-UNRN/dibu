//! La disposición automática de `process`: las láminas de `fixtures/laminas` sin ninguna
//! posición se dibujan, sin piezas superpuestas, y las posiciones que se dan se respetan.

use dibu_core::{leer_bloques, Bloque, Registro};
use dibu_sheet::proceso::{disponer, Posicion};
use serde_json::Value;
use std::time::Instant;

const LAMINAS: &[(&str, &str)] = &[
    (
        "a4_control_nivel",
        include_str!("../../../fixtures/laminas/a4_control_nivel.yaml"),
    ),
    (
        "a3_destilacion",
        include_str!("../../../fixtures/laminas/a3_destilacion.yaml"),
    ),
    (
        "a0_stress",
        include_str!("../../../fixtures/laminas/a0_stress.yaml"),
    ),
    (
        "a0_complejo",
        include_str!("../../../fixtures/laminas/a0_complejo.yaml"),
    ),
];

fn registro() -> Registro {
    let mut reg = Registro::new();
    dibu_sheet::registrar(&mut reg);
    reg
}

fn bloque(yaml: &str) -> Bloque {
    leer_bloques(yaml).unwrap().remove(0)
}

/// El bloque sin ningún `at` en equipos e instrumentos.
fn sin_posiciones(mut b: Bloque) -> Bloque {
    for lista in ["equipment", "instruments"] {
        if let Some(Value::Array(l)) = b.get_mut(lista) {
            for e in l {
                e.as_object_mut().unwrap().remove("at");
            }
        }
    }
    b
}

fn superpuestas(ps: &[Posicion]) -> Vec<(String, String)> {
    let caja = |p: &Posicion| {
        (
            p.at.0 - p.tam.0 / 2.0,
            p.at.1 - p.tam.1 / 2.0,
            p.at.0 + p.tam.0 / 2.0,
            p.at.1 + p.tam.1 / 2.0,
        )
    };
    let mut salida = Vec::new();
    for (k, a) in ps.iter().enumerate() {
        for b in &ps[k + 1..] {
            if a.tam == (0.0, 0.0) || b.tam == (0.0, 0.0) {
                continue;
            }
            let (p, q) = (caja(a), caja(b));
            if p.0 < q.2 - 0.01 && q.0 < p.2 - 0.01 && p.1 < q.3 - 0.01 && q.1 < p.3 - 0.01 {
                salida.push((a.id.clone(), b.id.clone()));
            }
        }
    }
    salida
}

#[test]
fn las_laminas_sin_posiciones_se_dibujan_sin_superponer_piezas() {
    let reg = registro();
    for (nombre, yaml) in LAMINAS {
        let b = sin_posiciones(bloque(yaml));
        let t = Instant::now();
        let ps = disponer(&b, false).unwrap_or_else(|e| panic!("{nombre}: {e}"));
        let dt = t.elapsed();
        assert!(dt.as_secs_f64() < 5.0, "{nombre}: tardó {dt:?}");
        assert!(ps.iter().all(|p| p.automatica), "{nombre}");
        assert!(
            ps.iter().all(|p| p.at.0.is_finite() && p.at.1.is_finite()),
            "{nombre}"
        );
        let choques = superpuestas(&ps);
        assert!(choques.is_empty(), "{nombre}: {choques:?}");
        let svg = reg
            .renderizar(&b, true)
            .unwrap_or_else(|e| panic!("{nombre}: {e}"));
        assert!(!svg.contains("NaN") && !svg.contains("inf"), "{nombre}");
    }
}

#[test]
fn una_cadena_queda_de_izquierda_a_derecha_con_la_caneria_recta() {
    let b = sin_posiciones(bloque(LAMINAS[0].1));
    let ps = disponer(&b, false).unwrap();
    let en = |id: &str| ps.iter().find(|p| p.id == id).unwrap().at;
    let (t, p, fe, fv) = (en("T-101"), en("P-101"), en("FE-101"), en("FV-101"));
    assert!(t.0 < p.0 && p.0 < fe.0 && fe.0 < fv.0, "{ps:?}");
    // La descarga de la bomba sale por arriba de su carcasa (0,45 sobre el centro): la placa
    // orificio y la válvula quedan a esa altura.
    assert!((p.1 - 0.45 - fe.1).abs() < 0.011, "{p:?} {fe:?}");
    assert!((fe.1 - fv.1).abs() < 0.011, "{fe:?} {fv:?}");
    // El transmisor de nivel, al lado del tanque; el controlador, encima del transmisor.
    let (lt, lic) = (en("LT 101"), en("LIC 101"));
    assert!(lt.0 > t.0 + 1.0 && lic.1 < lt.1 - 1.0, "{lt:?} {lic:?}");
}

#[test]
fn las_posiciones_dadas_se_respetan() {
    let mut b = sin_posiciones(bloque(LAMINAS[0].1));
    let t101 = b["equipment"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|e| e["id"] == "T-101")
        .unwrap();
    t101["at"] = serde_json::json!([4, 4]);
    let ps = disponer(&b, false).unwrap();
    let t = ps.iter().find(|p| p.id == "T-101").unwrap();
    assert_eq!((t.at, t.automatica), ((4.0, 4.0), false));
    assert!(ps.iter().filter(|p| p.id != "T-101").all(|p| p.automatica));
    // La bomba se acomoda a la salida del tanque dado.
    let p = ps.iter().find(|p| p.id == "P-101").unwrap();
    assert!(p.at.0 > 5.0, "{p:?}");
    assert!(superpuestas(&ps).is_empty());
    // Con `todas`, también se recalcula la del tanque.
    let ps = disponer(&b, true).unwrap();
    assert!(ps.iter().all(|p| p.automatica));
}

#[test]
fn con_todas_las_posiciones_no_cambia_nada() {
    for (nombre, yaml) in LAMINAS {
        let b = bloque(yaml);
        let ps = disponer(&b, false).unwrap();
        for p in &ps {
            let dado = &b[p.lista][p.indice]["at"];
            assert!(!p.automatica, "{nombre}: {}", p.id);
            assert_eq!(
                (dado[0].as_f64().unwrap(), dado[1].as_f64().unwrap()),
                p.at,
                "{nombre}: {}",
                p.id
            );
        }
    }
}
