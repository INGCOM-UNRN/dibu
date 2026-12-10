
use super::*;
use dibu_core::Registro;
use serde_json::json;

fn registro() -> Registro {
    let mut reg = Registro::new();
    crate::registrar(&mut reg);
    reg
}

fn render(v: Value) -> Result<String, String> {
    registro()
        .renderizar(v.as_object().unwrap(), true)
        .map_err(|e| e.0)
}

fn lazo() -> Value {
    json!({
        "type": "process",
        "title": "Lazo de nivel",
        "equipment": [
            {"id": "T-101", "kind": "tank", "at": [2, 2], "name": "Tanque", "level": 0.6},
            {"id": "P-101", "kind": "pump", "at": [6, 4]},
            {"id": "LV-101", "kind": "control_valve", "at": [9, 3.55], "fail": "closed"}
        ],
        "instruments": [
            {"tag": "LT 101", "at": [0, 1]},
            {"tag": "LIC 101", "at": [4, 0], "location": "dcs"}
        ],
        "lines": [
            {"from": "T-101", "to": "P-101.suction", "label": "2\"-P-101", "stream": 1},
            {"from": "P-101.discharge", "to": "LV-101.in", "stream": 2},
            {"from": "LV-101.out", "to": [12, 3.55]},
            {"from": "LT 101", "to": "LIC 101", "kind": "electric"},
            {"from": "LIC 101", "to": "LV-101.actuator", "kind": "pneumatic"}
        ]
    })
}

#[test]
fn lazo_simple_sin_pagina() {
    let svg = render(lazo()).unwrap();
    assert!(svg.starts_with("<svg") && !svg.contains("NaN"));
    assert!(svg.contains(">T-101<") && svg.contains(">LIC<") && svg.contains(">FC<"));
    assert!(
        svg.contains("stroke-dasharray=\"6 3\""),
        "la señal eléctrica va a trazos"
    );
    assert!(svg.contains(">señal neumática<"), "la leyenda");
}

