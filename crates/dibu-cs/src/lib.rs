//! Diagramas de estructuras de datos y algoritmos (Fase 3).

#![warn(clippy::missing_safety_doc)]

pub mod alcances;
pub mod algos;
pub mod common;
mod esquemas;
pub mod lineal;
pub mod objetos;
pub mod octetos;
pub mod oop;
pub mod pedagogia;
pub mod recursion;
pub mod sistemas;

use dibu_core::Registro;

pub fn registrar(reg: &mut Registro) {
    reg.en_dominio("cs", |reg| {
        lineal::registrar(reg);
        recursion::registrar(reg);
        algos::registrar(reg);
        objetos::registrar(reg);
        alcances::registrar(reg);
        octetos::registrar(reg);
        pedagogia::registrar(reg);
        sistemas::registrar(reg);
        oop::registrar(reg);
        reg.registrar_esquemas(esquemas::ESQUEMAS);
    });
}
