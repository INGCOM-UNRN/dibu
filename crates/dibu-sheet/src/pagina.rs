//! El modo de página completa: `page: A3` (o `{size, orientation, ...}`) en cualquier bloque.
//!
//! La hoja sigue las normas de dibujo técnico (ISO 5457 e ISO 7200): márgenes con uno más ancho
//! a la izquierda para encuadernar, marco, zonas de referencia (letras y números), marcas de
//! centrado y cajetín abajo a la derecha. El diagrama va en el área de dibujo, sobre el cajetín.

use dibu_core::{
    fmt_num_clean, str_opt, valor_str, Bloque, ErrorDiagrama, Lienzo, Pagina, Punto, MONO, SANS,
};
use serde_json::Value;

/// Píxeles del SVG por milímetro (96 dpi).
pub const PX_MM: f64 = 96.0 / 25.4;

/// Los formatos de la serie A, en mm (vertical: ancho × alto).
pub const FORMATOS: &[(&str, f64, f64)] = &[
    ("A0", 841.0, 1189.0),
    ("A1", 594.0, 841.0),
    ("A2", 420.0, 594.0),
    ("A3", 297.0, 420.0),
    ("A4", 210.0, 297.0),
    ("A5", 148.0, 210.0),
    ("A6", 105.0, 148.0),
];

const CLAVES: &[&str] = &[
    "size",
    "orientation",
    "margin",
    "frame",
    "zones",
    "titleBlock",
    "revisions",
    "notes",
    "scale",
    "maxScale",
];
const CLAVES_CAJETIN: &[&str] = &[
    "company",
    "project",
    "drawing",
    "revision",
    "date",
    "drawnBy",
    "checkedBy",
    "approvedBy",
    "scale",
    "sheet",
    "profile",
    "lang",
    "customFields",
];

/// Perfil normativo del cajetín (`page.titleBlock.profile`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PerfilCajetin {
    /// ISO 7200 estándar (180 × 32 mm).
    #[default]
    Iso,
    /// IRAM 4508 (175 × 36 mm).
    Iram,
    /// IEEE / ANSI (178 × 34 mm).
    Ieee,
    /// Compacto para láminas A4 docentes (140 × 24 mm).
    Compact,
    /// Auditoría / radioprotección / seguridad funcional (180 × 40 mm, admite `customFields`).
    Audit,
}

/// Idioma de los rótulos del cajetín (`page.titleBlock.lang`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IdiomaCajetin {
    #[default]
    Es,
    En,
}

/// La hoja que pide un bloque, ya validada.
#[derive(Debug, Clone)]
pub struct Hoja {
    pub formato: &'static str,
    pub vertical: bool,
    pub ancho_mm: f64,
    pub alto_mm: f64,
    /// Márgenes (arriba, derecha, abajo, izquierda) en mm.
    pub margenes: (f64, f64, f64, f64),
    pub marco: bool,
    pub zonas: bool,
    pub cajetin: Option<serde_json::Map<String, Value>>,
    pub perfil: PerfilCajetin,
    pub idioma: IdiomaCajetin,
    pub campos_extra: Vec<(String, String)>,
    pub revisiones: Vec<[String; 4]>,
    pub notas: Vec<String>,
    pub escala: Option<f64>,
    pub escala_max: f64,
}

fn error(msg: impl Into<String>) -> ErrorDiagrama {
    ErrorDiagrama::new(format!("page: {}", msg.into()))
}

fn numero(v: &Value, donde: &str) -> Result<f64, ErrorDiagrama> {
    let p = dibu_core::plano_numerico(v);
    let x = match p.as_ref() {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse::<f64>().ok(),
        _ => None,
    };
    x.filter(|x| x.is_finite()).ok_or_else(|| {
        error(format!(
            "'{donde}' tiene que ser un número: {}",
            valor_str(v)
        ))
    })
}

fn textos(v: Option<&Value>, donde: &str) -> Result<Vec<String>, ErrorDiagrama> {
    match v {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(l)) => Ok(l.iter().map(valor_str).collect()),
        Some(Value::String(s)) => Ok(vec![s.clone()]),
        Some(otro) => Err(error(format!(
            "'{donde}' tiene que ser un texto o una lista de textos: {}",
            valor_str(otro)
        ))),
    }
}

fn formato(nombre: &str) -> Result<(&'static str, f64, f64), ErrorDiagrama> {
    let n = nombre.trim().to_ascii_uppercase();
    FORMATOS
        .iter()
        .find(|(f, _, _)| *f == n)
        .copied()
        .ok_or_else(|| {
            error(format!(
                "formato {nombre:?} desconocido (valen {})",
                FORMATOS.iter().map(|f| f.0).collect::<Vec<_>>().join(", ")
            ))
        })
}

