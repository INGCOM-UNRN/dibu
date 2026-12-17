use super::*;
use dibu_core::leer_bloques;
use serde_json::json;

fn crear_registro() -> Registro {
    let mut reg = Registro::new();
    registrar(&mut reg);
    reg
}

#[test]
fn union_superpone_los_miembros() {
    let s = render_val(json!({"type": "struct", "variant": "union", "name": "union u", "fields": ["char c", "int i = 7"], "active": "i",
            "tag": {"name": "tipo", "value": "ENTERO"}, "compareStruct": true}), true).unwrap();
    assert!(s.contains("sizeof(union u) = 4 bytes") && s.contains("mismos campos: 8 bytes"));
    assert!(s.contains("selecciona el miembro: i") && s.contains(">activo<"));
    let b = render_val(json!({"type": "struct", "variant": "union", "fields": ["char c", "int i"], "active": "i", "tag": {"value": "X"}, "blankLayout": true, "blankTag": true}), true).unwrap();
    assert!(
        b.contains("______")
            && !b.contains(">activo<")
            && !b.contains(">X<")
            && !b.contains(">4 B<")
    );
    assert!(render_val(
        json!({"type": "struct", "variant": "union", "fields": ["int i"], "active": "z"}),
        true
    )
    .is_err());
}

fn render_val(val: Value, tinta: bool) -> Result<String, ErrorDiagrama> {
    let reg = crear_registro();
    let bloque = val.as_object().expect("objeto JSON en test");
    reg.renderizar(bloque, tinta)
}

fn extraer_attr_f64(svg: &str, attr: &str) -> f64 {
    let pat = format!(r#"{attr}=""#);
    let idx = svg.find(&pat).expect("atributo presente");
    let rest = &svg[idx + pat.len()..];
    let fin = rest.find('"').expect("cierre comilla");
    rest[..fin].parse::<f64>().expect("número válido")
}

fn extraer_textos(svg: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = svg;
    while let Some(idx) = rest.find("<text ") {
        let tras_abrir = &rest[idx..];
        let Some(gt) = tras_abrir.find('>') else {
            break;
        };
        let contenido_inicio = &tras_abrir[gt + 1..];
        let Some(cierre) = contenido_inicio.find("</text>") else {
            break;
        };
        out.push(
            contenido_inicio[..cierre]
                .replace("&lt;", "<")
                .replace("&gt;", ">")
                .replace("&quot;", "\"")
                .replace("&#x27;", "'")
                .replace("&amp;", "&"),
        );
        rest = &contenido_inicio[cierre + 7..];
    }
    out
}

#[test]
fn registra_los_seis_tipos() {
    let reg = crear_registro();
    for tipo in [
        "struct",
        "adt",
        "complexity",
        "flowchart",
        "cost_table",
        "trace_table",
    ] {
        assert!(reg.contiene(tipo), "falta tipo {tipo}");
    }
}

#[test]
fn disposicion_struct_coincide_con_los_6_casos_gcc() {
    struct CasoGcc<'a> {
        decls: &'a [&'a str],
        sizeof_esp: usize,
        offsets_esp: &'a [usize],
        rellenos_esp: &'a [(usize, usize)],
        align_esp: usize,
    }

    let casos = [
        CasoGcc {
            decls: &["char a", "int b", "char c"],
            sizeof_esp: 12,
            offsets_esp: &[0, 4, 8],
            rellenos_esp: &[(1, 3), (9, 3)],
            align_esp: 4,
        },
        CasoGcc {
            decls: &["char a", "double d", "short s"],
            sizeof_esp: 24,
            offsets_esp: &[0, 8, 16],
            rellenos_esp: &[(1, 7), (18, 6)],
            align_esp: 8,
        },
        CasoGcc {
            decls: &["char n[10]", "int *p", "short m[3]"],
            sizeof_esp: 32,
            offsets_esp: &[0, 16, 24],
            rellenos_esp: &[(10, 6), (30, 2)],
            align_esp: 8,
        },
        CasoGcc {
            decls: &["short a", "char b", "long c", "char d"],
            sizeof_esp: 24,
            offsets_esp: &[0, 2, 8, 16],
            rellenos_esp: &[(3, 5), (17, 7)],
            align_esp: 8,
        },
        CasoGcc {
            decls: &["float f", "char c[5]", "size_t t"],
            sizeof_esp: 24,
            offsets_esp: &[0, 4, 16],
            rellenos_esp: &[(9, 7)],
            align_esp: 8,
        },
        CasoGcc {
            decls: &["char a", "char b"],
            sizeof_esp: 2,
            offsets_esp: &[0, 1],
            rellenos_esp: &[],
            align_esp: 1,
        },
    ];

    for c in casos {
        let mut campos = campos_struct_desde_strs(c.decls).unwrap();
        let disp = disposicion_struct(&mut campos, false);
        let offsets: Vec<usize> = campos.iter().map(|f| f.offset).collect();
        assert_eq!(disp.sizeof, c.sizeof_esp, "caso {:?}", c.decls);
        assert_eq!(offsets.as_slice(), c.offsets_esp, "offsets {:?}", c.decls);
        assert_eq!(
            disp.rellenos.as_slice(),
            c.rellenos_esp,
            "rellenos {:?}",
            c.decls
        );
        assert_eq!(disp.alineacion, c.align_esp, "align {:?}", c.decls);
    }
}

#[test]
fn disposicion_struct_packed_punteros_y_modificadores() {
    let mut campos = campos_struct_desde_strs(&["char a", "int b", "char c"]).unwrap();
    let packed = disposicion_struct(&mut campos, true);
    assert_eq!(packed.rellenos, vec![]);
    assert_eq!(packed.sizeof, 6);

    let mut mod_campos = campos_struct_desde_strs(&[
        "char nombre[10]",
        "int*p",
        "const unsigned long x",
        "short m[2][3]",
    ])
    .unwrap();
    assert_eq!(mod_campos[1].declaracion(), "int *p");
    let disp = disposicion_struct(&mut mod_campos, false);
    let offs: Vec<usize> = mod_campos.iter().map(|c| c.offset).collect();
    assert_eq!(offs, vec![0, 16, 24, 32]);
    assert_eq!(disp.sizeof, 48);

    let mut u_campos =
        campos_struct_desde_strs(&["unsigned char a", "unsigned b", "long long int c"]).unwrap();
    disposicion_struct(&mut u_campos, false);
    let offs_u: Vec<usize> = u_campos.iter().map(|c| c.offset).collect();
    assert_eq!(offs_u, vec![0, 4, 8]);

    let c_ptr = CampoStruct::desde_str("char* *pp").unwrap();
    assert_eq!(c_ptr.tipo, "char* *");
    assert_eq!(c_ptr.declaracion(), "char* *pp");
}

