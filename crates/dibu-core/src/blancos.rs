//! Soporte para valores en blanco (`!blank` / `.blank`) que se calculan en el layout pero se
//! dibujan como renglones para completar.

use crate::yaml;
use serde_json::Value;

// ---------------------------------------------------------------- valores en blanco
//
// `!blank 34` (o `34.blank`) es un valor que se usa para calcular el diagrama pero se dibuja como
// un renglón para completar. Viaja como un texto entre marcas invisibles del área de uso privado:
// `BLANCO_TEXTO` o `BLANCO_ESCALAR` al principio (el valor era un texto, o un número o un booleano)
// y `BLANCO_FIN` al final. Los lectores de números lo leen con `plano`; `Lienzo::t` dibuja la parte
// marcada como un renglón del mismo ancho, así el dibujo no delata la respuesta.

/// Comienzo de un valor en blanco que era un texto.
pub const BLANCO_TEXTO: char = '\u{E000}';
/// Fin de un valor en blanco.
pub const BLANCO_FIN: char = '\u{E001}';
/// Comienzo de un valor en blanco que era un número o un booleano.
pub const BLANCO_ESCALAR: char = '\u{E002}';

const SUFIJO_BLANCO: &str = ".blank";

pub(crate) fn es_marca(c: char) -> bool {
    matches!(c, BLANCO_TEXTO | BLANCO_FIN | BLANCO_ESCALAR)
}

/// Si `v` es un valor en blanco (o un texto que contiene uno).
pub fn es_blanco(v: &Value) -> bool {
    matches!(v, Value::String(s) if s.chars().any(es_marca))
}

/// Un texto sin las marcas de blanco, con su contenido.
pub fn sin_marcas(s: &str) -> String {
    s.chars().filter(|c| !es_marca(*c)).collect()
}

/// El valor con el que se calcula: un valor en blanco sin sus marcas, con su tipo original
/// (`!blank 34` es el número 34); cualquier otro, tal cual.
pub fn plano(v: &Value) -> std::borrow::Cow<'_, Value> {
    let Value::String(s) = v else {
        return std::borrow::Cow::Borrowed(v);
    };
    let mut cs = s.chars();
    match (cs.next(), s.chars().last()) {
        (Some(BLANCO_ESCALAR), Some(BLANCO_FIN)) => {
            let adentro = sin_marcas(s);
            let val = yaml::parsear_escalar_blanco(&adentro);
            std::borrow::Cow::Owned(val)
        }
        (Some(BLANCO_TEXTO), Some(BLANCO_FIN)) => {
            std::borrow::Cow::Owned(Value::String(sin_marcas(s)))
        }
        _ => std::borrow::Cow::Borrowed(v),
    }
}

/// Para los lectores de números: devuelve el valor sin marcas `!blank`, con su tipo original.
pub fn plano_numerico(v: &Value) -> std::borrow::Cow<'_, Value> {
    plano(v)
}

/// Recolecta todos los números marcados como `!blank` dentro de un árbol JSON.
pub(crate) fn recolectar_numeros_en_blanco(v: &Value, out: &mut Vec<f64>) {
    match v {
        Value::String(_) if es_blanco(v) => {
            if let Some(x) = plano(v).as_f64().filter(|x| x.is_finite()) {
                out.push(x);
            }
        }
        Value::Array(arr) => {
            for item in arr {
                recolectar_numeros_en_blanco(item, out);
            }
        }
        Value::Object(map) => {
            for val in map.values() {
                recolectar_numeros_en_blanco(val, out);
            }
        }
        _ => {}
    }
}

/// `texto` como un valor en blanco (para escribirlo con `Lienzo::t`).
pub fn marcar_texto(texto: &str) -> String {
    format!("{BLANCO_TEXTO}{texto}{BLANCO_FIN}")
}

