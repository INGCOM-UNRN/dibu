//! Diagramas de química general, orgánica e inorgánica (Fase 2).

#![warn(clippy::missing_safety_doc)]

pub mod chem;
pub mod common;
mod esquemas;
pub mod general;
pub mod inorganica;
pub mod organica;

pub fn registrar(reg: &mut dibu_core::Registro) {
    reg.en_dominio("chem", |reg| {
        general::registrar(reg);
        organica::registrar(reg);
        inorganica::registrar(reg);
        reg.registrar_esquemas(esquemas::ESQUEMAS);
    });
}
