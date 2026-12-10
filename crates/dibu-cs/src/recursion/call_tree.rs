use super::*;

// ---------------------------------------------------------------------------
// Árbol de llamadas (`call_tree`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub(super) struct Llamada {
    pub(super) texto: String,
    pub(super) retorno: String,
    pub(super) hijos: Vec<Llamada>,
    pub(super) x: f64,
    pub(super) prof: usize,
    pub(super) orden: usize,
    pub(super) ancho_arbol: f64,
    pub(super) en_blanco: bool,
    /// `values`: el subarreglo de la llamada (divide y vencerás), como una fila de celdas.
    pub(super) valores: Option<Vec<String>>,
    /// `merged`: el resultado de la fusión; en `split_merge`, si falta, dibu lo calcula.
    pub(super) fusion: Option<Vec<String>>,
}

pub(super) const MAX_CELDAS_NODO: usize = 16;

pub(super) const ALTO_CELDA_NODO: f64 = 22.0;

pub(super) fn lista_nodo(
    obj: &serde_json::Map<String, Value>,
    clave: &str,
) -> Result<Option<Vec<String>>, ErrorDiagrama> {
    match obj.get(clave) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Array(l)) if l.len() <= MAX_CELDAS_NODO => {
            Ok(Some(l.iter().map(texto).collect()))
        }
        Some(Value::Array(l)) => Err(ErrorDiagrama::new(format!(
            "'{clave}' de un nodo tiene {} valores; el máximo es {MAX_CELDAS_NODO}",
            l.len()
        ))),
        Some(_) => Err(ErrorDiagrama::new(format!(
            "'{clave}' de un nodo tiene que ser una lista"
        ))),
    }
}

pub(super) fn ancho_celda_nodo(vals: &[String], tip: &dibu_core::Tipografia) -> f64 {
    vals.iter()
        .map(|v| tip.ancho_texto(v, 11.0) + 12.0)
        .fold(24.0, f64::max)
}

pub(super) fn ancho_celdas_nodo(vals: &[String], tip: &dibu_core::Tipografia) -> f64 {
    ancho_celda_nodo(vals, tip) * vals.len().max(1) as f64
}

/// Una fila de celdas centrada en `cx`; una lista vacía es una celda vacía (`[]`).
pub(super) fn dibujar_celdas_nodo(
    c: &mut Lienzo,
    cx: f64,
    y: f64,
    vals: &[String],
    relleno: &str,
    en_blanco: bool,
) {
    let w = ancho_celda_nodo(vals, &c.typography);
    let x0 = cx - w * vals.len().max(1) as f64 / 2.0;
    if vals.is_empty() {
        c.r(x0, y, w, ALTO_CELDA_NODO, relleno, 1.2, 0.0);
        return;
    }
    for (i, v) in vals.iter().enumerate() {
        let x = x0 + i as f64 * w;
        c.r(x, y, w, ALTO_CELDA_NODO, relleno, 1.2, 0.0);
        if en_blanco || v.is_empty() {
            c.vacio(x + 4.0, x + w - 4.0, y + ALTO_CELDA_NODO - 5.0);
        } else {
            c.t(
                x + w / 2.0,
                y + 15.5,
                v,
                11.0,
                700,
                "textMain",
                "middle",
                MONO,
            );
        }
    }
}

/// Ordena como números si todos lo son; si no, como textos (sin las marcas de blanco).
pub(super) fn fusionar(listas: &[Vec<String>]) -> Vec<String> {
    let mut todo: Vec<String> = listas.iter().flatten().cloned().collect();
    let num = |s: &str| dibu_core::sin_marcas(s).trim().parse::<f64>().ok();
    if todo.iter().all(|s| num(s).is_some()) {
        todo.sort_by(|a, b| num(a).partial_cmp(&num(b)).unwrap_or(Ordering::Equal));
    } else {
        todo.sort_by_key(|s| dibu_core::sin_marcas(s));
    }
    todo
}

