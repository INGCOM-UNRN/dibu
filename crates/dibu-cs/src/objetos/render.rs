use super::*;

// ---------------------------------------------------------------------------
// Dibujo
// ---------------------------------------------------------------------------

pub(super) struct Opciones {
    pub(super) lenguaje: Lenguaje,
    pub(super) sin_valores: bool,
    pub(super) sin_refs: bool,
    pub(super) sin_estados: bool,
    pub(super) marcar: bool,
    pub(super) zonas: Option<(String, String)>,
}

pub(super) fn ancho_valor(r: &Ranura, lang: Lenguaje, tip: &dibu_core::Tipografia) -> f64 {
    if r.indeterminado {
        return tip.ancho_texto(INDETERMINADO, 9.5) + 14.0;
    }
    match &r.valor {
        Valor::Dato(d) => tip.ancho_texto(d, 11.5) + 16.0,
        Valor::Ref(None) => tip.ancho_texto(nulo(lang), 11.0) + 16.0,
        Valor::Ref(Some(_)) => 30.0,
    }
}

/// Dibuja el contenido de una caja de valor; devuelve el punto de salida de la referencia, si hay.
pub(super) fn dibujar_valor(
    c: &mut Lienzo,
    r: &Ranura,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    op: &Opciones,
) -> Option<(Punto, String)> {
    let cx = x + w / 2.0;
    let cy = y + h / 2.0;
    if r.indeterminado {
        if r.en_blanco || op.sin_valores {
            c.vacio(x + 6.0, x + w - 6.0, y + h - 6.0);
        } else {
            // En una celda angosta no entra la palabra entera.
            let rotulo = if c.ancho_texto(INDETERMINADO, 9.5) + 8.0 > w {
                "indet."
            } else {
                INDETERMINADO
            };
            c.t(cx, cy + 3.5, rotulo, 9.5, 400, "textMuted", "middle", SANS);
        }
        return None;
    }
    match &r.valor {
        Valor::Dato(d) => {
            if d.is_empty() || r.en_blanco || op.sin_valores {
                c.vacio(x + 6.0, x + w - 6.0, y + h - 6.0);
            } else {
                c.t(cx, cy + 4.5, d, 11.5, 700, "textMain", "middle", MONO);
            }
            None
        }
        _ if r.en_blanco || op.sin_refs => {
            c.vacio(x + 6.0, x + w - 6.0, y + h - 6.0);
            None
        }
        Valor::Ref(None) => {
            c.t(
                cx,
                cy + 4.0,
                nulo(op.lenguaje),
                11.0,
                700,
                "textMuted",
                "middle",
                MONO,
            );
            None
        }
        Valor::Ref(Some(destino)) => {
            c.punto(cx, cy, "accentPrimary", 3.2);
            Some(((cx, cy), destino.clone()))
        }
    }
}

/// Una referencia a dibujar: desde dónde, a qué objeto y si sale del stack o de otro objeto.
pub(super) struct Flecha {
    pub(super) desde: Punto,
    pub(super) destino: String,
    pub(super) del_stack: bool,
    /// En una celda de un arreglo, la flecha baja antes de salir hacia la derecha.
    pub(super) bajo: Option<f64>,
}

/// Dónde está un destino posible de una flecha.
#[derive(Clone, Debug)]
pub(super) struct Destino {
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) w: f64,
    pub(super) h: f64,
    pub(super) parte: Parte,
    pub(super) en_stack: bool,
    /// El objeto (o la variable) al que pertenece, y el borde inferior de su caja.
    pub(super) base: String,
    pub(super) fondo: f64,
}

pub(super) fn medir_marco(m: &Marco, lang: Lenguaje, tip: &dibu_core::Tipografia) -> (f64, f64) {
    let nombre = titulo_marco(&m.funcion);
    let rotulos = m
        .ranuras
        .iter()
        .map(|r| {
            tip.ancho_texto(&r.rotulo(lang), 10.5)
                + r.direccion
                    .as_ref()
                    .map(|d| tip.ancho_texto(d, 9.0) + 12.0)
                    .unwrap_or(0.0)
        })
        .fold(0.0, f64::max);
    let valores = m
        .ranuras
        .iter()
        .map(|r| ancho_valor(r, lang, tip))
        .fold(36.0, f64::max);
    let w = (rotulos + valores + 34.0)
        .max(tip.ancho_texto(&nombre, 11.0) + 20.0)
        .max(110.0);
    (w, valores)
}

pub(super) fn titulo_marco(funcion: &str) -> String {
    // `main` pasa a `main()`; `<módulo>` y `f(x)` quedan como están.
    if funcion.contains('(') || funcion.starts_with('<') {
        funcion.to_string()
    } else {
        format!("{funcion}()")
    }
}

pub(super) fn medir_objeto(o: &Objeto, lang: Lenguaje, tip: &dibu_core::Tipografia) -> (f64, f64) {
    let direccion = o
        .direccion
        .as_ref()
        .map(|d| tip.ancho_texto(d, 9.5) + 12.0)
        .unwrap_or(0.0);
    let extra_cabecera =
        if o.inmutable { 26.0 } else { 0.0 } + if o.es_codigo_fn { 22.0 } else { 0.0 };
    let cabecera = tip.ancho_texto(&o.rotulo(lang), 10.5) + 20.0 + direccion + extra_cabecera;
    match &o.contenido {
        Contenido::Elementos(e) => {
            let w = (e.len().max(1) as f64 * ANCHO_CELDA + 16.0)
                .max(cabecera)
                .max(70.0);
            (w, ALTO_CABECERA + 18.0 + ALTO_CELDA + 8.0)
        }
        Contenido::Campos(campos) => {
            let rotulos = campos
                .iter()
                .map(|r| tip.ancho_texto(&r.rotulo(lang), 10.5))
                .fold(0.0, f64::max);
            let valores = campos
                .iter()
                .map(|r| ancho_valor(r, lang, tip))
                .fold(36.0, f64::max);
            let w = (rotulos + valores + 34.0).max(cabecera).max(90.0);
            (
                w,
                ALTO_CABECERA + campos.len().max(1) as f64 * ALTO_FILA + 4.0,
            )
        }
        Contenido::Texto(t) => {
            let w = (tip.ancho_texto(t, 11.5) + 28.0).max(cabecera).max(70.0);
            (w, ALTO_CABECERA + ALTO_FILA + 4.0)
        }
    }
}