/// Lee `page` del bloque.
pub fn leer(b: &Bloque) -> Result<Hoja, ErrorDiagrama> {
    let vacio = serde_json::Map::new();
    let (spec, nombre) = match b.get("page") {
        Some(Value::Bool(true)) => (&vacio, "A4".to_string()),
        Some(Value::String(s)) => (&vacio, dibu_core::sin_marcas(s)),
        Some(Value::Object(m)) => (
            m,
            m.get("size")
                .map(|v| dibu_core::sin_marcas(&valor_str(v)))
                .unwrap_or_else(|| "A4".into()),
        ),
        Some(otro) => {
            return Err(error(format!(
                "tiene que ser un formato (A0 a A6), true o un diccionario: {}",
                valor_str(otro)
            )))
        }
        None => return Err(error("falta")),
    };
    for k in spec.keys() {
        if !CLAVES.contains(&k.as_str()) {
            return Err(error(format!(
                "campo desconocido {k:?} (valen {})",
                CLAVES.join(", ")
            )));
        }
    }
    let (fmt, w, h) = formato(&nombre)?;
    let vertical = match spec
        .get("orientation")
        .map(|v| dibu_core::sin_marcas(&valor_str(v)))
    {
        None => false,
        Some(o) if o == "landscape" => false,
        Some(o) if o == "portrait" => true,
        Some(o) => {
            return Err(error(format!(
                "orientation tiene que ser landscape o portrait: {o:?}"
            )))
        }
    };
    let (ancho_mm, alto_mm) = if vertical { (w, h) } else { (h, w) };
    let chico = matches!(fmt, "A5" | "A6");
    let margenes = match spec.get("margin") {
        None => {
            if chico {
                (7.0, 7.0, 7.0, 12.0)
            } else {
                (10.0, 10.0, 10.0, 20.0)
            }
        }
        Some(v) => {
            let m = numero(v, "margin")?;
            if !(0.0..=50.0).contains(&m) {
                return Err(error(format!(
                    "margin tiene que estar entre 0 y 50 mm: {m}"
                )));
            }
            (m, m, m, m)
        }
    };
    let mut perfil = PerfilCajetin::Iso;
    let mut idioma = IdiomaCajetin::Es;
    let mut campos_extra: Vec<(String, String)> = Vec::new();
    let cajetin = match spec.get("titleBlock") {
        None | Some(Value::Bool(true)) => Some(serde_json::Map::new()),
        Some(Value::Bool(false)) | Some(Value::Null) => None,
        Some(Value::Object(m)) => {
            for k in m.keys() {
                if !CLAVES_CAJETIN.contains(&k.as_str()) {
                    return Err(error(format!(
                        "titleBlock: campo desconocido {k:?} (valen {})",
                        CLAVES_CAJETIN.join(", ")
                    )));
                }
            }
            if let Some(p) = m.get("profile").filter(|v| !v.is_null()) {
                let txt = valor_str(p).to_ascii_lowercase();
                perfil = match txt.as_str() {
                    "iso" => PerfilCajetin::Iso,
                    "iram" => PerfilCajetin::Iram,
                    "ieee" | "ansi" => PerfilCajetin::Ieee,
                    "compact" => PerfilCajetin::Compact,
                    "audit" => PerfilCajetin::Audit,
                    _ => {
                        return Err(error(format!(
                            "titleBlock.profile: {txt:?} (valen iso, iram, ieee, ansi, compact, audit)"
                        )));
                    }
                };
            }
            if let Some(l) = m.get("lang").filter(|v| !v.is_null()) {
                let txt = valor_str(l).to_ascii_lowercase();
                idioma = match txt.as_str() {
                    "es" => IdiomaCajetin::Es,
                    "en" => IdiomaCajetin::En,
                    _ => {
                        return Err(error(format!("titleBlock.lang: {txt:?} (valen es, en)")));
                    }
                };
            }
            if let Some(cf) = m.get("customFields").filter(|v| !v.is_null()) {
                let Some(lista) = cf.as_array() else {
                    return Err(error(
                        "titleBlock.customFields tiene que ser una lista de {label, value}",
                    ));
                };
                for (i, item) in lista.iter().enumerate() {
                    let Some(obj) = item.as_object() else {
                        return Err(error(format!(
                            "titleBlock.customFields[{i}] tiene que ser un objeto {{label, value}}"
                        )));
                    };
                    let lbl = obj.get("label").map(valor_str).unwrap_or_default();
                    let val = obj.get("value").map(valor_str).unwrap_or_default();
                    if !lbl.is_empty() || !val.is_empty() {
                        campos_extra.push((lbl, val));
                    }
                }
            }
            Some(m.clone())
        }
        Some(otro) => {
            return Err(error(format!(
                "titleBlock tiene que ser true, false o un diccionario: {}",
                valor_str(otro)
            )))
        }
    };
    let mut revisiones = Vec::new();
    if let Some(v) = spec.get("revisions").filter(|v| !v.is_null()) {
        let Some(lista) = v.as_array() else {
            return Err(error(
                "revisions tiene que ser una lista de {rev, date, description, by}",
            ));
        };
        for (i, r) in lista.iter().enumerate() {
            let Some(m) = r.as_object() else {
                return Err(error(format!(
                    "revisions[{i}] tiene que ser un diccionario {{rev, date, description, by}}"
                )));
            };
            let campo = |k: &str| m.get(k).map(valor_str).unwrap_or_default();
            revisiones.push([
                campo("rev"),
                campo("date"),
                campo("description"),
                campo("by"),
            ]);
        }
    }
    let escala = match spec.get("scale") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) if s == "fit" => None,
        Some(v) => {
            let e = numero(v, "scale")?;
            if !(0.05..=20.0).contains(&e) {
                return Err(error(format!("scale tiene que estar entre 0.05 y 20: {e}")));
            }
            Some(e)
        }
    };
    let escala_max = match spec.get("maxScale") {
        None => 2.0,
        Some(v) => numero(v, "maxScale")?.clamp(0.05, 20.0),
    };
    Ok(Hoja {
        formato: fmt,
        vertical,
        ancho_mm,
        alto_mm,
        margenes,
        marco: spec
            .get("frame")
            .map(|v| v.as_bool() != Some(false))
            .unwrap_or(true),
        zonas: spec
            .get("zones")
            .map(|v| v.as_bool() != Some(false))
            .unwrap_or(!chico),
        cajetin,
        perfil,
        idioma,
        campos_extra,
        revisiones,
        notas: textos(spec.get("notes"), "notes")?,
        escala,
        escala_max,
    })
}

