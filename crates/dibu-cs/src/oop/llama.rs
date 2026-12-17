//! Gráfico de llamas declarativo (`flame_graph`): marcos apilados proporcionalmente al
//! porcentaje de muestras de CPU (`root: {name, pct, children}` o `frames: [...]`).

use crate::common::{
    encabezado, es_truthy, texto, Bloque, ErrorDiagrama, Lienzo, Punto, MONO, SANS,
};
use crate::pedagogia::color_acento;
use serde_json::Value;

struct NodoLlama {
    nombre: String,
    pct: f64,
    hijos: Vec<NodoLlama>,
}

fn leer_nodo(v: &Value, prof: usize) -> Result<NodoLlama, ErrorDiagrama> {
    if prof > 8 {
        return Err(ErrorDiagrama::new(
            "profundidad máxima de flame_graph excedida (8)",
        ));
    }
    let Some(obj) = v.as_object() else {
        return Err(ErrorDiagrama::new(
            "cada marco debe ser un objeto {name, pct, children?}",
        ));
    };
    let nombre = obj
        .get("name")
        .filter(|x| !x.is_null())
        .map(texto)
        .unwrap_or_else(|| "frame".to_string());
    let pct = obj
        .get("pct")
        .or_else(|| obj.get("percent"))
        .and_then(Value::as_f64)
        .unwrap_or(100.0)
        .clamp(1.0, 100.0);
    let mut hijos = Vec::new();
    if let Some(arr) = obj.get("children").and_then(Value::as_array) {
        for ch in arr.iter().take(12) {
            hijos.push(leer_nodo(ch, prof + 1)?);
        }
    }
    Ok(NodoLlama { nombre, pct, hijos })
}

fn altura_max(n: &NodoLlama) -> usize {
    1 + n.hijos.iter().map(altura_max).max().unwrap_or(0)
}

#[allow(clippy::too_many_arguments)]
fn dibujar_nodo(
    c: &mut Lienzo,
    n: &NodoLlama,
    x: f64,
    w_total: f64,
    nivel: usize,
    y_base: f64,
    bar_h: f64,
    en_blanco: bool,
    idx_color: &mut usize,
) {
    let w = (w_total * (n.pct / 100.0)).max(26.0);
    let y = y_base - (nivel + 1) as f64 * (bar_h + 2.0);
    let col = color_acento(c, None, *idx_color);
    *idx_color += 1;
    c.add(format!(
        r#"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{bar_h:.1}" rx="2" fill="{col}" fill-opacity="0.22" stroke="{col}" stroke-width="1.3"/>"#
    ));
    let lbl = if en_blanco && nivel > 0 {
        format!("{} (___%)", n.nombre)
    } else {
        format!("{} ({:.0}%)", n.nombre, n.pct)
    };
    if c.ancho_texto(&lbl, 9.5) + 8.0 <= w {
        c.t(
            x + w / 2.0,
            y + bar_h / 2.0 + 3.5,
            &lbl,
            9.5,
            700,
            "textMain",
            "middle",
            MONO,
        );
    } else if c.ancho_texto(&n.nombre, 9.0) + 6.0 <= w {
        c.t(
            x + w / 2.0,
            y + bar_h / 2.0 + 3.5,
            &n.nombre,
            9.0,
            700,
            "textMain",
            "middle",
            MONO,
        );
    }
    let mut cx = x;
    for h in &n.hijos {
        dibujar_nodo(
            c,
            h,
            cx,
            w_total,
            nivel + 1,
            y_base,
            bar_h,
            en_blanco,
            idx_color,
        );
        cx += w_total * (h.pct / 100.0);
    }
}

pub fn render(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let raiz = match b.get("root") {
        Some(v) if !v.is_null() => leer_nodo(v, 0)?,
        _ => NodoLlama {
            nombre: "main".into(),
            pct: 100.0,
            hijos: vec![
                NodoLlama {
                    nombre: "procesar()".into(),
                    pct: 70.0,
                    hijos: vec![
                        NodoLlama {
                            nombre: "ordenar()".into(),
                            pct: 45.0,
                            hijos: vec![],
                        },
                        NodoLlama {
                            nombre: "filtrar()".into(),
                            pct: 25.0,
                            hijos: vec![],
                        },
                    ],
                },
                NodoLlama {
                    nombre: "io()".into(),
                    pct: 30.0,
                    hijos: vec![],
                },
            ],
        },
    };
    let en_blanco = b.get("blank").is_some_and(es_truthy);
    let niveles = altura_max(&raiz);
    let bar_h = 24.0;
    let w_total = 480.0;
    let x0 = 14.0;
    let top = encabezado(c, b, "");
    let y_base = top + 12.0 + niveles as f64 * (bar_h + 2.0);
    let mut idx_col = 0usize;

    dibujar_nodo(
        c,
        &raiz,
        x0,
        w_total,
        0,
        y_base,
        bar_h,
        en_blanco,
        &mut idx_col,
    );

    c.t(
        x0,
        y_base + 14.0,
        "ancho proporcional al % de muestras de CPU · base abajo, callees arriba",
        9.0,
        500,
        "textSub",
        "start",
        SANS,
    );
    Ok((x0 + w_total + 18.0, y_base + 24.0))
}
