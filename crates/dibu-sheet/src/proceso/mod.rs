//! `process`: diagrama de proceso industrial (PFD / P&ID) pensado para la página completa.
//!
//! Equipos con símbolos de ISO 10628 (tanques, recipientes, reactores, columnas, bombas,
//! compresores, intercambiadores, hornos, filtros, ciclones, silos, cintas, válvulas), instrumentos
//! de ISA-5.1, cañerías y señales con puertos con nombre (`P-101.discharge`), ruteo ortogonal,
//! saltos donde se cruzan dos cañerías, números de línea y de corriente, áreas, la banda de
//! equipos de un PFD, la tabla de corrientes y la leyenda.
//!
//! Las posiciones van en unidades de una grilla. Con `page`, la grilla se elige para que el
//! diagrama llene el área de dibujo; las letras y los trazos mantienen su tamaño.

use dibu_core::{
    bool_opt, encabezado, esc, fmt_num_clean, valor_str, Bloque, ErrorDiagrama, Lienzo, Punto,
    MONO, SANS,
};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap};

mod puertos;
mod ruteo;
mod simbolos;
mod spec;
mod tabla;
mod valvulas;

pub use dibu_core::disposicion::Posicion;
use puertos::*;
pub use puertos::{disponer, rutas_automaticas};
use ruteo::*;
use simbolos::*;
use spec::*;
use tabla::*;
use valvulas::*;

// --------------------------------------------------------------------------- render

/// Las unidades que ocupa el diagrama: (min x, min y, max x, max y).
fn extension(
    equipos: &[Equipo],
    instrumentos: &[Instrumento],
    vias: &[Punto],
    areas: &[(Punto, Punto, String)],
) -> (f64, f64, f64, f64) {
    let mut ext = (
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    );
    let mut sumar = |x0: f64, y0: f64, x1: f64, y1: f64| {
        ext.0 = ext.0.min(x0);
        ext.1 = ext.1.min(y0);
        ext.2 = ext.2.max(x1);
        ext.3 = ext.3.max(y1);
    };
    for e in equipos {
        let extra_arriba =
            if e.kind == "reactor" || e.kind == "furnace" || e.kind == "control_valve" {
                e.tam.1 * 0.3 + 0.3
            } else {
                0.0
            };
        sumar(
            e.u.0 - e.tam.0 / 2.0,
            e.u.1 - e.tam.1 / 2.0 - extra_arriba,
            e.u.0 + e.tam.0 / 2.0,
            e.u.1 + e.tam.1 / 2.0,
        );
    }
    for i in instrumentos {
        sumar(i.u.0 - 0.45, i.u.1 - 0.45, i.u.0 + 0.45, i.u.1 + 0.45);
    }
    for v in vias {
        sumar(v.0, v.1, v.0, v.1);
    }
    for (a, b, _) in areas {
        sumar(a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1));
    }
    ext
}

pub fn render_process(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    dibujar_proceso(c, b, None)
}