#[test]
fn renderiza_los_seis_tipos_y_paletas() {
    let casos = [
        json!({"type": "struct", "name": "struct persona", "typedef": "persona_t", "fields": ["char c = 'A'", "int edad = 30"]}),
        json!({"type": "struct", "variant": "opaque", "name": "struct pila", "operations": ["void f(pila_t p)"], "fields": ["int *datos", "size_t tope"]}),
        json!({"type": "adt", "name": "Pila", "operations": ["pila_t crear(void)"], "client": ["crear();"], "invariant": "tope >= 0", "representations": ["Arreglo", {"name": "Lista", "fields": ["nodo_t *cabeza"]}]}),
        json!({"type": "complexity"}),
        json!({"type": "complexity", "variant": "classes", "items": {"O(n)": ["búsqueda lineal"]}}),
        json!({"type": "flowchart", "steps": [
            {"io": "leer n"},
            "i = 0",
            {"while": "i < n", "do": [{"if": "par(i)", "then": ["s = s + i"], "else": ["s = s - i"]}, "i = i + 1"]},
            {"if": "s > 0", "else": ["s = 0"]},
            {"if": "s == 0", "then": ["t = 1"]}
        ]}),
        json!({"type": "cost_table", "lines": [["int s = 0;", "c1", 1]], "total": "c1"}),
        json!({"type": "trace_table", "columns": ["i", "s"], "rows": [[0, 1]]}),
        json!({"type": "trace_table", "capacity": 4, "operations": ["push(1)"]}),
    ];

    for caso in casos {
        let svg_tinta = render_val(caso.clone(), true).unwrap();
        let svg_color = render_val(caso, false).unwrap();
        assert!(svg_tinta.starts_with("<svg ") && svg_tinta.ends_with("</svg>"));
        assert!(extraer_attr_f64(&svg_tinta, "width") > 50.0);
        assert!(extraer_attr_f64(&svg_tinta, "height") > 50.0);
        assert!(!svg_tinta.contains("#1d4ed8"));
        assert!(svg_color.contains("#1d4ed8"));
    }
}

#[test]
fn struct_layout_y_opaque_detalles() {
    let svg = render_val(
        json!({"type": "struct", "name": "struct s", "fields": ["char a", "int b"]}),
        true,
    )
    .unwrap();
    let txts = extraer_textos(&svg);
    assert!(txts.contains(&"+4".to_string()));
    assert!(txts.contains(&"(relleno)".to_string()));
    assert!(txts.contains(&"3 B".to_string()));
    assert!(txts
        .iter()
        .any(|t| t.contains("sizeof(struct s) = 8 bytes")));

    let svg_blank = render_val(
        json!({
            "type": "struct",
            "name": "struct s",
            "fields": ["char a", "int b"],
            "blankOffsets": true,
            "blankSizes": true,
            "blankPadding": true,
            "blankSizeof": true,
            "blankValues": true
        }),
        true,
    )
    .unwrap();
    let txts_b = extraer_textos(&svg_blank);
    assert!(!txts_b.contains(&"+4".to_string()));
    assert!(!txts_b.contains(&"(relleno)".to_string()));
    assert!(!txts_b.contains(&"4 B".to_string()));
    assert!(!txts_b.iter().any(|t| t.contains("8 bytes")));

    let op = render_val(
            json!({"type": "struct", "variant": "opaque", "name": "struct pila", "typedef": "pila_t", "fields": ["int *datos"]}),
            true,
        )
        .unwrap();
    assert!(extraer_textos(&op).contains(&"int *datos;".to_string()));

    let op_hidden = render_val(
            json!({"type": "struct", "variant": "opaque", "name": "struct pila", "typedef": "pila_t", "hidden": true}),
            true,
        )
        .unwrap();
    let op_txts = extraer_textos(&op_hidden);
    assert!(!op_txts.contains(&"int *datos;".to_string()));
    assert!(op_txts.contains(&"typedef struct pila *pila_t;".to_string()));
}

#[test]
fn adt_detalles_y_resiliencia() {
    let svg = render_val(
        json!({
            "type": "adt",
            "name": "Pila",
            "operations": [
                {"signature": "f()", "kind": "observador", "pre": "p"},
                {"signature": "g()", "post": "q", "blank": true}
            ]
        }),
        true,
    )
    .unwrap();
    let txts = extraer_textos(&svg);
    assert!(txts.contains(&"f()".to_string()));
    assert!(!txts.contains(&"g()".to_string()));
    assert!(txts.contains(&"—".to_string()));

    let svg_bk = render_val(
        json!({
            "type": "adt",
            "name": "Pila",
            "blankKinds": true,
            "operations": [{"signature": "f()", "kind": "observador"}]
        }),
        true,
    )
    .unwrap();
    assert!(!extraer_textos(&svg_bk).contains(&"observador".to_string()));
    assert!(render_val(
        json!({"type": "adt", "operations": [1, 2], "representations": 5}),
        true
    )
    .is_err());
}

