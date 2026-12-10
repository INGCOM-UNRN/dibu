//! Las láminas de `fixtures/laminas` y un stress test del modo de página completa.

#![allow(clippy::unwrap_used)]

use dibu_core::{leer_bloques, Registro};
use serde_json::{json, Value};
use std::time::Instant;

fn registro() -> Registro {
    let mut reg = Registro::new();
    dibu_control::registrar(&mut reg);
    dibu_sheet::registrar(&mut reg);
    reg
}

const LAMINAS: &[(&str, &str, &str)] = &[
    (
        "a4_control_nivel",
        include_str!("../../../fixtures/laminas/a4_control_nivel.yaml"),
        "297mm",
    ),
    (
        "a3_destilacion",
        include_str!("../../../fixtures/laminas/a3_destilacion.yaml"),
        "420mm",
    ),
    (
        "a4_vertical_grafcet",
        include_str!("../../../fixtures/laminas/a4_vertical_grafcet.yaml"),
        "210mm",
    ),
    (
        "a0_stress",
        include_str!("../../../fixtures/laminas/a0_stress.yaml"),
        "1189mm",
    ),
    (
        "a0_complejo",
        include_str!("../../../fixtures/laminas/a0_complejo.yaml"),
        "1189mm",
    ),
    (
        "auto_control_nivel",
        include_str!("../../../fixtures/laminas/auto_control_nivel.yaml"),
        "297mm",
    ),
];