#[test]
fn en_pagina_la_grilla_llena_el_area() {
    let mut v = lazo();
    v["page"] = json!("A3");
    let svg = render(v).unwrap();
    assert!(svg.contains(r#"width="420mm" height="297mm""#));
    assert!(svg.contains(">Lazo de nivel<"), "el título va al cajetín");
    // La transformación del contenido no escala (la grilla ya llena el área).
    let i = svg.find("scale(").unwrap();
    let escala: f64 = svg[i + 6..].split(')').next().unwrap().parse().unwrap();
    assert!((0.9..=1.1).contains(&escala), "escala {escala}");
}

#[test]
fn saltos_donde_se_cruzan_las_canierias() {
    let v = json!({
        "type": "process",
        "equipment": [
            {"id": "a", "kind": "node", "at": [0, 2]},
            {"id": "b", "kind": "node", "at": [6, 2]},
            {"id": "c", "kind": "node", "at": [3, 0]},
            {"id": "d", "kind": "node", "at": [3, 4]}
        ],
        "lines": [{"from": "c", "to": "d"}, {"from": "a", "to": "b"}]
    });
    let svg = render(v.clone()).unwrap();
    assert_eq!(svg.matches(" A 4.5 4.5 0 0 1 ").count(), 1);
    let mut sin = v;
    sin["hops"] = json!(false);
    assert!(!render(sin).unwrap().contains(" A 4.5 4.5"));
}

#[test]
fn una_salida_que_mira_al_reves_rodea_la_pieza() {
    let mut e = Equipo {
        id: "E-1".into(),
        kind: "heat_exchanger",
        tag: "E-1".into(),
        nombre: vec!["Calentador".into()],
        specs: vec![],
        u: (0.0, 0.0),
        fijo: false,
        tam: (2.4, 0.9),
        vertical: false,
        datos: Bloque::new(),
        x: 100.0,
        y: 50.0,
        w: 96.0,
        h: 36.0,
    };
    let (punto, dir) = e.puerto("tube_out").unwrap();
    let a = Extremo {
        punto,
        dir: Some(dir),
        pieza: Some(Pieza::Equipo(&e)),
    };
    let z = Extremo {
        punto: (300.0, punto.1),
        dir: None,
        pieza: None,
    };
    let ps = rutear(&a, &z, &[], None, 20.0, Auto::Normal, Entorno::default());
    // Ningún tramo pasa por adentro de la caja (52..148 × 32..68).
    for w in ps.windows(2) {
        let (x0, x1) = (w[0].0.min(w[1].0), w[0].0.max(w[1].0));
        let (y0, y1) = (w[0].1.min(w[1].1), w[0].1.max(w[1].1));
        assert!(
            !(x0 < 147.0 && x1 > 53.0 && y0 < 67.0 && y1 > 33.0),
            "{ps:?}"
        );
    }
    // Por abajo, y por debajo del rótulo (tag y nombre).
    assert!(
        ps.iter().any(|p| p.1 > 68.0 + e.alto_rotulo_abajo()),
        "{ps:?}"
    );
    // Con `route`, el autor manda: no rodea.
    assert!(
        rutear(
            &a,
            &z,
            &[],
            Some("hv"),
            20.0,
            Auto::Normal,
            Entorno::default()
        )
        .len()
            < ps.len()
    );
    // Un equipo de línea no rodea: la cañería lo atraviesa.
    e.kind = "valve";
    let a = Extremo {
        punto,
        dir: Some(dir),
        pieza: Some(Pieza::Equipo(&e)),
    };
    assert_eq!(
        rutear(&a, &z, &[], None, 20.0, Auto::Normal, Entorno::default()).len(),
        2
    );
}

#[test]
fn puertos_y_rutas() {
    let mut reg = Registro::new();
    crate::registrar(&mut reg);
    let e = Equipo {
        id: "E-1".into(),
        kind: "heat_exchanger",
        tag: "E-1".into(),
        nombre: vec![],
        specs: vec![],
        u: (0.0, 0.0),
        fijo: true,
        tam: (2.4, 0.9),
        vertical: false,
        datos: Bloque::new(),
        x: 100.0,
        y: 50.0,
        w: 96.0,
        h: 36.0,
    };
    let ((x, y), d) = e.puerto("tube_in").unwrap();
    assert_eq!((x, d), (52.0, (-1.0, 0.0)));
    assert!((y - 41.0).abs() < 1e-9);
    assert_eq!(e.puerto("n@0.25").unwrap().0, (76.0, 32.0));
    assert!(e.puerto("discharge").unwrap_err().contains("shell_in"));
    assert!(e.puerto("n@3").unwrap_err().contains("de 0 a 1"));
    // Salida por un puerto: el primer tramo sigue su dirección.
    let a = Extremo {
        punto: (0.0, 0.0),
        dir: Some((0.0, -1.0)),
        pieza: None,
    };
    let z = Extremo {
        punto: (100.0, -50.0),
        dir: Some((-1.0, 0.0)),
        pieza: None,
    };
    let r = rutear(&a, &z, &[], None, 10.0, Auto::Normal, Entorno::default());
    assert_eq!(r, vec![(0.0, 0.0), (0.0, -50.0), (100.0, -50.0)]);
}

#[test]
fn errores() {
    let err = |v: Value| render(v).unwrap_err();
    assert!(err(json!({"type": "process"})).contains("falta equipment"));
    assert!(err(
        json!({"type": "process", "equipment": [{"id": "x", "kind": "olla", "at": [0, 0]}]})
    )
    .contains("tank, vessel"));
    assert!(err(json!({"type": "process", "equipment": [{"id": "x", "kind": "tank", "at": [0, 0]}, {"id": "x", "kind": "pump", "at": [3, 0]}]})).contains("repetido"));
    assert!(err(json!({"type": "process", "equipment": [{"id": "x", "kind": "tank", "at": [0, 0]}], "lines": [{"from": "x", "to": "y"}]})).contains("no hay un equipo"));
    assert!(err(json!({"type": "process", "equipment": [{"id": "x", "kind": "pump", "at": [0, 0]}], "lines": [{"from": "x.feed", "to": [3, 0]}]})).contains("suction"));
    assert!(err(json!({"type": "process", "equipment": [{"id": "x", "kind": "tank", "at": [0, 0]}], "lines": [{"from": "x", "to": [3, 3], "kind": "vapor"}]})).contains("utility"));
    assert!(err(json!({"type": "process", "equipment": [{"id": "x", "kind": "tank", "at": [0, 0]}], "colour": 1})).contains("campo desconocido"));
    assert!(err(json!({"type": "process", "instruments": [{"tag": "TI 1", "at": [0, 0], "location": "nube"}]})).contains("panel_back"));
    assert!(err(json!({"type": "process", "equipment": [{"id": "x", "kind": "tank", "at": [0, 0]}], "streamTable": {"columns": ["a"], "rows": [[1, 2]]}})).contains("2 valores"));
}

#[test]
fn todos_los_equipos_e_instrumentos_se_dibujan() {
    let equipos: Vec<Value> = EQUIPOS
            .iter()
            .enumerate()
            .map(|(i, (k, _, _))| json!({"id": format!("E{i}"), "kind": k, "at": [(i % 7) as f64 * 4.0, (i / 7) as f64 * 5.0], "name": "Equipo", "level": 0.5}))
            .collect();
    let instrumentos: Vec<Value> = UBICACIONES
        .iter()
        .enumerate()
        .map(|(i, u)| json!({"tag": format!("TIC {i}"), "at": [i as f64 * 2.0, 22], "location": u}))
        .collect();
    let lineas: Vec<Value> = LINEAS
            .iter()
            .enumerate()
            .map(|(i, (k, _))| json!({"from": [i as f64 * 3.0, 25], "to": [i as f64 * 3.0 + 2.0, 25], "kind": k}))
            .collect();
    for pagina in [
        json!(null),
        json!({"size": "A2", "orientation": "portrait"}),
    ] {
        let mut v = json!({"type": "process", "equipment": equipos, "instruments": instrumentos, "lines": lineas, "banner": true});
        if !pagina.is_null() {
            v["page"] = pagina;
        }
        let svg = render(v).unwrap();
        assert!(!svg.contains("NaN") && !svg.contains("inf"));
    }
}
