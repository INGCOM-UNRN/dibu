#![allow(clippy::unwrap_used)]

use std::fs;
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_dibu")
}

#[test]
fn validate_report_y_ids_duplicados_entre_archivos() {
    let dir = std::env::temp_dir().join("dibu_test_f17_validate");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let a = dir.join("a.yaml");
    let b = dir.join("b.yaml");
    fs::write(
        &a,
        "- id: dup1\n  type: number_line\n  blank: true\n  theme: dark\n  intervals: ['[0, 2]']\n",
    )
    .unwrap();
    fs::write(
        &b,
        "- id: dup1\n  type: number_line\n  intervals: ['[1, 3]']\n",
    )
    .unwrap();

    let out = Command::new(bin())
        .args(["validate", "--report", "--json"])
        .arg(&a)
        .arg(&b)
        .output()
        .unwrap();
    assert!(!out.status.success(), "debe fallar por id duplicado");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(json["report"].as_array().unwrap().len(), 2);
    assert_eq!(json["report"][0]["blank"], 1);
    assert_eq!(json["report"][0]["theme"], 1);
    assert!(json["crossWarnings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|w| w["message"].as_str().unwrap().contains("dup1")));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn watch_once_usa_cache_incremental_por_hash_canonico() {
    let dir = std::env::temp_dir().join("dibu_test_f17_watch");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let src = dir.join("diag.yaml");
    let out_dir = dir.join("out");
    fs::write(
        &src,
        "- id: d1\n  type: number_line\n  intervals: ['[0, 2]']\n- id: d2\n  type: number_line\n  intervals: ['[1, 4]']\n",
    )
    .unwrap();

    // Primera pasada: 2 escritos, 0 desde caché
    let o1 = Command::new(bin())
        .args(["watch", "--once", "-o"])
        .arg(&out_dir)
        .arg(&src)
        .output()
        .unwrap();
    assert!(o1.status.success());
    let s1 = String::from_utf8_lossy(&o1.stdout);
    assert!(s1.contains("2 escritos, 0 desde caché"), "salida: {s1}");

    // Segunda pasada sin cambios: 0 escritos, 2 desde caché
    let o2 = Command::new(bin())
        .args(["watch", "--once", "-o"])
        .arg(&out_dir)
        .arg(&src)
        .output()
        .unwrap();
    assert!(o2.status.success());
    let s2 = String::from_utf8_lossy(&o2.stdout);
    assert!(s2.contains("0 escritos, 2 desde caché"), "salida: {s2}");

    // Modificar sólo d2: 1 escrito, 1 desde caché
    fs::write(
        &src,
        "- id: d1\n  type: number_line\n  intervals: ['[0, 2]']\n- id: d2\n  type: number_line\n  intervals: ['[1, 5]']\n",
    )
    .unwrap();
    let o3 = Command::new(bin())
        .args(["watch", "--once", "-o"])
        .arg(&out_dir)
        .arg(&src)
        .output()
        .unwrap();
    assert!(o3.status.success());
    let s3 = String::from_utf8_lossy(&o3.stdout);
    assert!(s3.contains("1 escritos, 1 desde caché"), "salida: {s3}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn sync_md_only_actualiza_selectivamente() {
    let dir = std::env::temp_dir().join("dibu_test_f17_sync_only");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let md = dir.join("apunte.md");
    fs::write(
        &md,
        "```dibu\nid: solo-uno\ntype: number_line\nintervals: ['[0, 2]']\n```\n\n```dibu\nid: el-otro\ntype: number_line\nintervals: ['[1, 3]']\n```\n",
    )
    .unwrap();

    let out = Command::new(bin())
        .args(["sync-md", "--only", "solo-uno"])
        .arg(&md)
        .output()
        .unwrap();
    // sync-md devuelve código 1 cuando escribe cambios nuevos
    assert!(!out.status.success());
    let diag_dir = dir.join("diagramas");
    let archivos: Vec<_> = fs::read_dir(&diag_dir).unwrap().collect();
    assert_eq!(archivos.len(), 1, "sólo debió generar el bloque filtrado");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn sync_md_respeta_directiva_align_en_valla_y_en_blocks() {
    let dir = std::env::temp_dir().join("dibu_test_align_multi");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let md = dir.join("apunte.md");
    fs::write(
        &md,
        "```dibu align=center\n- type: number_line\n  width: 240\n  intervals: ['[0, 1]']\n- type: number_line\n  width: 600\n  intervals: ['[0, 5]']\n```\n\n```dibu\nalign: right\nblocks:\n  - type: number_line\n    width: 240\n    intervals: ['[0, 1]']\n  - type: number_line\n    width: 600\n    intervals: ['[0, 5]']\n```\n",
    )
    .unwrap();

    let _ = Command::new(bin())
        .args(["sync-md"])
        .arg(&md)
        .output()
        .unwrap();
    let diag_dir = dir.join("diagramas");
    let mut svgs: Vec<String> = fs::read_dir(&diag_dir)
        .unwrap()
        .map(|e| fs::read_to_string(e.unwrap().path()).unwrap())
        .collect();
    assert_eq!(svgs.len(), 2);
    svgs.sort();
    // Uno debe tener el primer sub-SVG centrado (~180 px) y el otro a la derecha (~360 px), ninguno en x="0" para ambos
    let hay_centrado = svgs.iter().any(|s| s.contains(r#"<svg x="180" y="0""#));
    let hay_derecha = svgs.iter().any(|s| s.contains(r#"<svg x="360" y="0""#));
    assert!(hay_centrado, "esperaba un SVG con x=\"180\"");
    assert!(hay_derecha, "esperaba un SVG con x=\"360\"");

    let _ = fs::remove_dir_all(&dir);
}
