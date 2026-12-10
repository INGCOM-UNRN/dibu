use super::*;
use serde_json::json;

fn approx(a: f64, b: f64, eps: f64) {
    assert!(
        (a - b).abs() <= eps,
        "esperado {b} (±{eps}), obtenido {a} (dif={})",
        (a - b).abs()
    );
}

#[test]
fn tablas_completas() {
    assert_eq!(SIMBOLOS.len(), 118);
    assert_eq!(SIMBOLOS[0], "H");
    assert_eq!(SIMBOLOS[117], "Og");
    assert_eq!(GRUPOS_CIP.len(), 35);
    assert_eq!(VALORES_A.len(), 21);
    assert_eq!(SERIE_ESPECTROQUIMICA.len(), 20);
    assert_eq!(CARGA_LIGANDOS.len(), 27);
    assert_eq!(ELECTRONEGATIVIDAD.len(), 18);
    assert_eq!(SUBNIVELES.len(), 22);
    let cap_total: u16 = SUBNIVELES.iter().map(|&nl| u16::from(capacidad(nl))).sum();
    assert_eq!(cap_total, 156);
}

#[test]
fn test_configuraciones() {
    let casos = [
        ("O", 0, "[He] 2s² 2p⁴", 2usize),
        ("Fe", 0, "[Ar] 4s² 3d⁶", 4),
        ("Fe", 2, "[Ar] 3d⁶", 4),
        ("Cr", 0, "[Ar] 4s¹ 3d⁵", 6),
        ("Cu", 0, "[Ar] 4s¹ 3d¹⁰", 1),
        ("Cu", 2, "[Ar] 3d⁹", 1),
        ("Cl", -1, "[Ne] 3s² 3p⁶", 0),
        ("Na", 0, "[Ne] 3s¹", 1),
    ];
    for (el, carga, nucleo, des) in casos {
        let conf = configuracion(&json!(el), carga).unwrap();
        assert_eq!(conf.texto(true), nucleo);
        assert_eq!(conf.desapareados(), des);
    }
    // Fe2+ conserva 4s⁰ en ocupacion antes de 3d⁶ (para dibujar cajas vacías)
    let fe2 = configuracion(&json!("Fe"), 2).unwrap();
    assert_eq!(fe2.ocupacion_de((4, 0)), 0);
    assert!(fe2.ocupacion.iter().any(|&(nl, e)| nl == (4, 0) && e == 0));
    // Ca2+ elimina 4s⁰ porque queda al final
    let ca2 = configuracion(&json!("Ca"), 2).unwrap();
    assert!(!ca2.ocupacion.iter().any(|&(nl, _)| nl == (4, 0)));
}

#[test]
fn test_configuracion_completa_y_por_numero_atomico() {
    assert_eq!(
        configuracion(&json!(8), 0).unwrap().texto(false),
        "1s² 2s² 2p⁴"
    );
    let err = configuracion(&json!("Xx"), 0).unwrap_err();
    assert!(err.0.contains("desconocido"), "err={}", err.0);
    let err_rango = configuracion(&json!(119), 0).unwrap_err();
    assert!(err_rango.0.contains("fuera de rango"));
    let err_bool = configuracion(&json!(true), 0).unwrap_err();
    assert!(err_bool.0.contains("desconocido"));
    let err_sin_e = configuracion(&json!("H"), 2).unwrap_err();
    assert!(err_sin_e.0.contains("no tiene electrones"));
}

#[test]
fn test_orbitales_moleculares() {
    let casos: Vec<(Value, i32, f64, &str)> = vec![
        (json!("H"), 0, 1.0, "diamagnética"),
        (json!("He"), 0, 0.0, "diamagnética"),
        (json!("N"), 0, 3.0, "diamagnética"),
        (json!("O"), 0, 2.0, "paramagnética"),
        (json!("O"), -1, 1.5, "paramagnética"),
        (json!("O"), 2, 3.0, "diamagnética"),
        (json!("F"), 0, 1.0, "diamagnética"),
        (json!("C"), 0, 2.0, "diamagnética"),
        (json!("B"), 0, 1.0, "paramagnética"),
        (json!(["C", "O"]), 0, 3.0, "diamagnética"),
        (json!(["N", "O"]), 0, 2.5, "paramagnética"),
    ];
    for (atomos, carga, orden, mag) in casos {
        let om = orbitales_moleculares(&atomos, carga).unwrap();
        approx(om.orden_enlace(), orden, 1e-12);
        assert_eq!(om.magnetismo(), mag);
    }
    // O2^2+ tiene 10 e- de valencia -> mezcla_sp = true
    let o2_2plus = orbitales_moleculares(&json!("O"), 2).unwrap();
    assert!(o2_2plus.mezcla_sp);
}