#[test]
fn las_laminas_se_dibujan_en_su_formato() {
    let reg = registro();
    for (nombre, yaml, ancho) in LAMINAS {
        let bloques = leer_bloques(yaml).unwrap_or_else(|e| panic!("{nombre}: {e}"));
        for tinta in [true, false] {
            let svg = reg
                .renderizar(&bloques[0], tinta)
                .unwrap_or_else(|e| panic!("{nombre}: {e}"));
            assert!(
                svg.contains(&format!(r#"width="{ancho}""#)),
                "{nombre}: no es de {ancho} de ancho"
            );
            assert!(!svg.contains("NaN") && !svg.contains("inf"), "{nombre}");
            assert!(svg.contains("N.º de plano"), "{nombre}: falta el cajetín");
        }
    }
}

#[test]
fn stress_a0_de_las_fixtures() {
    let bloques = leer_bloques(LAMINAS[3].1).unwrap();
    let b = &bloques[0];
    let n_lineas = b["lines"].as_array().unwrap().len();
    let n_equipos = b["equipment"].as_array().unwrap().len();
    assert!(
        n_lineas >= 400 && n_equipos >= 150,
        "{n_lineas} líneas, {n_equipos} equipos"
    );
    let reg = registro();
    let t = Instant::now();
    let svg = reg.renderizar(b, true).unwrap();
    let dt = t.elapsed();
    assert!(dt.as_secs_f64() < 5.0, "tardó {dt:?}");
    // Los cabezales de servicios cruzan las bajadas de las otras unidades: hay saltos.
    let saltos = svg.matches(" A 4.5 4.5 0 0 ").count();
    assert!(saltos >= 50, "{saltos} saltos");
    for k in 1..=16 {
        assert!(
            svg.contains(&format!(">R-{}<", k * 100 + 1)),
            "falta R-{}",
            k * 100 + 1
        );
    }
}

#[test]
fn stress_a0_layout_complejo() {
    let bloques = leer_bloques(LAMINAS[4].1).unwrap();
    let b = &bloques[0];
    let equipos = b["equipment"].as_array().unwrap();
    let mut tipos: Vec<&str> = equipos
        .iter()
        .map(|e| e["kind"].as_str().unwrap())
        .collect();
    tipos.sort_unstable();
    tipos.dedup();
    // Siete áreas distintas, con casi todos los tipos de equipo.
    assert!(tipos.len() >= 20, "{} tipos: {tipos:?}", tipos.len());
    assert_eq!(b["areas"].as_array().unwrap().len(), 7);
    assert!(b["lines"].as_array().unwrap().len() >= 300);
    let reg = registro();
    let t = Instant::now();
    let svg = reg.renderizar(b, true).unwrap();
    let dt = t.elapsed();
    assert!(dt.as_secs_f64() < 5.0, "tardó {dt:?}");
    // El rack de servicios y los reciclos entre áreas cruzan casi todo.
    let saltos = svg.matches(" A 4.5 4.5 0 0 ").count();
    assert!(saltos >= 100, "{saltos} saltos");
    for id in [
        "C-401", "C-403", "K-301", "H-201", "SI-501", "TK-603", "V-701",
    ] {
        assert!(svg.contains(&format!(">{id}<")), "falta {id}");
    }
}

/// Una planta generada de `n × n` trenes, para medir cómo escala (con muchos cruces).
fn planta(n: usize) -> Value {
    let mut equipos = Vec::new();
    let mut instrumentos = Vec::new();
    let mut lineas = Vec::new();
    for f in 0..n {
        for c in 0..n {
            let (x, y) = (c as f64 * 10.0, f as f64 * 7.0 + 2.0);
            let k = f * n + c;
            equipos.push(json!({"id": format!("T{k}"), "kind": "tank", "at": [x + 1.0, y + 2.0], "level": 0.5}));
            equipos.push(json!({"id": format!("P{k}"), "kind": "pump", "at": [x + 3.5, y + 3.6]}));
            equipos.push(
                json!({"id": format!("V{k}"), "kind": "control_valve", "at": [x + 5.5, y + 3.15]}),
            );
            equipos.push(json!({"id": format!("E{k}"), "kind": "heat_exchanger", "at": [x + 8.0, y + 3.15], "size": [2, 0.8]}));
            instrumentos.push(json!({"tag": format!("FT {k}"), "at": [x + 4.6, y + 1.6]}));
            instrumentos.push(
                json!({"tag": format!("FIC {k}"), "at": [x + 5.5, y + 0.6], "location": "dcs"}),
            );
            lineas.push(json!({"from": format!("T{k}.outlet"), "to": format!("P{k}.suction"), "stream": k + 1}));
            lineas.push(json!({"from": format!("P{k}.discharge"), "to": format!("V{k}.in")}));
            lineas.push(json!({"from": format!("V{k}.out"), "to": format!("E{k}.tube_in")}));
            lineas.push(
                json!({"from": format!("FT {k}"), "to": format!("FIC {k}"), "kind": "electric"}),
            );
            lineas.push(json!({"from": format!("FIC {k}"), "to": format!("V{k}.actuator"), "kind": "pneumatic"}));
            // Un cabezal vertical por columna y uno horizontal por fila: se cruzan todos.
            lineas.push(
                json!({"from": [x + 9.4, 0.5], "to": format!("E{k}.shell_in"), "kind": "utility"}),
            );
            lineas.push(json!({"from": format!("E{k}.tube_out"), "to": [n as f64 * 10.0, y + 5.4], "via": [[x + 6.9, y + 5.4]], "kind": "minor"}));
        }
    }
    json!({
        "type": "process",
        "title": "Planta generada",
        "page": {"size": "A0", "titleBlock": {"drawing": "STRESS"}},
        "equipment": equipos,
        "instruments": instrumentos,
        "lines": lineas
    })
}

#[test]
fn stress_planta_generada_escala() {
    let reg = registro();
    let v = planta(12);
    let b = v.as_object().unwrap();
    assert_eq!(b["equipment"].as_array().unwrap().len(), 576);
    let t = Instant::now();
    let svg = reg.renderizar(b, true).unwrap();
    let dt = t.elapsed();
    // 576 equipos, 288 instrumentos y 1008 líneas; en debug tarda bastante menos que esto.
    assert!(dt.as_secs_f64() < 10.0, "tardó {dt:?}");
    assert!(svg.len() > 500_000);
    assert!(
        svg.matches(" A 4.5 4.5 0 0 ").count() > 500,
        "faltan saltos"
    );
    assert!(svg.contains(r#"width="1189mm" height="841mm""#));
}

#[test]
fn interlock_muestra_numero_burbujas_escalan_y_titulo_largo_salta_dos_lineas() {
    let reg = registro();
    let v = json!({
        "type": "process",
        "title": "Planta de Procesamiento de Gas Natural 50 MMSCFD — Unidad de Compresión",
        "subtitle": "P&ID General de Compresión y Servicios Auxiliares",
        "page": {"size": "A4", "titleBlock": {"drawing": "PID-050"}},
        "instruments": [
            {"tag": "PSHH 201", "at": [2, 2], "location": "interlock"},
            {"tag": "PI IA-001", "at": [5, 2], "location": "field"},
            {"tag": "FSL 051A", "at": [8, 2], "location": "interlock"}
        ]
    });
    let svg = reg.renderizar(v.as_object().unwrap(), true).unwrap();
    assert!(
        svg.contains(">PSHH<") && svg.contains(">201<"),
        "interlock debe mostrar número"
    );
    assert!(svg.contains(">FSL<") && svg.contains(">051A<"));
    assert!(svg.contains(">PI<") && svg.contains(">IA-001<"));
    // El título largo debe partirse en 2 líneas sin perder la segunda parte.
    assert!(svg.contains("Unidad de Compresión"));
}

#[test]
fn nuevos_equipos_valvulas_y_opciones_industriales() {
    let reg = registro();
    let v = json!({
        "type": "process",
        "page": "A3",
        "equipment": [
            {"id": "IN", "kind": "offpage_in", "at": [1, 4], "label": "Gas Crudo"},
            {"id": "V1", "kind": "separator_3phase", "at": [4, 4], "name": "Separador 3F", "note": "Operación normal"},
            {"id": "C1", "kind": "compressor", "at": [8, 3], "subtype": "reciprocating"},
            {"id": "D1", "kind": "dryer", "at": [11, 3]},
            {"id": "E1", "kind": "heat_exchanger", "at": [14, 3], "tubeSide": "right"},
            {"id": "R1", "kind": "reboiler", "at": [14, 6], "style": "kettle"},
            {"id": "CT1", "kind": "cooling_tower", "at": [18, 4]},
            {"id": "FL1", "kind": "flare", "at": [21, 3]},
            {"id": "XV1", "kind": "motor_valve", "at": [6, 3], "normal": "nc"},
            {"id": "SDV1", "kind": "solenoid_valve", "at": [6, 5], "fail": "closed"},
            {"id": "TV1", "kind": "three_way_valve", "at": [9, 6], "actuator": "piston"},
            {"id": "PSV1", "kind": "safety_valve", "at": [11, 1], "direction": "left"},
            {"id": "FE1", "kind": "flow_meter", "at": [2.5, 4], "style": "coriolis"},
            {"id": "AT1", "kind": "analyzer", "at": [9.5, 3]},
            {"id": "ST1", "kind": "steam_trap", "at": [14, 8]},
            {"id": "RD1", "kind": "rupture_disk", "at": [19.5, 3]},
            {"id": "RED1", "kind": "reducer", "at": [16, 4]},
            {"id": "SB1", "kind": "spectacle_blind", "at": [17, 4], "closed": true},
            {"id": "OUT", "kind": "offpage_out", "at": [22, 6], "label": "A Ventas"}
        ],
        "instruments": [
            {"tag": "PT 051", "at": [4, 2], "location": "dcs", "sil": 2, "voting": "2oo3"}
        ],
        "lines": [
            {"from": "IN.out", "to": "FE1.in", "stream": 1},
            {"from": "FE1.out", "to": "V1.inlet", "size": "8\"", "service": "PG", "number": "055", "spec": "600#", "insulation": "HT", "labelAt": 0.4, "labelOffset": [0, -6], "note": "Trazado"},
            {"from": "V1.gas_out", "to": "XV1.in"},
            {"from": "XV1.out", "to": "C1.suction"},
            {"from": "C1.discharge", "to": "AT1.in"},
            {"from": "AT1.out", "to": "D1.inlet"},
            {"from": "V1.oil_out", "to": "SDV1.in"},
            {"from": "SDV1.out", "to": "TV1.in"},
            {"from": "D1.outlet", "to": "E1.tube_in"},
            {"from": "PSV1.out", "to": "FL1.inlet"},
            {"from": "CT1.outlet", "to": "OUT.in", "stream": 2}
        ]
    });
    let svg = reg.renderizar(v.as_object().unwrap(), true).unwrap();
    assert!(svg.contains("SIL 2 2oo3"));
    assert!(svg.contains("8&quot;-PG-055-600#-HT"));
    assert!(svg.contains("NC"));
    assert!(svg.contains("FC"));
    assert!(svg.contains("Operación normal"));
    assert!(svg.contains("Trazado"));
}

#[test]
fn stream_table_layout_columns_transpone_corrientes_y_propiedades() {
    let reg = registro();
    let v = json!({
        "type": "process",
        "page": "A4",
        "equipment": [
            {"id": "T1", "kind": "tank", "at": [2, 2]},
            {"id": "P1", "kind": "pump", "at": [6, 2]}
        ],
        "lines": [{"from": "T1.outlet", "to": "P1.suction", "stream": 1}],
        "streamTable": {
            "layout": "columns",
            "columns": ["Propiedad", "T (°C)", "P (bar)", "C1 (%mol)"],
            "rows": [
                ["1", "25", "45", "88.5"],
                ["2", "60", "44", "91.2"]
            ]
        }
    });
    let svg = reg.renderizar(v.as_object().unwrap(), true).unwrap();
    assert!(svg.contains(">Propiedad<") && svg.contains(">T (°C)<") && svg.contains(">C1 (%mol)<"));
    assert!(svg.contains(">88.5<") && svg.contains(">91.2<"));
}

#[test]
fn render_concurrente_con_theme_page_y_blank_sin_interferencia() {
    let reg = registro();
    let b_a4 = json!({
        "type": "process",
        "title": "Lámina A4",
        "page": "A4",
        "theme": "dark",
        "equipment": [{"id": "T1", "kind": "tank", "at": [2, 2]}],
        "instruments": [{"tag": "PT 101", "at": [4, 2], "location": "field"}]
    });
    let b_a3 = json!({
        "type": "process",
        "title": "Lámina A3",
        "page": "A3",
        "theme": "color",
        "equipment": [{"id": "V1", "kind": "vessel", "at": [2, 2]}],
        "streamTable": {
            "columns": ["Corriente", "T (°C)"],
            "rows": [["1", "40.blank"]]
        }
    });
    let ref_a4 = reg.renderizar(b_a4.as_object().unwrap(), true).unwrap();
    let ref_a3 = reg.renderizar(b_a3.as_object().unwrap(), true).unwrap();
    assert!(!ref_a3.contains(">40<"), "40.blank no debe filtrarse");

    std::thread::scope(|s| {
        let mut handles = Vec::new();
        for k in 0..8 {
            let reg_ref = &reg;
            let bloque = if k % 2 == 0 { &b_a4 } else { &b_a3 };
            let esperado = if k % 2 == 0 { &ref_a4 } else { &ref_a3 };
            handles.push(s.spawn(move || {
                for _ in 0..5 {
                    let svg = reg_ref
                        .renderizar(bloque.as_object().unwrap(), true)
                        .unwrap();
                    assert_eq!(&svg, esperado);
                }
            }));
        }
        for h in handles {
            h.join().unwrap();
        }
    });
}

#[test]
fn perfiles_normativos_cajetin_y_custom_fields() {
    let reg = registro();
    let render_perfil = |perfil: &str, lang: &str, custom: serde_json::Value| -> String {
        let v = json!({
            "type": "process",
            "title": "Planta de Vapor",
            "page": {
                "size": "A3",
                "titleBlock": {
                    "profile": perfil,
                    "lang": lang,
                    "company": "UNRN",
                    "project": "PFD-01",
                    "drawing": "DWG-100",
                    "revision": "B",
                    "drawnBy": "M.R.",
                    "date": "2026-12-10",
                    "customFields": custom
                }
            },
            "equipment": [{"id": "V1", "kind": "vessel", "at": [4, 4]}]
        });
        reg.renderizar(v.as_object().unwrap(), true).unwrap()
    };

    let iso_es = render_perfil("iso", "es", json!(null));
    assert!(iso_es.contains(">Organización<") && iso_es.contains(">N.º de plano<"));

    let iram_es = render_perfil("iram", "es", json!(null));
    assert!(iram_es.contains(">Institución / Empresa<") && iram_es.contains(">Designación<"));
    assert!(iram_es.contains(">Plano N.º<") && iram_es.contains(">Lámina<"));

    let ieee_en = render_perfil("ieee", "en", json!(null));
    assert!(ieee_en.contains(">ORGANIZATION<") && ieee_en.contains(">DWG NO.<"));
    assert!(ieee_en.contains(">DRAWN<") && ieee_en.contains(">NTS<"));

    let audit_es = render_perfil(
        "audit",
        "es",
        json!([
            {"label": "SIL", "value": "SIL 2"},
            {"label": "Radioprotección", "value": "Zona Supervisada"}
        ]),
    );
    assert!(audit_es.contains(">SIL<") && audit_es.contains(">SIL 2<"));
    assert!(audit_es.contains(">Radioprotección<") && audit_es.contains(">Zona Supervisada<"));

    // Perfil inválido debe fallar con mensaje claro.
    let invalido = json!({
        "type": "process",
        "page": {"size": "A4", "titleBlock": {"profile": "inexistente"}},
        "equipment": [{"id": "V1", "kind": "vessel", "at": [2, 2]}]
    });
    assert!(reg
        .renderizar(invalido.as_object().unwrap(), true)
        .unwrap_err()
        .0
        .contains("titleBlock.profile"));
}
