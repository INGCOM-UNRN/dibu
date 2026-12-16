//! Vectores y transformaciones lineales en 2D (`vector_2d`): suma, resta, producto escalar,
//! proyección y transformaciones matriciales (rotación, escala, reflexión) sobre grilla cartesiana.

use dibu_core::lectura::*;
use dibu_core::tabla::*;
use dibu_core::{
    bool_opt, encabezado, valor_str, Bloque, ErrorDiagrama, Lienzo, Punto, MONO, SANS,
};
use serde_json::Value;

const ANCHO_PLOT: f64 = 380.0;
const ALTO_PLOT: f64 = 320.0;

#[derive(Clone, Debug)]
struct Vec2 {
    etiqueta: String,
    dx: f64,
    dy: f64,
    origen: Punto,
}

fn leer_matriz_transform(v: &Value) -> Result<[[f64; 2]; 2], ErrorDiagrama> {
    let Some(obj) = v.as_object() else {
        return Err(err(
            "'transform' debe ser un objeto ({rotate}, {scale}, {reflect} o {matrix})",
        ));
    };
    if let Some(deg) = obj.get("rotate").and_then(num) {
        let rad = deg.to_radians();
        let (s, c) = rad.sin_cos();
        return Ok([[c, -s], [s, c]]);
    }
    if let Some(sv) = obj.get("scale") {
        if let Some(k) = num(sv) {
            return Ok([[k, 0.0], [0.0, k]]);
        }
        if let Some(arr) = sv.as_array() {
            if arr.len() == 2 {
                let sx = num(&arr[0]).ok_or_else(|| err("'scale[0]' debe ser numérico"))?;
                let sy = num(&arr[1]).ok_or_else(|| err("'scale[1]' debe ser numérico"))?;
                return Ok([[sx, 0.0], [0.0, sy]]);
            }
        }
        return Err(err("'scale' debe ser un número o [sx, sy]"));
    }
    if let Some(rv) = obj.get("reflect").and_then(Value::as_str) {
        return match rv.trim().to_ascii_lowercase().as_str() {
            "x" => Ok([[1.0, 0.0], [0.0, -1.0]]),
            "y" => Ok([[-1.0, 0.0], [0.0, 1.0]]),
            "origin" | "origen" => Ok([[-1.0, 0.0], [0.0, -1.0]]),
            "y=x" => Ok([[0.0, 1.0], [1.0, 0.0]]),
            otro => Err(err(format!(
                "'reflect' inválido: '{otro}' (valores: x, y, origin, y=x)"
            ))),
        };
    }
    if let Some(mv) = obj.get("matrix").and_then(Value::as_array) {
        if mv.len() == 2 {
            let r0 = mv[0]
                .as_array()
                .ok_or_else(|| err("'matrix' debe ser [[a, b], [c, d]]"))?;
            let r1 = mv[1]
                .as_array()
                .ok_or_else(|| err("'matrix' debe ser [[a, b], [c, d]]"))?;
            if r0.len() == 2 && r1.len() == 2 {
                let a = num(&r0[0]).ok_or_else(|| err("matrix[0][0] no numérico"))?;
                let b = num(&r0[1]).ok_or_else(|| err("matrix[0][1] no numérico"))?;
                let c = num(&r1[0]).ok_or_else(|| err("matrix[1][0] no numérico"))?;
                let d = num(&r1[1]).ok_or_else(|| err("matrix[1][1] no numérico"))?;
                return Ok([[a, b], [c, d]]);
            }
        }
        return Err(err("'matrix' debe ser [[a, b], [c, d]]"));
    }
    Err(err(
        "'transform' requiere 'rotate', 'scale', 'reflect' o 'matrix'",
    ))
}

fn aplicar_mat(m: [[f64; 2]; 2], x: f64, y: f64) -> Punto {
    (m[0][0] * x + m[0][1] * y, m[1][0] * x + m[1][1] * y)
}

