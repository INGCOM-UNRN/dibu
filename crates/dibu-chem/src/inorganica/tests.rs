use super::*;
use dibu_core::leer_bloques;
use serde_json::json;

fn reg_inorganica() -> Registro {
    let mut r = Registro::new();
    registrar(&mut r);
    r
}

fn bloque_de(val: Value) -> Bloque {
    val.as_object().cloned().unwrap()
}

fn texto_plano(svg: &str) -> String {
    let mut out = String::new();
    let mut dentro_tag = false;
    let mut en_text = false;
    let bytes = svg.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if svg[i..].starts_with("<text ") || svg[i..].starts_with("<text>") {
            en_text = true;
            dentro_tag = true;
        } else if svg[i..].starts_with("</text>") {
            en_text = false;
            i += "</text>".len();
            continue;
        } else if bytes[i] == b'<' {
            dentro_tag = true;
        } else if bytes[i] == b'>' {
            dentro_tag = false;
            i += 1;
            continue;
        } else if !dentro_tag && en_text {
            let ch = svg[i..].chars().next().unwrap();
            if !ch.is_whitespace() && ch != '\u{00A0}' {
                out.push(ch);
            }
            i += ch.len_utf8();
            continue;
        }
        i += 1;
    }
    out
}

fn attr_num(svg: &str, nombre: &str) -> f64 {
    let pat = format!(r#"{nombre}=""#);
    let idx = svg.find(&pat).unwrap() + pat.len();
    let fin = svg[idx..].find('"').unwrap();
    svg[idx..idx + fin].parse::<f64>().unwrap()
}

fn tiene_token_invalido(svg: &str) -> bool {
    let lower = svg.to_lowercase();
    let bytes = lower.as_bytes();
    for pat in [b"nan".as_slice(), b"inf".as_slice()] {
        let mut pos = 0;
        while let Some(rel) = lower[pos..].find(std::str::from_utf8(pat).unwrap()) {
            let idx = pos + rel;
            let antes_ok = idx == 0 || !bytes[idx - 1].is_ascii_alphabetic();
            let fin = idx + pat.len();
            let despues_ok = fin >= bytes.len() || !bytes[fin].is_ascii_alphabetic();
            if antes_ok && despues_ok {
                return true;
            }
            pos = idx + 1;
        }
    }
    false
}

fn validar_svg(svg: &str) {
    assert!(svg.starts_with("<svg "));
    assert!(svg.ends_with("</svg>"));
    assert!(attr_num(svg, "width") > 80.0);
    assert!(attr_num(svg, "height") > 40.0);
    assert!(!tiene_token_invalido(svg), "SVG contiene NaN/inf: {svg}");
}

#[test]
fn fixtures_inorganica_en_ambas_paletas() {
    let reg = reg_inorganica();
    let yaml = include_str!("../../../../fixtures/diagramas_quimica.yaml");
    let bloques = leer_bloques(yaml).unwrap();
    let inorg_ids = [
        "campo-co-nh3",
        "campo-fe-agua",
        "campo-tetraedrico",
        "campo-cuadrado-plano",
        "campo-blanco",
        "complejo-trans",
        "complejo-fac-blanco",
        "complejo-cisplatino",
        "latimer-manganeso",
        "latimer-cobre-blanco",
        "frost-manganeso",
        "born-haber-nacl",
        "born-haber-blanco",
    ];
    let mut vistos = 0usize;
    for b in &bloques {
        let id = b.get("id").and_then(Value::as_str).unwrap_or("");
        if inorg_ids.contains(&id) {
            vistos += 1;
            for tinta in [true, false] {
                let svg = reg.renderizar(b, tinta).unwrap();
                validar_svg(&svg);
            }
        }
    }
    assert_eq!(vistos, inorg_ids.len());
}

#[test]
fn crystal_field_geometrias_espin_y_blanks() {
    let reg = reg_inorganica();

    // Octaédrico bajo espín NH3
    let svg_nh3 = reg
        .renderizar(
            &bloque_de(json!({
                "type": "crystal_field",
                "title": "[Co(NH3)6]^3+",
                "metal": "Co",
                "oxidation": 3,
                "ligand": "NH3"
            })),
            true,
        )
        .unwrap();
    validar_svg(&svg_nh3);
    let txt_nh3 = texto_plano(&svg_nh3);
    assert!(txt_nh3.contains("d6:t2g6eg0"));
    assert!(txt_nh3.contains("bajo(NH3:campofuerte)"));
    assert!(txt_nh3.contains("Desapareados:0"));
    assert!(txt_nh3.contains("−2,4Δo"));

    // Octaédrico alto espín H2O (EECC 0,0)
    let txt_h2o = texto_plano(
        &reg.renderizar(
            &bloque_de(json!({
                "type": "crystal_field",
                "complex": "[Fe(H2O)6]^3+",
                "metal": "Fe",
                "oxidation": 3,
                "ligand": "H2O"
            })),
            true,
        )
        .unwrap(),
    );
    assert!(txt_h2o.contains("d5:t2g3eg2"));
    assert!(txt_h2o.contains("5,92μB"));
    assert!(txt_h2o.contains("0,0Δo"));

    // Tetraédrico siempre alto espín
    let txt_tet = texto_plano(
        &reg.renderizar(
            &bloque_de(json!({
                "type": "crystal_field",
                "geometry": "tetrahedral",
                "metal": "Co",
                "oxidation": 2
            })),
            false,
        )
        .unwrap(),
    );
    assert!(txt_tet.contains("d7:e4t23"));
    assert!(txt_tet.contains("−1,2Δt"));

    // Cuadrado plano sin EECC ni flecha Δ
    let txt_sq = texto_plano(
        &reg.renderizar(
            &bloque_de(json!({
                "type": "crystal_field",
                "geometry": "square_planar",
                "metal": "Ni",
                "oxidation": 2
            })),
            true,
        )
        .unwrap(),
    );
    assert!(txt_sq.contains("dxz,dyz") && txt_sq.contains("dx²−y²"));
    assert!(txt_sq.contains("d8") && !txt_sq.contains("EECC:"));

    // d0 (Ti4+) y La (Z=57) + electrons + spin
    let txt_d0 = texto_plano(
        &reg.renderizar(
            &bloque_de(json!({
                "type": "crystal_field",
                "metal": "Ti",
                "oxidation": 4,
                "ligand": "Cl^-"
            })),
            true,
        )
        .unwrap(),
    );
    assert!(txt_d0.contains("d0:t2g0eg0") && txt_d0.contains("0,0Δo"));

    let svg_la = reg
        .renderizar(
            &bloque_de(json!({
                "type": "crystal_field",
                "metal": "La",
                "oxidation": 0,
                "inkSaver": true
            })),
            false,
        )
        .unwrap();
    assert!(texto_plano(&svg_la).contains("d3:t2g3eg0"));
    assert!(!svg_la.contains("#1d4ed8"));

    // blankElectrons + blank + blanks selectivos
    let svg_bl = reg
        .renderizar(
            &bloque_de(json!({
                "type": "crystal_field",
                "electrons": 6,
                "spin": "low",
                "blankElectrons": true,
                "blank": true
            })),
            true,
        )
        .unwrap();
    let txt_bl = texto_plano(&svg_bl);
    assert!(!txt_bl.contains("d6") && !txt_bl.contains("bajo") && !txt_bl.contains("−2,4"));

    let txt_sel = texto_plano(
        &reg.renderizar(
            &bloque_de(json!({
                "type": "crystal_field",
                "electrons": 4,
                "spin": "low",
                "blankConfig": true,
                "blankSpin": true,
                "blankUnpaired": true,
                "blankMoment": true,
                "blankCFSE": true
            })),
            true,
        )
        .unwrap(),
    );
    assert!(!txt_sel.contains("d4") && !txt_sel.contains("2,83"));
}

#[test]
fn crystal_field_errores() {
    let reg = reg_inorganica();
    let e1 = reg
        .renderizar(
            &bloque_de(json!({"type": "crystal_field", "geometry": "octahedral"})),
            true,
        )
        .unwrap_err()
        .to_string();
    assert!(e1.contains("falta electrons"), "{e1}");

    let e2 = reg
        .renderizar(
            &bloque_de(json!({"type": "crystal_field", "metal": "Na", "oxidation": 1})),
            true,
        )
        .unwrap_err()
        .to_string();
    assert!(e2.contains("bloque d"), "{e2}");

    let e3 = reg
        .renderizar(
            &bloque_de(json!({"type": "crystal_field", "electrons": 5, "ligand": "agua"})),
            true,
        )
        .unwrap_err()
        .to_string();
    assert!(e3.contains("serie espectroquímica"), "{e3}");

    let e4 = reg
        .renderizar(
            &bloque_de(json!({"type": "crystal_field", "electrons": 5, "spin": "medium"})),
            true,
        )
        .unwrap_err()
        .to_string();
    assert!(e4.contains("spin vale high o low"), "{e4}");

    let e5 = reg
        .renderizar(
            &bloque_de(json!({"type": "crystal_field", "electrons": "abc"})),
            true,
        )
        .unwrap_err()
        .to_string();
    assert!(e5.contains("mal formado"), "{e5}");
}

#[test]
fn complex_geometrias_formula_isomeros_y_blanks() {
    let reg = reg_inorganica();

    // trans, fac, mer
    let txt_trans = texto_plano(
        &reg.renderizar(
            &bloque_de(json!({
                "type": "complex",
                "metal": "Co",
                "charge": 1,
                "ligands": ["NH3", "NH3", "Cl", "Cl", "NH3", "NH3"]
            })),
            true,
        )
        .unwrap(),
    );
    assert!(txt_trans.contains("[Co(NH3)4Cl2]+"));
    assert!(txt_trans.contains("Co(III)"));
    assert!(txt_trans.contains("trans"));

    let txt_fac = texto_plano(
        &reg.renderizar(
            &bloque_de(json!({
                "type": "complex",
                "metal": "Co",
                "ligands": ["Cl", "NH3", "Cl", "NH3", "Cl", "NH3"]
            })),
            true,
        )
        .unwrap(),
    );
    assert!(txt_fac.contains("fac") && txt_fac.contains("[CoCl3(NH3)3]"));

    let txt_mer = texto_plano(
        &reg.renderizar(
            &bloque_de(json!({
                "type": "complex",
                "metal": "Co",
                "ligands": ["Cl", "Cl", "Cl", "NH3", "NH3", "NH3"]
            })),
            true,
        )
        .unwrap(),
    );
    assert!(txt_mer.contains("mer"));

    // square_planar cis
    let txt_cis = texto_plano(
        &reg.renderizar(
            &bloque_de(json!({
                "type": "complex",
                "geometry": "square_planar",
                "metal": "Pt",
                "ligands": ["Cl", "NH3", "Cl", "NH3"]
            })),
            false,
        )
        .unwrap(),
    );
    assert!(txt_cis.contains("Pt(II)") && txt_cis.contains("d8") && txt_cis.contains("cis"));

    // tetrahedral aniónico sin Isómero
    let txt_tet = texto_plano(
        &reg.renderizar(
            &bloque_de(json!({
                "type": "complex",
                "geometry": "tetrahedral",
                "metal": "Fe",
                "charge": -1,
                "ligands": ["Cl^-", "Cl^-", "Cl^-", "Cl^-"]
            })),
            true,
        )
        .unwrap(),
    );
    assert!(
        txt_tet.contains("[FeCl4]−")
            && txt_tet.contains("Fe(III)")
            && !txt_tet.contains("Isómero:")
    );

    // oxidation 0 con PF3
    let txt_ni0 = texto_plano(
        &reg.renderizar(
            &bloque_de(json!({
                "type": "complex",
                "geometry": "tetrahedral",
                "metal": "Ni",
                "charge": 0,
                "oxidation": 0,
                "ligands": ["PF3", "PF3", "PF3", "PF3"]
            })),
            true,
        )
        .unwrap(),
    );
    assert!(txt_ni0.contains("[Ni(PF3)4]") && txt_ni0.contains("Ni(0)") && txt_ni0.contains("d10"));

    // Al omite Electrones d
    let txt_al = texto_plano(
        &reg.renderizar(
            &bloque_de(json!({
                "type": "complex",
                "geometry": "tetrahedral",
                "metal": "Al",
                "charge": -1,
                "ligands": ["Cl^-", "Cl^-", "Cl^-", "Cl^-"]
            })),
            true,
        )
        .unwrap(),
    );
    assert!(txt_al.contains("Al(III)") && !txt_al.contains("Electronesd:"));

    // Fe(-2) negativo
    let txt_fe_neg = texto_plano(
        &reg.renderizar(
            &bloque_de(json!({
                "type": "complex",
                "geometry": "tetrahedral",
                "metal": "Fe",
                "charge": -2,
                "ligands": ["CO", "CO", "CO", "CO"]
            })),
            true,
        )
        .unwrap(),
    );
    assert!(txt_fe_neg.contains("[Fe(CO)4]2−") && txt_fe_neg.contains("Fe(-2)"));

    // blank: true y blank: [isomer, oxidation]
    let txt_bl_all = texto_plano(
        &reg.renderizar(
            &bloque_de(json!({
                "type": "complex",
                "metal": "Co",
                "ligands": ["Cl", "NH3", "Cl", "NH3", "Cl", "NH3"],
                "blank": true
            })),
            true,
        )
        .unwrap(),
    );
    assert!(!txt_bl_all.contains("Co(III)") && !txt_bl_all.contains("fac"));

    let txt_bl_list = texto_plano(
        &reg.renderizar(
            &bloque_de(json!({
                "type": "complex",
                "metal": "Co",
                "ligands": ["Cl", "NH3", "Cl", "NH3", "Cl", "NH3"],
                "blank": ["isomer", "oxidation"]
            })),
            true,
        )
        .unwrap(),
    );
    assert!(txt_bl_list.contains("[CoCl3(NH3)3]") && txt_bl_list.contains("d6"));
    assert!(!txt_bl_list.contains("Co(III)") && !txt_bl_list.contains("fac"));
}

#[test]
fn complex_errores() {
    let reg = reg_inorganica();
    let e1 = reg
        .renderizar(
            &bloque_de(json!({"type": "complex", "geometry": "linear", "ligands": ["Cl", "Cl"]})),
            true,
        )
        .unwrap_err()
        .to_string();
    assert!(e1.contains("geometry vale octahedral"), "{e1}");

    let e2 = reg
        .renderizar(
            &bloque_de(json!({"type": "complex", "ligands": ["Cl", "Cl", "Cl", "Cl", "Cl"]})),
            true,
        )
        .unwrap_err()
        .to_string();
    assert!(e2.contains("6 sitios"), "{e2}");

    let e3 = reg
            .renderizar(
                &bloque_de(json!({"type": "complex", "metal": "Co", "ligands": ["X", "X", "X", "X", "X", "X"]})),
                true,
            )
            .unwrap_err()
            .to_string();
    assert!(e3.contains("no sé la carga del ligando"), "{e3}");
}

#[test]
fn latimer_arcos_desproporcion_y_blanks() {
    let reg = reg_inorganica();

    let svg_mn = reg
        .renderizar(
            &bloque_de(json!({
                "type": "latimer",
                "species": ["MnO4^-", "MnO4^2-", "MnO2", "Mn^3+", "Mn^2+", "Mn"],
                "oxidation": [7, 6, 4, 3, 2, 0],
                "potentials": [0.56, 2.26, 0.95, 1.51, -1.18],
                "compute": [[0, 2], [0, 4]],
                "showDisproportionation": true
            })),
            true,
        )
        .unwrap();
    validar_svg(&svg_mn);
    assert!(svg_mn.contains("marker-end=\"url(#flecha-main-"));
    let txt_mn = texto_plano(&svg_mn);
    assert!(txt_mn.contains("E°=1,69V"));
    assert!(txt_mn.contains("E°=1,51V"));
    assert!(txt_mn.contains("Desproporcionan=MnO42−,Mn3+"));

    // Fe sin desproporción
    let txt_fe = texto_plano(
        &reg.renderizar(
            &bloque_de(json!({
                "type": "latimer",
                "species": ["Fe^3+", "Fe^2+", "Fe"],
                "oxidation": [3, 2, 0],
                "potentials": [0.77, -0.44],
                "showDisproportionation": true
            })),
            false,
        )
        .unwrap(),
    );
    assert!(txt_fe.contains("Desproporcionan=ninguna"));

    // compute invertido [3, 0] + oxidación fraccionaria
    let txt_inv = texto_plano(
        &reg.renderizar(
            &bloque_de(json!({
                "type": "latimer",
                "species": ["N2", "NH3OH^+", "N2H5^+", "NH4^+"],
                "oxidation": [0, -1, -2, -3],
                "potentials": [-1.87, 1.41, 1.28],
                "compute": [[3, 0]]
            })),
            true,
        )
        .unwrap(),
    );
    assert!(txt_inv.contains("E°=0,27V"));

    let txt_frac = texto_plano(
        &reg.renderizar(
            &bloque_de(json!({
                "type": "latimer",
                "species": ["S4O6^2-", "S2O3^2-"],
                "oxidation": [2.5, 2],
                "potentials": [0.08]
            })),
            true,
        )
        .unwrap(),
    );
    assert!(txt_frac.contains("2,5") && txt_frac.contains("+2"));

    // Blanks
    let txt_bl = texto_plano(
        &reg.renderizar(
            &bloque_de(json!({
                "type": "latimer",
                "species": ["Cu^2+", "Cu^+", "Cu"],
                "oxidation": [2, 1, 0],
                "potentials": [0.16, 0.52],
                "compute": [[0, 2]],
                "blankPotentials": [0, 1],
                "blankComputed": true,
                "showDisproportionation": true,
                "blankDisproportionation": true
            })),
            true,
        )
        .unwrap(),
    );
    assert!(!txt_bl.contains("0,16") && !txt_bl.contains("0,52") && !txt_bl.contains("0,34"));
    assert!(txt_bl.contains("E°=") && txt_bl.contains("Desproporcionan="));
    assert!(!txt_bl.contains("Desproporcionan=Cu+"));
}

#[test]
fn latimer_errores() {
    let reg = reg_inorganica();
    let e1 = reg
        .renderizar(
            &bloque_de(json!({
                "type": "latimer",
                "species": ["A", "B"],
                "oxidation": [0, 2],
                "potentials": [1.0]
            })),
            true,
        )
        .unwrap_err()
        .to_string();
    assert!(e1.contains("tienen que bajar"), "{e1}");

    let e2 = reg
        .renderizar(
            &bloque_de(json!({
                "type": "latimer",
                "species": ["A", "B"],
                "oxidation": [2, 1],
                "potentials": []
            })),
            true,
        )
        .unwrap_err()
        .to_string();
    assert!(e2.contains("uno por especie"), "{e2}");

    for comp in [json!([[0, 0]]), json!([[0, 5]])] {
        let e3 = reg
            .renderizar(
                &bloque_de(json!({
                    "type": "latimer",
                    "species": ["A", "B"],
                    "oxidation": [2, 1],
                    "potentials": [0.5],
                    "compute": comp
                })),
                true,
            )
            .unwrap_err()
            .to_string();
        assert!(e3.contains("dos índices distintos"), "{e3}");
    }
}

#[test]
fn frost_curva_secantes_y_bordes() {
    let reg = reg_inorganica();

    let svg_mn = reg
        .renderizar(
            &bloque_de(json!({
                "type": "frost",
                "species": ["MnO4^-", "MnO4^2-", "MnO2", "Mn^3+", "Mn^2+", "Mn"],
                "oxidation": [7, 6, 4, 3, 2, 0],
                "potentials": [0.56, 2.26, 0.95, 1.51, -1.18],
                "showDisproportionation": true
            })),
            true,
        )
        .unwrap();
    validar_svg(&svg_mn);
    assert!(svg_mn.contains("stroke-dasharray=\"3 3\""));
    assert!(texto_plano(&svg_mn).contains("○desproporciona"));

    // Sin desproporción no dibuja la leyenda ○
    let svg_fe = reg
        .renderizar(
            &bloque_de(json!({
                "type": "frost",
                "species": ["Fe^3+", "Fe^2+", "Fe"],
                "oxidation": [3, 2, 0],
                "potentials": [0.77, -0.44],
                "showDisproportionation": true
            })),
            false,
        )
        .unwrap();
    assert!(!texto_plano(&svg_fe).contains("○desproporciona"));

    // Sin oxidación 0
    let svg_no_zero = reg
        .renderizar(
            &bloque_de(json!({
                "type": "frost",
                "species": ["FeO4^2-", "Fe^3+", "Fe^2+"],
                "oxidation": [6, 3, 2],
                "potentials": [2.20, 0.77]
            })),
            true,
        )
        .unwrap();
    validar_svg(&svg_no_zero);

    // blankLabels
    let txt_bl = texto_plano(
        &reg.renderizar(
            &bloque_de(json!({
                "type": "frost",
                "species": ["Cu^2+", "Cu^+", "Cu"],
                "oxidation": [2, 1, 0],
                "potentials": [0.16, 0.52],
                "blankLabels": true,
                "showDisproportionation": true
            })),
            true,
        )
        .unwrap(),
    );
    assert!(!txt_bl.contains("Cu2+") && !txt_bl.contains("Cu+"));
    assert!(txt_bl.contains("○desproporciona"));

    // Potenciales nulos (dy == 0) sin NaN
    let svg_zeros = reg
        .renderizar(
            &bloque_de(json!({
                "type": "frost",
                "species": ["A", "B"],
                "oxidation": [2, 0],
                "potentials": [0.0]
            })),
            true,
        )
        .unwrap();
    validar_svg(&svg_zeros);

    // Extremo numérico 1e308 / -1e308: error controlado, nunca NaN ni inf ni panic
    let res_ext = reg.renderizar(
        &bloque_de(json!({
            "type": "frost",
            "species": ["A", "B"],
            "oxidation": [1e308, -1e308],
            "potentials": [1.0]
        })),
        true,
    );
    if let Ok(svg) = res_ext {
        validar_svg(&svg);
    }

    // Error de latimer propagado con prefijo frost:
    let e = reg
        .renderizar(
            &bloque_de(json!({
                "type": "frost",
                "species": ["A", "B"],
                "oxidation": [1, 2],
                "potentials": [0.5]
            })),
            true,
        )
        .unwrap_err()
        .to_string();
    assert!(
        e.starts_with("frost:") && e.contains("tienen que bajar"),
        "{e}"
    );
}

#[test]
fn born_haber_ciclo_blanks_y_bordes() {
    let reg = reg_inorganica();

    let svg_nacl = reg
        .renderizar(
            &bloque_de(json!({
                "type": "born_haber",
                "start": "Na(s) + ½ Cl2(g)",
                "product": "NaCl(s)",
                "formation": -411,
                "steps": [
                    {"to": "Na(g) + ½ Cl2(g)", "dH": 107, "label": "ΔH_sub"},
                    {"to": "Na^+(g) + ½ Cl2(g)", "dH": 496, "label": "EI"},
                    {"to": "Na^+(g) + Cl(g)", "dH": 122, "label": "½ D"},
                    {"to": "Na^+(g) + Cl^-(g)", "dH": -349, "label": "AE"}
                ]
            })),
            true,
        )
        .unwrap();
    validar_svg(&svg_nacl);
    let txt_nacl = texto_plano(&svg_nacl);
    assert!(txt_nacl.contains("Ured=-787kJ/mol") && txt_nacl.contains("ΔHf=-411"));

    // Defaults start/product + formación endotérmica
    let txt_def = texto_plano(
        &reg.renderizar(
            &bloque_de(json!({
                "type": "born_haber",
                "formation": 300,
                "steps": [{"to": "iones(g)", "dH": 1000}]
            })),
            true,
        )
        .unwrap(),
    );
    assert!(txt_def.contains("elementos") && txt_def.contains("MX(s)"));
    assert!(txt_def.contains("Ured=-700kJ/mol") && txt_def.contains("ΔHf=300"));

    // blankLattice y steps[i].blank con y sin label
    let txt_bl = texto_plano(
        &reg.renderizar(
            &bloque_de(json!({
                "type": "born_haber",
                "formation": -100,
                "blankLattice": true,
                "steps": [
                    {"to": "A", "dH": 50, "blank": true},
                    {"to": "B", "dH": -20, "label": "AE", "blank": true}
                ]
            })),
            true,
        )
        .unwrap(),
    );
    assert!(!txt_bl.contains("-130") && !txt_bl.contains("+50") && !txt_bl.contains("-20"));
    assert!(txt_bl.contains("AE=") && txt_bl.contains("Ured="));

    // Caso borde lo == hi (dH: 0, formation: 0) sin NaN
    let svg_zero = reg
        .renderizar(
            &bloque_de(json!({
                "type": "born_haber",
                "formation": 0,
                "steps": [{"to": "A", "dH": 0}]
            })),
            true,
        )
        .unwrap();
    validar_svg(&svg_zero);
}

#[test]
fn born_haber_errores() {
    let reg = reg_inorganica();
    let e1 = reg
        .renderizar(
            &bloque_de(json!({"type": "born_haber", "steps": [], "formation": -100})),
            true,
        )
        .unwrap_err()
        .to_string();
    assert!(e1.contains("faltan steps"), "{e1}");

    let e2 = reg
        .renderizar(
            &bloque_de(json!({"type": "born_haber", "steps": [{"to": "A", "dH": 100}]})),
            true,
        )
        .unwrap_err()
        .to_string();
    assert!(e2.contains("faltan steps"), "{e2}");

    let e3 = reg
        .renderizar(
            &bloque_de(json!({
                "type": "born_haber",
                "steps": [{"to": "A"}],
                "formation": -100
            })),
            true,
        )
        .unwrap_err()
        .to_string();
    assert!(e3.contains("steps[0]"), "{e3}");

    let e4 = reg
        .renderizar(
            &bloque_de(json!({
                "type": "born_haber",
                "steps": [{"to": "A", "dH": "abc"}],
                "formation": -100
            })),
            true,
        )
        .unwrap_err()
        .to_string();
    assert!(e4.contains("no es un número"), "{e4}");
}