/// Los objetos en el orden de dibujo: los de un mismo grupo, juntos, donde aparece el primero.
pub(super) fn orden_objetos(objetos: &[&Objeto]) -> Vec<usize> {
    let mut orden = Vec::with_capacity(objetos.len());
    let mut grupos_vistos = HashSet::new();
    for (i, o) in objetos.iter().enumerate() {
        match &o.grupo {
            None => orden.push(i),
            Some(g) => {
                if grupos_vistos.insert(g.clone()) {
                    orden.extend(
                        objetos
                            .iter()
                            .enumerate()
                            .filter(|(_, p)| p.grupo.as_ref() == Some(g))
                            .map(|(j, _)| j),
                    );
                }
            }
        }
    }
    orden
}

/// La ubicación de los objetos, común a todos los instantes: un mismo ID queda en el mismo
/// lugar, así sólo cambian las flechas que cambiaron.
pub(super) struct Disposicion {
    /// Desplazamiento vertical de cada ID desde el comienzo del heap.
    pub(super) y: HashMap<String, f64>,
    pub(super) grupos: Vec<(String, f64, f64, HashSet<String>)>,
    pub(super) ancho_stack: f64,
    pub(super) ancho_objetos: f64,
}

/// Lo que ocupan en un marco sus objetos automáticos.
pub(super) fn alto_automaticos<'a>(
    objetos: impl Iterator<Item = &'a Objeto>,
    lang: Lenguaje,
    tip: &dibu_core::Tipografia,
) -> f64 {
    objetos
        .map(|o| medir_objeto(o, lang, tip).1 + BAJO_AUTOMATICO + 6.0)
        .sum()
}

pub(super) fn automaticos_de<'a>(
    v: &'a Vista,
    marco: Option<usize>,
    nombre: &'a str,
) -> impl Iterator<Item = &'a Objeto> + 'a {
    v.objetos.iter().filter(move |o| match &o.almacen {
        Almacen::Automatico(Some(i), _) => marco == Some(*i),
        Almacen::Automatico(None, f) => marco.is_none() && f == nombre,
        _ => false,
    })
}

pub(super) fn disponer(
    vistas: &[Vista],
    lang: Lenguaje,
    tip: &dibu_core::Tipografia,
) -> Disposicion {
    let mut unicos: Vec<&Objeto> = Vec::new();
    let mut medida: HashMap<&str, (f64, f64)> = HashMap::new();
    let mut ancho_stack = 0.0_f64;
    for v in vistas {
        for m in &v.marcos {
            ancho_stack = ancho_stack.max(medir_marco(m, lang, tip).0);
        }
        for f in &v.terminados {
            ancho_stack = ancho_stack.max(tip.ancho_texto(&rotulo_terminado(f), 11.0) + 20.0);
        }
    }
    for o in vistas.iter().flat_map(|v| &v.objetos) {
        let (w, h) = medir_objeto(o, lang, tip);
        if o.en_stack() {
            let estado = if o.terminado {
                tip.ancho_texto(VIDA_TERMINADA, 9.5) + 12.0
            } else {
                0.0
            };
            ancho_stack = ancho_stack.max(w + estado + 16.0);
            continue;
        }
        let m = medida.entry(o.id.as_str()).or_insert((0.0, 0.0));
        *m = (m.0.max(w), m.1.max(h));
        if !unicos.iter().any(|u| u.id == o.id) {
            unicos.push(o);
        }
    }
    let mut y_de = HashMap::new();
    let mut grupos = Vec::new();
    let mut y = 0.0_f64;
    let mut actual: Option<(String, f64, HashSet<String>)> = None;
    for i in orden_objetos(&unicos) {
        let o = unicos[i];
        if actual.as_ref().map(|g| &g.0) != o.grupo.as_ref() {
            if let Some((g, y0, ids)) = actual.take() {
                grupos.push((g, y0, y - SEP_OBJETOS + 8.0, ids));
                y += 6.0;
            }
            if let Some(g) = &o.grupo {
                actual = Some((g.clone(), y, HashSet::new()));
                y += 20.0;
            }
        }
        if let Some((_, _, ids)) = actual.as_mut() {
            ids.insert(o.id.clone());
        }
        y_de.insert(o.id.clone(), y);
        y += medida[o.id.as_str()].1 + SEP_OBJETOS;
    }
    if let Some((g, y0, ids)) = actual.take() {
        grupos.push((g, y0, y - SEP_OBJETOS + 8.0, ids));
    }
    Disposicion {
        y: y_de,
        grupos,
        ancho_stack,
        ancho_objetos: medida.values().map(|m| m.0).fold(0.0, f64::max),
    }
}

pub(super) fn rotulo_terminado(funcion: &str) -> String {
    format!("{} (terminó)", titulo_marco(funcion))
}

/// Qué se dibuja junto a la cabecera de un objeto: su estado, si tiene uno.
pub(super) fn estado_objeto(
    o: &Objeto,
    vivos: &HashSet<String>,
    v: &Vista,
    op: &Opciones,
) -> Option<&'static str> {
    let c = op.lenguaje == Lenguaje::C;
    if o.terminado {
        return Some(VIDA_TERMINADA);
    }
    if op.marcar && !v.marcos.is_empty() && o.almacen == Almacen::Heap && !vivos.contains(&o.id) {
        return Some(if c { FUGA } else { "inalcanzable" });
    }
    None
}

