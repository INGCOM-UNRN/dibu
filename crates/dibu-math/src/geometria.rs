//! Geometría plana básica (`geometry`): puntos, segmentos, rectas, circunferencias, polígonos y
//! ángulos con marcas de congruencia y perpendicularidad.

use dibu_core::lectura::*;
use dibu_core::{
    bool_opt, encabezado, valor_str, Bloque, ErrorDiagrama, Lienzo, Punto, MONO, SANS,
};
use serde_json::Value;
use std::collections::BTreeMap;

const ANCHO_LIENZO: f64 = 420.0;
const ALTO_LIENZO: f64 = 320.0;

#[derive(Clone, Debug)]
struct PuntoGeo {
    x: f64,
    y: f64,
    etiqueta: String,
}

fn resolver_punto(
    mapa: &BTreeMap<String, Punto>,
    v: &Value,
    campo: &str,
) -> Result<Punto, ErrorDiagrama> {
    if let Some(s) = v.as_str() {
        return mapa
            .get(s)
            .copied()
            .ok_or_else(|| err(format!("'{campo}': punto '{s}' no definido en 'points'")));
    }
    if let Some(arr) = v.as_array() {
        if arr.len() == 2 {
            let x = num(&arr[0]).ok_or_else(|| err(format!("'{campo}[0]' debe ser número")))?;
            let y = num(&arr[1]).ok_or_else(|| err(format!("'{campo}[1]' debe ser número")))?;
            if x.is_finite() && y.is_finite() {
                return Ok((x, y));
            }
        }
    }
    Err(err(format!(
        "'{campo}' debe ser el id de un punto o [x, y]"
    )))
}

fn dibujar_marcas_congruencia(c: &mut Lienzo, p1: Punto, p2: Punto, ticks: usize, color: &str) {
    if ticks == 0 {
        return;
    }
    let mx = 0.5 * (p1.0 + p2.0);
    let my = 0.5 * (p1.1 + p2.1);
    let dx = p2.0 - p1.0;
    let dy = p2.1 - p1.1;
    let len = dx.hypot(dy).max(1e-6);
    let ux = dx / len;
    let uy = dy / len;
    let nx = -uy;
    let ny = ux;
    let sep = 4.5;
    let mitad = (ticks as f64 - 1.0) * 0.5;
    for i in 0..ticks.min(4) {
        let off = (i as f64 - mitad) * sep;
        let cx = mx + ux * off;
        let cy = my + uy * off;
        c.add(format!(
            r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{color}" stroke-width="1.6"/>"#,
            cx - nx * 5.0,
            cy - ny * 5.0,
            cx + nx * 5.0,
            cy + ny * 5.0,
        ));
    }
}

