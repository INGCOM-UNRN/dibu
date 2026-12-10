use super::*;
use dibu_core::leer_bloques;

fn registro_m1b2() -> Registro {
    let mut reg = Registro::new();
    registrar(&mut reg);
    reg
}

fn render_yaml(yaml: &str, tinta: bool) -> Result<String, ErrorDiagrama> {
    let reg = registro_m1b2();
    let bloques = leer_bloques(yaml)?;
    reg.renderizar(&bloques[0], tinta)
}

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
    assert!(
        !svg.contains(r#"width="-"#) && !svg.contains(r#"height="-"#),
        "contiene width/height negativo: {svg}"
    );
}

#[test]
fn registra_los_6_tipos_exactos() {
    let reg = registro_m1b2();
    assert_eq!(
        reg.tipos(),
        vec![
            "heating_curve",
            "kinetics",
            "phase_diagram",
            "speciation",
            "spectrum",
            "titration",
        ]
    );
}

#[test]
fn fixtures_cartesianos_ambas_paletas_validos() {
    let yaml = include_str!("../../../../../fixtures/diagramas_quimica.yaml");
    let bloques = leer_bloques(yaml).unwrap();
    let reg = registro_m1b2();
    let cartesianos: Vec<&Bloque> = bloques
        .iter()
        .filter(|b| {
            b.get("type")
                .and_then(Value::as_str)
                .is_some_and(|t| reg.contiene(t))
        })
        .collect();
    assert_eq!(
        cartesianos.len(),
        23,
        "se esperaban 23 bloques de los 6 tipos cartesianos en fixtures/diagramas_quimica.yaml"
    );
    for b in cartesianos {
        for tinta in [true, false] {
            let svg = reg.renderizar(b, tinta).unwrap();
            assert_svg_valido(&svg);
        }
    }
}

#[test]
fn titration_casos_validos_indicador_invertido_blank_y_errores() {
    // Ácido débil con indicador y pH inicial
    let acetico = render_yaml(
        r#"
type: titration
title: CH3COOH 0,1 M con NaOH 0,1 M
analyte: {kind: weak_acid, pKa: 4.76, conc: 0.1, volume: 25}
titrant: {conc: 0.1, name: NaOH}
indicator: {name: fenolftaleína, range: [8.2, 10]}
annotations: [equivalence, half, initial]
"#,
        true,
    )
    .unwrap();
    assert_svg_valido(&acetico);
    let plano = texto_plano(&acetico);
    assert!(plano.contains("Veq=25mL"));
    assert!(plano.contains("pH=8,73"));
    assert!(plano.contains("pH=pKa=4,76"));
    assert!(plano.contains("pHinicial=2,88"));
    assert!(extraer_texto_svg(&acetico).contains("fenolftaleína (8,2–10,0)"));

    // Triprótico H3PO4
    let h3po4 = render_yaml(
        r#"
type: titration
analyte: {kind: weak_acid, pKa: [2.15, 7.2, 12.35], conc: 0.1, volume: 20}
titrant: {conc: 0.1}
"#,
        false,
    )
    .unwrap();
    assert_svg_valido(&h3po4);
    assert!(h3po4.contains("#1d4ed8"));
    let p_h3 = texto_plano(&h3po4);
    assert!(p_h3.contains("Veq1=20mL") && p_h3.contains("Veq2=40mL") && !p_h3.contains("Veq3"));

    // Base débil con pKb, blankAnnotations y rango de indicador invertido
    let nh3 = render_yaml(
        r#"
type: titration
analyte: {kind: weak_base, pKb: 4.75, conc: 0.1, volume: 25}
titrant: {conc: 0.1, name: HCl}
indicator: {range: [10, 8.2]}
annotations: [equivalence, half, initial]
blankAnnotations: true
"#,
        true,
    )
    .unwrap();
    assert_svg_valido(&nh3);
    let t_nh3 = extraer_texto_svg(&nh3);
    assert!(t_nh3.contains("Veq = 25 mL") || texto_plano(&nh3).contains("Veq=25mL"));
    assert!(!t_nh3.contains("5,28") && !t_nh3.contains("9,25") && !t_nh3.contains("11,12"));

    // annotations: [] -> sin anotaciones; data experimentales; vMax chico
    let vacio = render_yaml(
        r#"
type: titration
analyte: {kind: strong_acid, conc: 0.1, volume: 25}
data: [[0, 1.0], [25, 7.0]]
annotations: []
vMax: 10
"#,
        true,
    )
    .unwrap();
    assert_svg_valido(&vacio);
    assert!(vacio.contains("<circle"));
    assert!(!texto_plano(&vacio).contains("Veq"));

    // Errores
    assert!(render_yaml("type: titration", true)
        .unwrap_err()
        .0
        .contains("'analyte' es"));
    assert!(render_yaml(
        "type: titration\nanalyte: {kind: weak_acid, conc: 0.1}",
        true
    )
    .unwrap_err()
    .0
    .contains("pKa"));
    assert!(render_yaml("type: titration\nanalyte: {kind: sal}", true)
        .unwrap_err()
        .0
        .contains("analyte.kind"));
    assert!(render_yaml(
        "type: titration\nanalyte: {kind: strong_acid}\ntitrant: invalid",
        true
    )
    .unwrap_err()
    .0
    .contains("'titrant' es"));
}

