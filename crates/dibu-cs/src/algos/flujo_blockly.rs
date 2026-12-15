// ---------------------------------------------------------------------------
// Diagrama de flujo con estilo Blockly (`style: blockly`), alineado con hijitus
// ---------------------------------------------------------------------------
//
// Cada paso es un bloque de hijitus: una pila de bloques con rótulos Python, en vez de
// rombos y flechas. Sin conectores no hay cruces, así que `return`, `break` y `continue` son
// bloques comunes. Los colores salen de `hijitus/src/blocks/palette.ts`.

use super::flujo::{caja_flujo, PasoFlujo, TipoSalto, SEP_FLUJO};
use super::*;

/// Tonos por categoría de hijitus (`palette.ts`, `HUE`).
const HUE_CONTROL: f64 = 210.0;
const HUE_FN: f64 = 290.0;
const HUE_VARS: f64 = 330.0;
const HUE_IO: f64 = 30.0;
/// Saturación y valor de `palette.ts` (`HSV_SATURATION`, `HSV_VALUE`).
const HSV_S: f64 = 0.45;
const HSV_V: f64 = 0.5;

const ALTO_BLOQUE: f64 = 30.0;
const ALTO_CABECERA: f64 = 26.0;
const ALTO_ROTULO: f64 = 24.0;
const ALTO_PIE: f64 = 10.0;
const SANGRIA: f64 = 16.0;
const ALTO_CUERPO_VACIO: f64 = 22.0;
const TAB_PROFUNDIDAD: f64 = 4.0;

/// `hsvToHex` de `palette.ts`: el mismo cálculo que `Blockly.utils.colour.hsvToHex`.
pub(super) fn hsv_a_hex(h: f64, s: f64, v: f64) -> String {
    let f = |n: f64| {
        let k = (n + h / 60.0) % 6.0;
        v - v * s * k.min(4.0 - k).clamp(0.0, 1.0)
    };
    [f(5.0), f(3.0), f(1.0)]
        .iter()
        .map(|x| format!("{:02x}", (x * 255.0).round() as u8))
        .fold("#".to_string(), |a, b| a + &b)
}

/// Un bloque del diagrama: un paso (`Bloque`) o una estructura en C (`Marco`).
enum Caja {
    Bloque {
        texto: String,
        tono: f64,
        resaltar: bool,
    },
    Marco {
        cabecera: String,
        tono: f64,
        resaltar: bool,
        /// El cuerpo de cada sección; las secciones después de la primera llevan un rótulo
        /// (`else:`, `except X:`, `finally:`).
        secciones: Vec<(Option<String>, Vec<Caja>)>,
    },
}

/// Pasa el árbol de pasos a bloques de hijitus.
fn bloques_de(pasos: &[PasoFlujo], sin_valores: bool) -> Vec<Caja> {
    pasos.iter().map(|p| caja_de(p, sin_valores)).collect()
}

fn texto_o_blanco(p: &PasoFlujo, sin_valores: bool) -> String {
    if p.en_blanco() || sin_valores || p.texto().is_empty() {
        "_____".to_string()
    } else {
        p.texto().to_string()
    }
}

/// Asignación (`x = …`, `x += …`), no comparación: el tono de variables.
fn es_asignacion(t: &str) -> bool {
    let mut prev = ' ';
    for (i, ch) in t.char_indices() {
        if ch == '=' {
            let siguiente = t[i + 1..].chars().next().unwrap_or(' ');
            if siguiente != '=' && !matches!(prev, '=' | '!' | '<' | '>') {
                return true;
            }
        }
        prev = ch;
    }
    false
}