/// El resultado de cada nodo en la fase de fusión: el de una hoja es su arreglo.
pub(super) fn completar_fusion(n: &mut Llamada) {
    for h in &mut n.hijos {
        completar_fusion(h);
    }
    if n.fusion.is_none() {
        n.fusion = if n.hijos.is_empty() {
            n.valores.clone()
        } else {
            let partes: Vec<Vec<String>> = n
                .hijos
                .iter()
                .map(|h| h.fusion.clone().unwrap_or_default())
                .collect();
            Some(fusionar(&partes))
        };
    }
}

pub(super) fn parsear_llamada(
    dato: &Value,
    prof: usize,
    contador: &mut usize,
) -> Result<Llamada, ErrorDiagrama> {
    *contador += 1;
    if *contador > MAX_LLAMADAS {
        return Err(ErrorDiagrama::new(format!(
            "el árbol tiene más de {MAX_LLAMADAS} llamadas; el máximo es {MAX_LLAMADAS}"
        )));
    }
    if let Some(obj) = dato.as_object() {
        let valores = lista_nodo(obj, "values")?;
        let fusion = lista_nodo(obj, "merged")?;
        let call_val = obj.get("call").filter(|v| es_truthy(v));
        if call_val.is_none() && valores.is_none() {
            return Err(ErrorDiagrama::new(
                "cada nodo de un árbol de llamadas tiene que tener 'call' (o 'values', su arreglo)",
            ));
        }
        let hijos_slice: &[Value] = match obj.get("children") {
            None => &[],
            Some(v) if !es_truthy(v) => &[],
            Some(Value::Array(arr)) => arr.as_slice(),
            Some(_) => {
                return Err(ErrorDiagrama::new(
                    "'children' de un árbol de llamadas tiene que ser una lista",
                ));
            }
        };
        let mut hijos = Vec::with_capacity(hijos_slice.len().min(MAX_LLAMADAS));
        for h in hijos_slice {
            hijos.push(parsear_llamada(h, prof + 1, contador)?);
        }
        Ok(Llamada {
            texto: call_val.map(texto).unwrap_or_default(),
            retorno: obj.get("returns").map(texto).unwrap_or_default(),
            hijos,
            x: 0.0,
            prof,
            orden: 0,
            ancho_arbol: 0.0,
            en_blanco: obj.get("blank").is_some_and(es_truthy),
            valores,
            fusion,
        })
    } else {
        Ok(Llamada {
            texto: texto(dato),
            retorno: String::new(),
            hijos: Vec::new(),
            x: 0.0,
            prof,
            orden: 0,
            ancho_arbol: 0.0,
            en_blanco: false,
            valores: None,
            fusion: None,
        })
    }
}

pub(super) fn numerar_preorden(
    n: &mut Llamada,
    contador: &mut usize,
    prof_max: &mut usize,
    hay_retorno: &mut bool,
) {
    *contador += 1;
    n.orden = *contador;
    *prof_max = (*prof_max).max(n.prof);
    if !n.retorno.is_empty() {
        *hay_retorno = true;
    }
    for h in &mut n.hijos {
        numerar_preorden(h, contador, prof_max, hay_retorno);
    }
}

pub(super) fn ancho_nodo_llamada(n: &Llamada, tip: &dibu_core::Tipografia) -> f64 {
    let ret = format!("→ {}", n.retorno);
    let celdas = n
        .valores
        .as_deref()
        .map(|v| ancho_celdas_nodo(v, tip) + 16.0)
        .unwrap_or(0.0);
    58.0_f64
        .max(tip.ancho_texto(&n.texto, 11.0) + 18.0)
        .max(tip.ancho_texto(&ret, 10.0) + 16.0)
        .max(celdas)
}

