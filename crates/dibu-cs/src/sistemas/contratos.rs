//! Diseño por Contrato, Triples de Hoare e Invariantes (`contract_box`):
//! - `variant: hoare`: `{P} → S → {Q}` con obligaciones cliente/proveedor.
//! - `variant: loop_invariant`: inicialización → invariante ↔ guarda + cuerpo → terminación.
//! - `variant: responsibility`: tabla de obligaciones y beneficios cliente vs proveedor.

use crate::common::{
    encabezado, es_truthy, texto, Bloque, ErrorDiagrama, Lienzo, Punto, MONO, SANS,
};
use crate::pedagogia::color_acento;
use dibu_core::esc;
use serde_json::Value;

pub fn render(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let variante = b.get("variant").and_then(Value::as_str).unwrap_or("hoare");
    match variante {
        "hoare" => render_hoare(c, b),
        "loop_invariant" => render_invariante(c, b),
        "responsibility" => render_responsabilidades(c, b),
        otro => Err(ErrorDiagrama::new(format!(
            "variante no soportada: '{otro}' (hoare, loop_invariant o responsibility)"
        ))),
    }
}

fn render_hoare(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let pre = b
        .get("pre")
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_else(|| "P".to_string());
    let stmt = b
        .get("stmt")
        .or_else(|| b.get("code"))
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_else(|| "S".to_string());
    let post = b
        .get("post")
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_else(|| "Q".to_string());
    let en_blanco = b.get("blank").is_some_and(es_truthy);

    let w_pre = (c.ancho_texto(&pre, 11.0) + 28.0).max(120.0);
    let w_stmt = (c.ancho_texto(&stmt, 11.5) + 28.0).max(120.0);
    let w_post = (c.ancho_texto(&post, 11.0) + 28.0).max(120.0);
    let gap = 36.0;
    let card_h = 56.0;

    let top = encabezado(c, b, "");
    let y0 = top + 14.0;
    let x_pre = 12.0;
    let x_stmt = x_pre + w_pre + gap;
    let x_post = x_stmt + w_stmt + gap;

    let col_pre = color_acento(c, Some("blue"), 0);
    let col_post = color_acento(c, Some("green"), 1);

    // Precondición {P}
    c.add(format!(
        r#"<rect x="{x_pre:.1}" y="{y0:.1}" width="{w_pre:.1}" height="{card_h:.1}" rx="6" fill="{col_pre}" fill-opacity="0.10" stroke="{col_pre}" stroke-width="1.6"/>"#
    ));
    c.t(
        x_pre + w_pre / 2.0,
        y0 + 18.0,
        "{P} Precondición",
        9.5,
        700,
        "textSub",
        "middle",
        SANS,
    );
    c.t(
        x_pre + w_pre / 2.0,
        y0 + 39.0,
        &pre,
        11.0,
        700,
        "textMain",
        "middle",
        MONO,
    );

    // Flecha P -> S
    c.linea(
        x_pre + w_pre + 2.0,
        y0 + card_h / 2.0,
        x_stmt - 3.0,
        y0 + card_h / 2.0,
        "strokeMain",
        1.7,
        Some("main"),
        "",
    );

    // Sentencia S
    c.r(x_stmt, y0, w_stmt, card_h, "fillHeader", 2.0, 6.0);
    c.t(
        x_stmt + w_stmt / 2.0,
        y0 + 18.0,
        "Sentencia / Operación",
        9.5,
        600,
        "textSub",
        "middle",
        SANS,
    );
    c.t(
        x_stmt + w_stmt / 2.0,
        y0 + 39.0,
        &stmt,
        11.5,
        700,
        "textMain",
        "middle",
        MONO,
    );

    // Flecha S -> Q
    c.linea(
        x_stmt + w_stmt + 2.0,
        y0 + card_h / 2.0,
        x_post - 3.0,
        y0 + card_h / 2.0,
        "strokeMain",
        1.7,
        Some("main"),
        "",
    );

    // Postcondición {Q}
    c.add(format!(
        r#"<rect x="{x_post:.1}" y="{y0:.1}" width="{w_post:.1}" height="{card_h:.1}" rx="6" fill="{col_post}" fill-opacity="0.10" stroke="{col_post}" stroke-width="1.6"/>"#
    ));
    c.t(
        x_post + w_post / 2.0,
        y0 + 18.0,
        "{Q} Postcondición",
        9.5,
        700,
        "textSub",
        "middle",
        SANS,
    );
    if en_blanco {
        c.vacio(x_post + 14.0, x_post + w_post - 14.0, y0 + 42.0);
    } else {
        c.t(
            x_post + w_post / 2.0,
            y0 + 39.0,
            &post,
            11.0,
            700,
            "textMain",
            "middle",
            MONO,
        );
    }

    let mut max_y = y0 + card_h + 14.0;
    if let Some(roles) = b.get("roles").and_then(Value::as_object) {
        let y_rol = y0 + card_h + 22.0;
        if let Some(cli) = roles.get("client").filter(|v| !v.is_null()).map(texto) {
            let fam = c.resolver_fuente(SANS).to_string();
            let sz = c.font_size(9.5);
            c.add(format!(
                r#"<text x="{:.1}" y="{y_rol:.1}" text-anchor="middle" font-family="{}" font-size="{sz}" font-weight="700" fill="{col_pre}">Cliente: {}</text>"#,
                x_pre + w_pre / 2.0,
                esc(&fam),
                esc(&cli)
            ));
        }
        if let Some(prov) = roles.get("provider").filter(|v| !v.is_null()).map(texto) {
            let fam = c.resolver_fuente(SANS).to_string();
            let sz = c.font_size(9.5);
            c.add(format!(
                r#"<text x="{:.1}" y="{y_rol:.1}" text-anchor="middle" font-family="{}" font-size="{sz}" font-weight="700" fill="{col_post}">Proveedor: {}</text>"#,
                x_post + w_post / 2.0,
                esc(&fam),
                esc(&prov)
            ));
        }
        max_y = y_rol + 12.0;
    }

    Ok((x_post + w_post + 14.0, max_y))
}

