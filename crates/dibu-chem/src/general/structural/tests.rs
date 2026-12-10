use super::*;
use dibu_core::leer_bloques;

fn registro_m1b1() -> Registro {
    let mut reg = Registro::new();
    registrar(&mut reg);
    reg
}

fn render_yaml(yaml: &str, tinta: bool) -> Result<String, ErrorDiagrama> {
    let reg = registro_m1b1();
    let bloques = leer_bloques(yaml)?;
    reg.renderizar(&bloques[0], tinta)
}

/// Extrae el texto visible dentro de `<text>...</text>` eliminando etiquetas `<tspan...>` y
/// reemplazando NBSP por espacio normal para verificaciones semánticas equivalentes a `_texto` en Python.
fn extraer_texto_svg(svg: &str) -> String {
    let mut salida = String::new();
    let mut resto = svg;
    while let Some(ini) = resto.find("<text ") {
        resto = &resto[ini..];
        let Some(gt) = resto.find('>') else { break };
        resto = &resto[gt + 1..];
        let Some(fin) = resto.find("</text>") else {
            break;
        };
        let contenido = &resto[..fin];
        let mut en_tag = false;
        for ch in contenido.chars() {
            match ch {
                '<' => en_tag = true,
                '>' => en_tag = false,
                _ if !en_tag => salida.push(if ch == '\u{00A0}' { ' ' } else { ch }),
                _ => {}
            }
        }
        salida.push(' ');
        resto = &resto[fin + 7..];
    }
    salida
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#x27;", "'")
}

fn texto_plano(svg: &str) -> String {
    extraer_texto_svg(svg)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("")
}

fn contiene_palabra_no_finita(lower: &str, palabra: &str) -> bool {
    let bytes = lower.as_bytes();
    let mut inicio = 0usize;
    while let Some(rel) = lower[inicio..].find(palabra) {
        let idx = inicio + rel;
        let antes_ok = idx == 0 || !bytes[idx - 1].is_ascii_alphabetic();
        let fin = idx + palabra.len();
        let despues_ok = fin >= bytes.len() || !bytes[fin].is_ascii_alphabetic();
        if antes_ok && despues_ok {
            return true;
        }
        inicio = fin;
    }
    false
}

fn assert_svg_valido(svg: &str) {
    assert!(svg.starts_with("<svg "), "no empieza con <svg");
    assert!(svg.ends_with("</svg>"), "no termina con </svg>");
    let lower = svg.to_lowercase();
    assert!(
        !contiene_palabra_no_finita(&lower, "nan"),
        "contiene NaN: {svg}"
    );
    assert!(
        !contiene_palabra_no_finita(&lower, "inf"),
        "contiene inf: {svg}"
    );
}

#[test]
fn registra_los_7_tipos_exactos() {
    let reg = registro_m1b1();
    assert_eq!(
        reg.tipos(),
        vec![
            "energy_profile",
            "galvanic_cell",
            "molecule",
            "orbitals",
            "reaction",
            "unit_cell",
            "vsepr",
        ]
    );
}

#[test]
fn fixtures_estructurales_ambas_paletas_validos() {
    let yaml = include_str!("../../../../../fixtures/diagramas_quimica.yaml");
    let bloques = leer_bloques(yaml).unwrap();
    let reg = registro_m1b1();
    let estructurales: Vec<&Bloque> = bloques
        .iter()
        .filter(|b| {
            b.get("type")
                .and_then(Value::as_str)
                .is_some_and(|t| reg.contiene(t))
        })
        .collect();
    assert_eq!(
        estructurales.len(),
        29,
        "se esperaban 29 bloques de los 7 tipos estructurales en fixtures/diagramas_quimica.yaml"
    );
    for b in estructurales {
        for tinta in [true, false] {
            let svg = reg.renderizar(b, tinta).unwrap();
            assert_svg_valido(&svg);
        }
    }
}

#[test]
fn errores_de_borde_y_cotas_o1() {
    // Rechaza lonePairs/radical gigantes o negativos (evita bucles O(n) sin cota)
    assert!(render_yaml(
        "type: molecule\natoms:\n  - {id: a, el: O, at: [0, 0], lonePairs: 1000000}",
        true
    )
    .is_err());
    assert!(render_yaml(
        "type: molecule\natoms:\n  - {id: a, el: O, at: [0, 0], radical: -1}",
        true
    )
    .is_err());

    // Auto-enlace y auto-flecha no producen NaN/Inf
    let self_mol = render_yaml(
        r#"
type: molecule
atoms:
  - {id: a, el: C, at: [0, 0]}
bonds:
  - [a, a, 1]
arrows:
  - {from: a, to: a, half: true}
"#,
        true,
    )
    .unwrap();
    assert_svg_valido(&self_mol);

    // Errores adicionales de molecule, orbitals y unit_cell
    assert!(
        render_yaml("type: molecule\nrings:\n  - {size: 6, ids: [a, b]}", true)
            .unwrap_err()
            .0
            .contains("tienen que ser 6")
    );
    // Sin `at` ni `from`, un átomo suelto va a la derecha de lo anterior.
    assert_svg_valido(
        &render_yaml(
            "type: molecule\natoms:\n  - {id: a, el: C}\n  - {id: b, el: O}",
            true,
        )
        .unwrap(),
    );
    assert!(render_yaml(
        "type: molecule\natoms:\n  - {id: a, el: C}\narrows:\n  - {from: a}",
        true
    )
    .unwrap_err()
    .0
    .contains("arrows[0]"));
    assert!(render_yaml("type: orbitals\nkind: crystal", true)
        .unwrap_err()
        .0
        .contains("kind 'crystal'"));
}

// --- 1. molecule ---

fn molecula(yaml: &str) -> Molecula {
    let b = dibu_core::leer_bloques(yaml).unwrap().remove(0);
    Molecula::from_bloque(&b, "molecule").unwrap()
}

