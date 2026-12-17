//! Composición de documentos multi-diagrama (Fase 5.1 y 5.2):
//! `defaults`, `defs`, `$ref` (RFC 6901 acíclico), `extends`, `type: defs`, `fromModel`
//! y hash SHA-1 canónico sobre bloques expandidos.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value};
use sha1::{Digest, Sha1};

use crate::{Alineacion, Bloque, BloqueConSpan, ErrorDiagrama, Registro, Ubicacion};

/// Profundidad máxima de resolución de `$ref` para impedir ciclos o bombas de expansión.
const MAX_PROF_REF: usize = 16;

/// Cantidad máxima de bloques permitidos en un único documento (cuota anti-DoS).
pub const MAX_BLOQUES_EXPANDIDOS: usize = 256;

/// Tipo de función proyectora: recibe el modelo maestro (`&Value`), los parámetros de `fromModel`
/// y el bloque destino original, y devuelve el bloque plano proyectado.
pub type ProyectorFn = fn(&Value, &Bloque, &Bloque) -> Result<Bloque, ErrorDiagrama>;

/// Documento YAML/JSON parseado antes de expandir `defaults`/`defs`/`$ref`/`extends`/`fromModel`.
#[derive(Debug, Clone)]
pub struct DocumentoFuente {
    pub defaults: Option<Bloque>,
    pub defs: Bloque,
    pub imports: Vec<String>,
    pub bloques: Vec<BloqueConSpan>,
    /// `true` si el documento declaró `defaults`, `defs` o `imports` a nivel raíz.
    pub tiene_contexto_raiz: bool,
    /// Alineación horizontal al apilar múltiples diagramas (`left`, `center`, `right`).
    pub align: Option<Alineacion>,
}

impl DocumentoFuente {
    /// Indica si el documento (o alguno de sus bloques) usa composición compartida.
    pub fn usa_composicion(&self) -> bool {
        self.tiene_contexto_raiz
            || self.bloques.iter().any(|b| {
                b.bloque.get("type").and_then(Value::as_str) == Some("defs")
                    || b.bloque.contains_key("extends")
                    || b.bloque.contains_key("fromModel")
                    || contiene_ref(&Value::Object(b.bloque.clone()))
            })
    }
}

/// Fusión profunda de dos objetos JSON: los campos de `encima` sobreescriben a `base`.
/// Si ambos valores son objetos, se fusionan recursivamente; en caso contrario gana `encima`.
pub fn fusionar_bloques(base: &Bloque, encima: &Bloque) -> Bloque {
    let mut salida = base.clone();
    for (k, v) in encima {
        match (salida.get_mut(k), v) {
            (Some(Value::Object(dest)), Value::Object(src)) => {
                *dest = fusionar_bloques(dest, src);
            }
            _ => {
                salida.insert(k.clone(), v.clone());
            }
        }
    }
    salida
}

fn contiene_ref(v: &Value) -> bool {
    match v {
        Value::Object(m) => m.contains_key("$ref") || m.values().any(contiene_ref),
        Value::Array(arr) => arr.iter().any(contiene_ref),
        _ => false,
    }
}

/// Resuelve un puntero JSON Reference (`#/defs/planta_g1` o `planta_g1`) dentro de `defs`.
pub fn resolver_puntero<'a>(defs: &'a Bloque, puntero: &str) -> Result<&'a Value, ErrorDiagrama> {
    let ruta = if let Some(r) = puntero.strip_prefix("#/defs/") {
        r
    } else if let Some(r) = puntero.strip_prefix("#/") {
        if let Some(sub) = r.strip_prefix("defs/") {
            sub
        } else {
            return Err(ErrorDiagrama::new(format!(
                "$ref inválido {puntero:?}: debe apuntar a '#/defs/<clave>'"
            )));
        }
    } else if !puntero.starts_with('#') {
        puntero
    } else {
        return Err(ErrorDiagrama::new(format!(
            "$ref inválido {puntero:?}: debe apuntar a '#/defs/<clave>'"
        )));
    };

    let mut actual: Option<&Value> = None;
    for (idx, seg_raw) in ruta.split('/').enumerate() {
        let seg = seg_raw.replace("~1", "/").replace("~0", "~");
        if idx == 0 {
            actual = defs.get(&seg);
        } else {
            actual = match actual {
                Some(Value::Object(m)) => m.get(&seg),
                Some(Value::Array(arr)) => seg.parse::<usize>().ok().and_then(|i| arr.get(i)),
                _ => None,
            };
        }
        if actual.is_none() {
            return Err(ErrorDiagrama::new(format!(
                "$ref no encontrado: {puntero:?} (falló en {seg:?})"
            )));
        }
    }
    actual.ok_or_else(|| ErrorDiagrama::new(format!("$ref vacío: {puntero:?}")))
}

