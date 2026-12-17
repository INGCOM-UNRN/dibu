//! Primitivas SVG (`Lienzo`), escape XML, medición de texto y utilidades auxiliares.

use crate::blancos::{
    es_marca, ocultar_numeros_en_blanco, BLANCO_ESCALAR, BLANCO_FIN, BLANCO_TEXTO,
};
use crate::{Bloque, Paleta, Punto, Theme, Tipografia, MONO, SANS};
use serde_json::Value;
use sha1::{Digest, Sha1};
use std::fmt::Write as _;

/// Contexto explícito de un render en curso, encapsulado dentro de [`Lienzo`] sin estado global
/// ni almacenamiento local de hilo.
#[derive(Debug, Clone)]
pub struct ContextoRender {
    pub area_pagina: Option<Punto>,
    pub numeros_en_blanco: Vec<f64>,
    pub escala_tipografia: f64,
    pub factor_ancho: f64,
}

impl Default for ContextoRender {
    fn default() -> Self {
        Self {
            area_pagina: None,
            numeros_en_blanco: Vec::new(),
            escala_tipografia: 1.0,
            factor_ancho: 0.62,
        }
    }
}

impl ContextoRender {
    pub fn para_tema(
        tema: &Theme,
        area_pagina: Option<Punto>,
        numeros_en_blanco: Vec<f64>,
    ) -> Self {
        Self {
            area_pagina,
            numeros_en_blanco,
            escala_tipografia: tema.typography.scale,
            factor_ancho: tema.typography.char_width_factor,
        }
    }

    pub fn numero_en_blanco(&self, x: f64) -> bool {
        x.is_finite()
            && self
                .numeros_en_blanco
                .iter()
                .any(|y| (x - y).abs() <= 1e-9 * x.abs().max(1.0))
    }
}

pub fn escribir_esc(out: &mut String, texto: &str) {
    let mut en_blanco = false;
    for ch in texto.chars() {
        if en_blanco {
            en_blanco = ch != BLANCO_FIN;
            continue;
        }
        match ch {
            BLANCO_TEXTO | BLANCO_ESCALAR => {
                out.push_str("____");
                en_blanco = true;
            }
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#x27;"),
            '\x00'..='\x08' | '\x0b' | '\x0c' | '\x0e'..='\x1f' => {}
            BLANCO_FIN => {}
            _ if (ch as u32 & 0xFFFE) == 0xFFFE => {}
            _ => out.push(ch),
        }
    }
}

pub fn esc(texto: &str) -> String {
    let mut out = String::with_capacity(texto.len());
    escribir_esc(&mut out, texto);
    out
}

fn escribir_num_clean(out: &mut String, v: f64) {
    if (v - v.round()).abs() < 1e-12 && v.abs() < 1e15 {
        let _ = write!(out, "{}", v.round() as i64);
    } else {
        let _ = write!(out, "{v}");
    }
}

/// Ancho estimado de un texto con la tipografía base (`scale = 1.0`, `char_width_factor = 0.62`).
/// Cuando se dispone de un [`Lienzo`], preferir `c.ancho_texto(texto, size)` para respetar el theme.
pub fn ancho_texto(texto: &str, size: f64) -> f64 {
    texto.chars().filter(|c| !es_marca(*c)).count() as f64 * size * 0.62
}

/// Avance de `n` caracteres en la fuente monoespaciada (DejaVu Sans Mono ≈ 0,602 em), para
/// posicionar caracteres sueltos (sangrías, subrayados) dentro de un texto ya dibujado.
pub fn avance_mono(n: f64, size: f64) -> f64 {
    n * size * 0.602
}

pub fn sha1_hex(datos: &[u8]) -> String {
    let mut hasher = Sha1::new();
    hasher.update(datos);
    let digest = hasher.finalize();
    let mut s = String::with_capacity(40);
    for b in digest {
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

/// Nombre del SVG versionado para un bloque Markdown: `estructura-<sha1(cuerpo.strip())[:12]>.svg`.
pub fn nombre_svg(cuerpo: &str) -> String {
    let hash = sha1_hex(cuerpo.trim().as_bytes());
    format!("estructura-{}.svg", &hash[..12])
}

pub fn valor_str(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Bool(b) => if *b { "true" } else { "false" }.to_string(),
        Value::Number(n) => n.to_string(),
        _ => v.to_string(),
    }
}

pub fn fmt_num_clean(x: f64) -> String {
    if (x - x.round()).abs() < 1e-12 && x.abs() < 1e15 {
        format!("{}", x.round() as i64)
    } else {
        format!("{x}")
    }
}

pub fn bool_opt(b: &Bloque, clave: &str, defecto: bool) -> bool {
    b.get(clave).and_then(Value::as_bool).unwrap_or(defecto)
}

pub fn str_opt<'a>(b: &'a Bloque, clave: &str) -> Option<&'a str> {
    b.get(clave)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
}