/// Reemplaza en `texto` cualquier subcadena numérica cuyo valor coincida con `blancos` por un
/// tramo marcado con `BLANCO_TEXTO..BLANCO_FIN`.
pub(crate) fn ocultar_numeros_en_blanco(blancos: &[f64], texto: &str) -> Option<String> {
    let coincide = |x: f64| {
        x.is_finite()
            && blancos
                .iter()
                .any(|y| (x - y).abs() <= 1e-9 * x.abs().max(1.0))
    };
    let bytes = texto.as_bytes();
    let mut salida = String::with_capacity(texto.len() + 8);
    let mut cambio = false;
    let mut i = 0usize;
    let mut ultimo = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        let inicio_num = b.is_ascii_digit()
            || ((b == b'-' || b == b'+')
                && i + 1 < bytes.len()
                && bytes[i + 1].is_ascii_digit()
                && (i == 0 || !bytes[i - 1].is_ascii_alphanumeric()));
        if inicio_num && (i == 0 || !bytes[i - 1].is_ascii_alphabetic()) {
            let mut j = i + usize::from(b == b'-' || b == b'+');
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            if j + 1 < bytes.len()
                && (bytes[j] == b'.' || bytes[j] == b',')
                && bytes[j + 1].is_ascii_digit()
            {
                j += 1;
                while j < bytes.len() && bytes[j].is_ascii_digit() {
                    j += 1;
                }
            }
            if j < bytes.len() && (bytes[j] == b'e' || bytes[j] == b'E') {
                let mut k = j + 1;
                if k < bytes.len() && (bytes[k] == b'+' || bytes[k] == b'-') {
                    k += 1;
                }
                if k < bytes.len() && bytes[k].is_ascii_digit() {
                    while k < bytes.len() && bytes[k].is_ascii_digit() {
                        k += 1;
                    }
                    j = k;
                }
            }
            let seguido_de_letra = j < bytes.len() && bytes[j].is_ascii_alphabetic();
            if !seguido_de_letra {
                let tok = &texto[i..j];
                let norm = tok.replace(',', ".");
                if let Ok(x) = norm.parse::<f64>() {
                    if coincide(x) {
                        salida.push_str(&texto[ultimo..i]);
                        salida.push(BLANCO_TEXTO);
                        salida.push_str(tok);
                        salida.push(BLANCO_FIN);
                        ultimo = j;
                        cambio = true;
                        i = j;
                        continue;
                    }
                }
            }
            i = j;
            continue;
        }
        i += 1;
    }
    if cambio {
        salida.push_str(&texto[ultimo..]);
        Some(salida)
    } else {
        None
    }
}

pub(crate) fn marcar_json(v: &Value) -> Value {
    match v {
        Value::String(s) => Value::String(format!("{BLANCO_TEXTO}{}{BLANCO_FIN}", sin_marcas(s))),
        Value::Number(n) => Value::String(format!("{BLANCO_ESCALAR}{n}{BLANCO_FIN}")),
        Value::Bool(b) => Value::String(format!("{BLANCO_ESCALAR}{b}{BLANCO_FIN}")),
        Value::Null => Value::String(format!("{BLANCO_TEXTO}{BLANCO_FIN}")),
        Value::Array(l) => Value::Array(l.iter().map(marcar_json).collect()),
        Value::Object(m) => {
            Value::Object(m.iter().map(|(k, x)| (k.clone(), marcar_json(x))).collect())
        }
    }
}

/// `X.blank` → el valor `X` en blanco, con el tipo que tendría `X` en YAML (`34.blank` es el
/// número 34). Recorre listas y objetos. Las claves no se tocan.
pub fn normalizar_blancos(v: Value) -> Value {
    match v {
        Value::String(s)
            if s.len() > SUFIJO_BLANCO.len()
                && s.ends_with(SUFIJO_BLANCO)
                && !s.chars().any(es_marca) =>
        {
            let adentro = &s[..s.len() - SUFIJO_BLANCO.len()];
            let val = yaml::parsear_escalar_blanco(adentro);
            marcar_json(&val)
        }
        Value::Array(l) => Value::Array(l.into_iter().map(normalizar_blancos).collect()),
        Value::Object(m) => Value::Object(
            m.into_iter()
                .map(|(k, x)| (k, normalizar_blancos(x)))
                .collect(),
        ),
        otro => otro,
    }
}

pub(crate) fn contiene_sufijo_blanco(v: &Value) -> bool {
    match v {
        Value::String(s) => s.ends_with(SUFIJO_BLANCO),
        Value::Array(l) => l.iter().any(contiene_sufijo_blanco),
        Value::Object(m) => m.values().any(contiene_sufijo_blanco),
        _ => false,
    }
}

/// Las rutas (punteros JSON) de los valores en blanco de `v`.
pub(crate) fn rutas_en_blanco(v: &Value, base: &str, salida: &mut Vec<String>) {
    match v {
        Value::Object(m) => {
            for (k, x) in m {
                rutas_en_blanco(
                    x,
                    &format!("{base}/{}", k.replace('~', "~0").replace('/', "~1")),
                    salida,
                );
            }
        }
        Value::Array(l) => {
            for (i, x) in l.iter().enumerate() {
                rutas_en_blanco(x, &format!("{base}/{i}"), salida);
            }
        }
        otro if es_blanco(otro) => salida.push(base.to_string()),
        _ => {}
    }
}

/// `/frames/0/vars/1/value` → `frames[0].vars[1].value`.
pub(crate) fn ruta_legible(puntero: &str) -> String {
    let mut salida = String::new();
    for parte in puntero.split('/').skip(1) {
        let parte = parte.replace("~1", "/").replace("~0", "~");
        if parte.chars().all(|c| c.is_ascii_digit()) && !parte.is_empty() {
            salida.push_str(&format!("[{parte}]"));
        } else {
            if !salida.is_empty() {
                salida.push('.');
            }
            salida.push_str(&parte);
        }
    }
    salida
}