/// En `split_merge`, el ancho de la columna de un nodo: su caja o la de su fusión.
pub(super) fn ancho_columna(n: &Llamada, partido: bool, tip: &dibu_core::Tipografia) -> f64 {
    let fusion = match (&n.fusion, partido) {
        (Some(f), true) => ancho_celdas_nodo(f, tip) + 16.0,
        _ => 0.0,
    };
    ancho_nodo_llamada(n, tip).max(fusion)
}

impl dibu_core::arbol::NodoJerarquico for Llamada {
    fn ancho_propio(&self) -> f64 {
        ancho_nodo_llamada(self, &dibu_core::Tipografia::default())
    }
    fn hijos(&self) -> &[Self] {
        &self.hijos
    }
    fn hijos_mut(&mut self) -> &mut [Self] {
        &mut self.hijos
    }
    fn set_sub_w(&mut self, w: f64) {
        self.ancho_arbol = w;
    }
    fn sub_w(&self) -> f64 {
        self.ancho_arbol
    }
    fn set_pos(&mut self, x: f64, _y: f64) {
        self.x = x;
    }
    fn pos_x(&self) -> f64 {
        self.x
    }
}

pub(super) fn dibujar_enlaces_llamada(
    c: &mut Lienzo,
    n: &Llamada,
    y0: f64,
    nivel_h: f64,
    alto_nodo: f64,
) {
    let y_n = y0 + n.prof as f64 * nivel_h;
    for h in &n.hijos {
        let y_h = y0 + h.prof as f64 * nivel_h;
        c.linea(
            n.x,
            y_n + alto_nodo,
            h.x,
            y_h - 3.0,
            "accentPrimary",
            1.5,
            Some("main"),
            "",
        );
    }
    for h in &n.hijos {
        dibujar_enlaces_llamada(c, h, y0, nivel_h, alto_nodo);
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn dibujar_nodos_llamada(
    c: &mut Lienzo,
    n: &Llamada,
    y0: f64,
    nivel_h: f64,
    alto_nodo: f64,
    sin_llamadas: bool,
    sin_retornos: bool,
    con_retorno: bool,
    con_orden: bool,
    resaltados: &std::collections::HashSet<String>,
) {
    let w = ancho_nodo_llamada(n, &c.typography);
    let y = y0 + n.prof as f64 * nivel_h;
    let marcada = resaltados.contains(&n.texto);
    let relleno = if marcada { "fillHighlight" } else { "fillCell" };
    let trazo = if marcada { 2.4 } else { 1.6 };
    c.r(n.x - w / 2.0, y, w, alto_nodo, relleno, trazo, 4.0);
    let con_llamada = !n.texto.is_empty();
    if let Some(vals) = &n.valores {
        if con_llamada {
            if sin_llamadas || n.en_blanco {
                c.vacio(n.x - w / 2.0 + 8.0, n.x + w / 2.0 - 8.0, y + 18.0);
            } else {
                c.t(
                    n.x,
                    y + 16.0,
                    &n.texto,
                    10.5,
                    700,
                    "textMain",
                    "middle",
                    MONO,
                );
            }
        }
        let yc = y + if con_llamada {
            23.0
        } else {
            (alto_nodo - ALTO_CELDA_NODO) / 2.0 - if con_retorno { 8.0 } else { 0.0 }
        };
        dibujar_celdas_nodo(c, n.x, yc, vals, "fillCell", n.en_blanco);
    } else if sin_llamadas || n.en_blanco {
        c.vacio(n.x - w / 2.0 + 8.0, n.x + w / 2.0 - 8.0, y + 20.0);
    } else {
        c.t(
            n.x,
            y + 18.0,
            &n.texto,
            11.0,
            700,
            "textMain",
            "middle",
            MONO,
        );
    }
    if con_retorno {
        if sin_retornos || n.retorno.is_empty() {
            c.t(
                n.x - w / 2.0 + 8.0,
                y + alto_nodo - 7.0,
                "→",
                10.0,
                400,
                "textSub",
                "start",
                MONO,
            );
            c.vacio(
                n.x - w / 2.0 + 22.0,
                n.x + w / 2.0 - 8.0,
                y + alto_nodo - 5.0,
            );
        } else {
            c.t(
                n.x,
                y + alto_nodo - 7.0,
                &format!("→ {}", n.retorno),
                10.0,
                400,
                "textSub",
                "middle",
                MONO,
            );
        }
    }
    if con_orden {
        c.add(format!(
            r#"<circle cx="{:.1}" cy="{y:.1}" r="9" fill="{}" stroke="{}" stroke-width="1.1"/>"#,
            n.x - w / 2.0,
            c.pal.fill_badge,
            c.pal.stroke_main
        ));
        c.t(
            n.x - w / 2.0,
            y + 3.5,
            &n.orden.to_string(),
            9.0,
            700,
            "textMain",
            "middle",
            MONO,
        );
    }
    for h in &n.hijos {
        dibujar_nodos_llamada(
            c,
            h,
            y0,
            nivel_h,
            alto_nodo,
            sin_llamadas,
            sin_retornos,
            con_retorno,
            con_orden,
            resaltados,
        );
    }
}

pub(super) fn arbol_llamadas(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let Some(root_val) = b.get("root").filter(|v| es_truthy(v)) else {
        return Err(ErrorDiagrama::new(
            "el árbol de llamadas no tiene 'root' ({call, returns, children})",
        ));
    };
    let mut parseados = 0usize;
    let mut raiz = parsear_llamada(root_val, 0, &mut parseados)?;
    let mut total_nodos = 0usize;
    let mut profundidad = 0usize;
    let mut hay_retorno = false;
    numerar_preorden(
        &mut raiz,
        &mut total_nodos,
        &mut profundidad,
        &mut hay_retorno,
    );
    if total_nodos > MAX_LLAMADAS {
        return Err(ErrorDiagrama::new(format!(
            "el árbol tiene {total_nodos} llamadas; el máximo es {MAX_LLAMADAS}"
        )));
    }

    let partido = match b
        .get("layout")
        .filter(|v| !v.is_null())
        .map(texto)
        .as_deref()
    {
        None | Some("tree") => false,
        Some("split_merge") => true,
        Some(otro) => {
            return Err(ErrorDiagrama::new(format!(
                "layout '{otro}' no existe (tree o split_merge)"
            )));
        }
    };
    fn con_valores(n: &Llamada) -> bool {
        n.valores.is_some() && n.hijos.iter().all(con_valores)
    }
    fn alguna(n: &Llamada, f: &dyn Fn(&Llamada) -> bool) -> bool {
        f(n) || n.hijos.iter().any(|h| alguna(h, f))
    }
    if partido {
        if !con_valores(&raiz) {
            return Err(ErrorDiagrama::new(
                "con layout: split_merge, cada nodo necesita 'values', su arreglo",
            ));
        }
        completar_fusion(&mut raiz);
    } else {
        // En el árbol, la fusión se escribe como lo que devuelve la llamada; si el árbol tiene
        // fusiones, una hoja (el caso base) devuelve su propio arreglo.
        fn fusion_como_retorno(n: &mut Llamada, hojas: bool) {
            if n.retorno.is_empty() {
                let f = n
                    .fusion
                    .as_ref()
                    .or(n.valores.as_ref().filter(|_| hojas && n.hijos.is_empty()));
                if let Some(f) = f {
                    n.retorno = format!("[{}]", f.join(", "));
                }
            }
            n.hijos
                .iter_mut()
                .for_each(|h| fusion_como_retorno(h, hojas));
        }
        let hay_fusion = alguna(&raiz, &|n| n.fusion.is_some());
        fusion_como_retorno(&mut raiz, hay_fusion);
        hay_retorno = hay_retorno || alguna(&raiz, &|n| !n.retorno.is_empty());
    }
    let hay_celdas = alguna(&raiz, &|n| n.valores.is_some());
    let hay_llamadas = alguna(&raiz, &|n| !n.texto.is_empty());
    let sin_fusion = b.get("blankMerged").is_some_and(es_truthy);
    let sin_retornos = b.get("blankReturns").is_some_and(es_truthy);
    let sin_llamadas = b.get("blankCalls").is_some_and(es_truthy);
    let con_orden = b.get("showOrder").is_some_and(es_truthy);
    let resaltados = strings_set(b, "highlight")?;
    let con_retorno = !partido && (sin_retornos || hay_retorno);
    let top = encabezado(c, b, "");
    let alto_nodo = if hay_celdas {
        (if hay_llamadas { 23.0 } else { 6.0 })
            + ALTO_CELDA_NODO
            + 6.0
            + if con_retorno { 16.0 } else { 0.0 }
    } else if con_retorno {
        42.0
    } else {
        28.0
    };
    let nivel_h = if hay_celdas {
        (alto_nodo + 34.0).max(76.0)
    } else {
        76.0_f64
    };
    let sep = 14.0_f64;

    dibu_core::arbol::medir_jerarquico_con(&mut raiz, sep, &|n| {
        ancho_columna(n, partido, &c.typography)
    });
    let margen = if partido {
        74.0
    } else if con_orden {
        10.0
    } else {
        0.0
    };
    dibu_core::arbol::ubicar_jerarquico(
        &mut raiz,
        margen,
        0.0,
        sep,
        0.0,
        dibu_core::arbol::CentradoPadre::ExtremosHijos,
    );
    let y0 = top + if partido { 20.0 } else { 12.0 };

    dibujar_enlaces_llamada(c, &raiz, y0, nivel_h, alto_nodo);
    dibujar_nodos_llamada(
        c,
        &raiz,
        y0,
        nivel_h,
        alto_nodo,
        sin_llamadas,
        sin_retornos,
        con_retorno,
        con_orden,
        &resaltados,
    );

    let mut ancho = raiz.ancho_arbol + margen;
    let mut alto = y0 + profundidad as f64 * nivel_h + alto_nodo + 8.0;
    if partido {
        alto = dibujar_fusion(c, &raiz, y0, nivel_h, alto_nodo, profundidad, sin_fusion);
        c.t(
            0.0,
            y0 + 14.0,
            "dividir",
            10.5,
            700,
            "textSub",
            "start",
            SANS,
        );
        c.linea(
            24.0,
            y0 + 22.0,
            24.0,
            y0 + profundidad as f64 * nivel_h,
            "strokeSub",
            1.2,
            Some("sub"),
            "",
        );
        let y_comb = y0 + (profundidad + 1) as f64 * nivel_h;
        c.t(
            0.0,
            y_comb + 14.0,
            "combinar",
            10.5,
            700,
            "textSub",
            "start",
            SANS,
        );
        c.linea(
            24.0,
            y_comb + 22.0,
            24.0,
            alto - 12.0,
            "strokeSub",
            1.2,
            Some("sub"),
            "",
        );
    }

    let blank_level_costs = b.get("blankLevelCosts").is_some_and(es_truthy);
    let niveles_opt = b.get("levelCosts").filter(|v| !v.is_null());
    if niveles_opt.is_some() || blank_level_costs {
        let datos: &[Value] = match niveles_opt {
            None => &[],
            Some(v) if !es_truthy(v) => &[],
            Some(Value::Array(arr)) => arr.as_slice(),
            Some(_) => {
                return Err(ErrorDiagrama::new("'levelCosts' tiene que ser una lista"));
            }
        };
        let x = ancho + 34.0;
        let mut textos = Vec::with_capacity(profundidad + 1);
        for i in 0..=profundidad {
            if blank_level_costs {
                textos.push(String::new());
            } else {
                textos.push(datos.get(i).map(texto).unwrap_or_default());
            }
        }
        let mut col_w = c.ancho_texto("costo del nivel", 9.5).max(90.0);
        for t in &textos {
            col_w = col_w.max(c.ancho_texto(t, 10.5));
        }
        c.t(
            x,
            y0 - 8.0,
            "costo del nivel",
            9.5,
            700,
            "textSub",
            "start",
            MONO,
        );
        for (i, t) in textos.iter().enumerate() {
            let y = y0 + i as f64 * nivel_h + alto_nodo / 2.0;
            c.linea(x - 28.0, y, x - 6.0, y, "strokeMuted", 1.0, None, "3 2");
            if !t.is_empty() {
                c.t(x, y + 4.0, t, 10.5, 700, "textMain", "start", MONO);
            } else {
                c.vacio(x, x + col_w, y + 6.0);
            }
        }
        ancho = x + col_w;
    }

    let blank_total = b.get("blankTotal").is_some_and(es_truthy);
    let total_opt = b.get("total").filter(|v| !v.is_null());
    if total_opt.is_some() || blank_total {
        let txt = if blank_total {
            format!("T(n) = {}", "_".repeat(24))
        } else {
            format!("T(n) = {}", total_opt.map(texto).unwrap_or_default())
        };
        c.t(0.0, alto + 12.0, &txt, 12.0, 700, "textMain", "start", MONO);
        ancho = ancho.max(c.ancho_texto(&txt, 12.0));
        alto += 20.0;
    }

    Ok((ancho, alto))
}

/// En `split_merge`, la fase de fusión debajo del árbol de división, como un árbol espejado: el
/// resultado de cada nodo con hijos, a la misma altura que su nivel reflejado, con flechas desde
/// las hojas (o las fusiones de sus hijos) hacia arriba de la caja. Devuelve el alto total.
pub(super) fn dibujar_fusion(
    c: &mut Lienzo,
    raiz: &Llamada,
    y0: f64,
    nivel_h: f64,
    alto_nodo: f64,
    prof_max: usize,
    sin_fusion: bool,
) -> f64 {
    let alto_fusion = ALTO_CELDA_NODO + 12.0;
    // Fila de la fusión de un nodo de profundidad d: la profundidad máxima es la de las hojas.
    let y_fusion =
        |d: usize| y0 + (2 * prof_max - d) as f64 * nivel_h + (alto_nodo - alto_fusion) / 2.0;
    let mut fondo = y0 + prof_max as f64 * nivel_h + alto_nodo;
    #[allow(clippy::too_many_arguments)]
    fn recorrer(
        c: &mut Lienzo,
        n: &Llamada,
        y0: f64,
        nivel_h: f64,
        alto_nodo: f64,
        alto_fusion: f64,
        y_fusion: &dyn Fn(usize) -> f64,
        sin_fusion: bool,
        fondo: &mut f64,
    ) {
        if n.hijos.is_empty() {
            return;
        }
        let yf = y_fusion(n.prof);
        let vals = n.fusion.as_deref().unwrap_or_default();
        let w = ancho_celdas_nodo(vals, &c.typography) + 16.0;
        for h in &n.hijos {
            recorrer(
                c,
                h,
                y0,
                nivel_h,
                alto_nodo,
                alto_fusion,
                y_fusion,
                sin_fusion,
                fondo,
            );
            let desde = if h.hijos.is_empty() {
                y0 + h.prof as f64 * nivel_h + alto_nodo
            } else {
                y_fusion(h.prof) + alto_fusion
            };
            c.linea(
                h.x,
                desde,
                n.x,
                yf - 3.0,
                "accentPrimary",
                1.5,
                Some("main"),
                "",
            );
        }
        c.r(n.x - w / 2.0, yf, w, alto_fusion, "fillHighlight", 1.8, 4.0);
        dibujar_celdas_nodo(c, n.x, yf + 6.0, vals, "fillCell", sin_fusion);
        *fondo = fondo.max(yf + alto_fusion);
    }
    recorrer(
        c,
        raiz,
        y0,
        nivel_h,
        alto_nodo,
        alto_fusion,
        &y_fusion,
        sin_fusion,
        &mut fondo,
    );
    fondo + 8.0
}
