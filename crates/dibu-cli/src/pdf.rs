//! Exportación vectorial directa de SVG a PDF (`dibu render --format pdf`) sobre
//! `usvg` (`harfrust` + `skrifa`) y `pdf-writer`, preservando dimensiones físicas exactas
//! en milímetros (`A0`–`A6`), gradientes axiales/radiales multi-stop (`Shading` Type 2/3)
//! y regiones de recorte (`ClipPath`).

use std::collections::BTreeMap;
use std::sync::OnceLock;

use pdf_writer::types::{FunctionShadingType, LineCapStyle, LineJoinStyle};
use pdf_writer::{Content, Finish, Name, Pdf, Rect, Ref};
use usvg::tiny_skia_path::PathSegment;
use usvg::{
    FillRule, Group, LineCap, LineJoin, Node, Options, Paint, PaintOrder, Path, Resolvers,
    Transform, Tree,
};

fn base_fuentes() -> &'static usvg::FontdbResolver {
    static RESOLVER: OnceLock<usvg::FontdbResolver> = OnceLock::new();
    RESOLVER.get_or_init(|| {
        usvg::FontdbResolver::new(|| {
            let mut db = usvg::fontdb::Database::new();
            db.load_system_fonts();
            db
        })
    })
}

enum ShadingDef {
    Axial {
        coords: [f32; 4],
        stops: Vec<(f32, [f32; 3])>,
    },
    Radial {
        coords: [f32; 6],
        stops: Vec<(f32, [f32; 3])>,
    },
}

struct RecursosPdf {
    gstates: BTreeMap<(u16, u16), String>,
    shadings: Vec<(String, ShadingDef)>,
}

impl RecursosPdf {
    fn new() -> Self {
        Self {
            gstates: BTreeMap::new(),
            shadings: Vec::new(),
        }
    }

    fn registrar_opacidad(&mut self, fill_a: f32, stroke_a: f32) -> Option<String> {
        let fq = (fill_a.clamp(0.0, 1.0) * 1000.0).round() as u16;
        let sq = (stroke_a.clamp(0.0, 1.0) * 1000.0).round() as u16;
        if fq >= 1000 && sq >= 1000 {
            return None;
        }
        let idx = self.gstates.len();
        let nombre = self
            .gstates
            .entry((fq, sq))
            .or_insert_with(|| format!("GS{idx}"))
            .clone();
        Some(nombre)
    }

    fn registrar_shading(&mut self, def: ShadingDef) -> String {
        let nombre = format!("SH{}", self.shadings.len());
        self.shadings.push((nombre.clone(), def));
        nombre
    }
}

/// Convierte un SVG generado por `dibu` en un documento PDF vectorial.
/// Respeta `width`/`height` en `mm` (por ejemplo `A4 = 297×210 mm`, `A3 = 420×297 mm`).
pub fn svg_a_pdf(svg: &str) -> Result<Vec<u8>, String> {
    let opt = Options {
        dpi: 96.0,
        ..Options::default()
    };
    let resolvers = Resolvers {
        font: base_fuentes(),
        ..Resolvers::default()
    };
    let tree =
        Tree::from_str(svg, &opt, &resolvers).map_err(|e| format!("SVG inválido para PDF: {e}"))?;

    // 1 px @ 96 dpi = 72 / 96 = 0.75 puntos PDF (1 mm = 72 / 25.4 pt exactos).
    let scale = 72.0_f32 / 96.0_f32;
    let size = tree.size();
    let w_pt = size.width() * scale;
    let h_pt = size.height() * scale;

    let mut content = Content::new();
    let mut rec = RecursosPdf::new();

    content.save_state();
    // Pasa del sistema SVG (arriba-izquierda, px) al sistema PDF (abajo-izquierda, pt).
    content.transform([scale, 0.0, 0.0, -scale, 0.0, h_pt]);
    emitir_grupo(&mut content, tree.root(), 1.0, &mut rec);
    content.restore_state();

    let mut pdf = Pdf::new();
    let catalog_id = Ref::new(1);
    let pages_id = Ref::new(2);
    let page_id = Ref::new(3);
    let content_id = Ref::new(4);
    pdf.catalog(catalog_id).pages(pages_id);
    pdf.pages(pages_id).kids([page_id]).count(1);

    let mut next_id = 5_i32;
    let mut alloc_ref = || {
        let r = Ref::new(next_id);
        next_id += 1;
        r
    };

    let mut gs_refs: Vec<(String, Ref, f32, f32)> = Vec::with_capacity(rec.gstates.len());
    for ((fill_q, stroke_q), nombre) in rec.gstates {
        gs_refs.push((
            nombre,
            alloc_ref(),
            fill_q as f32 / 1000.0,
            stroke_q as f32 / 1000.0,
        ));
    }

    let mut sh_refs: Vec<(String, Ref, ShadingDef)> = Vec::with_capacity(rec.shadings.len());
    for (nombre, def) in rec.shadings {
        sh_refs.push((nombre, alloc_ref(), def));
    }

    {
        let mut page = pdf.page(page_id);
        page.parent(pages_id);
        page.media_box(Rect::new(0.0, 0.0, w_pt, h_pt));
        page.contents(content_id);
        if !gs_refs.is_empty() || !sh_refs.is_empty() {
            let mut resources = page.resources();
            if !gs_refs.is_empty() {
                let mut ext_gs = resources.ext_g_states();
                for (nombre, r, _, _) in &gs_refs {
                    ext_gs.pair(Name(nombre.as_bytes()), *r);
                }
            }
            if !sh_refs.is_empty() {
                let mut shadings = resources.shadings();
                for (nombre, r, _) in &sh_refs {
                    shadings.pair(Name(nombre.as_bytes()), *r);
                }
            }
        }
    }

    for (_, r, ca_fill, ca_stroke) in gs_refs {
        let mut gs = pdf.ext_graphics(r);
        gs.non_stroking_alpha(ca_fill);
        gs.stroking_alpha(ca_stroke);
    }

    for (_, sh_ref, def) in sh_refs {
        escribir_shading(&mut pdf, sh_ref, &def, &mut alloc_ref);
    }

    let bytes_contenido = content.finish();
    pdf.stream(content_id, &bytes_contenido);

    Ok(pdf.finish())
}

