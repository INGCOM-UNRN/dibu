//! `dibu layout`: escribe en el archivo de origen las posiciones que elige la disposición
//! automática (`proceso::disponer` de `process`, `industrial::disponer` de `instrumentation`)
//! para los equipos e instrumentos sin `at`.
//!
//! La reescritura es quirúrgica: un parser YAML que da la posición de cada nodo en el texto
//! (`saphyr-parser`) ubica cada elemento y se inserta o se reemplaza sólo `at: [x, y]`. Los
//! comentarios, el orden de las claves, las comillas y el estilo (`{...}` en una línea o un
//! diccionario en bloque) quedan como estaban.

use dibu_core::disposicion::Posicion;
use dibu_core::{leer_bloques, Bloque};
use regex::Regex;
use saphyr_parser::{Event, Parser, Span};
use serde_json::Value;

/// Un `at` escrito o cambiado.
#[derive(Debug, Clone, PartialEq)]
pub struct Cambio {
    /// La línea (desde 1) del elemento en el archivo.
    pub linea: usize,
    pub id: String,
    /// El valor que tenía, si tenía.
    pub antes: Option<String>,
    pub ahora: String,
}

// --------------------------------------------------------------------------- árbol con posiciones

#[derive(Debug)]
enum Forma {
    Mapa(Vec<(Nodo, Nodo)>),
    Lista(Vec<Nodo>),
    Escalar(String),
    Otro,
}

/// Un nodo del YAML con su rango en el texto (en bytes).
#[derive(Debug)]
struct Nodo {
    forma: Forma,
    ini: usize,
    fin: usize,
    /// Columna (en caracteres) donde empieza.
    col: usize,
    /// `{...}` o `[...]`.
    flujo: bool,
}

impl Nodo {
    fn valor(&self, clave: &str) -> Option<&Nodo> {
        self.entrada(clave).map(|(_, v)| v)
    }

    fn entrada(&self, clave: &str) -> Option<&(Nodo, Nodo)> {
        match &self.forma {
            Forma::Mapa(m) => m
                .iter()
                .find(|(k, _)| matches!(&k.forma, Forma::Escalar(s) if s == clave)),
            _ => None,
        }
    }
}

/// Lee los documentos del texto como árboles con posiciones en bytes.
fn documentos(texto: &str) -> Result<Vec<Nodo>, String> {
    // Las posiciones del parser son en caracteres: tabla de caracteres a bytes.
    let mut bytes: Vec<usize> = texto.char_indices().map(|(b, _)| b).collect();
    bytes.push(texto.len());
    let mut eventos = Parser::new_from_str(texto).peekable();
    let mut siguiente = || -> Result<Option<(Event, Span)>, String> {
        eventos
            .next()
            .transpose()
            .map_err(|e| format!("YAML inválido: {e}"))
    };
    let mut salida = Vec::new();
    loop {
        match siguiente()? {
            None | Some((Event::StreamEnd, _)) => break,
            Some((Event::DocumentStart(_), _)) => {
                let (ev, sp) = siguiente()?.ok_or("YAML incompleto")?;
                salida.push(nodo(ev, sp, &mut siguiente, &bytes)?);
            }
            Some(_) => {}
        }
    }
    Ok(salida)
}