fn caja_de(p: &PasoFlujo, sin_valores: bool) -> Caja {
    let resaltar = p.resaltado();
    match p {
        PasoFlujo::Proceso { .. } => {
            // Como en hijitus: una asignación es `py_assign` (variables); una llamada usada como
            // sentencia es `py_expr` (E/S, como `print`), no una función.
            let t = texto_o_blanco(p, sin_valores);
            let tono = if es_asignacion(&t) { HUE_VARS } else { HUE_IO };
            Caja::Bloque {
                texto: t,
                tono,
                resaltar,
            }
        }
        PasoFlujo::Io { .. } => Caja::Bloque {
            texto: texto_o_blanco(p, sin_valores),
            tono: HUE_IO,
            resaltar,
        },
        PasoFlujo::Salto { tipo, .. } => Caja::Bloque {
            texto: p.texto().to_string(),
            tono: if *tipo == TipoSalto::Return {
                HUE_FN
            } else {
                HUE_CONTROL
            },
            resaltar,
        },
        PasoFlujo::Si { a, b, .. } => {
            let mut secciones = vec![(None, bloques_de(a, sin_valores))];
            if !b.is_empty() {
                secciones.push((Some("else:".to_string()), bloques_de(b, sin_valores)));
            }
            Caja::Marco {
                cabecera: format!("if {}:", texto_o_blanco(p, sin_valores)),
                tono: HUE_CONTROL,
                resaltar,
                secciones,
            }
        }
        PasoFlujo::Mientras { a, .. } => Caja::Marco {
            cabecera: format!("while {}:", texto_o_blanco(p, sin_valores)),
            tono: HUE_CONTROL,
            resaltar,
            secciones: vec![(None, bloques_de(a, sin_valores))],
        },
        PasoFlujo::Repetir { a, .. } => {
            // Python no tiene do-while: el cuerpo, y al final la salida con la condición.
            let mut cuerpo = bloques_de(a, sin_valores);
            cuerpo.push(Caja::Bloque {
                texto: format!("if not ({}): break", texto_o_blanco(p, sin_valores)),
                tono: HUE_CONTROL,
                resaltar,
            });
            Caja::Marco {
                cabecera: "while True:".to_string(),
                tono: HUE_CONTROL,
                resaltar,
                secciones: vec![(None, cuerpo)],
            }
        }
        PasoFlujo::Intentar {
            cuerpo,
            manejadores,
            sino,
            limpieza,
            ..
        } => {
            let mut secciones = vec![(None, bloques_de(cuerpo, sin_valores))];
            for (rotulo, pasos_m) in manejadores {
                secciones.push((Some(format!("{rotulo}:")), bloques_de(pasos_m, sin_valores)));
            }
            if !sino.is_empty() {
                secciones.push((Some("else:".to_string()), bloques_de(sino, sin_valores)));
            }
            if !limpieza.is_empty() {
                secciones.push((
                    Some("finally:".to_string()),
                    bloques_de(limpieza, sin_valores),
                ));
            }
            Caja::Marco {
                cabecera: "try:".to_string(),
                tono: HUE_CONTROL,
                resaltar,
                secciones,
            }
        }
    }
}

/// Alto de una pila: los bloques se apilan sin separación (la lengüeta entra en la muesca).
fn alto_pila(cajas: &[Caja], c: &Lienzo) -> f64 {
    cajas.iter().map(|k| alto_caja(k, c)).sum()
}

fn alto_caja(k: &Caja, c: &Lienzo) -> f64 {
    match k {
        Caja::Bloque { .. } => ALTO_BLOQUE,
        Caja::Marco { secciones, .. } => {
            let cuerpos: f64 = secciones
                .iter()
                .enumerate()
                .map(|(i, (rotulo, cajas))| {
                    let barra = if i > 0 || rotulo.is_some() {
                        ALTO_ROTULO
                    } else {
                        0.0
                    };
                    barra + alto_pila(cajas, c).max(ALTO_CUERPO_VACIO)
                })
                .sum();
            ALTO_CABECERA + cuerpos + ALTO_PIE
        }
    }
}

fn ancho_caja(k: &Caja, c: &Lienzo) -> f64 {
    match k {
        Caja::Bloque { texto, .. } => (c.ancho_texto(texto, 10.5) + 24.0).max(96.0),
        Caja::Marco {
            cabecera,
            secciones,
            ..
        } => {
            let cab = (c.ancho_texto(cabecera, 10.5) + 24.0).max(96.0);
            let interior = secciones
                .iter()
                .map(|(rotulo, cajas)| {
                    let r = rotulo
                        .as_deref()
                        .map_or(0.0, |t| c.ancho_texto(t, 10.5) + 24.0);
                    let hijos = cajas.iter().map(|h| ancho_caja(h, c)).fold(0.0, f64::max);
                    r.max(SANGRIA + hijos + 6.0)
                })
                .fold(0.0, f64::max);
            cab.max(interior)
        }
    }
}

