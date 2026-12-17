//! Diagramas pedagógicos orientados a programación introductoria:
//! `code_anatomy`, `expr_eval`, `func_box`, `sequence_op`, `format_grid` y `exception_flow`.

pub mod anatomia;
pub mod evaluacion;
pub mod excepciones;
pub mod funcion;
pub mod grilla_formato;
pub mod secuencia_op;

use crate::common::{ErrorDiagrama, Lienzo};
use dibu_core::Registro;

pub fn registrar(reg: &mut Registro) {
    reg.registrar("code_anatomy", |c, b| {
        anatomia::render(c, b).map_err(|e| prefijo("code_anatomy", e))
    });
    reg.registrar("expr_eval", |c, b| {
        evaluacion::render(c, b).map_err(|e| prefijo("expr_eval", e))
    });
    reg.registrar("func_box", |c, b| {
        funcion::render(c, b).map_err(|e| prefijo("func_box", e))
    });
    reg.registrar("sequence_op", |c, b| {
        secuencia_op::render(c, b).map_err(|e| prefijo("sequence_op", e))
    });
    reg.registrar("format_grid", |c, b| {
        grilla_formato::render(c, b).map_err(|e| prefijo("format_grid", e))
    });
    reg.registrar("exception_flow", |c, b| {
        excepciones::render(c, b).map_err(|e| prefijo("exception_flow", e))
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

/// Resuelve un color por nombre o hex respetando la paleta (`ink`, `color`, `dark`).
pub(crate) fn color_acento(c: &Lienzo, espec: Option<&str>, indice: usize) -> String {
    let es_tinta = c.pal.accent_primary == "#000000";
    let es_oscuro = c.pal.background == "#0f172a";

    if let Some(raw) = espec {
        let t = raw.trim();
        if t.starts_with('#') && (t.len() == 4 || t.len() == 7) {
            return t.to_string();
        }
        let low = t.to_ascii_lowercase();
        if es_tinta {
            return match low.as_str() {
                "muted" | "gray" | "grey" | "gris" => c.pal.stroke_muted.to_string(),
                _ => c.pal.stroke_main.to_string(),
            };
        }
        return match low.as_str() {
            "primary" | "accent" => c.pal.accent_primary.to_string(),
            "main" | "black" | "negro" => c.pal.stroke_main.to_string(),
            "muted" | "gray" | "grey" | "gris" => c.pal.stroke_muted.to_string(),
            "blue" | "azul" => if es_oscuro { "#60a5fa" } else { "#2563eb" }.to_string(),
            "red" | "rojo" => if es_oscuro { "#f87171" } else { "#dc2626" }.to_string(),
            "green" | "verde" => if es_oscuro { "#4ade80" } else { "#16a34a" }.to_string(),
            "amber" | "ambar" | "yellow" | "amarillo" => {
                if es_oscuro { "#fbbf24" } else { "#d97706" }.to_string()
            }
            "orange" | "naranja" => if es_oscuro { "#fb923c" } else { "#ea580c" }.to_string(),
            "purple" | "violeta" | "morado" => {
                if es_oscuro { "#a78bfa" } else { "#7c3aed" }.to_string()
            }
            "teal" | "cyan" | "celeste" => {
                if es_oscuro { "#2dd4bf" } else { "#0d9488" }.to_string()
            }
            _ => c.pal.accent_primary.to_string(),
        };
    }

    if es_tinta {
        const TINTA: [&str; 4] = ["#000000", "#334155", "#475569", "#1e293b"];
        return TINTA[indice % TINTA.len()].to_string();
    }
    const CLARO: [&str; 6] = [
        "#2563eb", "#16a34a", "#d97706", "#7c3aed", "#dc2626", "#0d9488",
    ];
    const OSCURO: [&str; 6] = [
        "#60a5fa", "#4ade80", "#fbbf24", "#a78bfa", "#f87171", "#2dd4bf",
    ];
    let ciclo = if es_oscuro { &OSCURO } else { &CLARO };
    ciclo[indice % ciclo.len()].to_string()
}

/// Infiere un tipo de Python simple a partir de una representación textual.
pub(crate) fn inferir_tipo_python(val: &str) -> &'static str {
    let t = val.trim();
    if t == "True" || t == "False" {
        "bool"
    } else if t == "None" {
        "NoneType"
    } else if (t.starts_with('"') && t.ends_with('"') && t.len() >= 2)
        || (t.starts_with('\'') && t.ends_with('\'') && t.len() >= 2)
    {
        "str"
    } else if t.starts_with('[') && t.ends_with(']') {
        "list"
    } else if t.starts_with('(') && t.ends_with(')') {
        "tuple"
    } else if t.starts_with('{') && t.ends_with('}') {
        if t.contains(':') || t == "{}" {
            "dict"
        } else {
            "set"
        }
    } else if t.parse::<i64>().is_ok() {
        "int"
    } else if t.parse::<f64>().is_ok() {
        "float"
    } else {
        "expr"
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
    fn code_anatomy_render_y_blank() {
        let yaml = r#"
type: code_anatomy
lang: python
showIndent: true
code: |
  def saludar(nombre, saludo="Hola"):
      mensaje = f"{saludo}, {nombre}"
      return mensaje
annotations:
  - { line: 1, match: "def", label: "Palabra clave", pos: top }
  - { line: 1, match: "saludar", label: "Nombre", pos: top }
  - { line: 1, match: "nombre", label: "Parámetro posicional", pos: bottom }
  - { line: 3, match: "return mensaje", label: "Valor de retorno", pos: right }
"#;
        let svg = render_ok(yaml);
        assert!(svg.contains("Palabra clave"));
        assert!(svg.contains("Valor de retorno"));
        assert!(svg.contains("python"));

        let r = reg();
        let b_blank = &leer_bloques(&format!("{yaml}\nblank: true\n")).unwrap()[0];
        let svg_b = r.renderizar(b_blank, true).unwrap();
        assert!(!svg_b.contains("Palabra clave"));
    }

    #[test]
    fn expr_eval_cascada_con_tipos_y_cortocircuito() {
        let svg = render_ok(
            r#"
type: expr_eval
expr: "2 + 3 * 4 ** 2"
showTypes: true
steps:
  - { sub: "4 ** 2", result: "16", rule: "1. Potencia (**)" }
  - { sub: "3 * 16", result: "48", rule: "2. Multiplicación (*)" }
  - { sub: "2 + 48", result: "50", rule: "3. Suma (+)" }
"#,
        );
        assert!(svg.contains("1. Potencia"));
        assert!(svg.contains(">50<"));
        assert!(svg.contains("int"));
    }

    #[test]
    fn func_box_print_vs_return_implicito() {
        let svg = render_ok(
            r#"
type: func_box
name: "sumar_mal(a, b)"
inputs:
  - { name: a, value: "3" }
  - { name: b, value: "5" }
sideEffects:
  - { target: consola, label: "print(8)" }
output: { value: "None", style: implicit }
"#,
        );
        assert!(svg.contains("sumar_mal(a, b)"));
        assert!(svg.contains("consola: print(8)"));
        assert!(svg.contains("implícito"));
        assert!(svg.contains(">None<"));
    }

    #[test]
    fn sequence_op_in_place_y_copia() {
        let svg = render_ok(
            r#"
type: sequence_op
before: { id: L, type: list, items: [10, 20, 30] }
op: "L.pop(1)"
returns: "20"
inPlace: true
after: { id: L, type: list, items: [10, 30], removed: [1] }
"#,
        );
        assert!(svg.contains("L.pop(1)"));
        assert!(svg.contains("in-place"));
        assert!(svg.contains("retorna → 20"));
    }

    #[test]
    fn format_grid_centrado_con_relleno() {
        let svg = render_ok(
            r#"
type: format_grid
expr: 'f"{42.5:*^10.2f}"'
width: 10
align: center
fill: "*"
output: "**42.50***"
"#,
        );
        assert!(svg.contains("centrado (^)"));
        assert!(svg.contains("ancho = 10"));
    }

    #[test]
    fn exception_flow_capturada_y_traceback() {
        let svg_cap = render_ok(
            r#"
type: exception_flow
frames:
  - { name: main, code: "except ValueError:", catches: ValueError }
  - { name: procesar_datos, code: "return calcular(x)" }
  - { name: calcular, code: "raise ValueError('negativo')", raises: ValueError }
"#,
        );
        assert!(svg_cap.contains("raise ValueError"));
        assert!(svg_cap.contains("desenrollado"));
        assert!(svg_cap.contains("capturada: ValueError"));

        let svg_tb = render_ok(
            r#"
type: exception_flow
frames:
  - { name: main }
  - { name: dividir, raises: ZeroDivisionError }
"#,
        );
        assert!(svg_tb.contains("Traceback: ZeroDivisionError"));
    }

    #[test]
    fn extensiones_seccion3_cs() {
        let svg_heap = render_ok(
            r#"
type: object_heap
variant: python
steps:
  - label: "Inicio"
    frames: [{ function: "<módulo>", vars: [{ name: a, ref: L1 }] }]
    objects: [{ id: L1, type: list, elements: [1, 2] }, { id: N1, type: int, value: 42 }]
  - statement: "b = a"
    frames: [{ function: "<módulo>", vars: [{ name: a, ref: L1 }, { name: b, ref: L1 }] }]
    objects: [{ id: L1, type: list, elements: [1, 2] }]
"#,
        );
        assert!(svg_heap.contains("b = a"));

        let svg_arr = render_ok(
            r#"
type: array
values: [10, 20, 30, 40]
dualIndices: true
slice: { start: 3, stop: null, step: -2 }
cursor: { before: 1, after: 2, removed: 1, label: x }
"#,
        );
        assert!(svg_arr.contains("Negativo:"));
        assert!(svg_arr.contains("step = -2"));
        assert!(svg_arr.contains("x (antes)"));

        let svg_traza = render_ok(
            r#"
type: trace_table
variant: program
highlightChanges: true
columns: [i, j, suma]
rows:
  - { group: "i=1", stage: iteration, values: [1, 1, 1] }
  - { group: "i=1", stage: continue, values: [1, 2, 1] }
  - { group: "i=2", stage: break, values: [2, 1, 3] }
"#,
        );
        assert!(svg_traza.contains("Externo"));
        assert!(svg_traza.contains(">continue<"));
        assert!(svg_traza.contains(">break<"));

        let svg_sc = render_ok(
            r#"
type: scopes
variant: python_legb
scopes:
  - { name: builtins, kind: builtins, vars: { len: "<fn>" } }
  - { name: modulo, kind: global, vars: { x: 10 } }
  - { name: f, kind: function, vars: { x: 20 } }
lookup: [x, len]
"#,
        );
        assert!(svg_sc.contains("local (L)"));
        assert!(svg_sc.contains("global (G)"));
    }
}
