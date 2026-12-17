//! Operaciones bit a bit, desplazamientos y bitmasks (`bitwise_op`).

use crate::common::{encabezado, es_truthy, texto, Bloque, ErrorDiagrama, Lienzo, Punto, MONO};
use crate::pedagogia::color_acento;
use dibu_core::esc;
use serde_json::Value;

struct OperandoBits {
    etiqueta: String,
    valor: u64,
    resaltados: Vec<usize>,
    nota: Option<String>,
}

fn parsear_valor_bits(v: &Value) -> Result<u64, ErrorDiagrama> {
    if let Some(u) = v.as_u64() {
        return Ok(u);
    }
    if let Some(i) = v.as_i64() {
        return Ok(i as u64);
    }
    if let Some(s) = v.as_str() {
        let t = s.trim().replace('_', "");
        if let Some(bin) = t.strip_prefix("0b").or_else(|| t.strip_prefix("0B")) {
            return u64::from_str_radix(bin, 2)
                .map_err(|_| ErrorDiagrama::new(format!("binario inválido: '{s}'")));
        }
        if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
            return u64::from_str_radix(hex, 16)
                .map_err(|_| ErrorDiagrama::new(format!("hexadecimal inválido: '{s}'")));
        }
        if let Ok(i) = t.parse::<i64>() {
            return Ok(i as u64);
        }
    }
    Err(ErrorDiagrama::new(format!(
        "valor numérico inválido: {}",
        texto(v)
    )))
}

fn mascara_bits(bits: usize) -> u64 {
    if bits >= 64 {
        u64::MAX
    } else {
        (1u64 << bits) - 1
    }
}