#[test]
fn test_mezcla_sp_cambia_el_orden_de_los_niveles() {
    let om_n = orbitales_moleculares(&json!("N"), 0).unwrap();
    let nombres_n: Vec<&str> = om_n.niveles.iter().map(|n| n.nombre).collect();
    assert!(
        nombres_n.iter().position(|&x| x == "π2p") < nombres_n.iter().position(|&x| x == "σ2p")
    );
    let om_o = orbitales_moleculares(&json!("O"), 0).unwrap();
    let nombres_o: Vec<&str> = om_o.niveles.iter().map(|n| n.nombre).collect();
    assert!(
        nombres_o.iter().position(|&x| x == "σ2p") < nombres_o.iter().position(|&x| x == "π2p")
    );
}

#[test]
fn test_orbitales_moleculares_errores() {
    let e1 = orbitales_moleculares(&json!(["Na", "Na"]), 0).unwrap_err();
    assert!(e1.0.contains("dos primeros períodos"));
    let e2 = orbitales_moleculares(&json!(["N", "H"]), 0).unwrap_err();
    assert!(e2.0.contains("misma"));
    let e3 = orbitales_moleculares(&json!(["H", "H", "H"]), 0).unwrap_err();
    assert!(e3.0.contains("'atoms'"));
    let e4 = orbitales_moleculares(&json!("He"), -2).unwrap_err();
    assert!(e4.0.contains("no entran"));
}

#[test]
fn test_titulaciones() {
    let round2 = |x: f64| (x * 100.0).round() / 100.0;
    type CasoTit = (Value, f64, Vec<(f64, f64)>, Vec<(f64, f64)>);
    let casos: Vec<CasoTit> = vec![
        (
            json!({"kind": "weak_acid", "pKa": 4.76, "conc": 0.1, "volume": 25}),
            2.88,
            vec![(25.0, 8.73)],
            vec![(12.5, 4.76)],
        ),
        (
            json!({"kind": "strong_acid", "conc": 0.1, "volume": 25}),
            1.0,
            vec![(25.0, 7.0)],
            vec![],
        ),
        (
            json!({"kind": "weak_base", "pKb": 4.75, "conc": 0.1, "volume": 25}),
            11.12,
            vec![(25.0, 5.28)],
            vec![(12.5, 9.25)],
        ),
        (
            json!({"kind": "weak_acid", "pKa": [2.15, 7.2, 12.35], "conc": 0.1, "volume": 25}),
            1.63,
            vec![(25.0, 4.70), (50.0, 9.66)],
            vec![(12.5, 2.29), (37.5, 7.2), (62.5, 11.86)],
        ),
        (
            json!({"kind": "weak_base", "pKa": [6.35, 10.33], "charge": -2, "conc": 0.1, "volume": 25}),
            11.65,
            vec![(25.0, 8.34), (50.0, 3.91)],
            vec![(12.5, 10.32), (37.5, 6.35)],
        ),
    ];
    let ct = json!(0.1);
    for (a, inicial, eq_esp, semi_esp) in casos {
        let t = titulacion(Some(&a), &ct, None, 400).unwrap();
        approx(t.ph_inicial(), inicial, 0.01);
        let eq_got: Vec<(f64, f64)> = t
            .equivalencias
            .iter()
            .map(|&(v, ph)| (round2(v), round2(ph)))
            .collect();
        assert_eq!(eq_got, eq_esp);
        assert_eq!(t.semi.len(), semi_esp.len());
        for ((v, ph, _), (ve, phe)) in t.semi.iter().zip(semi_esp.iter()) {
            approx(*v, *ve, 1e-6);
            approx(*ph, *phe, 0.02);
        }
    }
}

