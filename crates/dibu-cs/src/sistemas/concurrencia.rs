//! Cronograma de concurrencia (`concurrency_timeline`): carriles por hilo con eventos,
//! secciones críticas, esperas bloqueadas, *data races*, barreras y señales entre hilos.

use crate::common::{
    encabezado, es_truthy, texto, Bloque, ErrorDiagrama, Lienzo, Punto, MONO, SANS,
};
use crate::pedagogia::color_acento;
use dibu_core::esc;
use serde_json::Value;

const MAX_HILOS: usize = 6;
const MAX_EVENTOS: usize = 24;

#[derive(Clone, Copy, PartialEq, Eq)]
enum EstadoEvento {
    Normal,
    Critico,
    Bloqueado,
    Carrera,
    Barrera,
}

struct EventoHilo {
    t: usize,
    hilo_idx: usize,
    op: String,
    estado: EstadoEvento,
    destino_idx: Option<usize>,
    nota: Option<String>,
}

pub fn render(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let variante = b.get("variant").and_then(Value::as_str).unwrap_or("mutex");
    if !matches!(
        variante,
        "race" | "mutex" | "condvar" | "barrier" | "rwlock"
    ) {
        return Err(ErrorDiagrama::new(format!(
            "variante no soportada: '{variante}' (race, mutex, condvar, barrier o rwlock)"
        )));
    }
    let Some(hilos_arr) = b.get("threads").and_then(Value::as_array) else {
        return Err(ErrorDiagrama::new("falta 'threads' (lista de hilos)"));
    };
    if hilos_arr.is_empty() || hilos_arr.len() > MAX_HILOS {
        return Err(ErrorDiagrama::new(format!(
            "'threads' debe tener entre 1 y {MAX_HILOS} hilos"
        )));
    }
    let hilos: Vec<String> = hilos_arr.iter().map(texto).collect();
    let Some(ev_arr) = b.get("events").and_then(Value::as_array) else {
        return Err(ErrorDiagrama::new("falta 'events' (lista de eventos)"));
    };
    if ev_arr.is_empty() || ev_arr.len() > MAX_EVENTOS {
        return Err(ErrorDiagrama::new(format!(
            "'events' debe tener entre 1 y {MAX_EVENTOS} eventos"
        )));
    }
    let en_blanco = b.get("blank").is_some_and(es_truthy);

    let mut eventos = Vec::with_capacity(ev_arr.len());
    for (idx, item) in ev_arr.iter().enumerate() {
        let Some(obj) = item.as_object() else {
            return Err(ErrorDiagrama::new(format!(
                "evento {idx}: debe ser un objeto"
            )));
        };
        let t = obj.get("t").and_then(Value::as_u64).unwrap_or(idx as u64) as usize;
        let h_nom = obj
            .get("thread")
            .filter(|v| !v.is_null())
            .map(texto)
            .unwrap_or_default();
        let Some(hilo_idx) = hilos.iter().position(|h| h == &h_nom) else {
            return Err(ErrorDiagrama::new(format!(
                "evento {idx}: hilo '{h_nom}' no está en 'threads'"
            )));
        };
        let op = obj
            .get("op")
            .filter(|v| !v.is_null())
            .map(texto)
            .unwrap_or_default();
        let estado = match obj.get("state").and_then(Value::as_str) {
            Some("critical") | Some("critico") => EstadoEvento::Critico,
            Some("blocked") | Some("bloqueado") => EstadoEvento::Bloqueado,
            Some("race") | Some("carrera") => EstadoEvento::Carrera,
            Some("barrier") | Some("barrera") => EstadoEvento::Barrera,
            _ => EstadoEvento::Normal,
        };
        let destino_idx = obj
            .get("target")
            .filter(|v| !v.is_null())
            .map(texto)
            .and_then(|t_nom| hilos.iter().position(|h| h == &t_nom));
        let nota = obj.get("note").filter(|v| !v.is_null()).map(texto);
        eventos.push(EventoHilo {
            t,
            hilo_idx,
            op,
            estado,
            destino_idx,
            nota,
        });
    }

    let max_t = eventos.iter().map(|e| e.t).max().unwrap_or(0);
    let max_hilo_w = hilos
        .iter()
        .map(|h| c.ancho_texto(h, 11.0))
        .fold(76.0_f64, f64::max);
    let x_ini = max_hilo_w + 26.0;
    let paso_x = eventos
        .iter()
        .map(|e| c.ancho_texto(&e.op, 9.5) + 22.0)
        .fold(86.0_f64, f64::max)
        .min(132.0);
    let carril_h = 56.0;

    let top = encabezado(c, b, "");
    let y0 = top + 24.0;
    let total_w = (max_t + 1) as f64 * paso_x;

    // Marcas de tiempo t=0..max_t
    for t in 0..=max_t {
        let tx = x_ini + t as f64 * paso_x + paso_x / 2.0;
        c.t(
            tx,
            y0 - 8.0,
            &format!("t{t}"),
            9.5,
            600,
            "textMuted",
            "middle",
            MONO,
        );
        c.add(format!(
            r#"<line x1="{tx:.1}" y1="{y0:.1}" x2="{tx:.1}" y2="{:.1}" stroke="{}" stroke-width="0.9" stroke-dasharray="2 3" stroke-opacity="0.45"/>"#,
            y0 + hilos.len() as f64 * carril_h,
            c.pal.stroke_muted
        ));
    }

    // Carriles de hilos
    for (hi, h_nom) in hilos.iter().enumerate() {
        let ym = y0 + hi as f64 * carril_h + carril_h / 2.0;
        c.t(
            x_ini - 10.0,
            ym + 4.0,
            h_nom,
            11.0,
            700,
            "textMain",
            "end",
            MONO,
        );
        c.linea(
            x_ini,
            ym,
            x_ini + total_w,
            ym,
            "strokeSub",
            1.3,
            Some("sub"),
            "",
        );
    }

    let col_crit = color_acento(c, Some("green"), 1);
    let col_race = color_acento(c, Some("red"), 4);
    let col_sig = color_acento(c, Some("amber"), 2);

    // Eventos sobre cada carril
    for ev in &eventos {
        let cx = x_ini + ev.t as f64 * paso_x + paso_x / 2.0;
        let ym = y0 + ev.hilo_idx as f64 * carril_h + carril_h / 2.0;
        let pw = (c.ancho_texto(&ev.op, 9.5) + 14.0).max(58.0);
        let ph = 22.0;
        let rx = cx - pw / 2.0;
        let ry = ym - ph / 2.0;

        match ev.estado {
            EstadoEvento::Critico => {
                c.add(format!(
                    r#"<rect x="{rx:.1}" y="{ry:.1}" width="{pw:.1}" height="{ph:.1}" rx="4" fill="{col_crit}" fill-opacity="0.16" stroke="{col_crit}" stroke-width="1.6"/>"#
                ));
            }
            EstadoEvento::Carrera => {
                c.add(format!(
                    r#"<rect x="{rx:.1}" y="{ry:.1}" width="{pw:.1}" height="{ph:.1}" rx="4" fill="{col_race}" fill-opacity="0.18" stroke="{col_race}" stroke-width="1.8"/>"#
                ));
            }
            EstadoEvento::Bloqueado => {
                c.add(format!(
                    r#"<rect x="{rx:.1}" y="{ry:.1}" width="{pw:.1}" height="{ph:.1}" rx="4" fill="{}" stroke="{}" stroke-width="1.3" stroke-dasharray="4 2"/>"#,
                    c.pal.background, c.pal.stroke_muted
                ));
            }
            EstadoEvento::Barrera => {
                c.add(format!(
                    r#"<line x1="{cx:.1}" y1="{y0:.1}" x2="{cx:.1}" y2="{:.1}" stroke="{col_sig}" stroke-width="2.0" stroke-dasharray="5 3"/>"#,
                    y0 + hilos.len() as f64 * carril_h
                ));
                c.r(rx, ry, pw, ph, "fillBadge", 1.3, 4.0);
            }
            EstadoEvento::Normal => {
                c.r(rx, ry, pw, ph, "fillCell", 1.3, 4.0);
            }
        }

        c.t(
            cx,
            ym + 3.5,
            &ev.op,
            9.5,
            700,
            if ev.estado == EstadoEvento::Bloqueado {
                "textMuted"
            } else {
                "textMain"
            },
            "middle",
            MONO,
        );

        if !en_blanco {
            if let Some(ref nota) = ev.nota {
                c.t(
                    cx,
                    ry + ph + 11.0,
                    nota,
                    8.5,
                    600,
                    "textSub",
                    "middle",
                    SANS,
                );
            }
        }

        // Flecha de señal/desbloqueo hacia otro hilo
        if let Some(dest) = ev.destino_idx {
            let y_dest = y0 + dest as f64 * carril_h + carril_h / 2.0;
            let y_ini_f = if y_dest < ym { ry } else { ry + ph };
            let y_fin_f = if y_dest < ym {
                y_dest + ph / 2.0 + 3.0
            } else {
                y_dest - ph / 2.0 - 3.0
            };
            c.add(format!(
                r#"<line x1="{cx:.1}" y1="{y_ini_f:.1}" x2="{cx:.1}" y2="{y_fin_f:.1}" stroke="{col_sig}" stroke-width="1.6" stroke-dasharray="4 2"/>"#
            ));
            let dir = if y_dest < ym { -1.0 } else { 1.0 };
            c.add(format!(
                r#"<polygon points="{cx:.1},{y_fin_f:.1} {:.1},{:.1} {:.1},{:.1}" fill="{col_sig}"/>"#,
                cx - 3.5,
                y_fin_f - dir * 6.0,
                cx + 3.5,
                y_fin_f - dir * 6.0
            ));
            let fam = c.resolver_fuente(SANS).to_string();
            let sz = c.font_size(8.5);
            c.add(format!(
                r#"<text x="{:.1}" y="{:.1}" text-anchor="start" font-family="{}" font-size="{sz}" font-weight="700" fill="{col_sig}">signal</text>"#,
                cx + 5.0,
                (y_ini_f + y_fin_f) / 2.0 + 3.0,
                esc(&fam)
            ));
        }
    }

    Ok((
        x_ini + total_w + 26.0,
        y0 + hilos.len() as f64 * carril_h + 18.0,
    ))
}