/// Dibuja un objeto en su caja, registra sus destinos y devuelve las referencias que salen de él.
#[allow(clippy::too_many_arguments)]
pub(super) fn dibujar_objeto(
    c: &mut Lienzo,
    o: &Objeto,
    (x, y, w, h): (f64, f64, f64, f64),
    estado: Option<&str>,
    op: &Opciones,
    destinos: &mut HashMap<String, Destino>,
    flechas: &mut Vec<Flecha>,
    carriles_bajo: &mut HashMap<String, usize>,
) {
    let en_stack = o.en_stack();
    let terminado = o.terminado;
    let fondo = y + h;
    let destino = |parte: Parte, (dx, dy, dw, dh): (f64, f64, f64, f64)| Destino {
        x: dx,
        y: dy,
        w: dw,
        h: dh,
        parte,
        en_stack,
        base: o.id.clone(),
        fondo,
    };
    destinos.insert(o.id.clone(), destino(Parte::Entero, (x, y, w, h)));
    let estilo_terminado = terminado && !op.sin_estados;
    if estilo_terminado {
        c.add(format!(
            r#"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="3" fill="none" stroke="{}" stroke-width="1.6" stroke-dasharray="6 3"/>"#,
            c.pal.stroke_muted
        ));
        c.add(format!(
            r#"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{ALTO_CABECERA:.1}" rx="3" fill="none" stroke="{}" stroke-width="1.2" stroke-dasharray="6 3"/>"#,
            c.pal.stroke_muted
        ));
    } else {
        c.r(x, y, w, h, "fillCell", 1.6, 3.0);
        c.r(
            x,
            y,
            w,
            ALTO_CABECERA,
            if o.es_codigo_fn {
                "fillBadge"
            } else {
                "fillHeader"
            },
            1.6,
            3.0,
        );
        if o.es_codigo_fn {
            c.t(
                x + w - 8.0,
                y + 15.0,
                "fn",
                9.0,
                700,
                "accentPrimary",
                "end",
                MONO,
            );
        }
        if o.inmutable {
            // Borde doble sutil e ícono vectorial de candado para indicar inmutabilidad.
            c.add(format!(
                r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="2" fill="none" stroke="{}" stroke-width="0.9" stroke-opacity="0.7"/>"#,
                x + 2.5,
                y + 2.5,
                (w - 5.0).max(4.0),
                (h - 5.0).max(4.0),
                c.pal.stroke_sub
            ));
            let lx = x + w - 15.0;
            let ly = y + 6.0;
            c.add(format!(
                r#"<path d="M {:.1} {:.1} V {:.1} A 2.5 2.5 0 0 1 {:.1} {:.1} V {:.1}" fill="none" stroke="{}" stroke-width="1.2"/>"#,
                lx + 1.5,
                ly + 4.0,
                ly + 2.2,
                lx + 6.5,
                ly + 2.2,
                ly + 4.0,
                c.pal.text_sub
            ));
            c.add(format!(
                r#"<rect x="{lx:.1}" y="{:.1}" width="8.0" height="6.0" rx="1.2" fill="{}" fill-opacity="0.2" stroke="{}" stroke-width="1.1"/>"#,
                ly + 4.0,
                c.pal.text_sub,
                c.pal.text_sub
            ));
        }
    }
    let color_rotulo = if estilo_terminado {
        "textMuted"
    } else {
        "textMain"
    };
    c.t(
        x + 8.0,
        y + 15.5,
        &o.rotulo(op.lenguaje),
        10.5,
        700,
        color_rotulo,
        "start",
        MONO,
    );
    if let Some(d) = &o.direccion {
        let dx = if o.inmutable {
            x + w - 22.0
        } else {
            x + w - 8.0
        };
        c.t(dx, y + 15.0, d, 9.5, 400, "textSub", "end", MONO);
    }
    if op.sin_estados && op.lenguaje == Lenguaje::C {
        // Para completar: un renglón de estado en cada objeto fuera del stack.
        if !en_stack {
            c.t(
                x + w + 8.0,
                y + 15.0,
                "estado:",
                9.5,
                700,
                "textMuted",
                "start",
                SANS,
            );
            let x0 = x + w + 12.0 + c.ancho_texto("estado:", 9.5);
            c.vacio(x0, x0 + 52.0, y + 17.0);
        }
    } else if let Some(e) = estado {
        if e != VIDA_TERMINADA {
            c.add(format!(
                r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="5" fill="none" stroke="{}" stroke-width="1.4" stroke-dasharray="5 3"/>"#,
                x - 4.0,
                y - 4.0,
                w + 8.0,
                h + 8.0,
                c.pal.stroke_muted
            ));
        }
        if en_stack {
            // Dentro del marco no hay lugar a la derecha: el estado va en la cabecera.
            let xr = x + w
                - 8.0
                - o.direccion
                    .as_ref()
                    .map(|d| c.ancho_texto(d, 9.5) + 8.0)
                    .unwrap_or(0.0);
            c.t(xr, y + 15.0, e, 9.5, 700, "textMuted", "end", SANS);
        } else {
            c.t(
                x + w + 8.0,
                y + 15.0,
                e,
                9.5,
                700,
                "textMuted",
                "start",
                SANS,
            );
        }
    }
    // Una caja sin datos legibles: la memoria terminada no tiene un valor que leer.
    let vacia = |c: &mut Lienzo, bx: f64, by: f64, bw: f64, bh: f64, radio: f64| {
        if estilo_terminado {
            c.add(format!(
                r#"<rect x="{bx:.1}" y="{by:.1}" width="{bw:.1}" height="{bh:.1}" fill="none" stroke="{}" stroke-width="1.1" stroke-dasharray="3 3"/>"#,
                c.pal.stroke_muted
            ));
        } else {
            c.r(bx, by, bw, bh, "fillPointerBox", 1.4, radio);
        }
    };
    match &o.contenido {
        Contenido::Elementos(e) => {
            // Los índices van arriba: abajo salen las referencias de las celdas.
            let cy = y + ALTO_CABECERA + 18.0;
            if e.is_empty() {
                c.t(
                    x + 10.0,
                    cy + 19.0,
                    "length 0",
                    10.0,
                    400,
                    "textSub",
                    "start",
                    MONO,
                );
            }
            for (k, r) in e.iter().enumerate() {
                let cx = x + 8.0 + k as f64 * ANCHO_CELDA;
                destinos.insert(
                    format!("{}[{k}]", o.id),
                    destino(Parte::Celda(k), (cx, cy, ANCHO_CELDA, ALTO_CELDA)),
                );
                vacia(c, cx, cy, ANCHO_CELDA, ALTO_CELDA, 0.0);
                c.t(
                    cx + ANCHO_CELDA / 2.0,
                    cy - 5.0,
                    &format!("[{k}]"),
                    9.0,
                    400,
                    "textSub",
                    "middle",
                    MONO,
                );
                if terminado {
                    continue;
                }
                if let Some((desde, destino)) =
                    dibujar_valor(c, r, cx, cy, ANCHO_CELDA, ALTO_CELDA, op)
                {
                    let n = carriles_bajo.entry(o.id.clone()).or_insert(0);
                    *n += 1;
                    let bajo = fondo + 2.0 + *n as f64 * 4.0;
                    flechas.push(Flecha {
                        desde,
                        destino,
                        del_stack: en_stack,
                        bajo: Some(bajo),
                    });
                }
            }
            let fin = x + 8.0 + e.len() as f64 * ANCHO_CELDA;
            destinos.insert(
                format!("{}[{}]", o.id, e.len()),
                destino(Parte::Celda(e.len()), (fin, cy, 0.0, ALTO_CELDA)),
            );
        }
        Contenido::Campos(campos) => {
            let ancho_valores = campos
                .iter()
                .map(|r| ancho_valor(r, op.lenguaje, &c.typography))
                .fold(36.0, f64::max);
            for (k, r) in campos.iter().enumerate() {
                let fy = y + ALTO_CABECERA + k as f64 * ALTO_FILA + (ALTO_FILA - ALTO_CAJA) / 2.0;
                destinos.insert(
                    format!("{}.{}", o.id, r.nombre),
                    destino(Parte::Campo(r.nombre.clone()), (x, fy, w, ALTO_CAJA)),
                );
                c.t(
                    x + 8.0,
                    fy + ALTO_CAJA / 2.0 + 4.0,
                    &r.rotulo(op.lenguaje),
                    10.5,
                    400,
                    color_rotulo,
                    "start",
                    MONO,
                );
                let vx = x + w - ancho_valores - 8.0;
                vacia(c, vx, fy, ancho_valores, ALTO_CAJA, 2.0);
                if terminado {
                    continue;
                }
                if let Some((desde, destino)) =
                    dibujar_valor(c, r, vx, fy, ancho_valores, ALTO_CAJA, op)
                {
                    flechas.push(Flecha {
                        desde,
                        destino,
                        del_stack: en_stack,
                        bajo: None,
                    });
                }
            }
        }
        Contenido::Texto(t) => {
            let fy = y + ALTO_CABECERA + (ALTO_FILA - ALTO_CAJA) / 2.0 + 2.0;
            if terminado {
            } else if t.is_empty() || op.sin_valores {
                c.vacio(x + 12.0, x + w - 12.0, fy + ALTO_CAJA - 4.0);
            } else {
                c.t(
                    x + w / 2.0,
                    fy + ALTO_CAJA / 2.0 + 4.0,
                    t,
                    11.5,
                    700,
                    "textMain",
                    "middle",
                    MONO,
                );
            }
        }
    }
}