fn nodo<'a>(
    ev: Event<'a>,
    sp: Span,
    siguiente: &mut impl FnMut() -> Result<Option<(Event<'a>, Span)>, String>,
    bytes: &[usize],
) -> Result<Nodo, String> {
    let b = |i: usize| bytes[i.min(bytes.len() - 1)];
    let flujo = sp.end.index() > sp.start.index();
    let (ini, col) = (b(sp.start.index()), sp.start.col());
    match ev {
        Event::Scalar(s, ..) => Ok(Nodo {
            forma: Forma::Escalar(s.into_owned()),
            ini,
            fin: b(sp.end.index()),
            col,
            flujo: false,
        }),
        Event::MappingStart(..) | Event::SequenceStart(..) => {
            let es_mapa = matches!(ev, Event::MappingStart(..));
            let mut hijos: Vec<Nodo> = Vec::new();
            let fin = loop {
                let (e, s) = siguiente()?.ok_or("YAML incompleto")?;
                match e {
                    Event::MappingEnd | Event::SequenceEnd => {
                        // En `{...}` el fin es la llave que cierra (el rango del evento sigue
                        // hasta un comentario); en bloque, el fin del último hijo.
                        break if flujo {
                            b(s.start.index() + 1)
                        } else {
                            hijos.last().map(|h| h.fin).unwrap_or(ini)
                        };
                    }
                    e => hijos.push(nodo(e, s, siguiente, bytes)?),
                }
            };
            let forma = if es_mapa {
                let mut pares = Vec::new();
                let mut it = hijos.into_iter();
                while let (Some(k), Some(v)) = (it.next(), it.next()) {
                    pares.push((k, v));
                }
                Forma::Mapa(pares)
            } else {
                Forma::Lista(hijos)
            };
            Ok(Nodo {
                forma,
                ini,
                fin,
                col,
                flujo,
            })
        }
        _ => Ok(Nodo {
            forma: Forma::Otro,
            ini,
            fin: b(sp.end.index()),
            col,
            flujo: false,
        }),
    }
}

/// Los nodos de los bloques de un documento, en el orden de `leer_bloques`: un bloque, una
/// lista de bloques o `blocks:` con la lista.
fn nodos_bloque(raiz: &Nodo) -> Vec<&Nodo> {
    let raiz = raiz.valor("blocks").unwrap_or(raiz);
    match &raiz.forma {
        Forma::Lista(l) => l.iter().collect(),
        Forma::Mapa(_) => vec![raiz],
        _ => Vec::new(),
    }
}

// --------------------------------------------------------------------------- reescritura