/// Ancho de la franja de las zonas de referencia, en mm.
const FRANJA: f64 = 5.0;
/// Separación entre el marco y el área de dibujo, en mm.
const AIRE: f64 = 4.0;

impl Hoja {
    /// El marco interior (donde termina la franja de las zonas), en mm: x, y, ancho, alto.
    fn interior(&self) -> (f64, f64, f64, f64) {
        let (t, r, bo, l) = self.margenes;
        let f = if self.zonas { FRANJA } else { 0.0 };
        (
            l + f,
            t + f,
            self.ancho_mm - l - r - 2.0 * f,
            self.alto_mm - t - bo - 2.0 * f,
        )
    }

    /// Ancho del cajetín, en mm según perfil normativo (acotado al interior de la hoja).
    fn ancho_cajetin(&self) -> f64 {
        let (_, _, w, _) = self.interior();
        let nominal: f64 = match self.perfil {
            PerfilCajetin::Iso | PerfilCajetin::Audit => 180.0,
            PerfilCajetin::Iram => 175.0,
            PerfilCajetin::Ieee => 178.0,
            PerfilCajetin::Compact => 140.0,
        };
        nominal.min(w)
    }

    /// Alto del cuerpo del cajetín (sin la tabla de revisiones), en mm.
    fn alto_cuerpo_cajetin(&self) -> f64 {
        let chico = matches!(self.formato, "A5" | "A6");
        let base = if chico {
            24.0
        } else {
            match self.perfil {
                PerfilCajetin::Iso => 32.0,
                PerfilCajetin::Iram => 36.0,
                PerfilCajetin::Ieee => 34.0,
                PerfilCajetin::Compact => 24.0,
                PerfilCajetin::Audit => 32.0,
            }
        };
        let extra = if !self.campos_extra.is_empty() || self.perfil == PerfilCajetin::Audit {
            8.0
        } else {
            0.0
        };
        base + extra
    }

    /// Alto del cajetín y de la tabla de revisiones que va encima, en mm.
    fn alto_cajetin(&self) -> f64 {
        if self.cajetin.is_none() {
            return 0.0;
        }
        let rev = if self.revisiones.is_empty() {
            0.0
        } else {
            5.0 * (self.revisiones.len() as f64 + 1.0)
        };
        self.alto_cuerpo_cajetin() + rev
    }

    /// Ancho libre a la izquierda del cajetín, en mm.
    fn ancho_al_lado(&self) -> f64 {
        let (_, _, wi, _) = self.interior();
        let caj = if self.cajetin.is_some() {
            self.ancho_cajetin()
        } else {
            0.0
        };
        wi - caj - 2.0 * AIRE
    }

    /// Las notas van arriba del cajetín cuando a su izquierda no queda lugar (hojas verticales).
    fn notas_arriba(&self) -> bool {
        self.cajetin.is_some() && self.ancho_al_lado() < 50.0
    }

    fn ancho_notas(&self) -> f64 {
        if self.notas_arriba() {
            self.interior().2 - 2.0 * AIRE
        } else {
            self.ancho_al_lado()
        }
    }

    /// Las notas partidas en renglones del ancho disponible.
    fn renglones_notas(&self) -> Vec<String> {
        let caben = ((self.ancho_notas() / (2.4 * 0.55)).floor() as usize).max(10);
        let mut renglones = Vec::new();
        for (i, n) in self.notas.iter().enumerate() {
            let mut actual = format!("{}.", i + 1);
            for palabra in n.split_whitespace() {
                if actual.chars().count() + 1 + palabra.chars().count() > caben
                    && !actual.trim().is_empty()
                {
                    renglones.push(std::mem::take(&mut actual));
                    actual = "   ".to_string();
                }
                actual.push(' ');
                actual.push_str(palabra);
            }
            renglones.push(actual);
        }
        renglones
    }

    fn alto_notas(&self) -> f64 {
        if self.notas.is_empty() {
            0.0
        } else {
            7.0 + self.renglones_notas().len() as f64 * 3.4
        }
    }

    /// Lo que ocupa la parte de abajo de la hoja: el cajetín, las revisiones y las notas.
    fn alto_inferior(&self) -> f64 {
        if self.notas_arriba() {
            self.alto_cajetin() + self.alto_notas()
        } else {
            self.alto_cajetin().max(self.alto_notas())
        }
    }
}

