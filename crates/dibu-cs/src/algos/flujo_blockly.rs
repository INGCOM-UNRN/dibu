// ---------------------------------------------------------------------------
// Diagrama de flujo con estilo Blockly (`style: blockly`), alineado con hijitus
// ---------------------------------------------------------------------------
//
// Cada paso es un bloque de hijitus: una pila de bloques con rótulos Python, en vez de
// rombos y flechas. Sin conectores no hay cruces, así que `return`, `break` y `continue` son
// bloques comunes. Los colores salen de `hijitus/src/blocks/palette.ts`.

use super::flujo::{PasoFlujo, TipoSalto};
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
    let mut out = Vec::with_capacity(pasos.len());
    for p in pasos {
        out.push(caja_de(p, sin_valores));
        // `propagate`: la excepción que ningún except captura sale del try, con un `raise`.
        if let PasoFlujo::Intentar {
            propaga: true,
            resaltar,
            ..
        } = p
        {
            out.push(Caja::Bloque {
                texto: "raise".to_string(),
                tono: HUE_CONTROL,
                resaltar: *resaltar,
            });
        }
    }
    out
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
        PasoFlujo::Para {
            variables,
            iterable,
            texto,
            en_blanco_var,
            en_blanco_in,
            a,
            ..
        } => {
            let cabecera = if p.en_blanco() || sin_valores || (*en_blanco_var && *en_blanco_in) {
                "for _____ in _____:".to_string()
            } else if !variables.is_empty() {
                let vars = if *en_blanco_var {
                    "_____".to_string()
                } else {
                    variables.join(", ")
                };
                let iter = if *en_blanco_in {
                    "_____"
                } else {
                    iterable.as_str()
                };
                format!("for {vars} in {iter}:")
            } else {
                format!("for {texto}:")
            };
            Caja::Marco {
                cabecera,
                tono: HUE_CONTROL,
                resaltar,
                secciones: vec![(None, bloques_de(a, sin_valores))],
            }
        }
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

/// Colores de un diagrama Blockly: los tonos de hijitus, o blanco y negro.
#[derive(Clone, Copy)]
struct Tinta {
    mono: bool,
}

impl Tinta {
    /// Relleno de un bloque de tono `tono` (`None`: el gris neutro de inicio y fin).
    fn relleno(self, tono: Option<f64>) -> String {
        if self.mono {
            "#ffffff".to_string()
        } else {
            match tono {
                Some(t) => hsv_a_hex(t, HSV_S, HSV_V),
                None => GRIS_NEUTRO.to_string(),
            }
        }
    }

    /// Borde del bloque: un tono más oscuro que el relleno, o negro en blanco y negro.
    fn borde(self, tono: Option<f64>) -> String {
        if self.mono {
            "#000000".to_string()
        } else {
            oscurecer(&self.relleno(tono), 0.7)
        }
    }

    fn texto(self, relleno_oscuro: bool) -> &'static str {
        if self.mono || !relleno_oscuro {
            "#000000"
        } else {
            "#ffffff"
        }
    }

    /// Grosor del borde: más marcado en blanco y negro, donde el contraste lo da el trazo.
    fn grosor(self) -> f64 {
        if self.mono {
            1.6
        } else {
            1.4
        }
    }
}

/// Gris de `GREY.comment` de hijitus: el de los bloques que no son de una categoría.
const GRIS_NEUTRO: &str = "#707070";

/// Un color `#rrggbb` multiplicado por `f` en cada canal.
fn oscurecer(hex: &str, f: f64) -> String {
    let canal = |i: usize| {
        let v = u8::from_str_radix(&hex[i..i + 2], 16).unwrap_or(0);
        format!("{:02x}", (f64::from(v) * f).round() as u8)
    };
    format!("#{}{}{}", canal(1), canal(3), canal(5))
}

/// Un texto sobre un bloque, en el color de su relleno.
fn texto_bloque(c: &mut Lienzo, x: f64, y: f64, txt: &str, peso: u16, ancla: &str, color: &str) {
    let fam = c.resolver_fuente(MONO).to_string();
    let sz = c.font_size(10.5);
    c.add(format!(
        r##"<text x="{x:.1}" y="{y:.1}" font-family="{}" font-size="{sz}" font-weight="{peso}" fill="{color}" text-anchor="{ancla}">{}</text>"##,
        dibu_core::esc(&fam),
        dibu_core::esc(txt)
    ));
}

/// El contorno de un bloque de hijitus: rectángulo redondeado, con la muesca de arriba y la
/// lengüeta de abajo, que encajan con el bloque siguiente.
#[allow(clippy::too_many_arguments)]
fn dibujar_bloque(
    c: &mut Lienzo,
    tinta: Tinta,
    x: f64,
    y: f64,
    w: f64,
    texto: &str,
    tono: Option<f64>,
    resaltar: bool,
) {
    let h = ALTO_BLOQUE;
    let r = 4.0;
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
    let relleno = tinta.relleno(tono);
    let (trazo, grosor, clase) = trazo_de(c, tinta, tono, resaltar);
    c.add(format!(
        r##"<path d="{d}" fill="{relleno}" stroke="{trazo}" stroke-width="{grosor}"{clase}/>"##
    ));
    let color = tinta.texto(tono.is_some());
    texto_bloque(c, x + 12.0, y + 19.0, texto, 600, "start", color);
}

