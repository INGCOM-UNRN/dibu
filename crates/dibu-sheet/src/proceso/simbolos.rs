//! Símbolos de equipos ISO 10628 e instrumentos ISA-5.1.

use super::*;

pub(super) fn trazar_equipo(c: &mut Lienzo, e: &Equipo) -> Result<(), ErrorDiagrama> {
    let p = Pluma::de(c, 1.8);
    let fino = Pluma::de(c, 1.0);
    let (x, y, w, h) = (e.x, e.y, e.w, e.h);
    let (izq, der, arr, aba) = (x - w / 2.0, x + w / 2.0, y - h / 2.0, y + h / 2.0);
    match e.kind {
        "tank" => {
            let abierto = bool_opt(&e.datos, "open", false);
            let techo = if abierto { 0.0 } else { h * 0.12 };
            let d = if abierto {
                format!("M {izq:.1} {arr:.1} L {izq:.1} {aba:.1} L {der:.1} {aba:.1} L {der:.1} {arr:.1}")
            } else {
                format!("M {izq:.1} {:.1} L {izq:.1} {aba:.1} L {der:.1} {aba:.1} L {der:.1} {:.1} L {x:.1} {arr:.1} Z", arr + techo, arr + techo)
            };
            camino(c, &d, &p.fondo, &p);
            nivel(c, e, izq, der, arr + techo, aba)?;
        }
        "vessel" | "reactor" | "column" => {
            let horizontal = w > h;
            let (rx, ry) = if horizontal {
                ((h * 0.25).min(w / 2.0), h / 2.0)
            } else {
                (w / 2.0, (w * 0.25).min(h / 2.0))
            };
            if e.kind == "reactor" && bool_opt(&e.datos, "jacket", false) {
                let m = 6.0;
                c.add(format!(
                    r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{:.1}" ry="{:.1}" fill="{}" {}/>"#,
                    izq - m, y - h * 0.15, w + 2.0 * m, h * 0.65 + m, rx + m, ry + m, p.fondo, fino.trazo
                ));
            }
            c.add(format!(
                r#"<rect x="{izq:.1}" y="{arr:.1}" width="{w:.1}" height="{h:.1}" rx="{rx:.1}" ry="{ry:.1}" fill="{}" {}/>"#,
                p.fondo, p.trazo
            ));
            if e.kind == "column" {
                let (y0, y1) = (arr + ry, aba - ry);
                if bool_opt(&e.datos, "packed", false) {
                    // Dos lechos de relleno.
                    for (a, b) in [(0.12, 0.45), (0.55, 0.88)] {
                        let (ya, yb) = (y0 + (y1 - y0) * a, y0 + (y1 - y0) * b);
                        camino(c, &format!("M {izq:.1} {ya:.1} L {der:.1} {ya:.1} M {izq:.1} {yb:.1} L {der:.1} {yb:.1} M {izq:.1} {ya:.1} L {der:.1} {yb:.1} M {der:.1} {ya:.1} L {izq:.1} {yb:.1}"), "none", &fino);
                    }
                } else {
                    let defecto = ((y1 - y0) / 22.0).clamp(4.0, 30.0) as i64;
                    let n = match e.datos.get("trays") {
                        Some(v) => num_proceso(v, "trays")?.clamp(1.0, 80.0) as i64,
                        None => defecto,
                    };
                    for k in 1..=n {
                        let yk = y0 + k as f64 * (y1 - y0) / (n + 1) as f64;
                        let (xa, xb) = if k % 2 == 0 {
                            (izq, der - w * 0.25)
                        } else {
                            (izq + w * 0.25, der)
                        };
                        camino(
                            c,
                            &format!("M {xa:.1} {yk:.1} L {xb:.1} {yk:.1}"),
                            "none",
                            &fino,
                        );
                    }
                }
            }
            if e.kind == "reactor" && bool_opt(&e.datos, "agitator", true) {
                let r = (w * 0.12).clamp(7.0, 14.0);
                let ym = arr - r - 6.0;
                circulo(c, x, ym, r, &p);
                c.t(
                    x,
                    ym + r * 0.4,
                    "M",
                    r * 1.1,
                    700,
                    "textMain",
                    "middle",
                    SANS,
                );
                camino(
                    c,
                    &format!("M {x:.1} {:.1} L {x:.1} {:.1}", ym + r, y + h * 0.28),
                    "none",
                    &p,
                );
                let (pa, pb) = (w * 0.22, h * 0.06);
                camino(
                    c,
                    &format!(
                        "M {:.1} {:.1} L {:.1} {:.1} M {:.1} {:.1} L {:.1} {:.1}",
                        x - pa,
                        y + h * 0.28 - pb,
                        x + pa,
                        y + h * 0.28 + pb,
                        x - pa,
                        y + h * 0.28 + pb,
                        x + pa,
                        y + h * 0.28 - pb
                    ),
                    "none",
                    &p,
                );
            }
            if e.kind == "vessel" {
                if bool_opt(&e.datos, "boot", false) {
                    let bw = w * 0.22;
                    let bh = h * 0.35;
                    let bx = x + w * 0.28 - bw / 2.0;
                    c.add(format!(
                        r#"<rect x="{bx:.1}" y="{:.1}" width="{bw:.1}" height="{bh:.1}" rx="{:.1}" fill="{}" {}/>"#,
                        aba - 2.0,
                        bw * 0.3,
                        p.fondo,
                        p.trazo
                    ));
                }
                nivel(c, e, izq + rx * 0.3, der - rx * 0.3, arr + ry, aba - ry)?;
            }
        }
        "separator_3phase" => {
            let rx = (h * 0.25).min(w / 2.0);
            let ry = h / 2.0;
            // Bota de agua abajo a la derecha.
            let bw = w * 0.16;
            let bh = h * 0.38;
            let bx = x + w * 0.28 - bw / 2.0;
            c.add(format!(
                r#"<rect x="{bx:.1}" y="{:.1}" width="{bw:.1}" height="{bh:.1}" rx="{:.1}" fill="{}" {}/>"#,
                aba - 2.0,
                bw * 0.3,
                p.fondo,
                p.trazo
            ));
            // Carcasa horizontal.
            c.add(format!(
                r#"<rect x="{izq:.1}" y="{arr:.1}" width="{w:.1}" height="{h:.1}" rx="{rx:.1}" ry="{ry:.1}" fill="{}" {}/>"#,
                p.fondo, p.trazo
            ));
            // Vertedero interno y deflector de entrada.
            let x_weir = x + w * 0.16;
            camino(
                c,
                &format!("M {x_weir:.1} {aba:.1} L {x_weir:.1} {:.1}", y - h * 0.05),
                "none",
                &fino,
            );
            let x_baffle = izq + w * 0.14;
            camino(
                c,
                &format!(
                    "M {x_baffle:.1} {:.1} L {x_baffle:.1} {:.1}",
                    y - h * 0.28,
                    y + h * 0.28
                ),
                "none",
                &fino,
            );
            nivel(
                c,
                e,
                izq + rx * 0.3,
                x_weir - 3.0,
                arr + ry * 0.3,
                aba - 2.0,
            )?;
        }
        "cooling_tower" => {
            // Perfil de torre con ventilador arriba y relleno en cruz.
            let top_in = w * 0.16;
            let neck_y = arr + h * 0.26;
            let basin_y = aba - h * 0.16;
            camino(
                c,
                &format!(
                    "M {:.1} {arr:.1} L {:.1} {arr:.1} L {:.1} {neck_y:.1} L {der:.1} {aba:.1} L {izq:.1} {aba:.1} L {:.1} {neck_y:.1} Z",
                    izq + top_in,
                    der - top_in,
                    der - top_in * 0.5,
                    izq + top_in * 0.5
                ),
                &p.fondo,
                &p,
            );
            // Nivel pileta inferior y relleno en cruz.
            camino(
                c,
                &format!(
                    "M {izq:.1} {basin_y:.1} L {der:.1} {basin_y:.1} M {:.1} {:.1} L {:.1} {:.1} M {:.1} {:.1} L {:.1} {:.1}",
                    izq + w * 0.16, neck_y + h * 0.08, der - w * 0.16, basin_y - h * 0.06,
                    der - w * 0.16, neck_y + h * 0.08, izq + w * 0.16, basin_y - h * 0.06
                ),
                "none",
                &fino,
            );
            // Aspas del ventilador arriba.
            camino(
                c,
                &format!(
                    "M {:.1} {:.1} L {:.1} {:.1}",
                    izq + top_in + 4.0,
                    arr + h * 0.12,
                    der - top_in - 4.0,
                    arr + h * 0.12
                ),
                "none",
                &fino,
            );
        }
        "dryer" | "adsorber" => {
            let (rx, ry) = (w / 2.0, (w * 0.25).min(h / 2.0));
            c.add(format!(
                r#"<rect x="{izq:.1}" y="{arr:.1}" width="{w:.1}" height="{h:.1}" rx="{rx:.1}" ry="{ry:.1}" fill="{}" {}/>"#,
                p.fondo, p.trazo
            ));
            let (y0, y1) = (arr + ry + h * 0.08, aba - ry - h * 0.08);
            c.add(format!(
                r#"<path d="M {izq:.1} {y0:.1} L {der:.1} {y0:.1} M {izq:.1} {y1:.1} L {der:.1} {y1:.1}" {} stroke-dasharray="4 2"/>"#,
                fino.trazo
            ));
            // Malla de lecho adsorbente.
            let ym = (y0 + y1) / 2.0;
            camino(
                c,
                &format!("M {izq:.1} {y0:.1} L {der:.1} {ym:.1} L {izq:.1} {y1:.1} M {der:.1} {y0:.1} L {izq:.1} {ym:.1} L {der:.1} {y1:.1}"),
                "none",
                &fino,
            );
        }
        "flare" => {
            let tw = (w * 0.26).max(6.0);
            let tip_y = arr + h * 0.24;
            // Chimenea vertical.
            camino(
                c,
                &format!(
                    "M {:.1} {aba:.1} L {:.1} {tip_y:.1} L {:.1} {tip_y:.1} L {:.1} {aba:.1} Z",
                    x - tw * 0.65,
                    x - tw * 0.45,
                    x + tw * 0.45,
                    x + tw * 0.65
                ),
                &p.fondo,
                &p,
            );
            // Llama en la punta.
            camino(
                c,
                &format!(
                    "M {:.1} {tip_y:.1} Q {:.1} {:.1} {x:.1} {arr:.1} Q {:.1} {:.1} {:.1} {tip_y:.1}",
                    x - tw * 0.5,
                    x - tw * 0.9,
                    arr + h * 0.12,
                    x + tw * 0.9,
                    arr + h * 0.12,
                    x + tw * 0.5
                ),
                &p.fondo,
                &p,
            );
        }
        "pump" => {
            let r = w / 2.0;
            camino(
                c,
                &format!(
                    "M {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} Z",
                    x - r * 0.75,
                    aba + r * 0.3,
                    x - r * 0.35,
                    y + r * 0.6,
                    x - r * 0.95,
                    aba + r * 0.3
                ),
                "none",
                &p,
            );
            camino(
                c,
                &format!(
                    "M {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} Z",
                    x + r * 0.75,
                    aba + r * 0.3,
                    x + r * 0.35,
                    y + r * 0.6,
                    x + r * 0.95,
                    aba + r * 0.3
                ),
                "none",
                &p,
            );
            circulo(c, x, y, r, &p);
            camino(
                c,
                &format!("M {x:.1} {arr:.1} L {:.1} {arr:.1}", x + w * 0.55),
                "none",
                &p,
            );
            // El rodete: un triángulo que apunta a la descarga.
            camino(
                c,
                &format!(
                    "M {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1}",
                    x - r * 0.5,
                    y - r * 0.6,
                    x + r * 0.7,
                    y,
                    x - r * 0.5,
                    y + r * 0.6
                ),
                "none",
                &fino,
            );
        }
        "compressor" => {
            let r = w / 2.0;
            let sub = e.datos.get("subtype").map(texto_plano).unwrap_or_default();
            match sub.as_str() {
                "reciprocating" => {
                    c.add(format!(
                        r#"<rect x="{izq:.1}" y="{arr:.1}" width="{w:.1}" height="{h:.1}" fill="{}" {}/>"#,
                        p.fondo, p.trazo
                    ));
                    // Pistón y vástago interno.
                    camino(
                        c,
                        &format!(
                            "M {izq:.1} {y:.1} L {:.1} {y:.1} M {:.1} {:.1} L {:.1} {:.1}",
                            x + w * 0.08,
                            x + w * 0.08,
                            arr + h * 0.22,
                            x + w * 0.08,
                            aba - h * 0.22
                        ),
                        "none",
                        &p,
                    );
                }
                "screw" => {
                    circulo(c, x, y, r, &p);
                    circulo(c, x - r * 0.28, y, r * 0.42, &fino);
                    circulo(c, x + r * 0.28, y, r * 0.42, &fino);
                }
                _ => {
                    circulo(c, x, y, r, &p);
                    camino(
                        c,
                        &format!(
                            "M {:.1} {:.1} L {:.1} {:.1} M {:.1} {:.1} L {:.1} {:.1}",
                            x - r * 0.7,
                            y - r * 0.7,
                            x + r * 0.7,
                            y - r * 0.35,
                            x - r * 0.7,
                            y + r * 0.7,
                            x + r * 0.7,
                            y + r * 0.35
                        ),
                        "none",
                        &p,
                    );
                }
            }
        }
        "blower" => {
            let r = w / 2.0;
            circulo(c, x, y, r, &p);
            for k in 0..3 {
                let ang = k as f64 * std::f64::consts::TAU / 3.0 - std::f64::consts::FRAC_PI_2;
                let (cx, cy) = (x + ang.cos() * r * 0.45, y + ang.sin() * r * 0.45);
                c.add(format!(r#"<ellipse cx="{cx:.1}" cy="{cy:.1}" rx="{:.1}" ry="{:.1}" transform="rotate({:.1} {cx:.1} {cy:.1})" fill="none" {}/>"#, r * 0.42, r * 0.16, ang.to_degrees(), fino.trazo));
            }
        }
        "heat_exchanger" => {
            let canal = w * 0.16;
            let rr = h / 2.0;
            if e.datos.get("tubeSide").map(texto_plano).as_deref() == Some("right") {
                camino(c, &format!("M {der:.1} {arr:.1} L {:.1} {arr:.1} A {rr:.1} {rr:.1} 0 0 0 {:.1} {aba:.1} L {der:.1} {aba:.1} Z", izq + rr, izq + rr), &p.fondo, &p);
                camino(
                    c,
                    &format!(
                        "M {:.1} {arr:.1} L {:.1} {aba:.1} M {der:.1} {y:.1} L {:.1} {y:.1}",
                        der - canal,
                        der - canal,
                        der - canal
                    ),
                    "none",
                    &p,
                );
                let (ya, yb) = (y - h * 0.22, y + h * 0.22);
                let xt = izq + rr * 0.9;
                camino(c, &format!("M {:.1} {ya:.1} L {xt:.1} {ya:.1} A {:.1} {:.1} 0 0 0 {xt:.1} {yb:.1} L {:.1} {yb:.1}", der - canal, h * 0.22, h * 0.22, der - canal), "none", &fino);
            } else {
                camino(c, &format!("M {izq:.1} {arr:.1} L {:.1} {arr:.1} A {rr:.1} {rr:.1} 0 0 1 {:.1} {aba:.1} L {izq:.1} {aba:.1} Z", der - rr, der - rr), &p.fondo, &p);
                camino(
                    c,
                    &format!(
                        "M {:.1} {arr:.1} L {:.1} {aba:.1} M {izq:.1} {y:.1} L {:.1} {y:.1}",
                        izq + canal,
                        izq + canal,
                        izq + canal
                    ),
                    "none",
                    &p,
                );
                let (ya, yb) = (y - h * 0.22, y + h * 0.22);
                let xt = der - rr * 0.9;
                camino(c, &format!("M {:.1} {ya:.1} L {xt:.1} {ya:.1} A {:.1} {:.1} 0 0 1 {xt:.1} {yb:.1} L {:.1} {yb:.1}", izq + canal, h * 0.22, h * 0.22, izq + canal), "none", &fino);
            }
        }
        "reboiler" => {
            let estilo = e.datos.get("style").map(texto_plano).unwrap_or_default();
            if estilo == "thermosiphon" {
                let rr = h / 2.0;
                camino(c, &format!("M {izq:.1} {arr:.1} L {:.1} {arr:.1} A {rr:.1} {rr:.1} 0 0 1 {:.1} {aba:.1} L {izq:.1} {aba:.1} Z", der - rr, der - rr), &p.fondo, &p);
                camino(
                    c,
                    &format!(
                        "M {:.1} {y:.1} L {:.1} {y:.1} M {:.1} {:.1} L {:.1} {:.1}",
                        izq + w * 0.18,
                        der - rr * 0.8,
                        izq + w * 0.18,
                        y - h * 0.22,
                        der - rr * 0.8,
                        y - h * 0.22
                    ),
                    "none",
                    &fino,
                );
            } else {
                // Kettle reboiler: cuello angosto a la izquierda expandido a cuerpo mayor con vertedero.
                let cuello_h = h * 0.56;
                let cuello_arr = aba - cuello_h;
                let x_exp = izq + w * 0.24;
                let rr = h * 0.42;
                camino(
                    c,
                    &format!(
                        "M {izq:.1} {cuello_arr:.1} L {x_exp:.1} {cuello_arr:.1} L {:.1} {arr:.1} L {:.1} {arr:.1} A {rr:.1} {rr:.1} 0 0 1 {:.1} {aba:.1} L {izq:.1} {aba:.1} Z",
                        x_exp + w * 0.1,
                        der - rr,
                        der - rr
                    ),
                    &p.fondo,
                    &p,
                );
                // Haz de tubos en U y vertedero.
                let ya = cuello_arr + cuello_h * 0.28;
                let yb = aba - cuello_h * 0.28;
                let xt = der - w * 0.34;
                camino(
                    c,
                    &format!(
                        "M {izq:.1} {ya:.1} L {xt:.1} {ya:.1} A {:.1} {:.1} 0 0 1 {xt:.1} {yb:.1} L {izq:.1} {yb:.1}",
                        (yb - ya) / 2.0,
                        (yb - ya) / 2.0
                    ),
                    "none",
                    &fino,
                );
                let x_weir = der - w * 0.22;
                camino(
                    c,
                    &format!("M {x_weir:.1} {aba:.1} L {x_weir:.1} {:.1}", y - h * 0.05),
                    "none",
                    &fino,
                );
            }
        }
        "exchanger" => {
            let r = w / 2.0;
            circulo(c, x, y, r, &p);
            camino(c, &format!("M {:.1} {y:.1} L {:.1} {y:.1} L {:.1} {:.1} L {:.1} {:.1} L {:.1} {y:.1} L {:.1} {y:.1}", x - r, x - r * 0.5, x - r * 0.25, y - r * 0.45, x + r * 0.25, y + r * 0.45, x + r * 0.5, x + r), "none", &p);
        }
        "air_cooler" => {
            c.add(format!(
                r#"<rect x="{izq:.1}" y="{arr:.1}" width="{w:.1}" height="{h:.1}" fill="{}" {}/>"#,
                p.fondo, p.trazo
            ));
            let n = 6;
            let mut d = format!("M {:.1} {y:.1}", izq + w * 0.06);
            for k in 0..n {
                let xk = izq + w * 0.06 + (k as f64 + 0.5) * w * 0.88 / n as f64;
                let yk = if k % 2 == 0 {
                    arr + h * 0.2
                } else {
                    aba - h * 0.2
                };
                d.push_str(&format!(" L {xk:.1} {yk:.1}"));
            }
            d.push_str(&format!(" L {:.1} {y:.1}", der - w * 0.06));
            camino(c, &d, "none", &fino);
            let r = h * 0.4;
            let yf = aba + r + 2.0;
            circulo(c, x, yf, r, &fino);
            camino(
                c,
                &format!(
                    "M {:.1} {:.1} L {:.1} {:.1} M {:.1} {:.1} L {:.1} {:.1}",
                    x - r * 0.7,
                    yf - r * 0.7,
                    x + r * 0.7,
                    yf + r * 0.7,
                    x - r * 0.7,
                    yf + r * 0.7,
                    x + r * 0.7,
                    yf - r * 0.7
                ),
                "none",
                &fino,
            );
        }
        "furnace" => {
            let cw = w * 0.26;
            let ch = h * 0.25;
            c.add(format!(
                r#"<rect x="{:.1}" y="{:.1}" width="{cw:.1}" height="{ch:.1}" fill="{}" {}/>"#,
                x - cw / 2.0,
                arr - ch,
                p.fondo,
                p.trazo
            ));
            camino(c, &format!("M {izq:.1} {aba:.1} L {izq:.1} {:.1} L {:.1} {arr:.1} L {:.1} {arr:.1} L {der:.1} {:.1} L {der:.1} {aba:.1} Z", arr + h * 0.18, x - cw / 2.0, x + cw / 2.0, arr + h * 0.18), &p.fondo, &p);
            // Serpentín de la carga.
            let mut d = format!("M {izq:.1} {:.1}", y + h * 0.25);
            let n = 5;
            for k in 0..=n {
                let yk = y + h * 0.25 - k as f64 * h * 0.08;
                let (xa, xb) = (izq + w * 0.2, der - w * 0.2);
                if k % 2 == 0 {
                    d.push_str(&format!(" L {xb:.1} {yk:.1}"));
                } else {
                    d.push_str(&format!(" L {xa:.1} {yk:.1}"));
                }
            }
            d.push_str(&format!(
                " L {der:.1} {:.1}",
                y + h * 0.25 - n as f64 * h * 0.08
            ));
            camino(c, &d, "none", &fino);
            // Quemadores.
            for k in [-1.0, 0.0, 1.0] {
                let xq = x + k * w * 0.25;
                camino(
                    c,
                    &format!(
                        "M {:.1} {aba:.1} Q {:.1} {:.1} {xq:.1} {:.1} Q {:.1} {:.1} {:.1} {aba:.1}",
                        xq - w * 0.06,
                        xq - w * 0.08,
                        aba - h * 0.08,
                        aba - h * 0.16,
                        xq + w * 0.08,
                        aba - h * 0.08,
                        xq + w * 0.06
                    ),
                    "none",
                    &fino,
                );
            }
        }
        "filter" => {
            c.add(format!(
                r#"<rect x="{izq:.1}" y="{arr:.1}" width="{w:.1}" height="{h:.1}" fill="{}" {}/>"#,
                p.fondo, p.trazo
            ));
            c.add(format!(
                r#"<path d="M {izq:.1} {arr:.1} L {der:.1} {aba:.1}" {} stroke-dasharray="5 3"/>"#,
                fino.trazo
            ));
        }
        "cyclone" => {
            let alto_cil = h * 0.38;
            let salida = w * 0.18;
            camino(c, &format!("M {izq:.1} {arr:.1} L {der:.1} {arr:.1} L {der:.1} {:.1} L {:.1} {aba:.1} L {:.1} {aba:.1} L {izq:.1} {:.1} Z", arr + alto_cil, x + salida / 2.0, x - salida / 2.0, arr + alto_cil), &p.fondo, &p);
            let tubo = w * 0.22;
            camino(
                c,
                &format!(
                    "M {:.1} {:.1} L {:.1} {:.1} M {:.1} {:.1} L {:.1} {:.1}",
                    x - tubo / 2.0,
                    arr - h * 0.12,
                    x - tubo / 2.0,
                    arr + alto_cil * 0.7,
                    x + tubo / 2.0,
                    arr - h * 0.12,
                    x + tubo / 2.0,
                    arr + alto_cil * 0.7
                ),
                "none",
                &p,
            );
        }
        "mixer" => {
            c.add(format!(
                r#"<rect x="{izq:.1}" y="{arr:.1}" width="{w:.1}" height="{h:.1}" fill="{}" {}/>"#,
                p.fondo, p.trazo
            ));
            let n = 5;
            let mut d = String::new();
            for k in 0..n {
                let xa = izq + k as f64 * w / n as f64;
                let xb = xa + w / n as f64;
                d.push_str(&format!(
                    "M {xa:.1} {arr:.1} L {xb:.1} {aba:.1} M {xa:.1} {aba:.1} L {xb:.1} {arr:.1} "
                ));
            }
            camino(c, d.trim_end(), "none", &fino);
        }
        "silo" => {
            let cono = h * 0.3;
            let boca = w * 0.22;
            camino(c, &format!("M {izq:.1} {arr:.1} L {der:.1} {arr:.1} L {der:.1} {:.1} L {:.1} {aba:.1} L {:.1} {aba:.1} L {izq:.1} {:.1} Z", aba - cono, x + boca / 2.0, x - boca / 2.0, aba - cono), &p.fondo, &p);
            nivel(c, e, izq, der, arr, aba - cono)?;
        }
        "conveyor" => {
            let r = h / 2.0;
            circulo(c, izq + r, y, r, &p);
            circulo(c, der - r, y, r, &p);
            camino(
                c,
                &format!(
                    "M {:.1} {arr:.1} L {:.1} {arr:.1} M {:.1} {aba:.1} L {:.1} {aba:.1}",
                    izq + r,
                    der - r,
                    izq + r,
                    der - r
                ),
                "none",
                &p,
            );
        }
        "motor" => {
            let r = w / 2.0;
            circulo(c, x, y, r, &p);
            c.t(
                x,
                y + r * 0.4,
                "M",
                r * 1.1,
                700,
                "textMain",
                "middle",
                SANS,
            );
        }
        "orifice" => {
            if e.vertical {
                camino(
                    c,
                    &format!(
                        "M {izq:.1} {:.1} L {der:.1} {:.1} M {izq:.1} {:.1} L {der:.1} {:.1}",
                        y - 2.5,
                        y - 2.5,
                        y + 2.5,
                        y + 2.5
                    ),
                    "none",
                    &p,
                );
            } else {
                camino(
                    c,
                    &format!(
                        "M {:.1} {arr:.1} L {:.1} {aba:.1} M {:.1} {arr:.1} L {:.1} {aba:.1}",
                        x - 2.5,
                        x - 2.5,
                        x + 2.5,
                        x + 2.5
                    ),
                    "none",
                    &p,
                );
            }
        }
        "flow_meter" => {
            let r = w.min(h) / 2.0;
            let estilo = e.datos.get("style").map(texto_plano).unwrap_or_default();
            c.add(format!(
                r#"<rect x="{izq:.1}" y="{arr:.1}" width="{w:.1}" height="{h:.1}" fill="{}" {}/>"#,
                p.fondo, p.trazo
            ));
            match estilo.as_str() {
                "coriolis" => {
                    camino(
                        c,
                        &format!("M {izq:.1} {y:.1} Q {x:.1} {:.1} {der:.1} {y:.1} M {izq:.1} {y:.1} Q {x:.1} {:.1} {der:.1} {y:.1}", arr + h * 0.1, aba - h * 0.1),
                        "none",
                        &fino,
                    );
                }
                "turbine" => {
                    circulo(c, x, y, r * 0.65, &fino);
                    camino(
                        c,
                        &format!(
                            "M {:.1} {:.1} L {:.1} {:.1} M {:.1} {:.1} L {:.1} {:.1}",
                            x - r * 0.45,
                            y - r * 0.45,
                            x + r * 0.45,
                            y + r * 0.45,
                            x - r * 0.45,
                            y + r * 0.45,
                            x + r * 0.45,
                            y - r * 0.45
                        ),
                        "none",
                        &fino,
                    );
                }
                "vortex" => {
                    camino(
                        c,
                        &format!(
                            "M {:.1} {:.1} L {:.1} {:.1} L {:.1} {y:.1} Z",
                            x - r * 0.4,
                            y - r * 0.45,
                            x - r * 0.4,
                            y + r * 0.45,
                            x + r * 0.2
                        ),
                        &p.fondo,
                        &fino,
                    );
                }
                _ => {
                    // ultrasonic (por defecto): dos haces diagonales cruzados.
                    camino(
                        c,
                        &format!(
                            "M {:.1} {:.1} L {:.1} {:.1} M {:.1} {:.1} L {:.1} {:.1}",
                            izq + 3.0,
                            arr + 3.0,
                            der - 3.0,
                            aba - 3.0,
                            izq + 3.0,
                            aba - 3.0,
                            der - 3.0,
                            arr + 3.0
                        ),
                        "none",
                        &fino,
                    );
                }
            }
        }
        "analyzer" => {
            c.add(format!(
                r#"<rect x="{izq:.1}" y="{arr:.1}" width="{w:.1}" height="{h:.1}" fill="{}" {}/>"#,
                p.fondo, p.trazo
            ));
            c.t(x, y + 3.5, "AT", 9.0, 700, "textMain", "middle", SANS);
        }
        "steam_trap" => {
            let r = w / 2.0;
            circulo(c, x, y, r, &p);
            c.t(
                x,
                y + r * 0.4,
                "T",
                r * 1.1,
                700,
                "textMain",
                "middle",
                SANS,
            );
        }
        "rupture_disk" => {
            camino(
                c,
                &format!(
                    "M {izq:.1} {arr:.1} L {izq:.1} {aba:.1} M {der:.1} {arr:.1} L {der:.1} {aba:.1} M {izq:.1} {arr:.1} L {x:.1} {y:.1} L {der:.1} {arr:.1} M {izq:.1} {aba:.1} L {x:.1} {y:.1} L {der:.1} {aba:.1}"
                ),
                "none",
                &p,
            );
        }
        "reducer" => {
            camino(
                c,
                &format!(
                    "M {izq:.1} {arr:.1} L {der:.1} {:.1} L {der:.1} {:.1} L {izq:.1} {aba:.1} Z",
                    y - h * 0.25,
                    y + h * 0.25
                ),
                &p.fondo,
                &p,
            );
        }
        "spectacle_blind" => {
            let r = (w * 0.42).max(4.5);
            let cerrado = bool_opt(&e.datos, "closed", false);
            let negro = c.pal.stroke_main.to_string();
            let (fill_top, fill_bot) = if cerrado {
                (p.fondo.as_str(), negro.as_str())
            } else {
                (negro.as_str(), p.fondo.as_str())
            };
            c.add(format!(
                r#"<circle cx="{x:.1}" cy="{:.1}" r="{r:.1}" fill="{fill_top}" {}/>"#,
                y - r * 1.15,
                p.trazo
            ));
            c.add(format!(
                r#"<circle cx="{x:.1}" cy="{:.1}" r="{r:.1}" fill="{fill_bot}" {}/>"#,
                y + r * 1.15,
                p.trazo
            ));
            camino(
                c,
                &format!("M {x:.1} {:.1} L {x:.1} {:.1}", y - r * 0.15, y + r * 0.15),
                "none",
                &p,
            );
        }
        "offpage" | "offpage_in" | "offpage_out" => {
            let izquierda = e.datos.get("direction").map(texto_plano).as_deref() == Some("left");
            let punta = h * 0.6;
            let d = if izquierda {
                format!("M {izq:.1} {y:.1} L {:.1} {arr:.1} L {der:.1} {arr:.1} L {der:.1} {aba:.1} L {:.1} {aba:.1} Z", izq + punta, izq + punta)
            } else {
                format!("M {izq:.1} {arr:.1} L {:.1} {arr:.1} L {der:.1} {y:.1} L {:.1} {aba:.1} L {izq:.1} {aba:.1} Z", der - punta, der - punta)
            };
            camino(c, &d, &p.fondo, &p);
            let t = e
                .datos
                .get("label")
                .map(valor_str)
                .unwrap_or_else(|| e.tag.clone());
            let xm = if izquierda {
                x + punta / 4.0
            } else {
                x - punta / 4.0
            };
            c.t(xm, y + 3.5, &t, 9.0, 700, "textMain", "middle", SANS);
        }
        "node" => {
            c.punto(x, y, "strokeMain", 3.2);
        }
        k if VALVULAS.contains(&k) => dibujar_valvula(c, e, &p),
        _ => {}
    }
    Ok(())
}

/// La línea de nivel (`level`, de 0 a 1) de un tanque, recipiente o silo, con su triángulo.
pub(super) fn nivel(
    c: &mut Lienzo,
    e: &Equipo,
    izq: f64,
    der: f64,
    arr: f64,
    aba: f64,
) -> Result<(), ErrorDiagrama> {
    let Some(v) = e.datos.get("level").filter(|v| !v.is_null()) else {
        return Ok(());
    };
    let lv = num_proceso(v, &format!("{}.level", e.id))?;
    if !(0.0..=1.0).contains(&lv) {
        return Err(error_proceso(format!(
            "{}.level: tiene que estar entre 0 y 1",
            e.id
        )));
    }
    let yl = aba - lv * (aba - arr);
    c.linea(izq + 4.0, yl, der - 4.0, yl, "strokeSub", 1.0, None, "6 3");
    let xt = der - 12.0;
    c.add(format!(
        r#"<path d="M {:.1} {:.1} L {:.1} {:.1} L {xt:.1} {yl:.1} Z" fill="none" stroke="{}" stroke-width="1"/>"#,
        xt - 5.0,
        yl - 7.0,
        xt + 5.0,
        yl - 7.0,
        c.pal.stroke_sub
    ));
    Ok(())
}

pub(super) fn trazar_instrumento(c: &mut Lienzo, i: &Instrumento) {
    let (x, y, r) = (i.x, i.y, i.r);
    let p = Pluma::de(c, 1.4);
    match i.ubicacion {
        "dcs" | "plc" => {
            c.add(format!(
                r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" fill="{}" {}/>"#,
                x - r,
                y - r,
                2.0 * r,
                2.0 * r,
                p.fondo,
                p.trazo
            ));
            if i.ubicacion == "plc" {
                camino(
                    c,
                    &format!(
                        "M {x:.1} {:.1} L {:.1} {y:.1} L {x:.1} {:.1} L {:.1} {y:.1} Z",
                        y - r,
                        x + r,
                        y + r,
                        x - r
                    ),
                    &p.fondo,
                    &p,
                );
            } else {
                circulo(c, x, y, r, &p);
            }
        }
        "computer" => {
            let mut d = String::from("M");
            for k in 0..6 {
                let ang = k as f64 * std::f64::consts::TAU / 6.0;
                d.push_str(&format!(
                    " {:.1} {:.1}",
                    x + r * ang.cos(),
                    y + r * ang.sin()
                ));
                if k < 5 {
                    d.push_str(" L");
                }
            }
            d.push_str(" Z");
            camino(c, &d, &p.fondo, &p);
        }
        "interlock" => {
            camino(
                c,
                &format!(
                    "M {x:.1} {:.1} L {:.1} {y:.1} L {x:.1} {:.1} L {:.1} {y:.1} Z",
                    y - r * 1.15,
                    x + r * 1.15,
                    y + r * 1.15,
                    x - r * 1.15
                ),
                &p.fondo,
                &p,
            );
        }
        _ => circulo(c, x, y, r, &p),
    }
    match i.ubicacion {
        "panel" | "dcs" | "computer" => c.linea(x - r, y, x + r, y, "strokeMain", 1.1, None, ""),
        "panel_back" => c.linea(x - r, y, x + r, y, "strokeMain", 1.1, None, "3 2"),
        _ => {}
    }
    let (letras, num) = partir_tag(&i.tag);
    let tam_num = |s: &str| -> f64 {
        let n = s.chars().count();
        if n >= 7 {
            5.8
        } else if n >= 5 {
            6.5
        } else {
            8.0
        }
    };
    if i.en_blanco {
        c.vacio(x - r * 0.6, x + r * 0.6, y - 3.0);
        c.vacio(x - r * 0.6, x + r * 0.6, y + r * 0.62);
    } else if i.ubicacion == "interlock" {
        if num.is_empty() {
            let tam = if letras.chars().count() >= 4 {
                7.5
            } else {
                9.0
            };
            c.t(x, y + 3.0, &letras, tam, 700, "textMain", "middle", SANS);
        } else {
            let tam_l = if letras.chars().count() >= 4 {
                7.2
            } else {
                8.5
            };
            let tam_n = (tam_num(&num) - 0.5).max(5.5);
            c.t(x, y - 1.8, &letras, tam_l, 700, "textMain", "middle", SANS);
            c.t(
                x,
                y + r * 0.58,
                &num,
                tam_n,
                400,
                "textMain",
                "middle",
                SANS,
            );
        }
    } else {
        let tam = if letras.chars().count() > 3 { 7.5 } else { 9.0 };
        c.t(x, y - 2.5, &letras, tam, 700, "textMain", "middle", SANS);
        c.t(
            x,
            y + r * 0.62,
            &num,
            tam_num(&num),
            400,
            "textMain",
            "middle",
            SANS,
        );
    }
    if i.sil.is_some() || i.voting.is_some() {
        let mut partes = Vec::new();
        if let Some(s) = i.sil {
            partes.push(format!("SIL {s}"));
        }
        if let Some(v) = &i.voting {
            partes.push(v.clone());
        }
        let badge = partes.join(" ");
        let bw = ancho_texto(&badge, 7.0) + 6.0;
        let bh = 11.0;
        let bx = x - bw / 2.0;
        let by = y + r + 3.0;
        c.add(format!(
            r#"<rect x="{bx:.1}" y="{by:.1}" width="{bw:.1}" height="{bh:.1}" rx="2" fill="{}" stroke="{}" stroke-width="0.9"/>"#,
            c.pal.fill_header, c.pal.stroke_main
        ));
        c.t(x, by + 8.2, &badge, 7.0, 700, "textMain", "middle", MONO);
    }
}

pub(super) fn partir_tag(tag: &str) -> (String, String) {
    if let Some((a, b)) = tag.split_once([' ', '-']) {
        return (a.to_string(), b.trim().to_string());
    }
    let l: String = tag.chars().take_while(|ch| !ch.is_ascii_digit()).collect();
    let n = tag[l.len()..].to_string();
    (l, n)
}