#[allow(clippy::too_many_arguments)]
fn dibujar_flecha_vec(
    c: &mut Lienzo,
    p1: Punto,
    p2: Punto,
    color: &str,
    grosor: f64,
    dash: &str,
    etiqueta: &str,
    en_blanco: bool,
) {
    let dx = p2.0 - p1.0;
    let dy = p2.1 - p1.1;
    let len = dx.hypot(dy);
    if len < 1.0 {
        return;
    }
    let ux = dx / len;
    let uy = dy / len;
    let px = -uy;
    let py = ux;
    let d_attr = if dash.is_empty() {
        String::new()
    } else {
        format!(r#" stroke-dasharray="{dash}""#)
    };
    c.add(format!(
        r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{color}" stroke-width="{grosor}"{d_attr}/>"#,
        p1.0,
        p1.1,
        p2.0 - ux * 6.0,
        p2.1 - uy * 6.0,
    ));
    let ax = p2.0 - ux * 9.0 + px * 4.2;
    let ay = p2.1 - uy * 9.0 + py * 4.2;
    let bx = p2.0 - ux * 9.0 - px * 4.2;
    let by = p2.1 - uy * 9.0 - py * 4.2;
    c.add(format!(
        r#"<polygon points="{:.1},{:.1} {ax:.1},{ay:.1} {bx:.1},{by:.1}" fill="{color}"/>"#,
        p2.0, p2.1
    ));
    if !etiqueta.is_empty() && !en_blanco {
        let lx = 0.5 * (p1.0 + p2.0) + px * 11.0;
        let ly = 0.5 * (p1.1 + p2.1) + py * 11.0;
        let fam = c.resolver_fuente(SANS).to_string();
        let sz = c.font_size(10.5);
        c.add(format!(
            r#"<text x="{lx:.1}" y="{ly:.1}" text-anchor="middle" font-family="{}" font-size="{sz}" font-weight="700" fill="{color}">{}</text>"#,
            dibu_core::esc(&fam),
            dibu_core::esc(etiqueta),
        ));
    }
}

/// Renderiza el diagrama `vector_2d`.
pub fn render_vector_2d(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let Some(arr) = b.get("vectors").and_then(Value::as_array) else {
        return Err(err("'vectors' es obligatorio y debe ser una lista"));
    };
    if arr.is_empty() || arr.len() > 16 {
        return Err(err("'vectors' requiere entre 1 y 16 vectores"));
    }

    let mut vecs = Vec::with_capacity(arr.len());
    for (i, item) in arr.iter().enumerate() {
        let Some(obj) = item.as_object() else {
            return Err(err("cada vector debe ser un objeto {x, y, label?}"));
        };
        let dx = obj
            .get("x")
            .and_then(num)
            .ok_or_else(|| err("vector sin 'x' numérico"))?;
        let dy = obj
            .get("y")
            .and_then(num)
            .ok_or_else(|| err("vector sin 'y' numérico"))?;
        let origen = if let Some(fv) = obj.get("from").and_then(Value::as_array) {
            if fv.len() != 2 {
                return Err(err("'from' debe ser [x0, y0]"));
            }
            (
                num(&fv[0]).ok_or_else(|| err("'from[0]' debe ser numérico"))?,
                num(&fv[1]).ok_or_else(|| err("'from[1]' debe ser numérico"))?,
            )
        } else {
            (0.0, 0.0)
        };
        let etiqueta = obj
            .get("label")
            .map(valor_str)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| format!("v{}", i + 1));
        vecs.push(Vec2 {
            etiqueta,
            dx,
            dy,
            origen,
        });
    }

    let mostrar_suma = bool_opt(b, "sum", false);
    let mostrar_resta = bool_opt(b, "diff", false);
    let mostrar_dot = bool_opt(b, "dot", false);
    let mostrar_proy = bool_opt(b, "projection", false);
    let mostrar_tabla = bool_opt(b, "table", true);
    let en_blanco = bool_opt(b, "blank", false);
    let matriz = match b.get("transform") {
        None | Some(Value::Null) => None,
        Some(v) => Some(leer_matriz_transform(v)?),
    };

    // Calcular vectores derivados
    let suma = if mostrar_suma {
        Some((
            vecs.iter().map(|v| v.dx).sum::<f64>(),
            vecs.iter().map(|v| v.dy).sum::<f64>(),
        ))
    } else {
        None
    };
    let resta = if mostrar_resta && vecs.len() >= 2 {
        Some((vecs[0].dx - vecs[1].dx, vecs[0].dy - vecs[1].dy))
    } else {
        None
    };
    let proy = if mostrar_proy && vecs.len() >= 2 {
        let d2 = vecs[1].dx * vecs[1].dx + vecs[1].dy * vecs[1].dy;
        if d2 > 1e-12 {
            let k = (vecs[0].dx * vecs[1].dx + vecs[0].dy * vecs[1].dy) / d2;
            Some((k * vecs[1].dx, k * vecs[1].dy))
        } else {
            None
        }
    } else {
        None
    };
    let transformados: Vec<(String, Punto)> = match matriz {
        Some(m) => vecs
            .iter()
            .map(|v| (format!("T({})", v.etiqueta), aplicar_mat(m, v.dx, v.dy)))
            .collect(),
        None => Vec::new(),
    };

    // Rango isotrópico
    let mut xs = vec![0.0];
    let mut ys = vec![0.0];
    for v in &vecs {
        xs.push(v.origen.0);
        xs.push(v.origen.0 + v.dx);
        ys.push(v.origen.1);
        ys.push(v.origen.1 + v.dy);
    }
    if let Some((sx, sy)) = suma {
        xs.push(sx);
        ys.push(sy);
    }
    if let Some((rx, ry)) = resta {
        xs.push(rx);
        ys.push(ry);
    }
    if let Some((px_v, py_v)) = proy {
        xs.push(px_v);
        ys.push(py_v);
    }
    for (_, (tx, ty)) in &transformados {
        xs.push(*tx);
        ys.push(*ty);
    }

    let x_lo = xs.iter().copied().fold(f64::INFINITY, f64::min).floor() - 1.0;
    let x_hi = xs.iter().copied().fold(f64::NEG_INFINITY, f64::max).ceil() + 1.0;
    let y_lo = ys.iter().copied().fold(f64::INFINITY, f64::min).floor() - 1.0;
    let y_hi = ys.iter().copied().fold(f64::NEG_INFINITY, f64::max).ceil() + 1.0;

    let top = encabezado(c, b, "");
    let ox = 28.0;
    let oy = top + 12.0;
    let esc = (ANCHO_PLOT / (x_hi - x_lo).max(1.0)).min(ALTO_PLOT / (y_hi - y_lo).max(1.0));
    let w_uso = (x_hi - x_lo) * esc;
    let h_uso = (y_hi - y_lo) * esc;
    let x_off = ox + (ANCHO_PLOT - w_uso) * 0.5;
    let y_off = oy + (ALTO_PLOT - h_uso) * 0.5;
    let px = |x: f64| x_off + (x - x_lo) * esc;
    let py = |y: f64| y_off + (y_hi - y) * esc;

    let col_main = c.pal.stroke_main.to_string();
    let col_sub = c.pal.stroke_sub.to_string();
    let col_muted = c.pal.stroke_muted.to_string();
    let col_acc = c.pal.accent_primary.to_string();

    // Grilla y ejes
    for xi in (x_lo as i64)..=(x_hi as i64) {
        let x = px(xi as f64);
        c.add(format!(
            r#"<line x1="{x:.1}" y1="{y_off:.1}" x2="{x:.1}" y2="{:.1}" stroke="{col_muted}" stroke-width="0.6" stroke-opacity="0.35"/>"#,
            y_off + h_uso
        ));
    }
    for yi in (y_lo as i64)..=(y_hi as i64) {
        let y = py(yi as f64);
        c.add(format!(
            r#"<line x1="{x_off:.1}" y1="{y:.1}" x2="{:.1}" y2="{y:.1}" stroke="{col_muted}" stroke-width="0.6" stroke-opacity="0.35"/>"#,
            x_off + w_uso
        ));
    }
    let y0 = py(0.0);
    let x0 = px(0.0);
    c.add(format!(
        r#"<line x1="{x_off:.1}" y1="{y0:.1}" x2="{:.1}" y2="{y0:.1}" stroke="{col_main}" stroke-width="1.3"/>"#,
        x_off + w_uso
    ));
    c.add(format!(
        r#"<line x1="{x0:.1}" y1="{y_off:.1}" x2="{x0:.1}" y2="{:.1}" stroke="{col_main}" stroke-width="1.3"/>"#,
        y_off + h_uso
    ));

    // Vectores originales
    let ciclo = [&col_acc, &col_sub, &col_main];
    for (i, v) in vecs.iter().enumerate() {
        let col = ciclo[i % ciclo.len()];
        dibujar_flecha_vec(
            c,
            (px(v.origen.0), py(v.origen.1)),
            (px(v.origen.0 + v.dx), py(v.origen.1 + v.dy)),
            col,
            2.2,
            "",
            &v.etiqueta,
            en_blanco,
        );
    }

    if !en_blanco {
        if let Some((sx, sy)) = suma {
            if vecs.len() == 2 {
                // Paralelogramo auxiliar
                c.add(format!(
                    r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{col_muted}" stroke-width="1.1" stroke-dasharray="4 3"/>"#,
                    px(vecs[0].dx), py(vecs[0].dy), px(sx), py(sy)
                ));
                c.add(format!(
                    r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{col_muted}" stroke-width="1.1" stroke-dasharray="4 3"/>"#,
                    px(vecs[1].dx), py(vecs[1].dy), px(sx), py(sy)
                ));
            }
            dibujar_flecha_vec(c, (x0, y0), (px(sx), py(sy)), &col_acc, 2.5, "", "Σ", false);
        }
        if let Some((rx, ry)) = resta {
            dibujar_flecha_vec(
                c,
                (x0, y0),
                (px(rx), py(ry)),
                &col_sub,
                2.1,
                "5 3",
                &format!("{}−{}", vecs[0].etiqueta, vecs[1].etiqueta),
                false,
            );
        }
        if let Some((px_v, py_v)) = proy {
            c.add(format!(
                r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{col_muted}" stroke-width="1.2" stroke-dasharray="3 3"/>"#,
                px(vecs[0].dx),
                py(vecs[0].dy),
                px(px_v),
                py(py_v)
            ));
            dibujar_flecha_vec(
                c,
                (x0, y0),
                (px(px_v), py(py_v)),
                &col_acc,
                2.4,
                "",
                "proy",
                false,
            );
        }
        for (etiq, (tx, ty)) in &transformados {
            dibujar_flecha_vec(
                c,
                (x0, y0),
                (px(*tx), py(*ty)),
                &col_acc,
                2.2,
                "6 3",
                etiq,
                false,
            );
        }
    }

    let mut y_fin = oy + ALTO_PLOT + 14.0;
    let mut ancho_total = ox * 2.0 + ANCHO_PLOT;

    if mostrar_dot && vecs.len() >= 2 && !en_blanco {
        let dot = vecs[0].dx * vecs[1].dx + vecs[0].dy * vecs[1].dy;
        let m1 = vecs[0].dx.hypot(vecs[0].dy);
        let m2 = vecs[1].dx.hypot(vecs[1].dy);
        let ang = if m1 > 1e-12 && m2 > 1e-12 {
            (dot / (m1 * m2)).clamp(-1.0, 1.0).acos().to_degrees()
        } else {
            0.0
        };
        let txt = format!(
            "{} · {} = {:.2}   (θ = {:.1}°)",
            vecs[0].etiqueta, vecs[1].etiqueta, dot, ang
        );
        c.t(ox, y_fin + 12.0, &txt, 10.5, 600, "textSub", "start", MONO);
        y_fin += 22.0;
    }

    if mostrar_tabla {
        let mut filas_t: Vec<Vec<Celda>> = vecs
            .iter()
            .map(|v| {
                vec![
                    celda(v.etiqueta.clone()),
                    celda(format!("({:.2}, {:.2})", v.dx, v.dy)),
                    celda(format!("{:.2}", v.dx.hypot(v.dy))),
                ]
            })
            .collect();
        if let Some((sx, sy)) = suma {
            filas_t.push(vec![
                celda("Σ").fuerte(true),
                celda(format!("({sx:.2}, {sy:.2})")).en_blanco(en_blanco),
                celda(format!("{:.2}", sx.hypot(sy))).en_blanco(en_blanco),
            ]);
        }
        for (etiq, (tx, ty)) in &transformados {
            filas_t.push(vec![
                celda(etiq.clone()),
                celda(format!("({tx:.2}, {ty:.2})")).en_blanco(en_blanco),
                celda(format!("{:.2}", tx.hypot(*ty))).en_blanco(en_blanco),
            ]);
        }
        let enc = vec![
            "Vector".to_string(),
            "(x, y)".to_string(),
            "‖v‖".to_string(),
        ];
        let (tw, th) = tabla(
            c,
            ox,
            y_fin + 4.0,
            &enc,
            &filas_t,
            &OpcTabla {
                fila_h: 21.0,
                ..Default::default()
            },
        );
        ancho_total = ancho_total.max(ox + tw + 14.0);
        y_fin += th + 14.0;
    }

    Ok((ancho_total, y_fin))
}