/// Las medidas de la hoja para el núcleo.
pub fn medir(b: &Bloque) -> Result<Pagina, ErrorDiagrama> {
    let h = leer(b)?;
    let (x, y, w, alto) = h.interior();
    let abajo = h.alto_inferior();
    let area = (
        (x + AIRE) * PX_MM,
        (y + AIRE) * PX_MM,
        (w - 2.0 * AIRE) * PX_MM,
        (alto - abajo - 2.0 * AIRE) * PX_MM,
    );
    if area.2 < 40.0 || area.3 < 40.0 {
        return Err(error(format!(
            "el área de dibujo de {} no alcanza: probá un formato más grande o menos margen",
            h.formato
        )));
    }
    Ok(Pagina {
        ancho_mm: h.ancho_mm,
        alto_mm: h.alto_mm,
        ancho: h.ancho_mm * PX_MM,
        alto: h.alto_mm * PX_MM,
        area,
    })
}

fn rect(c: &mut Lienzo, x: f64, y: f64, w: f64, h: f64, grueso: f64) {
    c.add(format!(
        r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" fill="none" stroke="{}" stroke-width="{}"/>"#,
        x * PX_MM,
        y * PX_MM,
        w * PX_MM,
        h * PX_MM,
        c.pal.stroke_main,
        fmt_num_clean(grueso * PX_MM)
    ));
}

fn raya(c: &mut Lienzo, x1: f64, y1: f64, x2: f64, y2: f64, grueso: f64) {
    c.add(format!(
        r#"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="{}" stroke-width="{}"/>"#,
        x1 * PX_MM,
        y1 * PX_MM,
        x2 * PX_MM,
        y2 * PX_MM,
        c.pal.stroke_main,
        fmt_num_clean(grueso * PX_MM)
    ));
}

/// Un texto en mm; `size` en mm de altura de letra.
#[allow(clippy::too_many_arguments)]
fn texto(
    c: &mut Lienzo,
    x: f64,
    y: f64,
    t: &str,
    size: f64,
    peso: u16,
    color: &str,
    ancla: &str,
    fuente: &str,
) {
    // `Lienzo::t` escala la letra con el theme; el tamaño va en px.
    c.t(
        x * PX_MM,
        y * PX_MM,
        t,
        size * PX_MM,
        peso,
        color,
        ancla,
        fuente,
    );
}

/// Recorta un texto para que entre en `ancho` mm con letra de `size` mm.
/// Devuelve el texto resultante y si fue truncado.
fn recortar_con_aviso(t: &str, size: f64, ancho: f64) -> (String, bool) {
    let caben = ((ancho / (size * 0.6)).floor() as usize).max(1);
    if t.chars().count() <= caben {
        return (t.to_string(), false);
    }
    let mut s: String = t.chars().take(caben.saturating_sub(1)).collect();
    s.push('…');
    (s, true)
}

fn recortar(t: &str, size: f64, ancho: f64) -> String {
    recortar_con_aviso(t, size, ancho).0
}

/// Parte un texto en hasta 2 renglones de `ancho` mm con letra de `size` mm.
/// Devuelve los renglones y si el segundo renglón tuvo que truncarse.
fn partir_dos_lineas(t: &str, size: f64, ancho: f64) -> (Vec<String>, bool) {
    let caben = ((ancho / (size * 0.6)).floor() as usize).max(1);
    if t.chars().count() <= caben {
        return (vec![t.to_string()], false);
    }
    let mut l1 = String::new();
    let mut resto = Vec::new();
    let mut en_segunda = false;
    for palabra in t.split_whitespace() {
        if !en_segunda {
            let extra = if l1.is_empty() { 0 } else { 1 };
            if l1.chars().count() + extra + palabra.chars().count() <= caben {
                if !l1.is_empty() {
                    l1.push(' ');
                }
                l1.push_str(palabra);
            } else if l1.is_empty() {
                // Palabra más larga que un renglón: cortar por caracteres.
                let (a, b) = t
                    .char_indices()
                    .nth(caben)
                    .map_or((t, ""), |(i, _)| t.split_at(i));
                let (l2, trunc) = recortar_con_aviso(b.trim_start(), size, ancho);
                return (vec![a.to_string(), l2], trunc);
            } else {
                en_segunda = true;
                resto.push(palabra);
            }
        } else {
            resto.push(palabra);
        }
    }
    if resto.is_empty() {
        return (vec![l1], false);
    }
    let (l2, trunc) = recortar_con_aviso(&resto.join(" "), size, ancho);
    (vec![l1, l2], trunc)
}