fn render_invariante(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let init = b
        .get("init")
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_else(|| "i = 0, s = 0".to_string());
    let inv = b
        .get("invariant")
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_else(|| "I: invariante".to_string());
    let guard = b
        .get("guard")
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_else(|| "B (guarda)".to_string());
    let body = b
        .get("body")
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_else(|| "cuerpo del lazo".to_string());
    let post = b
        .get("post")
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_else(|| "I ∧ ¬B ⇒ Q".to_string());
    let en_blanco = b.get("blank").is_some_and(es_truthy);

    let box_w = [
        init.as_str(),
        inv.as_str(),
        guard.as_str(),
        body.as_str(),
        post.as_str(),
    ]
    .iter()
    .map(|s| c.ancho_texto(s, 11.0) + 34.0)
    .fold(190.0_f64, f64::max);
    let box_h = 44.0;
    let top = encabezado(c, b, "");
    let x0 = 20.0;
    let mut y = top + 12.0;

    let col_inv = color_acento(c, Some("purple"), 3);
    let col_ok = color_acento(c, Some("green"), 1);

    // 1. Inicialización
    c.r(x0, y, box_w, box_h, "fillCell", 1.5, 5.0);
    c.t(
        x0 + box_w / 2.0,
        y + 16.0,
        "1. Inicialización",
        9.0,
        700,
        "textSub",
        "middle",
        SANS,
    );
    c.t(
        x0 + box_w / 2.0,
        y + 34.0,
        &init,
        11.0,
        700,
        "textMain",
        "middle",
        MONO,
    );
    c.linea(
        x0 + box_w / 2.0,
        y + box_h,
        x0 + box_w / 2.0,
        y + box_h + 18.0,
        "strokeMain",
        1.6,
        Some("main"),
        "",
    );
    y += box_h + 22.0;

    // 2. Invariante I
    let y_inv = y;
    c.add(format!(
        r#"<rect x="{x0:.1}" y="{y_inv:.1}" width="{box_w:.1}" height="{box_h:.1}" rx="6" fill="{col_inv}" fill-opacity="0.12" stroke="{col_inv}" stroke-width="2.0"/>"#
    ));
    c.t(
        x0 + box_w / 2.0,
        y_inv + 16.0,
        "2. Invariante {I}",
        9.0,
        700,
        "textSub",
        "middle",
        SANS,
    );
    if en_blanco {
        c.vacio(x0 + 18.0, x0 + box_w - 18.0, y_inv + 36.0);
    } else {
        c.t(
            x0 + box_w / 2.0,
            y_inv + 34.0,
            &inv,
            11.0,
            700,
            "textMain",
            "middle",
            MONO,
        );
    }

    // Rama derecha: Guarda + Cuerpo -> vuelve a I (Preservación)
    let x_der = x0 + box_w + 48.0;
    let der_w = c
        .ancho_texto(&guard, 10.5)
        .max(c.ancho_texto(&body, 10.5))
        .max(140.0)
        + 28.0;
    c.linea(
        x0 + box_w + 2.0,
        y_inv + box_h / 2.0,
        x_der - 3.0,
        y_inv + box_h / 2.0,
        "accentPrimary",
        1.6,
        Some("main"),
        "",
    );
    c.t(
        (x0 + box_w + x_der) / 2.0,
        y_inv + box_h / 2.0 - 6.0,
        "B = true",
        8.5,
        700,
        "accentPrimary",
        "middle",
        MONO,
    );
    c.r(x_der, y_inv, der_w, box_h + 14.0, "fillBadge", 1.5, 6.0);
    c.t(
        x_der + der_w / 2.0,
        y_inv + 16.0,
        "3. Preservación (I ∧ B)",
        9.0,
        700,
        "textSub",
        "middle",
        SANS,
    );
    c.t(
        x_der + der_w / 2.0,
        y_inv + 33.0,
        &guard,
        10.0,
        600,
        "textSub",
        "middle",
        MONO,
    );
    c.t(
        x_der + der_w / 2.0,
        y_inv + 49.0,
        &body,
        10.5,
        700,
        "textMain",
        "middle",
        MONO,
    );

    // Arco de vuelta a I por arriba
    let y_ret = y_inv - 12.0;
    c.add(format!(
        r#"<path d="M {:.1} {y_inv:.1} L {:.1} {y_ret:.1} L {:.1} {y_ret:.1} L {:.1} {:.1}" fill="none" stroke="{col_inv}" stroke-width="1.5" stroke-dasharray="4 2" marker-end="url(#flecha-main-{})"/>"#,
        x_der + der_w / 2.0,
        x_der + der_w / 2.0,
        x0 + box_w - 24.0,
        x0 + box_w - 24.0,
        y_inv - 2.0,
        c.sufijo
    ));

    // 4. Terminación abajo
    let y_post = y_inv + box_h + 30.0;
    c.linea(
        x0 + box_w / 2.0,
        y_inv + box_h,
        x0 + box_w / 2.0,
        y_post - 3.0,
        "strokeMain",
        1.6,
        Some("main"),
        "",
    );
    c.t(
        x0 + box_w / 2.0 + 8.0,
        y_inv + box_h + 17.0,
        "¬B (sale)",
        9.0,
        700,
        "textSub",
        "start",
        MONO,
    );
    c.add(format!(
        r#"<rect x="{x0:.1}" y="{y_post:.1}" width="{box_w:.1}" height="{box_h:.1}" rx="6" fill="{col_ok}" fill-opacity="0.12" stroke="{col_ok}" stroke-width="1.8"/>"#
    ));
    c.t(
        x0 + box_w / 2.0,
        y_post + 16.0,
        "4. Terminación {Q}",
        9.0,
        700,
        "textSub",
        "middle",
        SANS,
    );
    if en_blanco {
        c.vacio(x0 + 18.0, x0 + box_w - 18.0, y_post + 36.0);
    } else {
        c.t(
            x0 + box_w / 2.0,
            y_post + 34.0,
            &post,
            11.0,
            700,
            "textMain",
            "middle",
            MONO,
        );
    }

    Ok((x_der + der_w + 18.0, y_post + box_h + 14.0))
}

