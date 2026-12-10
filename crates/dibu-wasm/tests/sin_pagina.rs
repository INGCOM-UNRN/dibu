//! El modo de página completa (`page`) y el tipo `process` están en `dibu-sheet`, que no se
//! compila para la web: la API de wasm los rechaza con un error claro.

#![allow(clippy::unwrap_used)]

use dibu_core::Theme;

#[test]
fn la_web_no_tiene_el_modo_de_pagina_completa() {
    let reg = dibu_wasm::registro();
    assert!(!reg.tiene_pagina());
    assert!(!reg.contiene("process"));
    let r = dibu_wasm::render(
        "type: grafcet\npage: A3\nsteps: [{step: 0, initial: true}]\n",
        &Theme::para_tinta(true),
    );
    let texto = r.to_string();
    assert!(texto.contains("página completa"), "{texto}");
    let r = dibu_wasm::render(
        "type: process\nequipment: [{id: T, kind: tank, at: [0, 0]}]\n",
        &Theme::para_tinta(true),
    );
    assert!(r.to_string().contains("no soportado"), "{r}");
}