fn zonas(c: &mut Lienzo, h: &Hoja) {
    let (t, r, bo, l) = h.margenes;
    let (x0, y0) = (l, t);
    let (w, alto) = (h.ancho_mm - l - r, h.alto_mm - t - bo);
    // Zonas de unos 50 mm (pares, como pide la norma), al menos 2.
    let n_h = ((w / 50.0).round() as usize).max(2).div_ceil(2) * 2;
    let n_v = ((alto / 50.0).round() as usize).max(2).div_ceil(2) * 2;
    let paso_h = w / n_h as f64;
    let paso_v = alto / n_v as f64;
    let letra = 3.0;
    for i in 0..n_h {
        let xi = x0 + i as f64 * paso_h;
        if i > 0 {
            raya(c, xi, y0, xi, y0 + FRANJA, 0.25);
            raya(c, xi, y0 + alto - FRANJA, xi, y0 + alto, 0.25);
        }
        let n = (i + 1).to_string();
        let xm = xi + paso_h / 2.0;
        texto(
            c,
            xm,
            y0 + FRANJA / 2.0 + letra * 0.36,
            &n,
            letra,
            400,
            "textSub",
            "middle",
            SANS,
        );
        texto(
            c,
            xm,
            y0 + alto - FRANJA / 2.0 + letra * 0.36,
            &n,
            letra,
            400,
            "textSub",
            "middle",
            SANS,
        );
    }
    for j in 0..n_v {
        let yj = y0 + j as f64 * paso_v;
        if j > 0 {
            raya(c, x0, yj, x0 + FRANJA, yj, 0.25);
            raya(c, x0 + w - FRANJA, yj, x0 + w, yj, 0.25);
        }
        // Las letras I y O no se usan, para no confundirlas con 1 y 0.
        let letras: Vec<char> = ('A'..='Z').filter(|ch| *ch != 'I' && *ch != 'O').collect();
        let s = letras[j % letras.len()].to_string();
        let ym = yj + paso_v / 2.0 + letra * 0.36;
        texto(
            c,
            x0 + FRANJA / 2.0,
            ym,
            &s,
            letra,
            400,
            "textSub",
            "middle",
            SANS,
        );
        texto(
            c,
            x0 + w - FRANJA / 2.0,
            ym,
            &s,
            letra,
            400,
            "textSub",
            "middle",
            SANS,
        );
    }
    // Marcas de centrado: desde el borde del papel hasta el marco interior.
    let (xi, yi, wi, hi) = h.interior();
    let (cx, cy) = (x0 + w / 2.0, y0 + alto / 2.0);
    raya(c, cx, 0.0, cx, yi, 0.5);
    raya(c, cx, yi + hi, cx, h.alto_mm, 0.5);
    raya(c, 0.0, cy, xi, cy, 0.5);
    raya(c, xi + wi, cy, h.ancho_mm, cy, 0.5);
}

struct RotulosCajetin {
    org: &'static str,
    proyecto: &'static str,
    titulo: &'static str,
    dibujo: &'static str,
    reviso: &'static str,
    aprobo: &'static str,
    fecha: &'static str,
    escala: &'static str,
    formato: &'static str,
    plano: &'static str,
    rev: &'static str,
    hoja: &'static str,
    sin_escala: &'static str,
    rev_col: &'static str,
    fecha_col: &'static str,
    desc_col: &'static str,
    por_col: &'static str,
}

fn rotulos_cajetin(perfil: PerfilCajetin, idioma: IdiomaCajetin) -> RotulosCajetin {
    match (perfil, idioma) {
        (PerfilCajetin::Iram, IdiomaCajetin::Es) => RotulosCajetin {
            org: "Institución / Empresa",
            proyecto: "Obra / Proyecto",
            titulo: "Designación",
            dibujo: "Dibujó",
            reviso: "Revisó",
            aprobo: "Aprobó",
            fecha: "Fecha",
            escala: "Escala",
            formato: "Formato",
            plano: "Plano N.º",
            rev: "Rev.",
            hoja: "Lámina",
            sin_escala: "S/E",
            rev_col: "Rev.",
            fecha_col: "Fecha",
            desc_col: "Modificación",
            por_col: "Por",
        },
        (PerfilCajetin::Ieee, IdiomaCajetin::En) => RotulosCajetin {
            org: "ORGANIZATION",
            proyecto: "PROJECT",
            titulo: "TITLE",
            dibujo: "DRAWN",
            reviso: "CHECKED",
            aprobo: "APPROVED",
            fecha: "DATE",
            escala: "SCALE",
            formato: "SIZE",
            plano: "DWG NO.",
            rev: "REV",
            hoja: "SHEET",
            sin_escala: "NTS",
            rev_col: "REV",
            fecha_col: "DATE",
            desc_col: "DESCRIPTION",
            por_col: "BY",
        },
        (_, IdiomaCajetin::En) => RotulosCajetin {
            org: "Organization",
            proyecto: "Project",
            titulo: "Title",
            dibujo: "Drawn by",
            reviso: "Checked by",
            aprobo: "Approved by",
            fecha: "Date",
            escala: "Scale",
            formato: "Size",
            plano: "Drawing No.",
            rev: "Rev.",
            hoja: "Sheet",
            sin_escala: "NTS",
            rev_col: "Rev.",
            fecha_col: "Date",
            desc_col: "Description",
            por_col: "By",
        },
        _ => RotulosCajetin {
            org: "Organización",
            proyecto: "Proyecto",
            titulo: "Título",
            dibujo: "Dibujó",
            reviso: "Revisó",
            aprobo: "Aprobó",
            fecha: "Fecha",
            escala: "Escala",
            formato: "Formato",
            plano: "N.º de plano",
            rev: "Rev.",
            hoja: "Hoja",
            sin_escala: "S/E",
            rev_col: "Rev.",
            fecha_col: "Fecha",
            desc_col: "Descripción",
            por_col: "Por",
        },
    }
}