fn dibujar_proceso(
    c: &mut Lienzo,
    b: &Bloque,
    marcas: Option<&mut Vec<usize>>,
) -> Result<Punto, ErrorDiagrama> {
    for k in b.keys() {
        if !CLAVES.contains(&k.as_str()) {
            return Err(error_proceso(format!(
                "campo desconocido {k:?} (valen {})",
                CLAVES[3..].join(", ")
            )));
        }
    }
    let mut equipos = leer_equipos(b)?;
    let mut instrumentos = leer_instrumentos(b)?;
    if equipos.is_empty() && instrumentos.is_empty() {
        return Err(error_proceso("falta equipment o instruments"));
    }
    {
        let mut ids = BTreeSet::new();
        for id in equipos
            .iter()
            .map(|e| &e.id)
            .chain(instrumentos.iter().map(|i| &i.id))
        {
            if !ids.insert(id.clone()) {
                return Err(error_proceso(format!("el id {id:?} está repetido")));
            }
        }
    }
    let lineas = lineas_de(b)?;
    let grupos = grupos_de(&leer_areas(b)?);
    completar_posiciones(&mut equipos, &mut instrumentos, &lineas, &grupos);
    let mut vias: Vec<Punto> = Vec::new();
    for (i, l) in lineas.iter().enumerate() {
        if let Some(v) = l.get("via").filter(|v| !v.is_null()) {
            let Some(arr) = v.as_array() else {
                return Err(error_proceso(format!(
                    "lines[{i}].via tiene que ser una lista de [x, y]"
                )));
            };
            for p in arr {
                vias.push(par_proceso(p, &format!("lines[{i}].via"))?);
            }
        }
        for clave in ["from", "to"] {
            if let Some(v) = l.get(clave).filter(|v| v.is_array()) {
                vias.push(par_proceso(v, &format!("lines[{i}].{clave}"))?);
            }
        }
    }
    let areas = cajas_de_areas(&leer_areas(b)?, &equipos, &instrumentos)?;
    let tabla = leer_tabla(b)?;
    let con_banda = bool_opt(b, "banner", false);
    let con_saltos = bool_opt(b, "hops", true);

    // La extensión en unidades, explícita o calculada.
    let (mut x_min, mut y_min, mut x_max, mut y_max) =
        extension(&equipos, &instrumentos, &vias, &areas);
    if let Some(v) = b.get("extent").filter(|v| !v.is_null()) {
        let (w, h) = par_proceso(v, "extent")?;
        if w <= 0.0 || h <= 0.0 {
            return Err(error_proceso(
                "extent: el ancho y el alto tienen que ser positivos",
            ));
        }
        x_min = x_min.min(0.0);
        y_min = y_min.min(0.0);
        x_max = x_max.max(w);
        y_max = y_max.max(h);
    }
    x_min -= 0.4;
    y_min -= 0.4;
    x_max += 0.4;
    y_max += 0.4;
    let (ext_w, ext_h) = (x_max - x_min, y_max - y_min);

    // Lo que no escala con la grilla: título, banda, rótulos, leyenda y tabla.
    let top = encabezado(c, b, "")
        + if b.contains_key("title") || b.contains_key("subtitle") {
            10.0
        } else {
            0.0
        };
    let alto_rotulos = 48.0;
    let tipos_presentes: BTreeSet<&'static str> = lineas
        .iter()
        .filter_map(|l| {
            let t = l
                .get("kind")
                .map(texto_plano)
                .unwrap_or_else(|| "process".into());
            LINEAS.iter().find(|(k, _)| *k == t).map(|(k, _)| *k)
        })
        .collect();
    let con_leyenda = bool_opt(b, "legend", true) && tipos_presentes.len() > 1;
    // La leyenda se parte en renglones para no pasar del ancho disponible.
    let ancho_leyenda_max = c
        .area_pagina()
        .map(|(aw, _)| aw - 16.0)
        .unwrap_or(f64::INFINITY);
    let items_leyenda: Vec<(&'static str, &'static str, f64)> = LINEAS
        .iter()
        .filter(|(k, _)| tipos_presentes.contains(k))
        .map(|(k, n)| (*k, *n, 46.0 + c.ancho_texto(n, 9.0) + 18.0))
        .collect();
    let renglones_leyenda = {
        let mut n = 1;
        let mut x = 46.0;
        for (_, _, w) in &items_leyenda {
            if x + w > ancho_leyenda_max.max(400.0) && x > 46.0 {
                n += 1;
                x = 46.0;
            }
            x += w;
        }
        n
    };
    let tabla_existe = b.get("streamTable").is_some_and(|v| !v.is_null());
    // Con tabla de corrientes, la leyenda va en columna a su derecha y no suma alto.
    let leyenda_al_lado = tabla_existe;
    let alto_leyenda = if !con_leyenda || leyenda_al_lado {
        0.0
    } else {
        16.0 + 18.0 * renglones_leyenda as f64
    };
    let alto_leyenda_columna = if con_leyenda {
        22.0 + 17.0 * items_leyenda.len() as f64
    } else {
        0.0
    };
    let (ancho_tabla, alto_tabla) = match &tabla {
        Some(t) => {
            let (_, w, h) = medir_tabla(t, &c.typography);
            (
                w,
                (h + 14.0).max(if con_leyenda {
                    alto_leyenda_columna
                } else {
                    0.0
                }),
            )
        }
        None => (0.0, 0.0),
    };

    let ubicar =
        |equipos: &mut Vec<Equipo>, instrumentos: &mut Vec<Instrumento>, g: f64, y0: f64| {
            for e in equipos.iter_mut() {
                e.x = (e.u.0 - x_min) * g;
                e.y = y0 + (e.u.1 - y_min) * g;
                e.w = e.tam.0 * g;
                e.h = e.tam.1 * g;
                if e.kind == "node" {
                    e.w = 0.0;
                    e.h = 0.0;
                }
                if e.kind == "offpage" {
                    // El conector se estira para que entre su texto.
                    let t = e
                        .datos
                        .get("label")
                        .map(valor_str)
                        .unwrap_or_else(|| e.tag.clone());
                    e.w =
                        e.w.max(c.ancho_texto(&dibu_core::sin_marcas(&t), 9.0) + e.h * 0.6 + 14.0);
                }
            }
            for i in instrumentos.iter_mut() {
                i.x = (i.u.0 - x_min) * g;
                i.y = y0 + (i.u.1 - y_min) * g;
                i.r = (0.4 * g).clamp(12.0, 19.0);
            }
        };

    let grilla_fija = match b.get("grid").filter(|v| !v.is_null()) {
        Some(v) => {
            let g = num_proceso(v, "grid")?;
            if !(4.0..=400.0).contains(&g) {
                return Err(error_proceso(format!(
                    "grid tiene que estar entre 4 y 400 px: {g}"
                )));
            }
            Some(g)
        }
        None => None,
    };
    // Con `page`, la grilla que llena el área; si no, 40 px. La banda depende de la grilla (se
    // reparte según dónde quedan los equipos): se calcula dos veces.
    let mut g = grilla_fija.unwrap_or(40.0);
    let mut alto_banda = 0.0;
    for _ in 0..3 {
        if con_banda {
            ubicar(&mut equipos, &mut instrumentos, g, 0.0);
            let items = items_banda(&equipos, false, &c.typography);
            let ancho_banda = c
                .area_pagina()
                .map(|(aw, _)| aw - 16.0)
                .unwrap_or(ext_w * g);
            let (filas, n) = filas_banda(&items, ancho_banda);
            alto_banda = (0..n)
                .map(|k| {
                    items
                        .iter()
                        .zip(&filas)
                        .filter(|(_, f)| f.0 == k)
                        .map(|(it, _)| alto_item(it))
                        .fold(0.0, f64::max)
                })
                .sum::<f64>()
                + if n > 0 { 16.0 } else { 0.0 };
        }
        if grilla_fija.is_some() {
            break;
        }
        if let Some((aw, ah)) = c.area_pagina() {
            let libre_h = ah - 16.0 - top - alto_banda - alto_rotulos - alto_leyenda - alto_tabla;
            let gw = (aw - 16.0 - 40.0) / ext_w;
            let gh = libre_h / ext_h;
            g = gw.min(gh).clamp(10.0, 300.0);
        } else {
            break;
        }
    }
    let y_dibujo = top + alto_banda;
    ubicar(&mut equipos, &mut instrumentos, g, y_dibujo);
    let ancho_dibujo = ext_w * g;
    let alto_dibujo = ext_h * g;

    // Áreas (límites de batería, unidades).
    for (a, bb, rotulo) in &areas {
        let (x0, y0) = (
            (a.0.min(bb.0) - x_min) * g,
            y_dibujo + (a.1.min(bb.1) - y_min) * g,
        );
        let (x1, y1) = (
            (a.0.max(bb.0) - x_min) * g,
            y_dibujo + (a.1.max(bb.1) - y_min) * g,
        );
        c.add(format!(
            r#"<rect x="{x0:.1}" y="{y0:.1}" width="{:.1}" height="{:.1}" fill="none" stroke="{}" stroke-width="1.2" stroke-dasharray="12 4 3 4"/>"#,
            x1 - x0,
            y1 - y0,
            c.pal.stroke_sub
        ));
        if !rotulo.is_empty() {
            c.t(
                x0 + 6.0,
                y0 + 14.0,
                rotulo,
                10.0,
                700,
                "textSub",
                "start",
                SANS,
            );
        }
    }

    let (mut ancho, fondo_lineas, rotulos, rombos) = trazar_lineas_proceso(
        c,
        &equipos,
        &instrumentos,
        &lineas,
        g,
        x_min,
        y_min,
        y_dibujo,
        con_saltos,
        ancho_dibujo,
        marcas,
    )?;
    trazar_equipos_y_rotulos(c, &equipos, &instrumentos, con_banda, &rotulos, &rombos)?;
    // La banda de equipos, arriba.
    if con_banda {
        let items = items_banda(&equipos, false, &c.typography);
        let ancho_banda = c
            .area_pagina()
            .map(|(aw, _)| aw - 16.0)
            .unwrap_or(ancho_dibujo)
            .max(ancho_dibujo);
        let (filas, n) = filas_banda(&items, ancho_banda);
        let altos: Vec<f64> = (0..n)
            .map(|k| {
                items
                    .iter()
                    .zip(&filas)
                    .filter(|(_, f)| f.0 == k)
                    .map(|(it, _)| alto_item(it))
                    .fold(0.0, f64::max)
            })
            .collect();
        for (it, (fila, x)) in items.iter().zip(&filas) {
            let mut y = top + altos[..*fila].iter().sum::<f64>();
            for (t, s, p, col, f) in &it.renglones {
                y += s + 4.0;
                c.t(*x, y, t, *s, *p, col, "middle", f);
            }
            ancho = ancho.max(x + it.ancho / 2.0);
        }
        c.linea(
            0.0,
            y_dibujo - 8.0,
            ancho_dibujo,
            y_dibujo - 8.0,
            "strokeMuted",
            0.8,
            None,
            "2 3",
        );
    }

    let mut y = (y_dibujo + alto_dibujo + alto_rotulos).max(fondo_lineas + 24.0);
    if con_leyenda && leyenda_al_lado {
        let x0 = ancho_tabla + 40.0;
        c.t(x0, y + 10.0, "Líneas", 10.0, 700, "textMain", "start", SANS);
        for (k, (tipo, nombre, _)) in items_leyenda.iter().enumerate() {
            let yl = y + 28.0 + k as f64 * 17.0;
            muestra_linea(c, x0, yl, 40.0, tipo);
            c.t(
                x0 + 48.0,
                yl + 3.5,
                nombre,
                9.0,
                400,
                "textSub",
                "start",
                SANS,
            );
            ancho = ancho.max(x0 + 48.0 + c.ancho_texto(nombre, 9.0));
        }
    } else if con_leyenda {
        c.t(0.0, y + 4.0, "Líneas:", 9.0, 700, "textSub", "start", SANS);
        let (mut x, mut yl) = (46.0, y);
        let tope = ancho_leyenda_max.max(400.0);
        for (k, nombre, w) in &items_leyenda {
            if x + w > tope && x > 46.0 {
                x = 46.0;
                yl += 18.0;
            }
            muestra_linea(c, x, yl, 40.0, k);
            c.t(
                x + 46.0,
                yl + 3.5,
                nombre,
                9.0,
                400,
                "textSub",
                "start",
                SANS,
            );
            x += w;
            ancho = ancho.max(x - 18.0);
        }
        y += alto_leyenda;
    }
    if let Some(t) = &tabla {
        dibujar_tabla(c, t, 0.0, y);
        ancho = ancho.max(ancho_tabla);
        y += alto_tabla;
    }
    Ok((ancho.max(ancho_dibujo), y))
}

