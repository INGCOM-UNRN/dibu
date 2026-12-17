//! Diagramas de sistemas, memoria de bajo nivel, contratos y concurrencia para C:
//! `memory_map`, `heap_allocator`, `bitwise_op`, `stream_io`, `contract_box` y
//! `concurrency_timeline`.

pub mod asignador;
pub mod bits;
pub mod concurrencia;
pub mod contratos;
pub mod flujos;
pub mod mapa_memoria;

use crate::common::ErrorDiagrama;
use dibu_core::Registro;

pub fn registrar(reg: &mut Registro) {
    reg.registrar("memory_map", |c, b| {
        mapa_memoria::render(c, b).map_err(|e| prefijo("memory_map", e))
    });
    reg.registrar("heap_allocator", |c, b| {
        asignador::render(c, b).map_err(|e| prefijo("heap_allocator", e))
    });
    reg.registrar("bitwise_op", |c, b| {
        bits::render(c, b).map_err(|e| prefijo("bitwise_op", e))
    });
    reg.registrar("stream_io", |c, b| {
        flujos::render(c, b).map_err(|e| prefijo("stream_io", e))
    });
    reg.registrar("contract_box", |c, b| {
        contratos::render(c, b).map_err(|e| prefijo("contract_box", e))
    });
    reg.registrar("concurrency_timeline", |c, b| {
        concurrencia::render(c, b).map_err(|e| prefijo("concurrency_timeline", e))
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
    fn memory_map_process_y_threads() {
        let svg_p = render_ok(
            r#"
type: memory_map
variant: process
direction: low_to_high
segments:
  - { name: ".text", addr: "0x00400000", perms: "r-x", note: "código" }
  - { name: "Heap", perms: "rw-", grow: up }
  - { name: "Libre", kind: gap }
  - { name: "Stack", addr: "0x7fffffff", perms: "rw-", grow: down }
"#,
        );
        assert!(svg_p.contains(".text") && svg_p.contains("0x00400000") && svg_p.contains("r-x"));

        let svg_t = render_ok(
            r#"
type: memory_map
variant: threads
threads: ["T1", "T2"]
"#,
        );
        assert!(svg_t.contains("Stack T1") && svg_t.contains("TLS"));
    }

    #[test]
    fn heap_allocator_coalesce_y_overflow() {
        let svg = render_ok(
            r#"
type: heap_allocator
variant: coalesce
steps:
  - label: "Antes de free(B)"
    blocks:
      - { id: A, size: 32, state: free, header: "32|0" }
      - { id: B, size: 64, state: allocated, header: "64|1" }
      - { id: C, size: 32, state: free, header: "32|0" }
  - label: "Después de coalescing"
    blocks:
      - { id: ABC, size: 128, state: free, header: "128|0", mergedFrom: [A, B, C] }
"#,
        );
        assert!(svg.contains("Antes de free(B)") && svg.contains("fusión: A + B + C"));
    }

    #[test]
    fn bitwise_op_binary_shift_y_bitmask() {
        let svg_or = render_ok(
            r#"
type: bitwise_op
variant: binary_op
bits: 8
op: "|"
operands:
  - { label: estado, value: "0b00000101" }
  - { label: mascara, value: "0b00010000", highlight: [4] }
result: { label: nuevo, value: "0b00010101", hex: "0x15" }
"#,
        );
        assert!(svg_or.contains("0x15") && svg_or.contains("estado"));

        let svg_sh = render_ok(
            r#"
type: bitwise_op
variant: shift
bits: 8
op: ">>"
amount: 2
arithmetic: true
operands: [{ label: x, value: "0b10100000" }]
"#,
        );
        assert!(svg_sh.contains("0xE8"));

        let svg_bm = render_ok(
            r#"
type: bitwise_op
variant: bitmask
bits: 8
flags:
  - { bit: 0, name: ERR_IO, set: true }
  - { bit: 4, name: ERR_PERM, set: false }
"#,
        );
        assert!(svg_bm.contains("ERR_IO (1 &lt;&lt; 0)"));
    }

    #[test]
    fn stream_io_std_y_file_cursor() {
        let svg_std = render_ok(
            r#"
type: stream_io
variant: std_streams
process: "./filtro"
stdin: "datos.txt"
stdout: "salida.txt"
stderr: "errores.log"
"#,
        );
        assert!(svg_std.contains("0: stdin") && svg_std.contains("2: stderr"));

        let svg_fc = render_ok(
            r#"
type: stream_io
variant: file_cursor
file: "registros.bin"
records: ["reg[0]", "reg[1]", "reg[2]", "reg[3]"]
recordSize: 16
cursor: 2
anchors:
  - { kind: SEEK_SET, index: 0 }
  - { kind: SEEK_CUR, index: 2, label: "ftell() = 32" }
  - { kind: SEEK_END, index: 4 }
"#,
        );
        assert!(svg_fc.contains("SEEK_CUR") && svg_fc.contains("ftell() = 32"));
    }

    #[test]
    fn contract_box_tres_variantes() {
        let svg_h = render_ok(
            r#"
type: contract_box
variant: hoare
pre: "b != 0"
stmt: "dividir(a, b, res)"
post: "*res == a / b"
roles: { client: "Garantiza pre", provider: "Garantiza post" }
"#,
        );
        assert!(svg_h.contains("Precondición") && svg_h.contains("Cliente: Garantiza pre"));

        let svg_inv = render_ok(
            r#"
type: contract_box
variant: loop_invariant
init: "i = 0, s = 0"
invariant: "s == sum(a[0..i])"
guard: "i < n"
body: "s += a[i]; i++"
post: "s == sum(a[0..n])"
"#,
        );
        assert!(svg_inv.contains("Invariante") && svg_inv.contains("Preservación"));

        let svg_r = render_ok(
            r#"
type: contract_box
variant: responsibility
pre: "p != NULL"
post: "ret == OK"
"#,
        );
        assert!(svg_r.contains("Obligación") && svg_r.contains("Beneficio"));
    }

    #[test]
    fn concurrency_timeline_condvar_y_race() {
        let svg = render_ok(
            r#"
type: concurrency_timeline
variant: condvar
threads: ["Consumidor", "Productor"]
events:
  - { t: 0, thread: "Consumidor", op: "lock(m)" }
  - { t: 1, thread: "Consumidor", op: "cond_wait(cv, m)", state: blocked, note: "libera m" }
  - { t: 2, thread: "Productor", op: "cond_signal(cv)", target: "Consumidor" }
  - { t: 3, thread: "Consumidor", op: "read(dato)", state: critical }
"#,
        );
        assert!(svg.contains("Consumidor") && svg.contains("signal") && svg.contains("libera m"));
    }

    #[test]
    fn extensiones_seccion3_p1() {
        let svg_argv = render_ok(
            r#"
type: object_heap
variant: argv
args: ["./prog", "-v", "datos.txt"]
"#,
        );
        assert!(svg_argv.contains("argc") && svg_argv.contains("ARGV"));

        let svg_const = render_ok(
            r#"
type: object_heap
variant: c
frames:
  - function: main
    vars:
      - { name: p, type: "const int * const", ref: X, constPointer: true, constTarget: true }
      - { name: fn_ptr, type: "int (*)(int)", ref: F }
objects:
  - { id: X, type: int, value: 42 }
  - { id: F, type: "int(int)", kind: code_fn, value: "doble" }
"#,
        );
        assert!(svg_const.contains("const*") && svg_const.contains(">fn<"));

        let svg_pa = render_ok(
            r#"
type: array
variant: pointer_arith
values: [10, 20, 30]
typeSize: 4
"#,
        );
        assert!(svg_pa.contains("p+1 (+4B)"));

        let svg_cs = render_ok(
            r#"
type: array
variant: c_string
text: "hi"
capacity: 5
showGarbage: true
showSizeof: true
"#,
        );
        assert!(svg_cs.contains("sizeof(s) = 5 bytes") && svg_cs.contains(">?<"));

        let svg_ab = render_ok(
            r#"
type: complexity
variant: asymptotic_bound
bound: Theta
"#,
        );
        assert!(svg_ab.contains("n₀") && svg_ab.contains("Θ(g(n))"));

        let svg_mul = render_ok(
            r#"
type: matrix
variant: multiply
a: [[1, 2], [3, 4]]
b: [[5, 6], [7, 8]]
highlightRow: 0
highlightCol: 1
"#,
        );
        assert!(svg_mul.contains("C[0][1] = 1·6 + 2·8 = 22"));

        let svg_3d = render_ok(
            r#"
type: matrix
variant: 3d_slice
highlightLayer: 1
"#,
        );
        assert!(svg_3d.contains("m[2][2][2]") || svg_3d.contains("m[3][2][2]"));

        let svg_bf = render_ok(
            r#"
type: struct
variant: bitfield
name: "struct permisos"
unitBits: 8
fields:
  - { name: r, bits: 1 }
  - { name: w, bits: 1 }
  - { name: x, bits: 1 }
  - { name: mode, bits: 3 }
"#,
        );
        assert!(svg_bf.contains("usados: 6 bits") && svg_bf.contains("relleno (2b)"));

        let svg_cd = render_ok(
            r#"
type: code_anatomy
variant: c_decl
code: "int (*f)(int, int);"
annotations:
  - { line: 1, match: "f", label: "identificador", pos: top }
  - { line: 1, match: "*", label: "puntero a", pos: bottom }
"#,
        );
        assert!(svg_cd.contains("1. identificador") && svg_cd.contains("2. puntero a"));

        let svg_lk = render_ok(
            r#"
type: call_stack
frames:
  - { function: main, vars: [{ name: x, value: 5 }] }
  - { function: inc, params: [{ name: a, value: 5 }] }
links:
  - { from: "main.x", to: "inc.a", kind: copy }
"#,
        );
        assert!(svg_lk.contains(">copia<"));
    }
}
