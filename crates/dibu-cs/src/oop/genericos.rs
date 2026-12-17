//! Varianza de genéricos, regla PECS y *type erasure* (`generics_variance`).

use crate::common::{
    encabezado, es_truthy, texto, Bloque, ErrorDiagrama, Lienzo, Punto, MONO, SANS,
};
use crate::pedagogia::color_acento;
use dibu_core::esc;
use serde_json::Value;

pub fn render(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let variante = b
        .get("variant")
        .and_then(Value::as_str)
        .unwrap_or("variance");
    match variante {
        "variance" => render_varianza(c, b),
        "pecs" => render_pecs(c, b),
        "erasure" => render_erasure(c, b),
        otro => Err(ErrorDiagrama::new(format!(
            "variante no soportada: '{otro}' (variance, pecs o erasure)"
        ))),
    }
}

fn render_varianza(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let base = b
        .get("base")
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_else(|| "Animal".to_string());
    let sub = b
        .get("sub")
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_else(|| "Perro".to_string());
    let cont = b
        .get("container")
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_else(|| "List".to_string());
    let en_blanco = b.get("blank").is_some_and(es_truthy);

    let casos: Vec<(String, String, String, String)> =
        match b.get("cases").and_then(Value::as_array) {
            Some(arr) if !arr.is_empty() => arr
                .iter()
                .filter_map(Value::as_object)
                .map(|o| {
                    (
                        o.get("left").map(texto).unwrap_or_default(),
                        o.get("right").map(texto).unwrap_or_default(),
                        o.get("relation")
                            .and_then(Value::as_str)
                            .unwrap_or("invariant")
                            .to_string(),
                        o.get("label")
                            .filter(|v| !v.is_null())
                            .map(texto)
                            .unwrap_or_default(),
                    )
                })
                .collect(),
            _ => vec![
                (
                    format!("{cont}<{sub}>"),
                    format!("{cont}<{base}>"),
                    "invariant".into(),
                    "Invariante (error de compilación)".into(),
                ),
                (
                    format!("{cont}<{sub}>"),
                    format!("{cont}<? extends {base}>"),
                    "subtype".into(),
                    "Covariante (lectura / Producer)".into(),
                ),
                (
                    format!("{cont}<{base}>"),
                    format!("{cont}<? super {sub}>"),
                    "subtype".into(),
                    "Contravariante (escritura / Consumer)".into(),
                ),
            ],
        };

    let top = encabezado(c, b, &format!("Subtipado base: {sub} <: {base}"));
    let x0 = 14.0;
    let mut y = top + 14.0;
    let box_w = casos
        .iter()
        .flat_map(|(l, r, _, _)| [l.as_str(), r.as_str()])
        .map(|s| c.ancho_texto(s, 11.0) + 22.0)
        .fold(156.0_f64, f64::max);
    let box_h = 32.0;
    let gap = 74.0;

    let col_ok = color_acento(c, Some("green"), 1);
    let col_err = color_acento(c, Some("red"), 4);
    let mut max_x = x0 + box_w * 2.0 + gap + 20.0;

    for (izq, der, rel, etiq) in &casos {
        let es_inv = rel == "invariant" || rel == "invariante";
        let col = if es_inv { &col_err } else { &col_ok };

        c.r(x0, y, box_w, box_h, "fillCell", 1.4, 5.0);
        c.t(
            x0 + box_w / 2.0,
            y + 20.0,
            izq,
            11.0,
            700,
            "textMain",
            "middle",
            MONO,
        );

        let x_der = x0 + box_w + gap;
        c.r(x_der, y, box_w, box_h, "fillHeader", 1.4, 5.0);
        c.t(
            x_der + box_w / 2.0,
            y + 20.0,
            der,
            11.0,
            700,
            "textMain",
            "middle",
            MONO,
        );

        let ym = y + box_h / 2.0;
        if en_blanco {
            c.linea(
                x0 + box_w + 6.0,
                ym,
                x_der - 6.0,
                ym,
                "strokeMuted",
                1.4,
                None,
                "4 3",
            );
            c.t(
                (x0 + box_w + x_der) / 2.0,
                ym - 6.0,
                "?",
                11.0,
                700,
                "textMuted",
                "middle",
                MONO,
            );
        } else {
            let sym = if es_inv { "⊄" } else { "<:" };
            let dash = if es_inv {
                r#" stroke-dasharray="4 3""#
            } else {
                ""
            };
            c.add(format!(
                r#"<line x1="{:.1}" y1="{ym:.1}" x2="{:.1}" y2="{ym:.1}" stroke="{col}" stroke-width="1.8"{dash}/>"#,
                x0 + box_w + 4.0,
                x_der - 8.0
            ));
            if !es_inv {
                c.add(format!(
                    r#"<polygon points="{:.1},{ym:.1} {:.1},{:.1} {:.1},{:.1}" fill="{col}"/>"#,
                    x_der - 2.0,
                    x_der - 9.0,
                    ym - 4.0,
                    x_der - 9.0,
                    ym + 4.0
                ));
            }
            let fam = c.resolver_fuente(MONO).to_string();
            let sz = c.font_size(11.0);
            c.add(format!(
                r#"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="{sz}" font-weight="700" fill="{col}">{}</text>"#,
                (x0 + box_w + x_der) / 2.0,
                ym - 6.0,
                esc(&fam),
                esc(sym)
            ));
        }

        if !etiq.is_empty() && !en_blanco {
            let lx = x_der + box_w + 14.0;
            let fam = c.resolver_fuente(SANS).to_string();
            let sz = c.font_size(10.0);
            c.add(format!(
                r#"<text x="{lx:.1}" y="{:.1}" text-anchor="start" font-family="{}" font-size="{sz}" font-weight="600" fill="{col}">{}</text>"#,
                ym + 4.0,
                esc(&fam),
                esc(etiq)
            ));
            max_x = max_x.max(lx + c.ancho_texto(etiq, 10.0) + 12.0);
        }
        y += box_h + 16.0;
    }

    Ok((max_x, y + 4.0))
}