fn sin_superposiciones(m: &Molecula) {
    for (i, a) in m.atomos.iter().enumerate() {
        for z in &m.atomos[i + 1..] {
            let d = (a.x - z.x).hypot(a.y - z.y);
            assert!(d > 0.5, "{} y {} se pisan ({d})", a.id, z.id);
        }
    }
}

#[test]
fn molecule_sin_posiciones_se_ubica_sola() {
    // Ibuprofeno: anillo dado, cadenas sólo con enlaces.
    let m = molecula(
        "type: molecule
rings: [{size: 6, ids: [r1, r2, r3, r4, r5, r6], aromatic: true}]
atoms: [i1, i2, i3, i4, p1, p2, p3, {id: o1, el: O}, {id: o2, el: OH}]
bonds: [[r1, a0], [a0, a1], [a1, a2], [a1, a3], [r4, a4], [a4, a5], [a4, a6],
        [a6, o1, 2], [a6, o2]]",
    );
    sin_superposiciones(&m);
    for e in &m.enlaces {
        let (a, z) = (&m.atomos[e.a], &m.atomos[e.b]);
        assert!(
            ((a.x - z.x).hypot(a.y - z.y) - 1.0).abs() < 1e-9,
            "{} {}",
            a.id,
            z.id
        );
    }
    // Un anillo sin `center` fusionado por dos ids, del otro lado del enlace compartido.
    let m = molecula(
        "type: molecule
rings:
  - {size: 6, ids: [a, b, c, d, e, f]}
  - {size: 6, ids: [a, f, g, h, i, j]}",
    );
    assert_eq!(m.atomos.len(), 10);
    sin_superposiciones(&m);
    let an = &m.anillos[1];
    assert!(an.auto);
    assert!((an.cx.hypot(an.cy) - 3f64.sqrt()).abs() < 1e-9);
    // La plantilla escrita (center, start, clockwise) vuelve a dar lo mismo.
    let pl = an.plantilla.unwrap();
    let escrito = format!(
        "type: molecule
rings:
  - {{size: 6, ids: [a, b, c, d, e, f]}}
  - {{size: 6, center: [{}, {}], start: {}, clockwise: {}, ids: [a, f, g, h, i, j]}}",
        pl.centro.0, pl.centro.1, pl.inicio, pl.horario
    );
    let otra = molecula(&escrito);
    assert_eq!(otra.atomos.len(), 10);
    for (a, z) in m.atomos.iter().zip(&otra.atomos) {
        assert!((a.x - z.x).hypot(a.y - z.y) < 1e-6, "{}", a.id);
    }
    // Un `from` sin `angle` va al hueco libre; con `angle`, como antes.
    let m = molecula(
        "type: molecule
atoms:
  - {id: c, at: [0, 0]}
  - {id: o, el: O, from: c, angle: 90, bond: 2}
  - {id: h, el: H, from: c}
  - {id: n, el: N, from: c}",
    );
    assert!(m.atomos[1].x.abs() < 1e-9 && (m.atomos[1].y - 1.0).abs() < 1e-9);
    sin_superposiciones(&m);
    assert!(m.atomos[2].y < 0.0 && m.atomos[3].y < 0.0);
}

#[test]
fn molecule_disponer_escribe_lo_que_falta() {
    let b = dibu_core::leer_bloques(
        "type: molecule
atoms:
  - {id: c1, el: CH3}
  - {id: c2, el: C}
  - {id: o, el: O, from: c2}
  - {id: na, el: Na, charge: 1}
bonds: [[c1, c2], [c2, o, 2]]",
    )
    .unwrap()
    .remove(0);
    let ajustes = disponer(&b, false).unwrap();
    let ids: Vec<&str> = ajustes.iter().map(|a| a.id.as_str()).collect();
    assert_eq!(ids, ["c2", "o", "na"]);
    assert_eq!(ajustes[0].claves[0], ("from", Valor::Texto("c1".into())));
    assert_eq!(ajustes[1].claves.len(), 1, "sólo angle: el from ya estaba");
    assert_eq!(
        ajustes[2].claves[0].0, "at",
        "suelto: no tiene de dónde salir"
    );
    // Con todo ubicado no hay nada que escribir.
    let b = dibu_core::leer_bloques(
        "type: molecule\natoms:\n  - {id: c, at: [0, 0]}\n  - {id: o, from: c, angle: 0}",
    )
    .unwrap()
    .remove(0);
    assert!(disponer(&b, false).unwrap().is_empty());
    assert_eq!(
        disponer(&b, true).unwrap().len(),
        1,
        "con todas, recalcula el angle"
    );
}