fn escribir_shading(
    pdf: &mut Pdf,
    sh_ref: Ref,
    def: &ShadingDef,
    alloc_ref: &mut impl FnMut() -> Ref,
) {
    let stops = match def {
        ShadingDef::Axial { stops, .. } | ShadingDef::Radial { stops, .. } => stops,
    };
    let fn_ref = escribir_funcion_stops(pdf, stops, alloc_ref);

    let mut sh = pdf.function_shading(sh_ref);
    sh.color_space().device_rgb();
    sh.function(fn_ref);
    match def {
        ShadingDef::Axial { coords, .. } => {
            sh.shading_type(FunctionShadingType::Axial);
            sh.coords(*coords);
            sh.extend([true, true]);
        }
        ShadingDef::Radial { coords, .. } => {
            sh.shading_type(FunctionShadingType::Radial);
            sh.coords(*coords);
            sh.extend([true, true]);
        }
    }
    sh.finish();
}

fn escribir_funcion_stops(
    pdf: &mut Pdf,
    stops: &[(f32, [f32; 3])],
    alloc_ref: &mut impl FnMut() -> Ref,
) -> Ref {
    let mut limpios: Vec<(f32, [f32; 3])> = stops.to_vec();
    if limpios.is_empty() {
        limpios.push((0.0, [0.0, 0.0, 0.0]));
    }
    if limpios.len() == 1 {
        let c = limpios[0].1;
        limpios.push((1.0, c));
    }
    if limpios.len() == 2 {
        let f_ref = alloc_ref();
        let mut f = pdf.exponential_function(f_ref);
        f.domain([0.0, 1.0]);
        f.c0(limpios[0].1);
        f.c1(limpios[1].1);
        f.n(1.0);
        f.finish();
        return f_ref;
    }

    // Múltiples stops (>= 3): StitchingFunction (Type 3) encadenando funciones exponenciales.
    let mut sub_refs = Vec::with_capacity(limpios.len() - 1);
    let mut bounds = Vec::with_capacity(limpios.len() - 2);
    let mut encode = Vec::with_capacity((limpios.len() - 1) * 2);

    for i in 0..limpios.len() - 1 {
        let sub_ref = alloc_ref();
        let mut f = pdf.exponential_function(sub_ref);
        f.domain([0.0, 1.0]);
        f.c0(limpios[i].1);
        f.c1(limpios[i + 1].1);
        f.n(1.0);
        f.finish();
        sub_refs.push(sub_ref);
        encode.push(0.0);
        encode.push(1.0);
        if i + 1 < limpios.len() - 1 {
            bounds.push(limpios[i + 1].0.clamp(0.0, 1.0));
        }
    }

    let stitch_ref = alloc_ref();
    let mut sf = pdf.stitching_function(stitch_ref);
    sf.domain([0.0, 1.0]);
    sf.functions(sub_refs);
    sf.bounds(bounds);
    sf.encode(encode);
    sf.finish();
    stitch_ref
}