#[test]
fn speciation_casos_validos_desordenado_blank_y_errores() {
    let mono = render_yaml("type: speciation\npKa: 4.76", true).unwrap();
    assert_svg_valido(&mono);
    let tm = texto_plano(&mono);
    assert!(tm.contains("HA") && tm.contains("A−") && tm.contains("pKa=4,76"));

    let tri = render_yaml(
        r#"
type: speciation
title: Ácido fosfórico
pKa: [12.35, 2.15, 7.2]
species: ["H3PO4", "H2PO4^-", "HPO4^2-", "PO4^3-"]
"#,
        false,
    )
    .unwrap();
    assert_svg_valido(&tri);
    let tt = texto_plano(&tri);
    assert!(tt.contains("pKa1=2,15") && tt.contains("pKa2=7,20") && tt.contains("pKa3=12,35"));

    let blank = render_yaml(
        r#"
type: speciation
pKa: [6.35, 10.33]
blankSpecies: true
blankPKa: true
"#,
        true,
    )
    .unwrap();
    assert_svg_valido(&blank);
    assert!(!extraer_texto_svg(&blank).contains("6,35"));
    assert!(!extraer_texto_svg(&blank).contains("H2A"));

    assert!(render_yaml("type: speciation", true)
        .unwrap_err()
        .0
        .contains("falta pKa"));
    assert!(render_yaml("type: speciation\npKa: []", true)
        .unwrap_err()
        .0
        .contains("falta pKa"));
    assert!(
        render_yaml("type: speciation\npKa: [2, 7]\nspecies: [A, B]", true)
            .unwrap_err()
            .0
            .contains("3 especies")
    );
}

