//! Flujos estándar, redirecciones y cursor `FILE *` (`stream_io`):
//! - `variant: std_streams`: descriptores `0: stdin`, `1: stdout`, `2: stderr`, redirecciones y filtros.
//! - `variant: file_cursor`: buffer en RAM + registros/bytes en disco + cursor y anclas `SEEK_SET`/`SEEK_CUR`/`SEEK_END`.

use crate::common::{encabezado, es_truthy, texto, Bloque, ErrorDiagrama, Lienzo, Punto, MONO};
use crate::pedagogia::color_acento;
use dibu_core::esc;
use serde_json::Value;

pub fn render(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let defecto = if b.contains_key("records") || b.contains_key("file") {
        "file_cursor"
    } else {
        "std_streams"
    };
    let variante = b.get("variant").and_then(Value::as_str).unwrap_or(defecto);
    match variante {
        "std_streams" => render_std_streams(c, b),
        "file_cursor" => render_file_cursor(c, b),
        otro => Err(ErrorDiagrama::new(format!(
            "variante no soportada: '{otro}' (std_streams o file_cursor)"
        ))),
    }
}

fn render_std_streams(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let en_blanco = b.get("blank").is_some_and(es_truthy);
    let proceso = b
        .get("process")
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_else(|| "./programa".to_string());
    let stdin_src = b
        .get("stdin")
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_else(|| "teclado".to_string());
    let stdout_dst = b
        .get("stdout")
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_else(|| "pantalla".to_string());
    let stderr_dst = b
        .get("stderr")
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_else(|| "pantalla (errores)".to_string());

    let top = encabezado(c, b, "");
    let y_mid = top + 58.0;
    let src_w = (c.ancho_texto(&stdin_src, 10.5) + 24.0).max(96.0);
    let proc_w = (c.ancho_texto(&proceso, 12.5) + 34.0).max(130.0);
    let dst_w = c
        .ancho_texto(&stdout_dst, 10.5)
        .max(c.ancho_texto(&stderr_dst, 10.5))
        .max(100.0)
        + 24.0;

    let x_src = 12.0;
    let x_proc = x_src + src_w + 78.0;
    let x_dst = x_proc + proc_w + 86.0;

    // Origen stdin
    c.r(x_src, y_mid - 18.0, src_w, 36.0, "fillCell", 1.4, 5.0);
    c.t(
        x_src + src_w / 2.0,
        y_mid + 4.0,
        &stdin_src,
        10.5,
        600,
        "textMain",
        "middle",
        MONO,
    );

    // Flecha fd 0: stdin
    c.linea(
        x_src + src_w + 2.0,
        y_mid,
        x_proc - 3.0,
        y_mid,
        "accentPrimary",
        1.8,
        Some("main"),
        "",
    );
    c.t(
        (x_src + src_w + x_proc) / 2.0,
        y_mid - 7.0,
        "0: stdin",
        9.5,
        700,
        "accentPrimary",
        "middle",
        MONO,
    );

    // Caja proceso
    c.r(x_proc, y_mid - 34.0, proc_w, 68.0, "fillHeader", 2.0, 8.0);
    c.t(
        x_proc + proc_w / 2.0,
        y_mid + 4.5,
        &proceso,
        12.5,
        700,
        "textMain",
        "middle",
        MONO,
    );

    // Salida fd 1: stdout (arriba)
    let y_out = y_mid - 20.0;
    c.linea(
        x_proc + proc_w + 2.0,
        y_out,
        x_dst - 3.0,
        y_out,
        "accentPrimary",
        1.8,
        Some("main"),
        "",
    );
    c.t(
        (x_proc + proc_w + x_dst) / 2.0,
        y_out - 7.0,
        "1: stdout",
        9.5,
        700,
        "accentPrimary",
        "middle",
        MONO,
    );
    c.r(x_dst, y_out - 15.0, dst_w, 30.0, "fillHighlight", 1.4, 5.0);
    if en_blanco {
        c.vacio(x_dst + 10.0, x_dst + dst_w - 10.0, y_out + 5.0);
    } else {
        c.t(
            x_dst + dst_w / 2.0,
            y_out + 4.0,
            &stdout_dst,
            10.5,
            600,
            "textMain",
            "middle",
            MONO,
        );
    }

    // Salida fd 2: stderr (abajo)
    let y_err = y_mid + 24.0;
    let col_err = color_acento(c, Some("red"), 4);
    c.add(format!(
        r#"<line x1="{:.1}" y1="{y_err:.1}" x2="{:.1}" y2="{y_err:.1}" stroke="{col_err}" stroke-width="1.8" stroke-dasharray="5 3"/>"#,
        x_proc + proc_w + 2.0,
        x_dst - 6.0
    ));
    c.add(format!(
        r#"<polygon points="{:.1},{y_err:.1} {:.1},{:.1} {:.1},{:.1}" fill="{col_err}"/>"#,
        x_dst - 1.0,
        x_dst - 8.0,
        y_err - 3.5,
        x_dst - 8.0,
        y_err + 3.5
    ));
    let fam = c.resolver_fuente(MONO).to_string();
    let sz = c.font_size(9.5);
    c.add(format!(
        r#"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="{sz}" font-weight="700" fill="{col_err}">2: stderr</text>"#,
        (x_proc + proc_w + x_dst) / 2.0,
        y_err - 7.0,
        esc(&fam)
    ));
    c.add(format!(
        r#"<rect x="{x_dst:.1}" y="{:.1}" width="{dst_w:.1}" height="30.0" rx="5" fill="{col_err}" fill-opacity="0.10" stroke="{col_err}" stroke-width="1.4"/>"#,
        y_err - 15.0
    ));
    if en_blanco {
        c.vacio(x_dst + 10.0, x_dst + dst_w - 10.0, y_err + 5.0);
    } else {
        c.t(
            x_dst + dst_w / 2.0,
            y_err + 4.0,
            &stderr_dst,
            10.5,
            600,
            "textMain",
            "middle",
            MONO,
        );
    }

    Ok((x_dst + dst_w + 16.0, y_err + 30.0))
}

