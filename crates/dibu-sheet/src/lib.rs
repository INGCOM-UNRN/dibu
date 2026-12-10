//! Diagramas de página completa: el modo `page` (una hoja de formato A con marco, zonas y
//! cajetín, para cualquier tipo) y `process`, el diagrama de proceso industrial pensado para
//! llenar la hoja.
//!
//! Este crate entra en la CLI y no en `dibu-wasm`: el editor web no tiene ni el modo ni el tipo.

mod esquemas;
pub mod pagina;
pub mod proceso;
mod proyectores;

use dibu_core::Registro;

pub fn registrar(reg: &mut Registro) {
    reg.en_dominio("sheet", |reg| {
        reg.registrar_pagina(pagina::medir, pagina::componer);
        reg.registrar("process", proceso::render_process);
        reg.registrar_disposicion(
            "process",
            proceso::disponer,
            Some((proceso::rutas_automaticas, "auto")),
        );
        reg.registrar_esquemas(esquemas::ESQUEMAS);
        proyectores::registrar(reg);
    });
}
