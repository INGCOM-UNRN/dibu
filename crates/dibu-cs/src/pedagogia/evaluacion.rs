//! Reducción paso a paso de expresiones (`expr_eval`): cascada de evaluación con precedencia,
//! tipos opcionales y ramas omitidas por cortocircuito.

use super::{color_acento, inferir_tipo_python};
use crate::common::{
    encabezado, es_truthy, texto, Bloque, ErrorDiagrama, Lienzo, Punto, MONO, SANS,
};
use dibu_core::{avance_mono, esc};
use serde_json::Value;

const MAX_PASOS: usize = 12;
const TAM_EXPR: f64 = 13.5;

struct PasoEval {
    sub: String,
    resultado: String,
    regla: Option<String>,
    tipo: Option<String>,
    omitido: Option<String>,
    en_blanco: bool,
}

pub fn render(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let expr_inicial = b
        .get("expr")
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_default();
    if expr_inicial.trim().is_empty() {
        return Err(ErrorDiagrama::new("falta 'expr' (expresión inicial)"));
    }
    let Some(pasos_raw) = b.get("steps").and_then(Value::as_array) else {
        return Err(ErrorDiagrama::new(
            "falta 'steps' (lista de {sub, result, rule})",
        ));
    };
    if pasos_raw.is_empty() {
        return Err(ErrorDiagrama::new("'steps' no puede estar vacío"));
    }
    if pasos_raw.len() > MAX_PASOS {
        return Err(ErrorDiagrama::new(format!(
            "hay {} pasos; el máximo es {MAX_PASOS}",
            pasos_raw.len()
        )));
    }
    let mostrar_tipos = b.get("showTypes").is_some_and(es_truthy);
    let en_blanco = b.get("blank").is_some_and(es_truthy);

    let mut pasos = Vec::with_capacity(pasos_raw.len());
    for (idx, item) in pasos_raw.iter().enumerate() {
        let Some(obj) = item.as_object() else {
            return Err(ErrorDiagrama::new(format!(
                "paso {idx}: debe ser un objeto {{sub, result, rule}}"
            )));
        };
        let sub = obj
            .get("sub")
            .filter(|v| !v.is_null())
            .map(texto)
            .unwrap_or_default();
        let resultado = obj
            .get("result")
            .filter(|v| !v.is_null())
            .map(texto)
            .unwrap_or_default();
        if sub.is_empty() || resultado.is_empty() {
            return Err(ErrorDiagrama::new(format!(
                "paso {idx}: requiere 'sub' y 'result'"
            )));
        }
        let regla = obj
            .get("rule")
            .filter(|v| !v.is_null())
            .map(texto)
            .filter(|s| !s.is_empty());
        let tipo = obj
            .get("type")
            .filter(|v| !v.is_null())
            .map(texto)
            .filter(|s| !s.is_empty());
        let omitido = obj
            .get("skipped")
            .filter(|v| !v.is_null())
            .map(texto)
            .filter(|s| !s.is_empty());
        pasos.push(PasoEval {
            sub,
            resultado,
            regla,
            tipo,
            omitido,
            en_blanco: obj.get("blank").is_some_and(es_truthy),
        });
    }

    // Construir estados sucesivos de la expresión.
    let mut estados: Vec<String> = Vec::with_capacity(pasos.len() + 1);
    let mut rangos: Vec<Option<(usize, usize)>> = Vec::with_capacity(pasos.len());
    let mut actual = expr_inicial.clone();
    estados.push(actual.clone());
    for (idx, p) in pasos.iter().enumerate() {
        if let Some(pos) = actual.find(&p.sub) {
            let col_ini = actual[..pos].chars().count();
            let col_fin = col_ini + p.sub.chars().count();
            rangos.push(Some((col_ini, col_fin)));
            actual = format!(
                "{}{}{}",
                &actual[..pos],
                p.resultado,
                &actual[pos + p.sub.len()..]
            );
            estados.push(actual.clone());
        } else {
            return Err(ErrorDiagrama::new(format!(
                "paso {}: no se encontró '{}' en '{}'",
                idx + 1,
                p.sub,
                actual
            )));
        }
    }

    let char_w = avance_mono(1.0, TAM_EXPR);
    let max_expr_w = estados
        .iter()
        .map(|s| s.chars().count() as f64 * char_w)
        .fold(140.0_f64, f64::max);

    let x_expr = 16.0;
    let x_regla = x_expr + max_expr_w + 38.0;
    let paso_h = 46.0;
    let top = encabezado(c, b, "");
    let mut y = top + 18.0;
    let mut max_x = x_expr + max_expr_w + 32.0;

    for (idx, p) in pasos.iter().enumerate() {
        let col = color_acento(c, None, idx);
        let estado = &estados[idx];
        let ocultar_linea = en_blanco && idx > 0;

        // Resalte de la subexpresión a evaluar en este paso
        if let Some((c_ini, c_fin)) = rangos[idx] {
            let sx = x_expr + c_ini as f64 * char_w - 2.0;
            let sw = (c_fin - c_ini) as f64 * char_w + 4.0;
            c.add(format!(
                r#"<rect x="{sx:.1}" y="{:.1}" width="{sw:.1}" height="20.0" rx="3" fill="{col}" fill-opacity="0.14" stroke="{col}" stroke-width="1.3"/>"#,
                y - 14.5
            ));
            // Llave inferior y flecha hacia la siguiente línea
            let mid = sx + sw / 2.0;
            c.add(format!(
                r#"<path d="M {sx:.1} {:.1} L {sx:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1}" fill="none" stroke="{col}" stroke-width="1.4"/>"#,
                y + 7.5,
                y + 11.5,
                sx + sw,
                y + 11.5,
                sx + sw,
                y + 7.5
            ));
            c.add(format!(
                r#"<line x1="{mid:.1}" y1="{:.1}" x2="{mid:.1}" y2="{:.1}" stroke="{col}" stroke-width="1.5"/>"#,
                y + 11.5,
                y + paso_h - 20.0
            ));
            let y_tip = y + paso_h - 17.0;
            c.add(format!(
                r#"<polygon points="{mid:.1},{y_tip:.1} {:.1},{:.1} {:.1},{:.1}" fill="{col}"/>"#,
                mid - 3.5,
                y_tip - 6.0,
                mid + 3.5,
                y_tip - 6.0
            ));

            // Si se indicó rama omitida por cortocircuito en esta línea
            if let Some(ref om) = p.omitido {
                if let Some(opos) = estado.find(om) {
                    let oc_ini = estado[..opos].chars().count();
                    let oc_fin = oc_ini + om.chars().count();
                    let ox = x_expr + oc_ini as f64 * char_w;
                    let ow = (oc_fin - oc_ini) as f64 * char_w;
                    c.add(format!(
                        r#"<line x1="{ox:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{}" stroke-width="1.6" stroke-dasharray="3 2"/>"#,
                        y - 4.5,
                        ox + ow,
                        y - 4.5,
                        c.pal.stroke_muted
                    ));
                }
            }
        }

        if ocultar_linea {
            c.vacio(x_expr, x_expr + max_expr_w * 0.75, y + 2.0);
        } else {
            c.t(x_expr, y, estado, TAM_EXPR, 600, "textMain", "start", MONO);
        }

        // Regla + tipo a la derecha
        let mut rx = x_regla;
        if let Some(ref regla) = p.regla {
            let fam = c.resolver_fuente(SANS).to_string();
            let sz = c.font_size(10.5);
            c.add(format!(
                r#"<text x="{rx:.1}" y="{y:.1}" text-anchor="start" font-family="{}" font-size="{sz}" font-weight="600" fill="{col}">{}</text>"#,
                esc(&fam),
                esc(regla)
            ));
            rx += c.ancho_texto(regla, 10.5) + 10.0;
        }
        if mostrar_tipos && !(en_blanco || p.en_blanco) {
            let tipo_txt = p
                .tipo
                .as_deref()
                .unwrap_or_else(|| inferir_tipo_python(&p.resultado));
            let pill_txt = format!("→ {tipo_txt}");
            let pw = c.ancho_texto(&pill_txt, 9.5) + 10.0;
            c.r(rx, y - 12.0, pw, 16.0, "fillBadge", 0.9, 3.0);
            c.t(
                rx + pw / 2.0,
                y - 0.5,
                &pill_txt,
                9.5,
                600,
                "textSub",
                "middle",
                MONO,
            );
            rx += pw + 8.0;
        }
        max_x = max_x.max(rx + 8.0);
        y += paso_h;
    }

    // Resultado final destacado
    let final_str = estados.last().map(String::as_str).unwrap_or("");
    let fw = (final_str.chars().count() as f64 * char_w + 22.0).max(58.0);
    c.r(x_expr - 6.0, y - 16.0, fw, 24.0, "fillHighlight", 1.8, 5.0);
    if en_blanco {
        c.vacio(x_expr + 2.0, x_expr + fw - 14.0, y + 3.0);
    } else {
        c.t(
            x_expr - 6.0 + fw / 2.0,
            y + 1.0,
            final_str,
            TAM_EXPR,
            700,
            "accentPrimary",
            "middle",
            MONO,
        );
    }
    if mostrar_tipos && !en_blanco {
        let tipo_f = pasos
            .last()
            .and_then(|p| p.tipo.as_deref())
            .unwrap_or_else(|| inferir_tipo_python(final_str));
        let tx = x_expr + fw + 6.0;
        let pw = c.ancho_texto(tipo_f, 9.5) + 12.0;
        c.r(tx, y - 12.0, pw, 17.0, "fillBadge", 1.0, 3.0);
        c.t(
            tx + pw / 2.0,
            y,
            tipo_f,
            9.5,
            700,
            "textMain",
            "middle",
            MONO,
        );
        max_x = max_x.max(tx + pw + 12.0);
    }

    Ok((max_x, y + 18.0))
}