#[test]
fn complexity_recorte_curvas_y_clases() {
    let alias = render_val(json!({"type": "complexity", "curves": ["Θ(n²)"]}), true).unwrap();
    assert!(extraer_textos(&alias).contains(&"O(n²)".to_string()));

    let blk = render_val(
        json!({"type": "complexity", "curves": ["n", "n^2"], "blankLabels": true}),
        true,
    )
    .unwrap();
    let txts = extraer_textos(&blk);
    assert!(txts.contains(&"A".to_string()) && txts.contains(&"B".to_string()));
    assert!(!txts.contains(&"O(n)".to_string()));

    // maxN=10000 sin overflow/NaN
    let grande = render_val(
        json!({"type": "complexity", "curves": ["2^n", "n!", "n^3"], "maxN": 10000, "maxY": 1000}),
        true,
    )
    .unwrap();
    assert!(!grande.contains("NaN") && !grande.contains("inf"));

    // Recorte exacto en maxY: min(y) >= 37
    let recorte = render_val(
        json!({"type": "complexity", "curves": ["2^n"], "maxN": 20, "maxY": 100}),
        true,
    )
    .unwrap();
    let ini = recorte.find(r#"points=""#).unwrap() + 8;
    let fin = recorte[ini..].find('"').unwrap();
    let ys: Vec<f64> = recorte[ini..ini + fin]
        .split(' ')
        .map(|p| p.split(',').nth(1).unwrap().parse::<f64>().unwrap())
        .collect();
    let min_y = ys.into_iter().fold(f64::INFINITY, f64::min);
    assert!(min_y >= 37.0, "min_y={min_y}");

    // Mediciones empíricas
    let med = render_val(
            json!({"type": "complexity", "curves": [{"label": "medido", "points": [[2, 5], [10, 90]]}]}),
            true,
        )
        .unwrap();
    assert!(extraer_textos(&med).contains(&"medido".to_string()));
    assert_eq!(med.matches("<circle").count(), 2);

    // Clases de afuera hacia adentro y escalar en items
    let cl = render_val(
            json!({"type": "complexity", "variant": "classes", "classes": ["P", "NP"], "items": {"P": ["ordenar"]}}),
            true,
        )
        .unwrap();
    let cl_t = extraer_textos(&cl);
    let i_np = cl_t.iter().position(|t| t == "NP").unwrap();
    let i_p = cl_t.iter().position(|t| t == "P").unwrap();
    assert!(i_np < i_p);
    assert!(cl_t.contains(&"• ordenar".to_string()));

    let cl_esc = render_val(
            json!({"type": "complexity", "variant": "classes", "classes": ["P"], "items": {"P": 3}, "maxN": []}),
            true,
        )
        .unwrap();
    assert!(extraer_textos(&cl_esc).contains(&"• 3".to_string()));

    assert_eq!(fmt_g_py(1_000_000_000.0), "1e+09");
    assert_eq!(fmt_g_py(250_000.0), "250000");
    assert_eq!(fmt_g_py(0.5), "0.5");
}

#[test]
fn flowchart_ramas_largas_y_terminales() {
    let svg = render_val(
            json!({
                "type": "flowchart",
                "steps": [
                    {"io": "leer n"},
                    "i = 0",
                    {"while": "i < n", "do": [{"if": "par(i)", "then": ["s = s + i"], "else": ["s = s - i"]}, "i = i + 1"]},
                    {"if": "s > 0", "else": ["s = 0"]},
                    {"if": "s == 0", "then": ["t = 1"]}
                ]
            }),
            true,
        )
        .unwrap();
    let txts = extraer_textos(&svg);
    for esp in ["Inicio", "Fin", "leer n", "i < n", "par(i)", "s = 0"] {
        assert!(txts.contains(&esp.to_string()), "falta {esp}");
    }
    assert_eq!(txts.iter().filter(|t| *t == "Sí").count(), 4);
    assert_eq!(txts.iter().filter(|t| *t == "No").count(), 4);
    assert_eq!(svg.matches("<polygon").count(), 5);

    let sin_term = render_val(
            json!({"type": "flowchart", "steps": ["a = 1", {"step": "b = 2", "blank": true}], "start": false, "end": null}),
            true,
        )
        .unwrap();
    let st = extraer_textos(&sin_term);
    assert!(st.contains(&"a = 1".to_string()));
    assert!(!st.contains(&"b = 2".to_string()));
    assert!(!st.contains(&"Inicio".to_string()));
    assert!(!st.contains(&"Fin".to_string()));

    // Ramas largas no se solapan
    let largas = render_val(
            json!({"type": "flowchart", "steps": [{"if": "c", "then": ["una instruccion bastante larga"], "else": ["una instruccion bastante larga"]}]}),
            true,
        )
        .unwrap();
    let mut cajas: Vec<(f64, f64)> = Vec::new();
    for parte in largas.split("<rect ").skip(1) {
        let tag = parte.split('>').next().unwrap_or("");
        if tag.contains(r#"height="34.0""#) {
            let x = extraer_attr_f64(tag, "x");
            let w = extraer_attr_f64(tag, "width");
            cajas.push((x, w));
        }
    }
    assert_eq!(cajas.len(), 2);
    cajas.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert!(cajas[0].0 >= 0.0);
    assert!(cajas[0].0 + cajas[0].1 < cajas[1].0);
}

#[test]
fn cost_table_sangria_y_total_cero() {
    let svg = render_val(
        json!({
            "type": "cost_table",
            "lines": [["for (;;)", "c1", "n"], ["    x++;", "c2", "n - 1"]],
            "total": "2n"
        }),
        true,
    )
    .unwrap();
    let txts = extraer_textos(&svg);
    assert!(txts.contains(&"T(n) = 2n".to_string()));

    let mut x_for = None;
    let mut x_cuerpo = None;
    for parte in svg.split("<text ").skip(1) {
        if parte.contains(">for (;;)</text>") {
            x_for = Some(extraer_attr_f64(parte, "x"));
        } else if parte.contains(">x++;</text>") {
            x_cuerpo = Some(extraer_attr_f64(parte, "x"));
        }
    }
    assert!(x_cuerpo.unwrap() > x_for.unwrap() + 20.0);

    let cero = render_val(
        json!({"type": "cost_table", "lines": ["return 0;"], "total": 0}),
        true,
    )
    .unwrap();
    assert!(extraer_textos(&cero).contains(&"T(n) = 0".to_string()));

    let blk = render_val(
        json!({
            "type": "cost_table",
            "lines": [["for (;;)", "c1", "n"]],
            "blankCosts": true,
            "blankTimes": true,
            "blankTotal": true
        }),
        true,
    )
    .unwrap();
    let btxts = extraer_textos(&blk);
    assert!(!btxts.contains(&"c1".to_string()));
    assert!(!btxts.contains(&"T(n) = 2n".to_string()));
}

#[test]
fn trace_table_statics_variables_y_show_index_header() {
    let st = render_val(
            json!({"type": "trace_table", "variant": "stack", "capacity": 5, "pointerLabel": "TOPE: ___", "operations": ["1. push(10)", "2. pop()"]}),
            true,
        )
        .unwrap();
    let st_t = extraer_textos(&st);
    for esp in ["[0]", "[4]", "Puntero TOPE", "1. push(10)"] {
        assert!(st_t.contains(&esp.to_string()));
    }
    assert_eq!(st_t.iter().filter(|t| *t == "TOPE: ___").count(), 2);

    let no_idx = render_val(
            json!({"type": "trace_table", "capacity": 3, "showIndexHeader": false, "operations": ["push(1)"]}),
            true,
        )
        .unwrap();
    let ni_t = extraer_textos(&no_idx);
    assert!(!ni_t.contains(&"[0]".to_string()));
    assert_eq!(ni_t.iter().filter(|t| *t == " ").count(), 3);

    let vars = render_val(
            json!({"type": "trace_table", "columns": ["i", "suma"], "rows": [[0, 7], [1, null]], "rowCount": 4}),
            true,
        )
        .unwrap();
    assert!(extraer_textos(&vars).contains(&"7".to_string()));
    assert_eq!(vars.matches(r#"stroke-dasharray="3 2""#).count(), 5);

    let ops = render_val(
            json!({"type": "trace_table", "columns": ["a"], "operations": ["a = 1", "a++"], "operationHeader": "Línea"}),
            true,
        )
        .unwrap();
    let op_t = extraer_textos(&ops);
    for esp in ["Línea", "a = 1", "a++"] {
        assert!(op_t.contains(&esp.to_string()));
    }

    let estructurada = render_val(
        json!({
            "type": "trace_table",
            "variant": "stack",
            "title": "Traza de push / pop",
            "operations": [
                {"op": "push(10)", "stack": [10]},
                {"op": "push(20)", "stack": [10, 20]},
                {"op": "push(30)", "stack": [10, 20, 30]},
                {"op": "pop()", "stack": [10, 20], "output": "30"}
            ]
        }),
        true,
    )
    .unwrap();
    let et = extraer_textos(&estructurada);
    for esp in [
        "push(10)", "push(20)", "push(30)", "pop()", "TOPE: 0", "TOPE: 1", "TOPE: 2", "Salida",
        "10", "20", "30",
    ] {
        assert!(et.contains(&esp.to_string()), "falta {esp} en {et:?}");
    }
    assert!(
        !et.iter().any(|t| t.contains("\"op\"")),
        "volcó JSON crudo: {et:?}"
    );
}

#[test]
fn los_21_errores_de_test_diagramas() {
    let mut diecisiete = Vec::new();
    for _ in 0..17 {
        diecisiete.push(json!("int a"));
    }
    let casos: &[(Value, &str)] = &[
        (json!({"type": "struct"}), "fields"),
        (json!({"type": "struct", "fields": ["punto_t p"]}), "tamaño"),
        (json!({"type": "struct", "fields": ["?"]}), "no entiendo"),
        (
            json!({"type": "struct", "fields": [{"name": "x"}]}),
            "'type'",
        ),
        (
            json!({"type": "struct", "variant": "otra", "fields": ["int a"]}),
            "variante",
        ),
        (json!({"type": "struct", "fields": diecisiete}), "máximo"),
        (json!({"type": "adt"}), "operations"),
        (
            json!({"type": "adt", "operations": [{"kind": "x"}]}),
            "signature",
        ),
        (
            json!({"type": "complexity", "curves": ["n^4"]}),
            "desconocido",
        ),
        (
            json!({"type": "complexity", "curves": [{"label": "x"}]}),
            "points",
        ),
        (
            json!({"type": "complexity", "curves": [{"points": [[1]]}]}),
            "points",
        ),
        (json!({"type": "complexity", "curves": 5}), "curves"),
        (json!({"type": "complexity", "variant": "otra"}), "variante"),
        (
            json!({"type": "complexity", "variant": "classes", "classes": ["P"], "items": {"NP": ["SAT"]}}),
            "NP",
        ),
        (json!({"type": "flowchart"}), "steps"),
        (json!({"type": "flowchart", "steps": [{"x": 1}]}), "paso 0"),
        (
            json!({"type": "flowchart", "steps": [{"while": "a"}]}),
            "cuerpo",
        ),
        (json!({"type": "cost_table"}), "lines"),
        (json!({"type": "trace_table"}), "filas"),
        (json!({"type": "trace_table", "columns": ["a"]}), "filas"),
        (
            json!({"type": "trace_table", "columns": ["a"], "rows": [[1, 2]]}),
            "columnas",
        ),
    ];

    for (bloque, esperado) in casos {
        let tipo = bloque["type"].as_str().unwrap();
        let prefijo = format!("{tipo}: ");
        let err = render_val(bloque.clone(), true).unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.starts_with(&prefijo),
            "esperaba prefijo {prefijo:?} en {msg:?}"
        );
        assert!(msg.contains(esperado), "esperaba {esperado:?} en {msg:?}");
    }

    // Errores propagados (common::lista_de / lista_o_vacia) en los 6 tipos
    let extras: &[(Value, &str)] = &[
        (
            json!({"type": "struct", "variant": "opaque", "operations": 123, "fields": ["int a"]}),
            "operations",
        ),
        (
            json!({"type": "adt", "operations": ["f()"], "representations": 5}),
            "representations",
        ),
        (
            json!({"type": "adt", "operations": ["f()"], "client": "main();"}),
            "client",
        ),
        (
            json!({"type": "complexity", "curves": [{"points": "bad"}]}),
            "points",
        ),
        (json!({"type": "flowchart", "steps": "no_lista"}), "steps"),
        (json!({"type": "cost_table", "lines": 123}), "lines"),
        (
            json!({"type": "trace_table", "operations": "abc"}),
            "operations",
        ),
    ];
    for (bloque, esperado) in extras {
        let tipo = bloque["type"].as_str().unwrap();
        let prefijo = format!("{tipo}: ");
        let err = render_val(bloque.clone(), true).unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.starts_with(&prefijo),
            "esperaba prefijo {prefijo:?} en {msg:?}"
        );
        assert!(msg.contains(esperado), "esperaba {esperado:?} en {msg:?}");
    }

    // Idempotencia de envolver_tipo y guarda strip_prefix + ": "
    let ya = envolver_tipo("struct", Err(ErrorDiagrama::new("struct: ya prefijado"))).unwrap_err();
    assert_eq!(ya.to_string(), "struct: ya prefijado");
    let otro =
        envolver_tipo("struct", Err(ErrorDiagrama::new("struct_extra: detalle"))).unwrap_err();
    assert_eq!(otro.to_string(), "struct: struct_extra: detalle");
}

#[test]
fn complexity_puntos_extremos_sin_inf_ni_nan() {
    let casos = [
        json!({"type": "complexity", "curves": [{"points": [[-1e308, -1e308], [1, 1e308]]}]}),
        json!({"type": "complexity", "curves": [{"points": [[-1e308, 10], [5, 50], [10, 1e308]]}]}),
        json!({"type": "complexity", "curves": [{"points": [[2, 10], [10, -1e308]]}]}),
        json!({"type": "complexity", "maxN": 10000, "maxY": 1_000_000_000, "curves": [{"points": [[-1e308, -1e308], [1, 1e308]]}]}),
    ];

    for caso in casos {
        let svg = render_val(caso, true).unwrap();
        assert!(svg.starts_with("<svg ") && svg.ends_with("</svg>"));
        assert!(!svg.contains("inf"), "SVG contiene inf: {svg}");
        assert!(!svg.contains("NaN"), "SVG contiene NaN: {svg}");
        assert!(!svg.contains("nan"), "SVG contiene nan: {svg}");
        assert!(extraer_attr_f64(&svg, "width").is_finite());
        assert!(extraer_attr_f64(&svg, "height").is_finite());

        for parte in svg.split("<circle ").skip(1) {
            let tag = parte.split('>').next().unwrap_or("");
            assert!(extraer_attr_f64(tag, "cx").is_finite());
            assert!(extraer_attr_f64(tag, "cy").is_finite());
        }
        for parte in svg.split(r#"<polyline points=""#).skip(1) {
            let pts = parte.split('"').next().unwrap_or("");
            assert!(!pts.is_empty());
            for par in pts.split(' ') {
                let mut nums = par.split(',');
                let x = nums.next().unwrap().parse::<f64>().unwrap();
                let y = nums.next().unwrap().parse::<f64>().unwrap();
                assert!(x.is_finite() && y.is_finite());
            }
        }
    }
}

#[test]
fn utf8_y_entradas_extremas_sin_panic() {
    // UTF-8 con tildes y emojis
    let utf8 = render_val(
        json!({
            "type": "adt",
            "name": "Árbol 🌳",
            "operations": [{"signature": "inserción(clave_ñ)", "kind": "modificadora"}],
            "invariant": "tamaño ≥ 0"
        }),
        true,
    )
    .unwrap();
    assert!(utf8.contains("Árbol 🌳"));

    // YAML con valores extremos (1e308, NaN/inf en YAML) sin panic
    let extremos_yaml = r#"
- type: complexity
  maxN: 1e308
  maxY: .nan
  curves:
    - label: "ext"
      points: [[1, 2], [5, 10]]
- type: trace_table
  columns: ["x"]
  rowCount: 1e308
"#;
    let bloques = leer_bloques(extremos_yaml).unwrap();
    let reg = crear_registro();
    for b in &bloques {
        let res = reg.renderizar(b, true);
        assert!(res.is_ok(), "falló bloque extremo: {res:?}");
    }

    // Anidamiento profundo controlado en flowchart (> 64 niveles -> ErrorDiagrama limpio)
    let mut paso = json!("fin");
    for _ in 0..70 {
        paso = json!({"while": "c", "do": [paso]});
    }
    let flujo_prof = json!({"type": "flowchart", "steps": [paso]});
    let err = render_val(flujo_prof, true).unwrap_err();
    assert!(err.to_string().contains("profundidad"));
}

#[test]
fn edge_cases_adicionales_seis_tipos() {
    // struct: direcciones hex, struct anidado con size/align y errores de sintaxis C
    let st_dir = render_val(
        json!({
            "type": "struct",
            "showAddresses": true,
            "baseAddr": "0x2000",
            "fields": [
                {"name": "c", "type": "char"},
                {"name": "pos", "type": "struct punto", "size": 8, "align": 4}
            ]
        }),
        true,
    )
    .unwrap();
    let st_txts = extraer_textos(&st_dir);
    assert!(st_txts.contains(&"0x2000".to_string()));
    assert!(st_txts.contains(&"0x2004".to_string()));
    assert!(st_txts
        .iter()
        .any(|t| t.contains("sizeof(struct registro) = 12 bytes")));
    assert!(CampoStruct::desde_str("const char * const s").is_err());
    assert!(CampoStruct::desde_str("int a[b]").is_err());

    // adt: blankOperations y falsy signature
    let adt_blk = render_val(
        json!({"type": "adt", "blankOperations": true, "operations": ["push(x)"]}),
        true,
    )
    .unwrap();
    assert!(!extraer_textos(&adt_blk).contains(&"push(x)".to_string()));
    assert!(render_val(json!({"type": "adt", "operations": [0]}), true).is_err());

    // flowchart: for y ramas vacías
    let flujo_for = render_val(
        json!({
            "type": "flowchart",
            "steps": [
                {"for": "i = 0..n", "do": ["sum += i"]},
                {"if": "vacio", "then": null, "else": []}
            ]
        }),
        true,
    )
    .unwrap();
    assert!(extraer_textos(&flujo_for).contains(&"i = 0..n".to_string()));

    // cost_table: mixto (dict, lista len 1, lista len 4, escalar) + total vacío
    let costos = render_val(
        json!({
            "type": "cost_table",
            "lines": [
                {"code": "a = 1;", "cost": "c1", "times": 1},
                ["b = 2;"],
                ["c", "1", "2", "extra"],
                42
            ],
            "total": ""
        }),
        true,
    )
    .unwrap();
    let c_txts = extraer_textos(&costos);
    assert!(c_txts.contains(&"a = 1;".to_string()));
    assert!(c_txts.contains(&"42".to_string()));
    assert!(c_txts.contains(&"T(n) = ".to_string()));
}

#[test]
fn regresion_tier5_cotas_y_recorte_complexity_y_struct() {
    // H5.2: struct con dimensión > usize::MAX devuelve Err en vez de 1<<20 silencioso
    assert!(render_val(
        json!({"type": "struct", "fields": ["char buf[999999999999999999999999]"]}),
        true
    )
    .is_err());

    // H1: cotas en adt, cost_table, trace_table, flowchart
    assert!(render_val(json!({"type": "adt", "operations": vec!["f()"; 300]}), true).is_err());
    assert!(render_val(
        json!({"type": "cost_table", "lines": vec!["x = 1;"; 300]}),
        true
    )
    .is_err());
    assert!(render_val(
        json!({"type": "trace_table", "operations": vec!["push(1)"; 300]}),
        true
    )
    .is_err());
    assert!(render_val(
        json!({"type": "flowchart", "steps": vec!["a = 1;"; 600]}),
        true
    )
    .is_err());

    // H2 + H4: complexity con puntos negativos extremos [-1e305, -1e305] y tramo que arranca > maxY
    let svg_neg = render_val(
            json!({"type": "complexity", "curves": [{"label": "neg", "points": [[-1e305, -1e305], [5, 5]]}]}),
            true,
        )
        .unwrap();
    for parte in svg_neg.split(r#"<polyline points=""#).skip(1) {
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

    let svg_above = render_val(
            json!({"type": "complexity", "curves": [{"label": "above", "points": [[0, 200], [5, 50]]}]}),
            true,
        )
        .unwrap();
    assert!(
        svg_above.contains("<polyline "),
        "debía recortar y dibujar el tramo visible: {svg_above}"
    );
}

/// La `y` de cada rectángulo y de cada rombo (polygon de 4 puntos) del diagrama, en orden.
fn ys_cajas_y_rombos(svg: &str) -> (Vec<f64>, Vec<f64>) {
    let attr = |trozo: &str, nombre: &str| -> f64 {
        let v = trozo.split(&format!("{nombre}=\"")).nth(1).unwrap();
        v[..v.find('"').unwrap()].parse().unwrap()
    };
    let cajas = svg.split("<rect ").skip(2).map(|r| attr(r, "y")).collect();
    let rombos = svg
        .split("<polygon points=\"")
        .skip(1)
        .filter(|p| p[..p.find('"').unwrap()].split(' ').count() == 4)
        .map(|p| {
            p.split(' ')
                .next()
                .unwrap()
                .split(',')
                .nth(1)
                .unwrap()
                .parse()
                .unwrap()
        })
        .collect();
    (cajas, rombos)
}

#[test]
fn do_while_el_cuerpo_va_antes_de_la_condicion() {
    let svg = render_val(
        json!({"type": "flowchart", "start": false, "end": false, "steps": [
            {"doWhile": "i < 3", "do": ["procesar(i)", "i = i + 1"]}
        ]}),
        true,
    )
    .unwrap();
    let (cajas, rombos) = ys_cajas_y_rombos(&svg);
    assert_eq!(rombos.len(), 1);
    assert!(
        cajas.iter().all(|&y| y < rombos[0]),
        "el cuerpo se alcanza antes del rombo: {cajas:?} {rombos:?}"
    );
    // El Sí vuelve arriba del cuerpo; el No sigue hacia abajo.
    assert!(svg.contains(">Sí<") && svg.contains(">No<"));
    let dibujo = svg.split("</defs>").nth(1).unwrap();
    let vuelta = dibujo.split("<path d=\"M ").nth(1).unwrap();
    let ultimo_y: f64 = vuelta[..vuelta.find('"').unwrap()]
        .rsplit(' ')
        .next()
        .unwrap()
        .parse()
        .unwrap();
    assert!(
        ultimo_y < cajas[0],
        "la rama verdadera vuelve a la entrada del cuerpo"
    );
}

#[test]
fn do_while_anidado_y_en_blanco() {
    let svg = render_val(
            json!({"type": "flowchart", "steps": [
                {"while": "j < m", "do": ["i = 0", {"doWhile": "i < n", "blank": true, "do": ["f(i)", "i = i + 1"]}, "j = j + 1"]},
                "fin()"
            ]}),
            true,
        )
        .unwrap();
    assert_eq!(ys_cajas_y_rombos(&svg).1.len(), 2);
    assert!(
        !svg.contains(">i &lt; n<"),
        "la condición del do-while queda en blanco"
    );
    assert!(svg.contains(">j &lt; m<"));
    let e = render_val(
        json!({"type": "flowchart", "steps": [{"doWhile": "x"}]}),
        true,
    )
    .unwrap_err();
    assert!(e.0.contains("no tiene cuerpo"), "{}", e.0);
}

/// Las aristas con `data-arista` del SVG: nombre y último punto.
fn aristas(svg: &str) -> Vec<(String, (f64, f64))> {
    svg.split("<path d=\"M ")
        .skip(1)
        .filter(|p| p.contains("data-arista=\""))
        .map(|p| {
            let puntos = &p[..p.find('"').unwrap()];
            let ultimo: Vec<f64> = puntos
                .rsplit(" L ")
                .next()
                .unwrap()
                .split(' ')
                .map(|v| v.parse().unwrap())
                .collect();
            let nombre = p.split("data-arista=\"").nth(1).unwrap();
            (
                nombre[..nombre.find('"').unwrap()].to_string(),
                (ultimo[0], ultimo[1]),
            )
        })
        .collect()
}

fn y_de_texto(svg: &str, texto: &str) -> f64 {
    let i = svg
        .find(&format!(">{texto}<"))
        .unwrap_or_else(|| panic!("falta {texto}"));
    let antes = &svg[..i];
    let y = antes.rfind(" y=\"").unwrap() + 4;
    antes[y..y + antes[y..].find('"').unwrap()].parse().unwrap()
}

#[test]
fn continue_vuelve_a_la_condicion_y_break_sale_del_lazo_interno() {
    let con = |salto: &str| {
        render_val(
            json!({"type": "flowchart", "steps": [
                {"for": "i en range(3)", "do": [
                    {"for": "j en range(3)", "do": [
                        {"if": "j == i", "then": [{salto: true}]},
                        {"io": "MOSTRAR j"}
                    ]},
                    "total = total + 1"
                ]}
            ]}),
            true,
        )
        .unwrap()
    };
    let s = con("break");
    let a = aristas(&s);
    assert_eq!(a.len(), 1);
    assert_eq!(a[0].0, "salto:break");
    let y_interno = y_de_texto(&s, "para cada j en range(3)");
    let y_total = y_de_texto(&s, "total = total + 1");
    assert!(
        a[0].1 .1 > y_de_texto(&s, "MOSTRAR j") && a[0].1 .1 < y_total,
        "break: a la salida del interno, antes del paso del externo"
    );
    let s = con("continue");
    let a = aristas(&s);
    assert_eq!(a[0].0, "salto:continue");
    assert!(
        a[0].1 .1 < y_interno && a[0].1 .1 > y_de_texto(&s, "para cada i en range(3)"),
        "continue: a la condición del interno"
    );
}

#[test]
fn sin_arista_despues_de_un_salto_y_validaciones() {
    let s = render_val(
        json!({"type": "flowchart", "start": false, "end": false, "steps": [
            {"while": "c", "do": [{"break": true}, "inalcanzable()"]}
        ]}),
        true,
    )
    .unwrap();
    let y_paso = y_de_texto(&s, "inalcanzable()") - 21.0; // la caja empieza 21 px arriba del texto
    let llega = s.split("<line ").skip(1).any(|l| {
        let y2 = l.split("y2=\"").nth(1).unwrap();
        let y2: f64 = y2[..y2.find('"').unwrap()].parse().unwrap();
        (y2 - (y_paso - 3.0)).abs() < 1.5
    });
    assert!(
        !llega,
        "el paso después de un break no recibe arista secuencial"
    );
    for (pasos, msj) in [
        (json!([{"break": true}]), "fuera de un lazo"),
        (json!([{"continue": true}]), "fuera de un lazo"),
        (
            json!([{"while": "c", "do": [{"try": ["x"], "finally": [{"break": true}]}]}]),
            "dentro de un try",
        ),
        (json!([{"try": ["x"]}]), "necesita except o finally"),
        (
            json!([{"try": ["x"], "else": ["y"], "finally": ["z"]}]),
            "necesita algún except",
        ),
    ] {
        let e = render_val(json!({"type": "flowchart", "steps": pasos}), true).unwrap_err();
        assert!(e.0.contains(msj), "{}", e.0);
    }
    let e = render_val(
        json!({"type": "flowchart", "end": false, "steps": [{"return": "x"}]}),
        true,
    )
    .unwrap_err();
    assert!(e.0.contains("necesita el fin"), "{}", e.0);
}

#[test]
fn return_va_al_fin() {
    let s = render_val(
        json!({"type": "flowchart", "steps": [
            {"for": "v en xs", "do": [{"if": "v == x", "then": [{"return": "True"}]}]},
            {"return": "False"}
        ]}),
        true,
    )
    .unwrap();
    let a = aristas(&s);
    assert_eq!(a.iter().filter(|(n, _)| n == "salto:return").count(), 2);
    let y_fin = y_de_texto(&s, "Fin");
    assert!(
        a.iter().all(|(_, (_, y))| (y - (y_fin - 4.0)).abs() < 2.0),
        "los dos return llegan al fin"
    );
}

#[test]
fn try_aristas_por_destino() {
    let s = render_val(
        json!({"type": "flowchart", "steps": [{"try": [{"step": "int(texto)"}],
                "except": [{"matches": "ValueError", "do": [{"io": "MOSTRAR error"}]}],
                "else": [{"io": "MOSTRAR número"}],
                "finally": [{"step": "Registrar intento"}],
                "propagate": true}]}),
        true,
    )
    .unwrap();
    let nombres: Vec<String> = aristas(&s).into_iter().map(|(n, _)| n).collect();
    for n in [
        "exito:else",
        "else:finally",
        "excepcion:except ValueError",
        "except ValueError:finally",
        "propagacion:finally",
        "propagacion:afuera",
    ] {
        assert!(
            nombres.iter().any(|x| x == n),
            "falta la arista {n}: {nombres:?}"
        );
    }
    assert!(
        s.matches("stroke-dasharray=\"5 3\"").count() >= 3,
        "las excepcionales van con guiones"
    );
    let a = aristas(&s);
    let destino = |n: &str| a.iter().find(|(x, _)| x == n).unwrap().1;
    let y_cabecera = y_de_texto(&s, "except ValueError");
    assert!(
        destino("excepcion:except ValueError").1 < y_cabecera,
        "la excepción llega al except"
    );
    assert!(
        destino("propagacion:finally").1 > y_de_texto(&s, "MOSTRAR error"),
        "lo que se propaga pasa por finally"
    );
    let sin_final = render_val(
            json!({"type": "flowchart", "steps": [{"try": ["x"], "except": [{"do": ["y"]}], "propagate": true}]}),
            true,
        )
        .unwrap();
    assert!(sin_final.contains(">except<"), "except sin tipo");
}

#[test]
fn traza_de_programa() {
    let s = render_val(
            json!({"type": "trace_table", "variant": "program", "condition": "x != 0", "columns": ["x", "suma"],
                "rows": [
                    {"stage": "initial", "step": "Primera lectura", "input": 4, "values": [4, 0]},
                    {"stage": "iteration", "step": "Vuelta 1", "check": true, "values": [4, 4]},
                    {"stage": "iteration", "step": "Centinela", "input": 0, "check": false, "values": [0, 4]},
                    {"stage": "output", "step": "Mostrar", "output": 99, "blanks": ["output"]},
                    {"step": "print('')", "output": ""}
                ]}),
            true,
        )
        .unwrap();
    for t in [
        "Entrada",
        "x != 0",
        "Salida",
        "estado inicial",
        "iteración",
        "True",
        "False",
        "—",
        "&#x27;&#x27;",
    ] {
        assert!(s.contains(&format!(">{t}<")), "falta {t}");
    }
    assert!(
        !s.contains(">99<"),
        "la respuesta enmascarada no queda en el SVG"
    );
    assert_eq!(
        s.matches(">iteración<").count(),
        1,
        "la etapa se escribe una vez por tramo"
    );
    let pos = render_val(json!({"type": "trace_table", "variant": "program", "columns": ["a"], "rows": [[1], [null]]}), true).unwrap();
    assert!(pos.contains(">1<") && !pos.contains("Salida"));
}

#[test]
fn struct_con_resumen_al_pie() {
    let sin = render_val(
        json!({"type": "struct", "fields": ["int a", "char b"]}),
        true,
    )
    .unwrap();
    let con = render_val(
        json!({"type": "struct", "fields": ["int a", "char b"],
            "summary": ["patrón de acceso: AoS", "3 bytes de relleno"]}),
        true,
    )
    .unwrap();
    assert!(con.contains(">patrón de acceso: AoS<") && con.contains(">3 bytes de relleno<"));
    assert!(extraer_attr_f64(&con, "height") > extraer_attr_f64(&sin, "height"));
    let e = render_val(
        json!({"type": "struct", "fields": ["int a"], "summary": {"x": 1}}),
        true,
    )
    .unwrap_err()
    .0;
    assert!(e.contains("'summary'"), "{e}");
}

#[test]
fn solver_complejidad_resuelve_curvas_sin_svg() {
    let b = json!({
        "type": "complexity",
        "maxN": 10,
        "maxY": 100,
        "curves": ["O(1)", "O(n^2)", {"label": "medido", "points": [[5, 25], [2, 4]]}]
    });
    let m = resolver_complejidad(b.as_object().unwrap()).unwrap();
    assert_eq!(m.max_n, 10.0);
    assert_eq!(m.max_y, 100.0);
    assert_eq!(m.curvas.len(), 3);
    assert!(!m.curvas[0].discreta);
    assert_eq!(m.curvas[2].etiqueta, "medido");
    assert!(m.curvas[2].discreta);
    // Puntos discretos ordenados por n creciente.
    assert_eq!(m.curvas[2].puntos, vec![(2.0, 4.0), (5.0, 25.0)]);
    // Último punto de n^2 en n = 10 debe ser 100.
    let ult = *m.curvas[1].puntos.last().unwrap();
    assert!((ult.0 - 10.0).abs() < 1e-9 && (ult.1 - 100.0).abs() < 1e-6);
}

#[test]
fn solver_cost_table_resuelve_filas_y_blancos_sin_svg() {
    let b = json!({
        "type": "cost_table",
        "lines": [
            {"code": "s = 0", "cost": "c1", "times": "1"},
            ["for i in range(n):", "c2", "n + 1"]
        ],
        "blankCosts": true,
        "total": "c1 + c2*(n+1)"
    });
    let m = resolver_cost_table(b.as_object().unwrap()).unwrap();
    assert_eq!(m.filas.len(), 2);
    assert_eq!(m.filas[0], vec!["1", "s = 0", "", "1"]);
    assert_eq!(m.filas[1], vec!["2", "for i in range(n):", "", "n + 1"]);
    assert_eq!(m.total_texto.as_deref(), Some("T(n) = c1 + c2*(n+1)"));
}

// ---------------------------------------------------------------------------
// Diagrama de flujo: cruces, resaltado, estilo Blockly y errores de lectura
// ---------------------------------------------------------------------------

fn atributo<'a>(etiqueta: &'a str, nombre: &str) -> Option<&'a str> {
    let clave = format!("{nombre}=\"");
    let ini = etiqueta.find(&clave)? + clave.len();
    let fin = etiqueta[ini..].find('"')?;
    Some(&etiqueta[ini..ini + fin])
}

