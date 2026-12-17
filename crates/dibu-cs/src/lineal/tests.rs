use super::*;
use dibu_core::PALETA_TINTA;
use serde_json::json;

fn reg_lineal() -> Registro {
    let mut r = Registro::new();
    registrar(&mut r);
    r
}

fn render(val: Value, tinta: bool) -> String {
    let reg = reg_lineal();
    let bloque = val.as_object().expect("objeto JSON de prueba");
    reg.renderizar(bloque, tinta).expect("render válido")
}

fn render_err(val: Value) -> String {
    let reg = reg_lineal();
    let bloque = val.as_object().expect("objeto JSON de prueba");
    reg.renderizar(bloque, true)
        .expect_err("se esperaba ErrorDiagrama")
        .to_string()
}

fn textos_svg(svg: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = svg;
    while let Some(pos) = rest.find("</text>") {
        let antes = &rest[..pos];
        if let Some(gt) = antes.rfind('>') {
            out.push(antes[gt + 1..].to_string());
        }
        rest = &rest[pos + "</text>".len()..];
    }
    out
}

fn attr_int(svg: &str, attr: &str) -> i64 {
    let pat = format!(r#"{attr}=""#);
    let idx = svg.find(&pat).expect("atributo presente");
    let resto = &svg[idx + pat.len()..];
    let fin = resto.find('"').expect("cierre comilla");
    resto[..fin].parse::<i64>().expect("entero")
}

#[test]
fn registro_expone_exactamente_los_cinco_tipos() {
    let reg = reg_lineal();
    assert_eq!(
        reg.tipos(),
        vec!["array", "linked_list", "matrix", "queue", "stack"]
    );
}

#[test]
fn array_basico_direcciones_offsets_y_blank() {
    let svg = render(
        json!({
            "type": "array",
            "values": [3, 1, 4],
            "pointers": "p:0, q:2, r:0",
            "showAddresses": true,
            "showOffsets": true
        }),
        true,
    );
    assert!(svg.starts_with("<svg "));
    assert!(attr_int(&svg, "width") > 50);
    assert!(attr_int(&svg, "height") > 50);
    let ts = textos_svg(&svg);
    assert!(ts.contains(&"3".to_string()));
    assert!(ts.contains(&"1".to_string()));
    assert!(ts.contains(&"4".to_string()));
    assert!(ts.contains(&"p, r".to_string()));
    assert!(ts.contains(&"q".to_string()));
    assert!(ts.contains(&"0x1000".to_string()));
    assert!(ts.contains(&"0x1008".to_string()));
    assert!(ts.contains(&"+8B".to_string()));

    let svg_blank = render(
        json!({
            "type": "array",
            "values": [41, 42],
            "blankValues": true,
            "blankAddrs": true,
            "showAddresses": true,
            "showIndices": false
        }),
        true,
    );
    assert!(!svg_blank.contains(">41<"));
    assert!(svg_blank.contains("stroke-dasharray"));
    assert!(svg_blank.contains(">0x____<"));
    assert!(!svg_blank.contains(">[0]<"));

    let titulo_largo = "A".repeat(50);
    let svg_titulo = render(
        json!({
            "type": "array",
            "values": [1],
            "title": titulo_largo
        }),
        true,
    );
    assert!(attr_int(&svg_titulo, "width") as f64 >= 50.0 * 8.6);
}

#[test]
fn array_utf8_y_errores_malformados() {
    let svg = render(
        json!({
            "type": "array",
            "values": ["ñ", "áé"],
            "pointers": "índ_α:0, índice_β:1"
        }),
        true,
    );
    let ts = textos_svg(&svg);
    assert!(ts.contains(&"índ_α".to_string()));
    assert!(ts.contains(&"índice_β".to_string()));

    assert!(render_err(json!({"type": "array", "values": 5})).contains("values"));

    // Extremos numéricos: cero panics
    let svg_ext = render(
        json!({
            "type": "array",
            "capacity": 1e308,
            "typeSize": -50,
            "baseAddr": "no_hex",
            "showIndices": null
        }),
        true,
    );
    assert!(svg_ext.starts_with("<svg "));
    assert!(!svg_ext.contains(">[0]<"));
}

#[test]
fn matrix_static_show_linear_y_resaltado() {
    let svg = render(
        json!({
            "type": "matrix",
            "values": [1, 2, 3, 4, 5, 6],
            "cols": 3,
            "baseAddr": "0x1000",
            "typeSize": 4,
            "showAddresses": true,
            "showLinear": true
        }),
        true,
    );
    let ts = textos_svg(&svg);
    assert!(ts.contains(&"int m[2][3] | Base: 0x1000 | sizeof: 4B".to_string()));
    assert!(ts.contains(&"0x1010".to_string()));
    assert!(ts.contains(&"[1][2]".to_string()));
    assert!(svg.contains("fila por fila"));

    let gris = PALETA_TINTA.fill_highlight.as_ref();
    let base_svg = render(json!({"type": "matrix", "values": [[1, 2], [3, 4]]}), true);
    assert_eq!(base_svg.matches(gris).count(), 0);
    assert!(!base_svg.contains("0x1000"));
    assert!(!base_svg.contains("fila por fila"));

    let hl_str = render(
        json!({"type": "matrix", "values": [[1, 2], [3, 4]], "highlight": "1,0"}),
        true,
    );
    assert_eq!(hl_str.matches(gris).count(), 1);

    let hl_arr = render(
        json!({"type": "matrix", "values": [[1, 2], [3, 4]], "highlight": [[0, 0], [1, 1]]}),
        true,
    );
    assert_eq!(hl_arr.matches(gris).count(), 2);

    let hl_row = render(
        json!({"type": "matrix", "values": [[1, 2], [3, 4]], "highlightRows": [0]}),
        true,
    );
    assert_eq!(hl_row.matches(gris).count(), 2);

    let hl_col_lin = render(
        json!({"type": "matrix", "values": [[1, 2], [3, 4]], "highlightCols": [1], "showLinear": true}),
        true,
    );
    assert_eq!(hl_col_lin.matches(gris).count(), 4);

    let blank = render(
        json!({"type": "matrix", "values": [[1, 2], [3, 4]], "blankValues": true}),
        true,
    );
    assert!(!blank.contains(">3<"));
    assert!(blank.contains("stroke-dasharray"));

    let diez = render(
        json!({"type": "matrix", "values": vec![vec![0,1,2,3,4,5,6,7,8,9]; 10]}),
        true,
    );
    assert_eq!(diez.matches(">9<").count(), 10);
}

#[test]
fn matrix_mapping_vista_logica_arreglo_plano_y_cuentas() {
    let svg = render(
        json!({
            "type": "matrix",
            "variant": "mapping",
            "values": [[1, 2, 3], [4, 5, 6]],
            "showAddresses": true,
            "trace": "1,2"
        }),
        true,
    );
    let ts = textos_svg(&svg);
    assert!(ts.contains(&"int m[2][3]".to_string()));
    assert!(ts.contains(&"[5]".to_string()));
    assert!(ts.contains(&"(1,2)".to_string()));
    assert!(ts.contains(&"0x1014".to_string()));
    assert!(ts.contains(&"fila 1: [3..5]".to_string()));
    assert!(ts.iter().any(|t| t.starts_with("k = i * 3 + j")));
    assert!(ts.contains(&"m[1][2] → k = 1 * 3 + 2 = 5 → 0x1000 + 5 * 4 = 0x1014".to_string()));
    assert!(svg.contains("<path d=\"M ") && svg.contains(" C "));

    // Por columnas, en el heap: k = j * F + i.
    let col = render(
        json!({
            "type": "matrix",
            "variant": "mapping",
            "storage": "heap",
            "order": "column",
            "values": [[1, 2, 3], [4, 5, 6]],
            "trace": [[1, 0]]
        }),
        true,
    );
    let tc = textos_svg(&col);
    assert!(tc.iter().any(|t| t.starts_with("int *m = malloc(2 * 3")));
    assert!(tc.contains(&"m[0 * 2 + 1] = m[1]".to_string()));
    assert!(tc.contains(&"columna 2".to_string()));
    // El arreglo plano por columnas: 1 4 2 5 3 6.
    let valores: Vec<&String> = tc
        .iter()
        .filter(|t| t.len() == 1 && t.chars().all(|c| c.is_ascii_digit()))
        .collect();
    assert_eq!(
        valores[6..].iter().map(|s| s.as_str()).collect::<String>(),
        "142536"
    );

    // Para completar: sin flechas, sin (i, j), sin rótulos de tramo ni resultados.
    let blank = render(
        json!({
            "type": "matrix",
            "variant": "mapping",
            "values": [[1, 2], [3, 4]],
            "showAddresses": true,
            "trace": [[1, 1]],
            "blankMapping": true
        }),
        true,
    );
    let tb = textos_svg(&blank);
    assert!(!tb.contains(&"(1,1)".to_string()));
    assert!(!tb.iter().any(|t| t.starts_with("fila 0")));
    assert!(tb.iter().any(|t| t.contains("k = 1 * 2 + 1 = ____")));
    assert!(!blank.contains(" C "));
}

#[test]
fn matrix_mapping_errores() {
    assert!(
        render_err(json!({"type": "matrix", "variant": "mapping", "order": "column"}))
            .contains("storage: heap")
    );
    assert!(
        render_err(json!({"type": "matrix", "variant": "mapping", "order": "diagonal"}))
            .contains("row o column")
    );
    assert!(
        render_err(json!({"type": "matrix", "variant": "mapping", "storage": "pila"}))
            .contains("static o heap")
    );
    assert!(render_err(
        json!({"type": "matrix", "variant": "mapping", "rows": 2, "cols": 2, "trace": "2,0"})
    )
    .contains("fuera de la matriz"));
    assert!(
        render_err(json!({"type": "matrix", "variant": "mapping", "rows": 5, "cols": 5}))
            .contains("hasta 24")
    );
}

#[test]
fn matrix_dynamic_pointers_jagged_owner_zones_y_flat() {
    let dyn_svg = render(
        json!({
            "type": "matrix",
            "variant": "dynamic",
            "name": "t",
            "values": [[1, 2, 3], null, [4]],
            "showAddresses": true,
            "baseAddr": "0x2000",
            "rowAddresses": ["0x3000", "", "0x5000"]
        }),
        true,
    );
    let ts = textos_svg(&dyn_svg);
    assert!(ts.contains(&"int **t".to_string()));
    assert!(ts.contains(&"t[1]".to_string()));
    assert!(ts.contains(&"NULL".to_string()));
    assert!(ts.contains(&"0x3000".to_string()));
    assert!(ts.contains(&"0x5000".to_string()));
    assert!(dyn_svg.contains(r#"width="168" height="40" fill="none""#));
    assert!(dyn_svg.contains(r#"width="56" height="40" fill="none""#));
    assert!(!ts.contains(&"largos".to_string()));

    // `pointers` es alias de `dynamic`
    let ptr_svg = render(
        json!({"type": "matrix", "variant": "pointers", "values": [[1]]}),
        true,
    );
    assert!(ptr_svg.contains(">int **m<"));

    // `jagged` con largos por defecto y personalizados
    let jag = render(
        json!({"type": "matrix", "variant": "jagged", "values": [[1, 2, 3], [4], null, [7, 8]]}),
        true,
    );
    let ts_jag = textos_svg(&jag);
    assert!(ts_jag.contains(&"int **m | size_t largos[4]".to_string()));
    assert!(ts_jag.contains(&"largos".to_string()));
    assert!(ts_jag.contains(&"3".to_string()));
    assert!(ts_jag.contains(&"1".to_string()));
    assert!(ts_jag.contains(&"0".to_string()));
    assert!(ts_jag.contains(&"2".to_string()));

    let jag_custom = render(
        json!({"type": "matrix", "variant": "jagged", "values": [[1, 2]], "lengths": [5], "lengthsName": "tam", "blankLengths": false}),
        true,
    );
    let ts_jc = textos_svg(&jag_custom);
    assert!(ts_jc.contains(&"tam".to_string()));
    assert!(ts_jc.contains(&"5".to_string()));

    let jag_blank_len = render(
        json!({"type": "matrix", "variant": "jagged", "values": [[1, 2, 3]], "blankLengths": true}),
        true,
    );
    assert!(jag_blank_len.contains(">3<"));
    assert_eq!(jag_blank_len.matches("stroke-dasharray").count(), 1);

    // `jagged` con centinela
    let jag_sent = render(
        json!({"type": "matrix", "variant": "jagged", "sentinel": -1, "values": [[3, 1], [2]]}),
        true,
    );
    assert!(jag_sent.contains("centinela: -1"));
    assert_eq!(jag_sent.matches(">-1<").count(), 2);
    assert!(!jag_sent.contains(">largos<"));

    let jag_sent_len = render(
        json!({"type": "matrix", "variant": "jagged", "sentinel": -1, "values": [[3, 1], [2]], "showLengths": true}),
        true,
    );
    assert!(jag_sent_len.contains(">largos<"));

    // Direcciones simbólicas
    let simb = render(
        json!({
            "type": "matrix",
            "variant": "jagged",
            "name": "mat",
            "values": [[1], [2, 3]],
            "showAddresses": true,
            "baseAddr": "@M",
            "rowAddresses": ["@F0", "@F1"],
            "lengthsType": "int"
        }),
        true,
    );
    let ts_simb = textos_svg(&simb);
    assert!(ts_simb.contains(&"@M".to_string()));
    assert!(ts_simb.contains(&"@F1".to_string()));
    assert!(ts_simb.contains(&"← @F0".to_string()));
    assert!(ts_simb.contains(&"int **mat | int largos[2]".to_string()));
    assert!(!ts_simb.iter().any(|t| t.starts_with("0x")));

    // `owner` + `zones`
    let dentada_duena = json!({
        "type": "matrix",
        "variant": "jagged",
        "name": "filas",
        "values": [[4, 8], [9]],
        "showAddresses": true,
        "baseAddr": "@F",
        "rowAddresses": ["@R0", "@R1"],
        "lengthsType": "int",
        "lengthsAddr": "@L",
        "zones": true,
        "owner": {
            "name": "d",
            "type": "dentada_t",
            "fields": ["n = 2", "largos -> lengths", "filas -> rows"]
        }
    });
    let svg_duena = render(dentada_duena.clone(), true);
    let ts_d = textos_svg(&svg_duena);
    for esperado in ["d (dentada_t)", "@L (largos: int[2])", "@F", "@L", "n"] {
        assert!(ts_d.contains(&esperado.to_string()), "falta {esperado}");
    }
    assert!(svg_duena.matches("<path").count() >= 2);

    let mut sin_dirs_duena = dentada_duena;
    sin_dirs_duena["blankAddrs"] = json!(true);
    let ts_sd = textos_svg(&render(sin_dirs_duena, true));
    assert!(!ts_sd.contains(&"@L".to_string()));

    // `flat` + `showLogical`
    let flat = render(
        json!({
            "type": "matrix",
            "variant": "flat",
            "values": [[1, 2, 3], [4, 5, 6]],
            "baseAddr": "0x1000",
            "showAddresses": true
        }),
        true,
    );
    let ts_flat = textos_svg(&flat);
    assert!(ts_flat.contains(&"[5]".to_string()));
    assert!(ts_flat.contains(&"(1,2)".to_string()));
    assert!(ts_flat.contains(&"0x1014".to_string()));
    assert!(flat.contains("malloc(2 * 3 * sizeof(int))"));
    assert!(flat.contains("m[i * 3 + j]"));

    let flat_sin = render(
        json!({
            "type": "matrix",
            "variant": "flat",
            "values": [[1, 2], [3, 4]],
            "showIndices": false,
            "showFormula": false
        }),
        true,
    );
    assert!(!flat_sin.contains(">[3]<"));
    assert!(flat_sin.contains(">(1,1)<"));
    assert!(!flat_sin.contains("i * 2"));

    let flat_log = render(
        json!({
            "type": "matrix",
            "variant": "flat",
            "values": [[1, 2]],
            "showLogical": true
        }),
        true,
    );
    let ts_log = textos_svg(&flat_log);
    assert_eq!(ts_log.iter().filter(|t| t.as_str() == "1").count(), 2);
    assert!(flat_log.contains("int m[1][2]"));
    assert!(flat_log.contains("<g transform="));
}

#[test]
fn matrix_todos_los_errores_de_referencia() {
    assert!(
        render_err(json!({"type": "matrix", "variant": "triangular"}))
            .contains("variante de matriz")
    );
    assert!(render_err(json!({"type": "matrix", "values": "1 2 3"})).contains("lista de filas"));
    assert!(render_err(json!({"type": "matrix", "highlight": "a,b"})).contains("highlight"));
    assert!(
        render_err(json!({"type": "matrix", "values": vec![vec![1]; 11]}))
            .contains("11 filas; el máximo es 10")
    );
    assert!(render_err(
        json!({"type": "matrix", "values": [vec![1, 2], (0..11).collect::<Vec<i32>>()]})
    )
    .contains("fila 1 de la matriz tiene 11 columnas"));
    assert!(render_err(
        json!({"type": "matrix", "values": (0..30).collect::<Vec<i32>>(), "cols": 2})
    )
    .contains("15 filas"));
    assert!(render_err(json!({"type": "matrix", "values": [[1], 5]}))
        .contains("cada fila de una matriz"));
    assert!(render_err(json!({"type": "matrix", "rows": 11}))
        .contains("'rows' de una matriz tiene que estar entre 1 y 10: 11"));
    assert!(render_err(json!({"type": "matrix", "cols": 12}))
        .contains("'cols' de una matriz tiene que estar entre 1 y 10: 12"));
    assert!(render_err(json!({"type": "matrix", "cols": 0})).contains("'cols'"));
    assert!(
        render_err(json!({"type": "matrix", "rows": "muchas"})).contains("tiene que ser un entero")
    );
    assert!(render_err(
        json!({"type": "matrix", "variant": "dynamic", "values": vec![vec![1]; 11]})
    )
    .contains("11 filas"));
    assert!(
        render_err(json!({"type": "matrix", "variant": "dynamic", "cols": 11})).contains("'cols'")
    );
    assert!(
        render_err(json!({"type": "matrix", "variant": "flat", "rows": 5, "cols": 5}))
            .contains("máximo")
    );
    assert!(render_err(json!({
        "type": "matrix",
        "variant": "jagged",
        "values": [[1]],
        "owner": {"name": "d", "fields": ["x -> otra"]}
    }))
    .contains("se espera rows"));
}

#[test]
fn linked_list_todas_las_variantes_cabecera_zonas_y_paletas() {
    for (variante, vals) in [
        ("singly", json!([10, 20, 30])),
        ("doubly", json!(["a", "b"])),
        ("circular", json!([1, 2, 3])),
        ("circular_doubly", json!([1, 2, 3])),
    ] {
        let svg = render(
            json!({"type": "linked_list", "variant": variante, "values": vals}),
            true,
        );
        assert!(svg.starts_with("<svg "));
        assert!(attr_int(&svg, "width") > 50);
        assert!(attr_int(&svg, "height") > 50);
    }

    // Paleta tinta vs color
    let tinta = render(json!({"type": "linked_list", "values": [1, 2]}), true);
    let color = render(json!({"type": "linked_list", "values": [1, 2]}), false);
    assert!(!tinta.contains("#1d4ed8"));
    assert!(color.contains("#1d4ed8"));

    // Direcciones hex desde YAML/JSON
    let hex_svg = render(
        json!({"type": "linked_list", "values": [1, 2], "addresses": [0x3B20, 0x7E10]}),
        true,
    );
    assert!(hex_svg.contains("0x3B20"));
    assert!(!hex_svg.contains("15136"));

    // Lista vacía
    let vacia = render(
        json!({"type": "linked_list", "headLabel": "cabeza", "values": []}),
        true,
    );
    let ts_v = textos_svg(&vacia);
    assert!(ts_v.contains(&"cabeza".to_string()));
    assert!(ts_v.contains(&"NULL".to_string()));
    assert!(!ts_v.contains(&"dato".to_string()));

    // Cursores + drawArrows: false + blankNextAddrs + blankValues
    let cur = render(
        json!({
            "type": "linked_list",
            "values": [10, 20, 30],
            "pointers": "ant:0, actual:1, final:2"
        }),
        true,
    );
    let ts_cur = textos_svg(&cur);
    for p in ["ant", "actual", "final"] {
        assert!(ts_cur.contains(&p.to_string()));
    }

    let blank_l = render(
        json!({
            "type": "linked_list",
            "values": [10, 20],
            "blankNextAddrs": true,
            "blankValues": true,
            "drawArrows": false
        }),
        true,
    );
    assert!(!blank_l.contains(">10<"));
    assert!(blank_l.contains(">sig:______<"));
    assert!(!blank_l.contains("marker-end="));

    // Sin claves nuevas: Dir: 0x4000
    let simple = render(json!({"type": "linked_list", "values": [1]}), true);
    assert!(textos_svg(&simple).contains(&"Dir: 0x4000".to_string()));
    assert!(!textos_svg(&simple).contains(&"Heap".to_string()));

    // Header + zones
    let con_cab = json!({
        "type": "linked_list",
        "values": [12, 25, 8],
        "addresses": ["@N1", "@N2", "@N3"],
        "nodeType": "nodo_t",
        "zones": {"stack": "Stack: main", "heap": "Heap"},
        "header": {
            "name": "mi_lista",
            "type": "lista_t",
            "fields": ["primero -> 0", "ultimo -> 2", "cant = 3"]
        }
    });
    let svg_cab = render(con_cab.clone(), true);
    let ts_cab = textos_svg(&svg_cab);
    assert!(ts_cab.contains(&"mi_lista (lista_t)".to_string()));
    assert!(!ts_cab.contains(&"HEAD".to_string()));
    for x in [
        "primero",
        "ultimo",
        "cant",
        "3",
        "@N1 (nodo_t)",
        "Stack: main",
        "Heap",
    ] {
        assert!(ts_cab.contains(&x.to_string()), "falta {x}");
    }
    assert_eq!(ts_cab.iter().filter(|t| t.as_str() == "@N3").count(), 1);

    let mut z_true = con_cab.clone();
    z_true["zones"] = json!(true);
    let ts_zt = textos_svg(&render(z_true, true));
    assert!(ts_zt.contains(&"Stack".to_string()) && ts_zt.contains(&"Heap".to_string()));

    // Errores de header
    let mut cab_fuera = con_cab.clone();
    cab_fuera["header"] = json!({"name": "l", "fields": ["ultimo -> 3"]});
    assert!(render_err(cab_fuera).contains("ultimo apunta al nodo"));

    for cab_mal in [
        json!({"name": "l"}),
        json!({"fields": []}),
        json!({"fields": ["sin separador"]}),
        json!("texto"),
    ] {
        let mut b = con_cab.clone();
        b["header"] = cab_mal;
        assert!(!render_err(b).is_empty());
    }
}

#[test]
fn stack_simple_vertical_multi_blank_y_errores() {
    let s1 = render(
        json!({"type": "stack", "values": [5, 9], "capacity": 4}),
        true,
    );
    let ts1 = textos_svg(&s1);
    assert!(ts1.contains(&"5".to_string()));
    assert!(ts1.contains(&"9".to_string()));
    assert!(ts1.contains(&"TOPE".to_string()));
    assert!(ts1.contains(&"0x1000".to_string()));
    assert!(ts1.contains(&"BASE | tope = 1".to_string()));

    let s_multi = render(
        json!({
            "type": "stack",
            "layout": "vertical_multi",
            "values": [1],
            "traceLabels": ["Inicio", "push(2)", "pop()"]
        }),
        true,
    );
    let ts_m = textos_svg(&s_multi);
    assert!(ts_m.contains(&"Inicio".to_string()));
    assert!(ts_m.contains(&"push(2)".to_string()));
    assert!(ts_m.contains(&"pop()".to_string()));
    assert_eq!(
        ts_m.iter()
            .filter(|t| t.as_str() == "BASE | tope = ___")
            .count(),
        2
    );

    let s_blank = render(
        json!({
            "type": "stack",
            "values": [5, 9],
            "blankValues": true,
            "blankPointers": true,
            "showAddresses": false
        }),
        true,
    );
    assert!(!s_blank.contains(">5<"));
    assert!(!s_blank.contains(">TOPE<"));
    assert!(!s_blank.contains("0x1000"));
    assert!(s_blank.contains(">BASE | tope = ___<"));

    // Título largo no se corta
    let titulo_largo = "P".repeat(50);
    let s_tit = render(
        json!({"type": "stack", "values": [1], "title": titulo_largo}),
        true,
    );
    assert!(attr_int(&s_tit, "width") as f64 >= 50.0 * 8.6);

    // Errores y tipos inválidos
    assert!(render_err(json!({"type": "stack", "values": 5})).contains("values"));
    assert!(
        render_err(json!({"type": "stack", "layout": "vertical_multi", "traceLabels": 5}))
            .contains("traceLabels")
    );
}

#[test]
fn queue_linear_y_circular_con_y_sin_panel() {
    let q_lin = render(
        json!({
            "type": "queue",
            "variant": "linear",
            "capacity": 6,
            "frontIndex": 1,
            "rearIndex": 3,
            "values": ["", "a", "b", "c"]
        }),
        true,
    );
    let ts_ql = textos_svg(&q_lin);
    assert!(ts_ql.contains(&"FRENTE".to_string()));
    assert!(ts_ql.contains(&"FINAL".to_string()));
    assert!(ts_ql.contains(&"a".to_string()));
    assert!(ts_ql.contains(&"c".to_string()));

    // frontIndex == rearIndex en linear no falla
    let q_eq = render(
        json!({
            "type": "queue",
            "variant": "linear",
            "frontIndex": 2,
            "rearIndex": 2,
            "values": ["", "", "x"]
        }),
        true,
    );
    assert!(q_eq.contains(">FRENTE<") && q_eq.contains(">FINAL<"));

    let q_circ = render(
        json!({
            "type": "queue",
            "variant": "circular",
            "capacity": 8,
            "frontIndex": 5,
            "rearIndex": 1,
            "values": ["z", "y"]
        }),
        true,
    );
    let ts_qc = textos_svg(&q_circ);
    assert!(ts_qc.contains(&"N = 8".to_string()));
    assert!(ts_qc.contains(&"FRENTE".to_string()));
    assert!(ts_qc.contains(&"FINAL".to_string()));
    assert!(q_circ.contains("Aritmética modular:"));
    assert_eq!(attr_int(&q_circ, "width"), 740 + 16);

    let q_circ_sin_panel = render(
        json!({
            "type": "queue",
            "variant": "circular",
            "capacity": 6,
            "frontIndex": 2,
            "rearIndex": 2,
            "showPanel": false
        }),
        true,
    );
    assert!(q_circ_sin_panel.contains(">FRENTE=FINAL<"));
    assert!(!q_circ_sin_panel.contains("Aritmética modular:"));
    assert_eq!(attr_int(&q_circ_sin_panel, "width"), 320 + 16);

    // Variante desconocida hace fallback a lineal
    let q_fallback = render(json!({"type": "queue", "variant": "priority"}), true);
    assert!(q_fallback.contains(">DESENCOLAR<"));

    assert!(render_err(json!({"type": "queue", "values": "abc"})).contains("values"));
}

#[test]
fn errores_con_prefijo_de_tipo_e_idempotencia() {
    let casos = [
        ("array", json!({"type": "array", "values": 5})),
        ("matrix", json!({"type": "matrix", "values": 5})),
        ("matrix", json!({"type": "matrix", "variant": "triangular"})),
        ("matrix", json!({"type": "matrix", "highlightRows": 5})),
        (
            "matrix",
            json!({"type": "matrix", "variant": "dynamic", "rowAddresses": 5}),
        ),
        (
            "matrix",
            json!({"type": "matrix", "variant": "jagged", "lengths": 5}),
        ),
        (
            "matrix",
            json!({"type": "matrix", "variant": "flat", "showLogical": true, "highlightRows": 5}),
        ),
        ("linked_list", json!({"type": "linked_list", "values": 5})),
        (
            "linked_list",
            json!({"type": "linked_list", "values": [1, 2], "addresses": 5}),
        ),
        (
            "linked_list",
            json!({"type": "linked_list", "values": [1, 2], "header": "mal"}),
        ),
        ("stack", json!({"type": "stack", "values": 5})),
        (
            "stack",
            json!({"type": "stack", "layout": "vertical_multi", "traceLabels": 5}),
        ),
        ("queue", json!({"type": "queue", "values": 5})),
        ("queue", json!({"type": "queue", "values": "abc"})),
    ];

    for (tipo, bloque) in casos {
        let err = render_err(bloque.clone());
        let prefijo = format!("{tipo}: ");
        assert!(
            err.starts_with(&prefijo),
            "se esperaba prefijo '{prefijo}' para {bloque}, obtenido: {err}"
        );
        let doble = format!("{prefijo}{prefijo}");
        assert!(
            !err.starts_with(&doble),
            "prefijo duplicado inesperado en {bloque}: {err}"
        );
    }

    // Recursión `showLogical` en `matrix` (caso válido + propagación sin doble prefijo)
    let flat_log = render(
        json!({
            "type": "matrix",
            "variant": "flat",
            "values": [[1, 2]],
            "showLogical": true
        }),
        true,
    );
    assert!(flat_log.contains("Vista lógica"));

    let mut lienzo = Lienzo::new(dibu_core::PALETA_TINTA.clone(), String::new());
    let sub_bloque = json!({"rows": 11})
        .as_object()
        .expect("objeto JSON")
        .clone();
    let err_recursivo = envolver_tipo("matrix", render_matrix(&mut lienzo, &sub_bloque))
        .expect_err("se esperaba ErrorDiagrama")
        .to_string();
    assert!(err_recursivo.starts_with("matrix: "));
    assert!(!err_recursivo.starts_with("matrix: matrix: "));
}

/// Las flechas (líneas con punta) de un SVG.
fn flechas(svg: &str) -> usize {
    svg.matches("marker-end=\"url(#flecha-main").count()
}

#[test]
fn matriz_java_irregular_distingue_null_de_largo_cero() {
    let svg = render(
        json!({"type": "matrix", "variant": "java", "name": "matriz",
                   "values": [[1, 2, 3], [4], null, []], "zones": true}),
        true,
    );
    let textos = textos_svg(&svg);
    assert!(
        svg.contains("int[][] matriz"),
        "declaración con sintaxis de Java"
    );
    assert!(
        textos.iter().any(|t| t == "null"),
        "la tercera fila es null"
    );
    assert!(
        textos.iter().any(|t| t == "int[] · length 0"),
        "la cuarta es un arreglo de largo 0"
    );
    assert!(
        textos.iter().any(|t| t == "int[] · length 3")
            && textos.iter().any(|t| t == "int[] · length 1")
    );
    assert!(textos.iter().any(|t| t == "int[][] · length 4"));
    // La variable y las tres filas no nulas: null no tiene flecha.
    assert_eq!(flechas(&svg), 4);
    assert!(textos.iter().any(|t| t == "Stack") && textos.iter().any(|t| t == "Heap"));
}

#[test]
fn matriz_java_rectangular_y_exterior_vacio() {
    let svg = render(
        json!({"type": "matrix", "variant": "java", "values": [[1, 2], [3, 4], [5, 6]]}),
        true,
    );
    assert_eq!(flechas(&svg), 4);
    assert_eq!(
        textos_svg(&svg)
            .iter()
            .filter(|t| *t == "int[] · length 2")
            .count(),
        3
    );
    let vacia = render(
        json!({"type": "matrix", "variant": "java", "name": "v", "values": []}),
        true,
    );
    assert!(textos_svg(&vacia).iter().any(|t| t == "int[][] · length 0"));
    assert_eq!(
        flechas(&vacia),
        1,
        "sólo la variable refiere al arreglo vacío"
    );
    let sin_valores = render(
        json!({"type": "matrix", "variant": "java", "rows": 2, "cols": 3}),
        true,
    );
    assert_eq!(flechas(&sin_valores), 3);
}

#[test]
fn matriz_java_enlaces_salen_de_su_indice() {
    let svg = render(
        json!({"type": "matrix", "variant": "java", "values": [[1], null, [2]]}),
        true,
    );
    // Las flechas de las filas salen de la celda [0] y de la [2] del arreglo exterior.
    let ys: Vec<f64> = svg
        .split("<line ")
        .skip(1)
        .filter(|l| l.contains("flecha-main"))
        .map(|l| {
            let y1 = l.split("y1=\"").nth(1).unwrap();
            y1[..y1.find('"').unwrap()].parse().unwrap()
        })
        .collect();
    assert_eq!(ys.len(), 3);
    assert!(
        ys[2] - ys[1] > 70.0,
        "la fila 1 es null: no sale nada de su celda"
    );
}

#[test]
fn matriz_java_errores_y_ejercicio() {
    assert!(
        render_err(json!({"type": "matrix", "variant": "java", "values": [1, 2]}))
            .contains("tiene que ser una lista (o null)")
    );
    let svg = render(
        json!({"type": "matrix", "variant": "java", "values": [[1, 2]], "blankValues": true, "blankLengths": true}),
        true,
    );
    let textos = textos_svg(&svg);
    assert!(!textos.iter().any(|t| t == "1"));
    assert!(textos.iter().any(|t| t == "int[] · length __"));
}

fn corte(n: usize, i: Option<i64>, f: Option<i64>, p: Option<i64>) -> Vec<usize> {
    indices_corte(n, i, f, p).unwrap().3
}

#[test]
fn indices_de_corte_como_python() {
    // Comparados con `list(range(*slice(i, f, p).indices(n)))` de Python.
    assert_eq!(corte(5, Some(1), Some(4), None), [1, 2, 3]);
    assert_eq!(corte(5, Some(-4), Some(-1), Some(2)), [1, 3]);
    assert_eq!(corte(5, None, None, Some(-1)), [4, 3, 2, 1, 0]);
    assert_eq!(corte(5, Some(2), Some(2), None), Vec::<usize>::new());
    assert_eq!(corte(5, Some(-10), Some(10), None), [0, 1, 2, 3, 4]);
    assert_eq!(corte(5, Some(10), Some(-10), Some(-2)), [4, 2, 0]);
    assert_eq!(corte(5, Some(3), Some(0), Some(-1)), [3, 2, 1]);
    assert_eq!(corte(0, None, None, Some(-1)), Vec::<usize>::new());
    assert!(indices_corte(5, None, None, Some(0))
        .unwrap_err()
        .0
        .contains("no puede ser 0"));
}

#[test]
fn secuencia_python_dibuja_el_corte() {
    let svg = render(
        json!({"type": "array", "variant": "python_sequence", "values": [2, 4, 7, 1, 8],
                   "showNegativeIndices": true, "showBoundaries": true,
                   "slice": {"start": -4, "stop": -1, "step": 2}}),
        true,
    );
    let textos = textos_svg(&svg);
    for t in [
        "a = [2, 4, 7, 1, 8]",
        "a[-4:-1:2]",
        "[4, 1]",
        "fin (excluido)",
        "inicio",
        "-5",
        "1º",
        "2º",
    ] {
        assert!(textos.iter().any(|x| x == t), "falta {t:?}: {textos:?}");
    }
    assert!(svg.contains(r#">5</text>"#), "la frontera n queda visible");
}

#[test]
fn secuencia_python_en_blanco_no_da_pistas() {
    let svg = render(
        json!({"type": "array", "variant": "python_sequence", "values": [2, 4, 7, 1, 8],
                   "showBoundaries": true, "slice": {"start": -4, "stop": -1, "step": 2, "blankSelection": true}}),
        true,
    );
    let textos = textos_svg(&svg);
    assert!(textos.iter().any(|t| t == "a[-4:-1:2]"));
    for pista in ["[4, 1]", "fin (excluido)", "inicio", "1º"] {
        assert!(
            !textos.iter().any(|t| t == pista),
            "pista {pista:?} en el ejercicio"
        );
    }
    let resuelto = render(
        json!({"type": "array", "variant": "python_sequence", "values": [2, 4], "slice": {"stop": 1}}),
        true,
    );
    assert!(
        resuelto
            .matches(PALETA_TINTA.fill_highlight.as_ref())
            .count()
            > svg.matches(PALETA_TINTA.fill_highlight.as_ref()).count()
    );
}

#[test]
fn secuencia_python_cadenas_tuplas_y_errores() {
    let s = render(
        json!({"type": "array", "variant": "python_sequence", "kind": "str", "values": "a b", "slice": {"step": -1}}),
        true,
    );
    let textos = textos_svg(&s);
    assert!(textos.iter().any(|t| t == "␣"), "el espacio se ve");
    assert!(textos.iter().any(|t| t == "&#x27;b a&#x27;"));
    let t = render(
        json!({"type": "array", "variant": "python_sequence", "kind": "tuple", "values": [3, 4], "slice": {"start": 1}}),
        true,
    );
    assert!(textos_svg(&t).iter().any(|x| x == "(4,)"));
    let vacia = render(
        json!({"type": "array", "variant": "python_sequence", "values": [], "slice": {"step": -1}}),
        true,
    );
    assert!(textos_svg(&vacia).iter().any(|x| x == "[]"));
    assert!(render_err(
        json!({"type": "array", "variant": "python_sequence", "values": [1], "slice": {"step": 0}})
    )
    .contains("no puede ser 0"));
    assert!(
        render_err(json!({"type": "array", "variant": "python_sequence", "kind": "set"}))
            .contains("list, tuple o str")
    );
    assert!(render_err(json!({"type": "array", "variant": "otra"})).contains("python_sequence"));
}

#[test]
fn array_limite_excluido_e_intervalo() {
    let s = render(
        json!({"type": "array", "values": [1, 2, 3], "pointers": "p:0, fin:3", "range": {"start": 1, "stop": 3, "order": "reverse"}}),
        true,
    );
    assert!(
        s.contains(">fin<"),
        "el puntero al límite ya no se descarta"
    );
    assert_eq!(s.matches(">[3]<").count(), 0, "sin una celda a[3]");
    assert!(s.contains(">[1, 3)<") && s.contains(">2<"));
    let vacio = render(
        json!({"type": "array", "values": [1, 2], "range": {"start": 2, "stop": 2}}),
        true,
    );
    assert!(vacio.contains("vacío"));
    let oculto = render(
        json!({"type": "array", "values": [1, 2], "range": {"start": 0, "stop": 1, "blank": true}}),
        true,
    );
    assert!(!oculto.contains(">[0, 1)<"));
    assert!(
        render_err(json!({"type": "array", "values": [1], "range": {"stop": 2}}))
            .contains("entre 0 y 1")
    );
}

#[test]
fn cadena_c_terminador_y_capacidad() {
    let s = render(
        json!({"type": "array", "variant": "c_string", "bytes": ["a", "\\0", "b", 0], "capacity": 6}),
        true,
    );
    assert!(
        s.contains("strlen(s) = 1 · capacidad = 6"),
        "el primer NUL fija la longitud"
    );
    assert_eq!(
        s.matches("&#x27;\\0&#x27;").count(),
        2,
        "los dos NUL se ven"
    );
    assert!(s.contains(">después del terminador<") && s.contains(">sin datos<"));
    let sin = render(
        json!({"type": "array", "variant": "c_string", "text": "hola", "capacity": 4}),
        true,
    );
    assert!(sin.contains("sin terminador") && !sin.contains("strlen(s) ="));
    let blanco = render(
        json!({"type": "array", "variant": "c_string", "text": "ab", "blankLength": true}),
        true,
    );
    assert!(blanco.contains("strlen(s) = ______") && !blanco.contains("strlen = 2"));
    assert!(render_err(
        json!({"type": "array", "variant": "c_string", "text": "hola", "capacity": 3})
    )
    .contains("no entran"));
}

#[test]
fn cola_circular_por_frente_y_cantidad() {
    let s = render(
        json!({"type": "queue", "variant": "ring", "capacity": 5, "frontIndex": 4, "values": [7, 9]}),
        true,
    );
    // El 7 en la celda 4 y el 9 en la 0: el 9 se dibuja antes (más a la izquierda).
    assert!(s.find(">9<").unwrap() < s.find(">7<").unwrap());
    assert!(
        s.contains(">último = 0<") && s.contains(">siguiente = 1<") && s.contains(">cantidad = 2<")
    );
    let llena = render(
        json!({"type": "queue", "variant": "deque", "capacity": 3, "frontIndex": 1, "values": [1, 2, 3], "blank": ["count", "last"]}),
        true,
    );
    assert!(
        llena.contains(">cantidad = ____<")
            && llena.contains(">último = ____<")
            && llena.contains("quitar del final")
    );
    let vacia = render(
        json!({"type": "queue", "variant": "ring", "capacity": 3, "frontIndex": 2, "values": []}),
        true,
    );
    assert!(vacia.contains("— (vacía)"));
    assert!(render_err(json!({"type": "queue", "variant": "ring", "capacity": 2, "frontIndex": 0, "values": [1, 2, 3]})).contains("no entran"));
}

#[test]
fn matriz_con_punteros_a_un_bloque() {
    let s = render(
        json!({"type": "matrix", "variant": "row_pointers", "values": [[1, 2, 3], [4, 5, 6]]}),
        true,
    );
    assert!(s.contains("fila 1: desde [3]") && s.contains("free(m[0]); free(m);"));
    let blanco = render(
        json!({"type": "matrix", "variant": "row_pointers", "rows": 2, "cols": 2, "blankPointers": true}),
        true,
    );
    assert_eq!(
        blanco
            .split("</defs>")
            .nth(1)
            .unwrap()
            .matches("<path d=\"M ")
            .count(),
        1,
        "sólo m → la tabla"
    );
}

#[test]
fn array_con_cabecera_y_vuelta_circular() {
    let s = render(
        json!({"type": "array", "values": [10, 20, 30, "", ""], "circular": true,
            "header": {"name": "struct pila", "fields": ["elementos -> 0", "tope = 3", "datos2 -> 2"]}}),
        true,
    );
    let t = textos_svg(&s);
    assert!(t.contains(&"struct pila".to_string()) && t.contains(&"tope".to_string()));
    assert!(t.contains(&"[4] → [0]: índice % 5".to_string()));
    assert!(
        !t.contains(&"Valor:".to_string()),
        "con cabecera, sin los rótulos de fila"
    );
    assert!(s.matches("flecha-main").count() >= 3);
    let e =
        render_err(json!({"type": "array", "values": [1, 2], "header": {"fields": ["p -> 5"]}}));
    assert!(e.contains("apunta a la celda '5'"), "{e}");
    let e = render_err(json!({"type": "array", "values": [1], "header": "mal"}));
    assert!(e.contains("fields"), "{e}");
}

#[test]
fn stack_celdas_anchas_y_multilinea() {
    let ancho_largo = render(
        json!({
            "type": "stack",
            "title": "Mapa de segmentos de un proceso (direcciones bajas → altas)",
            "values": [
                "Text (código)",
                "Data (inicializadas)",
                "BSS (sin valor)",
                "Heap ↑ (malloc)",
                "... libre ...",
                "↓ Stack (locales)"
            ]
        }),
        true,
    );
    let corto = render(json!({"type": "stack", "values": [1, 2]}), true);
    assert!(
        attr_int(&ancho_largo, "width") > attr_int(&corto, "width"),
        "las etiquetas largas deben ensanchar las celdas"
    );

    let multilinea = render(
        json!({
            "type": "stack",
            "values": ["Text\n(código)", "Data\\n(inicializadas)", "... libre ..."]
        }),
        true,
    );
    let ts = textos_svg(&multilinea);
    assert!(ts.contains(&"Text".to_string()) && ts.contains(&"(código)".to_string()));
    assert!(ts.contains(&"Data".to_string()) && ts.contains(&"(inicializadas)".to_string()));
    let una_linea = render(
        json!({
            "type": "stack",
            "values": ["Text (código)", "Data (inicializadas)", "... libre ..."]
        }),
        true,
    );
    assert!(
        attr_int(&multilinea, "height") > attr_int(&una_linea, "height"),
        "las celdas multilínea deben agregar espacio vertical"
    );
}
