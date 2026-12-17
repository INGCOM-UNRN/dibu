//! Anatomía sintáctica anotada (`code_anatomy`): fragmento de código con subrayados/llaves
//! sobre subcadenas exactas, callouts arriba/abajo/derecha y guías de indentación opcionales.

use super::color_acento;
use crate::common::{
    encabezado, es_truthy, texto, Bloque, ErrorDiagrama, Lienzo, Punto, MONO, SANS,
};
use dibu_core::{avance_mono, esc};
use serde_json::Value;

const MAX_LINEAS: usize = 16;
const MAX_ANOTACIONES: usize = 16;
const TAM_CODIGO: f64 = 12.5;
const ALTO_LINEA: f64 = 24.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Posicion {
    Arriba,
    Abajo,
    Derecha,
}

struct Anotacion {
    linea: usize, // 0-based
    col_ini: usize,
    col_fin: usize,
    etiqueta: String,
    pos: Posicion,
    color: String,
}

fn buscar_subcadena_chars(linea: &str, patron: &str, ocurrencia: usize) -> Option<(usize, usize)> {
    if patron.is_empty() {
        return None;
    }
    let mut inicio_byte = 0usize;
    let mut vistas = 0usize;
    while let Some(pos) = linea[inicio_byte..].find(patron) {
        let abs_byte = inicio_byte + pos;
        vistas += 1;
        if vistas == ocurrencia {
            let col_ini = linea[..abs_byte].chars().count();
            let col_fin = col_ini + patron.chars().count();
            return Some((col_ini, col_fin));
        }
        inicio_byte = abs_byte + patron.len();
    }
    None
}

