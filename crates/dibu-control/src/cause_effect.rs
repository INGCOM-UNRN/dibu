//! Matriz Causa-Efecto (`cause_effect`) para sistemas ESD / F&G (IEC 61511).

use dibu_core::{
    ancho_texto, bool_opt, encabezado, esc, fmt_num_clean, str_opt, valor_str, Bloque,
    ErrorDiagrama, Lienzo, Punto, MONO, SANS,
};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap};

struct Causa {
    tag: String,
    desc: String,
    voting: String,
    sil: String,
}

struct Efecto {
    tag: String,
    action: String,
    time: String,
}

struct Celda {
    marca: String,
    blanco: bool,
}

fn err(msg: impl Into<String>) -> ErrorDiagrama {
    ErrorDiagrama::new(format!("cause_effect: {}", msg.into()))
}

fn texto_opt(m: &serde_json::Map<String, Value>, k: &str) -> String {
    m.get(k)
        .filter(|v| !v.is_null())
        .map(valor_str)
        .unwrap_or_default()
}

pub fn render_cause_effect(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let Some(causes_v) = b.get("causes").and_then(Value::as_array) else {
        return Err(err(
            "falta 'causes' (lista de {id, tag, description, voting, sil})",
        ));
    };
    let Some(effects_v) = b.get("effects").and_then(Value::as_array) else {
        return Err(err("falta 'effects' (lista de {id, tag, action, time})"));
    };
    if causes_v.is_empty() {
        return Err(err("'causes' no puede estar vacía"));
    }
    if effects_v.is_empty() {
        return Err(err("'effects' no puede estar vacía"));
    }

    let mut causas = Vec::with_capacity(causes_v.len());
    let mut idx_causa: HashMap<String, usize> = HashMap::new();
    for (i, v) in causes_v.iter().enumerate() {
        let Some(m) = v.as_object() else {
            return Err(err(format!("causes[{i}] tiene que ser un diccionario")));
        };
        let tag = texto_opt(m, "tag");
        let id = {
            let s = texto_opt(m, "id");
            if s.is_empty() {
                if tag.is_empty() {
                    format!("C{}", i + 1)
                } else {
                    tag.clone()
                }
            } else {
                s
            }
        };
        let tag = if tag.is_empty() { id.clone() } else { tag };
        idx_causa.insert(id.clone(), i);
        causas.push(Causa {
            tag,
            desc: texto_opt(m, "description"),
            voting: texto_opt(m, "voting"),
            sil: texto_opt(m, "sil"),
        });
    }

    let mut efectos = Vec::with_capacity(effects_v.len());
    let mut idx_efecto: HashMap<String, usize> = HashMap::new();
    for (i, v) in effects_v.iter().enumerate() {
        let Some(m) = v.as_object() else {
            return Err(err(format!("effects[{i}] tiene que ser un diccionario")));
        };
        let tag = texto_opt(m, "tag");
        let id = {
            let s = texto_opt(m, "id");
            if s.is_empty() {
                if tag.is_empty() {
                    format!("E{}", i + 1)
                } else {
                    tag.clone()
                }
            } else {
                s
            }
        };
        let tag = if tag.is_empty() { id.clone() } else { tag };
        idx_efecto.insert(id.clone(), i);
        efectos.push(Efecto {
            tag,
            action: texto_opt(m, "action"),
            time: texto_opt(m, "time"),
        });
    }

    let global_blank = bool_opt(b, "blank", false);
    let mut celdas: HashMap<(usize, usize), Celda> = HashMap::new();
    let mut marcas_usadas: BTreeSet<String> = BTreeSet::new();

    if let Some(mat_v) = b.get("matrix").filter(|v| !v.is_null()) {
        let Some(mat) = mat_v.as_array() else {
            return Err(err(
                "'matrix' tiene que ser una lista de [cause, effect] o {cause, effect, mark}",
            ));
        };
        for (i, item) in mat.iter().enumerate() {
            let (cid, eid, marca, blanco) = if let Some(arr) = item.as_array() {
                if arr.len() < 2 || arr.len() > 3 {
                    return Err(err(format!(
                        "matrix[{i}]: se espera [cause, effect] o [cause, effect, mark]"
                    )));
                }
                let m = arr
                    .get(2)
                    .map(valor_str)
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "X".into());
                (valor_str(&arr[0]), valor_str(&arr[1]), m, false)
            } else if let Some(m) = item.as_object() {
                let cid = texto_opt(m, "cause");
                let eid = texto_opt(m, "effect");
                let mk = {
                    let s = texto_opt(m, "mark");
                    if s.is_empty() {
                        "X".into()
                    } else {
                        s
                    }
                };
                (cid, eid, mk, bool_opt(m, "blank", false))
            } else {
                return Err(err(format!("matrix[{i}]: formato inválido")));
            };
            let Some(&ci) = idx_causa.get(&cid) else {
                return Err(err(format!("matrix[{i}]: causa desconocida {cid:?}")));
            };
            let Some(&ei) = idx_efecto.get(&eid) else {
                return Err(err(format!("matrix[{i}]: efecto desconocido {eid:?}")));
            };
            marcas_usadas.insert(marca.clone());
            celdas.insert(
                (ci, ei),
                Celda {
                    marca,
                    blanco: blanco || global_blank,
                },
            );
        }
    }

    let hay_desc = causas.iter().any(|x| !x.desc.is_empty());
    let hay_voting = causas.iter().any(|x| !x.voting.is_empty());
    let hay_sil = causas.iter().any(|x| !x.sil.is_empty());

    let w_tag = causas
        .iter()
        .map(|x| ancho_texto(&x.tag, 9.5))
        .fold(ancho_texto("Causa", 9.5), f64::max)
        + 16.0;
    let w_desc = if hay_desc {
        causas
            .iter()
            .map(|x| ancho_texto(&x.desc, 9.0))
            .fold(ancho_texto("Descripción", 9.0), f64::max)
            + 18.0
    } else {
        0.0
    };
    let w_vot = if hay_voting {
        causas
            .iter()
            .map(|x| ancho_texto(&x.voting, 8.5))
            .fold(ancho_texto("Vot.", 8.5), f64::max)
            + 14.0
    } else {
        0.0
    };
    let w_sil = if hay_sil {
        causas
            .iter()
            .map(|x| ancho_texto(&x.sil, 8.5))
            .fold(ancho_texto("SIL", 8.5), f64::max)
            + 14.0
    } else {
        0.0
    };

    let w_izq = w_tag + w_desc + w_vot + w_sil;
    let col_w = 28.0_f64;
    let row_h = 22.0_f64;

    // Textos de encabezados de efectos (rotados -45°).
    let rotulos_efecto: Vec<String> = efectos
        .iter()
        .map(|e| {
            let mut s = e.tag.clone();
            if !e.action.is_empty() {
                s.push_str(" — ");
                s.push_str(&e.action);
            }
            if !e.time.is_empty() {
                s.push_str(&format!(" ({})", e.time));
            }
            s
        })
        .collect();
    let max_efecto_px = rotulos_efecto
        .iter()
        .map(|s| ancho_texto(s, 8.5))
        .fold(60.0, f64::max);
    let ang_rad = std::f64::consts::FRAC_PI_4; // 45°
    let cab_h = (max_efecto_px * ang_rad.sin() + 18.0).max(70.0);
    let extra_der = max_efecto_px * ang_rad.cos() + 16.0;

    let top = encabezado(c, b, "");
    let x0 = 10.0;
    let y_cab = top + 6.0;
    let y_grid = y_cab + cab_h;
    let n_c = causas.len();
    let n_e = efectos.len();
    let grid_w = col_w * n_e as f64;
    let grid_h = row_h * n_c as f64;

    // Fondo de encabezados de causas.
    c.r(x0, y_grid - 20.0, w_izq, 20.0, "fillHeader", 1.0, 0.0);
    let mut xc = x0;
    let mut dib_cab = |titulo: &str, w: f64| {
        if w > 0.0 {
            c.t(
                xc + w / 2.0,
                y_grid - 6.5,
                titulo,
                9.0,
                700,
                "textMain",
                "middle",
                SANS,
            );
            xc += w;
        }
    };
    dib_cab("Causa", w_tag);
    dib_cab("Descripción", w_desc);
    dib_cab("Vot.", w_vot);
    dib_cab("SIL", w_sil);

    // Encabezados rotados de efectos con líneas inclinadas a 45°.
    let dx_diag = cab_h / ang_rad.tan();
    for (j, rot) in rotulos_efecto.iter().enumerate() {
        let ex = x0 + w_izq + j as f64 * col_w;
        // Paralelogramo de cabecera.
        c.add(format!(
            r#"<path d="M {ex:.1} {y_grid:.1} L {:.1} {y_cab:.1} L {:.1} {y_cab:.1} L {:.1} {y_grid:.1} Z" fill="{}" stroke="{}" stroke-width="0.7"/>"#,
            ex + dx_diag,
            ex + col_w + dx_diag,
            ex + col_w,
            c.pal.fill_header,
            c.pal.stroke_sub
        ));
        let tx = ex + col_w * 0.62;
        let ty = y_grid - 6.0;
        c.add(format!(
            r#"<text x="{tx:.1}" y="{ty:.1}" transform="rotate(-45 {tx:.1} {ty:.1})" text-anchor="start" font-family="{}" font-size="{}" font-weight="600" fill="{}">{}</text>"#,
            c.font_sans(),
            fmt_num_clean(c.font_size(8.5)),
            c.pal.text_main,
            esc(rot)
        ));
    }

    // Filas de causas y celdas de la matriz.
    for (i, causa) in causas.iter().enumerate() {
        let yf = y_grid + i as f64 * row_h;
        if i % 2 == 1 {
            c.add(format!(
                r#"<rect x="{x0:.1}" y="{yf:.1}" width="{:.1}" height="{row_h:.1}" fill="{}"/>"#,
                w_izq + grid_w,
                c.pal.fill_header
            ));
        }
        let mut xcol = x0;
        c.t(
            xcol + 6.0,
            yf + row_h * 0.68,
            &causa.tag,
            9.0,
            700,
            "textMain",
            "start",
            MONO,
        );
        xcol += w_tag;
        if hay_desc {
            c.t(
                xcol + 6.0,
                yf + row_h * 0.68,
                &causa.desc,
                8.5,
                400,
                "textMain",
                "start",
                SANS,
            );
            xcol += w_desc;
        }
        if hay_voting {
            c.t(
                xcol + w_vot / 2.0,
                yf + row_h * 0.68,
                &causa.voting,
                8.5,
                600,
                "textSub",
                "middle",
                MONO,
            );
            xcol += w_vot;
        }
        if hay_sil {
            c.t(
                xcol + w_sil / 2.0,
                yf + row_h * 0.68,
                &causa.sil,
                8.5,
                700,
                "textMain",
                "middle",
                MONO,
            );
        }

        // Celdas de la matriz para esta fila.
        for j in 0..n_e {
            if let Some(cel) = celdas.get(&(i, j)) {
                let cx = x0 + w_izq + (j as f64 + 0.5) * col_w;
                let cy = yf + row_h * 0.5;
                if cel.blanco {
                    c.add(format!(
                        r#"<rect x="{:.1}" y="{:.1}" width="14" height="14" fill="none" stroke="{}" stroke-width="1" stroke-dasharray="2 2"/>"#,
                        cx - 7.0,
                        cy - 7.0,
                        c.pal.stroke_muted
                    ));
                } else {
                    let color = match cel.marca.as_str() {
                        "A" => "textSub",
                        _ => "textMain",
                    };
                    c.t(cx, cy + 4.0, &cel.marca, 10.5, 700, color, "middle", MONO);
                }
            }
        }
    }

    // Líneas de grilla y borde exterior.
    for i in 0..=n_c {
        let yf = y_grid + i as f64 * row_h;
        c.linea(x0, yf, x0 + w_izq + grid_w, yf, "strokeSub", 0.7, None, "");
    }
    let mut xsep = x0 + w_tag;
    c.linea(
        xsep,
        y_grid - 20.0,
        xsep,
        y_grid + grid_h,
        "strokeSub",
        0.7,
        None,
        "",
    );
    if hay_desc {
        xsep += w_desc;
        c.linea(
            xsep,
            y_grid - 20.0,
            xsep,
            y_grid + grid_h,
            "strokeSub",
            0.7,
            None,
            "",
        );
    }
    if hay_voting {
        xsep += w_vot;
        c.linea(
            xsep,
            y_grid - 20.0,
            xsep,
            y_grid + grid_h,
            "strokeSub",
            0.7,
            None,
            "",
        );
    }
    if hay_sil {
        xsep += w_sil;
        c.linea(
            xsep,
            y_grid - 20.0,
            xsep,
            y_grid + grid_h,
            "strokeSub",
            0.7,
            None,
            "",
        );
    }
    for j in 0..=n_e {
        let ex = x0 + w_izq + j as f64 * col_w;
        c.linea(ex, y_grid, ex, y_grid + grid_h, "strokeSub", 0.7, None, "");
    }
    // Borde exterior de la tabla de datos.
    c.add(format!(
        r#"<rect x="{x0:.1}" y="{y_grid:.1}" width="{:.1}" height="{grid_h:.1}" fill="none" stroke="{}" stroke-width="1.4"/>"#,
        w_izq + grid_w,
        c.pal.stroke_main
    ));
    c.linea(
        x0 + w_izq,
        y_grid,
        x0 + w_izq,
        y_grid + grid_h,
        "strokeMain",
        1.4,
        None,
        "",
    );

    let mut alto_total = y_grid + grid_h + 12.0;
    let mostrar_leyenda = bool_opt(b, "legend", !marcas_usadas.is_empty());
    if mostrar_leyenda {
        let mut items: Vec<String> = Vec::new();
        for m in &marcas_usadas {
            let desc = match m.as_str() {
                "X" => "Acción directa",
                "T" => "Temporizado",
                "A" => "Alarma",
                _ => "Activación",
            };
            items.push(format!("{m} = {desc}"));
        }
        if !items.is_empty() {
            let txt = format!("Leyenda: {}", items.join("   |   "));
            c.t(
                x0,
                alto_total + 6.0,
                &txt,
                8.5,
                400,
                "textSub",
                "start",
                SANS,
            );
            alto_total += 18.0;
        }
    }

    let _ = str_opt(b, "id");
    let ancho_total = (x0 + w_izq + grid_w + extra_der).max(x0 + w_izq + grid_w + 16.0);
    Ok((ancho_total, alto_total))
}