pub struct Lienzo {
    pub pal: Paleta,
    pub typography: Tipografia,
    pub ctx: ContextoRender,
    pub sufijo: String,
    pub partes: Vec<String>,
    pub ancho_min: f64,
}

impl Lienzo {
    pub fn new(pal: Paleta, sufijo: String) -> Self {
        Self {
            pal,
            typography: Tipografia::default(),
            ctx: ContextoRender::default(),
            sufijo,
            partes: Vec::with_capacity(64),
            ancho_min: 0.0,
        }
    }

    pub fn con_tema(tema: &Theme, sufijo: String) -> Self {
        Self::con_contexto(
            tema,
            sufijo,
            ContextoRender::para_tema(tema, None, Vec::new()),
        )
    }

    pub fn con_contexto(tema: &Theme, sufijo: String, ctx: ContextoRender) -> Self {
        Self {
            pal: tema.colors.clone(),
            typography: tema.typography.clone(),
            ctx,
            sufijo,
            partes: Vec::with_capacity(64),
            ancho_min: 0.0,
        }
    }

    pub fn sub_lienzo(&self) -> Self {
        Self {
            pal: self.pal.clone(),
            typography: self.typography.clone(),
            ctx: self.ctx.clone(),
            sufijo: self.sufijo.clone(),
            partes: Vec::with_capacity(32),
            ancho_min: 0.0,
        }
    }

    /// Área de dibujo de la hoja si el render en curso está en modo `page`.
    pub fn area_pagina(&self) -> Option<Punto> {
        self.ctx.area_pagina
    }

    /// Ancho estimado de un texto respetando la tipografía del contexto activo.
    pub fn ancho_texto(&self, texto: &str, size: f64) -> f64 {
        texto.chars().filter(|c| !es_marca(*c)).count() as f64
            * size
            * self.ctx.escala_tipografia
            * self.ctx.factor_ancho
    }

    /// Avance de `n` caracteres en monoespaciada respetando la tipografía del contexto activo.
    pub fn avance_mono(&self, n: f64, size: f64) -> f64 {
        n * size * self.ctx.escala_tipografia * 0.602 * (self.ctx.factor_ancho / 0.62)
    }

    pub fn numero_en_blanco(&self, x: f64) -> bool {
        self.ctx.numero_en_blanco(x)
    }

    pub fn font_sans(&self) -> &str {
        &self.typography.sans
    }

    pub fn font_mono(&self) -> &str {
        &self.typography.mono
    }

    pub fn resolver_fuente<'a>(&'a self, fuente: &'a str) -> &'a str {
        if fuente == MONO {
            &self.typography.mono
        } else if fuente == SANS {
            &self.typography.sans
        } else {
            fuente
        }
    }

    pub fn font_size(&self, size: f64) -> f64 {
        size * self.typography.scale
    }

    pub fn add(&mut self, pieza: impl Into<String>) {
        self.partes.push(pieza.into());
    }

    #[allow(clippy::too_many_arguments)]
    pub fn t(
        &mut self,
        x: f64,
        y: f64,
        texto: &str,
        size: f64,
        peso: u16,
        color: &str,
        ancla: &str,
        fuente: &str,
    ) {
        self.t_interno(x, y, texto, size, peso, color, ancla, fuente, None);
    }

