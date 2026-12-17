//! Bosque de conjuntos disjuntos (`disjoint_set` / Union-Find): punteros al padre, rango/tamaño
//! y `snapshots` opcionales mostrando compresión de caminos.

use crate::common::{
    encabezado, es_truthy, texto, Bloque, ErrorDiagrama, Lienzo, Punto, MONO, SANS,
};
use serde_json::Value;

struct VistaUf {
    rotulo: Option<String>,
    padres: Vec<usize>,
    rangos: Vec<usize>,
}

fn leer_vista_uf(obj: &serde_json::Map<String, Value>) -> Result<VistaUf, ErrorDiagrama> {
    let padres: Vec<usize> = match obj.get("parent").and_then(Value::as_array) {
        Some(a) if !a.is_empty() => a
            .iter()
            .take(14)
            .enumerate()
            .map(|(i, v)| v.as_u64().map_or(i, |u| u as usize))
            .collect(),
        _ => {
            return Err(ErrorDiagrama::new(
                "falta 'parent' (lista de índices padre)",
            ))
        }
    };
    let n = padres.len();
    let rangos: Vec<usize> = match obj.get("rank").and_then(Value::as_array) {
        Some(a) => a
            .iter()
            .take(n)
            .map(|v| v.as_u64().unwrap_or(0) as usize)
            .collect(),
        None => Vec::new(),
    };
    Ok(VistaUf {
        rotulo: obj.get("label").filter(|v| !v.is_null()).map(texto),
        padres,
        rangos,
    })
}

fn dibujar_vista_uf(c: &mut Lienzo, v: &VistaUf, x0: f64, y0: f64, en_blanco: bool) -> Punto {
    let n = v.padres.len();
    let mut y = y0;
    if let Some(ref rot) = v.rotulo {
        c.t(x0, y + 10.0, rot, 10.5, 700, "textMain", "start", SANS);
        y += 18.0;
    }

    // Calcular profundidad de cada nodo hasta su raíz (con cota n para evitar ciclos)
    let mut prof = vec![0usize; n];
    for (i, slot) in prof.iter_mut().enumerate().take(n) {
        let mut cur = i;
        let mut d = 0usize;
        while cur < n && v.padres[cur] != cur && d < n {
            cur = v.padres[cur];
            d += 1;
        }
        *slot = d;
    }
    let max_d = prof.iter().copied().max().unwrap_or(0);
    let paso_x = 52.0;
    let paso_y = 48.0;
    let r = 15.0;

    let mut pos: Vec<(f64, f64)> = Vec::with_capacity(n);
    for (i, &d) in prof.iter().enumerate() {
        pos.push((x0 + 20.0 + i as f64 * paso_x, y + 20.0 + d as f64 * paso_y));
    }

    // Flechas hacia el padre
    for (i, &p) in v.padres.iter().enumerate() {
        if p < n && p != i {
            let (x1, y1) = pos[i];
            let (x2, y2) = pos[p];
            let dx = x2 - x1;
            let dy = y2 - y1;
            let dist = dx.hypot(dy).max(1.0);
            c.linea(
                x1 + dx / dist * r,
                y1 + dy / dist * r,
                x2 - dx / dist * (r + 3.0),
                y2 - dy / dist * (r + 3.0),
                "accentPrimary",
                1.6,
                Some("main"),
                "",
            );
        }
    }

    // Nodos
    for (i, &(nx, ny)) in pos.iter().enumerate() {
        let es_raiz = v.padres[i] == i;
        c.add(format!(
            r#"<circle cx="{nx:.1}" cy="{ny:.1}" r="{r:.1}" fill="{}" stroke="{}" stroke-width="{}"/>"#,
            if es_raiz { c.pal.fill_highlight.as_ref() } else { c.pal.fill_cell.as_ref() },
            if es_raiz { c.pal.accent_primary.as_ref() } else { c.pal.stroke_main.as_ref() },
            if es_raiz { "2.0" } else { "1.4" }
        ));
        if !en_blanco {
            c.t(
                nx,
                ny + 4.5,
                &i.to_string(),
                11.5,
                700,
                "textMain",
                "middle",
                MONO,
            );
        }
        if let Some(&rk) = v.rangos.get(i) {
            if es_raiz {
                c.t(
                    nx,
                    ny - r - 4.0,
                    &format!("r={rk}"),
                    8.5,
                    600,
                    "textSub",
                    "middle",
                    MONO,
                );
            }
        }
    }

    // Arreglo parent[] debajo
    let y_arr = y + 20.0 + max_d as f64 * paso_y + 34.0;
    let cw = 36.0;
    let ch = 26.0;
    c.t(
        x0,
        y_arr + 17.0,
        "parent[]:",
        9.5,
        700,
        "textSub",
        "start",
        MONO,
    );
    let x_arr = x0 + 62.0;
    for (i, &p) in v.padres.iter().enumerate() {
        let cx = x_arr + i as f64 * cw;
        c.r(cx, y_arr, cw, ch, "fillCell", 1.1, 0.0);
        c.t(
            cx + cw / 2.0,
            y_arr - 4.0,
            &i.to_string(),
            8.5,
            600,
            "textMuted",
            "middle",
            MONO,
        );
        if en_blanco {
            c.vacio(cx + 5.0, cx + cw - 5.0, y_arr + ch - 6.0);
        } else {
            c.t(
                cx + cw / 2.0,
                y_arr + 17.0,
                &p.to_string(),
                10.5,
                700,
                "textMain",
                "middle",
                MONO,
            );
        }
    }

    let w = (x0 + 20.0 + n as f64 * paso_x).max(x_arr + n as f64 * cw + 14.0);
    (w, y_arr + ch + 14.0)
}

pub fn render(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let en_blanco = b.get("blank").is_some_and(es_truthy);
    let vistas: Vec<VistaUf> = if let Some(snaps) = b.get("snapshots").and_then(Value::as_array) {
        let mut v = Vec::new();
        for s in snaps.iter().take(4) {
            if let Some(o) = s.as_object() {
                v.push(leer_vista_uf(o)?);
            }
        }
        if v.is_empty() {
            return Err(ErrorDiagrama::new("'snapshots' está vacío"));
        }
        v
    } else {
        vec![leer_vista_uf(b)?]
    };

    let top = encabezado(c, b, "");
    let mut y = top + 12.0;
    let mut max_x = 0.0_f64;
    for (i, v) in vistas.iter().enumerate() {
        if i > 0 {
            y += 10.0;
        }
        let (w, y_fin) = dibujar_vista_uf(c, v, 14.0, y, en_blanco);
        max_x = max_x.max(w);
        y = y_fin;
    }
    Ok((max_x, y + 6.0))
}