#[test]
fn test_titulacion_errores() {
    let e1 = analito(Some(&json!({"kind": "weak_acid", "conc": 0.1}))).unwrap_err();
    assert!(e1.0.contains("pKa"));
    let e2 = analito(Some(&json!({"kind": "sal"}))).unwrap_err();
    assert!(e2.0.contains("analyte.kind"));
    let e3 = analito(None).unwrap_err();
    assert!(e3.0.contains("'analyte'"));
}

#[test]
fn test_fracciones_suman_uno_y_se_cruzan_en_el_pka() {
    let kas = [10_f64.powf(-2.15), 10_f64.powf(-7.2), 10_f64.powf(-12.35)];
    let alfas = fracciones(10_f64.powf(-7.2), &kas);
    let suma: f64 = alfas.iter().sum();
    approx(suma, 1.0, 1e-12);
    approx(alfas[1], alfas[2], 1e-3 * alfas[1].abs());
}

#[test]
fn test_vida_media_y_concentracion() {
    for (orden, k, a0, t_medio) in [
        (0, 0.05, 1.0, 10.0),
        (1, 0.1, 1.0, 2.0_f64.ln() / 0.1),
        (2, 0.2, 1.0, 5.0),
    ] {
        approx(vida_media(orden, k, a0).unwrap(), t_medio, 1e-12);
        approx(
            concentracion(orden, k, a0, t_medio).unwrap(),
            a0 / 2.0,
            1e-12,
        );
    }
    assert!(concentracion(3, 0.1, 1.0, 1.0)
        .unwrap_err()
        .0
        .contains("orden 3"));
    assert!(vida_media(3, 0.1, 1.0).is_err());
}

#[test]
fn test_consecutivas_y_reversibles() {
    let tmax = t_maximo_intermediario(0.5, 0.2);
    approx(tmax, (0.2_f64 / 0.5).ln() / (0.2 - 0.5), 1e-12);
    let (a, b, c) = consecutiva(0.5, 0.2, 1.0, tmax);
    approx(a + b + c, 1.0, 1e-12);
    // k1 == k2 no divide por cero
    let (a_eq, b_eq, c_eq) = consecutiva(0.5, 0.5, 1.0, t_maximo_intermediario(0.5, 0.5));
    approx(a_eq + b_eq + c_eq, 1.0, 1e-12);
    let (ar, br) = reversible(0.3, 0.1, 1.0, 1e3);
    approx(br / ar, 3.0, 1e-9);
}

#[test]
fn test_diagrama_de_fases_pasa_por_los_puntos_normales() {
    let b_agua: Bloque = serde_json::from_value(json!({"substance": "water"})).unwrap();
    let agua = fases(&b_agua).unwrap();
    let (tipo_a, ta) = agua.t_de_p(1.0);
    assert_eq!(tipo_a, "ebullición");
    approx(ta, 373.15, 1e-6);
    approx(agua.p_vapor(647.1), 217.7, 217.7 * 1e-6);

    let b_co2: Bloque = serde_json::from_value(json!({"substance": "co2"})).unwrap();
    let co2 = fases(&b_co2).unwrap();
    let (tipo_c, tc) = co2.t_de_p(1.0);
    assert_eq!(tipo_c, "sublimación");
    approx(tc, 194.65, 1e-6);

    let b_bad: Bloque = serde_json::from_value(json!({"substance": "mercurio"})).unwrap();
    assert!(fases(&b_bad).unwrap_err().0.contains("sustancia"));

    let b_crit: Bloque =
        serde_json::from_value(json!({"triple": [300, 1], "critical": [200, 50]})).unwrap();
    assert!(fases(&b_crit).unwrap_err().0.contains("crítico"));
}

#[test]
fn test_curva_de_calentamiento_del_agua() {
    let b1: Bloque =
        serde_json::from_value(json!({"substance": "water", "mass": 100, "from": -20, "to": 120}))
            .unwrap();
    let tramos = calentamiento(&b1).unwrap();
    let nombres: Vec<&str> = tramos.iter().map(|t| t.fase).collect();
    assert_eq!(
        nombres,
        vec!["sólido", "fusión", "líquido", "vaporización", "gas"]
    );
    let qs: Vec<f64> = tramos
        .iter()
        .map(|t| (t.q() * 100.0).round() / 100.0)
        .collect();
    assert_eq!(qs, vec![4.18, 33.4, 41.8, 225.7, 4.02]);

    let b2: Bloque =
        serde_json::from_value(json!({"substance": "water", "from": 20, "to": 80})).unwrap();
    let solo_liq = calentamiento(&b2).unwrap();
    let nombres2: Vec<&str> = solo_liq.iter().map(|t| t.fase).collect();
    assert_eq!(nombres2, vec!["líquido"]);

    let b_err: Bloque = serde_json::from_value(json!({"from": 50, "to": 10})).unwrap();
    assert!(calentamiento(&b_err).unwrap_err().0.contains("from < to"));
}