/// Un número como se escribe a mano: `4`, `3.5`, `3.96`.
fn numero(v: f64) -> String {
    let r = (v * 100.0).round() / 100.0;
    let r = if r == 0.0 { 0.0 } else { r };
    let t = format!("{r:.2}");
    t.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn par(p: (f64, f64)) -> String {
    format!("[{}, {}]", numero(p.0), numero(p.1))
}

/// Las posiciones de un bloque, si es de un tipo con disposición automática.
fn posiciones(b: &Bloque, todas: bool) -> Result<Vec<Posicion>, String> {
    match b.get("type").and_then(Value::as_str) {
        Some("process") => dibu_sheet::proceso::disponer(b, todas).map_err(|e| e.to_string()),
        #[cfg(feature = "control")]
        Some("instrumentation") => {
            dibu_control::industrial::disponer(b, todas).map_err(|e| e.to_string())
        }
        _ => Ok(Vec::new()),
    }
}

/// Las ediciones (rango en bytes y texto nuevo) que escriben las posiciones de los bloques
/// de `texto`, con `base` sumado a los rangos.
fn ediciones(
    texto: &str,
    base: usize,
    todas: bool,
) -> Result<Vec<(usize, usize, String, Cambio)>, String> {
    let mut salida = Vec::new();
    for doc in documentos(texto)? {
        let nodos = nodos_bloque(&doc);
        if nodos.is_empty() {
            continue;
        }
        // Los valores, con el mismo lector que el resto de dibu (blancos, YAML 1.2).
        let bloques = leer_bloques(&texto[doc.ini..doc.fin]).map_err(|e| e.to_string())?;
        if bloques.len() != nodos.len() {
            return Err("no se pudieron ubicar los bloques en el texto".into());
        }
        for (b, n) in bloques.iter().zip(nodos) {
            for p in posiciones(b, todas)? {
                if !p.automatica {
                    continue;
                }
                let Some(Forma::Lista(items)) = n.valor(p.lista).map(|v| &v.forma) else {
                    continue;
                };
                let Some(item) = items.get(p.indice) else {
                    continue;
                };
                if let Some(e) = editar_at(texto, item, par(p.at), &p.id, p.lista) {
                    salida.push((e.0 + base, e.1 + base, e.2, e.3));
                }
            }
        }
    }
    Ok(salida)
}

/// La edición que deja `at: <nuevo>` en el elemento, o nada si ya lo tiene.
fn editar_at(
    texto: &str,
    item: &Nodo,
    nuevo: String,
    id: &str,
    lista: &str,
) -> Option<(usize, usize, String, Cambio)> {
    let Forma::Mapa(entradas) = &item.forma else {
        return None;
    };
    let cambio = |antes: Option<String>| Cambio {
        linea: 0,
        id: id.to_string(),
        antes,
        ahora: nuevo.clone(),
    };
    if let Some((k, v)) = item.entrada("at") {
        let antes = texto[v.ini..v.fin].trim().to_string();
        if antes == nuevo {
            return None;
        }
        // Desde el fin de la clave: también reemplaza un `at:` en bloque (una lista con
        // guiones en varias líneas) por la forma `[x, y]`.
        return Some((k.fin, v.fin, format!(": {nuevo}"), cambio(Some(antes))));
    }
    // Sin `at`: va después de `kind` (o de `tag` en un instrumento, o del id), como en los
    // ejemplos; si no, al final.
    let ancla = ["kind", "tag", "id"]
        .iter()
        .filter(|c| lista == "equipment" || **c != "kind")
        .find_map(|c| item.entrada(c))
        .or_else(|| entradas.last());
    if item.flujo {
        let (pos, texto_nuevo) = match ancla {
            Some((_, v)) => (v.fin, format!(", at: {nuevo}")),
            // `{}`: antes de la llave que cierra.
            None => (item.fin - 1, format!("at: {nuevo}")),
        };
        return Some((pos, pos, texto_nuevo, cambio(None)));
    }
    let (k, v) = ancla?;
    // En bloque: un renglón nuevo debajo del de la ancla (después de su comentario, si tiene),
    // con la misma sangría.
    let fin_renglon = texto[v.fin..]
        .find('\n')
        .map(|i| v.fin + i)
        .unwrap_or(texto.len());
    let fin_renglon = if texto[..fin_renglon].ends_with('\r') {
        fin_renglon - 1
    } else {
        fin_renglon
    };
    let salto = if texto[fin_renglon..].starts_with("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    Some((
        fin_renglon,
        fin_renglon,
        format!("{salto}{}at: {nuevo}", " ".repeat(k.col)),
        cambio(None),
    ))
}

/// Aplica las ediciones y completa la línea de cada cambio.
fn aplicar(
    texto: &str,
    mut eds: Vec<(usize, usize, String, Cambio)>,
) -> Result<(String, Vec<Cambio>), String> {
    eds.sort_by_key(|e| (e.0, e.1));
    for w in eds.windows(2) {
        if w[0].1 > w[1].0 {
            return Err(format!(
                "dos posiciones se pisan en el texto ({} y {})",
                w[0].3.id, w[1].3.id
            ));
        }
    }
    let mut cambios = Vec::with_capacity(eds.len());
    let mut nuevo = texto.to_string();
    for (ini, fin, t, mut c) in eds.into_iter().rev() {
        c.linea = texto[..ini].matches('\n').count() + 1;
        nuevo.replace_range(ini..fin, &t);
        cambios.push(c);
    }
    cambios.reverse();
    Ok((nuevo, cambios))
}

/// Escribe las posiciones en un archivo YAML (o JSON): devuelve el texto nuevo y los cambios.
pub fn disponer_yaml(texto: &str, todas: bool) -> Result<(String, Vec<Cambio>), String> {
    aplicar(texto, ediciones(texto, 0, todas)?)
}