    /// Igual que [`Self::t`], pero con un borde del color de fondo (`paint-order="stroke fill"`)
    /// para que el texto siga siendo legible al superponerse con círculos, contornos o líneas.
    #[allow(clippy::too_many_arguments)]
    pub fn t_halo(
        &mut self,
        x: f64,
        y: f64,
        texto: &str,
        size: f64,
        peso: u16,
        color: &str,
        ancla: &str,
        fuente: &str,
        grosor_halo: f64,
    ) {
        self.t_interno(
            x,
            y,
            texto,
            size,
            peso,
            color,
            ancla,
            fuente,
            Some(grosor_halo),
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn t_interno(
        &mut self,
        x: f64,
        y: f64,
        texto: &str,
        size: f64,
        peso: u16,
        color: &str,
        ancla: &str,
        fuente: &str,
        grosor_halo: Option<f64>,
    ) {
        let sz = self.font_size(size);
        let texto_enmascarado;
        let texto = if !texto.chars().any(es_marca) && !self.ctx.numeros_en_blanco.is_empty() {
            if let Some(m) = ocultar_numeros_en_blanco(&self.ctx.numeros_en_blanco, texto) {
                texto_enmascarado = m;
                texto_enmascarado.as_str()
            } else {
                texto
            }
        } else {
            texto
        };
        if !texto.chars().any(es_marca) {
            let fam = self.resolver_fuente(fuente);
            let fill = self.pal.color(color);
            let mut s = String::with_capacity(140 + fam.len() + texto.len());
            let _ = write!(
                &mut s,
                r#"<text x="{x:.1}" y="{y:.1}" text-anchor="{ancla}" font-family="{fam}" font-size=""#
            );
            escribir_num_clean(&mut s, sz);
            let _ = write!(&mut s, r#"" font-weight="{peso}" fill="{fill}""#);
            if let Some(w) = grosor_halo.filter(|&w| w > 0.0) {
                let _ = write!(
                    &mut s,
                    r#" paint-order="stroke fill" stroke="{}" stroke-width=""#,
                    self.pal.background
                );
                escribir_num_clean(&mut s, w);
                s.push_str(r#"" stroke-linejoin="round""#);
            }
            s.push('>');
            escribir_esc(&mut s, texto);
            s.push_str("</text>");
            self.partes.push(s);
            return;
        }
        let fam = self.resolver_fuente(fuente).to_string();
        let fill = self.pal.color(color).to_string();
        let halo = match grosor_halo {
            Some(w) if w > 0.0 => format!(
                r#" paint-order="stroke fill" stroke="{}" stroke-width="{}" stroke-linejoin="round""#,
                self.pal.background,
                fmt_num_clean(w)
            ),
            _ => String::new(),
        };
        // Con valores en blanco: el texto en tramos; cada valor en blanco es un renglón para
        // completar del ancho que tendría (al menos dos caracteres), y el resto se escribe igual.
        let mut tramos: Vec<(String, bool)> = Vec::new();
        let mut actual = String::new();
        let mut en_blanco = false;
        for ch in texto.chars() {
            match ch {
                BLANCO_TEXTO | BLANCO_ESCALAR => {
                    if !actual.is_empty() {
                        tramos.push((std::mem::take(&mut actual), en_blanco));
                    }
                    en_blanco = true;
                }
                BLANCO_FIN => {
                    tramos.push((std::mem::take(&mut actual), true));
                    en_blanco = false;
                }
                _ => actual.push(ch),
            }
        }
        if !actual.is_empty() {
            tramos.push((actual, en_blanco));
        }
        let minimo = self.ancho_texto("000", size);
        let anchos: Vec<f64> = tramos
            .iter()
            .map(|(t, b)| {
                if *b {
                    self.ancho_texto(t, size).max(minimo)
                } else {
                    self.ancho_texto(t, size)
                }
            })
            .collect();
        let total: f64 = anchos.iter().sum();
        let mut xi = match ancla {
            "middle" => x - total / 2.0,
            "end" => x - total,
            _ => x,
        };
        for ((t, blanco), w) in tramos.iter().zip(anchos) {
            if *blanco {
                self.vacio(xi + 1.0, xi + w - 1.0, y + 1.0);
            } else {
                self.add(format!(
                    r#"<text x="{xi:.1}" y="{y:.1}" text-anchor="start" font-family="{fam}" font-size="{}" font-weight="{peso}" fill="{fill}"{halo} xml:space="preserve">{}</text>"#,
                    fmt_num_clean(sz),
                    esc(t)
                ));
            }
            xi += w;
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn r(&mut self, x: f64, y: f64, w: f64, h: f64, relleno: &str, trazo: f64, rx: f64) {
        let mut s = String::with_capacity(128);
        let _ = write!(
            &mut s,
            r#"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx=""#
        );
        escribir_num_clean(&mut s, rx);
        let _ = write!(
            &mut s,
            r#"" fill="{}" stroke="{}" stroke-width=""#,
            self.pal.color(relleno),
            self.pal.stroke_main
        );
        escribir_num_clean(&mut s, trazo);
        s.push_str(r#""/>"#);
        self.partes.push(s);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn linea(
        &mut self,
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        color: &str,
        ancho: f64,
        flecha: Option<&str>,
        guiones: &str,
    ) {
        let mut s = String::with_capacity(128);
        let _ = write!(
            &mut s,
            r#"<line x1="{x1:.1}" y1="{y1:.1}" x2="{x2:.1}" y2="{y2:.1}" stroke="{}" stroke-width=""#,
            self.pal.color(color)
        );
        escribir_num_clean(&mut s, ancho);
        s.push('"');
        if !guiones.is_empty() {
            let _ = write!(&mut s, r#" stroke-dasharray="{guiones}""#);
        }
        if let Some(f) = flecha.filter(|f| !f.is_empty()) {
            let _ = write!(&mut s, r#" marker-end="url(#flecha-{f}-{})""#, self.sufijo);
        }
        s.push_str("/>");
        self.partes.push(s);
    }

    pub fn vacio(&mut self, x1: f64, x2: f64, y: f64) {
        self.linea(x1, y, x2, y, "strokeMuted", 1.0, None, "3 2");
    }

    pub fn ruta(&mut self, puntos: &[Punto]) {
        if puntos.is_empty() {
            return;
        }
        let mut s = String::with_capacity(96 + puntos.len() * 14);
        s.push_str(r#"<path d="M "#);
        for (i, (x, y)) in puntos.iter().enumerate() {
            if i > 0 {
                s.push_str(" L ");
            }
            let _ = write!(&mut s, "{x:.1} {y:.1}");
        }
        let _ = write!(
            &mut s,
            r#"" fill="none" stroke="{}" stroke-width="1.6" marker-end="url(#flecha-main-{})"/>"#,
            self.pal.accent_primary, self.sufijo
        );
        self.partes.push(s);
    }

    pub fn punto(&mut self, x: f64, y: f64, color: &str, radio: f64) {
        let mut s = String::with_capacity(72);
        let _ = write!(&mut s, r#"<circle cx="{x:.1}" cy="{y:.1}" r=""#);
        escribir_num_clean(&mut s, radio);
        let _ = write!(&mut s, r#"" fill="{}"/>"#, self.pal.color(color));
        self.partes.push(s);
    }

    pub fn null(&mut self, x: f64, y: f64) {
        self.linea(x, y - 10.0, x, y + 10.0, "strokeMain", 2.0, None, "");
        self.linea(
            x + 5.0,
            y - 6.0,
            x + 5.0,
            y + 6.0,
            "strokeMain",
            1.5,
            None,
            "",
        );
        self.t(
            x + 12.0,
            y + 4.0,
            "NULL",
            10.0,
            700,
            "textMuted",
            "start",
            MONO,
        );
    }
}

/// Título y subtítulo estándar; devuelve `y` donde empieza el contenido.
pub fn encabezado(c: &mut Lienzo, bloque: &Bloque, extra: &str) -> f64 {
    let titulo = str_opt(bloque, "title");
    let subtitulo = str_opt(bloque, "subtitle");
    if titulo.is_none() && subtitulo.is_none() && extra.is_empty() {
        return 0.0;
    }
    if let Some(t) = titulo {
        c.t(0.0, 16.0, t, 14.0, 700, "textMain", "start", SANS);
        c.ancho_min = c
            .ancho_min
            .max(t.chars().count() as f64 * 8.6 * c.ctx.escala_tipografia);
    }
    let mut partes = Vec::new();
    if let Some(s) = subtitulo {
        partes.push(s);
    }
    if !extra.is_empty() {
        partes.push(extra);
    }
    if !partes.is_empty() {
        let texto = partes.join(" | ");
        let y = if titulo.is_some() { 32.0 } else { 14.0 };
        c.t(0.0, y, &texto, 10.5, 400, "textMuted", "start", MONO);
        c.ancho_min = c
            .ancho_min
            .max(texto.chars().count() as f64 * 6.4 * c.ctx.escala_tipografia);
    }
    if titulo.is_some() {
        40.0
    } else {
        22.0
    }
}