/// El cajetín (ISO 7200 / IRAM 4508 / IEEE-ANSI / Compact / Audit), abajo a la derecha del marco
/// interior, con la tabla de revisiones encima. Devuelve el borde izquierdo y el de arriba, en mm.
fn cajetin(
    c: &mut Lienzo,
    b: &Bloque,
    h: &Hoja,
    datos: &serde_json::Map<String, Value>,
) -> (f64, f64) {
    let (xi, yi, wi, hi) = h.interior();
    let ancho = h.ancho_cajetin();
    let chico = matches!(h.formato, "A5" | "A6") || h.perfil == PerfilCajetin::Compact;
    let alto = h.alto_cuerpo_cajetin();
    let tiene_extra = !h.campos_extra.is_empty() || h.perfil == PerfilCajetin::Audit;
    let alto_extra = if tiene_extra { 8.0 } else { 0.0 };
    let alto_principal = alto - alto_extra;
    let x = xi + wi - ancho;
    let y = yi + hi - alto;
    let campo = |k: &str| datos.get(k).map(valor_str).unwrap_or_default();
    let rot_lbl = rotulos_cajetin(h.perfil, h.idioma);
    let grueso = 0.5;
    let fino = 0.25;
    rect(c, x, y, ancho, alto, grueso);

    // Fila de arriba: organización y proyecto | título y subtítulo.
    let alto_titulo = alto_principal * 0.5;
    let ancho_org = ancho * 0.32;
    raya(c, x, y + alto_titulo, x + ancho, y + alto_titulo, grueso);
    raya(c, x + ancho_org, y, x + ancho_org, y + alto_titulo, fino);
    let rotulo = if chico { 1.6 } else { 1.9 };
    let valor = if chico { 2.4 } else { 2.9 };
    let org = campo("company");
    let proyecto = campo("project");
    texto(
        c,
        x + 1.5,
        y + rotulo + 1.2,
        rot_lbl.org,
        rotulo,
        400,
        "textMuted",
        "start",
        SANS,
    );
    texto(
        c,
        x + 1.5,
        y + alto_titulo * 0.47,
        &recortar(&org, valor, ancho_org - 3.0),
        valor,
        700,
        "textMain",
        "start",
        SANS,
    );
    texto(
        c,
        x + 1.5,
        y + alto_titulo * 0.47 + rotulo + 1.6,
        rot_lbl.proyecto,
        rotulo,
        400,
        "textMuted",
        "start",
        SANS,
    );
    texto(
        c,
        x + 1.5,
        y + alto_titulo - 1.4,
        &recortar(&proyecto, valor * 0.9, ancho_org - 3.0),
        valor * 0.9,
        400,
        "textMain",
        "start",
        SANS,
    );
    let titulo = str_opt(b, "title").unwrap_or("");
    let subtitulo = str_opt(b, "subtitle").unwrap_or("");
    let xt = x + ancho_org + 2.0;
    let ancho_t = ancho - ancho_org - 4.0;
    texto(
        c,
        xt,
        y + rotulo + 1.2,
        rot_lbl.titulo,
        rotulo,
        400,
        "textMuted",
        "start",
        SANS,
    );
    let grande = if chico { 3.6 } else { 4.6 };
    let caben_una = ((ancho_t / (grande * 0.6)).floor() as usize).max(1);
    if titulo.chars().count() <= caben_una {
        texto(
            c,
            xt,
            y + alto_titulo * 0.62,
            titulo,
            grande,
            700,
            "textMain",
            "start",
            SANS,
        );
    } else {
        // Dos líneas con fuente ligeramente menor para evitar truncamiento silencioso.
        let tam_dos = if chico { 2.7 } else { 3.4 };
        let (lineas, trunc) = partir_dos_lineas(titulo, tam_dos, ancho_t);
        if trunc {
            eprintln!(
                "aviso: page.titleBlock ({}): title truncado ({titulo:?})",
                h.formato
            );
        }
        let y_base = if subtitulo.is_empty() {
            y + rotulo + 4.4
        } else {
            y + rotulo + 3.8
        };
        let paso = if chico { 3.1 } else { 3.9 };
        for (idx, linea) in lineas.iter().enumerate() {
            texto(
                c,
                xt,
                y_base + idx as f64 * paso,
                linea,
                tam_dos,
                700,
                "textMain",
                "start",
                SANS,
            );
        }
    }
    if !subtitulo.is_empty() {
        let (sub_rec, trunc) = recortar_con_aviso(subtitulo, valor * 0.9, ancho_t);
        if trunc {
            eprintln!(
                "aviso: page.titleBlock ({}): subtitle truncado ({subtitulo:?})",
                h.formato
            );
        }
        texto(
            c,
            xt,
            y + alto_titulo - 1.4,
            &sub_rec,
            valor * 0.9,
            400,
            "textSub",
            "start",
            SANS,
        );
    }

    // Fila de abajo: las casillas.
    let escala = {
        let e = campo("scale");
        if e.is_empty() {
            match h.escala {
                Some(s) if (s - 1.0).abs() < 1e-9 => "1:1".to_string(),
                _ => rot_lbl.sin_escala.to_string(),
            }
        } else {
            e
        }
    };
    let formato = format!("{}{}", h.formato, if h.vertical { " V" } else { "" });
    let mut casillas: Vec<(&str, String, f64, bool)> = vec![
        (rot_lbl.dibujo, campo("drawnBy"), 1.0, false),
        (rot_lbl.reviso, campo("checkedBy"), 1.0, false),
        (rot_lbl.aprobo, campo("approvedBy"), 1.0, false),
        (rot_lbl.fecha, campo("date"), 1.0, false),
        (rot_lbl.escala, escala, 0.7, true),
        (rot_lbl.formato, formato, 0.9, false),
        (rot_lbl.plano, campo("drawing"), 1.6, true),
        (rot_lbl.rev, campo("revision"), 0.45, true),
        (rot_lbl.hoja, campo("sheet"), 0.6, true),
    ];
    if chico {
        // En A5, A6 y perfil `compact` quedan las casillas esenciales.
        let esenciales = [
            rot_lbl.dibujo,
            rot_lbl.fecha,
            rot_lbl.escala,
            rot_lbl.plano,
            rot_lbl.hoja,
        ];
        casillas.retain(|(r, _, _, _)| esenciales.contains(r));
    }
    let total: f64 = casillas.iter().map(|c| c.2).sum();
    let mut xc = x;
    let yc = y + alto_titulo;
    let alto_c = alto_principal - alto_titulo;
    for (k, (rot, val, peso, es_mono)) in casillas.iter().enumerate() {
        let wc = ancho * peso / total;
        if k > 0 {
            raya(c, xc, yc, xc, yc + alto_c, fino);
        }
        texto(
            c,
            xc + 1.0,
            yc + rotulo + 1.0,
            rot,
            rotulo,
            400,
            "textMuted",
            "start",
            SANS,
        );
        let fuente = if *es_mono { MONO } else { SANS };
        texto(
            c,
            xc + wc / 2.0,
            yc + alto_c * 0.72,
            &recortar(val, valor, wc - 2.0),
            valor,
            700,
            "textMain",
            "middle",
            fuente,
        );
        xc += wc;
    }

    // Banda inferior opcional: `customFields` (y perfil `audit`).
    if tiene_extra {
        let ye = y + alto_principal;
        raya(c, x, ye, x + ancho, ye, grueso);
        let campos: Vec<(String, String)> = if h.campos_extra.is_empty() {
            match h.idioma {
                IdiomaCajetin::En => vec![
                    ("Standard".into(), "ISO / IEC".into()),
                    ("Asset Code".into(), String::new()),
                    ("Classification".into(), String::new()),
                ],
                IdiomaCajetin::Es => vec![
                    ("Norma".into(), "ISO / IRAM".into()),
                    ("Código de activo".into(), String::new()),
                    ("Clasificación".into(), String::new()),
                ],
            }
        } else {
            h.campos_extra.clone()
        };
        let wc = ancho / campos.len() as f64;
        for (k, (lbl, val)) in campos.iter().enumerate() {
            let xk = x + k as f64 * wc;
            if k > 0 {
                raya(c, xk, ye, xk, ye + alto_extra, fino);
            }
            texto(
                c,
                xk + 1.2,
                ye + rotulo + 0.8,
                &recortar(lbl, rotulo, wc - 2.4),
                rotulo,
                400,
                "textMuted",
                "start",
                SANS,
            );
            texto(
                c,
                xk + 1.2,
                ye + alto_extra - 1.3,
                &recortar(val, valor * 0.85, wc - 2.4),
                valor * 0.85,
                600,
                "textMain",
                "start",
                MONO,
            );
        }
    }

    // Tabla de revisiones, encima del cajetín.
    let mut arriba = y;
    if !h.revisiones.is_empty() {
        let fila = 5.0;
        let n = h.revisiones.len() as f64 + 1.0;
        let yr = y - n * fila;
        rect(c, x, yr, ancho, n * fila, grueso);
        let cols = [
            (rot_lbl.rev_col, 0.1),
            (rot_lbl.fecha_col, 0.18),
            (rot_lbl.desc_col, 0.57),
            (rot_lbl.por_col, 0.15),
        ];
        let mut xr = x;
        for (k, (rot, frac)) in cols.iter().enumerate() {
            let wc = ancho * frac;
            if k > 0 {
                raya(c, xr, yr, xr, y, fino);
            }
            // Las revisiones se listan de abajo hacia arriba, la más nueva arriba.
            texto(
                c,
                xr + 1.0,
                y - fila + 3.4,
                rot,
                rotulo,
                700,
                "textSub",
                "start",
                SANS,
            );
            for (i, rev) in h.revisiones.iter().enumerate() {
                let yf = y - fila * (i as f64 + 2.0);
                texto(
                    c,
                    xr + 1.0,
                    yf + 3.5,
                    &recortar(&rev[k], 2.2, wc - 2.0),
                    2.2,
                    400,
                    "textMain",
                    "start",
                    if k == 2 { SANS } else { MONO },
                );
            }
            xr += wc;
        }
        for i in 1..(n as usize) {
            let yf = y - fila * i as f64;
            raya(c, x, yf, x + ancho, yf, fino);
        }
        arriba = yr;
    }
    (x, arriba)
}