/// Un texto blanco sobre un bloque (`c.t` usa la paleta, y aquí el color es fijo).
fn texto_blanco(c: &mut Lienzo, x: f64, y: f64, txt: &str, peso: u16, ancla: &str) {
    let fam = c.resolver_fuente(MONO).to_string();
    let sz = c.font_size(10.5);
    c.add(format!(
        r##"<text x="{x:.1}" y="{y:.1}" font-family="{}" font-size="{sz}" font-weight="{peso}" fill="#ffffff" text-anchor="{ancla}">{}</text>"##,
        dibu_core::esc(&fam),
        dibu_core::esc(txt)
    ));
}

/// Un bloque de hijitus: rectángulo redondeado con la muesca de arriba y la lengüeta de abajo.
fn dibujar_bloque(c: &mut Lienzo, x: f64, y: f64, w: f64, texto: &str, tono: f64, resaltar: bool) {
    let h = ALTO_BLOQUE;
    let r = 4.0;
    let (relleno, trazo, grosor, clase) = estilo_bloque(c, tono, resaltar);
    let t = TAB_PROFUNDIDAD;
    let (n0, n1) = (x + 14.0, x + 24.0);
    let d = format!(
        "M {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} \
         L {:.1} {:.1} A {r} {r} 0 0 1 {:.1} {:.1} L {:.1} {:.1} A {r} {r} 0 0 1 {:.1} {:.1} \
         L {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} A {r} {r} 0 0 1 {:.1} {:.1} \
         L {:.1} {:.1} A {r} {r} 0 0 1 {:.1} {:.1} Z",
        x + r, y,
        n0, y,
        n0, y + t,
        n1, y + t,
        n1, y,
        x + w - r, y,
        x + w, y + r,
        x + w, y + h - r,
        x + w - r, y + h,
        n1, y + h,
        n1, y + h + t,
        n0, y + h + t,
        n0, y + h,
        x + r, y + h,
        x, y + h - r,
        x, y + r,
        x + r, y,
    );
    c.add(format!(
        r##"<path d="{d}" fill="{relleno}" stroke="{trazo}" stroke-width="{grosor}"{clase}/>"##
    ));
    texto_blanco(c, x + 12.0, y + 19.0, texto, 600, "start");
}

/// Color de relleno y de trazo de un bloque, con el resaltado.
fn estilo_bloque(
    c: &Lienzo,
    tono: f64,
    resaltar: bool,
) -> (String, String, &'static str, &'static str) {
    let relleno = hsv_a_hex(tono, HSV_S, HSV_V);
    if resaltar {
        (
            relleno,
            c.pal.accent_primary.to_string(),
            "3",
            r#" class="resaltado""#,
        )
    } else {
        (relleno, "none".to_string(), "0", "")
    }
}

/// Un rectángulo de color (una pieza de una estructura en C).
#[allow(clippy::too_many_arguments)]
fn rect_color(c: &mut Lienzo, x: f64, y: f64, w: f64, h: f64, tono: f64, resaltar: bool, rx: f64) {
    let (relleno, trazo, grosor, clase) = estilo_bloque(c, tono, resaltar);
    c.add(format!(
        r##"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="{rx:.1}" fill="{relleno}" stroke="{trazo}" stroke-width="{grosor}"{clase}/>"##
    ));
}

