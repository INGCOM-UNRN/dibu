//! Transformación de colecciones (`sequence_op`): estado inicial → operación + retorno →
//! estado final, distinguiendo mutación in-place de creación de una nueva copia.

use super::color_acento;
use crate::common::{
    encabezado, es_truthy, texto, Bloque, ErrorDiagrama, Lienzo, Punto, MONO, SANS,
};
use serde_json::Value;

const MAX_ITEMS: usize = 12;

struct Coleccion {
    id: Option<String>,
    tipo: String,
    items: Vec<String>,
    agregados: Vec<usize>,
    eliminados: Vec<usize>,
}

fn leer_indices(obj: &serde_json::Map<String, Value>, clave: &str) -> Vec<usize> {
    match obj.get(clave) {
        Some(Value::Array(a)) => a
            .iter()
            .filter_map(Value::as_u64)
            .map(|u| u as usize)
            .collect(),
        Some(Value::Number(n)) => n.as_u64().map(|u| vec![u as usize]).unwrap_or_default(),
        _ => Vec::new(),
    }
}

fn leer_coleccion(val: Option<&Value>, nombre: &str) -> Result<Coleccion, ErrorDiagrama> {
    let Some(v) = val.filter(|v| !v.is_null()) else {
        return Err(ErrorDiagrama::new(format!("falta '{nombre}'")));
    };
    let Some(obj) = v.as_object() else {
        return Err(ErrorDiagrama::new(format!(
            "'{nombre}' debe ser un objeto {{id, type, items}}"
        )));
    };
    let id = obj
        .get("id")
        .filter(|v| !v.is_null())
        .map(texto)
        .filter(|s| !s.is_empty());
    let tipo = obj
        .get("type")
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_else(|| "list".to_string());
    let items: Vec<String> = match obj.get("items") {
        Some(Value::Array(a)) => a.iter().map(texto).collect(),
        Some(Value::String(s)) => s.chars().map(|ch| ch.to_string()).collect(),
        Some(Value::Object(m)) => m
            .iter()
            .map(|(k, v)| format!("{k}: {}", texto(v)))
            .collect(),
        None | Some(Value::Null) => Vec::new(),
        Some(otro) => vec![texto(otro)],
    };
    if items.len() > MAX_ITEMS {
        return Err(ErrorDiagrama::new(format!(
            "'{nombre}' tiene {} elementos; el máximo es {MAX_ITEMS}",
            items.len()
        )));
    }
    Ok(Coleccion {
        id,
        tipo,
        items,
        agregados: leer_indices(obj, "added"),
        eliminados: leer_indices(obj, "removed"),
    })
}

fn dibujar_coleccion(
    c: &mut Lienzo,
    col: &Coleccion,
    pos: Punto,
    celda: Punto,
    ocultar: bool,
    tachar: &[usize],
) -> Punto {
    let (x, y) = pos;
    let (celda_w, celda_h) = celda;
    let cab = match &col.id {
        Some(id) => format!("{id} : {}", col.tipo),
        None => col.tipo.clone(),
    };
    let n = col.items.len();
    let cuerpo_w = (n.max(1) as f64 * celda_w).max(c.ancho_texto(&cab, 10.5) + 20.0);
    let cab_h = 22.0;
    let total_h = cab_h + 18.0 + celda_h + 10.0;

    c.r(x, y, cuerpo_w, total_h, "fillCell", 1.6, 4.0);
    c.r(x, y, cuerpo_w, cab_h, "fillHeader", 1.6, 4.0);
    c.t(
        x + 8.0,
        y + 15.0,
        &cab,
        10.5,
        700,
        "textMain",
        "start",
        MONO,
    );

    let y_cel = y + cab_h + 16.0;
    if n == 0 {
        c.t(
            x + cuerpo_w / 2.0,
            y_cel + celda_h / 2.0 + 4.0,
            "(vacía)",
            10.0,
            400,
            "textMuted",
            "middle",
            SANS,
        );
    } else {
        let x_ini = x + (cuerpo_w - n as f64 * celda_w) / 2.0;
        for (i, item) in col.items.iter().enumerate() {
            let cx = x_ini + i as f64 * celda_w;
            let es_ag = col.agregados.contains(&i);
            let es_el = tachar.contains(&i);
            let fill = if es_ag {
                "fillHighlight"
            } else if es_el {
                "fillBadge"
            } else {
                "fillPointerBox"
            };
            c.r(cx, y_cel, celda_w, celda_h, fill, 1.3, 0.0);
            c.t(
                cx + celda_w / 2.0,
                y_cel - 4.0,
                &i.to_string(),
                9.0,
                600,
                "textMuted",
                "middle",
                MONO,
            );
            if ocultar {
                c.vacio(cx + 6.0, cx + celda_w - 6.0, y_cel + celda_h - 8.0);
            } else {
                c.t(
                    cx + celda_w / 2.0,
                    y_cel + celda_h / 2.0 + 4.5,
                    item,
                    11.5,
                    700,
                    if es_ag {
                        "accentPrimary"
                    } else if es_el {
                        "textMuted"
                    } else {
                        "textMain"
                    },
                    "middle",
                    MONO,
                );
                if es_el {
                    c.linea(
                        cx + 5.0,
                        y_cel + 5.0,
                        cx + celda_w - 5.0,
                        y_cel + celda_h - 5.0,
                        "strokeMuted",
                        1.4,
                        None,
                        "",
                    );
                }
            }
        }
    }
    (cuerpo_w, total_h)
}