/// Renderiza el diagrama `geometry`.
pub fn render_geometry(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let mostrar_grilla = bool_opt(b, "grid", false);
    let mostrar_ejes = bool_opt(b, "axes", false);
    let en_blanco = bool_opt(b, "blank", false);

    let mut puntos: Vec<PuntoGeo> = Vec::new();
    let mut mapa: BTreeMap<String, Punto> = BTreeMap::new();
    if let Some(pts_v) = b.get("points") {
        let Some(arr) = pts_v.as_array() else {
            return Err(err("'points' debe ser una lista"));
        };
        for item in arr {
            let Some(obj) = item.as_object() else {
                return Err(err(
                    "cada elemento de 'points' debe ser un objeto {id, x, y}",
                ));
            };
            let id = obj
                .get("id")
                .or_else(|| obj.get("label"))
                .map(valor_str)
                .unwrap_or_default();
            let x = obj
                .get("x")
                .and_then(num)
                .ok_or_else(|| err("punto sin coordenada 'x' numérica"))?;
            let y = obj
                .get("y")
                .and_then(num)
                .ok_or_else(|| err("punto sin coordenada 'y' numérica"))?;
            if !x.is_finite() || !y.is_finite() {
                return Err(err("coordenadas de punto deben ser finitas"));
            }
            let etiqueta = obj
                .get("label")
                .map(valor_str)
                .unwrap_or_else(|| id.clone());
            if !id.is_empty() {
                mapa.insert(id, (x, y));
            }
            puntos.push(PuntoGeo { x, y, etiqueta });
        }
    }

    // Recolectar coordenadas para calcular la caja envolvente
    let mut xs: Vec<f64> = puntos.iter().map(|p| p.x).collect();
    let mut ys: Vec<f64> = puntos.iter().map(|p| p.y).collect();

    if let Some(circs) = b.get("circles").and_then(Value::as_array) {
        for item in circs {
            if let Some(obj) = item.as_object() {
                if let Some(cv) = obj.get("center") {
                    if let Ok((cx, cy)) = resolver_punto(&mapa, cv, "circles.center") {
                        let r = if let Some(rv) = obj.get("radius").and_then(num) {
                            rv.abs()
                        } else if let Some(tv) = obj.get("through") {
                            resolver_punto(&mapa, tv, "circles.through")
                                .map_or(1.0, |(tx, ty)| (tx - cx).hypot(ty - cy))
                        } else {
                            1.0
                        };
                        xs.push(cx - r);
                        xs.push(cx + r);
                        ys.push(cy - r);
                        ys.push(cy + r);
                    }
                }
            }
        }
    }

    let (x_min, x_max) = if let Some(arr) = b.get("range").and_then(Value::as_array) {
        if arr.len() == 2 {
            let a = num(&arr[0]).ok_or_else(|| err("'range' debe ser [min, max]"))?;
            let b_v = num(&arr[1]).ok_or_else(|| err("'range' debe ser [min, max]"))?;
            if b_v <= a {
                return Err(err("'range' necesita min < max"));
            }
            (a, b_v)
        } else {
            return Err(err("'range' debe ser [min, max]"));
        }
    } else if xs.is_empty() {
        (-5.0, 5.0)
    } else {
        let lo = xs.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = xs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let pad = ((hi - lo) * 0.18).max(1.0);
        (lo - pad, hi + pad)
    };

    let (y_min, y_max) = if let Some(arr) = b.get("yrange").and_then(Value::as_array) {
        if arr.len() == 2 {
            let a = num(&arr[0]).ok_or_else(|| err("'yrange' debe ser [min, max]"))?;
            let b_v = num(&arr[1]).ok_or_else(|| err("'yrange' debe ser [min, max]"))?;
            if b_v <= a {
                return Err(err("'yrange' necesita min < max"));
            }
            (a, b_v)
        } else {
            return Err(err("'yrange' debe ser [min, max]"));
        }
    } else if ys.is_empty() {
        (-4.0, 4.0)
    } else {
        let lo = ys.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = ys.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let pad = ((hi - lo) * 0.18).max(1.0);
        (lo - pad, hi + pad)
    };

    // Escala isotrópica (1:1) para que circunferencias y ángulos rectos no se deformen
    let top = encabezado(c, b, "");
    let ox = 24.0;
    let oy = top + 14.0;
    let sx = ANCHO_LIENZO / (x_max - x_min).max(1e-6);
    let sy = ALTO_LIENZO / (y_max - y_min).max(1e-6);
    let esc = sx.min(sy);
    let w_uso = (x_max - x_min) * esc;
    let h_uso = (y_max - y_min) * esc;
    let x_off = ox + (ANCHO_LIENZO - w_uso) * 0.5;
    let y_off = oy + (ALTO_LIENZO - h_uso) * 0.5;

    let px = |x: f64| x_off + (x - x_min) * esc;
    let py = |y: f64| y_off + (y_max - y) * esc;

    let col_main = c.pal.stroke_main.to_string();
    let col_sub = c.pal.stroke_sub.to_string();
    let col_muted = c.pal.stroke_muted.to_string();
    let col_acc = c.pal.accent_primary.to_string();

    if mostrar_grilla {
        let xi0 = x_min.ceil() as i64;
        let xi1 = x_max.floor() as i64;
        for xi in xi0..=xi1 {
            let x = px(xi as f64);
            c.add(format!(
                r#"<line x1="{x:.1}" y1="{y_off:.1}" x2="{x:.1}" y2="{:.1}" stroke="{col_muted}" stroke-width="0.6" stroke-opacity="0.35"/>"#,
                y_off + h_uso
            ));
        }
        let yi0 = y_min.ceil() as i64;
        let yi1 = y_max.floor() as i64;
        for yi in yi0..=yi1 {
            let y = py(yi as f64);
            c.add(format!(
                r#"<line x1="{x_off:.1}" y1="{y:.1}" x2="{:.1}" y2="{y:.1}" stroke="{col_muted}" stroke-width="0.6" stroke-opacity="0.35"/>"#,
                x_off + w_uso
            ));
        }
    }

    if mostrar_ejes {
        if y_min <= 0.0 && y_max >= 0.0 {
            let y0 = py(0.0);
            c.add(format!(
                r#"<line x1="{x_off:.1}" y1="{y0:.1}" x2="{:.1}" y2="{y0:.1}" stroke="{col_muted}" stroke-width="1.2"/>"#,
                x_off + w_uso
            ));
        }
        if x_min <= 0.0 && x_max >= 0.0 {
            let x0 = px(0.0);
            c.add(format!(
                r#"<line x1="{x0:.1}" y1="{y_off:.1}" x2="{x0:.1}" y2="{:.1}" stroke="{col_muted}" stroke-width="1.2"/>"#,
                y_off + h_uso
            ));
        }
    }

    // Polígonos
    if let Some(polys) = b.get("polygons").and_then(Value::as_array) {
        for item in polys {
            let Some(obj) = item.as_object() else {
                return Err(err("cada elemento de 'polygons' debe ser un objeto"));
            };
            let Some(verts) = obj.get("vertices").and_then(Value::as_array) else {
                return Err(err("polígono sin lista 'vertices'"));
            };
            let mut pts = Vec::with_capacity(verts.len());
            for v in verts {
                let (vx, vy) = resolver_punto(&mapa, v, "polygons.vertices")?;
                pts.push((px(vx), py(vy)));
            }
            if pts.len() >= 3 {
                let pstr: String = pts
                    .iter()
                    .map(|(x, y)| format!("{x:.1},{y:.1}"))
                    .collect::<Vec<_>>()
                    .join(" ");
                let fill = if obj.get("fill").and_then(Value::as_bool).unwrap_or(true) {
                    format!(r#"fill="{col_acc}" fill-opacity="0.12""#)
                } else {
                    r#"fill="none""#.to_string()
                };
                c.add(format!(
                    r#"<polygon points="{pstr}" {fill} stroke="{col_main}" stroke-width="1.8"/>"#
                ));
                if let Some(etiq) = obj.get("label").map(valor_str).filter(|s| !s.is_empty()) {
                    if !en_blanco {
                        let cx = pts.iter().map(|p| p.0).sum::<f64>() / pts.len() as f64;
                        let cy = pts.iter().map(|p| p.1).sum::<f64>() / pts.len() as f64;
                        c.t(cx, cy + 4.0, &etiq, 11.0, 600, "textSub", "middle", SANS);
                    }
                }
            }
        }
    }

    // Circunferencias
    if let Some(circs) = b.get("circles").and_then(Value::as_array) {
        for item in circs {
            let Some(obj) = item.as_object() else {
                return Err(err("cada elemento de 'circles' debe ser un objeto"));
            };
            let (cx, cy) = resolver_punto(
                &mapa,
                obj.get("center")
                    .ok_or_else(|| err("circunferencia sin 'center'"))?,
                "circles.center",
            )?;
            let r = if let Some(rv) = obj.get("radius").and_then(num) {
                if rv <= 0.0 {
                    return Err(err("'circles.radius' debe ser positivo"));
                }
                rv
            } else if let Some(tv) = obj.get("through") {
                let (tx, ty) = resolver_punto(&mapa, tv, "circles.through")?;
                let d = (tx - cx).hypot(ty - cy);
                if d <= 1e-9 {
                    return Err(err("'circles.through' coincide con 'center'"));
                }
                d
            } else {
                return Err(err("circunferencia necesita 'radius' o 'through'"));
            };
            let r_px = r * esc;
            let dash = if obj.get("dashed").and_then(Value::as_bool).unwrap_or(false) {
                r#" stroke-dasharray="5 3""#
            } else {
                ""
            };
            c.add(format!(
                r#"<circle cx="{:.1}" cy="{:.1}" r="{r_px:.1}" fill="none" stroke="{col_acc}" stroke-width="1.7"{dash}/>"#,
                px(cx),
                py(cy)
            ));
            if let Some(etiq) = obj.get("label").map(valor_str).filter(|s| !s.is_empty()) {
                if !en_blanco {
                    c.t(
                        px(cx) + r_px * 0.72,
                        py(cy) - r_px * 0.72,
                        &etiq,
                        10.5,
                        600,
                        "textSub",
                        "start",
                        SANS,
                    );
                }
            }
        }
    }

    // Rectas infinitas (extendidas al borde del cuadro)
    if let Some(lines) = b.get("lines").and_then(Value::as_array) {
        for item in lines {
            let Some(obj) = item.as_object() else {
                return Err(err("cada elemento de 'lines' debe ser un objeto"));
            };
            let (x1, y1) = resolver_punto(
                &mapa,
                obj.get("from").ok_or_else(|| err("recta sin 'from'"))?,
                "lines.from",
            )?;
            let (x2, y2) = resolver_punto(
                &mapa,
                obj.get("to").ok_or_else(|| err("recta sin 'to'"))?,
                "lines.to",
            )?;
            let dx = x2 - x1;
            let dy = y2 - y1;
            let len = dx.hypot(dy);
            if len < 1e-9 {
                continue;
            }
            let ext = (x_max - x_min).hypot(y_max - y_min);
            let ux = dx / len;
            let uy = dy / len;
            let p_a = (px(x1 - ux * ext), py(y1 - uy * ext));
            let p_b = (px(x2 + ux * ext), py(y2 + uy * ext));
            let dash = if obj.get("dashed").and_then(Value::as_bool).unwrap_or(false) {
                r#" stroke-dasharray="6 4""#
            } else {
                ""
            };
            c.add(format!(
                r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{col_sub}" stroke-width="1.4"{dash}/>"#,
                p_a.0.clamp(x_off, x_off + w_uso),
                p_a.1.clamp(y_off, y_off + h_uso),
                p_b.0.clamp(x_off, x_off + w_uso),
                p_b.1.clamp(y_off, y_off + h_uso),
            ));
        }
    }

    // Segmentos con marcas de congruencia opcionales
    if let Some(segs) = b.get("segments").and_then(Value::as_array) {
        for item in segs {
            let Some(obj) = item.as_object() else {
                return Err(err("cada elemento de 'segments' debe ser un objeto"));
            };
            let (x1, y1) = resolver_punto(
                &mapa,
                obj.get("from").ok_or_else(|| err("segmento sin 'from'"))?,
                "segments.from",
            )?;
            let (x2, y2) = resolver_punto(
                &mapa,
                obj.get("to").ok_or_else(|| err("segmento sin 'to'"))?,
                "segments.to",
            )?;
            let p1 = (px(x1), py(y1));
            let p2 = (px(x2), py(y2));
            let dash = if obj.get("dashed").and_then(Value::as_bool).unwrap_or(false) {
                r#" stroke-dasharray="5 3""#
            } else {
                ""
            };
            c.add(format!(
                r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{col_main}" stroke-width="1.9"{dash}/>"#,
                p1.0, p1.1, p2.0, p2.1
            ));
            let ticks = obj
                .get("ticks")
                .and_then(num)
                .map_or(0usize, |n| n.round() as usize);
            dibujar_marcas_congruencia(c, p1, p2, ticks, &col_acc);
            if let Some(etiq) = obj.get("label").map(valor_str).filter(|s| !s.is_empty()) {
                if !en_blanco {
                    let mx = 0.5 * (p1.0 + p2.0);
                    let my = 0.5 * (p1.1 + p2.1) - 8.0;
                    c.t(mx, my, &etiq, 10.0, 600, "textMain", "middle", MONO);
                }
            }
        }
    }

    // Ángulos (arco o marca de ángulo recto)
    if let Some(angs) = b.get("angles").and_then(Value::as_array) {
        for item in angs {
            let Some(obj) = item.as_object() else {
                return Err(err("cada elemento de 'angles' debe ser un objeto"));
            };
            let (vx, vy) = resolver_punto(
                &mapa,
                obj.get("vertex")
                    .ok_or_else(|| err("ángulo sin 'vertex'"))?,
                "angles.vertex",
            )?;
            let (ax, ay) = resolver_punto(
                &mapa,
                obj.get("from").ok_or_else(|| err("ángulo sin 'from'"))?,
                "angles.from",
            )?;
            let (bx, by) = resolver_punto(
                &mapa,
                obj.get("to").ok_or_else(|| err("ángulo sin 'to'"))?,
                "angles.to",
            )?;
            let pv = (px(vx), py(vy));
            let pa = (px(ax), py(ay));
            let pb = (px(bx), py(by));
            let va = (pa.0 - pv.0, pa.1 - pv.1);
            let vb = (pb.0 - pv.0, pb.1 - pv.1);
            let la = va.0.hypot(va.1).max(1e-6);
            let lb = vb.0.hypot(vb.1).max(1e-6);
            let ua = (va.0 / la, va.1 / la);
            let ub = (vb.0 / lb, vb.1 / lb);
            let recto = obj.get("right").and_then(Value::as_bool).unwrap_or(false);
            if recto {
                let s = 12.0;
                let p1 = (pv.0 + ua.0 * s, pv.1 + ua.1 * s);
                let p2 = (pv.0 + (ua.0 + ub.0) * s, pv.1 + (ua.1 + ub.1) * s);
                let p3 = (pv.0 + ub.0 * s, pv.1 + ub.1 * s);
                c.add(format!(
                    r#"<path d="M {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1}" fill="none" stroke="{col_acc}" stroke-width="1.5"/>"#,
                    p1.0, p1.1, p2.0, p2.1, p3.0, p3.1
                ));
            } else {
                let r = 20.0;
                let p1 = (pv.0 + ua.0 * r, pv.1 + ua.1 * r);
                let p2 = (pv.0 + ub.0 * r, pv.1 + ub.1 * r);
                let cross = ua.0 * ub.1 - ua.1 * ub.0;
                let sweep = if cross >= 0.0 { 1 } else { 0 };
                c.add(format!(
                    r#"<path d="M {:.1} {:.1} A {r:.1} {r:.1} 0 0 {sweep} {:.1} {:.1}" fill="none" stroke="{col_acc}" stroke-width="1.5"/>"#,
                    p1.0, p1.1, p2.0, p2.1
                ));
            }
            if let Some(etiq) = obj.get("label").map(valor_str).filter(|s| !s.is_empty()) {
                if !en_blanco {
                    let bis = (ua.0 + ub.0, ua.1 + ub.1);
                    let lbis = bis.0.hypot(bis.1).max(1e-6);
                    let lx = pv.0 + bis.0 / lbis * 30.0;
                    let ly = pv.1 + bis.1 / lbis * 30.0 + 3.5;
                    c.t(lx, ly, &etiq, 10.0, 700, "textSub", "middle", SANS);
                }
            }
        }
    }

    // Puntos encima de todo
    for p in &puntos {
        let (x, y) = (px(p.x), py(p.y));
        c.add(format!(
            r#"<circle cx="{x:.1}" cy="{y:.1}" r="3.8" fill="{col_main}" stroke="{}" stroke-width="1.2"/>"#,
            c.pal.background
        ));
        if !p.etiqueta.is_empty() && !en_blanco {
            c.t(
                x + 7.0,
                y - 6.0,
                &p.etiqueta,
                11.0,
                700,
                "textMain",
                "start",
                SANS,
            );
        }
    }

    Ok((ox * 2.0 + ANCHO_LIENZO, oy + ALTO_LIENZO + 18.0))
}