#[test]
fn test_pila_de_daniell_con_nernst() {
    let s1 = semicelda(&json!({"couple": "Cu^2+/Cu", "E0": 0.34, "conc": 1}), "a").unwrap();
    let s2 = semicelda(
        &json!({"couple": "Zn^2+/Zn", "E0": -0.76, "conc": 0.01}),
        "b",
    )
    .unwrap();
    let p = pila(vec![s1, s2]).unwrap();
    assert_eq!(p.anodo.electrodo, "Zn");
    approx(p.e0, 1.10, 1e-12);
    approx(p.e.unwrap(), 1.10 + 0.05916, 1e-4);
    approx(p.delta_g(), -2.0 * F * 1.10 / 1000.0, 1e-9);
    assert_eq!(p.anodo.oxidacion(), "Zn → Zn^2+ + 2e^-");
    assert_eq!(
        p.notacion(),
        "Zn(s) | Zn^2+ (0,01 M) || Cu^2+ (1 M) | Cu(s)"
    );
}

#[test]
fn test_pila_con_distinto_numero_de_electrones() {
    let s1 = semicelda(
        &json!({"couple": "Ag^+/Ag", "E0": 0.80, "n": 1, "conc": 0.1}),
        "a",
    )
    .unwrap();
    let s2 = semicelda(
        &json!({"couple": "Cu^2+/Cu", "E0": 0.34, "n": 2, "conc": 1}),
        "b",
    )
    .unwrap();
    let p = pila(vec![s1, s2]).unwrap();
    assert_eq!(p.n, 2);
    approx(p.e0, 0.46, 1e-12);
    approx(
        p.e.unwrap(),
        0.46 - 0.05916 / 2.0 * (1.0 / 0.1_f64.powi(2)).log10(),
        1e-9,
    );
    let err = semicelda(&json!({"couple": "Zn", "E0": 1}), "halfCells[0]").unwrap_err();
    assert!(err.0.contains("oxidada/reducida"));
}

#[test]
fn test_celdas_unidad_y_densidades() {
    let c_sc = celda_unidad("sc").unwrap();
    assert_eq!(c_sc.z.get("A"), Some(&1.0));
    assert_eq!(c_sc.coordinacion, "6");
    approx(100.0 * c_sc.empaquetamiento.unwrap(), 52.4, 0.1);

    let c_bcc = celda_unidad("bcc").unwrap();
    assert_eq!(c_bcc.z.get("A"), Some(&2.0));
    assert_eq!(c_bcc.coordinacion, "8");
    approx(100.0 * c_bcc.empaquetamiento.unwrap(), 68.0, 0.1);

    let c_fcc = celda_unidad("fcc").unwrap();
    assert_eq!(c_fcc.z.get("A"), Some(&4.0));
    assert_eq!(c_fcc.coordinacion, "12");
    approx(100.0 * c_fcc.empaquetamiento.unwrap(), 74.0, 0.1);

    let c_nacl = celda_unidad("nacl").unwrap();
    assert_eq!(c_nacl.z.get("A"), Some(&4.0));
    assert_eq!(c_nacl.z.get("B"), Some(&4.0));
    assert_eq!(c_nacl.coordinacion, "6:6");
    assert!(c_nacl.empaquetamiento.is_none());

    let c_cscl = celda_unidad("cscl").unwrap();
    assert_eq!(c_cscl.z.get("A"), Some(&1.0));
    assert_eq!(c_cscl.z.get("B"), Some(&1.0));
    assert_eq!(c_cscl.coordinacion, "8:8");
    assert!(c_cscl.empaquetamiento.is_none());

    assert!(celda_unidad("hcp").unwrap_err().0.contains("red"));

    approx(densidad(&c_fcc, 361.5, 63.55), 8.93, 0.01);
    approx(densidad(&c_nacl, 564.0, 58.44), 2.16, 0.01);
}