fn emitir_grupo(c: &mut Content, grupo: &Group, opacidad_padre: f32, rec: &mut RecursosPdf) {
    let op = opacidad_padre * grupo.opacity().get();
    let t = grupo.transform();
    let tiene_transform = !t.is_identity();
    let tiene_clip = grupo.clip_path().is_some();
    if tiene_transform || tiene_clip {
        c.save_state();
        if tiene_transform {
            c.transform([t.sx, t.ky, t.kx, t.sy, t.tx, t.ty]);
        }
        if let Some(clip) = grupo.clip_path() {
            aplicar_clip(c, clip.root(), clip.transform());
        }
    }
    for nodo in grupo.children() {
        match nodo {
            Node::Group(sub) => emitir_grupo(c, sub, op, rec),
            Node::Path(p) => emitir_path(c, p, op, rec),
            Node::Text(t) => emitir_grupo(c, t.flattened(), op, rec),
            Node::Image(_) => {}
        }
    }
    if tiene_transform || tiene_clip {
        c.restore_state();
    }
}

fn aplicar_clip(c: &mut Content, grupo: &Group, clip_tf: Transform) {
    let mut algun_camino = false;
    let mut rule = FillRule::NonZero;
    let tf = if clip_tf.is_identity() {
        None
    } else {
        Some(clip_tf)
    };
    recolectar_clip_paths(c, grupo, tf, &mut algun_camino, &mut rule);
    if algun_camino {
        match rule {
            FillRule::NonZero => c.clip_nonzero(),
            FillRule::EvenOdd => c.clip_even_odd(),
        };
        c.end_path();
    }
}

fn recolectar_clip_paths(
    c: &mut Content,
    grupo: &Group,
    tf: Option<Transform>,
    algun_camino: &mut bool,
    rule: &mut FillRule,
) {
    for nodo in grupo.children() {
        match nodo {
            Node::Path(p) => {
                if let Some(f) = p.fill() {
                    *rule = f.rule();
                }
                trazar_segmentos_con_tf(c, p, tf);
                *algun_camino = true;
            }
            Node::Group(sub) => {
                let sub_tf = match (tf, sub.transform().is_identity()) {
                    (Some(a), false) => Some(a.pre_concat(sub.transform())),
                    (Some(a), true) => Some(a),
                    (None, false) => Some(sub.transform()),
                    (None, true) => None,
                };
                recolectar_clip_paths(c, sub, sub_tf, algun_camino, rule);
            }
            Node::Text(t) => {
                recolectar_clip_paths(c, t.flattened(), tf, algun_camino, rule);
            }
            Node::Image(_) => {}
        }
    }
}

fn color_rgb(paint: &Paint) -> Option<(f32, f32, f32)> {
    match paint {
        Paint::Color(col) => Some((
            col.red as f32 / 255.0,
            col.green as f32 / 255.0,
            col.blue as f32 / 255.0,
        )),
        Paint::LinearGradient(g) => g.stops().first().map(|s| {
            let col = s.color();
            (
                col.red as f32 / 255.0,
                col.green as f32 / 255.0,
                col.blue as f32 / 255.0,
            )
        }),
        Paint::RadialGradient(g) => g.stops().first().map(|s| {
            let col = s.color();
            (
                col.red as f32 / 255.0,
                col.green as f32 / 255.0,
                col.blue as f32 / 255.0,
            )
        }),
        Paint::Pattern(_) => None,
    }
}

enum RellenoPdf {
    Solido((f32, f32, f32)),
    Shading(String, Transform),
}

