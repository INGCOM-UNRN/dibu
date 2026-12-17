use super::*;
use dibu_core::Registro;
use serde_json::json;

fn svg(bloque: Value) -> Result<String, ErrorDiagrama> {
    let mut reg = Registro::new();
    registrar(&mut reg);
    reg.renderizar(bloque.as_object().unwrap(), true)
}

fn error_de(bloque: Value) -> String {
    svg(bloque).unwrap_err().0
}

/// Las flechas (líneas y caminos con punta) del SVG.
fn flechas(svg: &str) -> usize {
    svg.matches("marker-end=\"url(#flecha-main").count()
}

fn compartido() -> Value {
    json!({
        "type": "object_heap",
        "frames": [{"function": "main", "vars": [
            {"name": "a", "type": "int[]", "ref": "A"},
            {"name": "b", "type": "int[]", "ref": "A"},
            {"name": "copia", "type": "int[]", "ref": "B"},
            {"name": "cantidad", "type": "int", "value": 3}
        ]}],
        "objects": [
            {"id": "A", "type": "int[]", "elements": [{"value": 1}, {"value": 2}, {"value": 3}]},
            {"id": "B", "type": "int[]", "elements": [1, 2, 3]}
        ]
    })
}

#[test]
fn alias_y_objetos_con_el_mismo_contenido() {
    let s = svg(compartido()).unwrap();
    assert_eq!(flechas(&s), 3, "a, b y copia");
    assert!(s.contains("A : int[]") && s.contains("B : int[]"));
    assert!(s.contains(">int cantidad<") && s.contains(">3<"));
    assert!(!s.contains("inalcanzable"));
}

