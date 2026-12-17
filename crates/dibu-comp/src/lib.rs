//! Diagramas de ingeniería en computación: sistemas digitales, arquitectura de computadoras,
//! sistemas operativos, redes y bases de datos.

#![warn(clippy::missing_safety_doc)]

pub mod algoritmos;
pub mod arquitectura;
pub mod bd;
pub mod comun;
pub mod digital;
mod esquemas;
pub mod estructuras;
pub mod logica;
mod proyectores;
pub mod redes;
pub mod so;

use comun::envolver;
use dibu_core::Registro;

macro_rules! registrar_tipos {
    ($reg:expr, $( $tipo:literal => $f:path ),* $(,)?) => {
        $( $reg.registrar($tipo, |c, b| envolver($tipo, $f(c, b))); )*
    };
}

pub fn registrar(reg: &mut Registro) {
    reg.en_dominio("comp", |reg| {
        registrar_tipos!(reg,
            "truth_table" => digital::render_truth_table,
            "karnaugh" => digital::render_karnaugh,
            "logic_circuit" => digital::render_logic_circuit,
            "pipeline" => arquitectura::render_pipeline,
            "ieee754" => arquitectura::render_ieee754,
            "cache" => arquitectura::render_cache,
            "cpu_scheduling" => so::render_cpu_scheduling,
            "page_table" => so::render_page_table,
            "page_replacement" => so::render_page_replacement,
            "subnetting" => redes::render_subnetting,
            "transaction_schedule" => bd::render_transaction_schedule,
            "heap" => estructuras::render_heap,
            "hash_table" => estructuras::render_hash_table,
            "avl" => estructuras::render_avl,
            "bplus_tree" => estructuras::render_bplus_tree,
            "dp_table" => algoritmos::render_dp_table,
            "dijkstra" => algoritmos::render_dijkstra,
            "turing" => algoritmos::render_turing,
        );
        reg.registrar_esquemas(esquemas::ESQUEMAS);
        proyectores::registrar(reg);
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

    fn render_ok(yaml: &str) -> String {
        let r = reg();
        let b = &leer_bloques(yaml).unwrap()[0];
        let svg = r.renderizar(b, true).unwrap();
        assert!(svg.contains("<svg"), "salida sin <svg");
        svg
    }

    #[test]
    fn registra_los_18_tipos_en_dominio_comp() {
        let r = reg();
        assert_eq!(r.tipos().len(), 18);
        assert!(r.contiene("comp/karnaugh"));
        assert!(r.contiene("comp/bplus_tree"));
    }

    #[test]
    fn render_truth_table_desde_minterms() {
        render_ok("type: truth_table\nvars: [A, B]\nminterms: [1, 2, 3]\n");
    }

    #[test]
    fn render_karnaugh_3_vars_con_indiferentes() {
        render_ok("type: karnaugh\nvars: [A, B, C]\nminterms: [1, 3, 5]\ndontCares: [7]\n");
    }

    #[test]
    fn render_logic_circuit_desde_expresion() {
        render_ok("type: logic_circuit\nexpr: \"(A & B) | ~C\"\n");
    }

    #[test]
    fn render_ieee754_single_y_double() {
        render_ok("type: ieee754\nvalue: -3.25\nformat: single\n");
        render_ok("type: ieee754\nvalue: 0.5\nformat: double\n");
    }

    #[test]
    fn render_pipeline_con_riesgos() {
        render_ok(
            "type: pipeline\ninstructions:\n  - \"ADD R1, R2, R3\"\n  - \"SUB R4, R1, R5\"\n",
        );
    }

    #[test]
    fn render_cache_asociativa_lru() {
        render_ok("type: cache\naddressBits: 16\ncacheSize: 64\nblockSize: 16\nways: 2\npolicy: lru\naccesses: [0, 16, 32, 0]\n");
    }

    #[test]
    fn render_cpu_scheduling_rr_y_sjf() {
        render_ok("type: cpu_scheduling\nalgorithm: rr\nquantum: 2\nprocesses:\n  - { name: P1, arrival: 0, burst: 5 }\n  - { name: P2, arrival: 1, burst: 3 }\n");
        render_ok("type: cpu_scheduling\nalgorithm: sjf\nprocesses:\n  - { name: P1, arrival: 0, burst: 4 }\n  - { name: P2, arrival: 1, burst: 2 }\n");
    }

    #[test]
    fn render_page_replacement_lru_opt_clock_fifo() {
        for alg in ["lru", "opt", "clock", "fifo"] {
            render_ok(&format!("type: page_replacement\nalgorithm: {alg}\nframes: 3\nreferences: [1, 2, 3, 4, 1, 2, 5]\n"));
        }
    }

    #[test]
    fn render_page_table_simple() {
        render_ok(
            "type: page_table\naddressBits: 12\npageSize: 256\ntable: [2, 5, null, 1]\naddresses: [0x120, 0x205]\n",
        );
    }

    #[test]
    fn render_subnetting_cidr() {
        render_ok("type: subnetting\nnetwork: \"192.168.1.0/24\"\nsubnets: [60, 28, 12]\n");
    }

    #[test]
    fn render_transaction_schedule_serializable_y_ciclo() {
        render_ok("type: transaction_schedule\nschedule: \"R1(X), W2(X), W1(Y), R2(Y)\"\n");
    }

    #[test]
    fn render_heap_min_y_max() {
        render_ok("type: heap\nkind: min\nvalues: [30, 10, 20, 5, 15]\n");
        render_ok("type: heap\nkind: max\nvalues: [10, 40, 20, 50]\n");
    }

    #[test]
    fn render_hash_table_lineal_y_encadenamiento() {
        render_ok("type: hash_table\nsize: 7\nmethod: linear\nkeys: [10, 17, 24, 3]\n");
        render_ok("type: hash_table\nsize: 5\nmethod: chaining\nkeys: [1, 6, 11, 2]\n");
    }

    #[test]
    fn render_avl_con_rotaciones_y_bplus() {
        render_ok("type: avl\nkeys: [30, 20, 10, 25, 40, 50, 45]\n");
        render_ok("type: bplus_tree\norder: 3\nkeys: [10, 20, 5, 6, 12, 30, 7, 17]\n");
    }

    #[test]
    fn render_dp_table_y_dijkstra() {
        render_ok("type: dp_table\nproblem: lcs\na: \"ABCBDAB\"\nb: \"BDCABA\"\n");
        render_ok("type: dijkstra\nnodes: [A, B, C, D]\nsource: A\nedges: [\"A-B:2\", \"B-C:3\", \"A-D:1\", \"D-C:1\"]\n");
    }

    #[test]
    fn render_turing_pasos() {
        render_ok("type: turing\ntape: \"101\"\nstart: q0\naccept: [qa]\ntransitions:\n  - \"q0, 1 -> q0, 0, R\"\n  - \"q0, 0 -> qa, 1, R\"\n");
    }

    #[test]
    fn render_truth_table_python_y_cortocircuito() {
        let svg = render_ok(
            "type: truth_table\nvariant: python\nshortCircuit: true\nexpr: \"edad_ok and entrada\"\n",
        );
        assert!(svg.contains(">True<") && svg.contains(">False<"));
        assert!(svg.contains("edad_ok and entrada"));
        assert!(svg.contains("cortocircuito"));
    }

    #[test]
    fn entradas_invalidas_devuelven_error_sin_panico() {
        let r = reg();
        for yaml in [
            "type: karnaugh\nvars: [A]\n",
            "type: subnetting\nnetwork: \"invalida\"\nsubnets: [10]\n",
            "type: cpu_scheduling\nalgorithm: rr\nquantum: 0\nprocesses: []\n",
        ] {
            let b = &leer_bloques(yaml).unwrap()[0];
            assert!(r.renderizar(b, true).is_err());
        }
    }
}
