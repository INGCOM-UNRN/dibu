//! Árbol de prefijos (`trie`): aristas etiquetadas por carácter y doble círculo en fin de palabra.

use crate::common::{
    encabezado, es_truthy, texto, Bloque, ErrorDiagrama, Lienzo, Punto, MONO, SANS,
};
use serde_json::Value;
use std::collections::BTreeMap;

const MAX_PALABRAS: usize = 16;

#[derive(Default)]
struct NodoTrie {
    fin: bool,
    hijos: BTreeMap<char, NodoTrie>,
}

impl NodoTrie {
    fn insertar(&mut self, palabra: &str) {
        let mut cur = self;
        for ch in palabra.chars() {
            cur = cur.hijos.entry(ch).or_default();
        }
        cur.fin = true;
    }
    fn hojas(&self) -> usize {
        if self.hijos.is_empty() {
            1
        } else {
            self.hijos.values().map(Self::hojas).sum()
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn dibujar_trie(
    c: &mut Lienzo,
    nodo: &NodoTrie,
    x_izq: f64,
    x_der: f64,
    y: f64,
    dy: f64,
    prefijo_actual: &str,
    resaltar: Option<&str>,
    en_blanco: bool,
    max_y: &mut f64,
) -> f64 {
    let cx = (x_izq + x_der) / 2.0;
    *max_y = (*max_y).max(y + 24.0);

    let tot_h = nodo.hojas().max(1) as f64;
    let mut cur_x = x_izq;
    for (&ch, hijo) in &nodo.hijos {
        let frac = hijo.hojas().max(1) as f64 / tot_h;
        let w_sub = (x_der - x_izq) * frac;
        let next_pref = format!("{prefijo_actual}{ch}");
        let en_camino = resaltar.is_some_and(|r| r.starts_with(&next_pref));
        let hx = dibujar_trie(
            c,
            hijo,
            cur_x,
            cur_x + w_sub,
            y + dy,
            dy,
            &next_pref,
            resaltar,
            en_blanco,
            max_y,
        );
        let col_arista = if en_camino {
            "accentPrimary"
        } else {
            "strokeSub"
        };
        c.linea(
            cx,
            y + 13.0,
            hx,
            y + dy - 13.0,
            col_arista,
            if en_camino { 2.0 } else { 1.3 },
            None,
            "",
        );
        let mx = (cx + hx) / 2.0 + if hx < cx { -9.0 } else { 9.0 };
        let my = y + dy / 2.0 + 3.0;
        if !en_blanco {
            c.t(
                mx,
                my,
                &ch.to_string(),
                10.5,
                700,
                if en_camino {
                    "accentPrimary"
                } else {
                    "textMain"
                },
                "middle",
                MONO,
            );
        }
        cur_x += w_sub;
    }

    let activo = resaltar.is_some_and(|r| r == prefijo_actual);
    let r = 13.0_f64;
    c.add(format!(
        r#"<circle cx="{cx:.1}" cy="{y:.1}" r="{r:.1}" fill="{}" stroke="{}" stroke-width="1.6"/>"#,
        if activo {
            c.pal.fill_highlight.as_ref()
        } else {
            c.pal.fill_cell.as_ref()
        },
        if activo {
            c.pal.accent_primary.as_ref()
        } else {
            c.pal.stroke_main.as_ref()
        }
    ));
    if nodo.fin {
        c.add(format!(
            r#"<circle cx="{cx:.1}" cy="{y:.1}" r="{:.1}" fill="none" stroke="{}" stroke-width="1.3"/>"#,
            r - 3.5,
            c.pal.accent_primary
        ));
    }
    if prefijo_actual.is_empty() {
        c.t(cx, y + 3.5, "∅", 10.0, 700, "textSub", "middle", MONO);
    }
    cx
}

pub fn render(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let palabras: Vec<String> = match b.get("words").and_then(Value::as_array) {
        Some(arr) if !arr.is_empty() => arr.iter().take(MAX_PALABRAS).map(texto).collect(),
        _ => vec!["casa".into(), "caso".into(), "cama".into(), "copa".into()],
    };
    let resaltar = b.get("highlight").filter(|v| !v.is_null()).map(texto);
    let en_blanco = b.get("blank").is_some_and(es_truthy);

    let mut raiz = NodoTrie::default();
    for p in &palabras {
        raiz.insertar(p);
    }

    let top = encabezado(c, b, &format!("Palabras: {}", palabras.join(", ")));
    let hojas = raiz.hojas().max(2);
    let ancho = (hojas as f64 * 62.0).clamp(240.0, 560.0);
    let dy = 48.0;
    let mut max_y = top + 30.0;

    dibujar_trie(
        c,
        &raiz,
        16.0,
        16.0 + ancho,
        top + 24.0,
        dy,
        "",
        resaltar.as_deref(),
        en_blanco,
        &mut max_y,
    );

    c.t(
        16.0,
        max_y + 10.0,
        "doble círculo: fin de palabra",
        9.0,
        500,
        "textSub",
        "start",
        SANS,
    );
    Ok((ancho + 32.0, max_y + 20.0))
}