#[test]
fn test_multiplete_n_mas_uno() {
    let lineas = multiplete(1.2, 2, 7.0, 400.0);
    let ints: Vec<f64> = lineas
        .iter()
        .map(|&(_, i)| (i * 1000.0).round() / 1000.0)
        .collect();
    assert_eq!(ints, vec![0.25, 0.5, 0.25]);
    approx(lineas[1].0, 1.2, 1e-12);
    approx(lineas[2].0 - lineas[1].0, 7.0 / 400.0, 1e-12);
}

#[test]
fn test_r_s_en_fischer_y_cip() {
    let casos = [
        (["CHO", "OH", "CH2OH", "H"], "R"),
        (["CHO", "H", "CH2OH", "OH"], "S"),
        (["COOH", "H", "CH3", "NH2"], "S"),
        (["COOH", "NH2", "CH3", "H"], "R"),
        (["H", "Cl", "CH3", "Br"], "R"),
    ];
    for (grupos, esperado) in casos {
        let rango = prioridades(&grupos).unwrap();
        let mapa = [
            ("top", rango[0]),
            ("right", rango[1]),
            ("bottom", rango[2]),
            ("left", rango[3]),
        ];
        assert_eq!(configuracion_fischer(&mapa).unwrap(), esperado);
    }
    // D > H en CIP
    assert_eq!(prioridades(&["D", "H"]).unwrap(), vec![1, 2]);

    let e_empate = prioridades(&["tBu", "Ph", "H", "OH"]).unwrap_err();
    assert!(e_empate.0.contains("empatan"));
    let e_desc = prioridades(&["CH2CH2CH2OH", "H", "OH", "Cl"]).unwrap_err();
    assert!(e_desc.0.contains("priorities"));
}

#[test]
fn test_conformaciones_de_newman() {
    for (diedro, nombre) in [
        (180.0, "anti"),
        (60.0, "gauche"),
        (-60.0, "gauche"),
        (0.0, "sinperiplanar"),
        (120.0, "anticlinal"),
    ] {
        let got = conformacion_newman(diedro);
        assert!(got.contains(nombre), "diedro={diedro} -> {got}");
    }
    assert_eq!(conformacion_newman(30.0), "diedro de 30°");
}

#[test]
fn test_silla_estabilidad_y_cis_trans() {
    let metilo = vec![SustituyenteSilla {
        position: 1,
        group: "CH3".to_string(),
        axial: true,
        blank: false,
    }];
    approx(costo_axial(&metilo).unwrap(), 7.3, 1e-12);

    let cis = vec![
        SustituyenteSilla {
            position: 1,
            group: "CH3".to_string(),
            axial: true,
            blank: false,
        },
        SustituyenteSilla {
            position: 2,
            group: "CH3".to_string(),
            axial: false,
            blank: false,
        },
    ];
    let trans = vec![
        SustituyenteSilla {
            position: 1,
            group: "CH3".to_string(),
            axial: false,
            blank: false,
        },
        SustituyenteSilla {
            position: 2,
            group: "CH3".to_string(),
            axial: false,
            blank: false,
        },
    ];
    assert_eq!(relacion_cis_trans(&cis), Some("cis"));
    assert_eq!(relacion_cis_trans(&trans), Some("trans"));

    let cis_14 = vec![
        SustituyenteSilla {
            position: 1,
            group: "tBu".to_string(),
            axial: false,
            blank: false,
        },
        SustituyenteSilla {
            position: 4,
            group: "CH3".to_string(),
            axial: true,
            blank: false,
        },
    ];
    assert_eq!(relacion_cis_trans(&cis_14), Some("cis"));
}