fn render_pecs(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let tipo = b
        .get("base")
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_else(|| "T".to_string());
    let top = encabezado(c, b, "Regla PECS: Producer Extends · Consumer Super");
    let x0 = 14.0;
    let y0 = top + 12.0;
    let cw = 210.0;
    let ch = 92.0;
    let gap = 22.0;

    let col_p = color_acento(c, Some("blue"), 0);
    let col_c = color_acento(c, Some("green"), 1);

    // Producer Extends
    c.add(format!(
        r#"<rect x="{x0:.1}" y="{y0:.1}" width="{cw:.1}" height="{ch:.1}" rx="6" fill="{col_p}" fill-opacity="0.10" stroke="{col_p}" stroke-width="1.8"/>"#
    ));
    c.t(
        x0 + cw / 2.0,
        y0 + 20.0,
        "Producer → Extends",
        11.0,
        700,
        "textMain",
        "middle",
        SANS,
    );
    c.t(
        x0 + cw / 2.0,
        y0 + 42.0,
        &format!("List<? extends {tipo}>"),
        11.5,
        700,
        "accentPrimary",
        "middle",
        MONO,
    );
    c.t(
        x0 + cw / 2.0,
        y0 + 64.0,
        &format!("✓ leer como {tipo}"),
        10.0,
        600,
        "textMain",
        "middle",
        MONO,
    );
    c.t(
        x0 + cw / 2.0,
        y0 + 80.0,
        "✕ no permite add(x)",
        9.5,
        600,
        "textMuted",
        "middle",
        MONO,
    );

    // Consumer Super
    let x1 = x0 + cw + gap;
    c.add(format!(
        r#"<rect x="{x1:.1}" y="{y0:.1}" width="{cw:.1}" height="{ch:.1}" rx="6" fill="{col_c}" fill-opacity="0.10" stroke="{col_c}" stroke-width="1.8"/>"#
    ));
    c.t(
        x1 + cw / 2.0,
        y0 + 20.0,
        "Consumer → Super",
        11.0,
        700,
        "textMain",
        "middle",
        SANS,
    );
    c.t(
        x1 + cw / 2.0,
        y0 + 42.0,
        &format!("List<? super {tipo}>"),
        11.5,
        700,
        "accentPrimary",
        "middle",
        MONO,
    );
    c.t(
        x1 + cw / 2.0,
        y0 + 64.0,
        &format!("✓ escribir add({tipo})"),
        10.0,
        600,
        "textMain",
        "middle",
        MONO,
    );
    c.t(
        x1 + cw / 2.0,
        y0 + 80.0,
        "leer solo como Object",
        9.5,
        600,
        "textMuted",
        "middle",
        MONO,
    );

    Ok((x1 + cw + 14.0, y0 + ch + 14.0))
}

