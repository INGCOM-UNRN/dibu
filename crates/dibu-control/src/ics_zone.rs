//! Segmentación de redes industriales según el modelo Purdue / IEC 62443 (`ics_zone`):
//! bandas por nivel (Nivel 5 Enterprise hasta Nivel 0 Proceso, incluyendo Nivel 3.5 DMZ),
//! zonas con SL-T y activos, conductos con firewalls y auditoría automática de aislamiento.

use dibu_core::{
    ancho_texto, bool_opt, encabezado, valor_str, Bloque, ErrorDiagrama, Lienzo, Punto, MONO, SANS,
};
use serde_json::Value;
use std::collections::HashMap;

fn err(msg: impl Into<String>) -> ErrorDiagrama {
    ErrorDiagrama::new(format!("ics_zone: {}", msg.into()))
}

fn texto_opt(m: &serde_json::Map<String, Value>, k: &str) -> String {
    m.get(k)
        .filter(|v| !v.is_null())
        .map(valor_str)
        .unwrap_or_default()
}

/// Niveles Purdue ordenados de arriba hacia abajo (índice 0..=6).
const NIVELES: &[(&str, &str, f64)] = &[
    ("5", "Nivel 5 — Red Corporativa (IT)", 5.0),
    ("4", "Nivel 4 — Planta / ERP (IT)", 4.0),
    ("3.5", "Nivel 3.5 — DMZ Industrial", 3.5),
    ("3", "Nivel 3 — Operaciones OT (MES/Historiador)", 3.0),
    ("2", "Nivel 2 — Supervisión (SCADA / HMI)", 2.0),
    ("1", "Nivel 1 — Control Básico y SIS (PLC / RTU)", 1.0),
    ("0", "Nivel 0 — Proceso Físico (Sensores / Actuadores)", 0.0),
];

fn parse_nivel(v: &Value, donde: &str) -> Result<usize, ErrorDiagrama> {
    let s = valor_str(v).trim().to_ascii_uppercase();
    match s.as_str() {
        "5" | "L5" | "ENTERPRISE" => Ok(0),
        "4" | "L4" | "IT" => Ok(1),
        "3.5" | "DMZ" | "IDMZ" => Ok(2),
        "3" | "L3" | "OT" | "OPERATIONS" => Ok(3),
        "2" | "L2" | "SCADA" | "CONTROL" => Ok(4),
        "1" | "L1" | "PLC" | "SIS" => Ok(5),
        "0" | "L0" | "FIELD" | "PROCESS" => Ok(6),
        _ => Err(err(format!(
            "{donde}: nivel {s:?} desconocido (valen 0, 1, 2, 3, 3.5/DMZ, 4, 5)"
        ))),
    }
}