#[test]
fn test_campo_cristalino_y_electrones_d() {
    let casos = [
        ("octahedral", 6, false, 0usize, Some(-2.4)),
        ("octahedral", 6, true, 4, Some(-0.4)),
        ("octahedral", 5, true, 5, Some(0.0)),
        ("octahedral", 3, true, 3, Some(-1.2)),
        ("octahedral", 9, true, 1, Some(-0.6)),
        ("tetrahedral", 7, true, 3, Some(-1.2)),
        ("square_planar", 8, false, 0, None),
    ];
    for (geom, de, alto, des, eecc) in casos {
        let cc = campo_cristalino(geom, de, alto).unwrap();
        assert_eq!(cc.desapareados(), des);
        approx(cc.momento(), ((des * (des + 2)) as f64).sqrt(), 1e-12);
        if let Some(esp) = eecc {
            approx(cc.eecc(), esp, 1e-9);
        }
    }
    for (metal, ox, de) in [
        ("Fe", 3, 5u8),
        ("Fe", 2, 6),
        ("Co", 3, 6),
        ("Cu", 2, 9),
        ("Pt", 2, 8),
        ("Ti", 4, 0),
        ("Zn", 2, 10),
        ("La", 3, 0),
    ] {
        assert_eq!(electrones_d(metal, ox).unwrap(), de);
    }
    assert!(electrones_d("Na", 1).unwrap_err().0.contains("transición"));
    assert!(es_campo_fuerte("CN^-").unwrap());
    assert!(es_campo_fuerte("NH3").unwrap());
    assert!(!es_campo_fuerte("H2O").unwrap());
    assert!(es_campo_fuerte("agua")
        .unwrap_err()
        .0
        .contains("serie espectroquímica"));
}

#[test]
fn test_latimer_frost_y_born_haber() {
    let b_mn: Bloque = serde_json::from_value(json!({
        "species": ["MnO4^-", "MnO4^2-", "MnO2", "Mn^3+", "Mn^2+", "Mn"],
        "oxidation": [7, 6, 4, 3, 2, 0],
        "potentials": [0.56, 2.26, 0.95, 1.51, -1.18]
    }))
    .unwrap();
    let lt = latimer(&b_mn).unwrap();
    approx(lt.potencial(0, 2), 1.693, 1e-3);
    approx(lt.potencial(0, 4), 1.508, 1e-3);
    let frost_r: Vec<f64> = lt
        .frost()
        .into_iter()
        .map(|x| (x * 100.0).round() / 100.0)
        .collect();
    assert_eq!(frost_r, vec![5.18, 4.62, 0.1, -0.85, -2.36, 0.0]);
    let desp: Vec<&str> = lt
        .desproporcionan()
        .into_iter()
        .map(|k| lt.especies[k].as_str())
        .collect();
    assert_eq!(desp, vec!["MnO4^2-", "Mn^3+"]);

    let b_cu: Bloque = serde_json::from_value(json!({
        "species": ["Cu^2+", "Cu^+", "Cu"],
        "oxidation": [2, 1, 0],
        "potentials": [0.16, 0.52]
    }))
    .unwrap();
    let cobre = latimer(&b_cu).unwrap();
    assert_eq!(cobre.desproporcionan(), vec![1]);
    approx(cobre.potencial(0, 2), 0.34, 1e-12);

    // Latimer sin estado 0 toma la última especie como referencia 0.0
    let b_no0: Bloque = serde_json::from_value(json!({
        "species": ["A", "B"],
        "oxidation": [3, 1],
        "potentials": [0.5]
    }))
    .unwrap();
    let l_no0 = latimer(&b_no0).unwrap();
    assert_eq!(l_no0.frost(), vec![1.0, 0.0]);

    let b_lat_err: Bloque = serde_json::from_value(json!({
        "species": ["A", "B"],
        "oxidation": [0, 2],
        "potentials": [1]
    }))
    .unwrap();
    assert!(latimer(&b_lat_err).unwrap_err().0.contains("bajar"));

    let b_bh: Bloque = serde_json::from_value(json!({
        "steps": [{"dH": 107}, {"dH": 496}, {"dH": 122}, {"dH": -349}],
        "formation": -411
    }))
    .unwrap();
    let nacl = born_haber(&b_bh).unwrap();
    approx(nacl.energia_red(), -787.0, 1e-9);

    let b_bh_err: Bloque = serde_json::from_value(json!({"steps": []})).unwrap();
    assert!(born_haber(&b_bh_err)
        .unwrap_err()
        .0
        .contains("faltan steps"));
}