#[test]
fn kinetics_modelos_lineal_arrhenius_bordes_y_errores() {
    let ord1 = render_yaml(
        r#"
type: kinetics
order: 1
k: 0.1
A0: 1
annotations: [halfLife]
showProduct: true
"#,
        true,
    )
    .unwrap();
    assert_svg_valido(&ord1);
    let t1 = texto_plano(&ord1);
    assert!(t1.contains("[A]") && t1.contains("[P]") && t1.contains("t½=6,93"));

    let comp = render_yaml(
        r#"
type: kinetics
curves:
  - {order: 0, k: 0.05, A0: 1}
  - {order: 1, k: 0.1, A0: 1}
  - {order: 2, k: 0.2, A0: 1}
tEnd: 30
"#,
        false,
    )
    .unwrap();
    assert_svg_valido(&comp);
    let tc = extraer_texto_svg(&comp);
    assert!(tc.contains("orden 0") && tc.contains("orden 1") && tc.contains("orden 2"));

    let lin0 = render_yaml(
        "type: kinetics\norder: 0\nk: 0.2\nA0: 1\ntEnd: 10\nplot: linear",
        true,
    )
    .unwrap();
    assert_svg_valido(&lin0);
    assert!(texto_plano(&lin0).contains("pendiente=-0,2"));

    let lin2 = render_yaml(
        "type: kinetics\norder: 2\nk: 0.5\nA0: 0.8\nplot: linear",
        true,
    )
    .unwrap();
    assert_svg_valido(&lin2);
    assert!(texto_plano(&lin2).contains("pendiente=0,5"));

    // Degenerado linear: k altísimo -> ts filtrado/underflow pero no NaN/div0 gracias a margen=1.0
    let lin_deg = render_yaml(
        "type: kinetics\norder: 1\nk: 1e100\nA0: 1\nplot: linear",
        true,
    )
    .unwrap();
    assert_svg_valido(&lin_deg);

    let cons = render_yaml(
        "type: kinetics\nmodel: consecutive\nk1: 0.4\nk2: 0.4\nblankAnnotations: true",
        false,
    )
    .unwrap();
    assert_svg_valido(&cons);
    assert!(texto_plano(&cons).contains("tmáx="));

    let rev = render_yaml("type: kinetics\nmodel: reversible\nkf: 0.3\nkb: 0.1", true).unwrap();
    assert_svg_valido(&rev);
    assert!(texto_plano(&rev).contains("K=kf/kb=3"));

    let arr = render_yaml(
        "type: kinetics\nplot: arrhenius\nEa: 75\nA: 1.0e+12\nT: [290, 360]",
        false,
    )
    .unwrap();
    assert_svg_valido(&arr);
    assert!(texto_plano(&arr).contains("−9020K"));

    // Errores y dominios degenerados
    assert!(render_yaml("type: kinetics\norder: 3", true)
        .unwrap_err()
        .0
        .contains("orden 3"));
    assert!(render_yaml("type: kinetics\nmodel: foo", true)
        .unwrap_err()
        .0
        .contains("simple, consecutive o reversible"));
    assert!(render_yaml(
        "type: kinetics\nplot: linear\ncurves:\n  - {order: 1, k: 0.1}\n  - {order: 2, k: 0.2}",
        true
    )
    .unwrap_err()
    .0
    .contains("una sola curva"));
    assert!(render_yaml("type: kinetics\nplot: arrhenius\nT: [300, 300]", true).is_err());
    assert!(render_yaml("type: kinetics\nplot: arrhenius\nT: [0, 300]", true).is_err());
    assert!(render_yaml("type: kinetics\nk: 0", true).is_err());
}

#[test]
fn phase_diagram_single_log_eutectic_y_errores() {
    let agua = render_yaml(
        r#"
type: phase_diagram
substance: water
points:
  - {T: 300, P: 0.01, label: X}
"#,
        true,
    )
    .unwrap();
    assert_svg_valido(&agua);
    let ta = extraer_texto_svg(&agua);
    assert!(ta.contains("Punto triple") && ta.contains("Teb = 373,1 K") && ta.contains('X'));

    let co2 = render_yaml(
        "type: phase_diagram\nsubstance: co2\nscale: log\nblankRegions: true\nblankPoints: true",
        false,
    )
    .unwrap();
    assert_svg_valido(&co2);
    assert!(!extraer_texto_svg(&co2).contains("Sólido"));
    assert!(extraer_texto_svg(&co2).contains("log₁₀ P (atm)"));

    let eut = render_yaml(
        r#"
type: phase_diagram
kind: eutectic
components: [Pb, Sn]
meltingA: 327
meltingB: 232
eutectic: [61.9, 183]
cooling: 30
"#,
        true,
    )
    .unwrap();
    assert_svg_valido(&eut);
    let te = texto_plano(&eut);
    assert!(te.contains("E=61,9%,183°C") && te.contains("Tliq=270°C"));

    // Errores
    assert!(
        render_yaml("type: phase_diagram\nsubstance: mercurio", true)
            .unwrap_err()
            .0
            .contains("sustancia")
    );
    assert!(render_yaml(
        "type: phase_diagram\ntriple: [300, 1]\ncritical: [200, 50]",
        true
    )
    .unwrap_err()
    .0
    .contains("crítico"));
    assert!(render_yaml(
        "type: phase_diagram\ntriple: [200, 1]\ncritical: [400, 50]\nmeltingSlope: 0",
        true
    )
    .unwrap_err()
    .0
    .contains("meltingSlope no puede ser 0"));
    assert!(
        render_yaml("type: phase_diagram\nkind: eutectic\nmeltingA: 300", true)
            .unwrap_err()
            .0
            .contains("eutéctico")
    );
    assert!(render_yaml(
        "type: phase_diagram\nkind: eutectic\nmeltingA: 327\nmeltingB: 232\neutectic: [60, 250]",
        true
    )
    .unwrap_err()
    .0
    .contains("por debajo"));
    assert!(render_yaml(
        "type: phase_diagram\nsubstance: water\npoints:\n  - {T: 300}",
        true
    )
    .unwrap_err()
    .0
    .contains("points[0]"));
    assert!(render_yaml(
        "type: phase_diagram\nsubstance: water\npoints:\n  - {T: 300, P: 0}",
        true
    )
    .is_err());
}

