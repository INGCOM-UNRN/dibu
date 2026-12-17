//! Mapa de segmentos del proceso (`memory_map`): espacio de direcciones virtuales con
//! permisos (`r-x`, `rw-`), dirección de crecimiento (`up`/`down`) y variante multihilo
//! (`variant: threads`) con múltiples stacks y TLS.

use crate::common::{
    encabezado, es_truthy, texto, Bloque, ErrorDiagrama, Lienzo, Punto, MONO, SANS,
};
use crate::pedagogia::color_acento;
use dibu_core::esc;
use serde_json::Value;

const MAX_SEGMENTOS: usize = 16;
const MAX_HILOS: usize = 4;

struct Segmento {
    nombre: String,
    dir: Option<String>,
    permisos: Option<String>,
    crece: Option<&'static str>, // "up" | "down"
    nota: Option<String>,
    es_hueco: bool,
}

fn leer_segmentos(b: &Bloque) -> Result<Vec<Segmento>, ErrorDiagrama> {
    let Some(arr) = b.get("segments").and_then(Value::as_array) else {
        return Ok(vec![
            Segmento {
                nombre: ".text".into(),
                dir: Some("0x00400000".into()),
                permisos: Some("r-x".into()),
                crece: None,
                nota: Some("código máquina".into()),
                es_hueco: false,
            },
            Segmento {
                nombre: ".data / .bss".into(),
                dir: Some("0x00601000".into()),
                permisos: Some("rw-".into()),
                crece: None,
                nota: Some("variables globales".into()),
                es_hueco: false,
            },
            Segmento {
                nombre: "Heap".into(),
                dir: None,
                permisos: Some("rw-".into()),
                crece: Some("up"),
                nota: Some("malloc / free".into()),
                es_hueco: false,
            },
            Segmento {
                nombre: "Libre".into(),
                dir: None,
                permisos: None,
                crece: None,
                nota: None,
                es_hueco: true,
            },
            Segmento {
                nombre: "Stack".into(),
                dir: Some("0x7fffffff".into()),
                permisos: Some("rw-".into()),
                crece: Some("down"),
                nota: Some("marcos de llamada".into()),
                es_hueco: false,
            },
        ]);
    };
    if arr.is_empty() {
        return Err(ErrorDiagrama::new("'segments' no puede estar vacío"));
    }
    if arr.len() > MAX_SEGMENTOS {
        return Err(ErrorDiagrama::new(format!(
            "hay {} segmentos; el máximo es {MAX_SEGMENTOS}",
            arr.len()
        )));
    }
    let mut out = Vec::with_capacity(arr.len());
    for (idx, item) in arr.iter().enumerate() {
        let Some(obj) = item.as_object() else {
            return Err(ErrorDiagrama::new(format!(
                "segmento {idx}: debe ser un objeto {{name, addr?, perms?, grow?, note?}}"
            )));
        };
        let nombre = obj
            .get("name")
            .filter(|v| !v.is_null())
            .map(texto)
            .unwrap_or_default();
        if nombre.trim().is_empty() {
            return Err(ErrorDiagrama::new(format!("segmento {idx}: falta 'name'")));
        }
        let es_hueco = obj
            .get("kind")
            .and_then(Value::as_str)
            .is_some_and(|k| k == "gap" || k == "free");
        let crece = match obj.get("grow").and_then(Value::as_str) {
            Some("up") | Some("arriba") => Some("up"),
            Some("down") | Some("abajo") => Some("down"),
            _ => None,
        };
        out.push(Segmento {
            nombre,
            dir: obj
                .get("addr")
                .or_else(|| obj.get("address"))
                .filter(|v| !v.is_null())
                .map(texto),
            permisos: obj.get("perms").filter(|v| !v.is_null()).map(texto),
            crece,
            nota: obj.get("note").filter(|v| !v.is_null()).map(texto),
            es_hueco,
        });
    }
    Ok(out)
}