#[test]
fn test_isomeros_y_oxidacion_complejo() {
    let casos: &[(&str, &[&str], Option<&str>)] = &[
        (
            "octahedral",
            &["NH3", "NH3", "Cl", "Cl", "NH3", "NH3"],
            Some("trans"),
        ),
        (
            "octahedral",
            &["Cl", "NH3", "Cl", "NH3", "NH3", "NH3"],
            Some("cis"),
        ),
        (
            "octahedral",
            &["Cl", "NH3", "Cl", "NH3", "Cl", "NH3"],
            Some("fac"),
        ),
        (
            "octahedral",
            &["Cl", "Cl", "Cl", "NH3", "NH3", "NH3"],
            Some("mer"),
        ),
        ("square_planar", &["Cl", "NH3", "Cl", "NH3"], Some("cis")),
        ("square_planar", &["Cl", "Cl", "NH3", "NH3"], Some("trans")),
        ("tetrahedral", &["Cl", "Cl", "Br", "Br"], None),
        ("octahedral", &["Cl", "Cl", "Br", "NH3", "NH3", "NH3"], None),
    ];
    for &(geom, ligs, esp) in casos {
        assert_eq!(isomero(geom, ligs), esp);
    }
    assert_eq!(
        oxidacion_metal(1, &["NH3", "NH3", "NH3", "NH3", "Cl", "Cl"]).unwrap(),
        3
    );
    assert!(oxidacion_metal(0, &["desconocido"])
        .unwrap_err()
        .0
        .contains("no sé la carga"));
}

#[test]
fn test_fmt_g_py() {
    assert_eq!(fmt_g_py(0.0), "0");
    assert_eq!(fmt_g_py(-0.0), "0");
    assert_eq!(fmt_g_py(0.01), "0.01");
    assert_eq!(fmt_g_py(1.0), "1");
    assert_eq!(fmt_g_py(12.5), "12.5");
    assert_eq!(fmt_g_py(1e-5), "1e-05");
    assert_eq!(fmt_g_py(1.2e-5), "1.2e-05");
    assert_eq!(fmt_g_py(1e6), "1e+06");
    assert_eq!(fmt_g_py(999999.9), "1e+06");
    assert_eq!(corto(Some(0.01)), "0,01");
    assert_eq!(corto(None), "");
}

#[test]
fn test_regresion_overflows_truncamientos_y_subniveles_og() {
    // Hallazgo 1 + 2: configuracion con cargas extremas (sin panic ni truncamiento u16)
    for carga in [i32::MIN, -65536, -65537] {
        for el in ["H", "Fe", "Og"] {
            let conf = configuracion(&json!(el), carga).unwrap();
            assert_eq!(conf.electrones(), 156);
            assert_eq!(conf.desapareados(), 0);
            assert!(conf.texto(false).ends_with("7f¹⁴"));
        }
    }
    for el in ["H", "Fe", "Og"] {
        let err = configuracion(&json!(el), i32::MAX).unwrap_err();
        assert!(err.0.contains("no tiene electrones"));
    }

    // Hallazgo 1: orbitales_moleculares con cargas extremas (sin panic)
    for carga in [i32::MIN, -65536, -65537, i32::MAX] {
        for atomos in [json!(["H", "H"]), json!(["N", "N"]), json!(["F", "Ne"])] {
            let err = orbitales_moleculares(&atomos, carga).unwrap_err();
            assert!(err.0.contains("no entran en los niveles"));
        }
    }

    // Hallazgo 1: electrones_d con oxidacion extrema (sin panic)
    for metal in ["Sc", "Fe", "Zn", "Au"] {
        assert!(electrones_d(metal, i32::MIN).is_err());
        assert!(electrones_d(metal, i32::MAX).is_err());
    }
    assert_eq!(electrones_d("La", i32::MIN).unwrap(), 255);
    assert_eq!(electrones_d("La", i32::MAX).unwrap(), 0);

    // Hallazgo 1: oxidacion_metal con carga extrema (sin panic)
    let err_ox = oxidacion_metal(i32::MAX, &["Cl", "Cl", "ox"]).unwrap_err();
    assert!(err_ox.0.contains("fuera de rango"));
    assert_eq!(oxidacion_metal(i32::MAX, &["NH3"]).unwrap(), i32::MAX);
    assert_eq!(oxidacion_metal(i32::MIN, &["Cl"]).unwrap(), i32::MIN + 1);

    // Hallazgo 1: llenar_cajas con electrones > 255 * cajas (sin panic)
    assert_eq!(llenar_cajas(1000, 3), vec![255, 255, 255]);
    assert_eq!(llenar_cajas(usize::MAX, 3), vec![255, 255, 255]);
    assert_eq!(llenar_cajas(1000, 0), Vec::<u8>::new());

    // Hallazgo 3: SUBNIVELES con 22 subniveles (aniones de Og usando 6f, 7d, 7f)
    let og1 = configuracion(&json!("Og"), -1).unwrap();
    assert_eq!(og1.electrones(), 119);
    assert_eq!(og1.desapareados(), 1);
    assert_eq!(og1.texto(true), "[Rn] 7s² 5f¹⁴ 6d¹⁰ 7p⁶ 6f¹");

    let og2 = configuracion(&json!("Og"), -2).unwrap();
    assert_eq!(og2.electrones(), 120);
    assert_eq!(og2.desapareados(), 2);
    assert_eq!(og2.texto(true), "[Rn] 7s² 5f¹⁴ 6d¹⁰ 7p⁶ 6f²");

    let og5 = configuracion(&json!("Og"), -5).unwrap();
    assert_eq!(og5.electrones(), 123);
    assert_eq!(og5.desapareados(), 5);
    assert_eq!(og5.texto(true), "[Rn] 7s² 5f¹⁴ 6d¹⁰ 7p⁶ 6f⁵");

    let og38 = configuracion(&json!("Og"), -38).unwrap();
    assert_eq!(og38.electrones(), 156);
    assert_eq!(og38.desapareados(), 0);
    assert_eq!(og38.texto(true), "[Rn] 7s² 5f¹⁴ 6d¹⁰ 7p⁶ 6f¹⁴ 7d¹⁰ 7f¹⁴");

    // Extra: titulación con charge extremo no paniquea
    let tit_max = titulacion(
        Some(&json!({"kind": "weak_base", "pKa": [4.75], "charge": i32::MAX})),
        &json!(0.1),
        None,
        10,
    )
    .unwrap();
    assert!(tit_max.ph_inicial().is_finite());
    let tit_min = titulacion(
        Some(&json!({"kind": "weak_acid", "pKa": [4.75], "charge": i32::MIN})),
        &json!(0.1),
        None,
        10,
    )
    .unwrap();
    assert!(tit_min.ph_inicial().is_finite());
}