/// Cada conector del SVG como una polilínea: los `<line>` y los `<path fill="none">`.
fn polilineas_conectores(svg: &str) -> Vec<Vec<(f64, f64)>> {
    let mut out = Vec::new();
    for etiqueta in svg.split('<').skip(1) {
        let etiqueta = etiqueta.split('>').next().unwrap_or("");
        if etiqueta.starts_with("line ") {
            let num = |n: &str| atributo(etiqueta, n).and_then(|v| v.parse::<f64>().ok());
            if let (Some(x1), Some(y1), Some(x2), Some(y2)) =
                (num("x1"), num("y1"), num("x2"), num("y2"))
            {
                out.push(vec![(x1, y1), (x2, y2)]);
            }
        } else if etiqueta.starts_with("path ") && atributo(etiqueta, "fill") == Some("none") {
            let Some(d) = atributo(etiqueta, "d") else {
                continue;
            };
            let nums: Vec<f64> = d
                .split_whitespace()
                .filter_map(|t| t.parse::<f64>().ok())
                .collect();
            out.push(
                (0..nums.len() / 2)
                    .map(|i| (nums[2 * i], nums[2 * i + 1]))
                    .collect(),
            );
        }
    }
    out
}

/// Cuántos pares de segmentos ortogonales de conectores distintos se cortan en el interior de
/// ambos. Los que sólo se tocan en un extremo (llegadas al mismo terminal) no cuentan.
fn contar_cruces(svg: &str) -> usize {
    let polis = polilineas_conectores(svg);
    let eps = 0.5;
    let mut n = 0;
    for (i, a) in polis.iter().enumerate() {
        for b in polis.iter().skip(i + 1) {
            for sa in a.windows(2) {
                for sb in b.windows(2) {
                    let h_a = (sa[0].1 - sa[1].1).abs() < 1e-6 && (sa[0].0 - sa[1].0).abs() > eps;
                    let v_b = (sb[0].0 - sb[1].0).abs() < 1e-6 && (sb[0].1 - sb[1].1).abs() > eps;
                    let h_b = (sb[0].1 - sb[1].1).abs() < 1e-6 && (sb[0].0 - sb[1].0).abs() > eps;
                    let v_a = (sa[0].0 - sa[1].0).abs() < 1e-6 && (sa[0].1 - sa[1].1).abs() > eps;
                    let (horiz, vert) = if h_a && v_b {
                        (sa, sb)
                    } else if h_b && v_a {
                        (sb, sa)
                    } else {
                        continue;
                    };
                    let (hx0, hx1) = (horiz[0].0.min(horiz[1].0), horiz[0].0.max(horiz[1].0));
                    let (vy0, vy1) = (vert[0].1.min(vert[1].1), vert[0].1.max(vert[1].1));
                    let (x, y) = (vert[0].0, horiz[0].1);
                    if x > hx0 + eps && x < hx1 - eps && y > vy0 + eps && y < vy1 - eps {
                        n += 1;
                    }
                }
            }
        }
    }
    n
}

