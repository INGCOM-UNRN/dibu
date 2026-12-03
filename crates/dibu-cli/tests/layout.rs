//! `dibu layout`: escribe las posiciones de la disposición automática en el archivo, y la
//! lámina con las posiciones escritas se dibuja igual que sin ellas.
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
    // Lo demás queda igual: mismos renglones, salvo el `at` agregado.
    let quitar_at = regex::Regex::new(r", at: \[[^\]]*\]").unwrap();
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
