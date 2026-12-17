//! Diagramas de OOP, JVM, grafos y estructuras avanzadas:
//! `generics_variance`, `vtable`, `graph`, `trie`, `disjoint_set`, `io_pipeline` y `flame_graph`.

pub mod conjuntos_disjuntos;
pub mod genericos;
pub mod grafo;
pub mod llama;
pub mod trie;
pub mod tuberia_io;
pub mod vtable;

use crate::common::ErrorDiagrama;
use dibu_core::Registro;

pub fn registrar(reg: &mut Registro) {
    reg.registrar("generics_variance", |c, b| {
        genericos::render(c, b).map_err(|e| prefijo("generics_variance", e))
    });
    reg.registrar("vtable", |c, b| {
        vtable::render(c, b).map_err(|e| prefijo("vtable", e))
    });
    reg.registrar("graph", |c, b| {
        grafo::render(c, b).map_err(|e| prefijo("graph", e))
    });
    reg.registrar("trie", |c, b| {
        trie::render(c, b).map_err(|e| prefijo("trie", e))
    });
    reg.registrar("disjoint_set", |c, b| {
        conjuntos_disjuntos::render(c, b).map_err(|e| prefijo("disjoint_set", e))
    });
    reg.registrar("io_pipeline", |c, b| {
        tuberia_io::render(c, b).map_err(|e| prefijo("io_pipeline", e))
    });
    reg.registrar("flame_graph", |c, b| {
        llama::render(c, b).map_err(|e| prefijo("flame_graph", e))
    });
}

fn prefijo(tipo: &str, e: ErrorDiagrama) -> ErrorDiagrama {
    let p = format!("{tipo}: ");
    if e.0.starts_with(&p) {
        e
    } else {
        ErrorDiagrama::new(format!("{p}{}", e.0))
    }
}

#[cfg(test)]
mod tests {
    use dibu_core::{leer_bloques, Registro};

    fn reg() -> Registro {
        let mut r = Registro::new();
        crate::registrar(&mut r);
        r
    }

    fn render_ok(yaml: &str) -> String {
        let r = reg();
        let b = &leer_bloques(yaml).unwrap()[0];
        let svg = r.renderizar(b, false).unwrap();
        assert!(svg.contains("<svg") && svg.contains("</svg>"));
        svg
    }

    #[test]
    fn nuevos_tipos_oop_y_estructuras() {
        let svg_gv = render_ok(
            "type: generics_variance\nvariant: variance\nbase: Animal\nsub: Perro\ncontainer: List\n",
        );
        assert!(svg_gv.contains("Invariante") && svg_gv.contains("Covariante"));

        let svg_pecs = render_ok("type: generics_variance\nvariant: pecs\nbase: Number\n");
        assert!(svg_pecs.contains("Producer → Extends"));

        let svg_er = render_ok("type: generics_variance\nvariant: erasure\n");
        assert!(svg_er.contains("Type Erasure"));

        let svg_vt = render_ok(
            "type: vtable\ninstance: 'e : Gerente'\ncall: 'calcularBono()'\nclasses:\n  - name: Gerente\n    methods:\n      - { name: 'calcularBono()', target: 'Gerente::calcularBono', overridden: true }\n      - { name: 'getNombre()', target: 'Empleado::getNombre' }\n",
        );
        assert!(svg_vt.contains("vtable(Gerente)") && svg_vt.contains("Gerente::calcularBono"));

        let svg_g = render_ok(
            "type: graph\ndirected: true\nnodes: [{id: A, state: visited}, {id: B, state: frontier}, {id: C}]\nedges: [{from: A, to: B, weight: 4, state: tree}, {from: B, to: C, weight: 2}]\n",
        );
        assert!(svg_g.contains(">A<") && svg_g.contains(">4<"));

        let svg_t = render_ok("type: trie\nwords: [casa, caso, cama]\nhighlight: casa\n");
        assert!(svg_t.contains("doble círculo"));

        let svg_uf = render_ok(
            "type: disjoint_set\nsnapshots:\n  - { label: 'Antes', parent: [0, 0, 1, 2], rank: [2, 1, 0, 0] }\n  - { label: 'Compresión', parent: [0, 0, 0, 0], rank: [2, 0, 0, 0] }\n",
        );
        assert!(svg_uf.contains("Compresión") && svg_uf.contains("parent[]:"));

        let svg_io = render_ok("type: io_pipeline\nshowCloseOrder: true\n");
        assert!(svg_io.contains("BufferedReader") && svg_io.contains("try-with-resources"));

        let svg_fg = render_ok("type: flame_graph\n");
        assert!(svg_fg.contains("main (100%)") && svg_fg.contains("ordenar()"));
    }

    #[test]
    fn variantes_seccion3_p2() {
        let svg_oop = render_ok(
            "type: object_heap\nvariant: java_oop\nframes:\n  - { function: main, vars: [{ name: e, type: Empleado, ref: G1, final: true }] }\nobjects:\n  - { id: G1, type: Gerente, fields: [{ name: bono, value: 500 }] }\n  - { id: CFG, type: Config, static: true, fields: [{ name: MAX, value: 10 }] }\n",
        );
        assert!(svg_oop.contains("Metaspace / static"));

        let svg_gc = render_ok(
            "type: object_heap\nvariant: gc\nframes:\n  - { function: main, vars: [{ name: a, type: A, ref: O1 }] }\nobjects:\n  - { id: O1, type: A, gen: Eden, value: 'vivo' }\n  - { id: O2, type: B, gen: 'Old Gen', gcState: collected, value: 'viejo' }\n",
        );
        assert!(svg_gc.contains("GC Roots (Stack)") && svg_gc.contains("Eden"));

        let svg_ew = render_ok(
            "type: call_stack\nvariant: exception_unwinding\nframes:\n  - { function: main, catchBlock: IOException }\n  - { function: leerConfig, finallyBlock: 'cerrar()', unwound: true }\n  - { function: abrirArchivo, throws: IOException }\n",
        );
        assert!(svg_ew.contains("catch (IOException)") && svg_ew.contains("Heap: excepción"));

        let svg_da = render_ok(
            "type: array\nvariant: dynamic_array\nvalues: [10, 20, 30]\nsize: 3\ncapacity: 6\ncredits: [0, 0, 2]\n",
        );
        assert!(svg_da.contains("size = 3") && svg_da.contains("capacity = 6"));

        let svg_sb =
            render_ok("type: array\nvariant: stream_buffer\ntext: \"25\\nJuan\\n\"\npos: 2\n");
        assert!(svg_sb.contains("EOF") && svg_sb.contains("\\n"));

        let svg_cb = render_ok(
            "type: queue\nvariant: circular_buffer\ncapacity: 5\nfrontIndex: 1\nvalues: [3, 7]\n",
        );
        assert!(svg_cb.contains("<svg"));

        let svg_adt = render_ok(
            "type: adt\nvariant: algebraic_contract\nname: Pila\nsorts: [Pila, Elem, Bool]\noperations: [{ signature: 'apilar(Pila, Elem) -> Pila', kind: generador }]\naxioms: ['tope(apilar(p, x)) == x']\ninvariant: 'tamaño >= 0'\ncomplexity: 'O(1) amortizado'\n",
        );
        assert!(svg_adt.contains("1. Sorts y Signatura") && svg_adt.contains("3. Axiomas"));
    }
}