pub fn render(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let codigo_raw = match b.get("code") {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(arr)) => arr.iter().map(texto).collect::<Vec<_>>().join("\n"),
        _ => {
            return Err(ErrorDiagrama::new(
                "falta 'code' (cadena multilínea o lista de líneas)",
            ))
        }
    };
    let lineas: Vec<String> = codigo_raw
        .trim_end_matches('\n')
        .lines()
        .map(str::to_string)
        .collect();
    if lineas.is_empty() {
        return Err(ErrorDiagrama::new("'code' está vacío"));
    }
    if lineas.len() > MAX_LINEAS {
        return Err(ErrorDiagrama::new(format!(
            "'code' tiene {} líneas; el máximo es {MAX_LINEAS}",
            lineas.len()
        )));
    }

    let lang = b
        .get("lang")
        .filter(|v| !v.is_null())
        .map(texto)
        .filter(|s| !s.is_empty());
    let mostrar_indent = b.get("showIndent").is_some_and(es_truthy);
    let indent_size = b
        .get("indentSize")
        .and_then(Value::as_u64)
        .map_or(4usize, |n| (n as usize).clamp(2, 8));
    let mostrar_nums = b
        .get("showLineNumbers")
        .map(es_truthy)
        .unwrap_or(lineas.len() > 1);
    let en_blanco = b.get("blank").is_some_and(es_truthy);
    let es_c_decl = b.get("variant").and_then(Value::as_str) == Some("c_decl");

    let mut anotaciones: Vec<Anotacion> = Vec::new();
    if let Some(anns) = b.get("annotations").filter(|v| !v.is_null()) {
        let Some(arr) = anns.as_array() else {
            return Err(ErrorDiagrama::new("'annotations' debe ser una lista"));
        };
        if arr.len() > MAX_ANOTACIONES {
            return Err(ErrorDiagrama::new(format!(
                "hay {} anotaciones; el máximo es {MAX_ANOTACIONES}",
                arr.len()
            )));
        }
        for (idx, item) in arr.iter().enumerate() {
            let Some(obj) = item.as_object() else {
                return Err(ErrorDiagrama::new(format!(
                    "anotación {idx}: debe ser un objeto {{line, match, label, pos}}"
                )));
            };
            let linea_1 = obj
                .get("line")
                .and_then(Value::as_u64)
                .map(|n| n as usize)
                .unwrap_or(1);
            if linea_1 == 0 || linea_1 > lineas.len() {
                return Err(ErrorDiagrama::new(format!(
                    "anotación {idx}: 'line' ({linea_1}) fuera de rango (1..={})",
                    lineas.len()
                )));
            }
            let linea_idx = linea_1 - 1;
            let patron = obj
                .get("match")
                .or_else(|| obj.get("token"))
                .filter(|v| !v.is_null())
                .map(texto)
                .unwrap_or_default();
            if patron.is_empty() {
                return Err(ErrorDiagrama::new(format!(
                    "anotación {idx}: falta 'match'"
                )));
            }
            let ocurrencia = obj
                .get("occurrence")
                .and_then(Value::as_u64)
                .map_or(1usize, |n| (n as usize).max(1));
            let Some((col_ini, col_fin)) =
                buscar_subcadena_chars(&lineas[linea_idx], &patron, ocurrencia)
            else {
                return Err(ErrorDiagrama::new(format!(
                    "anotación {idx}: no se encontró '{patron}' en la línea {linea_1}"
                )));
            };
            let etiqueta_raw = obj
                .get("label")
                .filter(|v| !v.is_null())
                .map(texto)
                .unwrap_or_default();
            let etiqueta = if es_c_decl {
                format!("{}. {etiqueta_raw}", idx + 1)
            } else {
                etiqueta_raw
            };
            let pos = match obj
                .get("pos")
                .or_else(|| obj.get("position"))
                .and_then(Value::as_str)
            {
                Some("top") | Some("arriba") => Posicion::Arriba,
                Some("bottom") | Some("abajo") => Posicion::Abajo,
                Some("right") | Some("derecha") => Posicion::Derecha,
                None if linea_idx == 0 => Posicion::Arriba,
                None if linea_idx + 1 == lineas.len() => Posicion::Abajo,
                None => Posicion::Derecha,
                Some(otra) => {
                    return Err(ErrorDiagrama::new(format!(
                        "anotación {idx}: 'pos' inválido '{otra}' (top, bottom o right)"
                    )));
                }
            };
            let color = color_acento(c, obj.get("color").and_then(Value::as_str), idx);
            anotaciones.push(Anotacion {
                linea: linea_idx,
                col_ini,
                col_fin,
                etiqueta,
                pos,
                color,
            });
        }
    }

    let char_w = avance_mono(1.0, TAM_CODIGO);
    let max_chars = lineas
        .iter()
        .map(|l| l.chars().count())
        .max()
        .unwrap_or(1)
        .max(12);
    let gutter_w = if mostrar_nums { 30.0 } else { 12.0 };
    let pad_x = 14.0;
    let code_box_w = (gutter_w + max_chars as f64 * char_w + pad_x * 2.0).max(240.0);
    let code_box_h = lineas.len() as f64 * ALTO_LINEA + 22.0;

    // Separar anotaciones por zona y asignar carriles sin superposición.
    let mut arriba: Vec<usize> = Vec::new();
    let mut abajo: Vec<usize> = Vec::new();
    let mut derecha: Vec<usize> = Vec::new();
    for (i, a) in anotaciones.iter().enumerate() {
        match a.pos {
            Posicion::Arriba => arriba.push(i),
            Posicion::Abajo => abajo.push(i),
            Posicion::Derecha => derecha.push(i),
        }
    }
    arriba.sort_by_key(|&i| anotaciones[i].col_ini);
    abajo.sort_by_key(|&i| anotaciones[i].col_ini);
    derecha.sort_by_key(|&i| (anotaciones[i].linea, anotaciones[i].col_ini));

    let asignar_carriles = |indices: &[usize], x_texto: f64| -> Vec<(usize, f64, f64, usize)> {
        let mut fin_carril: Vec<f64> = Vec::new();
        let mut res = Vec::with_capacity(indices.len());
        for &i in indices {
            let a = &anotaciones[i];
            let cx = x_texto + (a.col_ini as f64 + a.col_fin as f64) * 0.5 * char_w;
            let lw = if en_blanco {
                72.0
            } else {
                c.ancho_texto(&a.etiqueta, 10.0) + 16.0
            };
            let x_izq = (cx - lw / 2.0).max(4.0);
            let x_der = x_izq + lw;
            let mut carril = 0usize;
            while carril < fin_carril.len() && fin_carril[carril] + 8.0 > x_izq {
                carril += 1;
            }
            if carril == fin_carril.len() {
                fin_carril.push(x_der);
            } else {
                fin_carril[carril] = x_der;
            }
            res.push((i, x_izq, lw, carril));
        }
        res
    };

    let x_box = 8.0;
    let x_texto = x_box + gutter_w + 6.0;
    let carriles_arriba = asignar_carriles(&arriba, x_texto);
    let carriles_abajo = asignar_carriles(&abajo, x_texto);
    let n_arriba = carriles_arriba.iter().map(|x| x.3 + 1).max().unwrap_or(0);

    let top = encabezado(c, b, "");
    let y_box = top
        + if n_arriba > 0 {
            n_arriba as f64 * 26.0 + 18.0
        } else {
            8.0
        };

    // Caja principal de código
    c.r(x_box, y_box, code_box_w, code_box_h, "fillCell", 1.6, 5.0);
    if mostrar_nums {
        c.add(format!(
            r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{}" stroke-width="1" stroke-opacity="0.5"/>"#,
            x_box + gutter_w,
            y_box + 4.0,
            x_box + gutter_w,
            y_box + code_box_h - 4.0,
            c.pal.stroke_muted
        ));
    }
    if let Some(ref lg) = lang {
        let bw = c.ancho_texto(lg, 9.0) + 12.0;
        let bx = x_box + code_box_w - bw - 6.0;
        let by = y_box + 5.0;
        c.r(bx, by, bw, 15.0, "fillBadge", 0.9, 3.0);
        c.t(
            bx + bw / 2.0,
            by + 10.5,
            lg,
            9.0,
            600,
            "textSub",
            "middle",
            MONO,
        );
    }

    // Guías de indentación opcionales
    if mostrar_indent {
        for (li, linea) in lineas.iter().enumerate() {
            let espacios = linea.chars().take_while(|&ch| ch == ' ').count();
            let niveles = espacios / indent_size;
            let ly0 = y_box + 10.0 + li as f64 * ALTO_LINEA;
            let ly1 = ly0 + ALTO_LINEA;
            for n in 1..=niveles {
                let gx = x_texto + (n * indent_size) as f64 * char_w - char_w * 0.5;
                c.add(format!(
                    r#"<line x1="{gx:.1}" y1="{ly0:.1}" x2="{gx:.1}" y2="{ly1:.1}" stroke="{}" stroke-width="1.1" stroke-dasharray="3 2" stroke-opacity="0.7"/>"#,
                    c.pal.stroke_muted
                ));
            }
        }
    }

    // Resaltados de tokens (detrás del texto)
    for a in &anotaciones {
        let tx = x_texto + a.col_ini as f64 * char_w - 1.5;
        let tw = (a.col_fin - a.col_ini) as f64 * char_w + 3.0;
        let ty = y_box + 12.0 + a.linea as f64 * ALTO_LINEA;
        c.add(format!(
            r#"<rect x="{tx:.1}" y="{ty:.1}" width="{tw:.1}" height="{:.1}" rx="3" fill="{}" fill-opacity="0.14" stroke="{}" stroke-width="1.2"/>"#,
            ALTO_LINEA - 6.0,
            a.color,
            a.color
        ));
    }

    // Números de línea y código
    let fam_mono = c.resolver_fuente(MONO).to_string();
    let sz_cod = c.font_size(TAM_CODIGO);
    for (li, linea) in lineas.iter().enumerate() {
        let baseline = y_box + 25.5 + li as f64 * ALTO_LINEA;
        if mostrar_nums {
            c.t(
                x_box + gutter_w - 6.0,
                baseline,
                &(li + 1).to_string(),
                10.0,
                500,
                "textMuted",
                "end",
                MONO,
            );
        }
        // Preservar la indentación explícitamente desplazando x por los espacios iniciales
        // y usando xml:space="preserve" para que ningún visor SVG colapse espacios.
        let espacios_izq = linea.chars().take_while(|&ch| ch == ' ').count();
        let contenido = linea.trim_start_matches(' ');
        if !contenido.is_empty() {
            let x_linea = x_texto + espacios_izq as f64 * char_w;
            c.add(format!(
                r#"<text x="{x_linea:.1}" y="{baseline:.1}" text-anchor="start" font-family="{}" font-size="{sz_cod}" font-weight="600" fill="{}" xml:space="preserve">{}</text>"#,
                esc(&fam_mono),
                c.pal.text_main,
                esc(contenido)
            ));
        }
    }

    let mut max_x = x_box + code_box_w + 10.0;
    let mut max_y = y_box + code_box_h + 10.0;

    // Callouts arriba
    for (i, x_izq, lw, carril) in carriles_arriba {
        let a = &anotaciones[i];
        let tok_cx = x_texto + (a.col_ini as f64 + a.col_fin as f64) * 0.5 * char_w;
        let tok_top = y_box + 12.0 + a.linea as f64 * ALTO_LINEA;
        let py = y_box - 14.0 - (carril as f64 + 1.0) * 24.0 + 4.0;
        let pill_h = 19.0;
        let pill_cx = x_izq + lw / 2.0;
        c.add(format!(
            r#"<path d="M {tok_cx:.1} {tok_top:.1} L {tok_cx:.1} {:.1} L {pill_cx:.1} {:.1}" fill="none" stroke="{}" stroke-width="1.3"/>"#,
            py + pill_h + 5.0,
            py + pill_h,
            a.color
        ));
        c.add(format!(
            r#"<rect x="{x_izq:.1}" y="{py:.1}" width="{lw:.1}" height="{pill_h:.1}" rx="4" fill="{}" stroke="{}" stroke-width="1.3"/>"#,
            c.pal.background, a.color
        ));
        if en_blanco {
            c.vacio(x_izq + 8.0, x_izq + lw - 8.0, py + pill_h - 5.0);
        } else {
            let fam = c.resolver_fuente(SANS).to_string();
            let sz = c.font_size(10.0);
            c.add(format!(
                r#"<text x="{pill_cx:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="{sz}" font-weight="700" fill="{}">{}</text>"#,
                py + 13.0,
                esc(&fam),
                a.color,
                esc(&a.etiqueta)
            ));
        }
        max_x = max_x.max(x_izq + lw + 10.0);
    }

    // Callouts abajo
    for (i, x_izq, lw, carril) in carriles_abajo {
        let a = &anotaciones[i];
        let tok_cx = x_texto + (a.col_ini as f64 + a.col_fin as f64) * 0.5 * char_w;
        let tok_bot = y_box + 12.0 + a.linea as f64 * ALTO_LINEA + (ALTO_LINEA - 6.0);
        let py = y_box + code_box_h + 14.0 + carril as f64 * 25.0;
        let pill_h = 19.0;
        let pill_cx = x_izq + lw / 2.0;
        c.add(format!(
            r#"<path d="M {tok_cx:.1} {tok_bot:.1} L {tok_cx:.1} {:.1} L {pill_cx:.1} {py:.1}" fill="none" stroke="{}" stroke-width="1.3"/>"#,
            py - 5.0,
            a.color
        ));
        c.add(format!(
            r#"<rect x="{x_izq:.1}" y="{py:.1}" width="{lw:.1}" height="{pill_h:.1}" rx="4" fill="{}" stroke="{}" stroke-width="1.3"/>"#,
            c.pal.background, a.color
        ));
        if en_blanco {
            c.vacio(x_izq + 8.0, x_izq + lw - 8.0, py + pill_h - 5.0);
        } else {
            let fam = c.resolver_fuente(SANS).to_string();
            let sz = c.font_size(10.0);
            c.add(format!(
                r#"<text x="{pill_cx:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="{sz}" font-weight="700" fill="{}">{}</text>"#,
                py + 13.0,
                esc(&fam),
                a.color,
                esc(&a.etiqueta)
            ));
        }
        max_x = max_x.max(x_izq + lw + 10.0);
        max_y = max_y.max(py + pill_h + 10.0);
    }

    // Callouts a la derecha
    let x_der_col = x_box + code_box_w + 26.0;
    let mut ultimo_y_der = y_box - 10.0;
    for i in derecha {
        let a = &anotaciones[i];
        let tok_x2 = x_texto + a.col_fin as f64 * char_w + 2.0;
        let tok_ym = y_box + 21.0 + a.linea as f64 * ALTO_LINEA;
        let pill_h = 20.0;
        let py = (tok_ym - pill_h / 2.0).max(ultimo_y_der + 4.0);
        ultimo_y_der = py + pill_h;
        let lw = if en_blanco {
            76.0
        } else {
            c.ancho_texto(&a.etiqueta, 10.0) + 16.0
        };
        c.add(format!(
            r#"<path d="M {tok_x2:.1} {tok_ym:.1} L {:.1} {tok_ym:.1} L {x_der_col:.1} {:.1}" fill="none" stroke="{}" stroke-width="1.3" stroke-dasharray="3 2"/>"#,
            x_der_col - 10.0,
            py + pill_h / 2.0,
            a.color
        ));
        c.add(format!(
            r#"<rect x="{x_der_col:.1}" y="{py:.1}" width="{lw:.1}" height="{pill_h:.1}" rx="4" fill="{}" stroke="{}" stroke-width="1.3"/>"#,
            c.pal.background, a.color
        ));
        if en_blanco {
            c.vacio(x_der_col + 8.0, x_der_col + lw - 8.0, py + pill_h - 5.0);
        } else {
            let fam = c.resolver_fuente(SANS).to_string();
            let sz = c.font_size(10.0);
            c.add(format!(
                r#"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="{sz}" font-weight="700" fill="{}">{}</text>"#,
                x_der_col + lw / 2.0,
                py + 13.5,
                esc(&fam),
                a.color,
                esc(&a.etiqueta)
            ));
        }
        max_x = max_x.max(x_der_col + lw + 10.0);
        max_y = max_y.max(py + pill_h + 10.0);
    }

    Ok((max_x, max_y))
}