/// Lleva una flecha hasta una celda (o el límite de un arreglo) por debajo de su objeto, desde
/// la columna `gx`.
pub(super) fn entrar_por_abajo(
    puntos: &mut Vec<Punto>,
    gx: f64,
    d: &Destino,
    carriles_bajo: &mut HashMap<String, usize>,
) {
    let n = carriles_bajo.entry(d.base.clone()).or_insert(0);
    *n += 1;
    let yb = d.fondo + 2.0 + *n as f64 * 4.0;
    let cx = d.x + d.w / 2.0;
    if let Some(&ultimo) = puntos.last() {
        if ultimo.0 != gx {
            puntos.push((gx, ultimo.1));
        }
    }
    puntos.push((gx, yb));
    puntos.push((cx, yb));
    puntos.push((cx, d.y + d.h + 2.0));
}

/// Una flecha por los puntos dados; las colgantes, con guiones y el rótulo en su tramo más largo.
pub(super) fn trazar(c: &mut Lienzo, puntos: &[Punto], colgante: bool) {
    if puntos.len() < 2 {
        return;
    }
    if !colgante {
        if puntos.len() == 2 {
            c.linea(
                puntos[0].0,
                puntos[0].1,
                puntos[1].0,
                puntos[1].1,
                "accentPrimary",
                1.6,
                Some("main"),
                "",
            );
        } else {
            c.ruta(puntos);
        }
        return;
    }
    let camino: String = puntos
        .iter()
        .map(|(x, y)| format!("{x:.1} {y:.1}"))
        .collect::<Vec<_>>()
        .join(" L ");
    c.add(format!(
        r#"<path d="M {camino}" fill="none" stroke="{}" stroke-width="1.5" stroke-dasharray="5 3" marker-end="url(#flecha-sub-{})" data-colgante="1"/>"#,
        c.pal.stroke_sub, c.sufijo
    ));
    let Some((a, b)) = puntos.windows(2).map(|p| (p[0], p[1])).max_by(|p, q| {
        let l = |(a, b): &(Punto, Punto)| (a.0 - b.0).hypot(a.1 - b.1);
        l(p).total_cmp(&l(q))
    }) else {
        return;
    };
    if a.0 == b.0 {
        c.t(
            a.0 + 4.0,
            (a.1 + b.1) / 2.0 + 3.0,
            COLGANTE,
            9.0,
            700,
            "textMuted",
            "start",
            SANS,
        );
    } else {
        c.t(
            (a.0 + b.0) / 2.0,
            (a.1 + b.1) / 2.0 - 4.0,
            COLGANTE,
            9.0,
            700,
            "textMuted",
            "middle",
            SANS,
        );
    }
}