fn preparar_fill(paint: &Paint, rec: &mut RecursosPdf) -> Option<RellenoPdf> {
    match paint {
        Paint::Color(col) => Some(RellenoPdf::Solido((
            col.red as f32 / 255.0,
            col.green as f32 / 255.0,
            col.blue as f32 / 255.0,
        ))),
        Paint::LinearGradient(g) => {
            let stops: Vec<(f32, [f32; 3])> = g
                .stops()
                .iter()
                .map(|s| {
                    let c = s.color();
                    (
                        s.offset().get(),
                        [
                            c.red as f32 / 255.0,
                            c.green as f32 / 255.0,
                            c.blue as f32 / 255.0,
                        ],
                    )
                })
                .collect();
            if stops.len() < 2 {
                return stops
                    .first()
                    .map(|s| RellenoPdf::Solido((s.1[0], s.1[1], s.1[2])));
            }
            let nombre = rec.registrar_shading(ShadingDef::Axial {
                coords: [g.x1(), g.y1(), g.x2(), g.y2()],
                stops,
            });
            Some(RellenoPdf::Shading(nombre, g.transform()))
        }
        Paint::RadialGradient(g) => {
            let stops: Vec<(f32, [f32; 3])> = g
                .stops()
                .iter()
                .map(|s| {
                    let c = s.color();
                    (
                        s.offset().get(),
                        [
                            c.red as f32 / 255.0,
                            c.green as f32 / 255.0,
                            c.blue as f32 / 255.0,
                        ],
                    )
                })
                .collect();
            if stops.len() < 2 {
                return stops
                    .first()
                    .map(|s| RellenoPdf::Solido((s.1[0], s.1[1], s.1[2])));
            }
            let nombre = rec.registrar_shading(ShadingDef::Radial {
                coords: [g.fx(), g.fy(), 0.0, g.cx(), g.cy(), g.r().get()],
                stops,
            });
            Some(RellenoPdf::Shading(nombre, g.transform()))
        }
        Paint::Pattern(_) => None,
    }
}

fn emitir_path(c: &mut Content, path: &Path, opacidad: f32, rec: &mut RecursosPdf) {
    if !path.is_visible() {
        return;
    }
    let fill = path.fill().and_then(|f| {
        preparar_fill(f.paint(), rec).map(|r| (r, f.opacity().get() * opacidad, f.rule()))
    });
    let stroke = path
        .stroke()
        .and_then(|s| color_rgb(s.paint()).map(|rgb| (rgb, s.opacity().get() * opacidad, s)));
    if fill.is_none() && stroke.is_none() {
        return;
    }

    c.save_state();
    let fill_a = fill.as_ref().map_or(1.0, |(_, a, _)| *a);
    let stroke_a = stroke.map_or(1.0, |(_, a, _)| a);
    if let Some(gs) = rec.registrar_opacidad(fill_a, stroke_a) {
        c.set_parameters(Name(gs.as_bytes()));
    }

    let pintar_fill = |c: &mut Content, relleno: &RellenoPdf, rule: FillRule| match relleno {
        RellenoPdf::Solido((r, g, b)) => {
            c.set_fill_rgb(*r, *g, *b);
            trazar_segmentos(c, path);
            match rule {
                FillRule::NonZero => c.fill_nonzero(),
                FillRule::EvenOdd => c.fill_even_odd(),
            };
        }
        RellenoPdf::Shading(nombre, tf) => {
            c.save_state();
            trazar_segmentos(c, path);
            match rule {
                FillRule::NonZero => c.clip_nonzero(),
                FillRule::EvenOdd => c.clip_even_odd(),
            };
            c.end_path();
            if !tf.is_identity() {
                c.transform([tf.sx, tf.ky, tf.kx, tf.sy, tf.tx, tf.ty]);
            }
            c.shading(Name(nombre.as_bytes()));
            c.restore_state();
        }
    };

    let pintar_stroke = |c: &mut Content, (r, g, b): (f32, f32, f32), s: &usvg::Stroke| {
        c.set_stroke_rgb(r, g, b);
        c.set_line_width(s.width().get());
        c.set_line_cap(match s.linecap() {
            LineCap::Butt => LineCapStyle::ButtCap,
            LineCap::Round => LineCapStyle::RoundCap,
            LineCap::Square => LineCapStyle::ProjectingSquareCap,
        });
        c.set_line_join(match s.linejoin() {
            LineJoin::Miter | LineJoin::MiterClip => LineJoinStyle::MiterJoin,
            LineJoin::Round => LineJoinStyle::RoundJoin,
            LineJoin::Bevel => LineJoinStyle::BevelJoin,
        });
        c.set_miter_limit(s.miterlimit().get());
        if let Some(dash) = s.dasharray() {
            c.set_dash_pattern(dash.iter().copied(), s.dashoffset());
        }
        trazar_segmentos(c, path);
        c.stroke();
    };

    match path.paint_order() {
        PaintOrder::FillAndStroke => {
            if let Some((ref relleno, _, rule)) = fill {
                pintar_fill(c, relleno, rule);
            }
            if let Some((rgb, _, s)) = stroke {
                pintar_stroke(c, rgb, s);
            }
        }
        PaintOrder::StrokeAndFill => {
            if let Some((rgb, _, s)) = stroke {
                pintar_stroke(c, rgb, s);
            }
            if let Some((ref relleno, _, rule)) = fill {
                pintar_fill(c, relleno, rule);
            }
        }
    }

    c.restore_state();
}