fn render_file_cursor(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let archivo = b
        .get("file")
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_else(|| "datos.bin".to_string());
    let registros: Vec<String> = match b.get("records").and_then(Value::as_array) {
        Some(a) if !a.is_empty() => a.iter().take(12).map(texto).collect(),
        _ => vec![
            "reg[0]".into(),
            "reg[1]".into(),
            "reg[2]".into(),
            "reg[3]".into(),
        ],
    };
    let rec_size = b.get("recordSize").and_then(Value::as_u64).unwrap_or(16);
    let cursor = b
        .get("cursor")
        .and_then(Value::as_u64)
        .map(|u| (u as usize).min(registros.len()))
        .unwrap_or(0);
    let en_blanco = b.get("blank").is_some_and(es_truthy);
    let con_buffer = b.get("buffer").filter(|v| !v.is_null()).map(texto);

    let sub = format!("FILE * → {archivo} ({rec_size} B/registro)");
    let top = encabezado(c, b, &sub);
    let mut y = top + 14.0;
    let x0 = 20.0;
    let cw = registros
        .iter()
        .map(|r| c.ancho_texto(r, 11.0) + 22.0)
        .fold(76.0_f64, f64::max);
    let ch = 42.0;

    if let Some(ref buf) = con_buffer {
        let bw = (c.ancho_texto(buf, 10.5) + 90.0).max(200.0);
        c.r(x0, y, bw, 28.0, "fillBadge", 1.3, 4.0);
        c.t(
            x0 + 10.0,
            y + 18.0,
            &format!("Buffer RAM: {buf}"),
            10.5,
            600,
            "textMain",
            "start",
            MONO,
        );
        y += 42.0;
    }

    let y_cells = y + 28.0;
    let n = registros.len();
    for (i, rec) in registros.iter().enumerate() {
        let cx = x0 + i as f64 * cw;
        c.t(
            cx,
            y_cells - 6.0,
            &format!("+{}", i as u64 * rec_size),
            9.0,
            600,
            "textMuted",
            "start",
            MONO,
        );
        c.r(
            cx,
            y_cells,
            cw,
            ch,
            if i == cursor {
                "fillHighlight"
            } else {
                "fillCell"
            },
            1.5,
            0.0,
        );
        c.t(
            cx + cw / 2.0,
            y_cells + ch / 2.0 + 4.5,
            rec,
            11.0,
            700,
            "textMain",
            "middle",
            MONO,
        );
    }
    // Marca EOF al final
    let x_eof = x0 + n as f64 * cw;
    c.t(
        x_eof,
        y_cells - 6.0,
        &format!("+{} (EOF)", n as u64 * rec_size),
        9.0,
        600,
        "textMuted",
        "start",
        MONO,
    );

    // Cursor actual arriba
    let x_cur = x0 + cursor as f64 * cw;
    let cur_lbl = if en_blanco {
        "cursor: ____".to_string()
    } else {
        format!("cursor ({}B)", cursor as u64 * rec_size)
    };
    let bw = c.ancho_texto(&cur_lbl, 9.5) + 12.0;
    c.r(
        x_cur - bw / 2.0,
        y_cells - 36.0,
        bw,
        17.0,
        "fillBadge",
        1.1,
        3.0,
    );
    c.t(
        x_cur,
        y_cells - 24.5,
        &cur_lbl,
        9.5,
        700,
        "accentPrimary",
        "middle",
        MONO,
    );
    c.linea(
        x_cur,
        y_cells - 19.0,
        x_cur,
        y_cells - 2.0,
        "accentPrimary",
        1.6,
        Some("main"),
        "",
    );

    let mut max_y = y_cells + ch + 18.0;
    let mut max_x = x_eof + 64.0;

    // Anclas SEEK_SET / SEEK_CUR / SEEK_END debajo
    if let Some(arr) = b.get("anchors").and_then(Value::as_array) {
        let y_anc = y_cells + ch + 26.0;
        for (ai, item) in arr.iter().enumerate() {
            if let Some(obj) = item.as_object() {
                let kind = obj
                    .get("kind")
                    .filter(|v| !v.is_null())
                    .map(texto)
                    .unwrap_or_else(|| "SEEK_SET".to_string());
                let idx = obj
                    .get("index")
                    .and_then(Value::as_u64)
                    .map(|u| (u as usize).min(n))
                    .unwrap_or(0);
                let ax = x0 + idx as f64 * cw;
                let col = color_acento(c, None, ai);
                c.add(format!(
                    r#"<line x1="{ax:.1}" y1="{:.1}" x2="{ax:.1}" y2="{:.1}" stroke="{col}" stroke-width="1.5" stroke-dasharray="3 2"/>"#,
                    y_cells + ch + 2.0,
                    y_anc - 10.0
                ));
                let fam = c.resolver_fuente(MONO).to_string();
                let sz = c.font_size(9.5);
                c.add(format!(
                    r#"<text x="{ax:.1}" y="{y_anc:.1}" text-anchor="middle" font-family="{}" font-size="{sz}" font-weight="700" fill="{col}">{}</text>"#,
                    esc(&fam),
                    esc(&kind)
                ));
                if let Some(lbl) = obj.get("label").filter(|v| !v.is_null()).map(texto) {
                    if !en_blanco {
                        c.t(ax, y_anc + 14.0, &lbl, 9.0, 600, "textSub", "middle", MONO);
                        max_y = max_y.max(y_anc + 22.0);
                    }
                }
                max_x = max_x.max(ax + 54.0);
                max_y = max_y.max(y_anc + 12.0);
            }
        }
    }

    Ok((max_x, max_y))
}