#[test]
fn las_dos_referencias_a_un_objeto_llegan_a_la_misma_caja() {
    let v = leer_vista(compartido().as_object().unwrap(), "t", Lenguaje::Java).unwrap();
    let destinos: Vec<_> = v.marcos[0]
        .ranuras
        .iter()
        .filter_map(|r| match &r.valor {
            Valor::Ref(Some(d)) => Some(d.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(destinos, ["A", "A", "B"]);
}

#[test]
fn referencia_nula_y_entre_objetos() {
    let s = svg(json!({
            "type": "object_heap",
            "frames": [{"function": "main", "vars": [
                {"name": "p", "type": "Nodo", "ref": "N1"},
                {"name": "q", "type": "Nodo", "ref": null}
            ]}],
            "objects": [
                {"id": "N1", "type": "Nodo", "fields": [{"name": "dato", "value": 1}, {"name": "sig", "ref": "N2"}]},
                {"id": "N2", "type": "Nodo", "fields": [{"name": "dato", "value": 2}, {"name": "sig", "ref": "N2"}]}
            ]
        }))
        .unwrap();
    assert!(s.contains(">null<"));
    // p → N1, N1.sig → N2, y N2.sig → N2 (a sí mismo).
    assert_eq!(flechas(&s), 3);
    let dibujo = s.split("</defs>").nth(1).unwrap();
    assert_eq!(
        dibujo.matches("<path d=\"M ").count(),
        2,
        "las referencias entre objetos van por el canal"
    );
}

#[test]
fn alcanzabilidad() {
    let s = svg(json!({
        "type": "object_heap",
        "frames": [{"function": "main", "vars": [{"name": "p", "type": "Persona", "ref": null}]}],
        "objects": [{"id": "P1", "type": "Persona", "fields": [{"name": "nombre", "value": "Ana"}]}]
    }))
    .unwrap();
    assert!(s.contains("inalcanzable"));
    assert!(
        s.contains("&quot;Ana&quot;"),
        "los textos van entre comillas"
    );
    let sin = svg(json!({
        "type": "object_heap", "markUnreachable": false,
        "frames": [{"function": "main", "vars": [{"name": "p", "ref": null}]}],
        "objects": [{"id": "P1", "fields": []}]
    }))
    .unwrap();
    assert!(!sin.contains("inalcanzable"));
}

#[test]
fn el_string_pool_agrupa_sus_objetos() {
    let s = svg(json!({
        "type": "object_heap",
        "frames": [{"function": "main", "vars": [
            {"name": "s1", "type": "String", "ref": "H"},
            {"name": "s2", "type": "String", "ref": "H"},
            {"name": "s3", "type": "String", "ref": "N"}
        ]}],
        "objects": [
            {"id": "N", "type": "String", "value": "Hola"},
            {"id": "H", "type": "String", "value": "Hola", "group": "String Pool"}
        ]
    }))
    .unwrap();
    assert!(s.contains(">String Pool<"));
    assert_eq!(s.matches("&quot;Hola&quot;").count(), 2);
}

#[test]
fn instantes_conservan_la_identidad() {
    let s = svg(json!({
        "type": "object_heap",
        "snapshots": [
            {"label": "Al llamar", "frames": [
                {"function": "main", "vars": [{"name": "numeros", "type": "int[]", "ref": "A"}]},
                {"function": "modificar", "params": [{"name": "arr", "type": "int[]", "ref": "A"}]}
            ], "objects": [{"id": "A", "type": "int[]", "elements": [1, 2]}]},
            {"label": "Después de arr = new int[] {...}", "frames": [
                {"function": "main", "vars": [{"name": "numeros", "type": "int[]", "ref": "A"}]},
                {"function": "modificar", "params": [{"name": "arr", "type": "int[]", "ref": "B"}]}
            ], "objects": [
                {"id": "A", "type": "int[]", "elements": [1, 2]},
                {"id": "B", "type": "int[]", "elements": [7, 8]}
            ]}
        ]
    }))
    .unwrap();
    assert!(s.contains(">Al llamar<"));
    assert_eq!(flechas(&s), 4);
    assert_eq!(
        s.matches("A : int[]").count(),
        2,
        "el mismo objeto en los dos instantes"
    );
}

#[test]
fn modo_ejercicio() {
    let mut b = compartido();
    b["blankRefs"] = json!(true);
    let s = svg(b).unwrap();
    assert_eq!(flechas(&s), 0, "sin flechas: hay que dibujarlas");
    let mut b = compartido();
    b["blankValues"] = json!(true);
    assert!(!svg(b).unwrap().contains(">3<"));
}

#[test]
fn errores() {
    let casos = [
        (
            json!({"type": "object_heap"}),
            "no hay 'frames' ni 'objects'",
        ),
        (
            json!({"type": "object_heap", "objects": [{"id": "A"}, {"id": "A"}]}),
            "el ID 'A' está repetido",
        ),
        (
            json!({"type": "object_heap", "frames": [{"function": "main", "vars": [{"name": "x", "ref": "Z"}]}]}),
            "refiere a 'Z'",
        ),
        (
            json!({"type": "object_heap", "frames": [{"function": "main", "vars": [{"name": "x", "value": 1, "ref": "A"}]}], "objects": [{"id": "A"}]}),
            "tiene 'value' y 'ref'",
        ),
        (
            json!({"type": "object_heap", "objects": [{"id": "A", "fields": [], "elements": []}]}),
            "sólo uno de",
        ),
        (
            json!({"type": "object_heap", "objects": [{"type": "X"}]}),
            "no tiene 'id'",
        ),
        (
            json!({"type": "object_heap", "snapshots": [], "frames": []}),
            "no los dos",
        ),
    ];
    for (bloque, esperado) in casos {
        let e = error_de(bloque.clone());
        assert!(e.starts_with("object_heap: "), "{e}");
        assert!(e.contains(esperado), "{bloque}: {e}");
    }
}

#[test]
fn determinismo_y_paletas_de_los_diagramas_para_java() {
    let mut reg = Registro::new();
    crate::registrar(&mut reg);
    let casos = [
        compartido(),
        json!({"type": "matrix", "variant": "java", "values": [[1, 2], null, []]}),
        json!({"type": "flowchart", "steps": [{"doWhile": "i < 3", "do": ["i = i + 1"]}]}),
    ];
    for caso in casos {
        let b = caso.as_object().unwrap();
        let tinta = reg.renderizar(b, true).unwrap();
        assert_eq!(
            tinta,
            reg.renderizar(b, true).unwrap(),
            "no determinista: {caso}"
        );
        assert_ne!(
            tinta,
            reg.renderizar(b, false).unwrap(),
            "tinta y color iguales: {caso}"
        );
        assert!(tinta.starts_with("<svg ") && tinta.ends_with("</svg>") && !tinta.contains("NaN"));
    }
}

#[test]
fn python_copia_superficial_converge_en_la_sublista() {
    let s = svg(json!({
            "type": "object_heap", "variant": "python",
            "frames": [{"function": "<módulo>", "vars": [{"name": "original", "ref": "A"}, {"name": "copia", "ref": "B"}, {"name": "x", "value": null}]}],
            "objects": [
                {"id": "A", "type": "list", "elements": [{"ref": "I"}]},
                {"id": "B", "type": "list", "elements": [{"ref": "I"}]},
                {"id": "I", "type": "list", "elements": [{"value": 4}, "siete"]}
            ]
        }))
        .unwrap();
    assert!(
        s.contains("><módulo><") || s.contains(">&lt;módulo&gt;<"),
        "el ámbito queda sin paréntesis"
    );
    assert!(s.contains(">None<"), "None como valor rotulado");
    assert!(
        s.contains(">&#x27;siete&#x27;<"),
        "los textos como en Python"
    );
    assert_eq!(flechas(&s), 4);
    // Las dos referencias a I entran por su borde derecho, en el mismo x.
    let dibujo = s.split("</defs>").nth(1).unwrap();
    let finales: Vec<&str> = dibujo
        .split("<path d=\"M ")
        .skip(1)
        .map(|p| {
            p[..p.find('"').unwrap()]
                .rsplit(" L ")
                .next()
                .unwrap()
                .split(' ')
                .next()
                .unwrap()
        })
        .collect();
    assert_eq!(finales.len(), 2);
    assert_eq!(finales[0], finales[1]);
}

#[test]
fn python_parametro_homonimo_e_identidad_estable() {
    let b = json!({
        "type": "object_heap", "variant": "python",
        "snapshots": [
            {"label": "antes", "frames": [
                {"function": "<módulo>", "vars": [{"name": "lista", "ref": "A"}]},
                {"function": "agregar", "params": [{"name": "lista", "ref": "A"}]}
            ], "objects": [{"id": "A", "type": "list", "elements": [1, 2, 9]}]},
            {"label": "después", "frames": [
                {"function": "<módulo>", "vars": [{"name": "lista", "ref": "A"}]},
                {"function": "agregar", "params": [{"name": "lista", "ref": "B"}]}
            ], "objects": [
                {"id": "B", "type": "list", "elements": [0]},
                {"id": "A", "type": "list", "elements": [1, 2, 9]}
            ]}
        ]
    });
    let vistas: Vec<Vista> = b["snapshots"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| leer_vista(v.as_object().unwrap(), "t", Lenguaje::Java).unwrap())
        .collect();
    let destino = |v: &Vista, marco: usize| match &v.marcos[marco].ranuras[0].valor {
        Valor::Ref(Some(d)) => d.clone(),
        otro => panic!("{otro:?}"),
    };
    assert_eq!(
        (destino(&vistas[1], 0), destino(&vistas[1], 1)),
        ("A".to_string(), "B".to_string())
    );
    // A queda en el mismo lugar en los dos instantes, aunque B se declare antes.
    let s = svg(b).unwrap();
    let ys: Vec<&str> = s
        .match_indices(">A : list<")
        .map(|(i, _)| {
            let antes = &s[..i];
            let y = antes.rfind(" y=\"").unwrap() + 4;
            &s[y..y + antes[y..].find('"').unwrap()]
        })
        .collect();
    assert_eq!(ys.len(), 2);
    assert_eq!(ys[0], ys[1]);
    assert!(
        error_de(json!({"type": "object_heap", "variant": "cobol", "objects": [{"id": "A"}]}))
            .contains("java, java_oop, gc, python, c o argv")
    );
}

fn colgantes(svg: &str) -> usize {
    svg.matches("data-colgante=\"1\"").count()
}

#[test]
fn c_puntero_a_puntero_llega_a_la_variable_del_llamador() {
    let s = svg(json!({
            "type": "object_heap", "variant": "c",
            "frames": [
                {"function": "main", "vars": [{"name": "q", "type": "int *", "id": "q", "ref": "B1"}]},
                {"function": "reservar", "params": [{"name": "pp", "type": "int **", "ref": "q"}, {"name": "i", "type": "int", "indeterminate": true}]}
            ],
            "objects": [{"id": "B1", "type": "int[2]", "address": "0x5000", "elements": [0, 0]}]
        }))
        .unwrap();
    assert_eq!(flechas(&s), 2, "pp → q y q → B1");
    assert!(
        s.contains(">int **pp<") && s.contains(">int *q<"),
        "declaraciones de C"
    );
    assert!(s.contains(">indeterminado<") && s.contains(">0x5000<"));
    // pp entra a la caja de q por la derecha, desde el canal entre el stack y el heap.
    assert_eq!(
        s.split("</defs>")
            .nth(1)
            .unwrap()
            .matches("<path d=\"M ")
            .count(),
        1
    );
}

#[test]
fn c_copia_superficial_converge_y_los_locales_van_en_su_marco() {
    let campos = json!([{"name": "datos", "type": "int *", "ref": "D"}, {"name": "largo", "type": "size_t", "value": 2}]);
    let s = svg(json!({
        "type": "object_heap", "variant": "c",
        "frames": [{"function": "main", "vars": [{"name": "fin", "type": "int *", "ref": "D[2]"}]}],
        "objects": [
            {"id": "a", "type": "struct vec", "storage": "auto", "frame": "main", "fields": campos},
            {"id": "b", "type": "struct vec", "storage": "auto", "frame": 0, "fields": campos},
            {"id": "D", "type": "int[2]", "elements": [7, 9]},
            {"id": "cuenta", "type": "int", "storage": "static", "value": 3}
        ]
    }))
    .unwrap();
    assert_eq!(flechas(&s), 3);
    assert!(s.contains(">struct vec a<") && s.contains(">int cuenta<"));
    assert!(s.contains(">estático<") && s.contains(">Heap y estático<"));
    assert!(
        s.contains("stroke-dasharray=\"4 2\""),
        "el límite excluido se marca sin una celda"
    );
    assert!(!s.contains(">fuga<"), "D es alcanzable desde los locales");
}

#[test]
fn c_free_con_dos_alias_y_reutilizacion_de_la_direccion() {
    let bloque = json!({
        "type": "object_heap", "variant": "c",
        "frames": [{"function": "main", "vars": [{"name": "p", "type": "int *", "ref": "B"}, {"name": "q", "type": "int *", "ref": "B[1]"}, {"name": "r", "type": "int *", "ref": "N"}]}],
        "objects": [
            {"id": "B", "type": "int[2]", "address": "0x10", "ended": true, "elements": [41, 42]},
            {"id": "N", "type": "int[2]", "address": "0x10", "elements": [5, 6]}
        ]
    });
    let s = svg(bloque.clone()).unwrap();
    assert_eq!(colgantes(&s), 2, "p y q quedan colgantes");
    assert_eq!(flechas(&s), 1, "sólo r es una referencia válida");
    assert!(s.contains(">vida terminada<") && s.matches(">colgante<").count() == 2);
    assert!(
        !s.contains(">41<") && !s.contains(">42<"),
        "la memoria liberada no muestra valores"
    );
    assert!(
        s.contains(">B : int[2]<") && s.contains(">N : int[2]<"),
        "dos objetos aunque compartan la dirección"
    );
    // Para completar: sin rótulos ni guiones que delaten el estado.
    let mut b = bloque;
    b["blankStates"] = json!(true);
    let s = svg(b).unwrap();
    assert_eq!(colgantes(&s), 0);
    assert!(!s.contains(">vida terminada<") && !s.contains(">colgante<"));
    assert_eq!(s.matches(">estado:<").count(), 2);
}

#[test]
fn c_local_de_un_marco_terminado_y_fuga() {
    let s = svg(json!({
            "type": "object_heap", "variant": "c",
            "frames": [{"function": "main", "vars": [{"name": "r", "type": "int *", "ref": "x"}, {"name": "p", "type": "int *", "ref": null}]}],
            "objects": [
                {"id": "x", "type": "int", "storage": "auto", "frame": "crear", "ended": true, "value": 5},
                {"id": "H", "type": "int[1]", "elements": [1]}
            ]
        }))
        .unwrap();
    assert!(s.contains(">crear() (terminó)<"));
    assert_eq!(colgantes(&s), 1);
    assert!(s.contains(">fuga<") && s.contains(">NULL<"));
    assert!(!s.contains(">5<"));
}

#[test]
fn c_errores() {
    let base = |objetos: Value, vars: Value| json!({"type": "object_heap", "variant": "c", "frames": [{"function": "main", "vars": vars}], "objects": objetos});
    let a = json!([{"id": "A", "type": "int[2]", "elements": [1, 2]}]);
    let casos = [
        (
            base(a.clone(), json!([{"name": "p", "ref": "A[3]"}])),
            "fuera de 'A'",
        ),
        (
            base(a.clone(), json!([{"name": "p", "ref": "A.x"}])),
            "no tiene campos",
        ),
        (
            base(a.clone(), json!([{"name": "p", "ref": "Z"}])),
            "no es un objeto ni una variable",
        ),
        (
            base(a.clone(), json!([{"name": "p", "ref": "A[x"}])),
            "ID.campo o ID[i]",
        ),
        (
            base(
                a.clone(),
                json!([{"name": "p", "indeterminate": true, "value": 3}]),
            ),
            "no lleva 'value'",
        ),
        (
            base(
                json!([{"id": "x", "type": "int", "storage": "auto", "frame": "f", "value": 1}]),
                json!([]),
            ),
            "si ya terminó",
        ),
        (
            base(json!([{"id": "x", "storage": "pila"}]), json!([])),
            "'storage'",
        ),
        (
            base(
                json!([{"id": "A", "address": "0x1"}, {"id": "B", "address": "0x1"}]),
                json!([]),
            ),
            "vivos en la misma dirección",
        ),
        (
            base(a.clone(), json!([{"name": "p", "id": "A"}])),
            "repetido",
        ),
    ];
    for (bloque, esperado) in casos {
        let e = error_de(bloque.clone());
        assert!(e.contains(esperado), "{bloque}: {e}");
    }
    // Java no acepta destinos de C.
    let java = json!({"type": "object_heap", "frames": [{"function": "main", "vars": [{"name": "p", "ref": "A[0]"}]}], "objects": [{"id": "A", "elements": [1]}]});
    assert!(error_de(java).contains("refiere a 'A[0]'"));
}

#[test]
fn c_direcciones_de_las_variables() {
    let s = svg(json!({"type": "object_heap", "variant": "c", "frames": [
            {"function": "main", "vars": [{"name": "v", "type": "int *", "id": "v", "address": "0x7fe0", "ref": "B"}]},
            {"function": "f", "params": [{"name": "p", "type": "int **", "address": "0x7fc8", "ref": "v"}]}
        ], "objects": [{"id": "B", "type": "int[2]", "elements": [1, 2]}]})).unwrap();
    assert!(s.contains(">0x7fe0<") && s.contains(">0x7fc8<"));
    // Fuera de C, `address` no se dibuja.
    let j = svg(json!({"type": "object_heap", "frames": [{"function": "main", "vars": [{"name": "x", "value": 1, "address": "0x10"}]}]})).unwrap();
    assert!(!j.contains("0x10"));
}

#[test]
fn python_objeto_inmutable_deja_espacio_para_candado() {
    let s = svg(json!({
        "type": "object_heap",
        "variant": "python",
        "frames": [{"function": "<módulo>", "vars": [{"name": "n", "ref": "N1"}]}],
        "objects": [{"id": "N1", "type": "int", "value": 10}]
    }))
    .unwrap();
    // El bloque de int #N1 (inmutable) debe ensancharse por encima del mínimo de 70px
    // para que el candado no se superponga con el rótulo del tipo.
    assert!(
        !s.contains("width=\"70\""),
        "el objeto inmutable quedó en 70px y el candado pisa el rótulo:\n{s}"
    );
}