struct ZonaIcs {
    id: String,
    label: String,
    nivel: usize,
    sl_t: String,
    activos: Vec<String>,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

struct Conducto {
    from: String,
    to: String,
    label: String,
    firewall: bool,
    violacion: Option<String>,
}

fn validar_conducto(a: &ZonaIcs, b: &ZonaIcs, firewall: bool) -> Option<String> {
    if a.nivel == b.nivel {
        return None;
    }
    let (hi, lo) = (a.nivel.min(b.nivel), a.nivel.max(b.nivel));
    // hi <= 1 es IT (Niveles 5, 4); lo >= 3 es OT (Niveles 3, 2, 1, 0); 2 es DMZ.
    if hi <= 1 && lo >= 3 {
        return Some(format!(
            "{} ↔ {}: cruce directo IT→OT sin pasar por DMZ (Nivel 3.5)",
            a.id, b.id
        ));
    }
    if !firewall {
        return Some(format!(
            "{} ↔ {}: conducto entre niveles distintos sin firewall",
            a.id, b.id
        ));
    }
    if lo - hi > 1 {
        return Some(format!(
            "{} ↔ {}: salto de niveles ({} → {}) sin mediación",
            a.id, b.id, NIVELES[hi].0, NIVELES[lo].0
        ));
    }
    None
}

pub fn render_ics_zone(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let Some(zv) = b.get("zones").and_then(Value::as_array) else {
        return Err(err(
            "falta 'zones' (lista de {id, level, label, sl_t?, assets?})",
        ));
    };
    if zv.is_empty() {
        return Err(err("'zones' no puede estar vacía"));
    }

    let mut zonas = Vec::with_capacity(zv.len());
    let mut por_id: HashMap<String, usize> = HashMap::new();
    for (i, v) in zv.iter().enumerate() {
        let Some(m) = v.as_object() else {
            return Err(err(format!("zones[{i}] tiene que ser un objeto")));
        };
        let id = texto_opt(m, "id");
        if id.is_empty() {
            return Err(err(format!("zones[{i}]: falta id")));
        }
        let nivel = m
            .get("level")
            .ok_or_else(|| err(format!("zones[{i}]: falta level (0..5 o DMZ)")))
            .and_then(|lv| parse_nivel(lv, &format!("zones[{i}].level")))?;
        let label = {
            let l = texto_opt(m, "label");
            if l.is_empty() {
                id.clone()
            } else {
                l
            }
        };
        let sl_t = texto_opt(m, "sl_t");
        let activos = m
            .get("assets")
            .and_then(Value::as_array)
            .map(|a| a.iter().map(valor_str).collect())
            .unwrap_or_default();
        por_id.insert(id.clone(), i);
        zonas.push(ZonaIcs {
            id,
            label,
            nivel,
            sl_t,
            activos,
            x: 0.0,
            y: 0.0,
            w: 0.0,
            h: 0.0,
        });
    }

    let mut conductos = Vec::new();
    if let Some(cv) = b.get("conduits").filter(|v| !v.is_null()) {
        let Some(arr) = cv.as_array() else {
            return Err(err("'conduits' tiene que ser una lista"));
        };
        for (i, v) in arr.iter().enumerate() {
            let Some(m) = v.as_object() else {
                return Err(err(format!("conduits[{i}] tiene que ser un objeto")));
            };
            let from = texto_opt(m, "from");
            let to = texto_opt(m, "to");
            let Some(&ia) = por_id.get(&from) else {
                return Err(err(format!(
                    "conduits[{i}].from: zona desconocida {from:?}"
                )));
            };
            let Some(&ib) = por_id.get(&to) else {
                return Err(err(format!("conduits[{i}].to: zona desconocida {to:?}")));
            };
            let firewall = bool_opt(m, "firewall", false);
            let mut label = texto_opt(m, "label");
            let proto = texto_opt(m, "protocol");
            if !proto.is_empty() {
                if label.is_empty() {
                    label = proto;
                } else {
                    label = format!("{label} ({proto})");
                }
            }
            let violacion = validar_conducto(&zonas[ia], &zonas[ib], firewall);
            conductos.push(Conducto {
                from,
                to,
                label,
                firewall,
                violacion,
            });
        }
    }

    // Determinar niveles presentes (incluyendo DMZ si hay niveles arriba y abajo de ella).
    let mut presentes = [false; 7];
    for z in &zonas {
        presentes[z.nivel] = true;
    }
    let hay_it = presentes[0] || presentes[1];
    let hay_ot = presentes[3] || presentes[4] || presentes[5] || presentes[6];
    if hay_it && hay_ot {
        presentes[2] = true; // Siempre mostrar la banda DMZ cuando coexisten IT y OT.
    }
    let niveles_visibles: Vec<usize> = (0..7).filter(|&k| presentes[k]).collect();

    let top = encabezado(c, b, "");
    let x0 = 14.0;
    let label_col_w = 210.0;
    let banda_h = 74.0;
    let gap_banda = 6.0;

    // Agrupar zonas por nivel y calcular ancho total necesario.
    let mut por_nivel: HashMap<usize, Vec<usize>> = HashMap::new();
    for (idx, z) in zonas.iter().enumerate() {
        por_nivel.entry(z.nivel).or_default().push(idx);
    }
    let mut max_fila_w = 340.0_f64;
    for lista in por_nivel.values() {
        let mut fila_w = 24.0;
        for &idx in lista {
            let z = &mut zonas[idx];
            let w_lab = ancho_texto(&z.label, 9.0);
            let w_act = z
                .activos
                .iter()
                .map(|a| ancho_texto(a, 7.8))
                .fold(0.0, f64::max);
            z.w = w_lab.max(w_act).max(115.0) + 26.0;
            z.h = 46.0;
            fila_w += z.w + 22.0;
        }
        max_fila_w = max_fila_w.max(fila_w);
    }

    let total_w = label_col_w + max_fila_w;
    let mut y_banda: HashMap<usize, f64> = HashMap::new();
    let mut cur_y = top + 10.0;

    // Dibujar bandas Purdue.
    for &nk in &niveles_visibles {
        y_banda.insert(nk, cur_y);
        let es_dmz = nk == 2;
        let fill = if es_dmz {
            &c.pal.fill_header
        } else {
            &c.pal.background
        };
        let dash = if es_dmz {
            " stroke-dasharray=\"6 3\""
        } else {
            ""
        };
        c.add(format!(
            r#"<rect x="{x0:.1}" y="{cur_y:.1}" width="{total_w:.1}" height="{banda_h:.1}" fill="{fill}" stroke="{}" stroke-width="1.0"{dash}/>"#,
            c.pal.stroke_sub
        ));
        c.linea(
            x0 + label_col_w,
            cur_y,
            x0 + label_col_w,
            cur_y + banda_h,
            "strokeSub",
            0.8,
            None,
            "",
        );
        c.t(
            x0 + 10.0,
            cur_y + banda_h * 0.54,
            NIVELES[nk].1,
            8.5,
            if es_dmz { 700 } else { 600 },
            "textMain",
            "start",
            SANS,
        );
        // Ubicar zonas de este nivel horizontalmente.
        if let Some(lista) = por_nivel.get(&nk) {
            let mut zx = x0 + label_col_w + 20.0;
            for &idx in lista {
                let z = &mut zonas[idx];
                z.x = zx;
                z.y = cur_y + (banda_h - z.h) / 2.0;
                zx += z.w + 24.0;
            }
        }
        cur_y += banda_h + gap_banda;
    }

    // Dibujar conductos entre zonas.
    for (ci, con) in conductos.iter().enumerate() {
        let a = &zonas[por_id[&con.from]];
        let z = &zonas[por_id[&con.to]];
        let (ax, ay) = (
            a.x + a.w / 2.0 + (ci as f64 % 3.0 - 1.0) * 8.0,
            a.y + if z.y >= a.y { a.h } else { 0.0 },
        );
        let (zx, zy) = (
            z.x + z.w / 2.0 + (ci as f64 % 3.0 - 1.0) * 8.0,
            z.y + if a.y <= z.y { 0.0 } else { z.h },
        );
        let es_viol = con.violacion.is_some();
        let col = if es_viol {
            "accentPrimary"
        } else {
            "strokeMain"
        };
        let dash = if es_viol { "5 3" } else { "" };
        let sw = if es_viol { 2.0 } else { 1.4 };
        c.linea(ax, ay, zx, zy, col, sw, Some("main"), dash);
        let (mx, my) = ((ax + zx) / 2.0, (ay + zy) / 2.0);
        if con.firewall {
            // Símbolo compacto de firewall (ladrillo FW).
            c.r(mx - 12.0, my - 7.0, 24.0, 14.0, "fillHeader", 1.2, 2.0);
            c.t(mx, my + 3.2, "FW", 7.2, 700, "textMain", "middle", MONO);
        }
        if !con.label.is_empty() {
            c.t(
                mx + 16.0,
                my + 3.0,
                &con.label,
                7.5,
                600,
                "textSub",
                "start",
                MONO,
            );
        }
    }

    // Dibujar zonas por encima de los conductos.
    for z in &zonas {
        c.r(z.x, z.y, z.w, z.h, "fillCell", 1.5, 4.0);
        c.t(
            z.x + 8.0,
            z.y + 16.0,
            &z.label,
            8.8,
            700,
            "textMain",
            "start",
            SANS,
        );
        if !z.sl_t.is_empty() {
            let bw = ancho_texto(&z.sl_t, 7.2) + 8.0;
            c.r(
                z.x + z.w - bw - 5.0,
                z.y + 5.0,
                bw,
                13.0,
                "fillHeader",
                0.9,
                2.0,
            );
            c.t(
                z.x + z.w - bw / 2.0 - 5.0,
                z.y + 14.0,
                &z.sl_t,
                7.2,
                700,
                "textMain",
                "middle",
                MONO,
            );
        }
        if !z.activos.is_empty() {
            let sub = z.activos.join(", ");
            c.t(
                z.x + 8.0,
                z.y + 33.0,
                &sub,
                7.6,
                400,
                "textSub",
                "start",
                MONO,
            );
        }
    }

    // Panel de auditoría IEC 62443 / Purdue al pie.
    let violaciones: Vec<&str> = conductos
        .iter()
        .filter_map(|con| con.violacion.as_deref())
        .collect();
    let y_audit = cur_y + 8.0;
    let n_lin = violaciones.len().max(1);
    let audit_h = 22.0 + n_lin as f64 * 15.0;
    c.r(x0, y_audit, total_w, audit_h, "fillHeader", 1.1, 3.0);
    if violaciones.is_empty() {
        c.t(
            x0 + 10.0,
            y_audit + 16.0,
            "Auditoría Purdue / IEC 62443: OK — aislamiento entre niveles validado",
            8.6,
            700,
            "textMain",
            "start",
            MONO,
        );
    } else {
        c.t(
            x0 + 10.0,
            y_audit + 16.0,
            &format!(
                "Auditoría Purdue / IEC 62443: {} violación(es) detectada(s)",
                violaciones.len()
            ),
            8.6,
            700,
            "accentPrimary",
            "start",
            MONO,
        );
        for (k, msg) in violaciones.iter().enumerate() {
            c.t(
                x0 + 14.0,
                y_audit + 32.0 + k as f64 * 15.0,
                &format!("• {msg}"),
                8.0,
                400,
                "textMain",
                "start",
                SANS,
            );
        }
    }

    Ok((x0 + total_w + 14.0, y_audit + audit_h + 14.0))
}

#[cfg(test)]
mod tests {
    use dibu_core::Registro;
    use serde_json::json;