/// Lo mismo en los bloques ```dibu (```estructura, ```statics) de un Markdown.
pub fn disponer_markdown(texto: &str, todas: bool) -> Result<(String, Vec<Cambio>), String> {
    let re_abre =
        Regex::new(r"^(?P<valla>`{3,}|~{3,})[ \t]*(?:dibu|estructura|statics)[ \t]*$").unwrap();
    let mut eds = Vec::new();
    // Los renglones con su posición en bytes.
    let mut renglones: Vec<(usize, &str)> = Vec::new();
    let mut pos = 0;
    for r in texto.split_inclusive('\n') {
        renglones.push((pos, r));
        pos += r.len();
    }
    let mut i = 0;
    while i < renglones.len() {
        let limpio = |r: &str| r.trim_end_matches(['\n', '\r']).to_string();
        if let Some(cap) = re_abre.captures(&limpio(renglones[i].1)) {
            let valla = cap["valla"].to_string();
            let ini = renglones.get(i + 1).map(|r| r.0).unwrap_or(texto.len());
            let mut j = i + 1;
            while j < renglones.len() && limpio(renglones[j].1).trim_end() != valla {
                j += 1;
            }
            if j < renglones.len() {
                let cuerpo = &texto[ini..renglones[j].0];
                let linea = i + 2;
                eds.extend(
                    ediciones(cuerpo, ini, todas)
                        .map_err(|e| format!("bloque de la línea {linea}: {e}"))?,
                );
            }
            i = j;
        }
        i += 1;
    }
    aplicar(texto, eds)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLUJO: &str = "\
# Un lazo de nivel.
type: process
equipment:
  - {id: T-101, kind: tank, name: Tanque}   # el pulmón
  - {id: P-101, kind: pump, at: [6, 4]}
instruments:
  - {tag: LT 101, location: field}
lines:
  - {from: T-101.outlet, to: P-101.suction}
  - {from: T-101.e@0.3, to: LT 101, kind: capillary}
";

    #[test]
    fn en_flujo_inserta_at_despues_de_kind_y_conserva_lo_demas() {
        let (nuevo, cambios) = disponer_yaml(FLUJO, false).unwrap();
        assert_eq!(cambios.len(), 2, "{cambios:?}");
        assert!(nuevo.contains("# Un lazo de nivel."));
        assert!(nuevo.contains("}   # el pulmón"));
        assert!(
            Regex::new(r"\{id: T-101, kind: tank, at: \[[-0-9.]+, [-0-9.]+\], name: Tanque\}")
                .unwrap()
                .is_match(&nuevo),
            "{nuevo}"
        );
        assert!(nuevo.contains("{id: P-101, kind: pump, at: [6, 4]}"));
        assert!(
            Regex::new(r"\{tag: LT 101, at: \[")
                .unwrap()
                .is_match(&nuevo),
            "{nuevo}"
        );
        assert_eq!(cambios[0].id, "T-101");
        assert_eq!(cambios[0].linea, 4);
        // Una segunda pasada no cambia nada.
        let (otra, cambios) = disponer_yaml(&nuevo, false).unwrap();
        assert!(cambios.is_empty());
        assert_eq!(otra, nuevo);
    }

    #[test]
    fn en_bloque_agrega_un_renglon_con_la_misma_sangria() {
        let texto = "\
type: process
equipment:
  - id: T-101
    kind: tank   # comentario
    name: Tanque
  - id: P-101
    kind: pump
lines:
  - {from: T-101.outlet, to: P-101.suction}
";
        let (nuevo, cambios) = disponer_yaml(texto, false).unwrap();
        assert_eq!(cambios.len(), 2);
        let renglones: Vec<&str> = nuevo.lines().collect();
        assert_eq!(renglones[3], "    kind: tank   # comentario");
        assert!(renglones[4].starts_with("    at: ["), "{nuevo}");
        assert_eq!(renglones[5], "    name: Tanque");
        assert!(renglones[8].starts_with("    at: ["), "{nuevo}");
        assert!(disponer_yaml(&nuevo, false).unwrap().1.is_empty());
    }

    #[test]
    fn con_todas_reemplaza_tambien_las_que_estan_en_bloque() {
        let texto = "\
type: process
equipment:
  - id: T-101
    kind: tank
    at:
      - 40
      - 40
  - {id: P-101, kind: pump, at: [60, 4]}
lines:
  - {from: T-101.outlet, to: P-101.suction}
";
        let (nuevo, cambios) = disponer_yaml(texto, true).unwrap();
        assert_eq!(cambios.len(), 2, "{cambios:?}");
        assert_eq!(cambios[0].antes.as_deref(), Some("- 40\n      - 40"));
        assert!(!nuevo.contains("- 40"), "{nuevo}");
        assert!(Regex::new(r"(?m)^    at: \[[-0-9.]+, [-0-9.]+\]$")
            .unwrap()
            .is_match(&nuevo));
        assert!(!nuevo.contains("[60, 4]"));
        // Sin `todas`, no toca nada: tienen todas `at`.
        assert!(disponer_yaml(texto, false).unwrap().1.is_empty());
    }

    #[test]
    fn una_lista_de_bloques_y_los_tipos_sin_disposicion() {
        let texto = "\
- type: stack
  values: [1, 2]
- id: lazo
  type: process
  equipment:
    - {id: T-101, kind: tank}
";
        let (nuevo, cambios) = disponer_yaml(texto, false).unwrap();
        assert_eq!(cambios.len(), 1);
        assert!(nuevo.contains("{id: T-101, kind: tank, at: ["), "{nuevo}");
        assert!(nuevo.starts_with("- type: stack\n  values: [1, 2]\n"));
    }

    #[test]
    fn markdown_reescribe_solo_los_bloques_de_dibu() {
        let texto = "\
# Apunte

```yaml
equipment:
  - {id: X, kind: tank}
```

```dibu
type: process
equipment:
  - {id: T-101, kind: tank}
```
";
        let (nuevo, cambios) = disponer_markdown(texto, false).unwrap();
        assert_eq!(cambios.len(), 1);
        assert_eq!(cambios[0].linea, 11);
        assert!(nuevo.contains("  - {id: X, kind: tank}\n```"));
        assert!(nuevo.contains("{id: T-101, kind: tank, at: ["), "{nuevo}");
        assert!(disponer_markdown(&nuevo, false).unwrap().1.is_empty());
    }

    #[cfg(feature = "control")]
    #[test]
    fn instrumentation_tambien() {
        let texto = "\
type: instrumentation
equipment:
  - {id: TK, kind: tank, label: TK-1}
  - {id: P1, kind: pump}
instruments:
  - {id: LT, tag: LT 1}
lines:
  - {from: TK, to: P1}
  - {from: TK, to: LT, kind: capillary}
";
        let (nuevo, cambios) = disponer_yaml(texto, false).unwrap();
        assert_eq!(cambios.len(), 3, "{cambios:?}");
        assert!(nuevo.contains("{id: TK, kind: tank, at: ["), "{nuevo}");
        assert!(nuevo.contains("{id: LT, tag: LT 1, at: ["), "{nuevo}");
        assert!(disponer_yaml(&nuevo, false).unwrap().1.is_empty());
    }

    #[test]
    fn numeros_como_a_mano() {
        assert_eq!(numero(4.0), "4");
        assert_eq!(numero(3.5), "3.5");
        assert_eq!(numero(3.956), "3.96");
        assert_eq!(numero(-0.001), "0");
        assert_eq!(par((1.25, -2.0)), "[1.25, -2]");
    }

    #[test]
    fn utf8_y_crlf() {
        let texto = "type: process\r\nequipment:\r\n  - id: T-101\r\n    name: Tanque pulmón ñ\r\n    kind: tank\r\n";
        let (nuevo, cambios) = disponer_yaml(texto, false).unwrap();
        assert_eq!(cambios.len(), 1);
        assert!(nuevo.contains("    kind: tank\r\n    at: ["), "{nuevo:?}");
    }
}