type ResultadoLineas = (
    f64,
    f64,
    Vec<(f64, f64, String, bool)>,
    Vec<(f64, f64, String)>,
);

#[allow(clippy::too_many_arguments)]
fn trazar_lineas_proceso(
    c: &mut Lienzo,
    equipos: &[Equipo],
    instrumentos: &[Instrumento],
    lineas: &[Bloque],
    g: f64,
    x_min: f64,
    y_min: f64,
    y_dibujo: f64,
    con_saltos: bool,
    ancho_dibujo: f64,
    mut marcas: Option<&mut Vec<usize>>,
) -> Result<ResultadoLineas, ErrorDiagrama> {
    let por_id_e: HashMap<&str, &Equipo> = equipos.iter().map(|e| (e.id.as_str(), e)).collect();
    let por_id_i: HashMap<&str, &Instrumento> =
        instrumentos.iter().map(|i| (i.id.as_str(), i)).collect();
    let tramo = (0.5 * g).clamp(10.0, 30.0);
    let obstaculos: Vec<(&str, Caja)> = equipos
        .iter()
        .filter(|e| e.kind != "node")
        .map(|e| {
            (
                e.id.as_str(),
                (
                    e.x - e.w / 2.0,
                    e.y - e.h / 2.0,
                    e.x + e.w / 2.0,
                    e.y + e.h / 2.0 + e.alto_rotulo_abajo(),
                ),
            )
        })
        .chain(
            instrumentos
                .iter()
                .map(|i| (i.id.as_str(), (i.x - i.r, i.y - i.r, i.x + i.r, i.y + i.r))),
        )
        .collect();
    let mut previos = IndiceTramos::default();
    // Todas las líneas ya dibujadas (también las señales), para no encimarse con ellas.
    let mut dibujadas = IndiceTramos::default();
    let mut rotulos: Vec<(f64, f64, String, bool)> = Vec::new();
    let mut rombos: Vec<(f64, f64, String)> = Vec::new();
    let mut ancho = ancho_dibujo;
    // Lo más bajo de las líneas: una U por debajo de los rótulos puede salir de la extensión.
    let mut fondo_lineas = f64::NEG_INFINITY;
    for (i, l) in lineas.iter().enumerate() {
        let donde = format!("lines[{i}]");
        let tipo_txt = l
            .get("kind")
            .map(texto_plano)
            .unwrap_or_else(|| "process".into());
        let Some(&(tipo, _)) = LINEAS.iter().find(|(k, _)| *k == tipo_txt) else {
            return Err(error_proceso(format!(
                "{donde}.kind: {tipo_txt:?} (valen {})",
                LINEAS.iter().map(|l| l.0).collect::<Vec<_>>().join(", ")
            )));
        };
        let extremo = |clave: &str| -> Result<Extremo, ErrorDiagrama> {
            let Some(v) = l.get(clave) else {
                return Err(error_proceso(format!("{donde}: falta {clave}")));
            };
            if v.is_array() {
                let (ux, uy) = par_proceso(v, &format!("{donde}.{clave}"))?;
                return Ok(Extremo {
                    punto: ((ux - x_min) * g, y_dibujo + (uy - y_min) * g),
                    dir: None,
                    pieza: None,
                });
            }
            let ref_txt = texto_plano(v);
            let (id, puerto) = partir_ref(&ref_txt, |id| {
                por_id_e.contains_key(id) || por_id_i.contains_key(id)
            });
            if let Some(e) = por_id_e.get(id) {
                return match puerto {
                    Some(p) => {
                        let (punto, dir) = e
                            .puerto(p)
                            .map_err(|m| error_proceso(format!("{donde}.{clave}: {m}")))?;
                        Ok(Extremo {
                            punto,
                            dir: Some(dir),
                            pieza: Some(Pieza::Equipo(e)),
                        })
                    }
                    None => Ok(Extremo {
                        punto: (e.x, e.y),
                        dir: None,
                        pieza: Some(Pieza::Equipo(e)),
                    }),
                };
            }
            if let Some(ins) = por_id_i.get(id) {
                return match puerto {
                    Some(p) => {
                        let (punto, dir) = ins
                            .puerto(p)
                            .map_err(|m| error_proceso(format!("{donde}.{clave}: {m}")))?;
                        Ok(Extremo {
                            punto,
                            dir: Some(dir),
                            pieza: Some(Pieza::Instrumento(ins)),
                        })
                    }
                    None => Ok(Extremo {
                        punto: (ins.x, ins.y),
                        dir: None,
                        pieza: Some(Pieza::Instrumento(ins)),
                    }),
                };
            }
            Err(error_proceso(format!(
                "{donde}.{clave}: no hay un equipo ni un instrumento {id:?}"
            )))
        };
        let a = extremo("from")?;
        let z = extremo("to")?;
        let mut via = Vec::new();
        if let Some(arr) = l.get("via").and_then(Value::as_array) {
            for p in arr {
                let (ux, uy) = par_proceso(p, &format!("{donde}.via"))?;
                via.push(((ux - x_min) * g, y_dibujo + (uy - y_min) * g));
            }
        }
        let ruta = l.get("route").map(texto_plano);
        if let Some(r) = ruta.as_deref() {
            if r != "hv" && r != "vh" && r != "auto" {
                return Err(error_proceso(format!(
                    "{donde}.route: {r:?} (valen hv, vh o auto)"
                )));
            }
        }
        // Las otras piezas (con su rótulo), para no atravesarlas.
        let entorno = Entorno {
            piezas: &obstaculos,
            ignorar: [
                a.pieza.as_ref().map(Pieza::id),
                z.pieza.as_ref().map(Pieza::id),
            ],
            lineas: Some(&dibujadas),
        };
        let puntos = rutear(&a, &z, &via, ruta.as_deref(), tramo, Auto::Normal, entorno);
        if let Some(m) = marcas.as_deref_mut() {
            if via.is_empty()
                && ruta.is_none()
                && rutear(&a, &z, &via, None, tramo, Auto::Ninguna, entorno) != puntos
            {
                m.push(i);
            }
        }
        if puntos.len() < 2 {
            continue;
        }
        let (d, _) = trazado_con_saltos(&puntos, &previos, con_saltos && es_canieria(tipo));
        let (grosor, guiones) = estilo_linea(tipo);
        let dash = if guiones.is_empty() {
            String::new()
        } else {
            format!(r#" stroke-dasharray="{guiones}""#)
        };
        let flecha = bool_opt(l, "arrow", es_canieria(tipo));
        let marca = if flecha {
            format!(r#" marker-end="url(#flecha-main-{})""#, c.sufijo)
        } else {
            String::new()
        };
        c.add(format!(r#"<path d="{d}" fill="none" stroke="{}" stroke-width="{grosor}" stroke-linejoin="round"{dash}{marca}/>"#, c.pal.stroke_main));
        if matches!(tipo, "pneumatic" | "data" | "software" | "capillary") {
            marcas_senial(c, &puntos, tipo);
        }
        if es_canieria(tipo) {
            for w in puntos.windows(2) {
                previos.insertar(w[0], w[1], 0.05);
            }
        }
        for w in puntos.windows(2) {
            dibujadas.insertar(w[0], w[1], 0.5);
        }
        // El tramo más largo lleva el número de línea (a un tercio) y el de corriente (a dos).
        let largo = |w: &[Punto]| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1);
        let Some(seg) = puntos
            .windows(2)
            .max_by(|p, q| largo(p).total_cmp(&largo(q)))
        else {
            continue;
        };
        let ((x1, y1), (x2, y2)) = (seg[0], seg[1]);
        let vertical = (x2 - x1).abs() < (y2 - y1).abs();
        let hay_rombo = l.get("stream").filter(|v| !v.is_null()).is_some();
        let rotulo_linea: Option<String> = l
            .get("label")
            .filter(|v| !v.is_null())
            .map(valor_str)
            .or_else(|| {
                let partes: Vec<String> = ["size", "service", "number", "spec", "insulation"]
                    .iter()
                    .filter_map(|k| l.get(*k).filter(|v| !v.is_null()).map(valor_str))
                    .filter(|s| !s.is_empty())
                    .collect();
                if partes.is_empty() {
                    None
                } else {
                    Some(partes.join("-"))
                }
            });
        if let Some(rot) = rotulo_linea {
            let f = match l.get("labelAt").filter(|v| !v.is_null()) {
                Some(v) => num_proceso(v, &format!("{donde}.labelAt"))?.clamp(0.05, 0.95),
                None => {
                    if hay_rombo {
                        0.3
                    } else {
                        0.5
                    }
                }
            };
            let (mut lx, mut ly) = (x1 + (x2 - x1) * f, y1 + (y2 - y1) * f);
            // Que el rótulo no se salga del tramo (ni pise el equipo del extremo).
            let medio = c.ancho_texto(&dibu_core::sin_marcas(&rot), 8.5) / 2.0 + 6.0;
            if vertical {
                let (lo, hi) = (y1.min(y2) + medio, y1.max(y2) - medio);
                if lo <= hi {
                    ly = ly.clamp(lo, hi);
                }
            } else {
                let (lo, hi) = (x1.min(x2) + medio, x1.max(x2) - medio);
                if lo <= hi {
                    lx = lx.clamp(lo, hi);
                }
            }
            if let Some(off) = l.get("labelOffset").filter(|v| !v.is_null()) {
                let (dx, dy) = par_proceso(off, &format!("{donde}.labelOffset"))?;
                lx += dx;
                ly += dy;
            }
            rotulos.push((lx, ly, rot, vertical));
        }
        if let Some(nota) = l.get("note").filter(|v| !v.is_null()).map(valor_str) {
            if !nota.is_empty() {
                let (mx, my) = ((x1 + x2) / 2.0, (y1 + y2) / 2.0);
                let nx = mx + 14.0;
                let ny = my - 18.0;
                c.linea(mx, my, nx, ny + 4.0, "strokeMuted", 0.9, None, "3 2");
                c.t(
                    nx + 2.0,
                    ny + 4.0,
                    &nota,
                    8.0,
                    400,
                    "textSub",
                    "start",
                    SANS,
                );
            }
        }
        if let Some(n) = l.get("stream").filter(|v| !v.is_null()).map(valor_str) {
            let f = if l.contains_key("label")
                || ["size", "service", "number", "spec", "insulation"]
                    .iter()
                    .any(|k| l.get(*k).is_some_and(|v| !v.is_null()))
            {
                0.72
            } else {
                0.5
            };
            let mut rx = x1 + (x2 - x1) * f;
            let mut ry = y1 + (y2 - y1) * f;
            // Evitar colisión con offpage (al menos 0.8 * g del borde de cualquier offpage).
            let margen_off = 0.8 * g;
            let es_off = |p: Option<Pieza>| {
                matches!(
                    p,
                    Some(Pieza::Equipo(e))
                        if matches!(e.kind, "offpage" | "offpage_in" | "offpage_out")
                )
            };
            let largo_seg = (x2 - x1).hypot(y2 - y1);
            if largo_seg > 1.0 && (es_off(a.pieza) || es_off(z.pieza)) {
                let (ux, uy) = ((x2 - x1) / largo_seg, (y2 - y1) / largo_seg);
                let mut dist = f * largo_seg;
                if es_off(a.pieza) && seg[0] == puntos[0] {
                    dist = dist.max(margen_off.min(largo_seg * 0.5));
                }
                if es_off(z.pieza) && puntos.last() == Some(&seg[1]) {
                    dist = dist.min((largo_seg - margen_off).max(largo_seg * 0.5));
                }
                rx = x1 + ux * dist;
                ry = y1 + uy * dist;
            }
            rombos.push((rx, ry, n));
        }
        for p in &puntos {
            ancho = ancho.max(p.0 + 10.0);
            fondo_lineas = fondo_lineas.max(p.1);
        }
    }

    Ok((ancho, fondo_lineas, rotulos, rombos))
}

fn trazar_equipos_y_rotulos(
    c: &mut Lienzo,
    equipos: &[Equipo],
    instrumentos: &[Instrumento],
    con_banda: bool,
    rotulos: &[(f64, f64, String, bool)],
    rombos: &[(f64, f64, String)],
) -> Result<(), ErrorDiagrama> {
    for e in equipos {
        trazar_equipo(c, e)?;
    }
    for i in instrumentos {
        trazar_instrumento(c, i);
    }

    // Rótulos de los equipos (al lado, o en la banda).
    for e in equipos {
        let en_blanco = bool_opt(&e.datos, "blank", false);
        let marcar = |t: &str| {
            if en_blanco {
                format!("{}{}{}", dibu_core::BLANCO_TEXTO, t, dibu_core::BLANCO_FIN)
            } else {
                t.to_string()
            }
        };
        if matches!(e.kind, "node" | "offpage" | "offpage_in" | "offpage_out") {
            continue;
        }
        if let Some(nota) = e.datos.get("note").filter(|v| !v.is_null()).map(valor_str) {
            if !nota.is_empty() {
                let ax = e.x + e.w / 2.0;
                let ay = e.y - e.h / 2.0;
                let nx = ax + 14.0;
                let ny = ay - 12.0;
                c.linea(ax, ay, nx, ny, "strokeMuted", 0.9, None, "3 2");
                c.t(
                    nx + 2.0,
                    ny + 3.0,
                    &nota,
                    8.0,
                    400,
                    "textSub",
                    "start",
                    SANS,
                );
            }
        }
        if es_de_linea(e.kind) {
            if e.datos.get("tag").is_none()
                && !matches!(
                    e.kind,
                    "control_valve"
                        | "motor_valve"
                        | "solenoid_valve"
                        | "three_way_valve"
                        | "safety_valve"
                )
            {
                continue;
            }
            let a = e.w.max(e.h) / 2.0;
            let tiene_act = matches!(
                e.kind,
                "control_valve" | "motor_valve" | "solenoid_valve" | "three_way_valve"
            ) || e.datos.get("actuator").is_some();
            let (tx, ty, ancla) = if tiene_act && !e.vertical {
                (e.x + a * 0.95, e.y - a * 2.0, "start")
            } else if e.vertical {
                (e.x - a - 4.0, e.y + 4.0, "end")
            } else {
                (e.x, e.y - a - 5.0, "middle")
            };
            c.t(tx, ty, &marcar(&e.tag), 9.0, 700, "textMain", ancla, MONO);
            continue;
        }
        if con_banda {
            // Con la banda, junto al equipo queda sólo el tag.
            let abajo = match e.kind {
                "pump" => e.h * 0.3,
                "air_cooler" => e.h * 0.9,
                _ => 0.0,
            };
            // Abajo a la derecha: por el centro de abajo suelen salir las cañerías.
            c.t(
                e.x + e.w / 2.0 + 3.0,
                e.y + e.h / 2.0 + abajo + 12.0,
                &marcar(&e.tag),
                9.5,
                700,
                "textMain",
                "start",
                MONO,
            );
            continue;
        }
        let lugar = e
            .datos
            .get("labelAt")
            .map(texto_plano)
            .unwrap_or_else(|| "below".into());
        let mut renglones = vec![(marcar(&e.tag), 10.5, 700u16, MONO)];
        for n in &e.nombre {
            renglones.push((marcar(n), 9.0, 400, SANS));
        }
        for s in &e.specs {
            renglones.push((marcar(s), 8.0, 400, SANS));
        }
        let alto_txt: f64 = renglones.iter().map(|r| r.1 + 3.0).sum();
        let abajo_extra = match e.kind {
            "pump" => e.h * 0.3,
            "air_cooler" => e.h * 0.9,
            _ => 0.0,
        };
        let (tx, mut ty, ancla) = match lugar.as_str() {
            "above" => (
                e.x,
                e.y - e.h / 2.0 - alto_txt - 4.0 - if e.kind == "reactor" { 34.0 } else { 0.0 },
                "middle",
            ),
            "left" => (e.x - e.w / 2.0 - 8.0, e.y - alto_txt / 2.0, "end"),
            "right" => (e.x + e.w / 2.0 + 8.0, e.y - alto_txt / 2.0, "start"),
            "below" => (e.x, e.y + e.h / 2.0 + abajo_extra + 4.0, "middle"),
            otro => {
                return Err(error_proceso(format!(
                    "{}.labelAt: {otro:?} (valen below, above, left o right)",
                    e.id
                )))
            }
        };
        for (t, s, p, f) in renglones {
            ty += s + 3.0;
            c.t(
                tx,
                ty,
                &t,
                s,
                p,
                if s < 8.5 { "textSub" } else { "textMain" },
                ancla,
                f,
            );
        }
    }
    for &(x, y, ref rot, vertical) in rotulos {
        if vertical {
            c.add(format!(
                r#"<text x="{:.1}" y="{y:.1}" transform="rotate(-90 {:.1} {y:.1})" text-anchor="middle" font-family="{}" font-size="{}" fill="{}">{}</text>"#,
                x - 5.0,
                x - 5.0,
                c.font_mono(),
                fmt_num_clean(c.font_size(8.5)),
                c.pal.text_sub,
                esc(rot)
            ));
        } else {
            c.t(x, y - 5.0, rot, 8.5, 400, "textSub", "middle", MONO);
        }
    }
    for &(x, y, ref n) in rombos {
        rombo(c, x, y, n);
    }

    Ok(())
}

#[cfg(test)]
mod tests;