pub fn render(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let variante = b
        .get("variant")
        .and_then(Value::as_str)
        .unwrap_or("binary_op");
    if !matches!(variante, "binary_op" | "shift" | "bitmask") {
        return Err(ErrorDiagrama::new(format!(
            "variante no soportada: '{variante}' (binary_op, shift o bitmask)"
        )));
    }
    let bits = b
        .get("bits")
        .and_then(Value::as_u64)
        .map_or(8usize, |n| (n as usize).clamp(4, 32));
    let mask = mascara_bits(bits);
    let en_blanco = b.get("blank").is_some_and(es_truthy);

    if variante == "bitmask" {
        return render_bitmask(c, b, bits, en_blanco);
    }

    let op = b
        .get("op")
        .and_then(Value::as_str)
        .unwrap_or(if variante == "shift" { "<<" } else { "&" });

    let mut operandos = Vec::new();
    if let Some(arr) = b.get("operands").and_then(Value::as_array) {
        for (i, item) in arr.iter().enumerate() {
            let Some(obj) = item.as_object() else {
                return Err(ErrorDiagrama::new(format!(
                    "operando {i}: debe ser un objeto {{label, value}}"
                )));
            };
            let etiqueta = obj
                .get("label")
                .filter(|v| !v.is_null())
                .map(texto)
                .unwrap_or_else(|| format!("op{}", i + 1));
            let val_v = obj
                .get("value")
                .ok_or_else(|| ErrorDiagrama::new(format!("operando {i}: falta 'value'")))?;
            let valor = parsear_valor_bits(val_v)? & mask;
            let resaltados = match obj.get("highlight").and_then(Value::as_array) {
                Some(h) => h
                    .iter()
                    .filter_map(Value::as_u64)
                    .map(|u| u as usize)
                    .collect(),
                None => Vec::new(),
            };
            let nota = obj.get("note").filter(|v| !v.is_null()).map(texto);
            operandos.push(OperandoBits {
                etiqueta,
                valor,
                resaltados,
                nota,
            });
        }
    }
    if operandos.is_empty() {
        return Err(ErrorDiagrama::new(
            "falta 'operands' (al menos un operando con {label, value})",
        ));
    }

    let shift_amt = b
        .get("amount")
        .or_else(|| b.get("shift").and_then(|s| s.get("amount")))
        .and_then(Value::as_u64)
        .unwrap_or(1) as u32;
    let aritmetico = b
        .get("arithmetic")
        .or_else(|| b.get("shift").and_then(|s| s.get("arithmetic")))
        .is_some_and(es_truthy);

    let res_auto: u64 = match op {
        "&" => operandos.iter().fold(mask, |acc, o| acc & o.valor) & mask,
        "|" => operandos.iter().fold(0u64, |acc, o| acc | o.valor) & mask,
        "^" => operandos.iter().fold(0u64, |acc, o| acc ^ o.valor) & mask,
        "~" => (!operandos[0].valor) & mask,
        "<<" => (operandos[0].valor.wrapping_shl(shift_amt)) & mask,
        ">>" => {
            if aritmetico {
                let signo = (operandos[0].valor >> (bits - 1)) & 1;
                let shifted = operandos[0].valor >> shift_amt.min(bits as u32);
                if signo == 1 && shift_amt > 0 {
                    let fill_bits = if shift_amt as usize >= bits {
                        mask
                    } else {
                        mask ^ ((1u64 << (bits - shift_amt as usize)) - 1)
                    };
                    (shifted | fill_bits) & mask
                } else {
                    shifted & mask
                }
            } else {
                (operandos[0].valor >> shift_amt.min(bits as u32)) & mask
            }
        }
        _ => operandos[0].valor & mask,
    };

    let (res_lbl, res_val, res_nota) = match b.get("result").and_then(Value::as_object) {
        Some(obj) => {
            let l = obj
                .get("label")
                .filter(|v| !v.is_null())
                .map(texto)
                .unwrap_or_else(|| "resultado".to_string());
            let v = match obj.get("value") {
                Some(val) => parsear_valor_bits(val)? & mask,
                None => res_auto,
            };
            let n = obj
                .get("note")
                .or_else(|| obj.get("hex"))
                .filter(|v| !v.is_null())
                .map(texto);
            (l, v, n)
        }
        None => (
            "resultado".to_string(),
            res_auto,
            Some(format!("0x{:0width$X}", res_auto, width = bits.div_ceil(4))),
        ),
    };

    let max_lbl_w = operandos
        .iter()
        .map(|o| c.ancho_texto(&o.etiqueta, 11.0))
        .fold(c.ancho_texto(&res_lbl, 11.0), f64::max)
        .max(60.0);
    let x_grid = max_lbl_w + 34.0;
    let cw = if bits > 16 { 20.0 } else { 28.0 };
    let ch = 28.0;
    let top = encabezado(c, b, "");
    let mut y = top + 24.0;

    // Índices de bit (bits-1 .. 0) arriba
    for pos in 0..bits {
        let bit_idx = bits - 1 - pos;
        let cx = x_grid + pos as f64 * cw + cw / 2.0;
        c.t(
            cx,
            y - 6.0,
            &bit_idx.to_string(),
            9.0,
            600,
            "textMuted",
            "middle",
            MONO,
        );
    }

    let col_hi = color_acento(c, Some("amber"), 2);
    let mut max_x = x_grid + bits as f64 * cw + 20.0;

    for (oi, opd) in operandos.iter().enumerate() {
        c.t(
            x_grid - 10.0,
            y + ch / 2.0 + 4.0,
            &opd.etiqueta,
            11.0,
            700,
            "textMain",
            "end",
            MONO,
        );
        if oi == operandos.len().saturating_sub(1)
            && (operandos.len() > 1 || op == "~" || variante == "shift")
        {
            let op_txt = if variante == "shift" {
                format!("{op} {shift_amt}")
            } else {
                op.to_string()
            };
            c.t(
                x_grid - max_lbl_w - 18.0,
                y + ch / 2.0 + 4.0,
                &op_txt,
                11.5,
                700,
                "accentPrimary",
                "start",
                MONO,
            );
        }
        for pos in 0..bits {
            let bit_idx = bits - 1 - pos;
            let bit_val = (opd.valor >> bit_idx) & 1;
            let cx = x_grid + pos as f64 * cw;
            let hi = opd.resaltados.contains(&bit_idx);
            let fill = if hi { "fillHighlight" } else { "fillCell" };
            c.r(cx, y, cw, ch, fill, 1.2, 0.0);
            c.t(
                cx + cw / 2.0,
                y + ch / 2.0 + 4.5,
                if bit_val == 1 { "1" } else { "0" },
                12.5,
                if bit_val == 1 { 700 } else { 400 },
                if hi { "accentPrimary" } else { "textMain" },
                "middle",
                MONO,
            );
        }
        if let Some(ref nota) = opd.nota {
            let nx = x_grid + bits as f64 * cw + 12.0;
            c.t(
                nx,
                y + ch / 2.0 + 4.0,
                nota,
                10.0,
                500,
                "textSub",
                "start",
                MONO,
            );
            max_x = max_x.max(nx + c.ancho_texto(nota, 10.0) + 12.0);
        }
        y += ch + 6.0;
    }

    // Separador horizontal de operación
    c.linea(
        x_grid - 4.0,
        y + 2.0,
        x_grid + bits as f64 * cw + 4.0,
        y + 2.0,
        "strokeMain",
        2.0,
        None,
        "",
    );
    y += 10.0;

    // Fila de resultado
    c.t(
        x_grid - 10.0,
        y + ch / 2.0 + 4.0,
        &res_lbl,
        11.0,
        700,
        "accentPrimary",
        "end",
        MONO,
    );
    for pos in 0..bits {
        let bit_idx = bits - 1 - pos;
        let bit_val = (res_val >> bit_idx) & 1;
        let cx = x_grid + pos as f64 * cw;
        let es_inyectado = variante == "shift"
            && ((op == "<<" && bit_idx < shift_amt as usize)
                || (op == ">>" && bit_idx + (shift_amt as usize) >= bits));
        c.r(
            cx,
            y,
            cw,
            ch,
            if es_inyectado {
                "fillBadge"
            } else {
                "fillHighlight"
            },
            1.4,
            0.0,
        );
        if en_blanco {
            c.vacio(cx + 5.0, cx + cw - 5.0, y + ch - 7.0);
        } else {
            let fam = c.resolver_fuente(MONO).to_string();
            let sz = c.font_size(12.5);
            let col = if es_inyectado {
                col_hi.as_str()
            } else {
                c.pal.accent_primary.as_ref()
            };
            c.add(format!(
                r#"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="{sz}" font-weight="700" fill="{col}">{}</text>"#,
                cx + cw / 2.0,
                y + ch / 2.0 + 4.5,
                esc(&fam),
                if bit_val == 1 { "1" } else { "0" }
            ));
        }
    }
    if let Some(ref nota) = res_nota {
        if !en_blanco {
            let nx = x_grid + bits as f64 * cw + 12.0;
            c.t(
                nx,
                y + ch / 2.0 + 4.0,
                nota,
                10.5,
                700,
                "accentPrimary",
                "start",
                MONO,
            );
            max_x = max_x.max(nx + c.ancho_texto(nota, 10.5) + 12.0);
        }
    }

    Ok((max_x, y + ch + 14.0))
}