pub(super) fn dibujar_vista(
    c: &mut Lienzo,
    v: &Vista,
    top: f64,
    op: &Opciones,
    d: &Disposicion,
) -> Punto {
    let es_c = op.lenguaje == Lenguaje::C;
    let alto_zona = if op.zonas.is_some() { ALTO_ZONA } else { 0.0 };
    let y_inicio = top + alto_zona + 8.0;
    let mut flechas: Vec<Flecha> = Vec::new();
    let mut destinos: HashMap<String, Destino> = HashMap::new();
    let mut carriles_bajo: HashMap<String, usize> = HashMap::new();
    let vivos = alcanzables(v);

    // Stack: del tope (arriba) a main (abajo), como en call_stack. Arriba de todo, los marcos que
    // ya terminaron y conservan objetos (en C, un local cuya dirección sobrevivió).
    let ancho_stack = d.ancho_stack;
    let mut y = y_inicio;
    for f in &v.terminados {
        let alto = ALTO_CABECERA
            + 6.0
            + alto_automaticos(automaticos_de(v, None, f), op.lenguaje, &c.typography);
        c.add(format!(
            r#"<rect x="0" y="{y:.1}" width="{ancho_stack:.1}" height="{alto:.1}" rx="4" fill="none" stroke="{}" stroke-width="1.4" stroke-dasharray="6 3"/>"#,
            c.pal.stroke_muted
        ));
        c.t(
            8.0,
            y + 15.5,
            &rotulo_terminado(f),
            11.0,
            700,
            "textMuted",
            "start",
            MONO,
        );
        let mut oy = y + ALTO_CABECERA + 6.0;
        for o in automaticos_de(v, None, f) {
            let (_, h) = medir_objeto(o, op.lenguaje, &c.typography);
            let estado = estado_objeto(o, &vivos, v, op);
            dibujar_objeto(
                c,
                o,
                (8.0, oy, ancho_stack - 16.0, h),
                estado,
                op,
                &mut destinos,
                &mut flechas,
                &mut carriles_bajo,
            );
            oy += h + BAJO_AUTOMATICO + 6.0;
        }
        y += alto + SEP_MARCOS;
    }
    for (i, m) in v.marcos.iter().enumerate().rev() {
        let ancho_valores = medir_marco(m, op.lenguaje, &c.typography).1;
        let alto_filas =
            ALTO_CABECERA + m.ranuras.len().max(if es_c { 0 } else { 1 }) as f64 * ALTO_FILA + 4.0;
        let alto = (alto_filas
            + alto_automaticos(
                automaticos_de(v, Some(i), &m.funcion),
                op.lenguaje,
                &c.typography,
            ))
        .max(ALTO_CABECERA + ALTO_FILA + 4.0);
        let tope = i + 1 == v.marcos.len();
        c.r(
            0.0,
            y,
            ancho_stack,
            alto,
            "fillCell",
            if tope { 2.2 } else { 1.5 },
            4.0,
        );
        c.r(
            0.0,
            y,
            ancho_stack,
            ALTO_CABECERA,
            "fillHeader",
            if tope { 2.2 } else { 1.5 },
            4.0,
        );
        c.t(
            8.0,
            y + 15.5,
            &titulo_marco(&m.funcion),
            11.0,
            700,
            "textMain",
            "start",
            MONO,
        );
        for (k, r) in m.ranuras.iter().enumerate() {
            let fy = y + ALTO_CABECERA + k as f64 * ALTO_FILA + (ALTO_FILA - ALTO_CAJA) / 2.0;
            c.t(
                8.0,
                fy + ALTO_CAJA / 2.0 + 4.0,
                &r.rotulo(op.lenguaje),
                10.5,
                400,
                "textMain",
                "start",
                MONO,
            );
            let vx = ancho_stack - ancho_valores - 8.0;
            if let Some(d) = &r.direccion {
                c.t(
                    vx - 6.0,
                    fy + ALTO_CAJA / 2.0 + 3.5,
                    d,
                    9.0,
                    400,
                    "textMuted",
                    "end",
                    MONO,
                );
            }
            c.r(vx, fy, ancho_valores, ALTO_CAJA, "fillPointerBox", 1.4, 2.0);
            if r.const_puntero {
                // Candado vectorial en la caja del puntero (`T * const p`)
                let lx = vx + ancho_valores - 11.0;
                let ly = fy + 2.5;
                c.add(format!(
                    r#"<path d="M {:.1} {:.1} V {:.1} A 2 2 0 0 1 {:.1} {:.1} V {:.1}" fill="none" stroke="{}" stroke-width="1.1"/>"#,
                    lx + 1.0,
                    ly + 3.2,
                    ly + 1.8,
                    lx + 5.0,
                    ly + 1.8,
                    ly + 3.2,
                    c.pal.accent_primary
                ));
                c.add(format!(
                    r#"<rect x="{lx:.1}" y="{:.1}" width="6.0" height="4.8" rx="1" fill="{}" fill-opacity="0.25" stroke="{}" stroke-width="1.0"/>"#,
                    ly + 3.2,
                    c.pal.accent_primary,
                    c.pal.accent_primary
                ));
            }
            if r.const_destino {
                c.t(
                    vx + ancho_valores + 5.0,
                    fy + 10.0,
                    "const*",
                    8.0,
                    700,
                    "accentPrimary",
                    "start",
                    MONO,
                );
            }
            if let Some(id) = &r.id {
                destinos.insert(
                    id.clone(),
                    Destino {
                        x: vx,
                        y: fy,
                        w: ancho_valores,
                        h: ALTO_CAJA,
                        parte: Parte::Entero,
                        en_stack: true,
                        base: id.clone(),
                        fondo: fy + ALTO_CAJA,
                    },
                );
            }
            if let Some((desde, destino)) =
                dibujar_valor(c, r, vx, fy, ancho_valores, ALTO_CAJA, op)
            {
                flechas.push(Flecha {
                    desde,
                    destino,
                    del_stack: true,
                    bajo: None,
                });
            }
        }
        let mut oy = y + alto_filas + 2.0;
        for o in automaticos_de(v, Some(i), &m.funcion) {
            let (_, h) = medir_objeto(o, op.lenguaje, &c.typography);
            let estado = estado_objeto(o, &vivos, v, op);
            dibujar_objeto(
                c,
                o,
                (8.0, oy, ancho_stack - 16.0, h),
                estado,
                op,
                &mut destinos,
                &mut flechas,
                &mut carriles_bajo,
            );
            oy += h + BAJO_AUTOMATICO + 6.0;
        }
        y += alto + SEP_MARCOS;
    }
    let fin_stack = if v.marcos.is_empty() && v.terminados.is_empty() {
        y_inicio
    } else {
        y - SEP_MARCOS
    };

    // Heap: los objetos en una columna; los de un grupo, dentro de un recuadro.
    let hueco = if op.zonas.is_some() { 110.0 } else { 90.0 };
    let x_heap = if d.ancho_stack == 0.0 {
        14.0
    } else {
        ancho_stack + hueco
    };
    let ancho_objetos = d.ancho_objetos;
    let mut fin_heap = y_inicio;
    let hay_grupos = !d.grupos.is_empty();
    let borde_heap = x_heap + ancho_objetos + if hay_grupos { 20.0 } else { 0.0 };
    for (g, y0, y1, ids) in &d.grupos {
        if v.objetos.iter().any(|o| ids.contains(&o.id)) {
            zona(c, x_heap - 2.0, borde_heap, y_inicio + y0, y_inicio + y1, g);
            fin_heap = fin_heap.max(y_inicio + y1);
        }
    }

    let mut ancho_marcas = 0.0_f64;
    for o in v.objetos.iter().filter(|o| !o.en_stack()) {
        let x = x_heap + if o.grupo.is_some() { 10.0 } else { 0.0 };
        let (w, h) = medir_objeto(o, op.lenguaje, &c.typography);
        let y = y_inicio + d.y[&o.id];
        fin_heap = fin_heap.max(y + h);
        let estado = estado_objeto(o, &vivos, v, op);
        if estado.is_some() || (op.sin_estados && es_c) {
            let rotulo = if es_c { VIDA_TERMINADA } else { "inalcanzable" };
            ancho_marcas =
                ancho_marcas.max(x_heap + ancho_objetos + 8.0 + c.ancho_texto(rotulo, 9.5) + 6.0);
        }
        dibujar_objeto(
            c,
            o,
            (x, y, w, h),
            estado,
            op,
            &mut destinos,
            &mut flechas,
            &mut carriles_bajo,
        );
    }

    // Flechas: del stack, al borde izquierdo del objeto; entre objetos, por un canal a la derecha
    // del heap, al borde derecho. A una celda (o al límite de un arreglo) entran desde abajo; a una
    // variable del stack, por un canal en el hueco entre el stack y el heap.
    let mut entradas_izq: HashMap<String, usize> = HashMap::new();
    let mut entradas_der: HashMap<String, usize> = HashMap::new();
    let mut canal = 0usize;
    let mut canal_hueco = 0usize;
    let mut canal_heap = 0usize;
    let borde_canal = borde_heap + 14.0;
    let mut max_x = 0.0_f64;
    let mut max_y = 0.0_f64;
    let terminados: HashSet<&str> = v
        .objetos
        .iter()
        .filter(|o| o.terminado)
        .map(|o| o.id.as_str())
        .collect();
    for f in &flechas {
        let d = &destinos[&f.destino];
        let colgante = terminados.contains(d.base.as_str()) && !op.sin_estados;
        let mut puntos = vec![f.desde];
        if let (Some(bajo), true) = (f.bajo, f.del_stack) {
            // De una celda de un objeto automático: baja y sale hacia la derecha del marco.
            puntos.push((f.desde.0, bajo));
            puntos.push((ancho_stack + 6.0, bajo));
        }
        let a_celda = matches!(d.parte, Parte::Celda(_));
        let fila_destino = |k: &mut usize| -> f64 {
            let ty = match d.parte {
                Parte::Campo(_) => d.y + d.h / 2.0,
                _ => (d.y + 11.0 + *k as f64 * 7.0).min(d.y + d.h - 6.0),
            };
            *k += 1;
            ty
        };
        if d.en_stack {
            let gx = ancho_stack + 16.0 + canal_hueco as f64 * 7.0;
            canal_hueco += 1;
            if !f.del_stack {
                puntos = vec![f.desde, (d.x + d.w + 3.0, d.y + d.h / 2.0)];
            } else if a_celda {
                entrar_por_abajo(&mut puntos, gx, d, &mut carriles_bajo);
            } else {
                let k = entradas_der.entry(f.destino.clone()).or_insert(0);
                // Si de esa misma caja sale una flecha (un `int *` al que apunta un `int **`),
                // se entra por arriba del punto para no pisarla.
                let sale = flechas.iter().any(|g| {
                    let (gx, gy) = g.desde;
                    gx > d.x && gx < d.x + d.w && gy > d.y && gy < d.y + d.h
                });
                let ty = if sale {
                    let t = (d.y + 5.0 + *k as f64 * 4.0).min(d.y + d.h / 2.0 - 4.0);
                    *k += 1;
                    t
                } else {
                    fila_destino(k)
                };
                if let Some(&(_, ult_y)) = puntos.last() {
                    puntos.push((gx, ult_y));
                }
                puntos.push((gx, ty));
                puntos.push((d.x + d.w + 3.0, ty));
            }
        } else if f.del_stack {
            if a_celda {
                let gx = x_heap - 16.0 - canal_heap as f64 * 6.0;
                canal_heap += 1;
                entrar_por_abajo(&mut puntos, gx, d, &mut carriles_bajo);
            } else {
                let k = entradas_izq.entry(f.destino.clone()).or_insert(0);
                let ty = fila_destino(k);
                puntos.push((d.x - 3.0, ty));
            }
        } else {
            let cx = borde_canal + canal as f64 * PASO_CANAL;
            canal += 1;
            if let Some(bajo) = f.bajo {
                puntos.push((f.desde.0, bajo));
                puntos.push((cx, bajo));
            } else {
                puntos.push((cx, f.desde.1));
            }
            if a_celda {
                entrar_por_abajo(&mut puntos, cx, d, &mut carriles_bajo);
            } else {
                let k = entradas_der.entry(f.destino.clone()).or_insert(0);
                let ty = fila_destino(k);
                puntos.push((cx, ty));
                puntos.push((d.x + d.w + 3.0, ty));
            }
        }
        for p in &puntos {
            max_x = max_x.max(p.0);
            max_y = max_y.max(p.1);
        }
        trazar(c, &puntos, colgante);
    }

    // El límite excluido de un arreglo al que apunta algo: una marca en el borde, sin celda.
    for f in &flechas {
        let d = &destinos[&f.destino];
        if let Parte::Celda(k) = d.parte {
            if d.w == 0.0 {
                c.linea(
                    d.x,
                    d.y - 12.0,
                    d.x,
                    d.y + d.h + 4.0,
                    "strokeMain",
                    1.6,
                    None,
                    "4 2",
                );
                c.t(
                    d.x + 3.0,
                    d.y - 5.0,
                    &format!("[{k}]"),
                    9.0,
                    700,
                    "textMuted",
                    "start",
                    MONO,
                );
                max_x = max_x.max(d.x + 3.0 + c.ancho_texto(&format!("[{k}]"), 9.0));
            }
        }
    }

    let mut ancho = (borde_canal + canal as f64 * PASO_CANAL)
        .max(borde_heap + 8.0)
        .max(ancho_marcas)
        .max(max_x + 6.0);
    let bajos = v
        .objetos
        .iter()
        .filter(|o| !o.en_stack())
        .map(|o| carriles_bajo.get(&o.id).copied().unwrap_or(0) as f64 * 4.0)
        .fold(0.0, f64::max)
        + 4.0;
    let mut alto = fin_stack.max(fin_heap + bajos).max(max_y + 4.0) + 8.0;
    if let Some((z_stack, z_heap)) = &op.zonas {
        if d.ancho_stack > 0.0 {
            zona(c, -6.0, ancho_stack + 10.0, top + 2.0, alto + 4.0, z_stack);
        }
        let hay_estaticos = v.objetos.iter().any(|o| o.almacen == Almacen::Estatico);
        let titulo = if hay_estaticos && z_heap == "Heap" {
            "Heap y estático".to_string()
        } else {
            z_heap.clone()
        };
        zona(
            c,
            x_heap - 16.0,
            ancho + 6.0,
            top + 2.0,
            alto + 4.0,
            &titulo,
        );
        ancho += 6.0;
        alto += 8.0;
    }
    (ancho, alto)
}