#[test]
fn molecule_lewis_agua_nitrato_naftaleno_estereo_y_flechas() {
    let agua = render_yaml(
        r#"
type: molecule
title: Estructura de Lewis del agua
atoms:
  - {id: o, el: O, at: [0, 0], lonePairs: 2}
  - {id: h1, el: H, from: o, angle: 218}
  - {id: h2, el: H, from: o, angle: 322}
"#,
        true,
    )
    .unwrap();
    assert_svg_valido(&agua);
    assert!(agua.contains("<circle"));
    let txt = extraer_texto_svg(&agua);
    assert!(txt.contains("Estructura de Lewis del agua") && txt.contains('O') && txt.contains('H'));

    let nitrato = render_yaml(
        r#"
type: molecule
title: Una estructura resonante del nitrato
atoms:
  - {id: n, el: N, at: [0, 0], charge: 1}
  - {id: o1, el: O, from: n, angle: 90, bond: 2, lonePairs: 2}
  - {id: o2, el: O, from: n, angle: 210, lonePairs: 3, charge: -1}
  - {id: o3, el: O, from: n, angle: 330, lonePairs: 3, charge: -1}
"#,
        true,
    )
    .unwrap();
    let txt_n = extraer_texto_svg(&nitrato);
    assert!(txt_n.contains('+') && txt_n.contains('−'));

    // Naftaleno Kekulé: fusión de anillos (10 átomos, 11 enlaces, 5 dobles)
    let bloques_naf = leer_bloques(
        r#"
type: molecule
skeletal: true
rings:
  - {size: 6, center: [0, 0], start: 30, kekule: true}
  - {size: 6, center: [1.732, 0], start: 30}
bonds:
  - [r1_1, r1_2, 2]
  - [r1_5, r1_0, 2]
"#,
    )
    .unwrap();
    let m_naf = Molecula::from_bloque(&bloques_naf[0], "molecule").unwrap();
    assert_eq!(m_naf.atomos.len(), 10);
    assert_eq!(m_naf.enlaces.len(), 11);
    assert_eq!(m_naf.enlaces.iter().filter(|e| e.orden == 2.0).count(), 5);

    let estereo = render_yaml(
        r#"
type: molecule
title: Un carbono quiral con cuña y rayas
caption: "Quiral (C*)"
atoms:
  - {id: c, el: C, at: [0, 0]}
  - {id: br, el: Br, from: c, angle: 90}
  - {id: h, el: H, from: c, angle: 210, bond: {stereo: hash}}
  - {id: cl, el: Cl, from: c, angle: 330, bond: {stereo: wedge}}
  - {id: f, el: F, from: c, angle: 270, length: 0.9, bond: {order: 1}}
"#,
        true,
    )
    .unwrap();
    assert!(estereo.contains("<polygon"));
    assert!(extraer_texto_svg(&estereo).contains("Quiral (C*)"));

    let sn2 = render_yaml(
        r#"
type: molecule
title: "S_N\\2 (flechas curvas)"
atoms:
  - {id: oh, el: HO, at: [-2.2, 0], charge: -1, lonePairs: 2}
  - {id: c, el: C, at: [0, 0]}
  - {id: br, el: Br, from: c, angle: 0, lonePairs: 3}
  - {id: h1, el: H, from: c, angle: 90}
  - {id: h2, el: H, from: c, angle: 225}
  - {id: h3, el: H, from: c, angle: 135, length: 0.8}
arrows:
  - {from: oh, to: c, bend: 1}
  - {from: [c, br], to: br, bend: -1, half: true}
"#,
        false,
    )
    .unwrap();
    assert!(sn2.contains("Q "));
    assert!(sn2.contains("#1d4ed8"));
    assert!(texto_plano(&sn2).contains("SN2"));
}