fn render_bitmask(
    c: &mut Lienzo,
    b: &Bloque,
    bits: usize,
    en_blanco: bool,
) -> Result<Punto, ErrorDiagrama> {
    let Some(flags_arr) = b.get("flags").and_then(Value::as_array) else {
        return Err(ErrorDiagrama::new(
            "'variant: bitmask' requiere 'flags' ([{bit, name, set?}])",
        ));
    };
    let mut banderas: Vec<(usize, String, bool)> = Vec::new();
    for item in flags_arr {
        if let Some(obj) = item.as_object() {
            let bit = obj.get("bit").and_then(Value::as_u64).unwrap_or(0) as usize;
            let name = obj
                .get("name")
                .filter(|v| !v.is_null())
                .map(texto)
                .unwrap_or_else(|| format!("BIT_{bit}"));
            let set = obj.get("set").is_some_and(es_truthy);
            if bit < bits {
                banderas.push((bit, name, set));
            }
        }
    }

    let cw = 34.0;
    let ch = 32.0;
    let x0 = 16.0;
    let top = encabezado(c, b, "");
    let y0 = top + 22.0;

    for pos in 0..bits {
        let bit_idx = bits - 1 - pos;
        let cx = x0 + pos as f64 * cw;
        let flag = banderas.iter().find(|(bi, _, _)| *bi == bit_idx);
        let activo = flag.is_some_and(|(_, _, s)| *s);
        c.t(
            cx + cw / 2.0,
            y0 - 6.0,
            &format!("b{bit_idx}"),
            9.0,
            600,
            "textMuted",
            "middle",
            MONO,
        );
        c.r(
            cx,
            y0,
            cw,
            ch,
            if activo { "fillHighlight" } else { "fillCell" },
            1.4,
            0.0,
        );
        if en_blanco {
            c.vacio(cx + 6.0, cx + cw - 6.0, y0 + ch - 7.0);
        } else {
            c.t(
                cx + cw / 2.0,
                y0 + ch / 2.0 + 4.5,
                if activo { "1" } else { "0" },
                13.0,
                if activo { 700 } else { 400 },
                if activo { "accentPrimary" } else { "textMain" },
                "middle",
                MONO,
            );
        }
    }

    // Etiquetas de banderas debajo en carriles ordenados
    banderas.sort_by_key(|(bi, _, _)| std::cmp::Reverse(*bi));
    let mut y_lbl = y0 + ch + 22.0;
    let mut max_x = x0 + bits as f64 * cw + 20.0;
    for (idx, (bit_idx, name, activo)) in banderas.iter().enumerate() {
        let pos = bits - 1 - *bit_idx;
        let bx = x0 + pos as f64 * cw + cw / 2.0;
        let col = color_acento(
            c,
            if *activo {
                Some("primary")
            } else {
                Some("gray")
            },
            idx,
        );
        c.add(format!(
            r#"<path d="M {bx:.1} {:.1} L {bx:.1} {y_lbl:.1} L {:.1} {y_lbl:.1}" fill="none" stroke="{col}" stroke-width="1.3"/>"#,
            y0 + ch + 2.0,
            bx + 14.0
        ));
        let txt = format!("{name} (1 << {bit_idx})");
        let fam = c.resolver_fuente(MONO).to_string();
        let sz = c.font_size(10.0);
        c.add(format!(
            r#"<text x="{:.1}" y="{:.1}" text-anchor="start" font-family="{}" font-size="{sz}" font-weight="700" fill="{col}">{}</text>"#,
            bx + 18.0,
            y_lbl + 3.5,
            esc(&fam),
            esc(&txt)
        ));
        max_x = max_x.max(bx + 24.0 + c.ancho_texto(&txt, 10.0));
        y_lbl += 20.0;
    }

    Ok((max_x, y_lbl + 6.0))
}