fn resolver_refs_valor(
    v: &Value,
    defs: &Bloque,
    prof: usize,
    visitados: &mut BTreeSet<String>,
) -> Result<Value, ErrorDiagrama> {
    if prof > MAX_PROF_REF {
        return Err(ErrorDiagrama::new(format!(
            "$ref excede la profundidad máxima ({MAX_PROF_REF})"
        )));
    }
    match v {
        Value::Array(arr) => {
            let mut out = Vec::with_capacity(arr.len());
            for item in arr {
                out.push(resolver_refs_valor(item, defs, prof, visitados)?);
            }
            Ok(Value::Array(out))
        }
        Value::Object(m) => {
            if let Some(ref_val) = m.get("$ref") {
                let Some(puntero) = ref_val.as_str() else {
                    return Err(ErrorDiagrama::new("'$ref' tiene que ser un texto"));
                };
                if !visitados.insert(puntero.to_string()) {
                    return Err(ErrorDiagrama::new(format!(
                        "ciclo detectado al resolver $ref {puntero:?}"
                    )));
                }
                let destino = resolver_puntero(defs, puntero)?;
                let resuelto = resolver_refs_valor(destino, defs, prof + 1, visitados)?;
                visitados.remove(puntero);

                if m.len() == 1 {
                    return Ok(resuelto);
                }
                // Si el objeto combina `$ref` con claves hermanas, fusionamos encima.
                let Value::Object(base_obj) = resuelto else {
                    return Err(ErrorDiagrama::new(format!(
                        "$ref {puntero:?} con claves adicionales requiere que el destino sea un objeto"
                    )));
                };
                let mut extras = Map::new();
                for (k, val) in m {
                    if k != "$ref" {
                        extras.insert(k.clone(), resolver_refs_valor(val, defs, prof, visitados)?);
                    }
                }
                return Ok(Value::Object(fusionar_bloques(&base_obj, &extras)));
            }
            let mut out = Map::new();
            for (k, val) in m {
                out.insert(k.clone(), resolver_refs_valor(val, defs, prof, visitados)?);
            }
            Ok(Value::Object(out))
        }
        otro => Ok(otro.clone()),
    }
}

/// Resultado de expandir un documento: bloques planos listos para renderizar y definiciones
/// acumuladas (incluyendo las aportadas por bloques `type: defs`).
#[derive(Debug, Clone)]
pub struct DocumentoExpandido {
    pub bloques: Vec<BloqueConSpan>,
    pub defs: Bloque,
    /// Mapa `indice_bloque -> nombre_modelo_en_defs` para validación cruzada (Fase 5.3).
    pub origenes_modelo: BTreeMap<usize, String>,
    /// Alineación horizontal declarada en la raíz del documento (`align`).
    pub align: Option<Alineacion>,
}

