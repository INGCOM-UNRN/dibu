//! Validación cruzada de integridad referencial inter-diagrama (Fase 5.3):
//! detecta tags/ids inexistentes, deriva de atributos compartidos (`sil`, `voting`, `zone`,
//! `bus`, `voltage`) y entidades huérfanas (`--check-coverage`) respecto de los modelos en `defs`.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::{Aviso, BloqueConSpan, DocumentoExpandido};

const ATRIBUTOS_COMPARTIDOS: &[&str] = &["sil", "voting", "zone", "bus", "voltage"];

/// Opciones para [`validar_conjunto`].
#[derive(Debug, Clone, Copy, Default)]
pub struct OpcIntegridad {
    /// Si es `true`, reporta entidades declaradas en el modelo maestro no cubiertas por ningún bloque.
    pub check_coverage: bool,
}

#[derive(Debug, Default)]
struct CatalogoMaestro {
    /// `id_o_tag -> mapa de atributos compartidos (sil, voting, zone, bus, voltage)`.
    entidades: BTreeMap<String, BTreeMap<String, Value>>,
}

impl CatalogoMaestro {
    fn desde_modelo(modelo: &Value) -> Self {
        let mut cat = Self::default();
        let Some(obj) = modelo.as_object() else {
            return cat;
        };
        for lista_k in ["equipment", "instruments", "buses", "zones"] {
            if let Some(arr) = obj.get(lista_k).and_then(Value::as_array) {
                for item in arr {
                    let Some(m) = item.as_object() else {
                        continue;
                    };
                    let clave = m
                        .get("tag")
                        .or_else(|| m.get("id"))
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .filter(|s| !s.is_empty());
                    let Some(clave) = clave else {
                        continue;
                    };
                    let entry = cat.entidades.entry(clave.to_string()).or_default();
                    for &attr in ATRIBUTOS_COMPARTIDOS {
                        if let Some(v) = m.get(attr).filter(|v| !v.is_null()) {
                            entry.insert(attr.to_string(), v.clone());
                        }
                    }
                    // Si la entidad tiene `id` y además `tag`, indexamos ambos con los mismos atributos.
                    if let (Some(id), Some(tag)) = (
                        m.get("id").and_then(Value::as_str),
                        m.get("tag").and_then(Value::as_str),
                    ) {
                        if id != tag && !id.is_empty() && !tag.is_empty() {
                            let attrs = entry.clone();
                            cat.entidades.entry(id.to_string()).or_insert(attrs);
                        }
                    }
                }
            }
        }
        cat
    }
}

/// Audita la coherencia referencial entre todos los bloques de un [`DocumentoExpandido`]
/// y los modelos compartidos en `exp.defs`.
pub fn validar_conjunto(exp: &DocumentoExpandido, opc: OpcIntegridad) -> Vec<Aviso> {
    let mut catalogos: BTreeMap<String, CatalogoMaestro> = BTreeMap::new();
    for (nombre, val) in &exp.defs {
        let cat = CatalogoMaestro::desde_modelo(val);
        if !cat.entidades.is_empty() {
            catalogos.insert(nombre.clone(), cat);
        }
    }
    if catalogos.is_empty() {
        return Vec::new();
    }

    // Catálogo unificado para bloques que no usaron `fromModel` pero comparten el mismo documento.
    let mut maestro_global = CatalogoMaestro::default();
    for cat in catalogos.values() {
        for (k, attrs) in &cat.entidades {
            let entry = maestro_global.entidades.entry(k.clone()).or_default();
            for (ak, av) in attrs {
                entry.insert(ak.clone(), av.clone());
            }
        }
    }

    let mut cubiertas: BTreeSet<String> = BTreeSet::new();
    let mut hallazgos: Vec<Aviso> = Vec::new();

    for (idx_bloque, item) in exp.bloques.iter().enumerate() {
        let cat = exp
            .origenes_modelo
            .get(&idx_bloque)
            .and_then(|m| catalogos.get(m))
            .unwrap_or(&maestro_global);

        let tipo = item
            .bloque
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("bloque");

        auditar_bloque(item, tipo, cat, &mut cubiertas, &mut hallazgos);
    }

    if opc.check_coverage {
        for entidad in maestro_global.entidades.keys() {
            if !cubiertas.contains(entidad) {
                hallazgos.push(Aviso::advertencia(
                    format!(
                        "cobertura: la entidad '{entidad}' del modelo maestro no aparece en ningún diagrama"
                    ),
                    Some(entidad.clone()),
                ));
            }
        }
    }

    hallazgos
}