fn ejemplo_dividir_seguro(extra_return: Value, estilo: Option<&str>) -> Value {
    let mut v = json!({
        "type": "flowchart",
        "start": "dividir_seguro(a, b)",
        "end": "Fin de la función",
        "steps": [
            {"if": "b == 0", "then": [ {"return": "None"} ]},
            {"return": "a / b"}
        ]
    });
    if let Some(e) = estilo {
        v["style"] = json!(e);
    }
    if let Some(r) = extra_return.as_str() {
        v["steps"][0]["then"][0]["side"] = json!(r);
    }
    v
}

#[test]
fn flujo_ejemplo_dividir_seguro_sin_cruces() {
    let svg = render_val(ejemplo_dividir_seguro(Value::Null, None), true).unwrap();
    assert_eq!(
        contar_cruces(&svg),
        0,
        "el ejemplo del pedido no debe cruzar conectores"
    );
}

#[test]
fn flujo_side_explicito_gana_sobre_el_automatico() {
    // Forzar a la derecha el return de la rama izquierda reproduce el cruce con la rama `No`.
    let svg = render_val(ejemplo_dividir_seguro(json!("right"), None), true).unwrap();
    assert!(contar_cruces(&svg) > 0);
    // Y `side: left` da el mismo diagrama que el automático.
    // (Se comparan los trazos: el identificador de los marcadores depende del contenido.)
    let trazos = |svg: &str| -> Vec<String> {
        svg.split(" d=\"")
            .skip(1)
            .map(|t| t.split('"').next().unwrap_or("").to_string())
            .collect()
    };
    let auto = render_val(ejemplo_dividir_seguro(Value::Null, None), true).unwrap();
    let izq = render_val(ejemplo_dividir_seguro(json!("left"), None), true).unwrap();
    assert_eq!(trazos(&auto), trazos(&izq));
}