/// Expande `defaults`, `defs`, `$ref`, `extends`, bloques `type: defs` y `fromModel`
/// usando los proyectores opcionales de `reg`.
pub fn expandir_documento(
    doc: &DocumentoFuente,
    defs_externos: Option<&Bloque>,
    reg: Option<&Registro>,
) -> Result<DocumentoExpandido, ErrorDiagrama> {
    if doc.bloques.len() > MAX_BLOQUES_EXPANDIDOS {
        return Err(ErrorDiagrama::new(format!(
            "el documento contiene {} bloques (máximo permitido: {MAX_BLOQUES_EXPANDIDOS})",
            doc.bloques.len()
        )));
    }
    let mut defs = defs_externos.cloned().unwrap_or_default();
    for (k, v) in &doc.defs {
        defs.insert(k.clone(), v.clone());
    }

    // Primero resolvemos defaults (pueden contener `$ref`).
    let defaults_resueltos: Option<Bloque> = match &doc.defaults {
        Some(d) => {
            let mut vis = BTreeSet::new();
            match resolver_refs_valor(&Value::Object(d.clone()), &defs, 0, &mut vis)? {
                Value::Object(m) => Some(m),
                _ => None,
            }
        }
        None => None,
    };

    let mut bloques_salida: Vec<BloqueConSpan> = Vec::new();
    let mut por_id: BTreeMap<String, Bloque> = BTreeMap::new();
    let mut origenes_modelo: BTreeMap<usize, String> = BTreeMap::new();

    for item in &doc.bloques {
        // Bloque declarativo `type: defs`: acumula definiciones en la sesión sin emitir SVG.
        if item.bloque.get("type").and_then(Value::as_str) == Some("defs") {
            for (k, v) in &item.bloque {
                if k != "type" && k != "id" {
                    defs.insert(k.clone(), v.clone());
                }
            }
            continue;
        }

        // 1. Resolver `$ref` dentro del bloque.
        let mut vis = BTreeSet::new();
        let resuelto_val =
            resolver_refs_valor(&Value::Object(item.bloque.clone()), &defs, 0, &mut vis)
                .map_err(|e| item.ubicar_error(e))?;
        let mut bloque = match resuelto_val {
            Value::Object(m) => m,
            _ => unreachable!("un bloque siempre es un objeto"),
        };

        // 2. Resolver `extends: <id_bloque>` sobre bloques previos del mismo documento.
        if let Some(ext_val) = bloque.remove("extends") {
            let Some(id_base) = ext_val.as_str() else {
                let err = ErrorDiagrama::new("'extends' tiene que ser el id de un bloque previo");
                let u = item.ubicacion_de("extends").unwrap_or(item.ubicacion);
                return Err(err.con_ubicacion(u));
            };
            let Some(base) = por_id.get(id_base) else {
                let err = ErrorDiagrama::new(format!(
                    "extends: no existe un bloque previo con id {id_base:?}"
                ));
                let u = item.ubicacion_de("extends").unwrap_or(item.ubicacion);
                return Err(err.con_ubicacion(u));
            };
            bloque = fusionar_bloques(base, &bloque);
        }

        // 3. Aplicar `defaults` del documento (el bloque sobreescribe a `defaults`).
        if let Some(ref def_base) = defaults_resueltos {
            bloque = fusionar_bloques(def_base, &bloque);
        }

        // 4. Resolver proyección `fromModel` si está presente y hay `Registro`.
        // Si `reg` es `None` (p. ej. `dibu_core.wasm` sin familias), se preserva `fromModel`
        // para que el shard correspondiente resuelva la proyección.
        if let Some(registro) = reg {
            if let Some(fm_val) = bloque.remove("fromModel") {
                let (source_ref, params_fm) = match fm_val {
                    Value::String(s) => (s, Map::new()),
                    Value::Object(mut m) => {
                        let src = m
                            .remove("source")
                            .and_then(|v| v.as_str().map(str::to_string))
                            .ok_or_else(|| {
                                ErrorDiagrama::new(
                                    "fromModel: falta 'source' (ej. '#/defs/planta')",
                                )
                                .con_ubicacion(
                                    item.ubicacion_de("fromModel").unwrap_or(item.ubicacion),
                                )
                            })?;
                        (src, m)
                    }
                    _ => {
                        return Err(ErrorDiagrama::new(
                            "fromModel tiene que ser un texto '#.../defs/...' o un objeto {source, ...}",
                        )
                        .con_ubicacion(item.ubicacion_de("fromModel").unwrap_or(item.ubicacion)));
                    }
                };

                let modelo_val = resolver_puntero(&defs, &source_ref).map_err(|e| {
                    e.con_ubicacion(item.ubicacion_de("fromModel").unwrap_or(item.ubicacion))
                })?;
                let modelo_resuelto = {
                    let mut v2 = BTreeSet::new();
                    resolver_refs_valor(modelo_val, &defs, 0, &mut v2).map_err(|e| {
                        e.con_ubicacion(item.ubicacion_de("fromModel").unwrap_or(item.ubicacion))
                    })?
                };

                let tipo_dest = bloque
                    .get("type")
                    .and_then(Value::as_str)
                    .ok_or_else(|| {
                        ErrorDiagrama::new("fromModel: el bloque tiene que especificar 'type'")
                            .con_ubicacion(item.ubicacion)
                    })?
                    .to_string();

                let tipo_canon = registro.resolver_tipo(&tipo_dest).ok_or_else(|| {
                    ErrorDiagrama::new(format!("tipo de bloque no soportado: {tipo_dest:?}"))
                        .con_ubicacion(item.ubicacion_de("type").unwrap_or(item.ubicacion))
                })?;

                let proyectado = registro
                    .proyectar(tipo_canon, &modelo_resuelto, &params_fm, &bloque)
                    .map_err(|e| item.ubicar_error(e))?;
                // El bloque explícito conserva prioridad sobre campos generados por el proyector.
                bloque = fusionar_bloques(&proyectado, &bloque);

                let clave_modelo = source_ref
                    .strip_prefix("#/defs/")
                    .unwrap_or(&source_ref)
                    .to_string();
                origenes_modelo.insert(bloques_salida.len(), clave_modelo);
            }
        }

        if let Some(id) = bloque.get("id").and_then(Value::as_str) {
            if !id.is_empty() {
                por_id.insert(id.to_string(), bloque.clone());
            }
        }

        bloques_salida.push(BloqueConSpan {
            bloque,
            ubicacion: item.ubicacion,
            spans: item.spans.clone(),
        });
    }

    Ok(DocumentoExpandido {
        bloques: bloques_salida,
        defs,
        origenes_modelo,
        align: doc.align,
    })
}