#[test]
fn heating_curve_tramos_bordes_y_errores() {
    let cinco = render_yaml(
        "type: heating_curve\nsubstance: water\nmass: 100\nfrom: -20\nto: 120",
        true,
    )
    .unwrap();
    assert_svg_valido(&cinco);
    let t5 = texto_plano(&cinco);
    assert!(t5.contains("sólido") && t5.contains("fusión") && t5.contains("Qtotal=309,1kJ"));

    let borde = render_yaml(
        "type: heating_curve\nsubstance: water\nmass: 100\nfrom: 0\nto: 100",
        false,
    )
    .unwrap();
    assert_svg_valido(&borde);
    let tb = texto_plano(&borde);
    assert!(tb.contains("Qtotal=75,2kJ") && !tb.contains("sólido"));

    let blank = render_yaml(
            "type: heating_curve\nsubstance: water\nfrom: -10\nto: 110\nblankHeat: true\nblankPhases: true",
            true,
        )
        .unwrap();
    assert_svg_valido(&blank);
    assert!(!extraer_texto_svg(&blank).contains("sólido"));

    assert!(render_yaml("type: heating_curve\nfrom: 50\nto: 10", true)
        .unwrap_err()
        .0
        .contains("from < to"));
    assert!(
        render_yaml("type: heating_curve\nmelting: 120\nboiling: 100", true)
            .unwrap_err()
            .0
            .contains("melting < boiling")
    );
    assert!(render_yaml("type: heating_curve\nsubstance: benceno", true)
        .unwrap_err()
        .0
        .contains("faltan datos"));
    assert!(render_yaml("type: heating_curve\nmass: 0", true)
        .unwrap_err()
        .0
        .contains("positivo"));
    assert!(render_yaml(
        "type: heating_curve\nsubstance: water\nfrom: 20\nto: 80\ncpLiquid: 0",
        true
    )
    .is_err());
}

