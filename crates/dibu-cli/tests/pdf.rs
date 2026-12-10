//! Suite de tests de integración para exportación PDF vectorial (`dibu render --format pdf`).

#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn tmp_dir(nombre: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("dibu_pdf_test_{nombre}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn extraer_media_box(pdf: &[u8]) -> (f64, f64) {
    let txt = String::from_utf8_lossy(pdf);
    let idx = txt.find("/MediaBox [").expect("falta /MediaBox");
    let resto = &txt[idx + "/MediaBox [".len()..];
    let fin = resto.find(']').expect("falta ] en /MediaBox");
    let nums: Vec<f64> = resto[..fin]
        .split_whitespace()
        .map(|s| s.parse::<f64>().unwrap())
        .collect();
    assert_eq!(nums.len(), 4);
    (nums[2] - nums[0], nums[3] - nums[1])
}

#[test]
fn pdf_respeta_dimensiones_fisicas_a4_y_a3() {
    let dir = tmp_dir("a4_a3");
    let yaml = dir.join("hojas.yaml");
    fs::write(
        &yaml,
        r#"
- id: hoja_a4
  type: process
  page: A4
  equipment:
    - { id: V-101, kind: vessel, at: [2, 2] }
- id: hoja_a3
  type: process
  page: A3
  equipment:
    - { id: P-101, kind: pump, at: [2, 2] }
"#,
    )
    .unwrap();
    let out = dir.join("out");
    let res = Command::new(env!("CARGO_BIN_EXE_dibu"))
        .args([
            "render",
            yaml.to_str().unwrap(),
            "-o",
            out.to_str().unwrap(),
            "--format",
            "pdf",
        ])
        .output()
        .unwrap();
    assert!(
        res.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&res.stderr)
    );

    let a4 = fs::read(out.join("hoja_a4.pdf")).unwrap();
    assert!(a4.starts_with(b"%PDF-1.7"));
    let (w4, h4) = extraer_media_box(&a4);
    // A4 apaisado = 297 x 210 mm -> 841.89 x 595.28 pt
    assert!((w4 - 297.0 * 72.0 / 25.4).abs() < 1.5, "w4={w4}");
    assert!((h4 - 210.0 * 72.0 / 25.4).abs() < 1.5, "h4={h4}");

    let a3 = fs::read(out.join("hoja_a3.pdf")).unwrap();
    let (w3, h3) = extraer_media_box(&a3);
    assert!((w3 - 420.0 * 72.0 / 25.4).abs() < 1.5, "w3={w3}");
    assert!((h3 - 297.0 * 72.0 / 25.4).abs() < 1.5, "h3={h3}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn pdf_renderiza_fixture_composicion_fase5() {
    let dir = tmp_dir("fase5");
    let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let fixture = raiz.join("fixtures/composicion_fase5.yaml");
    let res = Command::new(env!("CARGO_BIN_EXE_dibu"))
        .args([
            "render",
            fixture.to_str().unwrap(),
            "-o",
            dir.to_str().unwrap(),
            "--format",
            "pdf",
        ])
        .output()
        .unwrap();
    assert!(
        res.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&res.stderr)
    );

    let pdfs: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|e| e.path().extension().is_some_and(|x| x == "pdf"))
        .collect();
    assert!(
        pdfs.len() >= 10,
        "esperaba >= 10 PDFs, generó {}",
        pdfs.len()
    );
    for entry in pdfs {
        let bytes = fs::read(entry.path()).unwrap();
        assert!(
            bytes.starts_with(b"%PDF-1.7"),
            "{:?} no es PDF-1.7",
            entry.path()
        );
        assert!(bytes.len() > 500, "{:?} demasiado chico", entry.path());
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn pdf_renderiza_con_theme_dark() {
    let dir = tmp_dir("dark");
    let yaml = dir.join("dark.yaml");
    fs::write(
        &yaml,
        "id: dark_arr\ntype: array\ntitle: Dark\nvalues: [1, 2, 3]\n",
    )
    .unwrap();
    let out = dir.join("out");
    let res = Command::new(env!("CARGO_BIN_EXE_dibu"))
        .args([
            "render",
            yaml.to_str().unwrap(),
            "-o",
            out.to_str().unwrap(),
            "--theme",
            "dark",
            "--format",
            "pdf",
        ])
        .output()
        .unwrap();
    assert!(
        res.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&res.stderr)
    );
    let bytes = fs::read(out.join("dark_arr.pdf")).unwrap();
    assert!(bytes.starts_with(b"%PDF-1.7"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn pdf_renderiza_laminas_con_cajetin_y_perfiles() {
    let dir = tmp_dir("laminas");
    let yaml = dir.join("cajetin.yaml");
    fs::write(
        &yaml,
        r#"
id: lam_iram
type: process
title: Planta Piloto
page:
  size: A4
  titleBlock:
    profile: iram
    lang: es
    drawing: PFD-001
    revision: "A"
    customFields:
      - { label: "Norma", value: "IRAM 4508" }
equipment:
  - { id: T-101, kind: tank, at: [2, 2], level: 0.7 }
  - { id: P-101, kind: pump, at: [6, 2] }
lines:
  - { from: T-101.outlet, to: P-101.suction }
"#,
    )
    .unwrap();
    let out = dir.join("out");
    let res = Command::new(env!("CARGO_BIN_EXE_dibu"))
        .args([
            "render",
            yaml.to_str().unwrap(),
            "-o",
            out.to_str().unwrap(),
            "--format",
            "pdf",
        ])
        .output()
        .unwrap();
    assert!(
        res.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&res.stderr)
    );
    let bytes = fs::read(out.join("lam_iram.pdf")).unwrap();
    assert!(bytes.starts_with(b"%PDF-1.7"));
    assert!(bytes.len() > 2000);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn pdf_renderiza_graficos_con_clip_y_opacidad() {
    let dir = tmp_dir("bode");
    let yaml = dir.join("bode.yaml");
    fs::write(
        &yaml,
        r#"
id: bode_pdf
type: bode
title: Filtro RC
systems:
  - { num: [1], den: [1, 1] }
"#,
    )
    .unwrap();
    let out = dir.join("out");
    let res = Command::new(env!("CARGO_BIN_EXE_dibu"))
        .args([
            "render",
            yaml.to_str().unwrap(),
            "-o",
            out.to_str().unwrap(),
            "--format",
            "pdf",
        ])
        .output()
        .unwrap();
    assert!(
        res.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&res.stderr)
    );
    let bytes = fs::read(out.join("bode_pdf.pdf")).unwrap();
    assert!(bytes.starts_with(b"%PDF-1.7"));
    let _ = fs::remove_dir_all(&dir);
}
