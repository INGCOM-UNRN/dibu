//! Validación de la disposición automática con los fixtures de `fixtures/disposicion`: para
//! `process`, `instrumentation` y `molecule`, un archivo sin posiciones (`*_completo.yaml`) y
//! otro con posiciones parciales (`*_parcial.yaml`).
//!
//! En cada bloque: las piezas (o los átomos) no se superponen, las posiciones dadas se
//! respetan y lo automático cae donde corresponde (en `molecule`, los enlaces miden 1). En
//! cada archivo: se dibuja, `dibu layout --write` escribe las posiciones, una segunda pasada
//! no tiene nada que escribir y el dibujo con las posiciones escritas es el mismo (salvo el
//! redondeo).
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "sheet", feature = "control", feature = "chem"))]

use dibu_core::disposicion::Posicion;
use dibu_core::{leer_bloques, Bloque};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const FIXTURES: &[(&str, &str)] = &[
    (
        "process_completo",
        include_str!("../../../fixtures/disposicion/process_completo.yaml"),
    ),
    (
        "process_parcial",
        include_str!("../../../fixtures/disposicion/process_parcial.yaml"),
    ),
    (
        "instrumentation_completo",
        include_str!("../../../fixtures/disposicion/instrumentation_completo.yaml"),
    ),
    (
        "instrumentation_parcial",
        include_str!("../../../fixtures/disposicion/instrumentation_parcial.yaml"),
    ),
    (
        "molecule_completo",
        include_str!("../../../fixtures/disposicion/molecule_completo.yaml"),
    ),
    (
        "molecule_parcial",
        include_str!("../../../fixtures/disposicion/molecule_parcial.yaml"),
    ),
];

fn id_de(b: &Bloque) -> String {
    b.get("id")
        .and_then(Value::as_str)
        .unwrap_or("?")
        .to_string()
}

fn par(v: &Value) -> Option<(f64, f64)> {
    let a = v.as_array()?;
    Some((a.first()?.as_f64()?, a.get(1)?.as_f64()?))
}

/// Los pares de piezas cuyas cajas se pisan.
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
            if a.tam == (0.0, 0.0) || b.tam == (0.0, 0.0) || !(a.automatica || b.automatica) {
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

/// `process` e `instrumentation`: sin superposiciones y con las posiciones dadas en su lugar.
fn validar_piezas(nombre: &str, b: &Bloque, ps: &[Posicion], completo: bool) {
    let id = id_de(b);
    assert!(!ps.is_empty(), "{nombre}/{id}: sin piezas");
    let sup = superpuestas(ps);
    assert!(sup.is_empty(), "{nombre}/{id}: se superponen {sup:?}");
    for p in ps {
        let dado = b[p.lista][p.indice].get("at").and_then(par);
        match dado {
            Some(at) => {
                assert!(!completo, "{nombre}/{id}: {} tiene at", p.id);
                assert!(!p.automatica, "{nombre}/{id}: {}", p.id);
                assert!(
                    (p.at.0 - at.0).abs() < 1e-9 && (p.at.1 - at.1).abs() < 1e-9,
                    "{nombre}/{id}: {} se movió de {at:?} a {:?}",
                    p.id,
                    p.at
                );
            }
            None => assert!(p.automatica, "{nombre}/{id}: {}", p.id),
        }
    }
    if !completo {
        // Lo dado puede ser una pieza con `at` o un extremo `[x, y]` de una línea.
        let anclas = b
            .get("lines")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .any(|l| {
                ["from", "to"]
                    .iter()
                    .any(|k| l.get(*k).is_some_and(Value::is_array))
            });
        assert!(
            ps.iter().any(|p| p.automatica) && (anclas || ps.iter().any(|p| !p.automatica)),
            "{nombre}/{id}: un parcial tiene que tener algo dado y algo automático"
        );
    }
}

/// `molecule`: los átomos no se pisan, los `at` se respetan y los enlaces con un extremo
/// automático miden 1 (o el `length` del `from`).
fn validar_molecula(nombre: &str, b: &Bloque, completo: bool) {
    use dibu_chem::general::structural::ubicar;
    let id = id_de(b);
    let (atomos, enlaces) = ubicar(b).unwrap_or_else(|e| panic!("{nombre}/{id}: {e}"));
    for (i, a) in atomos.iter().enumerate() {
        for z in &atomos[i + 1..] {
            let d = (a.at.0 - z.at.0).hypot(a.at.1 - z.at.1);
            assert!(
                d > 0.5,
                "{nombre}/{id}: {} y {} se pisan ({d:.3})",
                a.id,
                z.id
            );
        }
    }
    let dados: Vec<(&str, (f64, f64))> = b
        .get("atoms")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|a| Some((a.get("id")?.as_str()?, par(a.get("at")?)?)))
        .collect();
    assert!(
        !completo || dados.is_empty(),
        "{nombre}/{id}: un completo no tiene at"
    );
    for (aid, at) in dados {
        let a = atomos.iter().find(|a| a.id == aid).unwrap();
        assert!(
            (a.at.0 - at.0).abs() < 1e-9 && (a.at.1 - at.1).abs() < 1e-9,
            "{nombre}/{id}: {aid} se movió"
        );
    }
    let largo_de = |aid: &str| {
        b.get("atoms")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .find(|a| a.get("id").and_then(Value::as_str) == Some(aid))
            .and_then(|a| a.get("length"))
            .and_then(Value::as_f64)
    };
    for &(x, y) in &enlaces {
        let (a, z) = (&atomos[x], &atomos[y]);
        if !(a.automatico || z.automatico) {
            continue;
        }
        let d = (a.at.0 - z.at.0).hypot(a.at.1 - z.at.1);
        let esperado = largo_de(&z.id).or_else(|| largo_de(&a.id)).unwrap_or(1.0);
        assert!(
            (d - esperado).abs() < 1e-6,
            "{nombre}/{id}: el enlace {}-{} mide {d:.3}",
            a.id,
            z.id
        );
    }
    assert!(
        completo || atomos.iter().any(|a| a.automatico),
        "{nombre}/{id}: un parcial tiene que tener algo automático"
    );
}

