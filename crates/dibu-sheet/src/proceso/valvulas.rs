//! Trazado de válvulas y actuadores.

use super::*;

// --------------------------------------------------------------------------- símbolos

pub(super) struct Pluma {
    pub(super) trazo: String,
    pub(super) fondo: String,
}

impl Pluma {
    pub(super) fn de(c: &Lienzo, ancho: f64) -> Self {
        Self {
            trazo: format!(
                r#"stroke="{}" stroke-width="{}""#,
                c.pal.stroke_main,
                fmt_num_clean(ancho)
            ),
            fondo: c.pal.background.to_string(),
        }
    }
}

pub(super) fn camino(c: &mut Lienzo, d: &str, relleno: &str, p: &Pluma) {
    c.add(format!(r#"<path d="{d}" fill="{relleno}" {}/>"#, p.trazo));
}

pub(super) fn circulo(c: &mut Lienzo, x: f64, y: f64, r: f64, p: &Pluma) {
    c.add(format!(
        r#"<circle cx="{x:.1}" cy="{y:.1}" r="{r:.1}" fill="{}" {}/>"#,
        p.fondo, p.trazo
    ));
}

/// Una válvula de dos vías horizontal (moño), centrada en (x, y), de ancho 2a.
pub(super) fn monio(c: &mut Lienzo, x: f64, y: f64, a: f64, b: f64, p: &Pluma) {
    camino(
        c,
        &format!(
            "M {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} Z",
            x - a,
            y - b,
            x - a,
            y + b,
            x + a,
            y - b,
            x + a,
            y + b
        ),
        &p.fondo,
        p,
    );
}

pub(super) fn dibujar_actuador(c: &mut Lienzo, e: &Equipo, a: f64, p: &Pluma) {
    let (x, y) = (e.x, e.y);
    let act = e
        .datos
        .get("actuator")
        .map(texto_plano)
        .unwrap_or_else(|| match e.kind {
            "motor_valve" => "motor".into(),
            "solenoid_valve" => "solenoid".into(),
            "control_valve" => "diaphragm".into(),
            _ => String::new(),
        });
    if act.is_empty() {
        return;
    }
    let (ax, ay, bx, by) = if e.vertical {
        (x, y, x + a * 1.6, y)
    } else {
        (x, y, x, y - a * 1.6)
    };
    camino(
        c,
        &format!("M {ax:.1} {ay:.1} L {bx:.1} {by:.1}"),
        "none",
        p,
    );
    match act.as_str() {
        "motor" => {
            let r = a * 0.65;
            let (cx, cy) = if e.vertical {
                (bx + r, by)
            } else {
                (bx, by - r)
            };
            circulo(c, cx, cy, r, p);
            c.t(
                cx,
                cy + r * 0.4,
                "M",
                r * 1.15,
                700,
                "textMain",
                "middle",
                SANS,
            );
        }
        "solenoid" => {
            let s = a * 1.1;
            let (rx, ry) = if e.vertical {
                (bx, by - s / 2.0)
            } else {
                (bx - s / 2.0, by - s)
            };
            c.add(format!(
                r#"<rect x="{rx:.1}" y="{ry:.1}" width="{s:.1}" height="{s:.1}" fill="{}" {}/>"#,
                p.fondo, p.trazo
            ));
            c.t(
                rx + s / 2.0,
                ry + s * 0.72,
                "S",
                s * 0.62,
                700,
                "textMain",
                "middle",
                SANS,
            );
        }
        "piston" => {
            let w_p = a * 1.2;
            let h_p = a * 0.9;
            let (rx, ry) = if e.vertical {
                (bx, by - w_p / 2.0)
            } else {
                (bx - w_p / 2.0, by - h_p)
            };
            let (rw, rh) = if e.vertical { (h_p, w_p) } else { (w_p, h_p) };
            c.add(format!(
                r#"<rect x="{rx:.1}" y="{ry:.1}" width="{rw:.1}" height="{rh:.1}" fill="{}" {}/>"#,
                p.fondo, p.trazo
            ));
            if e.vertical {
                camino(
                    c,
                    &format!(
                        "M {:.1} {ry:.1} L {:.1} {:.1}",
                        rx + rw * 0.5,
                        rx + rw * 0.5,
                        ry + rh
                    ),
                    "none",
                    p,
                );
            } else {
                camino(
                    c,
                    &format!(
                        "M {rx:.1} {:.1} L {:.1} {:.1}",
                        ry + rh * 0.5,
                        rx + rw,
                        ry + rh * 0.5
                    ),
                    "none",
                    p,
                );
            }
        }
        "manual" => {
            let hw = a * 0.9;
            if e.vertical {
                camino(
                    c,
                    &format!("M {bx:.1} {:.1} L {bx:.1} {:.1}", by - hw, by + hw),
                    "none",
                    p,
                );
            } else {
                camino(
                    c,
                    &format!("M {:.1} {by:.1} L {:.1} {by:.1}", bx - hw, bx + hw),
                    "none",
                    p,
                );
            }
        }
        _ => {
            // diaphragm (por defecto)
            let d = if e.vertical {
                format!(
                    "M {bx:.1} {:.1} A {:.1} {:.1} 0 0 1 {bx:.1} {:.1} Z",
                    by - a * 0.8,
                    a * 0.6,
                    a * 0.8,
                    by + a * 0.8
                )
            } else {
                format!(
                    "M {:.1} {by:.1} A {:.1} {:.1} 0 0 1 {:.1} {by:.1} Z",
                    bx - a * 0.8,
                    a * 0.8,
                    a * 0.6,
                    bx + a * 0.8
                )
            };
            camino(c, &d, &p.fondo, p);
        }
    }
}

pub(super) fn dibujar_valvula(c: &mut Lienzo, e: &Equipo, p: &Pluma) {
    let (x, y) = (e.x, e.y);
    let largo = if e.vertical { e.h } else { e.w };
    let a = largo / 2.0;
    let b = a * 0.6;
    if e.kind == "safety_valve" {
        // Válvula de alivio: entra por abajo, sale a la derecha (o izquierda si direction: left), con el resorte arriba.
        let izq_out = e.datos.get("direction").map(texto_plano).as_deref() == Some("left");
        let dir = if izq_out { -1.0 } else { 1.0 };
        let s = e.w.max(e.h) / 2.0;
        camino(
            c,
            &format!(
                "M {:.1} {:.1} L {:.1} {:.1} L {x:.1} {y:.1} Z",
                x - s * 0.55,
                y + s,
                x + s * 0.55,
                y + s
            ),
            &p.fondo,
            p,
        );
        camino(
            c,
            &format!(
                "M {:.1} {:.1} L {:.1} {:.1} L {x:.1} {y:.1} Z",
                x + dir * s,
                y - s * 0.55,
                x + dir * s,
                y + s * 0.55
            ),
            &p.fondo,
            p,
        );
        let mut d = format!("M {x:.1} {y:.1} L {x:.1} {:.1}", y - s * 0.4);
        for k in 0..4 {
            let lado = if k % 2 == 0 { -1.0 } else { 1.0 };
            d.push_str(&format!(
                " L {:.1} {:.1}",
                x + lado * s * 0.3,
                y - s * 0.5 - k as f64 * s * 0.18
            ));
        }
        d.push_str(&format!(" L {x:.1} {:.1}", y - s * 1.3));
        camino(c, &d, "none", p);
        return;
    }
    if e.kind == "three_way_valve" {
        let s = e.w.max(e.h) / 2.0;
        let sb = s * 0.55;
        // Izquierda, derecha y abajo hacia el centro.
        camino(
            c,
            &format!(
                "M {:.1} {:.1} L {:.1} {:.1} L {x:.1} {y:.1} Z M {:.1} {:.1} L {:.1} {:.1} L {x:.1} {y:.1} Z M {:.1} {:.1} L {:.1} {:.1} L {x:.1} {y:.1} Z",
                x - s, y - sb, x - s, y + sb,
                x + s, y - sb, x + s, y + sb,
                x - sb, y + s, x + sb, y + s
            ),
            &p.fondo,
            p,
        );
        dibujar_actuador(c, e, s, p);
    } else {
        let giro = if e.vertical {
            format!(r#"<g transform="rotate(90 {x:.1} {y:.1})">"#)
        } else {
            String::new()
        };
        if e.vertical {
            c.add(giro);
        }
        monio(c, x, y, a, b, p);
        match e.kind {
            "globe_valve" => c.add(format!(
                r#"<circle cx="{x:.1}" cy="{y:.1}" r="{:.1}" fill="{}"/>"#,
                b * 0.35,
                c.pal.stroke_main
            )),
            "ball_valve" => circulo(c, x, y, b * 0.5, p),
            "butterfly_valve" => {
                camino(
                    c,
                    &format!("M {x:.1} {:.1} L {x:.1} {:.1}", y - b, y + b),
                    "none",
                    p,
                );
                c.add(format!(
                    r#"<circle cx="{x:.1}" cy="{y:.1}" r="{:.1}" fill="{}"/>"#,
                    b * 0.25,
                    c.pal.stroke_main
                ));
            }
            "check_valve" => {
                // La mitad de entrada rellena: el flujo va hacia la derecha.
                let negro = c.pal.stroke_main.to_string();
                camino(
                    c,
                    &format!(
                        "M {:.1} {:.1} L {:.1} {:.1} L {x:.1} {y:.1} Z",
                        x - a,
                        y - b,
                        x - a,
                        y + b
                    ),
                    &negro,
                    p,
                );
            }
            _ => {}
        }
        if e.vertical {
            c.add("</g>");
        }
        dibujar_actuador(c, e, a, p);
    }
    let mut extras: Vec<String> = Vec::new();
    if let Some(falla) = e.datos.get("fail").map(texto_plano) {
        let t = match falla.as_str() {
            "open" => "FO",
            "closed" => "FC",
            "last" => "FL",
            otro => otro,
        };
        extras.push(t.to_string());
    }
    if let Some(norm) = e.datos.get("normal").map(texto_plano) {
        let lower = norm.to_ascii_lowercase();
        let t = match lower.as_str() {
            "nc" => "NC",
            "no" => "NO",
            "lo" => "LO",
            "lc" => "LC",
            otro => otro,
        };
        extras.push(t.to_uppercase());
    }
    if !extras.is_empty() {
        let texto = extras.join(" / ");
        let (tx, ty) = if e.vertical {
            (x - a - 3.0, y + a + 10.0)
        } else if e.kind == "three_way_valve" {
            (x + a + 4.0, y + a + 8.0)
        } else {
            (x, y + b + 10.0)
        };
        c.t(tx, ty, &texto, 8.0, 700, "textSub", "middle", SANS);
    }
}