#[test]
fn flujo_resaltado_marca_solo_el_camino() {
    let mut v = ejemplo_dividir_seguro(Value::Null, None);
    v["steps"][0]["highlight"] = json!(true);
    v["steps"][0]["then"][0]["highlight"] = json!(true);
    let svg = render_val(v, true).unwrap();
    // Nodos: el rombo, `return None`, el inicio y el fin. Conectores: el inicio → rombo, la
    // rama `Sí` y el carril de `return None`. La rama `No` (vacía en el `if`) no se resalta.
    assert_eq!(svg.matches("class=\"resaltado\"").count(), 7);
    let sin = render_val(ejemplo_dividir_seguro(Value::Null, None), true).unwrap();
    assert!(!sin.contains("class=\"resaltado\""));
}

#[test]
fn flujo_blockly_pilas_con_rotulos_python_y_colores_de_hijitus() {
    let svg = render_val(ejemplo_dividir_seguro(Value::Null, Some("blockly")), true).unwrap();
    assert!(!svg.contains("data-arista") && !svg.contains("<line"));
    let textos = extraer_textos(&svg);
    assert!(textos.contains(&"if b == 0:".to_string()));
    assert!(textos.contains(&"return None".to_string()));
    assert!(svg.contains("#466380"), "control (210) de palette.ts");
    assert!(svg.contains("#764680"), "funciones (290) de palette.ts");
    assert_eq!(contar_cruces(&svg), 0);
}