#[test]
fn spectrum_todos_los_modos_limites_y_errores() {
    let ir = render_yaml(
        r#"
type: spectrum
kind: ir
peaks:
  - {at: 3000, depth: 0.75, broad: true, width: 500, label: "O–H"}
  - {at: 1710, depth: 0.85, label: "C=O"}
"#,
        true,
    )
    .unwrap();
    assert_svg_valido(&ir);
    assert!(extraer_texto_svg(&ir).contains("O–H"));

    let nmr = render_yaml(
        r#"
type: spectrum
kind: nmr
tms: true
MHz: 600
signals:
  - {shift: 1.22, integration: 3, neighbors: 2, J: 7, label: "a"}
  - {shift: 13.5, multiplicity: sept, integration: 1, label: "b"}
"#,
        false,
    )
    .unwrap();
    assert_svg_valido(&nmr);
    let tn = extraer_texto_svg(&nmr);
    assert!(tn.contains("600 MHz") && tn.contains("TMS") && tn.contains("a 3H"));

    let c13 = render_yaml(
        "type: spectrum\nkind: c13\nsignals:\n  - {shift: 171, label: \"C=O\"}",
        true,
    )
    .unwrap();
    assert_svg_valido(&c13);
    assert!(extraer_texto_svg(&c13).contains("RMN de ¹³C"));

    let uv = render_yaml(
            "type: spectrum\nkind: uv\nbands:\n  - {at: 254, absorbance: 0.9, width: 18}\nblankLabels: true",
            true,
        )
        .unwrap();
    assert_svg_valido(&uv);
    assert!(!extraer_texto_svg(&uv).contains("λmáx"));

    let ms = render_yaml(
        "type: spectrum\nkind: ms\npeaks:\n  - {mz: 31, intensity: 100, label: \"pico base\"}",
        true,
    )
    .unwrap();
    assert_svg_valido(&ms);
    assert!(extraer_texto_svg(&ms).contains("31 pico base"));

    // Errores y guardrails obligatorios
    assert!(
        render_yaml("type: spectrum\nkind: raman\npeaks:\n  - {at: 1}", true)
            .unwrap_err()
            .0
            .contains("kind 'raman'")
    );
    assert!(render_yaml(
        "type: spectrum\nkind: nmr\nsignals:\n  - {shift: 1, multiplicity: x}",
        true
    )
    .unwrap_err()
    .0
    .contains("multiplicidad"));
    assert!(render_yaml("type: spectrum\nkind: ir\npeaks: []", true)
        .unwrap_err()
        .0
        .contains("falta peaks"));
    assert!(render_yaml("type: spectrum\nkind: ms\npeaks: [31]", true)
        .unwrap_err()
        .0
        .contains("un diccionario"));

    // Guardrails: neighbors negativo/gigante, MHz<=0, width=0, range degenerado, max_mz<=0, tope<=0, NaN
    assert!(render_yaml(
        "type: spectrum\nkind: nmr\nsignals:\n  - {shift: 1, neighbors: -1}",
        true
    )
    .is_err());
    assert!(render_yaml(
        "type: spectrum\nkind: nmr\nsignals:\n  - {shift: 1, neighbors: 100000}",
        true
    )
    .is_err());
    assert!(render_yaml(
        "type: spectrum\nkind: nmr\nMHz: 0\nsignals:\n  - {shift: 1}",
        true
    )
    .is_err());
    assert!(render_yaml(
        "type: spectrum\nkind: nmr\nsignals:\n  - {shift: 1, integration: 0}",
        true
    )
    .is_err());
    assert!(render_yaml(
        "type: spectrum\nkind: ir\npeaks:\n  - {at: 1700, width: 0}",
        true
    )
    .is_err());
    assert!(render_yaml(
        "type: spectrum\nkind: ir\nrange: [500, 500]\npeaks:\n  - {at: 500}",
        true
    )
    .is_err());
    assert!(render_yaml(
        "type: spectrum\nkind: uv\nbands:\n  - {at: 254, absorbance: 0}",
        true
    )
    .is_err());
    assert!(render_yaml(
        "type: spectrum\nkind: ms\npeaks:\n  - {mz: 0, intensity: 100}",
        true
    )
    .is_err());
    assert!(render_yaml(
        "type: spectrum\nkind: ms\npeaks:\n  - {mz: 31, intensity: 0}",
        true
    )
    .is_err());
    assert!(render_yaml("type: spectrum\nkind: ir\npeaks:\n  - {at: .nan}", true).is_err());

    // Variantes adicionales: strong_base, carbonato diprótico con data, extremos finitos 1e308
    let sb = render_yaml(
        r#"
type: titration
analyte: {kind: strong_base, conc: 0.1, volume: 25}
titrant: {conc: 0.1, name: HCl}
annotations: [equivalence, initial]
"#,
        true,
    )
    .unwrap();
    assert_svg_valido(&sb);
    let t_sb = texto_plano(&sb);
    assert!(
        t_sb.contains("pHinicial=13,00") && t_sb.contains("Veq=25mL") && t_sb.contains("pH=7,00")
    );

    let carb = render_yaml(
        r#"
type: titration
analyte: {kind: weak_base, pKa: [6.35, 10.33], charge: -2, conc: 0.1, volume: 25}
titrant: {conc: 0.1, name: HCl}
data: [[0, 11.6], [25, 8.3]]
annotations: [equivalence, half, initial]
"#,
        false,
    )
    .unwrap();
    assert_svg_valido(&carb);
    assert!(texto_plano(&carb).contains("pHinicial=11,65"));

    // Extremos numéricos sin NaN/Inf/panic
    assert!(render_yaml(
        "type: kinetics\nmodel: reversible\nkf: 1e308\nkb: 1e308",
        true
    )
    .is_err());
    assert!(render_yaml(
            "type: phase_diagram\nkind: eutectic\nmeltingA: 327\nmeltingB: 232\neutectic: [60, 180]\ncooling: 1e308",
            true
        )
        .is_err());
    let nmr_neg = render_yaml(
        "type: spectrum\nkind: nmr\nsignals:\n  - {shift: -1e308, label: x}",
        true,
    )
    .unwrap();
    assert_svg_valido(&nmr_neg);
}

