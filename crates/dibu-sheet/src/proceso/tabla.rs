//! Banda de equipos PFD y tabla de corrientes.

use super::*;

// --------------------------------------------------------------------------- banda y tabla

pub(super) struct ItemBanda {
    pub(super) x: f64,
    pub(super) ancho: f64,
    pub(super) renglones: Vec<(String, f64, u16, &'static str, &'static str)>,
}

pub(super) fn items_banda(
    equipos: &[Equipo],
    en_blanco: bool,
    tip: &dibu_core::Tipografia,
) -> Vec<ItemBanda> {
    let mut v = Vec::new();
    for e in equipos.iter().filter(|e| !es_de_linea(e.kind)) {
        let mut r = vec![(e.tag.clone(), 11.0, 700u16, "textMain", MONO)];
        for n in e.nombre.iter().flat_map(|n| partir(n, 16)) {
            r.push((n, 9.5, 400, "textMain", SANS));
        }
        for s in e.specs.iter().flat_map(|s| partir(s, 20)) {
            r.push((s, 8.5, 400, "textSub", SANS));
        }
        if en_blanco || bool_opt(&e.datos, "blank", false) {
            r = r
                .into_iter()
                .map(|(t, s, p, col, f)| {
                    (
                        format!("{}{}{}", dibu_core::BLANCO_TEXTO, t, dibu_core::BLANCO_FIN),
                        s,
                        p,
                        col,
                        f,
                    )
                })
                .collect();
        }
        let ancho = r
            .iter()
            .map(|(t, s, ..)| tip.ancho_texto(&dibu_core::sin_marcas(t), *s))
            .fold(0.0, f64::max)
            + 12.0;
        v.push(ItemBanda {
            x: e.x,
            ancho,
            renglones: r,
        });
    }
    v.sort_by(|a, b| a.x.total_cmp(&b.x));
    v
}

/// Parte un texto en renglones de hasta `n` caracteres, por palabras.
pub(super) fn partir(t: &str, n: usize) -> Vec<String> {
    let mut v = Vec::new();
    let mut actual = String::new();
    for palabra in t.split(' ') {
        if !actual.is_empty() && actual.chars().count() + 1 + palabra.chars().count() > n {
            v.push(std::mem::take(&mut actual));
        }
        if !actual.is_empty() {
            actual.push(' ');
        }
        actual.push_str(palabra);
    }
    if !actual.is_empty() || v.is_empty() {
        v.push(actual);
    }
    v
}

/// Ubica los ítems de la banda: en una fila (o en varias, si no entran), cada uno lo más cerca
/// posible de su equipo sin pisarse con los vecinos. Devuelve (fila, x) de cada ítem y la
/// cantidad de filas.
pub(super) fn filas_banda(items: &[ItemBanda], ancho: f64) -> (Vec<(usize, f64)>, usize) {
    const AIRE: f64 = 10.0;
    let total: f64 = items.iter().map(|i| i.ancho + AIRE).sum();
    let n_filas = if items.len() < 2 || total <= ancho {
        1
    } else {
        ((total / ancho).ceil() as usize).clamp(2, items.len())
    };
    let mut salida = vec![(0usize, 0.0f64); items.len()];
    for f in 0..n_filas.min(items.len()) {
        let idx: Vec<usize> = (0..items.len()).filter(|k| k % n_filas == f).collect();
        let medio = |k: usize| items[idx[k]].ancho / 2.0;
        let mut xs: Vec<f64> = idx.iter().map(|&k| items[k].x).collect();
        let n = xs.len();
        xs[0] = xs[0].max(medio(0));
        for k in 1..n {
            xs[k] = xs[k].max(xs[k - 1] + medio(k - 1) + AIRE + medio(k));
        }
        // Si la fila se pasa del ancho, se corre hacia la izquierda (sin pasar del borde).
        let tope = ancho.max(total / n_filas as f64);
        if xs[n - 1] + medio(n - 1) > tope {
            xs[n - 1] = tope - medio(n - 1);
            for k in (0..n - 1).rev() {
                xs[k] = xs[k].min(xs[k + 1] - medio(k + 1) - AIRE - medio(k));
            }
            if xs[0] < medio(0) {
                let corrimiento = medio(0) - xs[0];
                for x in &mut xs {
                    *x += corrimiento;
                }
            }
        }
        for (k, &i) in idx.iter().enumerate() {
            salida[i] = (f, xs[k]);
        }
    }
    (salida, n_filas)
}

pub(super) fn alto_item(it: &ItemBanda) -> f64 {
    it.renglones.iter().map(|r| r.1 + 4.0).sum::<f64>() + 6.0
}

pub(super) struct Tabla {
    pub(super) columnas: Vec<String>,
    pub(super) filas: Vec<Vec<String>>,
    pub(super) titulo: String,
}

