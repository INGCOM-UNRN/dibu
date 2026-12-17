//! Diagramas de matemática aplicada: señales y sistemas, probabilidad y circuitos eléctricos.

#![warn(clippy::missing_safety_doc)]

pub mod circuitos;
mod esquemas;
pub mod expr;
pub mod geometria;
pub mod probabilidad;
pub mod recta;
pub mod senales;
pub mod vectores;

use dibu_core::lectura::envolver;
use dibu_core::Registro;

macro_rules! registrar_tipos {
    ($reg:expr, $( $tipo:literal => $f:path ),* $(,)?) => {
        $( $reg.registrar($tipo, |c, b| envolver($tipo, $f(c, b))); )*
    };
}

pub fn registrar(reg: &mut Registro) {
    reg.en_dominio("math", |reg| {
        registrar_tipos!(reg,
            "signal" => senales::render_signal,
            "convolution" => senales::render_convolution,
            "fourier" => senales::render_fourier,
            "sampling" => senales::render_sampling,
            "distribution" => probabilidad::render_distribution,
            "venn" => probabilidad::render_venn,
            "number_line" => recta::render_number_line,
            "geometry" => geometria::render_geometry,
            "vector_2d" => vectores::render_vector_2d,
            "circuit" => circuitos::render_circuit,
            "phasor" => circuitos::render_phasor,
        );
        reg.registrar_esquemas(esquemas::ESQUEMAS);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use dibu_core::leer_bloques;

    fn reg() -> Registro {
        let mut r = Registro::new();
        registrar(&mut r);
        r
    }

    #[test]
    fn registra_los_11_tipos_en_dominio_math() {
        let r = reg();
        for t in [
            "signal",
            "convolution",
            "fourier",
            "sampling",
            "distribution",
            "venn",
            "number_line",
            "geometry",
            "vector_2d",
            "circuit",
            "phasor",
        ] {
            assert!(r.contiene(t), "falta alias {t}");
            assert!(r.contiene(&format!("math/{t}")), "falta math/{t}");
        }
    }

    #[test]
    fn expr_parsea_y_evalua_funciones_trigonometricas_y_potencias() {
        let e = expr::parsear("2*sin(pi*t/2) + t^2", "t").unwrap();
        assert!((expr::evaluar(&e, 1.0) - 3.0).abs() < 1e-9);
        assert!((expr::evaluar(&e, 0.0) - 0.0).abs() < 1e-9);
    }

    #[test]
    fn expr_rechaza_sintaxis_invalida_y_parentesis_desbalanceados() {
        assert!(expr::parsear("sin(t", "t").is_err());
        assert!(expr::parsear("2 + * 3", "t").is_err());
        assert!(expr::parsear("", "t").is_err());
    }

    #[test]
    fn expr_valor_si_parsea_prefijos_ingenieria() {
        assert!((expr::valor_si("4.7k").unwrap() - 4700.0).abs() < 1e-9);
        assert!((expr::valor_si("10u").unwrap() - 1e-5).abs() < 1e-12);
        assert!((expr::valor_si("2.2M").unwrap() - 2.2e6).abs() < 1e-3);
        assert!((expr::valor_si("100n").unwrap() - 1e-7).abs() < 1e-14);
        assert!(expr::valor_si("abc").is_none());
    }

    #[test]
    fn circuitos_impedancia_rlc_en_resonancia() {
        // f = 1/(2*pi*sqrt(L*C)), w = 1000 rad/s, L = 1 mH, C = 1 mF -> X_L = 1, X_C = -1
        let red = circuitos::Red::Serie(vec![
            circuitos::Red::Comp {
                tipo: 'R',
                nombre: "R1".into(),
                texto: "10".into(),
                valor: Some(10.0),
            },
            circuitos::Red::Comp {
                tipo: 'L',
                nombre: "L1".into(),
                texto: "1m".into(),
                valor: Some(1e-3),
            },
            circuitos::Red::Comp {
                tipo: 'C',
                nombre: "C1".into(),
                texto: "1m".into(),
                valor: Some(1e-3),
            },
        ]);
        let z = circuitos::impedancia(&red, 1000.0).unwrap();
        assert!((z.0 - 10.0).abs() < 1e-9);
        assert!(z.1.abs() < 1e-9);
    }

    #[test]
    fn circuitos_fmt_cx_y_fmt_si_formatean_unidades() {
        let s = circuitos::fmt_si(4700.0, "Ω");
        assert!(s.contains("4,7") || s.contains("4.7"));
        let z = circuitos::fmt_cx(circuitos::Cx(3.0, -4.0), "Ω");
        assert!(z.contains('j'));
    }

    #[test]
    fn probabilidad_normal_estandar_simetria_y_colas() {
        assert!((probabilidad::phi(0.0) - 0.5).abs() < 1e-9);
        let p_pos = probabilidad::phi(1.96);
        let p_neg = probabilidad::phi(-1.96);
        assert!((p_pos + p_neg - 1.0).abs() < 1e-9);
        assert!((p_pos - 0.975).abs() < 1e-3);
    }

    #[test]
    fn probabilidad_ln_gamma_gamma_p_y_beta_i_valores_conocidos() {
        // Gamma(5) = 4! = 24
        assert!((probabilidad::ln_gamma(5.0).exp() - 24.0).abs() < 1e-7);
        assert!((probabilidad::gamma_p(1.0, 0.0) - 0.0).abs() < 1e-9);
        assert!((probabilidad::beta_i(1.0, 1.0, 0.35) - 0.35).abs() < 1e-7);
    }

    #[test]
    fn probabilidad_venn_regiones_operadores_conjuntos() {
        let nombres = vec!["A".into(), "B".into()];
        let inter = probabilidad::regiones("A & B", &nombres).unwrap();
        assert_eq!(inter, vec![3]);
        let union = probabilidad::regiones("A | B", &nombres).unwrap();
        assert_eq!(union.len(), 3);
    }

    #[test]
    fn senales_convolucion_conmutativa_y_identidad() {
        let x = [1.0, 2.0, 3.0];
        let h = [0.5, -1.0];
        assert_eq!(senales::convolucion(&x, &h), senales::convolucion(&h, &x));
        assert_eq!(senales::convolucion(&x, &[1.0]), vec![1.0, 2.0, 3.0]);
    }

    #[test]
    fn senales_dft_constante_concentra_energia_en_dc() {
        let spec = senales::dft(&[2.0, 2.0, 2.0, 2.0]);
        assert!((spec[0].0 - 8.0).abs() < 1e-9);
        for &(re, im) in &spec[1..] {
            assert!(re.hypot(im) < 1e-9);
        }
    }

    #[test]
    fn senales_rango_y_incluye_cero_cuando_se_pide() {
        let (lo, hi) = senales::rango_y([2.0, 5.0].into_iter(), true);
        assert!(lo <= 0.0 && hi >= 5.0);
    }

    #[test]
    fn render_signal_continuo_y_discreto() {
        let r = reg();
        let b = &leer_bloques(
            "type: signal\ndomain: continuous\nexpr: \"sin(2*pi*t)\"\nrange: [0, 1]\n",
        )
        .unwrap()[0];
        let svg = r.renderizar(b, true).unwrap();
        assert!(svg.contains("<svg"));
    }

    #[test]
    fn render_fourier_y_sampling() {
        let r = reg();
        let bf = &leer_bloques("type: fourier\nsequence: [1, 0, -1, 0]\n").unwrap()[0];
        assert!(r.renderizar(bf, true).unwrap().contains("<svg"));
        let bs = &leer_bloques("type: sampling\nfrequency: 1\nfs: 8\n").unwrap()[0];
        assert!(r.renderizar(bs, true).unwrap().contains("<svg"));
    }

    #[test]
    fn render_distribution_y_venn() {
        let r = reg();
        let bd = &leer_bloques("type: distribution\nfamily: normal\nmu: 0\nsigma: 1\n").unwrap()[0];
        assert!(r.renderizar(bd, true).unwrap().contains("<svg"));
        let bv = &leer_bloques("type: venn\nsets: [A, B]\nshade: \"A & B\"\n").unwrap()[0];
        assert!(r.renderizar(bv, true).unwrap().contains("<svg"));
    }

    #[test]
    fn render_phasor_y_circuit() {
        let r = reg();
        let bp = &leer_bloques("type: phasor\nphasors:\n  - { label: V, magnitude: 10, angle: 0 }\n  - { label: I, magnitude: 5, angle: -30 }\n").unwrap()[0];
        assert!(r.renderizar(bp, false).unwrap().contains("<svg"));
        let bc = &leer_bloques("type: circuit\nnetwork:\n  parallel:\n    - { kind: R, label: R1, value: 1k }\n    - { kind: C, label: C1, value: 10u }\n").unwrap()[0];
        assert!(r.renderizar(bc, true).unwrap().contains("<svg"));
    }

    #[test]
    fn recta_parsea_intervalos_y_renderiza_variantes() {
        let iv = recta::parsear_notacion_intervalo("[-2, 3)").unwrap();
        assert_eq!(iv.desde, Some(-2.0));
        assert_eq!(iv.hasta, Some(3.0));
        assert!(!iv.izq_abierto && iv.der_abierto);
        assert_eq!(recta::fmt_intervalo(&iv), "[−2, 3)");

        let rayo = recta::parsear_notacion_intervalo("(-∞, 1/2]").unwrap();
        assert_eq!(rayo.desde, None);
        assert_eq!(rayo.hasta, Some(0.5));
        assert!(rayo.izq_abierto && !rayo.der_abierto);

        let r = reg();
        let b = &leer_bloques(
            "type: number_line\nrange: [-3, 4]\nshowNotation: true\nintervals:\n  - { interval: '[-2, 3)', color: '#2563eb', style: hatch, label: A }\npoints:\n  - { value: 1, label: 'x0', color: red }\n",
        )
        .unwrap()[0];
        let svg = r.renderizar(b, false).unwrap();
        assert!(svg.contains("<svg") && svg.contains("<pattern id=\"nl-hatch-"));
        assert!(svg.contains(">A<") && svg.contains(">x0<") && svg.contains(">[−2, 3)<"));

        let b_blank = &leer_bloques(
            "type: number_line\nrange: [-3, 4]\nblank: true\nintervals: ['[-2, 3)']\n",
        )
        .unwrap()[0];
        let svg_blank = r.renderizar(b_blank, true).unwrap();
        assert!(!svg_blank.contains("<circle"));
    }

    #[test]
    fn recta_fase14_inecuaciones_saltos_operaciones_log_y_simbolico() {
        // 14.1 Inecuaciones (simple, compuesta y valor absoluto)
        let r1 = recta::parsear_inecuacion("x >= -2").unwrap();
        assert_eq!(r1.len(), 1);
        assert_eq!(recta::fmt_intervalo(&r1[0]), "[−2, +∞)");
        let r2 = recta::parsear_inecuacion("-1 < x <= 4").unwrap();
        assert_eq!(recta::fmt_intervalo(&r2[0]), "(−1, 4]");
        let r3 = recta::parsear_inecuacion("|x - 2| < 3").unwrap();
        assert_eq!(recta::fmt_intervalo(&r3[0]), "(−1, 5)");
        let r4 = recta::parsear_inecuacion("|x + 1| >= 2").unwrap();
        assert_eq!(r4.len(), 2);
        assert_eq!(recta::fmt_intervalo(&r4[0]), "(−∞, −3]");
        assert_eq!(recta::fmt_intervalo(&r4[1]), "[1, +∞)");

        // 14.3 Álgebra de intervalos
        let a = vec![recta::parsear_notacion_intervalo("[-2, 3)").unwrap()];
        let b = vec![recta::parsear_notacion_intervalo("(0, 5]").unwrap()];
        let inter = recta::intersectar_intervalos(&a, &b);
        assert_eq!(recta::fmt_intervalo(&inter[0]), "(0, 3)");
        let uni = recta::unir_intervalos(&a, &b);
        assert_eq!(recta::fmt_intervalo(&uni[0]), "[−2, 5]");
        let dif = recta::diferencia_intervalos(&a, &b);
        assert_eq!(recta::fmt_intervalo(&dif[0]), "[−2, 0]");

        // 14.2 + 14.3 + 14.4 Render completo
        let r = reg();
        let b_ops = &leer_bloques(
            "type: number_line\nrange: [-4, 6]\nshowNotation: true\nlines:\n  - label: A\n    intervals: ['[-2, 3)']\n  - label: B\n    intervals: ['(0, 5]']\n  - label: 'A ∩ B'\n    op: intersection\n    color: green\n  - label: 'A - B'\n    op: difference\n    of: [A, B]\n    color: amber\n",
        )
        .unwrap()[0];
        let svg_ops = r.renderizar(b_ops, false).unwrap();
        assert!(svg_ops.contains(">(0, 3)<") && svg_ops.contains(">[−2, 0]<"));

        let b_jumps = &leer_bloques(
            "type: number_line\nrange: [-3, 5]\nintervals: ['|x - 1| <= 2']\njumps:\n  - { from: -1, to: 3, label: '+4', color: blue }\n",
        )
        .unwrap()[0];
        let svg_j = r.renderizar(b_jumps, false).unwrap();
        assert!(svg_j.contains(">+4<") && svg_j.contains("<path d=\"M "));

        let b_log = &leer_bloques(
            "type: number_line\nscale: log\nrange: [0.1, 1000]\nintervals: ['[1, 100)']\n",
        )
        .unwrap()[0];
        let svg_log = r.renderizar(b_log, true).unwrap();
        assert!(svg_log.contains(">100<") && svg_log.contains(">1000<"));

        let b_sym = &leer_bloques(
            "type: number_line\nsymbolic: 'pi/2'\nrange: ['-pi', 'pi']\nintervals: ['[-pi/2, pi/2]']\n",
        )
        .unwrap()[0];
        let svg_sym = r.renderizar(b_sym, true).unwrap();
        assert!(svg_sym.contains(">−π<") && svg_sym.contains(">π/2<"));
    }

    #[test]
    fn recta_probes_unreachable_y_variant_range() {
        let r = reg();
        let b_probes = &leer_bloques(
            "type: number_line\nrange: [0, 30]\nstep: 5\nprobes:\n  - { value: 25, label: 'edad = 25' }\nlines:\n  - label: 'if >= 18'\n    intervals: [{ from: 18, to: inf, label: Adulto, color: green }]\n  - label: 'elif >= 21'\n    intervals: [{ from: 21, to: inf, unreachable: true }]\n",
        )
        .unwrap()[0];
        let svg_p = r.renderizar(b_probes, false).unwrap();
        assert!(svg_p.contains(">edad = 25<"));
        assert!(svg_p.contains("⊘ inalcanzable"));

        let b_range = &leer_bloques(
            "type: number_line\nvariant: range\nstart: 10\nstop: 0\nstep: -2\ntitle: 'range(10, 0, -2)'\n",
        )
        .unwrap()[0];
        let svg_r = r.renderizar(b_range, false).unwrap();
        assert!(svg_r.contains(">range(10, 0, -2)<"));
        assert!(svg_r.contains(">−2<") && svg_r.contains(">stop<"));
    }

    #[test]
    fn fase16_signal_analisis_geometry_y_vector_2d() {
        let r = reg();
        // 16.1 signal con tangentes, secantes, riemann y área
        let bs = &leer_bloques(
            "type: signal\nexpr: 'x^2'\nvariable: x\nrange: [-1, 3]\narea: [0, 2]\nriemann: { range: [0, 2], n: 4, method: mid }\ntangents: [{ x: 1, label: 'm=2' }]\nsecants: [[0, 2]]\n",
        )
        .unwrap()[0];
        let svg_s = r.renderizar(bs, false).unwrap();
        assert!(svg_s.contains("<polygon") && svg_s.contains(">m=2<"));

        // 16.2 geometry
        let bg = &leer_bloques(
            "type: geometry\ngrid: true\naxes: true\npoints:\n  - { id: A, x: 0, y: 0 }\n  - { id: B, x: 4, y: 0 }\n  - { id: C, x: 0, y: 3 }\npolygons: [{ vertices: [A, B, C] }]\nsegments:\n  - { from: A, to: B, label: '4', ticks: 1 }\n  - { from: A, to: C, label: '3', ticks: 2 }\nangles:\n  - { vertex: A, from: B, to: C, right: true, label: '90°' }\ncircles:\n  - { center: A, radius: 3 }\n",
        )
        .unwrap()[0];
        let svg_g = r.renderizar(bg, false).unwrap();
        assert!(svg_g.contains("<polygon") && svg_g.contains(">90°<") && svg_g.contains("<circle"));

        // 16.3 vector_2d
        let bv = &leer_bloques(
            "type: vector_2d\nvectors:\n  - { label: u, x: 3, y: 1 }\n  - { label: v, x: 1, y: 2 }\nsum: true\ndiff: true\ndot: true\nprojection: true\ntransform: { rotate: 90 }\n",
        )
        .unwrap()[0];
        let svg_v = r.renderizar(bv, false).unwrap();
        assert!(
            svg_v.contains(">T(u)<") && svg_v.contains(">proy<") && svg_v.contains("u · v = 5.00")
        );
    }
}
