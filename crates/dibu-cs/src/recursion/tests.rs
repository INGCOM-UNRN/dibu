
use super::*;
use dibu_core::leer_bloques;
use serde_json::json;

fn reg_test() -> Registro {
    let mut r = Registro::new();
    registrar(&mut r);
    r
}

fn bloque_de(v: Value) -> Bloque {
    v.as_object().cloned().unwrap_or_default()
}

fn render_val(v: Value, tinta: bool) -> Result<String, ErrorDiagrama> {
    let reg = reg_test();
    reg.renderizar(&bloque_de(v), tinta)
}

fn extraer_textos(svg: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = svg;
    while let Some(pos) = rest.find("<text ") {
        let after_tag = &rest[pos..];
        if let Some(gt) = after_tag.find('>') {
            let inner = &after_tag[gt + 1..];
            if let Some(end) = inner.find("</text>") {
                out.push(inner[..end].to_string());
                rest = &inner[end + 7..];
                continue;
            }
        }
        break;
    }
    out
}

fn extraer_attrs(svg: &str, attr: &str) -> Option<f64> {
    let pat = format!(r#"{attr}=""#);
    let idx = svg.find(&pat)?;
    let resto = &svg[idx + pat.len()..];
    let fin = resto.find('"')?;
    resto[..fin].parse::<f64>().ok()
}

fn en_orden(nodo: &Option<Box<Nodo>>) -> Vec<String> {
    match nodo {
        None => Vec::new(),
        Some(n) => {
            let mut v = en_orden(&n.izq);
            v.push(n.valor.clone());
            v.extend(en_orden(&n.der));
            v
        }
    }
}

fn pila_llamadas_fixture() -> Value {
    json!({
        "type": "call_stack",
        "showAddresses": true,
        "showTypes": true,
        "frames": [
            {
                "function": "main",
                "vars": [
                    {"name": "a", "value": 3, "type": "int"},
                    {"name": "b", "value": 7, "type": "int"}
                ]
            },
            {
                "function": "intercambiar",
                "returnTo": "main",
                "params": [
                    {"name": "x", "value": "&a", "type": "int *"},
                    {"name": "y", "value": "&b", "type": "int *"}
                ],
                "vars": ["aux = 3"]
            }
        ],
        "pointers": "1.x -> 0.a; intercambiar.y -> main.b"
    })
}

fn fib3_fixture() -> Value {
    json!({
        "call": "fib(3)",
        "returns": 2,
        "children": [
            {
                "call": "fib(2)",
                "returns": 1,
                "children": [
                    {"call": "fib(1)", "returns": 1},
                    {"call": "fib(0)", "returns": 0}
                ]
            },
            {"call": "fib(1)", "returns": 1}
        ]
    })
}

// --- call_stack ---

#[test]
fn pila_de_llamadas_marcos_direcciones_y_punteros() {
    let svg = render_val(pila_llamadas_fixture(), true).unwrap();
    assert!(svg.starts_with("<svg ") && svg.ends_with("</svg>"));
    assert!(svg.contains(">intercambiar(x, y)<"));
    assert!(svg.contains(">main()<"));
    assert!(svg.contains(">vuelve a main<"));
    assert!(svg.contains(">int * x<"));
    assert!(svg.contains(">&amp;a<"));
    assert!(svg.contains(">3<"));
    let addrs: Vec<String> = extraer_textos(&svg)
        .into_iter()
        .filter(|t| t.starts_with("0x"))
        .collect();
    assert_eq!(
        addrs,
        vec!["0x7FFC", "0x7FF8", "0x7FF0", "0x7FE8", "0x7FE4"]
    );
    assert_eq!(svg.matches("marker-end").count(), 2);
}

#[test]
fn pila_de_llamadas_en_el_tiempo() {
    let svg = render_val(
        json!({
            "type": "call_stack",
            "steps": [
                {
                    "label": "llama a fact(2)",
                    "frames": [
                        {"function": "main", "vars": {"r": "?"}},
                        {"function": "fact", "params": {"n": 2}}
                    ]
                },
                {
                    "label": "fact(1) devuelve 1",
                    "frames": [
                        {"function": "main", "vars": {"r": "?"}},
                        {"function": "fact", "params": {"n": 2}},
                        {"function": "fact", "params": {"n": 1}, "returns": 1, "popped": true}
                    ]
                }
            ]
        }),
        true,
    )
    .unwrap();
    assert!(svg.contains(">llama a fact(2)<"));
    assert!(svg.contains(">fact(1) devuelve 1<"));
    assert!(svg.contains(">devolvió 1<"));
    assert!(svg.contains(r#"stroke-dasharray="5 3""#));
    assert_eq!(svg.matches(">fact(n)<").count(), 3);
}

#[test]
fn pila_de_llamadas_rotulos_largos_no_se_pisan() {
    let rotulo = "segunda llamada, antes de c++";
    let svg = render_val(
        json!({
            "type": "call_stack",
            "steps": [
                {"label": rotulo, "frames": [{"function": "f"}]},
                {"label": rotulo, "frames": [{"function": "f"}]}
            ]
        }),
        true,
    )
    .unwrap();
    let needle = format!(">{rotulo}<");
    let mut xs = Vec::new();
    let mut rest = svg.as_str();
    while let Some(idx) = rest.find(&needle) {
        let prefix = &rest[..idx];
        if let Some(x_pos) = prefix.rfind(r#"<text x=""#) {
            let after = &prefix[x_pos + 9..];
            if let Some(end) = after.find('"') {
                if let Ok(x) = after[..end].parse::<f64>() {
                    xs.push(x);
                }
            }
        }
        rest = &rest[idx + needle.len()..];
    }
    assert_eq!(xs.len(), 2);
    let min_sep = rotulo.chars().count() as f64 * 7.0;
    assert!(xs[1] - xs[0] >= min_sep);
    let width = extraer_attrs(&svg, "width").unwrap();
    assert!(width - 8.0 >= xs[1] + min_sep);
}

#[test]
fn pila_de_llamadas_en_blanco() {
    let mut v = pila_llamadas_fixture();
    v["blankValues"] = json!(true);
    v["blankAddrs"] = json!(true);
    let svg = render_val(v, true).unwrap();
    assert!(!svg.contains(">7<"));
    assert!(svg.contains(">0x____<"));
}

#[test]
fn pila_de_llamadas_errores_exactos() {
    let casos = [
        (json!({"type": "call_stack"}), "lista de marcos"),
        (
            json!({"type": "call_stack", "frames": []}),
            "lista de marcos",
        ),
        (
            json!({"type": "call_stack", "frames": [123]}),
            "el marco 0 necesita 'function'",
        ),
        (
            json!({"type": "call_stack", "frames": [{"vars": {"x": 1}}]}),
            "necesita 'function'",
        ),
        (
            json!({"type": "call_stack", "frames": [{"function": "main", "vars": {"x": 1}}], "pointers": "0.x -> 0.z"}),
            "no tiene la variable 'z'",
        ),
        (
            json!({"type": "call_stack", "frames": [{"function": "main", "vars": {"x": 1}}], "pointers": "0.x"}),
            "flecha",
        ),
        (
            json!({"type": "call_stack", "frames": vec![json!({"function": "f"}); 11]}),
            "el máximo es 10",
        ),
        (
            json!({"type": "call_stack", "steps": vec![json!({"frames": [{"function": "main"}]}); 9]}),
            "el máximo es 8",
        ),
        (
            json!({"type": "call_stack", "frames": false}),
            "lista de marcos",
        ),
        (json!({"type": "call_stack", "steps": false}), "'steps'"),
        (
            json!({"type": "call_stack", "steps": 5}),
            "'steps' tiene que ser una lista",
        ),
        (
            json!({"type": "call_stack", "steps": []}),
            "'steps' tiene que ser una lista",
        ),
        (
            json!({"type": "call_stack", "steps": [{"frames": []}]}),
            "paso 0: 'frames'",
        ),
        (
            json!({"type": "call_stack", "frames": [{"function": "m", "params": 5}]}),
            "diccionario o lista",
        ),
        (
            json!({"type": "call_stack", "frames": [{"function": "m", "vars": false}]}),
            "diccionario o lista",
        ),
        (
            json!({"type": "call_stack", "frames": [{"function": "m", "vars": [123]}]}),
            "variable inválida",
        ),
        (
            json!({"type": "call_stack", "frames": [{"function": "m"}], "pointers": "invalido -> 0.x"}),
            "referencia",
        ),
        (
            json!({"type": "call_stack", "frames": [{"function": "m"}], "pointers": ".x -> 0.x"}),
            "referencia",
        ),
        (
            json!({"type": "call_stack", "frames": [{"function": "m"}], "pointers": "9.x -> 0.x"}),
            "no hay marco '9'",
        ),
        (
            json!({"type": "call_stack", "frames": [{"function": "m"}], "pointers": "noexiste.x -> 0.x"}),
            "no hay marco 'noexiste'",
        ),
        (
            json!({"type": "call_stack", "frames": [{"function": "m"}], "pointers": 123}),
            "'pointers'",
        ),
        (
            json!({"type": "call_stack", "steps": [123]}),
            "el paso 0 tiene que tener 'frames'",
        ),
    ];
    for (bloque, esperado) in casos {
        let err = render_val(bloque, true).unwrap_err().to_string();
        assert!(
            err.starts_with("call_stack: "),
            "error '{err}' no empieza con 'call_stack: '"
        );
        assert!(
            err.contains(esperado),
            "error '{err}' no contiene '{esperado}'"
        );
    }
}

// --- call_tree ---

#[test]
fn arbol_de_llamadas_temas_y_paletas() {
    let bloque = json!({
        "type": "call_tree",
        "root": fib3_fixture(),
        "showOrder": true,
        "levelCosts": ["1", "2", "2"],
        "total": "2^n"
    });
    let svg_tinta = render_val(bloque.clone(), true).unwrap();
    let svg_color = render_val(bloque, false).unwrap();
    assert!(extraer_attrs(&svg_tinta, "width").unwrap() > 50.0);
    assert!(extraer_attrs(&svg_tinta, "height").unwrap() > 50.0);
    assert!(!svg_tinta.contains("#1d4ed8"));
    assert!(svg_color.contains("#1d4ed8"));
}

#[test]
fn arbol_de_llamadas_orden_y_retornos() {
    let svg = render_val(
        json!({
            "type": "call_tree",
            "root": fib3_fixture(),
            "showOrder": true
        }),
        true,
    )
    .unwrap();
    let textos = extraer_textos(&svg);
    assert_eq!(textos.iter().filter(|t| *t == "fib(1)").count(), 2);
    assert!(textos.iter().any(|t| t == "→ 2"));
    let digitos: Vec<String> = textos
        .into_iter()
        .filter(|t| !t.is_empty() && t.chars().all(|ch| ch.is_ascii_digit()))
        .collect();
    assert_eq!(digitos, vec!["1", "2", "3", "4", "5"]);
}

#[test]
fn arbol_de_llamadas_el_padre_queda_sobre_sus_hijos() {
    let svg = render_val(
        json!({
            "type": "call_tree",
            "root": {"call": "a", "children": ["b", "c"]}
        }),
        true,
    )
    .unwrap();
    let mut xs = BTreeMap::new();
    for nombre in ["a", "b", "c"] {
        let pat = format!(">{nombre}</text>");
        let idx = svg.find(&pat).unwrap();
        let prefix = &svg[..idx];
        let xp = prefix.rfind(r#"<text x=""#).unwrap();
        let after = &prefix[xp + 9..];
        let end = after.find('"').unwrap();
        let x: f64 = after[..end].parse().unwrap();
        xs.insert(nombre, x);
    }
    assert!(xs["b"] < xs["a"] && xs["a"] < xs["c"]);
    assert!((xs["a"] - (xs["b"] + xs["c"]) / 2.0).abs() < 1e-6);
}

#[test]
fn arbol_de_llamadas_en_blanco_y_costos() {
    let bloque = json!({
        "type": "call_tree",
        "root": fib3_fixture(),
        "blankReturns": true,
        "levelCosts": ["n", "2n"],
        "total": "n^2"
    });
    let textos = extraer_textos(&render_val(bloque.clone(), true).unwrap());
    assert!(!textos.iter().any(|t| t == "→ 2"));
    assert!(textos.iter().any(|t| t == "costo del nivel"));
    assert!(textos.iter().any(|t| t == "2n"));
    assert!(textos.iter().any(|t| t == "T(n) = n^2"));

    let sin_llamadas = extraer_textos(
        &render_val(
            json!({
                "type": "call_tree",
                "root": fib3_fixture(),
                "blankCalls": true
            }),
            true,
        )
        .unwrap(),
    );
    assert!(!sin_llamadas.iter().any(|t| t == "fib(3)"));

    let mut blc = bloque;
    blc["blankLevelCosts"] = json!(true);
    let sin_costos = extraer_textos(&render_val(blc, true).unwrap());
    assert!(!sin_costos.iter().any(|t| t == "n"));

    // Casos edge falsy no-nulos: levelCosts: false, total: 0, root escalar
    let falsy = render_val(
        json!({
            "type": "call_tree",
            "root": "f(0)",
            "levelCosts": false,
            "total": 0
        }),
        true,
    )
    .unwrap();
    let ft = extraer_textos(&falsy);
    assert!(ft.iter().any(|t| t == "costo del nivel"));
    assert!(ft.iter().any(|t| t == "T(n) = 0"));
}

#[test]
fn arbol_de_llamadas_errores_y_tipos_malformados() {
    let casos = [
        (json!({"type": "call_tree"}), "root"),
        (json!({"type": "call_tree", "root": null}), "root"),
        (json!({"type": "call_tree", "root": ""}), "root"),
        (json!({"type": "call_tree", "root": {"returns": 1}}), "call"),
        (
            json!({"type": "call_tree", "root": {"call": "f", "children": [{"returns": 1}]}}),
            "call",
        ),
        (
            json!({"type": "call_tree", "root": {"call": "f", "children": 5}}),
            "'children' de un árbol de llamadas tiene que ser una lista",
        ),
        (
            json!({
                "type": "call_tree",
                "root": {"call": "f", "children": vec!["g"; 40]}
            }),
            "máximo",
        ),
        (
            json!({
                "type": "call_tree",
                "root": {"call": "f"},
                "highlight": 5
            }),
            "'highlight' tiene que ser una lista",
        ),
        (
            json!({
                "type": "call_tree",
                "root": {"call": "f"},
                "levelCosts": 5
            }),
            "'levelCosts'",
        ),
    ];
    for (bloque, esperado) in casos {
        let err = render_val(bloque, true).unwrap_err().to_string();
        assert!(
            err.starts_with("call_tree: "),
            "error '{err}' no empieza con 'call_tree: '"
        );
        assert!(
            err.contains(esperado),
            "error '{err}' no contiene '{esperado}'"
        );
    }
}

// --- tree + construir_arbol ---

#[test]
fn tree_bloques_de_test_diagramas() {
    let bloques = [
        json!({"type": "tree", "variant": "bst", "insert": [8, 3, 10, 1, 6]}),
        json!({"type": "tree", "variant": "avl", "insert": [1, 2, 3, 4, 5]}),
        json!({"type": "tree", "variant": "heap", "values": [90, 70, 80, 30]}),
        json!({"type": "tree", "nodeStyle": "struct", "values": ["A", "B", "C"]}),
        json!({"type": "tree", "root": {"value": "+", "left": "x", "right": {"value": "*", "left": 2, "right": "y"}}}),
    ];
    for b in bloques {
        let svg = render_val(b.clone(), true).unwrap();
        assert!(extraer_attrs(&svg, "width").unwrap() > 50.0);
        assert!(extraer_attrs(&svg, "height").unwrap() > 50.0);
        if let Some(vals) = b.get("values").and_then(Value::as_array) {
            for v in vals {
                let s = texto(v);
                if !s.is_empty() {
                    assert!(svg.contains(&format!(">{s}<")));
                }
            }
        }
    }
}

#[test]
fn abb_por_inserciones() {
    let b = bloque_de(json!({
        "type": "tree",
        "variant": "bst",
        "insert": [50, 30, 70, 20, 40, 30]
    }));
    let raiz = construir_arbol(&b).unwrap().unwrap();
    assert_eq!(raiz.valor, "50");
    assert_eq!(en_orden(&Some(raiz)), vec!["20", "30", "40", "50", "70"]);
}

#[test]
fn avl_rebalancea_y_dibuja_balance() {
    let b_val = json!({
        "type": "tree",
        "variant": "avl",
        "insert": [10, 20, 30, 40, 50, 25]
    });
    let raiz = construir_arbol(&bloque_de(b_val.clone())).unwrap().unwrap();
    assert_eq!(raiz.valor, "30");
    assert_eq!(raiz.altura(), 3);
    assert_eq!(
        en_orden(&Some(raiz)),
        vec!["10", "20", "25", "30", "40", "50"]
    );
    let svg = render_val(b_val, true).unwrap();
    assert!(svg.contains(">-1<"));
}

#[test]
fn arbol_por_niveles_con_huecos() {
    let b = bloque_de(json!({
        "type": "tree",
        "values": ["A", "B", "C", "", "D", "null", "~"]
    }));
    let raiz = construir_arbol(&b).unwrap().unwrap();
    let izq = raiz.izq.as_ref().unwrap();
    assert!(izq.izq.is_none());
    assert_eq!(izq.der.as_ref().unwrap().valor, "D");
    let der = raiz.der.as_ref().unwrap();
    assert!(der.izq.is_none());
    assert!(der.der.is_none());
}

#[test]
fn heap_con_show_array_y_mas_de_16_valores() {
    let vals: Vec<i32> = (1..=20).rev().collect();
    let svg_con = render_val(
        json!({
            "type": "tree",
            "variant": "heap",
            "values": vals
        }),
        true,
    )
    .unwrap();
    assert!(svg_con.contains("Índice [i]:"));
    let g_start = svg_con.find("<g transform=").unwrap();
    let sub_g = &svg_con[g_start..];
    assert_eq!(sub_g.matches("<rect ").count(), 16);
    assert!(sub_g.contains(">[15]<"));
    assert!(!sub_g.contains(">[16]<"));
    assert!(svg_con.contains(">[19]<")); // nodo del árbol sí llega a [19]

    let svg_sin = render_val(
        json!({
            "type": "tree",
            "variant": "heap",
            "values": [90, 70, 80],
            "showArray": false
        }),
        true,
    )
    .unwrap();
    assert!(!svg_sin.contains("Índice [i]:"));
}

#[test]
fn tree_variantes_estilo_utf8_nan_y_errores() {
    let svg_nan = render_val(
        json!({
            "type": "tree",
            "variant": "bst",
            "insert": ["NaN", "inf", "ábaco", "ñoño", "1e308"],
            "highlight": ["ábaco"],
            "nullLeaves": true
        }),
        false,
    )
    .unwrap();
    assert!(svg_nan.contains(">ábaco<"));
    assert!(svg_nan.contains(">ñoño<"));
    assert!(svg_nan.contains(">NULL<"));
    assert!(svg_nan.contains("#fef3c7")); // fillHighlight color

    let svg_struct = render_val(
        json!({
            "type": "tree",
            "nodeStyle": "struct",
            "values": ["A", "B"],
            "blankValues": true
        }),
        true,
    )
    .unwrap();
    assert!(svg_struct.contains(">*izq<"));
    assert!(svg_struct.contains(">*der<"));
    assert!(!svg_struct.contains(">A<"));

    let err_vacio = render_val(json!({"type": "tree", "values": []}), true)
        .unwrap_err()
        .to_string();
    assert!(err_vacio.starts_with("tree: "));
    assert!(err_vacio.contains("el árbol no tiene nodos"));

    let err_ins = render_val(json!({"type": "tree", "insert": 5}), true)
        .unwrap_err()
        .to_string();
    assert!(err_ins.starts_with("tree: "));
    assert!(err_ins.contains("'insert' tiene que ser una lista"));

    // Smoke con leer_bloques YAML
    let bloques = leer_bloques("type: tree\ninsert: [2, 1]\n").unwrap();
    assert!(reg_test().renderizar(&bloques[0], true).is_ok());
}

#[test]
fn tree_errores_y_envolver_tipo_idempotente() {
    let casos = [
        (json!({"type": "tree"}), "el árbol no tiene nodos"),
        (
            json!({"type": "tree", "values": []}),
            "el árbol no tiene nodos",
        ),
        (
            json!({"type": "tree", "values": ["null"]}),
            "el árbol no tiene nodos",
        ),
        (
            json!({"type": "tree", "values": 5}),
            "'values' tiene que ser una lista",
        ),
        (
            json!({"type": "tree", "insert": 5}),
            "'insert' tiene que ser una lista",
        ),
        (
            json!({"type": "tree", "values": ["A"], "highlight": 5}),
            "'highlight' tiene que ser una lista",
        ),
        (
            json!({"type": "tree", "variant": "heap", "root": {"value": "A"}, "values": 5}),
            "'values' tiene que ser una lista",
        ),
    ];
    for (bloque, esperado) in casos {
        let err = render_val(bloque, true).unwrap_err().to_string();
        assert!(
            err.starts_with("tree: "),
            "error '{err}' no empieza con 'tree: '"
        );
        assert!(
            err.contains(esperado),
            "error '{err}' no contiene '{esperado}'"
        );
    }

    assert_eq!(
        envolver_tipo("tree", Ok((12.0, 34.0))).unwrap(),
        (12.0, 34.0)
    );
    let ya = envolver_tipo(
        "tree",
        Err(ErrorDiagrama::new("tree: mensaje ya prefijado")),
    )
    .unwrap_err()
    .to_string();
    assert_eq!(ya, "tree: mensaje ya prefijado");

    let falso_prefijo = envolver_tipo("tree", Err(ErrorDiagrama::new("tree_extra: otro")))
        .unwrap_err()
        .to_string();
    assert_eq!(falso_prefijo, "tree: tree_extra: otro");
}

#[test]
fn tree_y_call_tree_acotan_dos_sin_timeout() {
    let grande: Vec<i64> = (0..15_000).collect();
    let err = render_val(
        json!({"type": "tree", "variant": "binary", "insert": grande}),
        true,
    )
    .unwrap_err()
    .to_string();
    assert!(err.contains("máximo es 512"), "{err}");

    // 500 nodos (caso usado en stress test) renderizan rápido tanto en BST como en AVL
    let medio: Vec<i64> = (0..500).collect();
    let svg_bst = render_val(
        json!({"type": "tree", "variant": "bst", "insert": medio}),
        true,
    )
    .unwrap();
    assert!(svg_bst.starts_with("<svg "));
    let svg_avl = render_val(
        json!({"type": "tree", "variant": "avl", "insert": (0..500).collect::<Vec<i64>>()}),
        true,
    )
    .unwrap();
    assert!(svg_avl.starts_with("<svg "));

    // call_tree con > 40 nodos corta en parsear_llamada
    let mut hijos = Vec::new();
    for i in 0..45 {
        hijos.push(json!({"call": format!("f({i})")}));
    }
    let err_ct = render_val(
        json!({"type": "call_tree", "root": {"call": "root", "children": hijos}}),
        true,
    )
    .unwrap_err()
    .to_string();
    assert!(err_ct.contains("el máximo es 40"), "{err_ct}");
}

#[test]
fn call_tree_con_arreglos_y_split_merge() {
    let s = render_val(
        json!({"type": "call_tree", "layout": "split_merge", "root": {
            "values": [38, 27, 43, 3],
            "children": [
                {"values": [38, 27], "children": [{"values": [38]}, {"values": [27]}]},
                {"values": [43, 3], "children": [{"values": [43]}, {"values": [3]}]}
            ]
        }}),
        true,
    )
    .unwrap();
    let t = extraer_textos(&s);
    // La fusión se calcula: el resultado final es el arreglo ordenado, abajo de todo.
    assert!(t.contains(&"dividir".to_string()) && t.contains(&"combinar".to_string()));
    assert_eq!(
        t.iter().filter(|v| *v == "38").count(),
        5,
        "38: raíz, mitad, hoja, fusión de la mitad y final"
    );
    // El último arreglo dibujado es el resultado ordenado.
    assert_eq!(t[t.len() - 6..t.len() - 2], ["3", "27", "38", "43"]);
    // Con blankMerged, las fusiones quedan para completar: 38 sólo en la división.
    let b = render_val(
        json!({"type": "call_tree", "layout": "split_merge", "blankMerged": true, "root": {
            "values": [2, 1], "children": [{"values": [2]}, {"values": [1]}]
        }}),
        true,
    )
    .unwrap();
    assert_eq!(extraer_textos(&b).iter().filter(|v| *v == "2").count(), 2);
    assert!(b.contains(r#"stroke-dasharray="3 2""#));
    // merged explícito gana sobre el calculado.
    let m = render_val(
        json!({"type": "call_tree", "layout": "split_merge", "root": {
            "values": [2, 1], "merged": [9, 9], "children": [{"values": [2]}, {"values": [1]}]
        }}),
        true,
    )
    .unwrap();
    assert_eq!(extraer_textos(&m).iter().filter(|v| *v == "9").count(), 2);
}

#[test]
fn call_tree_arbol_con_arreglos_y_errores() {
    let s = render_val(
        json!({"type": "call_tree", "root": {
            "call": "ms(0, 1)", "values": [5, 2], "merged": [2, 5],
            "children": [{"call": "ms(0, 0)", "values": [5]}, {"call": "ms(1, 1)", "values": [2]}]
        }}),
        true,
    )
    .unwrap();
    let t = extraer_textos(&s);
    assert!(t.contains(&"→ [2, 5]".to_string()));
    assert!(
        t.contains(&"→ [5]".to_string()),
        "el caso base devuelve su arreglo"
    );
    for (b, msj) in [
        (
            json!({"type": "call_tree", "layout": "otro", "root": {"call": "f"}}),
            "tree o split_merge",
        ),
        (
            json!({"type": "call_tree", "layout": "split_merge", "root": {"call": "f"}}),
            "'values'",
        ),
        (
            json!({"type": "call_tree", "root": {"values": 3}}),
            "una lista",
        ),
        (
            json!({"type": "call_tree", "root": {"returns": 1}}),
            "'call'",
        ),
    ] {
        let e = render_val(b, true).unwrap_err().0;
        assert!(e.contains(msj), "{e}");
    }
}