pub(super) fn leer_tabla(b: &Bloque) -> Result<Option<Tabla>, ErrorDiagrama> {
    let Some(v) = b.get("streamTable").filter(|v| !v.is_null()) else {
        return Ok(None);
    };
    let Some(m) = v.as_object() else {
        return Err(error_proceso("streamTable tiene que ser {columns, rows}"));
    };
    let columnas: Vec<String> = match m.get("columns").and_then(Value::as_array) {
        Some(l) if !l.is_empty() => l.iter().map(valor_str).collect(),
        _ => {
            return Err(error_proceso(
                "streamTable.columns: falta la lista de columnas",
            ))
        }
    };
    let Some(filas_v) = m.get("rows").and_then(Value::as_array) else {
        return Err(error_proceso("streamTable.rows: falta la lista de filas"));
    };
    let mut filas: Vec<Vec<String>> = Vec::with_capacity(filas_v.len());
    for (i, f) in filas_v.iter().enumerate() {
        let Some(celdas) = f.as_array() else {
            return Err(error_proceso(format!(
                "streamTable.rows[{i}] tiene que ser una lista"
            )));
        };
        if celdas.len() > columnas.len() {
            return Err(error_proceso(format!(
                "streamTable.rows[{i}] tiene {} valores y hay {} columnas",
                celdas.len(),
                columnas.len()
            )));
        }
        filas.push(celdas.iter().map(valor_str).collect());
    }
    let layout = m
        .get("layout")
        .filter(|v| !v.is_null())
        .map(texto_plano)
        .unwrap_or_else(|| "rows".into());
    let (columnas, filas) = match layout.as_str() {
        "rows" => (columnas, filas),
        "columns" => {
            // Transpuesta: corrientes como columnas, propiedades como filas.
            let mut cols_t = vec![columnas[0].clone()];
            for (i, f) in filas.iter().enumerate() {
                cols_t.push(f.first().cloned().unwrap_or_else(|| format!("{}", i + 1)));
            }
            let mut filas_t = Vec::with_capacity(columnas.len().saturating_sub(1));
            for (j, col) in columnas.iter().enumerate().skip(1) {
                let mut fila = Vec::with_capacity(filas.len() + 1);
                fila.push(col.clone());
                for f in &filas {
                    fila.push(f.get(j).cloned().unwrap_or_default());
                }
                filas_t.push(fila);
            }
            (cols_t, filas_t)
        }
        otro => {
            return Err(error_proceso(format!(
                "streamTable.layout: {otro:?} (valen rows o columns)"
            )));
        }
    };
    Ok(Some(Tabla {
        columnas,
        filas,
        titulo: m
            .get("title")
            .map(valor_str)
            .unwrap_or_else(|| "Balance de corrientes".into()),
    }))
}

pub(super) const FILA_TABLA: f64 = 15.0;

pub(super) fn medir_tabla(t: &Tabla, tip: &dibu_core::Tipografia) -> (Vec<f64>, f64, f64) {
    let anchos: Vec<f64> = (0..t.columnas.len())
        .map(|k| {
            let cab = tip.ancho_texto(&t.columnas[k], 8.5);
            let celdas = t
                .filas
                .iter()
                .filter_map(|f| f.get(k))
                .map(|s| tip.ancho_texto(&dibu_core::sin_marcas(s), 8.5))
                .fold(0.0, f64::max);
            cab.max(celdas).max(tip.ancho_texto("000", 8.5)) + 12.0
        })
        .collect();
    let ancho = anchos.iter().sum();
    let alto = 18.0 + FILA_TABLA * (t.filas.len() as f64 + 1.0);
    (anchos, ancho, alto)
}

pub(super) fn dibujar_tabla(c: &mut Lienzo, t: &Tabla, x0: f64, y0: f64) {
    let (anchos, ancho, _) = medir_tabla(t, &c.typography);
    c.t(
        x0,
        y0 + 10.0,
        &t.titulo,
        10.0,
        700,
        "textMain",
        "start",
        SANS,
    );
    let y = y0 + 16.0;
    c.r(x0, y, ancho, FILA_TABLA, "fillHeader", 1.0, 0.0);
    let mut xc = x0;
    for (k, col) in t.columnas.iter().enumerate() {
        c.t(
            xc + anchos[k] / 2.0,
            y + 10.5,
            col,
            8.5,
            700,
            "textMain",
            "middle",
            SANS,
        );
        xc += anchos[k];
    }
    for (i, f) in t.filas.iter().enumerate() {
        let yf = y + FILA_TABLA * (i as f64 + 1.0);
        if i % 2 == 1 {
            c.add(format!(r#"<rect x="{x0:.1}" y="{yf:.1}" width="{ancho:.1}" height="{FILA_TABLA}" fill="{}"/>"#, c.pal.fill_header));
        }
        let mut xc = x0;
        for (k, v) in f.iter().enumerate() {
            let fuente = if k == 0 { MONO } else { SANS };
            c.t(
                xc + anchos[k] / 2.0,
                yf + 10.5,
                v,
                8.5,
                if k == 0 { 700 } else { 400 },
                "textMain",
                "middle",
                fuente,
            );
            xc += anchos[k];
        }
    }
    let total = FILA_TABLA * (t.filas.len() as f64 + 1.0);
    c.add(format!(r#"<rect x="{x0:.1}" y="{y:.1}" width="{ancho:.1}" height="{total:.1}" fill="none" stroke="{}" stroke-width="1.2"/>"#, c.pal.stroke_main));
    let mut xc = x0;
    for a in &anchos[..anchos.len() - 1] {
        xc += a;
        c.linea(xc, y, xc, y + total, "strokeSub", 0.6, None, "");
    }
}