#[test]
fn los_fixtures_cumplen_las_reglas_de_la_disposicion() {
    for (nombre, yaml) in FIXTURES {
        let completo = nombre.ends_with("_completo");
        let bloques = leer_bloques(yaml).unwrap_or_else(|e| panic!("{nombre}: {e}"));
        assert!(bloques.len() >= 2, "{nombre}");
        for b in &bloques {
            let id = id_de(b);
            match b.get("type").and_then(Value::as_str) {
                Some("process") => {
                    let ps = dibu_sheet::proceso::disponer(b, true)
                        .unwrap_or_else(|e| panic!("{nombre}/{id}: {e}"));
                    // Con `todas` todo es automático: se valida con lo que se respeta.
                    let ps_dadas = dibu_sheet::proceso::disponer(b, false).unwrap();
                    assert_eq!(ps.len(), ps_dadas.len());
                    validar_piezas(nombre, b, &ps_dadas, completo);
                    assert!(superpuestas(&ps).is_empty(), "{nombre}/{id} con --reset");
                }
                Some("instrumentation") => {
                    let ps = dibu_control::industrial::disponer(b, false)
                        .unwrap_or_else(|e| panic!("{nombre}/{id}: {e}"));
                    validar_piezas(nombre, b, &ps, completo);
                    for p in ps.iter().filter(|p| p.automatica) {
                        assert!(
                            p.at.0 - p.tam.0 / 2.0 >= 0.29 && p.at.1 - p.tam.1 / 2.0 >= 0.29,
                            "{nombre}/{id}: {} fuera de la hoja: {p:?}",
                            p.id
                        );
                    }
                }
                Some("molecule") => validar_molecula(nombre, b, completo),
                otro => panic!("{nombre}/{id}: tipo inesperado {otro:?}"),
            }
        }
    }
}

// --------------------------------------------------------------------------- con la CLI

struct TempDir(PathBuf);

impl TempDir {
    fn new(nombre: &str) -> Self {
        let p =
            std::env::temp_dir().join(format!("dibu_disposicion_{nombre}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        Self(p)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn dibu(cwd: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_dibu"))
        .current_dir(cwd)
        .args(args)
        .output()
        .unwrap()
}

/// Los números del SVG sin el sufijo de los ids (un hash del bloque), ordenados.
fn numeros(svg: &str) -> Vec<f64> {
    let sin_sufijo = regex::Regex::new(r"-[0-9a-f]{8}\b")
        .unwrap()
        .replace_all(svg, "-X")
        .into_owned();
    let mut v: Vec<f64> = regex::Regex::new(r"-?\d+(\.\d+)?")
        .unwrap()
        .find_iter(&sin_sufijo)
        .map(|m| m.as_str().parse().unwrap())
        .collect();
    v.sort_by(f64::total_cmp);
    v
}

#[test]
fn escribir_las_posiciones_no_cambia_el_dibujo() {
    for (nombre, yaml) in FIXTURES {
        let t = TempDir::new(nombre);
        let d = &t.0;
        fs::write(d.join("f.yaml"), yaml).unwrap();
        let r = dibu(d, &["render", "f.yaml", "-o", "antes"]);
        assert!(
            r.status.success(),
            "{nombre}: {}",
            String::from_utf8_lossy(&r.stderr)
        );
        assert_eq!(
            dibu(d, &["layout", "--check", "f.yaml"]).status.code(),
            Some(1),
            "{nombre}: tiene posiciones por escribir"
        );
        let r = dibu(d, &["layout", "--write", "f.yaml"]);
        assert!(
            r.status.success(),
            "{nombre}: {}",
            String::from_utf8_lossy(&r.stderr)
        );
        assert_eq!(
            dibu(d, &["layout", "--check", "f.yaml"]).status.code(),
            Some(0),
            "{nombre}: una segunda pasada no escribe nada"
        );
        let r = dibu(d, &["render", "f.yaml", "-o", "despues"]);
        assert!(
            r.status.success(),
            "{nombre}: {}",
            String::from_utf8_lossy(&r.stderr)
        );
        for b in leer_bloques(yaml).unwrap() {
            let svg = format!("{}.svg", id_de(&b));
            let leer = |dir: &str| fs::read_to_string(d.join(dir).join(&svg)).unwrap();
            let (a, z) = (numeros(&leer("antes")), numeros(&leer("despues")));
            assert_eq!(a.len(), z.len(), "{nombre}/{svg}: cambió el dibujo");
            for (x, y) in a.iter().zip(&z) {
                assert!((x - y).abs() <= 1.0, "{nombre}/{svg}: {x} y {y}");
            }
        }
    }
}
