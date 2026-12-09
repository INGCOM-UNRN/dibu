//! Descriptores estáticos de esquema (`EsquemaTipo`) para los diagramas de este crate.

use dibu_core::{CampoEsquema, EsquemaTipo, TipoValor};

pub const ESQUEMAS: &[EsquemaTipo] = &[EsquemaTipo {
    tipo: "process",
    campos: &[
        CampoEsquema {
            nombre: "banner",
            tipo: TipoValor::Booleano,
            valores: &[],
            defecto: None,
        },
        CampoEsquema {
            nombre: "hops",
            tipo: TipoValor::Booleano,
            valores: &[],
            defecto: None,
        },
        CampoEsquema {
            nombre: "legend",
            tipo: TipoValor::Booleano,
            valores: &[],
            defecto: None,
        },
        CampoEsquema {
            nombre: "extent",
            tipo: TipoValor::Lista,
            valores: &[],
            defecto: None,
        },
        CampoEsquema {
            nombre: "streamTable",
            tipo: TipoValor::Objeto,
            valores: &[],
            defecto: None,
        },
        CampoEsquema {
            nombre: "grid",
            tipo: TipoValor::Numero,
            valores: &[],
            defecto: None,
        },
        CampoEsquema {
            nombre: "equipment",
            tipo: TipoValor::Lista,
            valores: &[],
            defecto: None,
        },
        CampoEsquema {
            nombre: "instruments",
            tipo: TipoValor::Lista,
            valores: &[],
            defecto: None,
        },
        CampoEsquema {
            nombre: "lines",
            tipo: TipoValor::Lista,
            valores: &[],
            defecto: None,
        },
        CampoEsquema {
            nombre: "areas",
            tipo: TipoValor::Lista,
            valores: &[],
            defecto: None,
        },
    ],
    aceptados: &[],
}];
