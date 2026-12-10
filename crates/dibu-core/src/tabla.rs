//! Tablas con celdas resaltadas o en blanco y utilidades de trazado compartidas.

use crate::{fmt_num_clean, Lienzo, Punto, Tipografia, MONO};

#[derive(Debug, Clone, Default)]
pub struct Celda {
    pub texto: String,
    pub resaltar: bool,
    pub blanco: bool,
    pub tenue: bool,
    pub negrita: bool,
}

pub fn celda(t: impl Into<String>) -> Celda {
    Celda {
        texto: t.into(),
        ..Default::default()
    }
}

impl Celda {
    pub fn resaltada(mut self, si: bool) -> Self {
        self.resaltar = si;
        self
    }
    pub fn en_blanco(mut self, si: bool) -> Self {
        self.blanco = si;
        self
    }
    pub fn atenuada(mut self, si: bool) -> Self {
        self.tenue = si;
        self
    }
    pub fn fuerte(mut self, si: bool) -> Self {
        self.negrita = si;
        self
    }
}

pub struct OpcTabla<'a> {
    pub fila_h: f64,
    pub min_w: f64,
    pub size: f64,
    pub izquierda: &'a [usize],
    /// Columnas tras las que se dibuja un separador grueso.
    pub separadores: &'a [usize],
}

impl Default for OpcTabla<'_> {
    fn default() -> Self {
        Self {
            fila_h: 24.0,
            min_w: 34.0,
            size: 10.5,
            izquierda: &[],
            separadores: &[],
        }
    }
}

/// Calcula anchos de columnas para tablas de texto plano (con anchos fijos opcionales por columna).
#[allow(clippy::too_many_arguments)]
pub fn anchos_columnas_texto(
    encabezados: &[&str],
    filas: &[Vec<String>],
    size: f64,
    min_w: f64,
    pad_enc: f64,
    pad_celda: f64,
    fijos: Option<&[f64]>,
    tip: &Tipografia,
) -> Vec<f64> {
    let mut anchos = Vec::with_capacity(encabezados.len());
    for (j, enc) in encabezados.iter().enumerate() {
        if let Some(a) = fijos.and_then(|s| s.get(j).copied()) {
            anchos.push(a);
        } else {
            let mut w = min_w.max(tip.ancho_texto(enc, size) + pad_enc);
            for f in filas {
                if let Some(celda) = f.get(j) {
                    w = w.max(tip.ancho_texto(celda, size) + pad_celda);
                }
            }
            anchos.push(w);
        }
    }
    anchos
}

pub fn anchos_tabla(
    enc: &[String],
    filas: &[Vec<Celda>],
    o: &OpcTabla<'_>,
    tip: &Tipografia,
) -> Vec<f64> {
    let mut anchos: Vec<f64> = enc
        .iter()
        .map(|e| o.min_w.max(tip.ancho_texto(e, o.size) + 16.0))
        .collect();
    for f in filas {
        for (j, cel) in f.iter().enumerate() {
            if j < anchos.len() {
                anchos[j] = anchos[j].max(tip.ancho_texto(&cel.texto, o.size) + 16.0);
            }
        }
    }
    anchos
}

/// Dibuja una tabla y devuelve (ancho, alto).
pub fn tabla(
    c: &mut Lienzo,
    x: f64,
    y: f64,
    enc: &[String],
    filas: &[Vec<Celda>],
    o: &OpcTabla<'_>,
) -> Punto {
    let anchos = anchos_tabla(enc, filas, o, &c.typography);
    tabla_con_anchos(c, x, y, enc, filas, &anchos, o)
}