/// Nombre determinista `estructura-<sha1>.svg` calculado sobre la representación JSON canónica
/// de uno o varios bloques ya expandidos (cualquier edición en `defs` o `defaults` cambia el hash).
pub fn nombre_svg_canonico(bloques: &[Bloque]) -> String {
    let mut hasher = Sha1::new();
    let json = serde_json::to_string(bloques).unwrap_or_default();
    hasher.update(json.as_bytes());
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(12);
    for b in &digest[..6] {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{b:02x}");
    }
    format!("estructura-{hex}.svg")
}

/// Helper para ubicar un error en un mapa de spans cuando se construye fuera de `BloqueConSpan`.
pub fn ubicacion_o_inicio(
    spans: &BTreeMap<String, Ubicacion>,
    clave: &str,
    base: Ubicacion,
) -> Ubicacion {
    spans.get(clave).copied().unwrap_or(base)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::yaml::leer_documento_con_span;

    #[test]
    fn expande_defaults_defs_ref_y_extends() {
        let yaml = r##"
defaults:
  theme: dark
defs:
  datos_base: [10, 20, 30]
blocks:
  - id: clave
    type: array
    title: Ejercicio 1
    values:
      $ref: "#/defs/datos_base"
  - id: alumno
    extends: clave
    title: Ejercicio 1 (alumno)
    blankAddrs: true
"##;
        let doc = leer_documento_con_span(yaml).unwrap();
        assert!(doc.usa_composicion());
        let exp = expandir_documento(&doc, None, None).unwrap();
        assert_eq!(exp.bloques.len(), 2);

        let b0 = &exp.bloques[0].bloque;
        assert_eq!(b0["theme"], "dark");
        assert_eq!(b0["values"], serde_json::json!([10, 20, 30]));

        let b1 = &exp.bloques[1].bloque;
        assert_eq!(b1["type"], "array");
        assert_eq!(b1["theme"], "dark");
        assert_eq!(b1["values"], serde_json::json!([10, 20, 30]));
        assert_eq!(b1["title"], "Ejercicio 1 (alumno)");
        assert_eq!(b1["blankAddrs"], true);
        assert!(!b1.contains_key("extends"));
    }

    #[test]
    fn detecta_ciclo_en_ref() {
        let yaml = r##"
defs:
  a:
    $ref: "#/defs/b"
  b:
    $ref: "#/defs/a"
blocks:
  - type: array
    values:
      $ref: "#/defs/a"
"##;
        let doc = leer_documento_con_span(yaml).unwrap();
        let err = expandir_documento(&doc, None, None).unwrap_err();
        assert!(err.0.contains("ciclo"), "{}", err.0);
    }

    #[test]
    fn nombre_svg_canonico_cambia_si_cambia_defs() {
        let y1 = "defs:\n  v: [1, 2]\nblocks:\n  - type: array\n    values: { $ref: '#/defs/v' }\n";
        let y2 = "defs:\n  v: [1, 3]\nblocks:\n  - type: array\n    values: { $ref: '#/defs/v' }\n";
        let b1: Vec<Bloque> = expandir_documento(&leer_documento_con_span(y1).unwrap(), None, None)
            .unwrap()
            .bloques
            .into_iter()
            .map(|x| x.bloque)
            .collect();
        let b2: Vec<Bloque> = expandir_documento(&leer_documento_con_span(y2).unwrap(), None, None)
            .unwrap()
            .bloques
            .into_iter()
            .map(|x| x.bloque)
            .collect();
        assert_ne!(nombre_svg_canonico(&b1), nombre_svg_canonico(&b2));
    }

    #[test]
    fn rechaza_exceso_de_bloques_anti_dos() {
        let mut yaml = String::from("blocks:\n");
        for i in 0..=MAX_BLOQUES_EXPANDIDOS {
            yaml.push_str(&format!("  - type: array\n    id: b{i}\n    values: [1]\n"));
        }
        let doc = leer_documento_con_span(&yaml).unwrap();
        let err = expandir_documento(&doc, None, None).unwrap_err();
        assert!(err.0.contains("máximo permitido"), "{}", err.0);
    }
}