#[test]
fn molecule_blank_skeletal_carga_literal_y_errores() {
    let blank_mol = render_yaml(
        r#"
type: molecule
inkSaver: true
atoms:
  - {id: a, el: C, at: [0, 0], blank: true, radical: 1, note: "α-C"}
  - {id: b, el: O, from: a, angle: 0, bond: {order: 0.5}}
  - {id: c, el: N, from: b, angle: 0, bond: {order: 1.5}}
  - {id: d, el: H, from: c, angle: 0, bond: {blank: true}}
"#,
        false,
    )
    .unwrap();
    assert!(blank_mol.contains(r#"stroke-dasharray="3 2""#));
    assert!(blank_mol.contains(r#"stroke-dasharray="2 3""#));
    assert!(blank_mol.contains(r#"stroke-dasharray="4 3""#));
    assert!(!blank_mol.contains("#1d4ed8"));
    assert!(extraer_texto_svg(&blank_mol).contains("α-C"));

    let ring_upd = render_yaml(
        r#"
type: molecule
rings:
  - {size: 5, ids: [c1, c2, c3, c4, c5], el: [N, C, C, C, C]}
atoms:
  - {id: c1, el: NH, charge: "+1"}
caption: "H2O + NH4^+"
"#,
        true,
    )
    .unwrap();
    let txt = texto_plano(&ring_upd);
    assert!(txt.contains("NH+1") || txt.contains("+1"));
    assert!(txt.contains("H2O+NH4+"));

    let skel = render_yaml(
        r#"
type: molecule
skeletal: true
atoms:
  - {id: c1, el: C, at: [0, 0]}
  - {id: o1, el: O, at: [2, 0]}
  - {id: c2, el: C, from: o1, angle: 0, bond: false, show: true}
  - {id: c3, el: C, from: o1, angle: 180, note: "oculto"}
"#,
        true,
    )
    .unwrap();
    assert!(!extraer_texto_svg(&skel).contains("oculto"));

    // Errores esperados
    assert!(render_yaml("type: molecule", true)
        .unwrap_err()
        .0
        .contains("faltan atoms"));
    assert!(render_yaml("type: molecule\nrings:\n  - {size: 9}", true)
        .unwrap_err()
        .0
        .contains("de 3 a 8 átomos"));
    assert!(render_yaml(
        "type: molecule\natoms:\n  - {id: a, el: C}\n  - {id: b, from: z}",
        true
    )
    .unwrap_err()
    .0
    .contains("no hay un átomo"));
    assert!(render_yaml(
        "type: molecule\natoms:\n  - {el: C}\n  - {from: a0, angle: 0}\nbonds:\n  - [a0, a1, 4]",
        true
    )
    .unwrap_err()
    .0
    .contains("bonds[0].order"));
    assert!(render_yaml(
        "type: molecule\natoms:\n  - {el: C}\n  - {from: a0, angle: 0, bond: {stereo: bad}}",
        true
    )
    .unwrap_err()
    .0
    .contains("stereo"));
}

// --- 2. reaction ---

#[test]
fn reaction_variantes_wrap_blank_y_errores() {
    let est = render_yaml(
        r#"
type: reaction
title: Esterificación de Fischer
steps:
  - "CH3COOH"
  - "+"
  - "CH3CH2OH"
  - {arrow: "<=>", above: "H2SO4", below: "Δ"}
  - "CH3COOCH2CH3"
  - "+"
  - "H2O"
"#,
        true,
    )
    .unwrap();
    assert_svg_valido(&est);
    let txt = texto_plano(&est);
    assert!(txt.contains("CH3COOH") && txt.contains("H2SO4") && txt.contains('Δ'));

    let res = render_yaml(
        r#"
type: reaction
steps:
  - atoms:
      - {id: c, el: C, at: [0, 0]}
      - {id: r, el: R, from: c, angle: 180}
      - {id: o1, el: O, from: c, angle: 60, bond: 2}
  - {arrow: "<->"}
  - {formula: "RCO2^-"}
  - {arrow: "=>", above: "FGI"}
  - {blank: true, width: 60}
"#,
        false,
    )
    .unwrap();
    assert!(res.contains(r#"marker-start="url(#flecha-main-"#));
    assert!(res.contains("#1d4ed8"));

    let wrap = render_yaml(
        r#"
type: reaction
maxWidth: 160
steps: ["CH4", "+", "2 O2", {arrow: "->"}, "CO2", "+", "2 H2O"]
"#,
        true,
    )
    .unwrap();
    assert_svg_valido(&wrap);

    // Errores esperados
    assert!(render_yaml("type: reaction\nsteps: []", true)
        .unwrap_err()
        .0
        .contains("'steps' es una lista"));
    assert!(render_yaml("type: reaction\nsteps: [true]", true)
        .unwrap_err()
        .0
        .contains("una fórmula, '+'"));
    assert!(
        render_yaml("type: reaction\nsteps:\n  - {arrow: \"~>\"}", true)
            .unwrap_err()
            .0
            .contains("steps[0].arrow")
    );
    assert!(render_yaml(
        "type: reaction\nsteps:\n  - atoms:\n      - {id: a, el: C}\n      - {id: b, from: x}",
        true
    )
    .unwrap_err()
    .0
    .contains("reaction.steps[0]: no hay un átomo"));
}

// --- 3. vsepr ---

#[test]
fn vsepr_geometrias_blank_y_errores() {
    let nh3 = render_yaml(
        r#"
type: vsepr
title: Amoníaco
central: N
ligands: [H, H, H]
lonePairs: 1
"#,
        true,
    )
    .unwrap();
    assert_svg_valido(&nh3);
    let txt = extraer_texto_svg(&nh3);
    assert!(txt.contains("piramidal trigonal") && txt.contains("107") && txt.contains("sp³"));
    assert!(texto_plano(&nh3).contains("AX3E"));

    let sf4 = render_yaml(
        r#"
type: vsepr
central: S
ligands: [F, F, F, F]
lonePairs: 1
"#,
        false,
    )
    .unwrap();
    assert!(sf4.contains("#1d4ed8"));
    assert!(extraer_texto_svg(&sf4).contains("balancín"));

    let xef4 = render_yaml(
        r#"
type: vsepr
central: Xe
ligands: [F, F, F, F]
lonePairs: 2
blank: [name, angle, hybridization]
"#,
        true,
    )
    .unwrap();
    let txt_xe = extraer_texto_svg(&xef4);
    assert!(!txt_xe.contains("cuadrada plana"));
    assert!(!txt_xe.contains("sp³d²"));
    assert!(xef4.contains(r#"stroke-dasharray="3 2""#));

    let sin_hyb = render_yaml(
        r#"
type: vsepr
geometry: trigonal_planar
central: B
ligands: [F, F, F]
showAngle: false
showHybridization: false
"#,
        true,
    )
    .unwrap();
    assert!(!extraer_texto_svg(&sin_hyb).contains("Hibridación:"));

    let lin = render_yaml(
        r#"
type: vsepr
geometry: linear_tbp
central: I
ligands: [Cl, Cl]
"#,
        true,
    )
    .unwrap();
    assert!(!lin.contains(" A 26 26 "));

    // Errores esperados
    assert!(
        render_yaml("type: vsepr\nligands: [F, F, F, F, F, F, F]", true)
            .unwrap_err()
            .0
            .contains("geometría conocida")
    );
    assert!(render_yaml("type: vsepr\ngeometry: pentagonal", true)
        .unwrap_err()
        .0
        .contains("geometry 'pentagonal'"));
    assert!(render_yaml(
        "type: vsepr\ngeometry: tetrahedral\nligands: [H, H, H]",
        true
    )
    .unwrap_err()
    .0
    .contains("lleva 4 ligandos"));
}

// --- 4. orbitals ---

#[test]
fn orbitals_atomicos_moleculares_y_errores() {
    let cr = render_yaml(
        r#"
type: orbitals
element: Cr
core: true
showUnpaired: true
"#,
        true,
    )
    .unwrap();
    let txt_cr = extraer_texto_svg(&cr);
    assert!(txt_cr.contains("[Ar] 4s¹ 3d⁵") && txt_cr.contains("Electrones desapareados = 6"));

    let h_plus = render_yaml(
        r#"
type: orbitals
element: H
charge: 1
core: true
showUnpaired: true
"#,
        true,
    )
    .unwrap();
    assert!(!extraer_texto_svg(&h_plus).contains("[He]"));
    assert!(extraer_texto_svg(&h_plus).contains("Electrones desapareados = 0"));

    let cu_blank = render_yaml(
        r#"
type: orbitals
element: Cu
charge: 2
core: true
blank: true
showUnpaired: true
"#,
        true,
    )
    .unwrap();
    assert!(!extraer_texto_svg(&cu_blank).contains("3d⁹"));

    let o2_anion = render_yaml(
        r#"
type: orbitals
kind: molecular
molecule: O
charge: -1
blankElectrons: true
blankBondOrder: true
blankMagnetism: true
inkSaver: true
"#,
        false,
    )
    .unwrap();
    assert!(!o2_anion.contains("#1d4ed8"));
    assert!(!extraer_texto_svg(&o2_anion).contains("1,5"));

    let co = render_yaml(
        r#"
type: orbitals
kind: molecular
atoms: [C, O]
"#,
        false,
    )
    .unwrap();
    assert!(texto_plano(&co).contains("Ordendeenlace=3"));
    assert!(extraer_texto_svg(&co).contains("diamagnética"));

    // Errores esperados
    assert!(render_yaml("type: orbitals", true)
        .unwrap_err()
        .0
        .contains("falta element"));
    assert!(render_yaml("type: orbitals\nelement: Xx", true)
        .unwrap_err()
        .0
        .contains("desconocido"));
    assert!(render_yaml("type: orbitals\nelement: H\ncharge: 2", true)
        .unwrap_err()
        .0
        .contains("no tiene electrones"));
    assert!(
        render_yaml("type: orbitals\nkind: molecular\natoms: [Na, Na]", true)
            .unwrap_err()
            .0
            .contains("dos primeros períodos")
    );
}

// --- 5. energy_profile ---

#[test]
fn energy_profile_etapas_tie_break_borde_y_errores() {
    let p1 = render_yaml(
        r#"
type: energy_profile
title: Reacción exotérmica en una etapa
states:
  - {label: "A + B", energy: 0}
  - {label: "ET‡", energy: 85, ts: true}
  - {label: "C + D", energy: -40}
catalyzed:
  - {energy: 0}
  - {energy: 45, ts: true}
  - {energy: -40}
"#,
        true,
    )
    .unwrap();
    let txt1 = extraer_texto_svg(&p1);
    assert!(txt1.contains("Ea = 85 kJ/mol"));
    assert!(txt1.contains("ΔH = -40 kJ/mol"));
    assert!(txt1.contains("(exotérmica)"));

    // Empate en Ea: gana la primera etapa (igual que max() de Python)
    let empate = render_yaml(
        r#"
type: energy_profile
states:
  - {label: R, energy: 0}
  - {label: ET1, energy: 50, ts: true}
  - {label: Int, energy: 10}
  - {label: ET2, energy: 60, ts: true}
  - {label: P, energy: 0}
showRateDetermining: true
"#,
        true,
    )
    .unwrap();
    assert!(extraer_texto_svg(&empate).contains("etapa 1: determinante"));

    // Energías iguales -> sin división por cero
    let plano = render_yaml(
        r#"
type: energy_profile
states:
  - {label: A, energy: 10}
  - {label: B, energy: 10}
showEnergies: true
"#,
        true,
    )
    .unwrap();
    assert_svg_valido(&plano);
    assert!(extraer_texto_svg(&plano).contains("ΔH = 0 kJ/mol"));

    // Errores esperados
    assert!(
        render_yaml("type: energy_profile\nstates:\n  - {energy: 0}", true)
            .unwrap_err()
            .0
            .contains("al menos dos estados")
    );
    assert!(render_yaml(
        "type: energy_profile\nstates:\n  - {label: A}\n  - {energy: 10}",
        true
    )
    .unwrap_err()
    .0
    .contains("states[0] es {label, energy, ts}"));
    assert!(render_yaml(
            "type: energy_profile\nstates:\n  - {energy: 0}\n  - {energy: 10}\ncatalyzed:\n  - {energy: 0}",
            true
        )
        .unwrap_err()
        .0
        .contains("catalyzed es una lista de al menos dos estados"));
}

// --- 6. galvanic_cell ---

#[test]
fn galvanic_cell_daniell_blank_concentracion_y_errores() {
    let daniell = render_yaml(
        r#"
type: galvanic_cell
title: Pila de Daniell
halfCells:
  - {couple: "Cu^2+/Cu", E0: 0.34, n: 2, conc: 1}
  - {couple: "Zn^2+/Zn", E0: -0.76, n: 2, conc: 0.01}
showDeltaG: true
"#,
        true,
    )
    .unwrap();
    assert_svg_valido(&daniell);
    assert!(
        daniell.contains(r#"marker-end="url(#flecha-main-"#),
        "galvanic_cell debe emitir marker-end en las flechas de flujo de electrones"
    );
    let txt = texto_plano(&daniell);
    assert!(txt.contains("Ánodo(−)") && txt.contains("E°=1,10V"));
    assert!(txt.contains("1,159V") && txt.contains("-212,3kJ/mol"));

    let blank_cell = render_yaml(
        r#"
type: galvanic_cell
halfCells:
  - {couple: "Ag^+/Ag", E0: 0.80, n: 1}
  - {couple: "Cu^2+/Cu", E0: 0.34, n: 2}
blankPolarity: true
blankPotential: true
blankReactions: true
blankFlow: true
blankNotation: true
"#,
        true,
    )
    .unwrap();
    assert!(!blank_cell.contains(r#"marker-end="url(#flecha-main-"#));
    let txt_b = extraer_texto_svg(&blank_cell);
    assert!(!txt_b.contains("Ánodo") && !txt_b.contains("0,46") && !txt_b.contains('→'));

    // Errores esperados
    assert!(render_yaml(
            "type: galvanic_cell\nhalfCells:\n  - {couple: Zn, E0: 1}\n  - {couple: \"Cu^2+/Cu\", E0: 0.34}",
            true
        )
        .unwrap_err()
        .0
        .contains("oxidada/reducida"));
    assert!(render_yaml(
        "type: galvanic_cell\nhalfCells:\n  - {couple: \"Cu^2+/Cu\", E0: 0.34}",
        true
    )
    .unwrap_err()
    .0
    .contains("dos semiceldas"));
    assert!(render_yaml(
            "type: galvanic_cell\nhalfCells:\n  - {couple: \"Cu^2+/Cu\", E0: 0.34, n: 0}\n  - {couple: \"Zn^2+/Zn\", E0: -0.76}",
            true
        )
        .unwrap_err()
        .0
        .contains("al menos 1"));
    assert!(render_yaml(
            "type: galvanic_cell\nhalfCells:\n  - {couple: \"Cu^2+/Cu\", E0: 0.34, conc: -0.1}\n  - {couple: \"Zn^2+/Zn\", E0: -0.76}",
            true
        )
        .unwrap_err()
        .0
        .contains("tiene que ser positivo"));
}

// --- 7. unit_cell ---

#[test]
fn unit_cell_redes_densidad_blank_y_errores() {
    let cu = render_yaml(
        r#"
type: unit_cell
title: Cobre (fcc)
lattice: fcc
element: Cu
a: 361.5
molarMass: 63.55
"#,
        true,
    )
    .unwrap();
    assert_svg_valido(&cu);
    let txt = texto_plano(&cu);
    assert!(txt.contains("8×1/8+6×1/2=4") && txt.contains("74%") && txt.contains("8,94"));

    let nacl = render_yaml(
        r#"
type: unit_cell
lattice: nacl
a: 564
molarMass: 58.44
"#,
        false,
    )
    .unwrap();
    assert!(!extraer_texto_svg(&nacl).contains("Empaquetamiento"));
    assert!(texto_plano(&nacl).contains("2,16g/cm³"));

    let bcc_blank = render_yaml(
        r#"
type: unit_cell
lattice: bcc
element: Fe
blank: true
"#,
        true,
    )
    .unwrap();
    assert!(!extraer_texto_svg(&bcc_blank).contains("68"));

    // Errores esperados
    assert!(render_yaml("type: unit_cell\nlattice: hcp", true)
        .unwrap_err()
        .0
        .contains("red"));
    assert!(render_yaml(
        "type: unit_cell\nlattice: fcc\na: 0\nmolarMass: 63.55",
        true
    )
    .unwrap_err()
    .0
    .contains("a (pm): tiene que ser positivo"));
    assert!(render_yaml(
        "type: unit_cell\nlattice: fcc\na: 361.5\nmolarMass: -10",
        true
    )
    .unwrap_err()
    .0
    .contains("molarMass (g/mol): tiene que ser positivo"));
}

#[test]
fn cobertura_variantes_e2e_restantes() {
    // reaction: coeficientes numéricos, flecha Unicode, alias eq y altura multilínea
    let coef = render_yaml(
            "type: reaction\nsteps: [2, \"H2\", \"+\", \"O2\", {arrow: \"→\", above: \"Pt\"}, 2, \"H2O\"]",
            false,
        )
        .unwrap();
    assert!(texto_plano(&coef).contains("2H2+O2Pt2H2O"));
    let eq = render_yaml(
            "type: reaction\ninkSaver: true\nsteps: [\"N2O4\", {arrow: \"eq\", above: \"ΔH° = +57,2 kJ/mol\", below: \"T = 298 K\"}, \"2 NO2\"]",
            false,
        )
        .unwrap();
    assert!(!eq.contains("#1d4ed8"));
    assert!(extraer_texto_svg(&eq).contains("ΔH° = +57,2 kJ/mol"));

    // vsepr: bent sin ligands, blank: true
    let bent = render_yaml("type: vsepr\ngeometry: bent\ncentral: O", false).unwrap();
    assert!(texto_plano(&bent).contains("AX2E2") && extraer_texto_svg(&bent).contains('X'));
    let vsepr_b = render_yaml("type: vsepr\ngeometry: bent_trigonal\nblank: true", true).unwrap();
    assert!(!extraer_texto_svg(&vsepr_b).contains("AX2E"));

    // orbitals: Fe^2+, Cl- por Z=17, mezcla s-p N2 vs O2
    let fe2 = render_yaml(
        "type: orbitals\nelement: Fe\ncharge: 2\ncore: true\nshowUnpaired: true",
        true,
    )
    .unwrap();
    assert!(extraer_texto_svg(&fe2).contains("[Ar] 3d⁶"));
    let cl = render_yaml(
        "type: orbitals\nelement: 17\ncharge: -1\ncore: true\nshowUnpaired: true",
        true,
    )
    .unwrap();
    assert!(texto_plano(&cl).contains("Cl−") && extraer_texto_svg(&cl).contains("[Ne] 3s² 3p⁶"));
    let n2 = render_yaml("type: orbitals\nkind: molecular\natoms: [N, N]", true).unwrap();
    let o2 = render_yaml("type: orbitals\nkind: molecular\natoms: [O, O]", true).unwrap();
    assert!(extraer_texto_svg(&n2).contains("Orden de enlace = 3"));
    assert!(extraer_texto_svg(&o2).contains("paramagnética"));

    // energy_profile: 2 etapas showEnergies, 3 etapas, solo dH, blankAnnotations
    let p2 = render_yaml(
        r#"
type: energy_profile
states:
  - {label: Reactivos, energy: 0}
  - {label: "ET1", energy: 60, ts: true}
  - {label: Intermediario, energy: 25}
  - {label: "ET2", energy: 90, ts: true}
  - {label: Productos, energy: 15}
showRateDetermining: true
showEnergies: true
"#,
        true,
    )
    .unwrap();
    let t_p2 = texto_plano(&p2);
    assert!(
        t_p2.contains("Ea1=60kJ/mol")
            && t_p2.contains("Ea2=65kJ/mol")
            && t_p2.contains("etapa2:determinante")
    );
    let solo_dh = render_yaml(
            "type: energy_profile\nannotations: [dH]\nstates:\n  - {label: R, energy: 50}\n  - {label: ET, energy: 90, ts: true}\n  - {label: P, energy: 10}",
            false,
        )
        .unwrap();
    assert!(!extraer_texto_svg(&solo_dh).contains("Ea ="));
    let p_blank = render_yaml(
            "type: energy_profile\nblankAnnotations: true\nstates:\n  - {energy: 0}\n  - {energy: 60, ts: true}\n  - {energy: 25}\n  - {energy: 90, ts: true}\n  - {energy: 15}",
            true,
        )
        .unwrap();
    let t_pb = texto_plano(&p_blank);
    assert!(t_pb.contains("Ea1=") && t_pb.contains("ΔH=") && !t_pb.contains("60kJ/mol"));

    // galvanic_cell: n distinto, Pt, showIons false, 1 conc, concentración E0=0
    let n_dist = render_yaml(
        r#"
type: galvanic_cell
halfCells:
  - {couple: "Ag^+/Ag", E0: 0.80, n: 1, conc: 0.1}
  - {couple: "Cu^2+/Cu", E0: 0.34, n: 2, conc: 1}
saltBridge: {name: NaCl, cation: "Na^+", anion: "Cl^-"}
"#,
        true,
    )
    .unwrap();
    let t_nd = texto_plano(&n_dist);
    assert!(
        t_nd.contains("E°=0,46V") && t_nd.contains("0,401V") && t_nd.contains("puentesalino(NaCl)")
    );
    let pt = render_yaml(
        r#"
type: galvanic_cell
anode: {couple: "H^+/H2", E0: 0.0, n: 2, electrode: Pt, solution: "HCl 1 M"}
cathode: {couple: "Fe^3+/Fe^2+", E0: 0.77, n: 1, electrode: Pt, solution: "Fe^3+/Fe^2+ 1 M"}
"#,
        true,
    )
    .unwrap();
    assert!(texto_plano(&pt).contains("Pt(s)|H+(1M)||Fe3+(1M)|Pt(s)"));
    let conc_cell = render_yaml(
            "type: galvanic_cell\nhalfCells:\n  - {couple: \"Cu^2+/Cu\", E0: 0.34, conc: 0.01}\n  - {couple: \"Cu^2+/Cu\", E0: 0.34, conc: 1}",
            true,
        )
        .unwrap();
    let t_cc = texto_plano(&conc_cell);
    assert!(t_cc.contains("E°=0,00V") && t_cc.contains("0,059V"));
    let una_conc = render_yaml(
            "type: galvanic_cell\nshowIons: false\nshowNotation: false\nhalfCells:\n  - {couple: \"Zn^2+/Zn\", E0: -0.76, conc: 0.1}\n  - {couple: \"Cu^2+/Cu\", E0: 0.34}",
            true,
        )
        .unwrap();
    assert!(
        !extraer_texto_svg(&una_conc).contains("Nernst")
            && !extraer_texto_svg(&una_conc).contains("Notación:")
    );

    // unit_cell: sc, cscl custom, blank selectivo, solo a
    let sc = render_yaml("type: unit_cell\nlattice: sc\nelement: Po", true).unwrap();
    assert!(texto_plano(&sc).contains("8×1/8=1") && extraer_texto_svg(&sc).contains("52,4 %"));
    let cscl = render_yaml(
        "type: unit_cell\nlattice: cscl\nspecies: [\"Br^-\", \"Cs^+\"]",
        true,
    )
    .unwrap();
    assert!(texto_plano(&cscl).contains("Br−:") && texto_plano(&cscl).contains("Cs+:"));
    let sel = render_yaml(
        "type: unit_cell\nlattice: fcc\nelement: Ag\nblank: [packing, z]",
        true,
    )
    .unwrap();
    let t_sel = extraer_texto_svg(&sel);
    assert!(
        t_sel.contains("Número de coordinación = 12")
            && !t_sel.contains("74 %")
            && !t_sel.contains("8 × 1/8")
    );
    let solo_a = render_yaml(
        "type: unit_cell\nlattice: fcc\nelement: Al\na: 405\ninkSaver: true",
        false,
    )
    .unwrap();
    assert!(!extraer_texto_svg(&solo_a).contains("ρ =") && !solo_a.contains("#1d4ed8"));
}

#[test]
fn regresion_extremos_finitos_y_reaction_width() {
    let reg = registro_m1b1();
    let payloads: &[(&str, &str)] = &[
        (
            "mol_bondLength_1e308",
            r#"{"type":"molecule","bondLength":1e308,"atoms":[{"id":"a","el":"C","at":[1,1]},{"id":"b","el":"O","at":[2,2]}],"bonds":[["a","b"]]}"#,
        ),
        (
            "mol_bondLength_1e308_ring",
            r#"{"type":"molecule","bondLength":1e308,"rings":[{"size":6,"center":[1,1],"aromatic":true,"kekule":true}]}"#,
        ),
        (
            "mol_at_1e308",
            r#"{"type":"molecule","atoms":[{"id":"a","el":"C","at":[1e308,-1e308]},{"id":"b","el":"O","at":[-1e308,1e308]}],"bonds":[["a","b"]]}"#,
        ),
        (
            "mol_length_1e308",
            r#"{"type":"molecule","atoms":[{"id":"a","el":"C","at":[0,0]},{"id":"b","el":"O","from":"a","angle":45,"length":1e308}]}"#,
        ),
        (
            "mol_arrows_bend_1e308",
            r#"{"type":"molecule","atoms":[{"id":"a","el":"C","at":[0,0]},{"id":"b","el":"N","at":[1,0]}],"arrows":[{"from":"a","to":"b","bend":1e308,"half":true}]}"#,
        ),
        (
            "rxn_steps_mol_1e308",
            r#"{"type":"reaction","steps":[{"atoms":[{"id":"a","el":"C","at":[1e308,0]}]}]}"#,
        ),
        (
            "rxn_blank_neg5",
            r#"{"type":"reaction","steps":["A",{"arrow":"->"},{"blank":true,"width":-5}]}"#,
        ),
        (
            "ep_1e308_sym",
            r#"{"type":"energy_profile","states":[{"label":"R","energy":-1e308},{"label":"TS","energy":1e308,"ts":true},{"label":"P","energy":0}],"showEnergies":true}"#,
        ),
        (
            "gc_conc_1e_100",
            r#"{"type":"galvanic_cell","halfCells":[{"couple":"A+/A","E0":0.0,"n":1,"conc":1e-100},{"couple":"B+/B","E0":1.0,"n":100,"conc":1.0}]}"#,
        ),
        (
            "gc_conc_1e300_pow",
            r#"{"type":"galvanic_cell","halfCells":[{"couple":"A+/A","E0":0.0,"n":1,"conc":1e300},{"couple":"B+/B","E0":1.0,"n":100,"conc":1e300}]}"#,
        ),
        (
            "gc_conc_1e300_nan",
            r#"{"type":"galvanic_cell","halfCells":[{"couple":"A+/A","E0":0.0,"n":2,"conc":1e300},{"couple":"B+/B","E0":1.0,"n":3,"conc":1e300}]}"#,
        ),
        (
            "gc_e0_1e308",
            r#"{"type":"galvanic_cell","halfCells":[{"couple":"A+/A","E0":-1e308,"n":1},{"couple":"B+/B","E0":1e308,"n":1}],"showDeltaG":true}"#,
        ),
        (
            "uc_a_1e_100",
            r#"{"type":"unit_cell","lattice":"fcc","a":1e-100,"molarMass":63.5}"#,
        ),
        (
            "uc_m_1e308",
            r#"{"type":"unit_cell","lattice":"fcc","a":1.0,"molarMass":1e308}"#,
        ),
    ];

    for &(nombre, json) in payloads {
        let bloques = leer_bloques(json).expect(nombre);
        for tinta in [true, false] {
            match reg.renderizar(&bloques[0], tinta) {
                Ok(svg) => {
                    assert_svg_valido(&svg);
                    assert!(
                        !svg.contains(r#"width="-"#),
                        "{nombre} (tinta={tinta}) emitió width negativo: {svg}"
                    );
                }
                Err(e) => {
                    assert!(!e.0.is_empty(), "{nombre} devolvió error vacío");
                }
            }
        }
    }

    // Casos adicionales de borde: reaction blank.width <= 0, maxWidth <= 0, molecule bondLength=1 at=±1e308, energy_profile span overflow
    for &(nombre, json) in &[
        (
            "rxn_blank_zero",
            r#"{"type":"reaction","steps":[{"blank":true,"width":0}]}"#,
        ),
        (
            "rxn_blank_neg_zero",
            r#"{"type":"reaction","steps":[{"blank":true,"width":-0.0}]}"#,
        ),
        (
            "rxn_maxwidth_neg",
            r#"{"type":"reaction","maxWidth":-10,"steps":["A"]}"#,
        ),
        (
            "rxn_maxwidth_zero",
            r#"{"type":"reaction","maxWidth":0,"steps":["A"]}"#,
        ),
        (
            "mol_at_1e308_unit_bond",
            r#"{"type":"molecule","bondLength":1,"atoms":[{"id":"a","el":"C","at":[1e308,-1e308]},{"id":"b","el":"O","at":[-1e308,1e308]}],"bonds":[["a","b"]]}"#,
        ),
        (
            "ep_span_overflow",
            r#"{"type":"energy_profile","states":[{"label":"R","energy":-0.8e308},{"label":"P","energy":0.8e308}]}"#,
        ),
    ] {
        let bloques = leer_bloques(json).expect(nombre);
        let res = reg.renderizar(&bloques[0], true);
        assert!(
            res.is_err(),
            "{nombre} debería rechazarse con ErrorDiagrama, devolvió: {res:?}"
        );
    }

    // Tier 5 (H1, H2, H3): cota de átomos, coordenadas 1e305, y rings con ids duplicados
    let muchos_atomos: Vec<serde_json::Value> = (0..300)
        .map(|i| serde_json::json!({"id": format!("a{i}"), "el": "C", "at": [i, 0]}))
        .collect();
    let err_atoms = reg
        .renderizar(
            serde_json::json!({"type": "molecule", "atoms": muchos_atomos})
                .as_object()
                .unwrap(),
            true,
        )
        .unwrap_err()
        .to_string();
    assert!(err_atoms.contains("256"), "{err_atoms}");

    let err_1e305 = reg
        .renderizar(
            serde_json::json!({
                "type": "molecule",
                "atoms": [
                    {"id": "a", "el": "C", "at": [1e305, 0]},
                    {"id": "b", "el": "O", "at": [1.01e305, 0]}
                ],
                "bonds": [["a", "b"]]
            })
            .as_object()
            .unwrap(),
            true,
        )
        .unwrap_err()
        .to_string();
    assert!(err_1e305.contains("fuera de rango"), "{err_1e305}");

    let err_dup = reg
            .renderizar(
                serde_json::json!({"type": "molecule", "rings": [{"size": 4, "ids": ["a", "a", "b", "c"]}]}).as_object().unwrap(),
                true,
            )
            .unwrap_err()
            .to_string();
    assert!(err_dup.contains("duplicado"), "{err_dup}");

    // F3: fontSize extremo o fuera de (0, 200]
    for bad_fs in [1e305, 200.1, 0.0, -5.0] {
        let res = reg.renderizar(
                serde_json::json!({"type": "molecule", "fontSize": bad_fs, "atoms": [{"id": "a", "el": "C", "at": [1, 0]}]})
                    .as_object()
                    .unwrap(),
                true,
            );
        assert!(res.is_err(), "fontSize={bad_fs} debía rechazarse");
    }
    let svg_fs_max = reg
            .renderizar(
                serde_json::json!({"type": "molecule", "fontSize": 200.0, "atoms": [{"id": "a", "el": "C", "at": [1, 0]}]})
                    .as_object()
                    .unwrap(),
                true,
            )
            .unwrap();
    assert_svg_valido(&svg_fs_max);
}

#[test]
fn solver_perfil_energia_resuelve_delta_h_y_ea_sin_svg() {
    let b = serde_json::json!({
        "type": "energy_profile",
        "states": [
            {"label": "A + B", "energy": 40.0},
            {"label": "TS", "energy": 115.0, "kind": "ts"},
            {"label": "C + D", "energy": 10.0}
        ],
        "catalyzed": [
            {"label": "A + B", "energy": 40.0},
            {"label": "TS*", "energy": 85.0, "kind": "ts"},
            {"label": "C + D", "energy": 10.0}
        ]
    });
    let m = resolver_perfil_energia(b.as_object().unwrap()).unwrap();
    assert!((m.delta_h - (-30.0)).abs() < 1e-9);
    assert!((m.ea.unwrap() - 75.0).abs() < 1e-9);
    assert!((m.ea_catal.unwrap() - 45.0).abs() < 1e-9);
    assert_eq!(m.lo, 10.0);
    assert_eq!(m.hi, 115.0);
}

#[test]
fn solver_vsepr_resuelve_geometria_e_hibridacion_sin_svg() {
    let b = serde_json::json!({
        "type": "vsepr",
        "central": "N",
        "ligands": ["H", "H", "H"],
        "lonePairs": 1
    });
    let m = resolver_vsepr(b.as_object().unwrap()).unwrap();
    assert_eq!(m.central, "N");
    assert_eq!(m.geom.axe, "AX3E");
    assert_eq!(m.geom.hibridacion, "sp³");
    assert_eq!(m.geom.pares_libres.len(), 1);
}