pub fn tabla_con_anchos(
    c: &mut Lienzo,
    x: f64,
    y: f64,
    enc: &[String],
    filas: &[Vec<Celda>],
    anchos: &[f64],
    o: &OpcTabla<'_>,
) -> Punto {
    let cab_h = if enc.is_empty() { 0.0 } else { o.fila_h + 2.0 };
    let mut cx = x;
    for (j, e) in enc.iter().enumerate() {
        c.r(cx, y, anchos[j], cab_h, "fillHeader", 1.3, 0.0);
        c.t(
            cx + anchos[j] / 2.0,
            y + cab_h / 2.0 + 4.0,
            e,
            o.size,
            700,
            "textMain",
            "middle",
            MONO,
        );
        cx += anchos[j];
    }
    for (i, fila) in filas.iter().enumerate() {
        let fy = y + cab_h + i as f64 * o.fila_h;
        let mut cx = x;
        for (j, &w) in anchos.iter().enumerate() {
            let cel = fila.get(j).cloned().unwrap_or_default();
            let relleno = if cel.resaltar {
                "fillHighlight"
            } else {
                "fillCell"
            };
            c.r(cx, fy, w, o.fila_h, relleno, 1.0, 0.0);
            if cel.blanco {
                c.vacio(cx + 6.0, cx + w - 6.0, fy + o.fila_h - 6.0);
            } else if !cel.texto.is_empty() {
                let color = if cel.tenue { "textMuted" } else { "textMain" };
                let peso = if cel.negrita { 700 } else { 500 };
                if o.izquierda.contains(&j) {
                    c.t(
                        cx + 8.0,
                        fy + o.fila_h / 2.0 + 4.0,
                        &cel.texto,
                        o.size,
                        peso,
                        color,
                        "start",
                        MONO,
                    );
                } else {
                    c.t(
                        cx + w / 2.0,
                        fy + o.fila_h / 2.0 + 4.0,
                        &cel.texto,
                        o.size,
                        peso,
                        color,
                        "middle",
                        MONO,
                    );
                }
            }
            cx += w;
        }
    }
    let ancho: f64 = anchos.iter().sum();
    let alto = cab_h + filas.len() as f64 * o.fila_h;
    let mut sx = x;
    for (j, w) in anchos.iter().enumerate() {
        sx += w;
        if o.separadores.contains(&j) {
            c.linea(sx, y, sx, y + alto, "strokeMain", 2.4, None, "");
        }
    }
    (ancho, alto)
}

/// Llave horizontal bajo un rango con un rótulo centrado.
pub fn llave(c: &mut Lienzo, x1: f64, x2: f64, y: f64, rotulo: &str) {
    let m = (x1 + x2) / 2.0;
    c.add(format!(
        r#"<path d="M {x1:.1} {y:.1} q 0 6 6 6 L {:.1} {:.1} q 6 0 6 6 q 0 -6 6 -6 L {:.1} {:.1} q 6 0 6 -6" fill="none" stroke="{}" stroke-width="1.2"/>"#,
        m - 6.0,
        y + 6.0,
        x2 - 6.0,
        y + 6.0,
        c.pal.color("strokeSub")
    ));
    c.t(m, y + 26.0, rotulo, 10.5, 600, "textSub", "middle", MONO);
}

/// Texto con nota pequeña a la derecha (p. ej. "Promedio: 4,5 ms").
pub fn nota(c: &mut Lienzo, x: f64, y: f64, texto: &str) -> f64 {
    c.t(x, y, texto, 10.5, 500, "textSub", "start", MONO);
    c.ancho_texto(texto, 10.5)
}

/// Polígono o camino arbitrario con colores de la paleta.
pub fn camino(c: &mut Lienzo, d: &str, relleno: &str, trazo: &str, ancho: f64) {
    let fill = if relleno == "none" {
        "none".to_string()
    } else {
        c.pal.color(relleno).to_string()
    };
    c.add(format!(
        r#"<path d="{d}" fill="{fill}" stroke="{}" stroke-width="{}" stroke-linejoin="round"/>"#,
        c.pal.color(trazo),
        fmt_num_clean(ancho)
    ));
}

pub fn circulo(c: &mut Lienzo, x: f64, y: f64, r: f64, relleno: &str, trazo: &str, ancho: f64) {
    let fill = if relleno == "none" {
        "none".to_string()
    } else {
        c.pal.color(relleno).to_string()
    };
    c.add(format!(
        r#"<circle cx="{x:.1}" cy="{y:.1}" r="{r:.1}" fill="{fill}" stroke="{}" stroke-width="{}"/>"#,
        c.pal.color(trazo),
        fmt_num_clean(ancho)
    ));
}