#[test]
fn flujo_blockly_llamada_es_de_entrada_salida_como_en_hijitus() {
    // `py_expr` (una llamada como sentencia) va en la categoría E/S (30); `py_assign`, en variables.
    let v = json!({"type": "flowchart", "style": "blockly", "steps": ["procesar(i)", "x = 1"]});
    let svg = render_val(v, true).unwrap();
    assert!(svg.contains("#806346"), "llamada en E/S (30)");
    let variables = super::flujo_blockly::hsv_a_hex(330.0, 0.45, 0.5);
    assert!(svg.contains(&variables), "asignación en variables (330)");
}

#[test]
fn flujo_blockly_try_y_do_while_con_rotulos_python() {
    let v = json!({
        "type": "flowchart",
        "style": "blockly",
        "steps": [
            {"try": ["x = int(entrada)"], "except": [{"matches": "ValueError", "do": ["x = 0"]}], "finally": ["cerrar()"]},
            {"doWhile": "i < 3", "do": ["procesar(i)"]}
        ]
    });
    let svg = render_val(v, true).unwrap();
    let textos = extraer_textos(&svg);
    for esperado in [
        "try:",
        "except ValueError:",
        "finally:",
        "while True:",
        "if not (i < 3): break",
    ] {
        assert!(textos.contains(&esperado.to_string()), "falta {esperado}");
    }
}