#[cfg(test)]
mod tests {
    use dibu_core::Registro;
    use serde_json::json;

    #[test]
    fn matriz_causa_efecto_esd_y_modo_blank() {
        let mut reg = Registro::new();
        crate::registrar(&mut reg);
        let b = json!({
            "type": "cause_effect",
            "title": "Matriz Causa-Efecto ESD Nivel 1",
            "causes": [
                {"id": "C1", "tag": "PSHH-101", "description": "Alta presión separador", "voting": "2oo3", "sil": "SIL 2"},
                {"id": "C2", "tag": "LSHH-102", "description": "Alto nivel bota", "voting": "1oo2", "sil": "SIL 1"}
            ],
            "effects": [
                {"id": "E1", "tag": "SDV-101", "action": "Cierre entrada", "time": "2s"},
                {"id": "E2", "tag": "BDV-101", "action": "Despresurización", "time": "5s"}
            ],
            "matrix": [
                {"cause": "C1", "effect": "E1", "mark": "X"},
                {"cause": "C1", "effect": "E2", "mark": "T"},
                ["C2", "E1", "A"]
            ]
        });
        let svg = reg.renderizar(b.as_object().unwrap(), true).unwrap();
        assert!(svg.contains("PSHH-101") && svg.contains("SDV-101"));
        assert!(svg.contains(">X<") && svg.contains(">T<") && svg.contains(">A<"));

        let mut b_blank = b.clone();
        b_blank
            .as_object_mut()
            .unwrap()
            .insert("blank".into(), json!(true));
        let svg_blank = reg.renderizar(b_blank.as_object().unwrap(), true).unwrap();
        assert!(svg_blank.contains("stroke-dasharray=\"2 2\""));
    }
}