#[test]
fn test_regresion_formato_errores_comillas_simples() {
    let e_red = celda_unidad("hcp").unwrap_err().0;
    assert!(e_red.contains("red 'hcp'"), "{e_red}");
    assert!(!e_red.contains("\"hcp\""), "{e_red}");

    let e_num = num(&json!("abc"), "x", false, None).unwrap_err().0;
    assert!(e_num.contains("'abc' no es un número"), "{e_num}");

    let e_ent = entero_val(&json!("xyz"), "n").unwrap_err().0;
    assert!(e_ent.contains("'xyz' no es un entero"), "{e_ent}");

    let e_el = configuracion(&json!("Xx"), 0).unwrap_err().0;
    assert!(e_el.contains("elemento desconocido: 'Xx'"), "{e_el}");

    let e_an = analito(Some(&json!({"kind": "sal"}))).unwrap_err().0;
    assert!(e_an.contains("analyte.kind: 'sal'"), "{e_an}");

    let mut blq_fases = Bloque::new();
    blq_fases.insert("substance".to_string(), json!("mercurio"));
    let e_fas = fases(&blq_fases).unwrap_err().0;
    assert!(e_fas.contains("sustancia 'mercurio'"), "{e_fas}");

    let e_cip = prioridades(&["Desconocido", "H", "OH", "Cl"])
        .unwrap_err()
        .0;
    assert!(e_cip.contains("prioridad CIP de 'Desconocido'"), "{e_cip}");

    let e_silla = costo_axial(&[SustituyenteSilla {
        position: 1,
        group: "NO2".to_string(),
        axial: true,
        blank: false,
    }])
    .unwrap_err()
    .0;
    assert!(e_silla.contains("valor A para 'NO2'"), "{e_silla}");

    let e_cf = campo_cristalino("hexagonal", 5, true).unwrap_err().0;
    assert!(e_cf.contains("geometry 'hexagonal'"), "{e_cf}");

    let e_lig = es_campo_fuerte("agua").unwrap_err().0;
    assert!(e_lig.contains("el ligando 'agua'"), "{e_lig}");

    let e_ox = oxidacion_metal(0, &["agua"]).unwrap_err().0;
    assert!(e_ox.contains("del ligando 'agua'"), "{e_ox}");
}
