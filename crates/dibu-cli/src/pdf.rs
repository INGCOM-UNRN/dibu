//! Exportación vectorial directa de SVG a PDF (`dibu render --format pdf`) sobre
//! `usvg` (`harfrust` + `skrifa`) y `pdf-writer`, preservando dimensiones físicas exactas
//! en milímetros (`A0`–`A6`).

use std::collections::BTreeMap;
use std::sync::OnceLock;

use pdf_writer::types::{LineCapStyle, LineJoinStyle};
use pdf_writer::{Content, Name, Pdf, Rect, Ref};
use usvg::tiny_skia_path::PathSegment;
use usvg::{
    FillRule, Group, LineCap, LineJoin, Node, Options, Paint, PaintOrder, Path, Resolvers, Tree,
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
    let mut gstates: BTreeMap<(u16, u16), String> = BTreeMap::new();

    content.save_state();
    // Pasa del sistema SVG (arriba-izquierda, px) al sistema PDF (abajo-izquierda, pt).
    content.transform([scale, 0.0, 0.0, -scale, 0.0, h_pt]);
    emitir_grupo(&mut content, tree.root(), 1.0, &mut gstates);
    content.restore_state();

    let mut pdf = Pdf::new();
    let catalog_id = Ref::new(1);
    let pages_id = Ref::new(2);
    let page_id = Ref::new(3);
    let content_id = Ref::new(4);
    pdf.catalog(catalog_id).pages(pages_id);
    pdf.pages(pages_id).kids([page_id]).count(1);

    let mut gs_refs: Vec<(String, Ref, f32, f32)> = Vec::with_capacity(gstates.len());
    for (id, ((fill_q, stroke_q), nombre)) in (5_i32..).zip(gstates) {
        gs_refs.push((
            nombre,
            Ref::new(id),
            fill_q as f32 / 1000.0,
            stroke_q as f32 / 1000.0,
        ));
    }

    {
        let mut page = pdf.page(page_id);
        page.parent(pages_id);
        page.media_box(Rect::new(0.0, 0.0, w_pt, h_pt));
        page.contents(content_id);
        if !gs_refs.is_empty() {
            let mut resources = page.resources();
            let mut ext_gs = resources.ext_g_states();
            for (nombre, r, _, _) in &gs_refs {
                ext_gs.pair(Name(nombre.as_bytes()), *r);
            }
        }
    }

    for (_, r, ca_fill, ca_stroke) in gs_refs {
        let mut gs = pdf.ext_graphics(r);
        gs.non_stroking_alpha(ca_fill);
        gs.stroking_alpha(ca_stroke);
    }

    let bytes_contenido = content.finish();
    pdf.stream(content_id, &bytes_contenido);

    Ok(pdf.finish())
}

fn emitir_grupo(
    c: &mut Content,
    grupo: &Group,
    opacidad_padre: f32,
    gstates: &mut BTreeMap<(u16, u16), String>,
) {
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
            aplicar_clip(c, clip.root());
        }
    }
    for nodo in grupo.children() {
        match nodo {
            Node::Group(sub) => emitir_grupo(c, sub, op, gstates),
            Node::Path(p) => emitir_path(c, p, op, gstates),
            Node::Text(t) => emitir_grupo(c, t.flattened(), op, gstates),
            Node::Image(_) => {}
        }
    }
    if tiene_transform || tiene_clip {
        c.restore_state();
    }
}

fn aplicar_clip(c: &mut Content, grupo: &Group) {
    let mut algun_camino = false;
    for nodo in grupo.children() {
        if let Node::Path(p) = nodo {
            trazar_segmentos(c, p);
            algun_camino = true;
        }
    }
    if algun_camino {
        c.clip_nonzero();
        c.end_path();
    }
}

fn registrar_opacidad(
    gstates: &mut BTreeMap<(u16, u16), String>,
    fill_a: f32,
    stroke_a: f32,
) -> Option<String> {
    let fq = (fill_a.clamp(0.0, 1.0) * 1000.0).round() as u16;
    let sq = (stroke_a.clamp(0.0, 1.0) * 1000.0).round() as u16;
    if fq >= 1000 && sq >= 1000 {
        return None;
    }
    let idx = gstates.len();
    let nombre = gstates
        .entry((fq, sq))
        .or_insert_with(|| format!("GS{idx}"))
        .clone();
    Some(nombre)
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

fn emitir_path(
    c: &mut Content,
    path: &Path,
    opacidad: f32,
    gstates: &mut BTreeMap<(u16, u16), String>,
) {
    if !path.is_visible() {
        return;
    }
    let fill = path.fill().and_then(|f| {
        color_rgb(f.paint()).map(|rgb| (rgb, f.opacity().get() * opacidad, f.rule()))
    });
    let stroke = path
        .stroke()
        .and_then(|s| color_rgb(s.paint()).map(|rgb| (rgb, s.opacity().get() * opacidad, s)));
    if fill.is_none() && stroke.is_none() {
        return;
    }

    c.save_state();
    let fill_a = fill.map_or(1.0, |(_, a, _)| a);
    let stroke_a = stroke.map_or(1.0, |(_, a, _)| a);
    if let Some(gs) = registrar_opacidad(gstates, fill_a, stroke_a) {
        c.set_parameters(Name(gs.as_bytes()));
    }

    let pintar_fill = |c: &mut Content, (r, g, b): (f32, f32, f32), rule: FillRule| {
        c.set_fill_rgb(r, g, b);
        trazar_segmentos(c, path);
        match rule {
            FillRule::NonZero => c.fill_nonzero(),
            FillRule::EvenOdd => c.fill_even_odd(),
        };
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
            if let Some((rgb, _, rule)) = fill {
                pintar_fill(c, rgb, rule);
            }
            if let Some((rgb, _, s)) = stroke {
                pintar_stroke(c, rgb, s);
            }
        }
        PaintOrder::StrokeAndFill => {
            if let Some((rgb, _, s)) = stroke {
                pintar_stroke(c, rgb, s);
            }
            if let Some((rgb, _, rule)) = fill {
                pintar_fill(c, rgb, rule);
            }
        }
    }

    c.restore_state();
}

fn trazar_segmentos(c: &mut Content, path: &Path) {
    let mut cur = (0.0_f32, 0.0_f32);
    for seg in path.data().segments() {
        match seg {
            PathSegment::MoveTo(p) => {
                c.move_to(p.x, p.y);
                cur = (p.x, p.y);
            }
            PathSegment::LineTo(p) => {
                c.line_to(p.x, p.y);
                cur = (p.x, p.y);
            }
            PathSegment::QuadTo(p1, p2) => {
                // Conversión exacta de Bézier cuadrática a cúbica.
                let c1x = cur.0 + (2.0 / 3.0) * (p1.x - cur.0);
                let c1y = cur.1 + (2.0 / 3.0) * (p1.y - cur.1);
                let c2x = p2.x + (2.0 / 3.0) * (p1.x - p2.x);
                let c2y = p2.y + (2.0 / 3.0) * (p1.y - p2.y);
                c.cubic_to(c1x, c1y, c2x, c2y, p2.x, p2.y);
                cur = (p2.x, p2.y);
            }
            PathSegment::CubicTo(p1, p2, p3) => {
                c.cubic_to(p1.x, p1.y, p2.x, p2.y, p3.x, p3.y);
                cur = (p3.x, p3.y);
            }
            PathSegment::Close => {
                c.close_path();
            }
        }
    }
}
