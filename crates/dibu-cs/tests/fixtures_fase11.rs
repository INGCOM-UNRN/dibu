#![allow(clippy::unwrap_used)]

//! Los fixtures de la fase 11 (`fixtures/diagramas_cs_fase11.yaml`): claves que la referencia
//! de alucarD no implementa, así que no entran en la paridad de `diagramas_cs.yaml`.

use dibu_core::{leer_bloques, Registro};

const FIXTURES_FASE11: &str = include_str!("../../../fixtures/diagramas_cs.yaml");

fn render(id: &str) -> String {
    let mut reg = Registro::new();
    dibu_cs::registrar(&mut reg);
    let bloques = leer_bloques(FIXTURES_FASE11).unwrap();
    let b = bloques
        .iter()
        .find(|b| b.get("id").and_then(|v| v.as_str()) == Some(id))
        .unwrap_or_else(|| panic!("falta el fixture {id}"));
    reg.renderizar(b, true).unwrap()
}

#[test]
fn resaltado_marca_el_camino_del_ejemplo() {
    let svg = render("flowchart-resaltado-camino");
    assert_eq!(svg.matches("class=\"resaltado\"").count(), 7);
}

#[test]
fn blockly_no_tiene_conectores_y_rotula_en_python() {
    let svg = render("flowchart-blockly-hijitus");
    assert!(!svg.contains("data-arista") && !svg.contains("<line"));
    assert!(svg.contains(">while i &lt; n:<") && svg.contains(">try:<"));
}

fn render_yaml(yaml: &str) -> Result<String, dibu_core::ErrorDiagrama> {
    let mut reg = Registro::new();
    dibu_cs::registrar(&mut reg);
    let bloques = leer_bloques(yaml).unwrap();
    reg.renderizar(&bloques[0], true)
}

fn contar_poligonos_vertices(svg: &str, vertices: usize) -> usize {
    svg.split("<polygon points=\"")
        .skip(1)
        .filter(|frag| {
            let pts = &frag[..frag.find('"').unwrap()];
            pts.split_whitespace().count() == vertices
        })
        .count()
}

#[test]
fn for_blockly_usa_for_y_traduce_en_a_in() {
    let svg = render("flowchart-for-blockly");
    assert!(svg.contains(">for i in range(3):<"));
    assert!(svg.contains(">for i, letra in enumerate(p):<"));
    assert!(!svg.contains("while"));

    let svg_en = render_yaml(
        "type: flowchart\nstyle: blockly\nsteps:\n  - for: \"i en range(3)\"\n    do: [\"x = i\"]\n",
    )
    .unwrap();
    assert!(svg_en.contains(">for i in range(3):<"));
    assert!(!svg_en.contains("while"));
}

fn normalizar_sufijo(svg: &str) -> String {
    let mut out = svg.to_string();
    if let Some(pos) = out.find("flecha-main-") {
        let sufijo = out[pos + 12..pos + 20].to_string();
        out = out.replace(&sufijo, "XXXXXXXX");
    }
    out
}

#[test]
fn for_explicito_equivale_a_texto_en_ambos_estilos() {
    for estilo in ["", "style: blockly\n"] {
        let a = render_yaml(&format!(
            "type: flowchart\n{estilo}steps:\n  - for: \"i in xs\"\n    do: [\"f(i)\"]\n"
        ))
        .unwrap();
        let b = render_yaml(&format!(
            "type: flowchart\n{estilo}steps:\n  - for: {{var: i, in: \"xs\"}}\n    do: [\"f(i)\"]\n"
        ))
        .unwrap();
        let c = render_yaml(&format!(
            "type: flowchart\n{estilo}steps:\n  - for: {{var: i, en: \"xs\"}}\n    do: [\"f(i)\"]\n"
        ))
        .unwrap();
        assert_eq!(normalizar_sufijo(&a), normalizar_sufijo(&b));
        assert_eq!(normalizar_sufijo(&a), normalizar_sufijo(&c));
    }
}

#[test]
fn for_clasico_dibuja_hexagono_con_siguiente_y_termino() {
    let svg = render("flowchart-for-clasico");
    assert_eq!(
        contar_poligonos_vertices(&svg, 6),
        1,
        "debe haber un hexágono"
    );
    // El único polígono de 4 vértices es el paralelogramo de io ("mostrar total"), no un rombo.
    assert!(svg.contains(">para cada i en range(3)<"));
    assert!(svg.contains(">siguiente<"));
    assert!(svg.contains(">terminó<"));
    assert!(!svg.contains(">Sí<"));
    assert!(!svg.contains(">No<"));
}