pub fn render(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let antes = leer_coleccion(b.get("before"), "before")?;
    let despues = leer_coleccion(b.get("after"), "after")?;
    let op = b
        .get("op")
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_default();
    if op.trim().is_empty() {
        return Err(ErrorDiagrama::new("falta 'op' (operación aplicada)"));
    }
    let retorna = b
        .get("returns")
        .filter(|v| !v.is_null())
        .map(texto)
        .filter(|s| !s.is_empty());
    let in_place = b.get("inPlace").is_some_and(es_truthy);
    let en_blanco = b.get("blank").is_some_and(es_truthy);

    let max_item_w = antes
        .items
        .iter()
        .chain(despues.items.iter())
        .map(|s| c.ancho_texto(s, 11.5) + 16.0)
        .fold(44.0_f64, f64::max)
        .min(110.0);
    let celda_h = 34.0;

    let top = encabezado(c, b, "");
    let y0 = top + 14.0;
    let x_antes = 10.0;

    // Los índices `removed` pueden venir en `before` o en `after`; se tachan en `before`.
    let mut tachar = antes.eliminados.clone();
    tachar.extend(&despues.eliminados);

    let (w_antes, h_antes) = dibujar_coleccion(
        c,
        &antes,
        (x_antes, y0),
        (max_item_w, celda_h),
        false,
        &tachar,
    );

    let modo_txt = if in_place {
        "in-place (mismo objeto)"
    } else {
        "nueva copia"
    };
    let ret_txt = retorna.as_deref().map(|r| {
        if en_blanco {
            "retorna → ____".to_string()
        } else {
            format!("retorna → {r}")
        }
    });
    let flecha_w = c
        .ancho_texto(&op, 11.0)
        .max(c.ancho_texto(modo_txt, 9.5))
        .max(ret_txt.as_deref().map_or(0.0, |s| c.ancho_texto(s, 10.0)))
        + 36.0;
    let x_flecha_ini = x_antes + w_antes + 10.0;
    let x_flecha_fin = x_flecha_ini + flecha_w;
    let ym = y0 + h_antes / 2.0;

    let col_modo = color_acento(c, Some(if in_place { "amber" } else { "green" }), 0);
    c.linea(
        x_flecha_ini,
        ym,
        x_flecha_fin - 4.0,
        ym,
        "accentPrimary",
        2.0,
        Some("main"),
        "",
    );
    let xm = (x_flecha_ini + x_flecha_fin) / 2.0;
    // Operación arriba de la flecha
    let op_w = c.ancho_texto(&op, 11.0) + 14.0;
    c.r(
        xm - op_w / 2.0,
        ym - 28.0,
        op_w,
        20.0,
        "fillBadge",
        1.2,
        4.0,
    );
    c.t(xm, ym - 14.5, &op, 11.0, 700, "textMain", "middle", MONO);

    // Insignia in-place vs nueva copia debajo de la flecha
    let fam = c.resolver_fuente(SANS).to_string();
    let sz = c.font_size(9.5);
    c.add(format!(
        r#"<text x="{xm:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="{sz}" font-weight="700" fill="{col_modo}">{}</text>"#,
        ym + 15.0,
        dibu_core::esc(&fam),
        dibu_core::esc(modo_txt)
    ));

    let mut max_y = y0 + h_antes + 12.0;
    if let Some(ref rt) = ret_txt {
        let rw = c.ancho_texto(rt, 10.0) + 14.0;
        let ry = ym + 24.0;
        c.r(xm - rw / 2.0, ry, rw, 19.0, "fillHighlight", 1.1, 4.0);
        c.t(
            xm,
            ry + 13.0,
            rt,
            10.0,
            700,
            "accentPrimary",
            "middle",
            MONO,
        );
        max_y = max_y.max(ry + 26.0);
    }

    let x_despues = x_flecha_fin + 8.0;
    let (w_despues, h_despues) = dibujar_coleccion(
        c,
        &despues,
        (x_despues, y0),
        (max_item_w, celda_h),
        en_blanco,
        &[],
    );
    max_y = max_y.max(y0 + h_despues + 12.0);
    let max_x = x_despues + w_despues + 12.0;
    Ok((max_x, max_y))
}