#[test]
fn regresion_extremos_finitos_sin_nan_ni_inf() {
    let casos = [
            // Finding 1: spectrum ir y uv con range overflow
            "type: spectrum\nkind: ir\nrange: [1e308, -1e308]\npeaks:\n  - {at: 1700}",
            "type: spectrum\nkind: uv\nrange: [1e308, -1e308]\nbands:\n  - {at: 254}",
            "type: spectrum\nkind: ir\nrange: [1e300, 2e300]\npeaks:\n  - {at: 1700}",
            // Finding 2: spectrum ms extremos y negativos
            "type: spectrum\nkind: ms\npeaks:\n  - {mz: 10, intensity: 100}\n  - {mz: 20, intensity: -1e308}",
            "type: spectrum\nkind: ms\npeaks:\n  - {mz: 10, intensity: 100}\n  - {mz: -1e308, intensity: 50}",
            "type: spectrum\nkind: ms\npeaks:\n  - {mz: 10, intensity: 1e307}",
            "type: spectrum\nkind: ms\npeaks:\n  - {mz: 1e300, intensity: 100}",
            // Finding 3: titration indicator.range extremo
            "type: titration\nanalyte: {kind: strong_acid}\nindicator: {range: [0, 1e308]}",
            "type: titration\nanalyte: {kind: strong_acid}\nindicator: {range: [0, 1e307]}",
            "type: titration\nanalyte: {kind: strong_acid}\nindicator: {range: [-1e307, 1e307]}",
            "type: titration\nanalyte: {kind: strong_acid}\nvMax: 1e307",
            // Finding 4: speciation pKa extremo
            "type: speciation\npKa: 1e307",
            "type: speciation\npKa: -1e307",
            // Finding 5: heating_curve, arrhenius, eutectic cooling extremos
            "type: heating_curve\nsubstance: water\nmass: 1e-305\nfrom: -8e307\nto: 8e307",
            "type: heating_curve\nsubstance: water\nmass: 1e-305\nfrom: 1e300\nto: 2e300",
            "type: kinetics\nplot: arrhenius\nEa: 1e305\nA: 1e10\nT: [0.08, 1000]",
            "type: kinetics\nplot: arrhenius\nEa: 1e304\nA: 1e10\nT: [1, 2]",
            "type: phase_diagram\nkind: eutectic\nmeltingA: 327\nmeltingB: 232\neutectic: [61.9, 183]\ncooling: 1e155",
            "type: phase_diagram\nkind: eutectic\nmeltingA: 327\nmeltingB: 232\neutectic: [61.9, 183]\ncooling: -1e308",
            "type: spectrum\nkind: nmr\nsignals:\n  - {shift: 1e300, label: x}",
        ];
    for (idx, yaml) in casos.iter().enumerate() {
        match render_yaml(yaml, true) {
            Ok(svg) => assert_svg_valido(&svg),
            Err(e) => assert!(!e.0.is_empty(), "caso {idx} devolvió error vacío: {yaml}"),
        }
    }

    // Verificar que titration preserva rangos válidos fuera de [0, 14] como [-1, 15]
    let ind_valido = render_yaml(
        "type: titration\nanalyte: {kind: strong_acid}\nindicator: {name: amplio, range: [-1, 15]}",
        true,
    )
    .unwrap();
    assert_svg_valido(&ind_valido);
    assert!(
        extraer_texto_svg(&ind_valido).contains("amplio (−1,0–15,0)")
            || extraer_texto_svg(&ind_valido).contains("amplio (-1,0–15,0)")
    );

    // Verificar que spectrum ms con intensity: 1e307 único devuelve SVG válido (sin overflow 100*intensity)
    let ms_grande = render_yaml(
        "type: spectrum\nkind: ms\npeaks:\n  - {mz: 10, intensity: 1e307}",
        true,
    )
    .unwrap();
    assert_svg_valido(&ms_grande);
}

