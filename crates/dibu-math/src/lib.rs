//! Diagramas de matemática aplicada: señales y sistemas, probabilidad y circuitos eléctricos.

#![warn(clippy::missing_safety_doc)]

pub mod circuitos;
mod esquemas;
pub mod expr;
pub mod probabilidad;
pub mod senales;

use dibu_core::lectura::envolver;
use dibu_core::Registro;

macro_rules! registrar_tipos {
    ($reg:expr, $( $tipo:literal => $f:path ),* $(,)?) => {
        $( $reg.registrar($tipo, |c, b| envolver($tipo, $f(c, b))); )*
    };
}

pub fn registrar(reg: &mut Registro) {
    reg.en_dominio("math", |reg| {
        registrar_tipos!(reg,
            "signal" => senales::render_signal,
            "convolution" => senales::render_convolution,
            "fourier" => senales::render_fourier,
            "sampling" => senales::render_sampling,
            "distribution" => probabilidad::render_distribution,
            "venn" => probabilidad::render_venn,
            "circuit" => circuitos::render_circuit,
            "phasor" => circuitos::render_phasor,
        );
        reg.registrar_esquemas(esquemas::ESQUEMAS);
    });
}