fn notas(c: &mut Lienzo, h: &Hoja) {
    if h.notas.is_empty() {
        return;
    }
    let (xi, yi, _, hi) = h.interior();
    let x = xi + AIRE;
    let y0 = if h.notas_arriba() {
        yi + hi - h.alto_cajetin() - h.alto_notas() + 3.5
    } else {
        yi + hi - h.alto_inferior() + 4.0
    };
    texto(c, x, y0, "NOTAS", 2.6, 700, "textMain", "start", SANS);
    for (k, r) in h.renglones_notas().iter().enumerate() {
        texto(
            c,
            x,
            y0 + 4.4 + k as f64 * 3.4,
            r.trim_end(),
            2.4,
            400,
            "textSub",
            "start",
            SANS,
        );
    }
}

/// Compone la hoja: el diagrama en el área de dibujo, el marco, las zonas y el cajetín.
pub fn componer(
    c: &mut Lienzo,
    b: &Bloque,
    p: &Pagina,
    contenido: Lienzo,
    tam: Punto,
) -> Result<(), ErrorDiagrama> {
    let h = leer(b)?;
    let (ax, ay, aw, ah) = p.area;
    // El núcleo deja 8 px de aire alrededor de cada diagrama; acá también.
    let (w, alto) = (tam.0 + 16.0, tam.1 + 16.0);
    let entra = (aw / w).min(ah / alto);
    let escala = match h.escala {
        Some(e) => {
            if w * e > aw + 0.5 || alto * e > ah + 0.5 {
                return Err(error(format!(
                    "con scale {e} el diagrama no entra en {} (entra hasta {:.2}): probá un formato más grande o scale: fit",
                    h.formato, entra
                )));
            }
            e
        }
        None => entra.min(h.escala_max),
    };
    let dx = ax + (aw - w * escala) / 2.0 + 8.0 * escala;
    let dy = ay + (ah - alto * escala) / 2.0 + 8.0 * escala;
    c.add(format!(
        r#"<g transform="translate({} {}) scale({})">"#,
        fmt_num_clean((dx * 100.0).round() / 100.0),
        fmt_num_clean((dy * 100.0).round() / 100.0),
        fmt_num_clean((escala * 10000.0).round() / 10000.0)
    ));
    for parte in contenido.partes {
        c.add(parte);
    }
    c.add("</g>");

    let (t, r, bo, l) = h.margenes;
    if h.marco {
        // Marco exterior grueso (0,7 mm) y, con zonas, el interior fino.
        rect(c, l, t, h.ancho_mm - l - r, h.alto_mm - t - bo, 0.7);
        if h.zonas {
            let (xi, yi, wi, hi) = h.interior();
            rect(c, xi, yi, wi, hi, 0.35);
            zonas(c, &h);
        }
    }
    if let Some(datos) = &h.cajetin {
        cajetin(c, b, &h, datos);
    }
    notas(c, &h);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn bloque(v: Value) -> Bloque {
        v.as_object().unwrap().clone()
    }

    #[test]
    fn formatos_y_orientacion() {
        let a4 = medir(&bloque(json!({"type": "x", "page": "A4"}))).unwrap();
        assert_eq!((a4.ancho_mm, a4.alto_mm), (297.0, 210.0));
        let a3v = medir(&bloque(
            json!({"type": "x", "page": {"size": "a3", "orientation": "portrait"}}),
        ))
        .unwrap();
        assert_eq!((a3v.ancho_mm, a3v.alto_mm), (297.0, 420.0));
        let defecto = medir(&bloque(json!({"type": "x", "page": true}))).unwrap();
        assert_eq!(defecto.ancho_mm, 297.0);
        assert!((defecto.ancho - 297.0 * PX_MM).abs() < 1e-9);
        // El área queda dentro de la hoja y sobre el cajetín.
        let (x, y, w, h) = a4.area;
        assert!(x > 20.0 * PX_MM && y > 10.0 * PX_MM);
        assert!(x + w < a4.ancho && y + h < a4.alto - 32.0 * PX_MM);
    }

    #[test]
    fn errores_de_page() {
        let err = |v: Value| medir(&bloque(v)).unwrap_err().0;
        assert!(err(json!({"type": "x", "page": "B4"})).contains("A0, A1"));
        assert!(
            err(json!({"type": "x", "page": {"orientation": "diagonal"}}))
                .contains("landscape o portrait")
        );
        assert!(err(json!({"type": "x", "page": {"sise": "A3"}})).contains("campo desconocido"));
        assert!(
            err(json!({"type": "x", "page": {"titleBlock": {"autor": "x"}}})).contains("drawnBy")
        );
        assert!(err(json!({"type": "x", "page": 3})).contains("formato"));
        assert!(err(json!({"type": "x", "page": {"margin": 80}})).contains("entre 0 y 50"));
    }
}