#[test]
fn for_no_descomponible_conserva_rombo_clasico_y_rotula_for_en_blockly() {
    let svg_clasico = render("flowchart-for-pregunta-compat");
    assert_eq!(contar_poligonos_vertices(&svg_clasico, 6), 0);
    assert_eq!(contar_poligonos_vertices(&svg_clasico, 4), 1);
    assert!(svg_clasico.contains(">¿Queda un i en range(2)?<"));
    assert!(svg_clasico.contains(">Sí<") && svg_clasico.contains(">No<"));

    // Debe ser idéntico a un `while` con el mismo texto.
    let svg_while = render_yaml(
        "type: flowchart\ntitle: \"lazo for con pregunta manual (compatibilidad)\"\nsteps:\n  - while: \"¿Queda un i en range(2)?\"\n    do: [\"procesar(i)\"]\n",
    )
    .unwrap();
    assert_eq!(
        normalizar_sufijo(&svg_clasico),
        normalizar_sufijo(&svg_while)
    );

    let svg_blockly = render_yaml(
        "type: flowchart\nstyle: blockly\nsteps:\n  - for: \"¿Queda un i en range(2)?\"\n    do: [\"procesar(i)\"]\n",
    )
    .unwrap();
    assert!(svg_blockly.contains(">for ¿Queda un i en range(2)?:<"));
}

#[test]
fn for_blank_en_blockly_deja_espacios() {
    let svg = render_yaml(
        "type: flowchart\nstyle: blockly\nsteps:\n  - for: \"i in range(3)\"\n    blank: true\n    do: [\"f(i)\"]\n",
    )
    .unwrap();
    assert!(svg.contains(">for _____ in _____:<"));
}

#[test]
fn for_validaciones_de_forma_explicita_y_cuerpo() {
    let e_sin_do = render_yaml("type: flowchart\nsteps:\n  - for: \"i in xs\"\n").unwrap_err();
    assert!(e_sin_do.to_string().contains("no tiene cuerpo"));

    let e_sin_in = render_yaml("type: flowchart\nsteps:\n  - for: {var: i}\n    do: [\"f(i)\"]\n")
        .unwrap_err();
    assert!(e_sin_in.to_string().contains("falta 'in'"));

    let e_var_malo = render_yaml(
        "type: flowchart\nsteps:\n  - for: {var: \"123\", in: \"xs\"}\n    do: [\"f(i)\"]\n",
    )
    .unwrap_err();
    assert!(e_var_malo.to_string().contains("123"));

    let e_var_vacio = render_yaml(
        "type: flowchart\nsteps:\n  - for: {var: [], in: \"xs\"}\n    do: [\"f(i)\"]\n",
    )
    .unwrap_err();
    assert!(e_var_vacio.to_string().contains("var"));
}

#[test]
fn fase15_blank_var_y_blank_in_en_for() {
    let svg_var = render_yaml(
        "type: flowchart\nstyle: blockly\nsteps:\n  - for: \"i in range(3)\"\n    blankVar: true\n    do: [\"f(i)\"]\n",
    )
    .unwrap();
    assert!(svg_var.contains(">for _____ in range(3):<"));

    let svg_in = render_yaml(
        "type: flowchart\nstyle: blockly\nsteps:\n  - for: \"i in range(3)\"\n    blankIn: true\n    do: [\"f(i)\"]\n",
    )
    .unwrap();
    assert!(svg_in.contains(">for i in _____:<"));

    let svg_cl = render_yaml(
        "type: flowchart\nsteps:\n  - for: \"i in range(3)\"\n    blankVar: true\n    do: [\"f(i)\"]\n",
    )
    .unwrap();
    assert!(svg_cl.contains(">para cada _____ en range(3)<"));
}

#[test]
fn fase15_diagnosticos_no_fatales_en_flowchart() {
    let mut reg = Registro::new();
    dibu_cs::registrar(&mut reg);

    // 15.2a for no descomponible
    let b1 =
        &leer_bloques("type: flowchart\nsteps:\n  - for: \"¿Queda un i?\"\n    do: [\"f(i)\"]\n")
            .unwrap()[0];
    let (_svg, avisos1) = reg.renderizar_con_avisos(b1, true).unwrap();
    assert!(avisos1
        .iter()
        .any(|a| a.mensaje.contains("no descomponible")));

    // 15.2b paso inalcanzable tras salto
    let b2 = &leer_bloques(
        "type: flowchart\nsteps:\n  - while: \"c\"\n    do:\n      - {break: true}\n      - \"muerto()\"\n",
    )
    .unwrap()[0];
    let avisos2 = dibu_core::esquema::validar_bloque(&reg, b2);
    assert!(avisos2.iter().any(|a| a.mensaje.contains("inalcanzable")));

    // 15.4 highlight desconectado
    let b3 = &leer_bloques(
        "type: flowchart\nsteps:\n  - \"a = 1\"\n  - {step: \"b = 2\", highlight: true}\n",
    )
    .unwrap()[0];
    let avisos3 = dibu_core::esquema::validar_bloque(&reg, b3);
    assert!(avisos3.iter().any(|a| a.mensaje.contains("desconectado")));
}