fn render_erasure(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let fuente = b
        .get("source")
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_else(|| {
            "Caja<String> c = new Caja<>(\"hola\");\nString s = c.obtener();".to_string()
        });
    let bytecode = b
        .get("bytecode")
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_else(|| {
            "Caja c = new Caja(\"hola\");\nString s = (String) c.obtener();".to_string()
        });
    let en_blanco = b.get("blank").is_some_and(es_truthy);

    let l_src: Vec<&str> = fuente.lines().collect();
    let l_bc: Vec<&str> = bytecode.lines().collect();
    let w_src = l_src
        .iter()
        .map(|s| c.ancho_texto(s, 10.5) + 24.0)
        .fold(180.0_f64, f64::max);
    let w_bc = l_bc
        .iter()
        .map(|s| c.ancho_texto(s, 10.5) + 24.0)
        .fold(180.0_f64, f64::max);
    let h_box = 28.0 + (l_src.len().max(l_bc.len()) as f64) * 19.0 + 10.0;

    let top = encabezado(c, b, "Type Erasure (compilador javac)");
    let x0 = 12.0;
    let y0 = top + 12.0;
    let gap = 72.0;

    c.r(x0, y0, w_src, h_box, "fillCell", 1.5, 5.0);
    c.r(x0, y0, w_src, 24.0, "fillHeader", 1.5, 5.0);
    c.t(
        x0 + 10.0,
        y0 + 16.0,
        "Código fuente (.java)",
        10.0,
        700,
        "textMain",
        "start",
        SANS,
    );
    for (i, l) in l_src.iter().enumerate() {
        c.t(
            x0 + 10.0,
            y0 + 42.0 + i as f64 * 19.0,
            l,
            10.5,
            600,
            "textMain",
            "start",
            MONO,
        );
    }

    let x1 = x0 + w_src + gap;
    let ym = y0 + h_box / 2.0;
    c.linea(
        x0 + w_src + 4.0,
        ym,
        x1 - 4.0,
        ym,
        "accentPrimary",
        1.8,
        Some("main"),
        "",
    );
    c.t(
        (x0 + w_src + x1) / 2.0,
        ym - 8.0,
        "javac",
        10.0,
        700,
        "accentPrimary",
        "middle",
        MONO,
    );

    c.r(x1, y0, w_bc, h_box, "fillHighlight", 1.5, 5.0);
    c.r(x1, y0, w_bc, 24.0, "fillHeader", 1.5, 5.0);
    c.t(
        x1 + 10.0,
        y0 + 16.0,
        "Bytecode borrado (.class)",
        10.0,
        700,
        "textMain",
        "start",
        SANS,
    );
    for (i, l) in l_bc.iter().enumerate() {
        let ly = y0 + 42.0 + i as f64 * 19.0;
        if en_blanco {
            c.vacio(x1 + 10.0, x1 + w_bc - 14.0, ly + 2.0);
        } else {
            c.t(x1 + 10.0, ly, l, 10.5, 600, "textMain", "start", MONO);
        }
    }

    Ok((x1 + w_bc + 14.0, y0 + h_box + 14.0))
}