fn render_responsabilidades(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let pre = b
        .get("pre")
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_else(|| "Cumple precondición".to_string());
    let post = b
        .get("post")
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_else(|| "Garantiza postcondición".to_string());
    let en_blanco = b.get("blank").is_some_and(es_truthy);

    let top = encabezado(c, b, "");
    let y0 = top + 10.0;
    let col0_w = 100.0;
    let col_w = c
        .ancho_texto(&pre, 10.5)
        .max(c.ancho_texto(&post, 10.5))
        .max(160.0)
        + 26.0;
    let cab_h = 26.0;
    let row_h = 34.0;
    let x0 = 10.0;

    let encs = ["Parte", "Obligación", "Beneficio"];
    let ws = [col0_w, col_w, col_w];
    let mut cx = x0;
    for (j, e) in encs.iter().enumerate() {
        c.r(cx, y0, ws[j], cab_h, "fillHeader", 1.5, 0.0);
        c.t(
            cx + ws[j] / 2.0,
            y0 + 17.0,
            e,
            10.5,
            700,
            "textMain",
            "middle",
            SANS,
        );
        cx += ws[j];
    }

    let filas = [
        ("Cliente", pre.as_str(), post.as_str()),
        ("Proveedor", post.as_str(), pre.as_str()),
    ];
    for (i, (parte, ob, ben)) in filas.iter().enumerate() {
        let fy = y0 + cab_h + i as f64 * row_h;
        c.r(x0, fy, col0_w, row_h, "fillBadge", 1.2, 0.0);
        c.t(
            x0 + col0_w / 2.0,
            fy + 21.0,
            parte,
            10.5,
            700,
            "textMain",
            "middle",
            SANS,
        );

        c.r(x0 + col0_w, fy, col_w, row_h, "fillCell", 1.2, 0.0);
        c.r(
            x0 + col0_w + col_w,
            fy,
            col_w,
            row_h,
            "fillHighlight",
            1.2,
            0.0,
        );
        if en_blanco {
            c.vacio(x0 + col0_w + 10.0, x0 + col0_w + col_w - 10.0, fy + 23.0);
            c.vacio(
                x0 + col0_w + col_w + 10.0,
                x0 + col0_w + 2.0 * col_w - 10.0,
                fy + 23.0,
            );
        } else {
            c.t(
                x0 + col0_w + col_w / 2.0,
                fy + 21.0,
                ob,
                10.0,
                600,
                "textMain",
                "middle",
                MONO,
            );
            c.t(
                x0 + col0_w + col_w * 1.5,
                fy + 21.0,
                ben,
                10.0,
                600,
                "accentPrimary",
                "middle",
                MONO,
            );
        }
    }

    Ok((
        x0 + col0_w + 2.0 * col_w + 12.0,
        y0 + cab_h + 2.0 * row_h + 12.0,
    ))
}