    #[test]
    fn ics_zone_detecta_violacion_it_ot_directa_y_valida_arquitectura_correcta() {
        let mut reg = Registro::new();
        crate::registrar(&mut reg);

        let insegura = json!({
            "type": "ics_zone",
            "title": "Arquitectura OT con violación",
            "zones": [
                {"id": "ERP", "level": 4, "label": "Red ERP", "sl_t": "SL-1"},
                {"id": "PLC", "level": 1, "label": "Zona PLC/SIS", "sl_t": "SL-3", "assets": ["PLC-01", "SIS-01"]}
            ],
            "conduits": [
                {"from": "ERP", "to": "PLC", "protocol": "Modbus/TCP", "firewall": false}
            ]
        });
        let svg_bad = reg.renderizar(insegura.as_object().unwrap(), true).unwrap();
        assert!(svg_bad.contains("cruce directo IT→OT sin pasar por DMZ"));

        let segura = json!({
            "type": "ics_zone",
            "title": "Arquitectura Purdue IEC 62443",
            "zones": [
                {"id": "ERP", "level": 4, "label": "Red Planta IT", "sl_t": "SL-1"},
                {"id": "DMZ", "level": "DMZ", "label": "IDMZ Historiador", "sl_t": "SL-2"},
                {"id": "OPS", "level": 3, "label": "Operaciones OT", "sl_t": "SL-2"},
                {"id": "SCADA", "level": 2, "label": "SCADA / HMI", "sl_t": "SL-3"},
                {"id": "PLC", "level": 1, "label": "Control PLC/SIS", "sl_t": "SL-3"}
            ],
            "conduits": [
                {"from": "ERP", "to": "DMZ", "protocol": "HTTPS", "firewall": true},
                {"from": "DMZ", "to": "OPS", "protocol": "OPC-UA", "firewall": true},
                {"from": "OPS", "to": "SCADA", "protocol": "OPC-UA", "firewall": true},
                {"from": "SCADA", "to": "PLC", "protocol": "PROFINET", "firewall": true}
            ]
        });
        let svg_ok = reg.renderizar(segura.as_object().unwrap(), true).unwrap();
        assert!(svg_ok.contains("OK — aislamiento entre niveles validado"));
    }
}