/// Dibuja una pila de bloques en `(x, y)` y devuelve su `y` final.
fn dibujar_pila(c: &mut Lienzo, cajas: &[Caja], x: f64, mut y: f64) -> f64 {
    for k in cajas {
        match k {
            Caja::Bloque {
                texto,
                tono,
                resaltar,
            } => {
                let w = ancho_caja(k, c);
                dibujar_bloque(c, x, y, w, texto, *tono, *resaltar);
                y += ALTO_BLOQUE;
            }
            Caja::Marco {
                cabecera,
                tono,
                resaltar,
                secciones,
            } => {
                let w = ancho_caja(k, c);
                let alto = alto_caja(k, c);
                // La cabecera, la columna izquierda de cada sección y el pie, como piezas de color.
                rect_color(c, x, y, w, ALTO_CABECERA, *tono, *resaltar, 4.0);
                texto_blanco(c, x + 10.0, y + 17.0, cabecera, 700, "start");
                let mut yc = y + ALTO_CABECERA;
                for (i, (rotulo, cuerpo)) in secciones.iter().enumerate() {
                    if i > 0 || rotulo.is_some() {
                        rect_color(c, x, yc, w, ALTO_ROTULO, *tono, *resaltar, 4.0);
                        if let Some(t) = rotulo {
                            texto_blanco(c, x + 10.0, yc + 16.0, t, 700, "start");
                        }
                        yc += ALTO_ROTULO;
                    }
                    let cuerpo_alto = alto_pila(cuerpo, c).max(ALTO_CUERPO_VACIO);
                    rect_color(c, x, yc, SANGRIA, cuerpo_alto, *tono, *resaltar, 0.0);
                    dibujar_pila(c, cuerpo, x + SANGRIA, yc);
                    yc += cuerpo_alto;
                }
                rect_color(c, x, yc, w, ALTO_PIE, *tono, *resaltar, 4.0);
                y += alto;
            }
        }
    }
    y
}

/// El punto de partida y el de llegada, como píldoras grises, como en el estilo clásico.
fn pildora(c: &mut Lienzo, x: f64, y: f64, txt: &str, resaltar: bool) -> f64 {
    let w = (c.ancho_texto(txt, 10.5) + 30.0).max(80.0);
    caja_flujo(c, x, y, w, 30.0, "fillHeader", 1.6, 15.0, resaltar);
    c.t(
        x + w / 2.0,
        y + 19.0,
        txt,
        10.5,
        700,
        "textMain",
        "middle",
        MONO,
    );
    w
}

/// Dibuja el diagrama en estilo Blockly y devuelve `(ancho, alto)`.
pub(super) fn render_blockly(
    c: &mut Lienzo,
    pasos: &[PasoFlujo],
    top: f64,
    sin_valores: bool,
    inicio: Option<&str>,
    fin: Option<&str>,
) -> Punto {
    let cajas = bloques_de(pasos, sin_valores);
    let x = 6.0;
    let mut y = top + 6.0;
    let mut ancho = 0.0_f64;
    if let Some(txt) = inicio {
        let hl = pasos.first().is_some_and(PasoFlujo::resaltado);
        ancho = ancho.max(pildora(c, x, y, txt, hl));
        y += 30.0 + SEP_FLUJO;
    }
    for k in &cajas {
        ancho = ancho.max(ancho_caja(k, c));
    }
    y = dibujar_pila(c, &cajas, x, y);
    if let Some(txt) = fin {
        let hl = pasos.last().is_some_and(PasoFlujo::resaltado);
        y += SEP_FLUJO;
        ancho = ancho.max(pildora(c, x, y, txt, hl));
        y += 30.0;
    }
    (x + ancho + 6.0, y + 4.0)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn colores_de_hijitus() {
        // Los valores de `hsvToHex` con S 0,45 y V 0,5 para cada tono de `palette.ts`.
        assert_eq!(hsv_a_hex(HUE_CONTROL, HSV_S, HSV_V), "#466380");
        assert_eq!(hsv_a_hex(HUE_FN, HSV_S, HSV_V), "#764680");
        assert_eq!(hsv_a_hex(HUE_IO, HSV_S, HSV_V), "#806346");
    }

    #[test]
    fn asignacion_no_es_comparacion() {
        assert!(es_asignacion("i = i + 1"));
        assert!(es_asignacion("x += 2"));
        assert!(!es_asignacion("b == 0"));
        assert!(!es_asignacion("a <= b"));
        assert!(!es_asignacion("procesar(i)"));
    }
}
