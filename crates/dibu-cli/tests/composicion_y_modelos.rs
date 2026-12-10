//! Tests de integración de Fase 5:
//! - 5.1: `defaults`, `defs`, `$ref`, `extends`, `imports`, `type: defs` e invalidación de hash en `sync-md`
//! - 5.2: proyectores `plant_model` (5 tipos distintos) y `dibu expand` con paridad SVG byte a byte
//! - 5.3: validación cruzada de integridad referencial (`--strict`, `--check-coverage`)

#![allow(clippy::unwrap_used)]

use std::fs;
use std::process::Command;

fn bin_dibu() -> &'static str {
    env!("CARGO_BIN_EXE_dibu")
}

#[test]
fn composicion_defaults_defs_ref_extends_e_imports() {
    let dir = std::env::temp_dir().join(format!("dibu_f5_comp_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    fs::write(
        dir.join("base.yaml"),
        "defs:\n  serie_claves: [10, 20, 30, 40]\n",
    )
    .unwrap();
    let doc = dir.join("examen.yaml");
    fs::write(
        &doc,
        r##"
imports: ["base.yaml"]
defaults:
  theme: ink
blocks:
  - id: ej_clave
    type: array
    title: Ejercicio 1
    values:
      $ref: "#/defs/serie_claves"
  - id: ej_alumno
    extends: ej_clave
    title: Ejercicio 1 (para completar)
    blankAddrs: true
"##,
    )
    .unwrap();

    let out_dir = dir.join("out");
    let out = Command::new(bin_dibu())
        .args([
            "render",
            doc.to_str().unwrap(),
            "-o",
            out_dir.to_str().unwrap(),
            "--strict",
        ])
        .output()
        .expect("dibu render examen");
    assert!(
        out.status.success(),
        "render falló:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let svg_clave = fs::read_to_string(out_dir.join("ej_clave.svg")).unwrap();
    let svg_alumno = fs::read_to_string(out_dir.join("ej_alumno.svg")).unwrap();
    assert!(svg_clave.starts_with("<svg") && svg_clave.contains("Ejercicio 1"));
    assert!(svg_alumno.starts_with("<svg") && svg_alumno.contains("para completar"));
    assert_ne!(svg_clave, svg_alumno);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn sync_md_invalida_hash_cuando_cambia_defs() {
    let dir = std::env::temp_dir().join(format!("dibu_f5_sync_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let md = dir.join("apunte.md");
    let contenido_v1 = r##"# Apunte

```dibu
type: defs
datos: [1, 2, 3]
```

```dibu
type: array
values:
  $ref: "#/defs/datos"
```
"##;
    fs::write(&md, contenido_v1).unwrap();

    let ok = Command::new(bin_dibu())
        .args(["sync-md", dir.to_str().unwrap()])
        .output()
        .expect("sync-md inicial");
    let diag_dir = dir.join("diagramas");
    assert!(
        diag_dir.is_dir(),
        "sync-md no creó diagramas/:\n{}",
        String::from_utf8_lossy(&ok.stderr)
    );
    // Una segunda corrida inmediata sin cambios debe salir con 0.
    assert!(Command::new(bin_dibu())
        .args(["sync-md", "--verificar", dir.to_str().unwrap()])
        .status()
        .unwrap()
        .success());
    let svgs_v1: Vec<_> = fs::read_dir(&diag_dir)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    assert_eq!(svgs_v1.len(), 1);

    // Editar un valor en `type: defs` debe hacer fallar `--verificar` y cambiar el hash.
    fs::write(&md, contenido_v1.replace("[1, 2, 3]", "[1, 2, 99]")).unwrap();
    let ver = Command::new(bin_dibu())
        .args(["sync-md", "--verificar", dir.to_str().unwrap()])
        .output()
        .expect("sync-md --verificar");
    assert!(
        !ver.status.success(),
        "sync-md --verificar debió detectar cambio en defs"
    );

    let _ = Command::new(bin_dibu())
        .args(["sync-md", dir.to_str().unwrap()])
        .output()
        .expect("sync-md actualización");
    assert!(Command::new(bin_dibu())
        .args(["sync-md", "--verificar", dir.to_str().unwrap()])
        .status()
        .unwrap()
        .success());
    let svgs_v2: Vec<_> = fs::read_dir(&diag_dir)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    assert_eq!(svgs_v2.len(), 1);
    assert_ne!(svgs_v1[0], svgs_v2[0], "el hash SHA-1 debe haber cambiado");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn plant_model_proyecta_cinco_tipos_y_expand_tiene_paridad_byte_a_byte() {
    let dir = std::env::temp_dir().join(format!("dibu_f5_plant_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let yaml = dir.join("planta.yaml");
    fs::write(
        &yaml,
        r##"
defs:
  planta:
    title: Unidad de Compresión
    equipment:
      - { id: V-101, kind: vessel, name: Separador, at: [2, 3], area: sep }
      - { id: P-101, kind: pump, name: Bomba, at: [6, 3], area: sep }
    instruments:
      - { tag: PSHH-051, at: [2, 1.5], location: dcs, sil: 2, p: 0.002, area: sep }
      - { tag: PT-052, at: [6, 1.5], location: field, p: 0.005, area: sep }
    lines:
      - { from: V-101.outlet, to: P-101.suction }
    interlocks:
      - { cause: PSHH-051, description: Alta presión, sil: 2, effects: [{ id: P-101, action: S }] }
    loops:
      - id: L-051
        loop: "PSHH-051"
        title: Lazo PSHH-051
        devices:
          - { id: PSHH051, tag: PSHH-051, label: Presostato, zone: field, terminals: ["+", "-"] }
          - { id: DI01, tag: DI-01, label: Entrada SIS, zone: dcs, terminals: ["+", "-"] }
        terminals:
          - { id: JB1, label: JB-01, zone: junction_box, pins: ["1", "2"] }
        wires:
          - { from: PSHH051.+, to: JB1.1, label: "24 VDC", kind: shielded }
          - { from: JB1.1, to: DI01.+, kind: pair }
    buses:
      - { id: MCC-1, label: "MCC-1 400V", voltage: "400 V" }
    feeders:
      - { id: P-101, bus: MCC-1, label: "P-101 15 kW", breaker: "Q1" }
blocks:
  - id: v_process
    type: process
    fromModel: { source: "#/defs/planta", area: sep }
  - id: v_ce
    type: cause_effect
    fromModel: "#/defs/planta"
  - id: v_loop
    type: loop_diagram
    fromModel: { source: "#/defs/planta", loop: L-051 }
  - id: v_sl
    type: single_line
    fromModel: "#/defs/planta"
  - id: v_ft
    type: fault_tree
    fromModel: { source: "#/defs/planta", gate: or }
"##,
    )
    .unwrap();

    let out1 = dir.join("orig");
    let r1 = Command::new(bin_dibu())
        .args([
            "render",
            yaml.to_str().unwrap(),
            "-o",
            out1.to_str().unwrap(),
        ])
        .output()
        .expect("render original");
    assert!(
        r1.status.success(),
        "render plant_model falló:\n{}",
        String::from_utf8_lossy(&r1.stderr)
    );

    // `dibu expand` produce JSON plano autocontenido.
    let exp = Command::new(bin_dibu())
        .args(["expand", yaml.to_str().unwrap()])
        .output()
        .expect("dibu expand");
    assert!(
        exp.status.success(),
        "expand falló:\n{}",
        String::from_utf8_lossy(&exp.stderr)
    );
    let expanded_file = dir.join("expandido.json");
    fs::write(&expanded_file, &exp.stdout).unwrap();

    let out2 = dir.join("exp");
    let r2 = Command::new(bin_dibu())
        .args([
            "render",
            expanded_file.to_str().unwrap(),
            "-o",
            out2.to_str().unwrap(),
        ])
        .output()
        .expect("render expandido");
    assert!(r2.status.success());

    for id in ["v_process", "v_ce", "v_loop", "v_sl", "v_ft"] {
        let s1 = fs::read_to_string(out1.join(format!("{id}.svg"))).unwrap_or_else(|e| {
            panic!(
                "faltó {id}.svg ({e}); stderr r1:\n{}",
                String::from_utf8_lossy(&r1.stderr)
            )
        });
        let s2 = fs::read_to_string(out2.join(format!("{id}.svg"))).unwrap_or_else(|e| {
            panic!(
                "faltó expandido {id}.svg ({e}); stderr r2:\n{}",
                String::from_utf8_lossy(&r2.stderr)
            )
        });
        assert!(s1.starts_with("<svg"), "{id} no generó SVG");
        assert_eq!(s1, s2, "paridad byte a byte rota en {id}");
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn validacion_cruzada_detecta_conflicto_sil_y_cobertura() {
    let dir = std::env::temp_dir().join(format!("dibu_f5_int_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let yaml = dir.join("conflicto.yaml");
    fs::write(
        &yaml,
        r#"
defs:
  planta:
    instruments:
      - { tag: PSHH-051, sil: 2 }
      - { tag: TT-099, sil: 1 }
blocks:
  - id: ce1
    type: cause_effect
    causes:
      - { id: PSHH-051, tag: PSHH-051, sil: 1 }
    effects:
      - { id: SDV-1 }
    matrix: []
"#,
    )
    .unwrap();

    let out = Command::new(bin_dibu())
        .args([
            "render",
            yaml.to_str().unwrap(),
            "-o",
            dir.join("out").to_str().unwrap(),
            "--strict",
            "--check-coverage",
        ])
        .output()
        .expect("render --strict --check-coverage");
    assert!(
        !out.status.success(),
        "--strict debe fallar ante conflicto de SIL"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("PSHH-051.sil"),
        "esperaba conflicto en PSHH-051.sil, obtuve:\n{stderr}"
    );
    assert!(
        stderr.contains("TT-099"),
        "esperaba aviso de cobertura para TT-099, obtuve:\n{stderr}"
    );

    let _ = fs::remove_dir_all(&dir);
}