fn auditar_bloque(
    item: &BloqueConSpan,
    tipo: &str,
    cat: &CatalogoMaestro,
    cubiertas: &mut BTreeSet<String>,
    hallazgos: &mut Vec<Aviso>,
) {
    let listas_entidades = [
        "equipment",
        "instruments",
        "causes",
        "effects",
        "feeders",
        "buses",
        "zones",
    ];
    for campo in listas_entidades {
        let Some(arr) = item.bloque.get(campo).and_then(Value::as_array) else {
            continue;
        };
        for (i, elem) in arr.iter().enumerate() {
            let Some(m) = elem.as_object() else {
                continue;
            };
            let clave = m
                .get("tag")
                .or_else(|| m.get("id"))
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty());
            let Some(clave) = clave else {
                continue;
            };
            let ruta_base = format!("{campo}[{i}]");
            let u_elem = item
                .ubicacion_de(&format!("{ruta_base}.tag"))
                .or_else(|| item.ubicacion_de(&format!("{ruta_base}.id")))
                .or_else(|| item.ubicacion_de(&ruta_base))
                .unwrap_or(item.ubicacion);

            match cat.entidades.get(clave) {
                Some(attrs_maestro) => {
                    cubiertas.insert(clave.to_string());
                    for &attr in ATRIBUTOS_COMPARTIDOS {
                        if let (Some(v_local), Some(v_maestro)) = (
                            m.get(attr).filter(|v| !v.is_null()),
                            attrs_maestro.get(attr),
                        ) {
                            if v_local != v_maestro {
                                let u_attr = item
                                    .ubicacion_de(&format!("{ruta_base}.{attr}"))
                                    .unwrap_or(u_elem);
                                hallazgos.push(
                                    Aviso::error(
                                        format!(
                                            "{tipo}: conflicto en '{clave}.{attr}': el diagrama declara {v_local} pero el modelo maestro define {v_maestro}"
                                        ),
                                        Some(format!("{ruta_base}.{attr}")),
                                    )
                                    .con_ubicacion(u_attr),
                                );
                            }
                        }
                    }
                }
                None => {
                    // Si es un diagrama satélite (cause_effect, loop_diagram, single_line) y
                    // cita un tag que no existe en el catálogo maestro, reportamos la deriva.
                    if matches!(
                        tipo,
                        "cause_effect" | "loop_diagram" | "single_line" | "instrumentation"
                    ) {
                        hallazgos.push(
                            Aviso::error(
                                format!(
                                    "{tipo}: la entidad '{clave}' no existe en el catálogo maestro"
                                ),
                                Some(ruta_base),
                            )
                            .con_ubicacion(u_elem),
                        );
                    }
                }
            }
        }
    }

    // Recorrer nodos de `fault_tree` (`top.children...`) para marcar cobertura y validar existencia.
    if tipo == "fault_tree" {
        if let Some(top) = item.bloque.get("top") {
            marcar_nodos_arbol(top, cat, cubiertas);
        }
    }
}

fn marcar_nodos_arbol(v: &Value, cat: &CatalogoMaestro, cubiertas: &mut BTreeSet<String>) {
    if let Some(obj) = v.as_object() {
        if let Some(id) = obj.get("id").and_then(Value::as_str) {
            if cat.entidades.contains_key(id) {
                cubiertas.insert(id.to_string());
            }
        }
        if let Some(hijos) = obj.get("children").and_then(Value::as_array) {
            for h in hijos {
                marcar_nodos_arbol(h, cat, cubiertas);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{expandir_documento, leer_documento_con_span};

    #[test]
    fn detecta_conflicto_de_sil_y_tag_inexistente_con_span() {
        let yaml = r#"
defs:
  planta:
    instruments:
      - { tag: PSHH-051, sil: 2, voting: 2oo3 }
blocks:
  - type: cause_effect
    causes:
      - { id: PSHH-051, tag: PSHH-051, sil: 1 }
      - { id: PSHH-999, tag: PSHH-999 }
    effects:
      - { id: SDV-101 }
    matrix: []
"#;
        let doc = leer_documento_con_span(yaml).unwrap();
        let exp = expandir_documento(&doc, None, None).unwrap();
        let avisos = validar_conjunto(&exp, OpcIntegridad::default());
        assert!(
            avisos
                .iter()
                .any(|a| a.mensaje.contains("PSHH-051.sil") && a.ubicacion.is_some()),
            "esperaba conflicto de SIL con span: {avisos:?}"
        );
        assert!(
            avisos
                .iter()
                .any(|a| a.mensaje.contains("PSHH-999") && a.mensaje.contains("no existe")),
            "esperaba error por tag inexistente: {avisos:?}"
        );
    }

    #[test]
    fn check_coverage_reporta_entidades_huerfanas() {
        let yaml = r#"
defs:
  planta:
    equipment:
      - { id: V-101, kind: vessel }
      - { id: P-102, kind: pump }
blocks:
  - type: process
    equipment:
      - { id: V-101, kind: vessel, at: [2, 2] }
"#;
        let doc = leer_documento_con_span(yaml).unwrap();
        let exp = expandir_documento(&doc, None, None).unwrap();
        let avisos = validar_conjunto(
            &exp,
            OpcIntegridad {
                check_coverage: true,
            },
        );
        assert_eq!(avisos.len(), 1);
        assert!(avisos[0].mensaje.contains("P-102"));
    }
}