/// Trazo, grosor y clase de un borde, con el resaltado (borde grueso de acento).
fn trazo_de(
    c: &Lienzo,
    tinta: Tinta,
    tono: Option<f64>,
    resaltar: bool,
) -> (String, String, &'static str) {
    if resaltar {
        (
            c.pal.accent_primary.to_string(),
            "3".to_string(),
            r#" class="resaltado""#,
        )
    } else {
        (tinta.borde(tono), format!("{}", tinta.grosor()), "")
    }
}

/// El contorno de una estructura en C como una sola forma: la cabecera, las barras de las
/// secciones, los brazos de la izquierda y el pie. El interior de los cuerpos queda abierto, y
/// los pasos del cuerpo se dibujan dentro, sin juntas.
fn dibujar_marco(c: &mut Lienzo, tinta: Tinta, x: f64, y: f64, k: &Caja) {
    let Caja::Marco {
        cabecera,
        tono,
        resaltar,
        secciones,
    } = k
    else {
        return;
    };
    let w = ancho_caja(k, c);
    // Franjas de arriba abajo: (alto, borde derecho). Las franjas de cuerpo sólo tienen brazo.
    let mut franjas: Vec<(f64, f64)> = vec![(ALTO_CABECERA, x + w)];
    for (i, (rotulo, cuerpo)) in secciones.iter().enumerate() {
        if i > 0 || rotulo.is_some() {
            franjas.push((ALTO_ROTULO, x + w));
        }
        franjas.push((alto_pila(cuerpo, c).max(ALTO_CUERPO_VACIO), x + SANGRIA));
    }
    franjas.push((ALTO_PIE, x + w));

    // Un solo contorno: se baja por el borde derecho (con los escalones de los cuerpos) y se
    // vuelve por el izquierdo, que es recto.
    let mut pts = vec![(x, y), (x + w, y)];
    let mut yc = y;
    for (alto, borde) in &franjas {
        pts.push((*borde, yc));
        yc += alto;
        pts.push((*borde, yc));
    }
    pts.push((x, yc));
    let d: String = pts
        .iter()
        .enumerate()
        .map(|(i, (px, py))| format!("{} {px:.1} {py:.1}", if i == 0 { "M" } else { "L" }))
        .collect::<Vec<_>>()
        .join(" ");
    let (trazo, grosor, clase) = trazo_de(c, tinta, Some(*tono), *resaltar);
    let relleno = tinta.relleno(Some(*tono));
    c.add(format!(
        r##"<path d="{d} Z" fill="{relleno}" stroke="{trazo}" stroke-width="{grosor}" stroke-linejoin="round"{clase}/>"##
    ));

    // Los textos de la cabecera y de las barras, y los cuerpos.
    let color = tinta.texto(true);
    texto_bloque(c, x + 10.0, y + 17.0, cabecera, 700, "start", color);
    let mut yc = y + ALTO_CABECERA;
    for (i, (rotulo, cuerpo)) in secciones.iter().enumerate() {
        if i > 0 || rotulo.is_some() {
            if let Some(t) = rotulo {
                texto_bloque(c, x + 10.0, yc + 16.0, t, 700, "start", color);
            }
            yc += ALTO_ROTULO;
        }
        let cuerpo_alto = alto_pila(cuerpo, c).max(ALTO_CUERPO_VACIO);
        dibujar_pila(c, tinta, cuerpo, x + SANGRIA, yc);
        yc += cuerpo_alto;
    }
}

/// Dibuja una pila de bloques en `(x, y)` y devuelve su `y` final.
fn dibujar_pila(c: &mut Lienzo, tinta: Tinta, cajas: &[Caja], x: f64, mut y: f64) -> f64 {
    for k in cajas {
        match k {
            Caja::Bloque {
                texto,
                tono,
                resaltar,
            } => {
                let w = ancho_caja(k, c);
                dibujar_bloque(c, tinta, x, y, w, texto, Some(*tono), *resaltar);
                y += ALTO_BLOQUE;
            }
            Caja::Marco { .. } => {
                dibujar_marco(c, tinta, x, y, k);
                y += alto_caja(k, c);
            }
        }
    }
    y
}

/// Dibuja el diagrama en estilo Blockly y devuelve `(ancho, alto)`.
///
/// Inicio y fin son bloques más, con el mismo contorno, en gris neutro: así el diagrama es una
/// sola pila. `monochrome` dibuja todo en blanco y negro.
pub(super) fn render_blockly(
    c: &mut Lienzo,
    pasos: &[PasoFlujo],
    top: f64,
    sin_valores: bool,
    inicio: Option<&str>,
    fin: Option<&str>,
    monochrome: bool,
) -> Punto {
    let tinta = Tinta { mono: monochrome };
    let cajas = bloques_de(pasos, sin_valores);
    let x = 6.0;
    let mut y = top + 6.0;
    let mut ancho = 0.0_f64;
    if let Some(txt) = inicio {
        let hl = pasos.first().is_some_and(PasoFlujo::resaltado);
        let w = (c.ancho_texto(txt, 10.5) + 24.0).max(96.0);
        dibujar_bloque(c, tinta, x, y, w, txt, None, hl);
        ancho = ancho.max(w);
        y += ALTO_BLOQUE;
    }
    for k in &cajas {
        ancho = ancho.max(ancho_caja(k, c));
    }
    y = dibujar_pila(c, tinta, &cajas, x, y);
    if let Some(txt) = fin {
        let hl = pasos.last().is_some_and(PasoFlujo::resaltado);
        let w = (c.ancho_texto(txt, 10.5) + 24.0).max(96.0);
        dibujar_bloque(c, tinta, x, y, w, txt, None, hl);
        ancho = ancho.max(w);
        y += ALTO_BLOQUE;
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