#[test]
fn flujo_errores_de_estilo_highlight_y_side() {
    let base = || ejemplo_dividir_seguro(Value::Null, None);
    let mut v = base();
    v["style"] = json!("neon");
    assert!(render_val(v, true).is_err());
    let mut v = base();
    v["steps"][1]["highlight"] = json!("si");
    assert!(render_val(v, true).is_err());
    let mut v = base();
    v["steps"][0]["side"] = json!("left");
    assert!(render_val(v, true).is_err(), "side sólo en return");
    // 12.3: side también vale para break y continue, pero no para otros pasos.
    let mut v = ejemplo_dividir_seguro(Value::Null, None);
    v["steps"][0]["side"] = json!("left");
    let err = render_val(v, true).unwrap_err().to_string();
    assert!(err.contains("return, break o continue"), "{err}");
    let mut v = base();
    v["steps"][0]["then"][0]["side"] = json!("arriba");
    assert!(render_val(v, true).is_err());
}

#[test]
fn flujo_blockly_inicio_y_fin_son_bloques_como_los_demas() {
    // Sin la píldora del estilo clásico (rx="15"): inicio y fin tienen el contorno de bloque.
    let svg = render_val(ejemplo_dividir_seguro(Value::Null, Some("blockly")), true).unwrap();
    assert!(!svg.contains("rx=\"15\""));
    assert!(svg.contains("#707070"), "gris neutro para inicio y fin");
}

#[test]
fn flujo_blockly_monocromo_sin_colores_de_categoria() {
    let mut v = ejemplo_dividir_seguro(Value::Null, Some("blockly"));
    v["monochrome"] = json!(true);
    let svg = render_val(v, true).unwrap();
    assert!(!svg.contains("#466380") && !svg.contains("#764680") && !svg.contains("#707070"));
    assert!(svg.contains("stroke=\"#000000\""));
    assert_eq!(contar_cruces(&svg), 0);
}

#[test]
fn flujo_try_resaltado_marca_su_marco_y_sus_conectores() {
    let v = json!({
        "type": "flowchart",
        "steps": [
            "a = 1",
            {"try": ["x = int(entrada)"], "except": [{"matches": "ValueError", "do": ["x = 0"]}], "highlight": true}
        ]
    });
    let svg = render_val(v, true).unwrap();
    // Marco, conector de entrada, conector de salida del try y el de cierre: resaltados.
    assert!(
        svg.matches("class=\"resaltado\"").count() >= 3,
        "{}",
        svg.matches("class=\"resaltado\"").count()
    );
    let sin = json!({"type": "flowchart", "steps": ["a = 1", {"try": ["x = int(entrada)"], "except": [{"matches": "ValueError", "do": ["x = 0"]}]}]});
    assert!(!render_val(sin, true)
        .unwrap()
        .contains("class=\"resaltado\""));
}

#[test]
fn flujo_blockly_propagate_agrega_raise_despues_del_try() {
    let v = json!({
        "type": "flowchart",
        "style": "blockly",
        "steps": [
            {"try": ["x = int(entrada)"], "except": [{"matches": "ValueError", "do": ["x = 0"]}], "propagate": true},
            "cerrar()"
        ]
    });
    let svg = render_val(v, true).unwrap();
    let textos = extraer_textos(&svg);
    let pos_try = textos.iter().position(|t| t == "try:").unwrap();
    let pos_raise = textos
        .iter()
        .position(|t| t == "raise")
        .expect("falta el raise");
    assert!(pos_raise > pos_try);
    let sin = json!({"type": "flowchart", "style": "blockly", "steps": [{"try": ["x = 1"], "except": [{"do": ["x = 0"]}]}]});
    assert!(!extraer_textos(&render_val(sin, true).unwrap()).contains(&"raise".to_string()));
}

#[test]
fn flujo_break_y_continue_con_side_left_cruzan_menos() {
    // 12.3: con `side: left`, los saltos de la rama izquierda no cruzan la derecha del lazo.
    let izq = json!({"type": "flowchart", "steps": [
        "i = 0",
        {"while": "i < n", "do": [
            {"if": "x(i)", "then": [{"break": true, "side": "left"}]},
            {"if": "y(i)", "then": [{"continue": true, "side": "left"}]},
            "i = i + 1"
        ]},
        "fin()"]});
    let der = json!({"type": "flowchart", "steps": [
        "i = 0",
        {"while": "i < n", "do": [
            {"if": "x(i)", "then": [{"break": true}]},
            {"if": "y(i)", "then": [{"continue": true}]},
            "i = i + 1"
        ]},
        "fin()"]});
    let con_izq = contar_cruces(&render_val(izq, true).unwrap());
    let con_der = contar_cruces(&render_val(der, true).unwrap());
    assert!(
        con_izq < con_der,
        "izquierda: {con_izq}, derecha: {con_der}"
    );
}

#[test]
fn flujo_return_en_lazo_cruza_la_vuelta_una_vez() {
    // 12.4: el `return` del `for` sale por la izquierda (automático) y cruza la vuelta del lazo
    // una vez. Por la derecha cruza el tramo del `if` sin `else`: dos cruces. Es el mínimo
    // documentado en el roadmap, así que el lado automático se queda.
    let auto = json!({"type": "flowchart", "steps": [
        {"for": "v en xs", "do": [{"if": "v == x", "then": [{"return": "True", "blank": true}]}]},
        {"return": "False", "blank": true}]});
    let der = json!({"type": "flowchart", "steps": [
        {"for": "v en xs", "do": [{"if": "v == x", "then": [{"return": "True", "blank": true, "side": "right"}]}]},
        {"return": "False", "blank": true}]});
    assert_eq!(contar_cruces(&render_val(auto, true).unwrap()), 1);
    assert_eq!(contar_cruces(&render_val(der, true).unwrap()), 2);
}
