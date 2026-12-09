//! Tests de integración para `dibu schema` (JSON Schema Draft 2020-12) y `dibu render --strict`.

use std::fs;
use std::process::Command;

use serde_json::Value;

fn bin_dibu() -> &'static str {
    env!("CARGO_BIN_EXE_dibu")
}

#[test]
fn schema_union_y_por_tipo_cumplen_draft_2020_12() {
    let out = Command::new(bin_dibu())
        .args(["schema"])
        .output()
        .expect("ejecutar dibu schema");
    assert!(
        out.status.success(),
        "dibu schema falló: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let union: Value = serde_json::from_slice(&out.stdout).expect("JSON válido");
    assert_eq!(
        union["$schema"],
        "https://json-schema.org/draft/2020-12/schema"
    );
    let defs = union["$defs"].as_object().expect("$defs objeto");
    // 80 tipos registrados + la definición auxiliar `Bloque`.
    assert!(
        defs.len() >= 81,
        "se esperaban al menos 80 tipos en $defs, hubo {}",
        defs.len() - 1
    );

    let list_out = Command::new(bin_dibu())
        .args(["list-types"])
        .output()
        .expect("list-types");
    assert!(list_out.status.success());
    let tipos: Vec<String> = String::from_utf8(list_out.stdout)
        .unwrap()
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect();
    assert!(tipos.len() >= 80);

    for t in &tipos {
        assert!(
            defs.contains_key(t),
            "el tipo registrado '{t}' no tiene definición en $defs"
        );
        let sub = &defs[t];
        assert_eq!(sub["type"], "object");
        assert_eq!(sub["properties"]["type"]["const"], t.as_str());
        assert_eq!(sub["additionalProperties"], false);
    }

    // Exportación por tipo individual (`--type`).
    let single = Command::new(bin_dibu())
        .args(["schema", "--type", "array"])
        .output()
        .expect("dibu schema --type array");
    assert!(single.status.success());
    let s: Value = serde_json::from_slice(&single.stdout).unwrap();
    assert_eq!(s["$schema"], "https://json-schema.org/draft/2020-12/schema");
    assert_eq!(s["properties"]["type"]["const"], "array");
    assert!(s["properties"]["values"].is_object());
}

#[test]
fn render_strict_falla_con_ubicacion_ante_campo_desconocido() {
    let dir = std::env::temp_dir().join(format!("dibu_strict_test_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let yaml_malo = dir.join("malo.yaml");
    fs::write(&yaml_malo, "type: array\nvalus: [1, 2]\nvalues: [1, 2]\n").unwrap();

    let out = Command::new(bin_dibu())
        .args([
            "render",
            yaml_malo.to_str().unwrap(),
            "-o",
            dir.join("out").to_str().unwrap(),
            "--strict",
        ])
        .output()
        .expect("dibu render --strict");
    assert!(
        !out.status.success(),
        "--strict debe fallar ante campo desconocido"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains(":2:1:") && stderr.contains("valus"),
        "esperaba ubicación :2:1: y mención a 'valus', obtuve:\n{stderr}"
    );

    let yaml_bueno = dir.join("bueno.yaml");
    fs::write(&yaml_bueno, "type: array\nvalues: [1, 2, 3]\n").unwrap();
    let ok = Command::new(bin_dibu())
        .args([
            "render",
            yaml_bueno.to_str().unwrap(),
            "-o",
            dir.join("out2").to_str().unwrap(),
            "--strict",
        ])
        .output()
        .expect("dibu render --strict bueno");
    assert!(
        ok.status.success(),
        "--strict falló en bloque válido: {}",
        String::from_utf8_lossy(&ok.stderr)
    );
    let _ = fs::remove_dir_all(&dir);
}