pub(super) fn render_object_heap(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    render(c, b).map_err(|e| {
        if e.0.starts_with("object_heap: ") {
            e
        } else {
            ErrorDiagrama::new(format!("object_heap: {}", e.0))
        }
    })
}

pub(super) fn render(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    if b.get("variant").and_then(Value::as_str) == Some("argv") {
        let args: Vec<String> = match b.get("args").and_then(Value::as_array) {
            Some(a) if !a.is_empty() => a.iter().take(6).map(texto).collect(),
            _ => vec![
                "./prog".to_string(),
                "-v".to_string(),
                "datos.txt".to_string(),
            ],
        };
        let n = args.len();
        let mut elems: Vec<Value> = Vec::with_capacity(n + 1);
        let mut objs: Vec<Value> = Vec::with_capacity(n + 1);
        for (i, arg) in args.iter().enumerate() {
            let sid = format!("S{i}");
            elems.push(serde_json::json!({ "ref": sid }));
            objs.push(serde_json::json!({
                "id": sid,
                "type": format!("char[{}]", arg.len() + 1),
                "value": format!("\"{arg}\\0\""),
            }));
        }
        elems.push(serde_json::json!({ "ref": null }));
        let mut todos_objs = vec![serde_json::json!({
            "id": "ARGV",
            "type": format!("char *[{}]", n + 1),
            "elements": elems,
        })];
        todos_objs.extend(objs);
        let mut sintetico = b.clone();
        sintetico.insert(
            "frames".to_string(),
            serde_json::json!([{
                "function": "main",
                "params": [
                    { "name": "argc", "type": "int", "value": n },
                    { "name": "argv", "type": "char **", "ref": "ARGV" }
                ]
            }]),
        );
        sintetico.insert("objects".to_string(), Value::Array(todos_objs));
        return render_con_estilo(c, &sintetico, Lenguaje::C);
    }
    let variante_raw = b.get("variant").and_then(Value::as_str);
    let lenguaje = match b.get("variant") {
        None | Some(Value::Null) => Lenguaje::Java,
        Some(Value::String(v)) if v == "java" || v == "java_oop" || v == "gc" => Lenguaje::Java,
        Some(Value::String(v)) if v == "python" => Lenguaje::Python,
        Some(Value::String(v)) if v == "c" => Lenguaje::C,
        Some(otro) => {
            return Err(error(format!(
                "variante no soportada: {} (java, java_oop, gc, python, c o argv)",
                texto(otro)
            )))
        }
    };
    let mut bloque_adj = b.clone();
    if !bloque_adj.contains_key("zones") {
        if variante_raw == Some("gc") {
            bloque_adj.insert(
                "zones".to_string(),
                serde_json::json!({ "stack": "GC Roots (Stack)", "heap": "Heap (GC)" }),
            );
        } else if variante_raw == Some("java_oop") {
            bloque_adj.insert(
                "zones".to_string(),
                serde_json::json!({ "stack": "Stack", "heap": "Heap / Metaspace" }),
            );
        }
    }
    render_con_estilo(c, &bloque_adj, lenguaje)
}

