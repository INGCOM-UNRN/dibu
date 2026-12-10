//! Tests de integración de subcomandos CLI: `render` (fallo parcial), `batch`, `schema --out-dir`
//! y `validate --json`.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn tmp_dir(nombre: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("dibu_cli_cmd_{nombre}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn render_devuelve_exit_distinto_de_cero_ante_fallo_parcial() {
    let dir = tmp_dir("render_parcial");
    let yaml = dir.join("mixto.yaml");
    // Bloque 1 válido, bloque 2 inválido (falta 'values' en array o karnaugh con 1 var).
    fs::write(
        &yaml,
        r#"
- id: ok_arr
  type: array
  values: [1, 2, 3]
- id: mal_kmap
  type: karnaugh
  vars: [A]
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
        ])
        .output()
        .unwrap();
    assert!(
        !res.status.success(),
        "render debía fallar (exit != 0) cuando un bloque del lote falla"
    );
    assert!(
        out.join("ok_arr.svg").exists(),
        "el bloque válido debía escribirse"
    );
    assert!(!out.join("mal_kmap.svg").exists());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn batch_procesa_streaming_json_con_errores_parciales_y_strict() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_dibu"))
        .args(["batch", "--strict"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let stdin = child.stdin.as_mut().unwrap();
        writeln!(
            stdin,
            r#"{{"id":"b1","block":{{"type":"array","values":[1,2,3]}}}}"#
        )
        .unwrap();
        writeln!(
            stdin,
            r#"{{"id":"b2","block":{{"type":"array","campoInvalido":1,"values":[1]}}}}"#
        )
        .unwrap();
        writeln!(stdin, "esto no es json").unwrap();
    }
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8(out.stdout).unwrap();
    let lineas: Vec<serde_json::Value> = stdout
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lineas.len(), 3);
    assert_eq!(lineas[0]["id"], "b1");
    assert!(lineas[0]["svg"].as_str().unwrap().starts_with("<svg"));
    assert_eq!(lineas[1]["id"], "b2");
    assert!(lineas[1]["error"].is_string());
    assert!(!lineas[1]["warnings"].as_array().unwrap().is_empty());
    assert!(lineas[2]["error"]
        .as_str()
        .unwrap()
        .contains("JSON inválido"));
}

#[test]
fn schema_out_dir_genera_union_y_esquemas_con_namespace_enum() {
    let dir = tmp_dir("schema_out");
    let res = Command::new(env!("CARGO_BIN_EXE_dibu"))
        .args(["schema", "--out-dir", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        res.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&res.stderr)
    );
    let union_path = dir.join("dibu.schema.json");
    assert!(union_path.exists());
    let arr_schema: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(dir.join("array.schema.json")).unwrap()).unwrap();
    assert_eq!(
        arr_schema["properties"]["type"]["enum"],
        serde_json::json!(["array", "cs/array"])
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn validate_json_detecta_puerto_invalido_en_process_desde_stdin() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_dibu"))
        .args(["validate", "--json", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let stdin = child.stdin.as_mut().unwrap();
        write!(
            stdin,
            r#"type: process
equipment:
  - {{ id: P-101, kind: pump, trays: 4 }}
  - {{ id: V-101, kind: vessel }}
lines:
  - {{ from: P-101.puerto_falso, to: V-101.inlet }}
"#
        )
        .unwrap();
    }
    let out = child.wait_with_output().unwrap();
    assert!(!out.status.success());
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let ws = v["blocks"][0]["warnings"].as_array().unwrap();
    assert!(ws
        .iter()
        .any(|w| w["message"].as_str().unwrap().contains("trays")));
    assert!(ws
        .iter()
        .any(|w| w["message"].as_str().unwrap().contains("puerto_falso")));
}