pub fn render(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let variante = b
        .get("variant")
        .and_then(Value::as_str)
        .unwrap_or("process");
    if variante != "process" && variante != "threads" {
        return Err(ErrorDiagrama::new(format!(
            "variante no soportada: '{variante}' (process o threads)"
        )));
    }
    let mut segmentos = leer_segmentos(b)?;
    let direccion = b
        .get("direction")
        .and_then(Value::as_str)
        .unwrap_or("low_to_high");
    // En `low_to_high`, las direcciones bajas van abajo y las altas arriba (orden visual invertido).
    if direccion == "low_to_high" {
        segmentos.reverse();
    }
    let en_blanco = b.get("blank").is_some_and(es_truthy);

    let hilos: Vec<String> = if variante == "threads" {
        match b.get("threads").and_then(Value::as_array) {
            Some(a) if !a.is_empty() => a.iter().take(MAX_HILOS).map(texto).collect(),
            _ => vec!["Hilo 1".to_string(), "Hilo 2".to_string()],
        }
    } else {
        Vec::new()
    };

    let x_dir = 84.0;
    let x_box = x_dir + 12.0;
    let box_w = if variante == "threads" { 260.0 } else { 220.0 };
    let top = encabezado(c, b, "");
    let mut y = top + 16.0;
    let mut max_x = x_box + box_w + 18.0;

    // Indicador de dirección en el margen izquierdo
    let etiq_arriba = if direccion == "low_to_high" {
        "dir. altas"
    } else {
        "dir. bajas"
    };
    let etiq_abajo = if direccion == "low_to_high" {
        "dir. bajas"
    } else {
        "dir. altas"
    };
    c.t(
        x_dir,
        y - 4.0,
        etiq_arriba,
        9.0,
        600,
        "textMuted",
        "end",
        SANS,
    );

    // En `variant: threads`, dibujar primero las pilas + TLS privadas de cada hilo arriba.
    if variante == "threads" {
        let n = hilos.len();
        let gap_h = 8.0;
        let tw = (box_w - gap_h * (n.saturating_sub(1)) as f64) / n as f64;
        let stack_h = 44.0;
        let tls_h = 22.0;
        for (i, h) in hilos.iter().enumerate() {
            let hx = x_box + i as f64 * (tw + gap_h);
            let col = color_acento(c, None, i);
            c.add(format!(
                r#"<rect x="{hx:.1}" y="{y:.1}" width="{tw:.1}" height="{stack_h:.1}" rx="3" fill="{col}" fill-opacity="0.12" stroke="{col}" stroke-width="1.5"/>"#
            ));
            c.t(
                hx + tw / 2.0,
                y + 18.0,
                &format!("Stack {h}"),
                10.0,
                700,
                "textMain",
                "middle",
                MONO,
            );
            c.t(
                hx + tw / 2.0,
                y + 34.0,
                "↓ crece abajo",
                8.5,
                600,
                "textSub",
                "middle",
                SANS,
            );
            let y_tls = y + stack_h + 2.0;
            c.r(hx, y_tls, tw, tls_h, "fillBadge", 1.1, 2.0);
            c.t(
                hx + tw / 2.0,
                y_tls + 14.5,
                "TLS",
                9.0,
                600,
                "textSub",
                "middle",
                MONO,
            );
        }
        c.t(
            x_box + box_w + 12.0,
            y + 24.0,
            "pilas privadas + TLS",
            10.0,
            600,
            "textSub",
            "start",
            SANS,
        );
        max_x = max_x.max(x_box + box_w + 140.0);
        y += stack_h + tls_h + 10.0;
    }

    for (idx, seg) in segmentos.iter().enumerate() {
        // En `variant: threads`, omitir un segmento "Stack" duplicado si ya dibujamos las pilas por hilo
        if variante == "threads" && seg.nombre.eq_ignore_ascii_case("stack") {
            continue;
        }
        let h = if seg.es_hueco { 36.0 } else { 42.0 };
        if let Some(ref d) = seg.dir {
            c.t(
                x_dir,
                y + h / 2.0 + 3.5,
                d,
                9.5,
                600,
                "textSub",
                "end",
                MONO,
            );
        }
        if seg.es_hueco {
            c.add(format!(
                r#"<rect x="{x_box:.1}" y="{y:.1}" width="{box_w:.1}" height="{h:.1}" fill="none" stroke="{}" stroke-width="1.2" stroke-dasharray="5 3"/>"#,
                c.pal.stroke_muted
            ));
            c.t(
                x_box + box_w / 2.0,
                y + h / 2.0 + 4.0,
                &seg.nombre,
                10.0,
                500,
                "textMuted",
                "middle",
                SANS,
            );
        } else {
            let col = color_acento(c, None, idx);
            c.add(format!(
                r#"<rect x="{x_box:.1}" y="{y:.1}" width="{box_w:.1}" height="{h:.1}" fill="{col}" fill-opacity="0.10" stroke="{}" stroke-width="1.5"/>"#,
                c.pal.stroke_main
            ));
            if en_blanco {
                c.vacio(x_box + 16.0, x_box + box_w - 16.0, y + h / 2.0 + 5.0);
            } else {
                c.t(
                    x_box + 12.0,
                    y + h / 2.0 + 4.5,
                    &seg.nombre,
                    12.0,
                    700,
                    "textMain",
                    "start",
                    MONO,
                );
                if let Some(ref p) = seg.permisos {
                    let pw = c.ancho_texto(p, 9.5) + 10.0;
                    let px = x_box + box_w - pw - 8.0;
                    let py = y + h / 2.0 - 8.0;
                    c.r(px, py, pw, 16.0, "fillBadge", 0.9, 3.0);
                    c.t(
                        px + pw / 2.0,
                        py + 11.5,
                        p,
                        9.5,
                        700,
                        "textSub",
                        "middle",
                        MONO,
                    );
                }
                if let Some(dir_crece) = seg.crece {
                    let flecha = if dir_crece == "up" { "↑" } else { "↓" };
                    let cx = x_box + box_w / 2.0 + 18.0;
                    let fam = c.resolver_fuente(SANS).to_string();
                    let sz = c.font_size(14.0);
                    c.add(format!(
                        r#"<text x="{cx:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="{sz}" font-weight="700" fill="{col}">{}</text>"#,
                        y + h / 2.0 + 5.0,
                        esc(&fam),
                        flecha
                    ));
                }
            }
        }
        if let Some(ref nota) = seg.nota {
            if !en_blanco {
                c.t(
                    x_box + box_w + 12.0,
                    y + h / 2.0 + 4.0,
                    nota,
                    10.0,
                    500,
                    "textSub",
                    "start",
                    SANS,
                );
                max_x = max_x.max(x_box + box_w + 20.0 + c.ancho_texto(nota, 10.0));
            }
        }
        y += h;
    }

    c.t(
        x_dir,
        y + 12.0,
        etiq_abajo,
        9.0,
        600,
        "textMuted",
        "end",
        SANS,
    );
    Ok((max_x, y + 20.0))
}