pub(super) fn render_con_estilo(
    c: &mut Lienzo,
    b: &Bloque,
    lang: Lenguaje,
) -> Result<Punto, ErrorDiagrama> {
    let op = Opciones {
        lenguaje: lang,
        sin_valores: b.get("blankValues").is_some_and(es_truthy),
        sin_refs: b.get("blankRefs").is_some_and(es_truthy),
        sin_estados: lang == Lenguaje::C && b.get("blankStates").is_some_and(es_truthy),
        marcar: b.get("markUnreachable").map(es_truthy).unwrap_or(true),
        zonas: if b.contains_key("zones") {
            nombres_de_zonas(b)
        } else {
            Some(("Stack".to_string(), "Heap".to_string()))
        },
    };
    let fuente_vistas = b
        .get("steps")
        .or_else(|| b.get("snapshots"))
        .filter(|v| !v.is_null());
    let es_steps = b.get("steps").is_some_and(|v| !v.is_null());
    let vistas: Vec<Vista> = if let Some(inst) = fuente_vistas {
        if b.contains_key("frames") || b.contains_key("objects") {
            return Err(error(
                "usar 'steps'/'snapshots' o 'frames' y 'objects', no los dos",
            ));
        }
        let Some(lista) = inst.as_array().filter(|l| !l.is_empty()) else {
            return Err(error("'steps'/'snapshots' tiene que ser una lista de instantes, cada uno con 'frames' y 'objects'"));
        };
        if lista.len() > MAX_VISTAS {
            return Err(error(format!(
                "hay {} instantes; el máximo es {MAX_VISTAS}",
                lista.len()
            )));
        }
        lista
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let Some(obj) = s.as_object() else {
                    return Err(error(format!(
                        "el instante {i} tiene que ser un objeto con 'frames' y 'objects'"
                    )));
                };
                leer_vista(obj, &format!("instante {}", i + 1), lang)
            })
            .collect::<Result<_, _>>()?
    } else {
        vec![leer_vista(b, TIPO, lang)?]
    };

    let top = encabezado(c, b, "");
    let d = disponer(&vistas, lang, &c.typography);
    if vistas.len() == 1 {
        return Ok(dibujar_vista(c, &vistas[0], top, &op, &d));
    }
    let en_fila = b.get("direction").map(texto).as_deref() == Some("row");
    let con_flechas = es_steps || vistas.iter().any(|v| v.sentencia.is_some());
    let (mut x, mut y) = (0.0_f64, top);
    let (mut ancho, mut alto) = (0.0_f64, top);
    for (i, v) in vistas.iter().enumerate() {
        if i > 0 && con_flechas {
            let etiq_trans = v.sentencia.as_deref().or(v.rotulo.as_deref()).unwrap_or("");
            if en_fila {
                let tw = if etiq_trans.is_empty() {
                    36.0
                } else {
                    (c.ancho_texto(etiq_trans, 10.0) + 22.0).max(52.0)
                };
                let ym = top + 70.0;
                c.linea(
                    x - 4.0,
                    ym,
                    x + tw - 8.0,
                    ym,
                    "accentPrimary",
                    1.8,
                    Some("main"),
                    "",
                );
                if !etiq_trans.is_empty() {
                    let rw = c.ancho_texto(etiq_trans, 10.0) + 12.0;
                    let rx = x + (tw - 12.0 - rw) / 2.0;
                    c.r(rx, ym - 24.0, rw, 18.0, "fillBadge", 1.1, 4.0);
                    c.t(
                        rx + rw / 2.0,
                        ym - 11.5,
                        etiq_trans,
                        10.0,
                        700,
                        "textMain",
                        "middle",
                        MONO,
                    );
                }
                x += tw;
            } else {
                let xm = (ancho / 2.0).max(110.0);
                let y_ini = y - 20.0;
                let y_fin = y + 14.0;
                c.linea(xm, y_ini, xm, y_fin, "accentPrimary", 1.8, Some("main"), "");
                if !etiq_trans.is_empty() {
                    let rw = c.ancho_texto(etiq_trans, 10.0) + 14.0;
                    let rx = xm + 12.0;
                    let ry = (y_ini + y_fin) / 2.0 - 9.0;
                    c.r(rx, ry, rw, 18.0, "fillBadge", 1.1, 4.0);
                    c.t(
                        rx + rw / 2.0,
                        ry + 12.5,
                        etiq_trans,
                        10.0,
                        700,
                        "textMain",
                        "middle",
                        MONO,
                    );
                    ancho = ancho.max(rx + rw + 8.0);
                }
                y += 22.0;
            }
        }
        let mut sub = sub_lienzo(c);
        let rotulo = v
            .rotulo
            .clone()
            .or_else(|| v.sentencia.clone())
            .unwrap_or_else(|| format!("Instante {}", i + 1));
        sub.t(0.0, 14.0, &rotulo, 11.5, 700, "textMain", "start", SANS);
        let (w, h) = dibujar_vista(&mut sub, v, 20.0, &op, &d);
        agregar_sub_lienzo(c, x, y, sub);
        ancho = ancho.max(x + w);
        alto = alto.max(y + h);
        if en_fila {
            x += w + if con_flechas { 18.0 } else { 36.0 };
        } else {
            y += h + 26.0;
        }
    }
    Ok((ancho, alto))
}
