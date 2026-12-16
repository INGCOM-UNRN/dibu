//! Renderizadores de structs, TADs y algoritmos de `dibu-cs` (`struct`, `adt`, `complexity`, `flowchart`, `cost_table`, `trace_table`).

use crate::common::{
    ancho_panel, encabezado, entero, entero_b, es_truthy, fmt_hex, hex_b, lista_de, lista_o_vacia,
    panel, str_o, tabla, texto, Bloque, ErrorDiagrama, Lienzo, Punto, TablaOpts, MONO, SANS,
};
use dibu_core::lectura::envolver_tipo;
use dibu_core::Registro;
use serde_json::Value;
use std::collections::BTreeMap;

/// Registra los 6 renderizadores de structs, TADs y algoritmos en el registro global.
pub fn registrar(reg: &mut Registro) {
    reg.registrar("struct", |c, b| {
        envolver_tipo(
            "struct",
            render_struct(c, b).and_then(|t| crate::common::pie_resumen(c, b, t)),
        )
    });
    reg.registrar("adt", |c, b| envolver_tipo("adt", render_adt(c, b)));
    reg.registrar("complexity", |c, b| {
        envolver_tipo("complexity", render_complexity(c, b))
    });
    reg.registrar("flowchart", |c, b| {
        envolver_tipo("flowchart", render_flowchart(c, b))
    });
    reg.registrar_diagnostico("flowchart", flujo::diagnosticar_flowchart);
    reg.registrar("cost_table", |c, b| {
        envolver_tipo("cost_table", render_cost_table(c, b))
    });
    reg.registrar("trace_table", |c, b| {
        envolver_tipo("trace_table", render_trace_table(c, b))
    });
}

mod complejidad;
mod estructura;
mod flujo;
mod flujo_blockly;
mod tablas;

use complejidad::*;
use estructura::*;
use flujo::*;
use tablas::*;

pub use complejidad::{resolver_complejidad, CurvaResuelta, ModeloComplejidad};
pub use estructura::{
    campos_struct_desde_strs, disposicion_struct, CampoStruct, DisposicionStruct,
};
pub use tablas::{resolver_cost_table, ModeloCosto};

#[cfg(test)]
mod tests;