#[test]
fn regresion_tier5_cotas_y_coordenadas_acotadas() {
    // H1 + H5.4: speciation y titration acotan cantidad de pKa (MAX_PKA = 20)
    let mut muchos_pka = String::from("type: speciation\npKa: [");
    for i in 0..100 {
        if i > 0 {
            muchos_pka.push_str(", ");
        }
        muchos_pka.push_str("4.0");
    }
    muchos_pka.push(']');
    assert!(render_yaml(&muchos_pka, true).is_err());

    let mut tit_pka = String::from("type: titration\nanalyte:\n  kind: weak_acid\n  pKa: [");
    for i in 0..30 {
        if i > 0 {
            tit_pka.push_str(", ");
        }
        tit_pka.push_str("4.0");
    }
    tit_pka.push(']');
    assert!(render_yaml(&tit_pka, true).is_err());

    // H2: speciation con pKa 1e300, spectrum.c13 con intensity < 0 o shift -1e300, phase_diagram points T=1e305
    assert!(render_yaml("type: speciation\npKa: [1e300]", true).is_err());
    assert!(render_yaml(
        "type: spectrum\nkind: c13\nsignals:\n  - {shift: 50, intensity: -1e300}",
        true
    )
    .is_err());
    let svg_c13_shift = render_yaml(
        "type: spectrum\nkind: c13\nsignals:\n  - {shift: -1e300, intensity: 0.5}",
        true,
    )
    .unwrap();
    assert_svg_valido(&svg_c13_shift);
    assert!(
        svg_c13_shift.len() < 10_000,
        "no debía emitir coordenadas gigantes"
    );
    assert!(render_yaml(
        "type: phase_diagram\nsubstance: water\npoints:\n  - {T: 1e305, P: 1.0, label: X}",
        true
    )
    .is_err());

    // H2 + H4: titration.data con [1e300, 7] y phase_diagram scale:log meltingSlope:1e-305 no emiten coords gigantes
    let svg_tit = render_yaml(
        "type: titration\nanalyte: {kind: weak_acid, pKa: 4.76}\ndata:\n  - [1e300, 7.0]",
        true,
    )
    .unwrap();
    assert_svg_valido(&svg_tit);
    assert!(!svg_tit.contains("<circle cx=\"1150000"), "{svg_tit}");

    let svg_pd = render_yaml(
        "type: phase_diagram\nsubstance: water\nscale: log\nmeltingSlope: 1e-305",
        true,
    )
    .unwrap();
    assert_svg_valido(&svg_pd);
    for parte in svg_pd.split(r#"<polyline points=""#).skip(1) {
        let pts = parte.split('"').next().unwrap_or("");
        for par in pts.split(' ') {
            let mut nums = par.split(',');
            let x = nums.next().unwrap().parse::<f64>().unwrap();
            let y = nums.next().unwrap().parse::<f64>().unwrap();
            assert!(
                x.abs() < 1e4 && y.abs() < 1e4,
                "coordenada fuera de cota: {x},{y}"
            );
        }
    }

    // F3: spectrum.ir at=1e308, titration indicator.range fuera/extremo, phase_diagram.cooling fuera de [0, 100]
    let svg_ir = render_yaml(
        "type: spectrum\nkind: ir\npeaks:\n  - {at: 1e308, label: X}",
        true,
    )
    .unwrap();
    assert_svg_valido(&svg_ir);
    assert!(!extraer_texto_svg(&svg_ir).contains('X'));
    assert!(
        svg_ir.len() < 25_000,
        "spectrum.ir demasiado largo: {}",
        svg_ir.len()
    );

    let svg_ind_out = render_yaml(
            "type: titration\nanalyte: {kind: weak_acid, pKa: 4.76}\nindicator: {name: X, range: [1e305, 1e305]}",
            true,
        )
        .unwrap();
    assert_svg_valido(&svg_ind_out);
    assert!(
        svg_ind_out.len() < 15_000,
        "indicator fuera de [0,14] emitió coords gigantes"
    );

    let svg_ind_wide = render_yaml(
            "type: titration\nanalyte: {kind: strong_acid}\nindicator: {name: X, range: [-1e307, 1e307]}",
            true,
        )
        .unwrap();
    assert_svg_valido(&svg_ind_wide);
    assert!(svg_ind_wide.len() < 15_000);

    for bad_cool in [-10_000_000_000.0, -0.1, 100.1, 1e155] {
        let y = format!(
                "type: phase_diagram\nkind: eutectic\nmeltingA: 800\nmeltingB: 600\neutectic: [40, 300]\ncooling: {bad_cool}"
            );
        assert!(
            render_yaml(&y, true).is_err(),
            "cooling={bad_cool} debía fallar"
        );
    }
    for good_cool in [0.0, 100.0] {
        let y = format!(
                "type: phase_diagram\nkind: eutectic\nmeltingA: 800\nmeltingB: 600\neutectic: [40, 300]\ncooling: {good_cool}"
            );
        let svg = render_yaml(&y, true).unwrap();
        assert_svg_valido(&svg);
    }
}
