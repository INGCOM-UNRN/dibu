//! `dibu layout`: escribe las posiciones de la disposición automática en el archivo, y la
//! lámina con las posiciones escritas se dibuja igual que sin ellas.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "sheet")]

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const LAMINA: &str = include_str!("../../../fixtures/laminas/auto_control_nivel.yaml");

struct TempDir(PathBuf);

impl TempDir {
    fn new(nombre: &str) -> Self {
        let p = std::env::temp_dir().join(format!("dibu_layout_{nombre}_{}", std::process::id()));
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

/// El SVG sin el sufijo de los ids (sale de un hash del bloque, que cambia al escribir `at`).
fn sin_sufijo(svg: &str) -> String {
    let re = regex::Regex::new(r"-[0-9a-f]{8}\b").unwrap();
    re.replace_all(svg, "-X").into_owned()
}

#[test]
fn write_escribe_las_posiciones_y_el_dibujo_no_cambia() {
    let t = TempDir::new("write");
    let d = &t.0;
    fs::write(d.join("lamina.yaml"), LAMINA).unwrap();
    let antes = dibu(d, &["render", "lamina.yaml", "-o", "antes"]);
    assert!(antes.status.success());

    // Sin --write no toca el archivo; --check avisa.
    let r = dibu(d, &["layout", "lamina.yaml"]);
    assert!(r.status.success());
    assert!(String::from_utf8_lossy(&r.stderr).contains("T-101 at: ["));
    assert_eq!(fs::read_to_string(d.join("lamina.yaml")).unwrap(), LAMINA);
    assert_eq!(
        dibu(d, &["layout", "--check", "lamina.yaml"]).status.code(),
        Some(1)
    );

    let r = dibu(d, &["layout", "--write", "lamina.yaml"]);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let escrito = fs::read_to_string(d.join("lamina.yaml")).unwrap();
    assert_eq!(escrito.matches(" at: [").count(), 13);
    // Lo demás queda igual: mismos renglones, salvo el `at` agregado (y el `route: auto` de
    // las líneas que se ruteaban como automáticas).
    let quitar_at = regex::Regex::new(r", at: \[[^\]]*\]|, route: auto").unwrap();
    assert_eq!(quitar_at.replace_all(&escrito, ""), LAMINA);
    assert_eq!(
        dibu(d, &["layout", "--check", "lamina.yaml"]).status.code(),
        Some(0)
    );

    let despues = dibu(d, &["render", "lamina.yaml", "-o", "despues"]);
    assert!(despues.status.success());
    let svg = |dir: &str| fs::read_to_string(d.join(dir).join("lamina_1.svg")).unwrap();
    assert_eq!(sin_sufijo(&svg("antes")), sin_sufijo(&svg("despues")));
}

#[test]
fn stdin_escribe_el_resultado_en_stdout() {
    let mut hijo = Command::new(env!("CARGO_BIN_EXE_dibu"))
        .args(["layout", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    hijo.stdin
        .take()
        .unwrap()
        .write_all(b"type: process\nequipment:\n  - {id: T-1, kind: tank}\n")
        .unwrap();
    let r = hijo.wait_with_output().unwrap();
    assert!(r.status.success());
    let salida = String::from_utf8(r.stdout).unwrap();
    assert!(
        salida.starts_with("type: process\nequipment:\n  - {id: T-1, kind: tank, at: ["),
        "{salida}"
    );
}

#[test]
fn recorre_carpetas_y_markdown() {
    let t = TempDir::new("carpetas");
    let d = &t.0;
    fs::create_dir_all(d.join("apunte")).unwrap();
    fs::write(
        d.join("apunte/clase.md"),
        "# Clase\n\n```dibu\ntype: process\nequipment:\n  - {id: T-1, kind: tank}\n```\n",
    )
    .unwrap();
    fs::write(d.join("apunte/otro.txt"), "type: process\n").unwrap();
    let r = dibu(d, &["layout", "--write", "apunte"]);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let md = fs::read_to_string(d.join("apunte/clase.md")).unwrap();
    assert!(md.contains("  - {id: T-1, kind: tank, at: ["), "{md}");
    assert_eq!(
        fs::read_to_string(d.join("apunte/otro.txt")).unwrap(),
        "type: process\n"
    );
}

#[test]
fn un_error_de_yaml_termina_con_codigo_2() {
    let t = TempDir::new("error");
    fs::write(t.0.join("mal.yaml"), "type: process\nequipment: [\n").unwrap();
    assert_eq!(dibu(&t.0, &["layout", "mal.yaml"]).status.code(), Some(2));
}

/// Los números del SVG (sin el sufijo de los ids), para comparar con tolerancia.
fn numeros(svg: &str) -> Vec<f64> {
    let re = regex::Regex::new(r"-?\d+(\.\d+)?").unwrap();
    re.find_iter(&sin_sufijo(svg))
        .map(|m| m.as_str().parse().unwrap())
        .collect()
}

#[cfg(feature = "chem")]
#[test]
fn molecule_escribe_from_y_angle_y_se_dibuja_igual() {
    const MOLECULA: &str = "\
type: molecule
skeletal: true
rings:
  - {size: 6, ids: [a1, a2, a3, a4, a5, a6], kekule: true}
  - {size: 6, ids: [a1, a6, b1, b2, b3, b4]}
atoms:
  - {id: c1}
  - {id: c2}
  - {id: o1, el: O}
  - {id: o2, el: OH, from: c2}
bonds:
  - [a3, c1]
  - [c1, c2]
  - [c2, o1, 2]
";
    let t = TempDir::new("molecula");
    let d = &t.0;
    fs::write(d.join("m.yaml"), MOLECULA).unwrap();
    assert!(dibu(d, &["render", "m.yaml", "-o", "antes"])
        .status
        .success());
    let r = dibu(d, &["layout", "--write", "m.yaml"]);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let escrito = fs::read_to_string(d.join("m.yaml")).unwrap();
    assert!(escrito.contains("{size: 6, center: ["), "{escrito}");
    assert!(escrito.contains("{id: c1, from: a3, angle: "), "{escrito}");
    assert!(escrito.contains("{id: c2, from: c1, angle: "), "{escrito}");
    assert!(
        escrito.contains("{id: o2, el: OH, from: c2, angle: "),
        "{escrito}"
    );
    assert_eq!(
        dibu(d, &["layout", "--check", "m.yaml"]).status.code(),
        Some(0)
    );
    assert!(dibu(d, &["render", "m.yaml", "-o", "despues"])
        .status
        .success());
    // Igual salvo el redondeo de lo escrito (milésimas de largo de enlace, centésimas de
    // grado): a lo sumo un píxel, y el orden en que se dibujan los enlaces.
    let svg = |dir: &str| fs::read_to_string(d.join(dir).join("m_1.svg")).unwrap();
    let (mut a, mut b) = (numeros(&svg("antes")), numeros(&svg("despues")));
    a.sort_by(f64::total_cmp);
    b.sort_by(f64::total_cmp);
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        assert!((x - y).abs() <= 1.0, "{x} y {y}");
    }
}