fn trazar_segmentos(c: &mut Content, path: &Path) {
    trazar_segmentos_con_tf(c, path, None);
}

fn trazar_segmentos_con_tf(c: &mut Content, path: &Path, tf: Option<Transform>) {
    let mut cur = (0.0_f32, 0.0_f32);
    let tx = |x: f32, y: f32| -> (f32, f32) {
        match tf {
            Some(t) => (t.sx * x + t.kx * y + t.tx, t.ky * x + t.sy * y + t.ty),
            None => (x, y),
        }
    };
    for seg in path.data().segments() {
        match seg {
            PathSegment::MoveTo(p) => {
                let (x, y) = tx(p.x, p.y);
                c.move_to(x, y);
                cur = (x, y);
            }
            PathSegment::LineTo(p) => {
                let (x, y) = tx(p.x, p.y);
                c.line_to(x, y);
                cur = (x, y);
            }
            PathSegment::QuadTo(p1, p2) => {
                let (p1x, p1y) = tx(p1.x, p1.y);
                let (p2x, p2y) = tx(p2.x, p2.y);
                // Conversión exacta de Bézier cuadrática a cúbica.
                let c1x = cur.0 + (2.0 / 3.0) * (p1x - cur.0);
                let c1y = cur.1 + (2.0 / 3.0) * (p1y - cur.1);
                let c2x = p2x + (2.0 / 3.0) * (p1x - p2x);
                let c2y = p2y + (2.0 / 3.0) * (p1y - p2y);
                c.cubic_to(c1x, c1y, c2x, c2y, p2x, p2y);
                cur = (p2x, p2y);
            }
            PathSegment::CubicTo(p1, p2, p3) => {
                let (p1x, p1y) = tx(p1.x, p1.y);
                let (p2x, p2y) = tx(p2.x, p2.y);
                let (p3x, p3y) = tx(p3.x, p3.y);
                c.cubic_to(p1x, p1y, p2x, p2y, p3x, p3y);
                cur = (p3x, p3y);
            }
            PathSegment::Close => {
                c.close_path();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pdf_preserva_gradiente_axial_multistop_y_radial() {
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100" viewBox="0 0 200 100">
  <defs>
    <linearGradient id="lg" x1="0" y1="0" x2="100" y2="0" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#ff0000"/>
      <stop offset="50%" stop-color="#00ff00"/>
      <stop offset="100%" stop-color="#0000ff"/>
    </linearGradient>
    <radialGradient id="rg" cx="150" cy="50" r="40" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#ffffff"/>
      <stop offset="100%" stop-color="#112233"/>
    </radialGradient>
  </defs>
  <rect x="0" y="0" width="100" height="100" fill="url(#lg)"/>
  <circle cx="150" cy="50" r="40" fill="url(#rg)"/>
</svg>"##;
        let bytes = svg_a_pdf(svg).unwrap();
        let texto = String::from_utf8_lossy(&bytes);
        assert!(texto.starts_with("%PDF-1.7"));
        assert!(texto.contains("/ShadingType 2"), "falta axial shading");
        assert!(texto.contains("/ShadingType 3"), "falta radial shading");
        assert!(
            texto.contains("/FunctionType 3"),
            "falta StitchingFunction multi-stop"
        );
        assert!(texto.contains("/SH0 sh"));
        assert!(texto.contains("/SH1 sh"));
    }

    #[test]
    fn pdf_preserva_clip_path_y_opacidad() {
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100" viewBox="0 0 100 100">
  <defs>
    <clipPath id="cp"><rect x="10" y="10" width="50" height="50"/></clipPath>
  </defs>
  <g clip-path="url(#cp)" opacity="0.5">
    <rect x="0" y="0" width="100" height="100" fill="#2563eb"/>
  </g>
</svg>"##;
        let bytes = svg_a_pdf(svg).unwrap();
        let texto = String::from_utf8_lossy(&bytes);
        assert!(texto.starts_with("%PDF-1.7"));
        assert!(texto.contains("W\nn"), "falta operador ClipPath W n");
        assert!(texto.contains("/GS0 gs"), "falta ExtGState de opacidad");
    }
}
