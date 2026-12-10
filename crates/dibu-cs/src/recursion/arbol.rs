use super::*;

// ---------------------------------------------------------------------------
// Árbol binario / ABB / AVL / Montículo (`tree`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Nodo {
    pub valor: String,
    pub izq: Option<Box<Nodo>>,
    pub der: Option<Box<Nodo>>,
    pub indice: Option<usize>,
    pub altura: usize,
}

impl Nodo {
    pub fn altura(&self) -> usize {
        self.altura
    }

    pub(super) fn actualizar_altura(&mut self) {
        self.altura = 1 + self
            .izq
            .as_ref()
            .map_or(0, |n| n.altura)
            .max(self.der.as_ref().map_or(0, |n| n.altura));
    }

    pub fn balance(&self) -> i32 {
        let izq_h = self.izq.as_ref().map_or(0, |n| n.altura as i32);
        let der_h = self.der.as_ref().map_or(0, |n| n.altura as i32);
        izq_h - der_h
    }
}

pub(super) enum Clave<'a> {
    Num(f64),
    Txt(&'a str),
}

pub(super) fn clave(valor: &str) -> Clave<'_> {
    if let Ok(n) = valor.trim().parse::<f64>() {
        if n.is_finite() {
            return Clave::Num(if n == 0.0 { 0.0 } else { n });
        }
    }
    Clave::Txt(valor)
}

pub(super) fn cmp_clave(a: &str, b: &str) -> Ordering {
    match (clave(a), clave(b)) {
        (Clave::Num(x), Clave::Num(y)) => x.total_cmp(&y),
        (Clave::Num(_), Clave::Txt(_)) => Ordering::Less,
        (Clave::Txt(_), Clave::Num(_)) => Ordering::Greater,
        (Clave::Txt(x), Clave::Txt(y)) => x.cmp(y),
    }
}

pub(super) fn rotar_der(mut n: Box<Nodo>) -> Box<Nodo> {
    let Some(mut raiz) = n.izq.take() else {
        return n;
    };
    n.izq = raiz.der.take();
    n.actualizar_altura();
    raiz.der = Some(n);
    raiz.actualizar_altura();
    raiz
}

pub(super) fn rotar_izq(mut n: Box<Nodo>) -> Box<Nodo> {
    let Some(mut raiz) = n.der.take() else {
        return n;
    };
    n.der = raiz.izq.take();
    n.actualizar_altura();
    raiz.izq = Some(n);
    raiz.actualizar_altura();
    raiz
}

pub(super) fn insertar(raiz: Option<Box<Nodo>>, valor: String, avl: bool) -> Box<Nodo> {
    let Some(mut nodo) = raiz else {
        return Box::new(Nodo {
            valor,
            izq: None,
            der: None,
            indice: None,
            altura: 1,
        });
    };
    match cmp_clave(&valor, &nodo.valor) {
        Ordering::Equal => return nodo,
        Ordering::Less => nodo.izq = Some(insertar(nodo.izq.take(), valor, avl)),
        Ordering::Greater => nodo.der = Some(insertar(nodo.der.take(), valor, avl)),
    }
    nodo.actualizar_altura();
    if !avl {
        return nodo;
    }
    let bal = nodo.balance();
    if bal > 1 {
        if nodo.izq.as_ref().is_some_and(|izq| izq.balance() < 0) {
            if let Some(izq) = nodo.izq.take() {
                nodo.izq = Some(rotar_izq(izq));
            }
        }
        return rotar_der(nodo);
    }
    if bal < -1 {
        if nodo.der.as_ref().is_some_and(|der| der.balance() > 0) {
            if let Some(der) = nodo.der.take() {
                nodo.der = Some(rotar_der(der));
            }
        }
        return rotar_izq(nodo);
    }
    nodo
}

pub(super) fn desde_niveles(
    vals: &[String],
    i: usize,
    contador: &mut usize,
) -> Result<Option<Box<Nodo>>, ErrorDiagrama> {
    let Some(v) = vals.get(i) else {
        return Ok(None);
    };
    if matches!(v.as_str(), "" | "null" | "None" | "~") {
        return Ok(None);
    }
    *contador += 1;
    if *contador > MAX_NODOS_ARBOL {
        return Err(ErrorDiagrama::new(format!(
            "el árbol tiene más de {MAX_NODOS_ARBOL} nodos; el máximo es {MAX_NODOS_ARBOL}"
        )));
    }
    let izq_idx = i.checked_mul(2).and_then(|x| x.checked_add(1));
    let der_idx = i.checked_mul(2).and_then(|x| x.checked_add(2));
    let izq = match izq_idx {
        Some(idx) => desde_niveles(vals, idx, contador)?,
        None => None,
    };
    let der = match der_idx {
        Some(idx) => desde_niveles(vals, idx, contador)?,
        None => None,
    };
    let altura = 1 + izq
        .as_ref()
        .map_or(0, |n| n.altura)
        .max(der.as_ref().map_or(0, |n| n.altura));
    Ok(Some(Box::new(Nodo {
        valor: v.clone(),
        izq,
        der,
        indice: Some(i),
        altura,
    })))
}

pub(super) fn desde_anidado(
    dato: &Value,
    contador: &mut usize,
) -> Result<Option<Box<Nodo>>, ErrorDiagrama> {
    match dato {
        Value::Null => Ok(None),
        Value::Object(obj) => {
            *contador += 1;
            if *contador > MAX_NODOS_ARBOL {
                return Err(ErrorDiagrama::new(format!(
                    "el árbol tiene más de {MAX_NODOS_ARBOL} nodos; el máximo es {MAX_NODOS_ARBOL}"
                )));
            }
            let izq = match obj.get("left") {
                Some(v) => desde_anidado(v, contador)?,
                None => None,
            };
            let der = match obj.get("right") {
                Some(v) => desde_anidado(v, contador)?,
                None => None,
            };
            let altura = 1 + izq
                .as_ref()
                .map_or(0, |n| n.altura)
                .max(der.as_ref().map_or(0, |n| n.altura));
            Ok(Some(Box::new(Nodo {
                valor: obj.get("value").map(texto).unwrap_or_default(),
                izq,
                der,
                indice: None,
                altura,
            })))
        }
        other => {
            *contador += 1;
            if *contador > MAX_NODOS_ARBOL {
                return Err(ErrorDiagrama::new(format!(
                    "el árbol tiene más de {MAX_NODOS_ARBOL} nodos; el máximo es {MAX_NODOS_ARBOL}"
                )));
            }
            Ok(Some(Box::new(Nodo {
                valor: texto(other),
                izq: None,
                der: None,
                indice: None,
                altura: 1,
            })))
        }
    }
}

pub fn construir_arbol(b: &Bloque) -> Result<Option<Box<Nodo>>, ErrorDiagrama> {
    let variante = b
        .get("variant")
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_else(|| "binary".to_string());
    if let Some(ins) = b.get("insert").filter(|v| !v.is_null()) {
        let Some(arr) = ins.as_array() else {
            return Err(ErrorDiagrama::new("'insert' tiene que ser una lista"));
        };
        if arr.len() > MAX_NODOS_ARBOL {
            return Err(ErrorDiagrama::new(format!(
                "el árbol tiene {} nodos en 'insert'; el máximo es {MAX_NODOS_ARBOL}",
                arr.len()
            )));
        }
        let es_avl = variante == "avl";
        let mut raiz: Option<Box<Nodo>> = None;
        for v in arr {
            raiz = Some(insertar(raiz, texto(v), es_avl));
        }
        return Ok(raiz);
    }
    let mut contador = 0usize;
    if let Some(root_val) = b.get("root").filter(|v| !v.is_null()) {
        return desde_anidado(root_val, &mut contador);
    }
    let vals = valores(b)?;
    if vals.len() > MAX_NODOS_ARBOL * 4 {
        return Err(ErrorDiagrama::new(format!(
            "el árbol tiene {} posiciones en 'values'; el máximo es {}",
            vals.len(),
            MAX_NODOS_ARBOL * 4
        )));
    }
    desde_niveles(&vals, 0, &mut contador)
}

pub(super) struct NodoPos {
    pub(super) valor: String,
    pub(super) balance: i32,
    pub(super) indice: Option<usize>,
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) izq: Option<usize>,
    pub(super) der: Option<usize>,
}

pub(super) fn recolectar_inorden(
    nodo: &Nodo,
    prof: usize,
    paso_x: f64,
    nivel_h: f64,
    margen: f64,
    top: f64,
    out: &mut Vec<NodoPos>,
) -> usize {
    let izq_idx = nodo
        .izq
        .as_deref()
        .map(|h| recolectar_inorden(h, prof + 1, paso_x, nivel_h, margen, top, out));
    let mi_idx = out.len();
    let x = margen + mi_idx as f64 * paso_x;
    let y = top + 34.0 + prof as f64 * nivel_h;
    out.push(NodoPos {
        valor: nodo.valor.clone(),
        balance: nodo.balance(),
        indice: nodo.indice,
        x,
        y,
        izq: izq_idx,
        der: None,
    });
    let der_idx = nodo
        .der
        .as_deref()
        .map(|h| recolectar_inorden(h, prof + 1, paso_x, nivel_h, margen, top, out));
    if let Some(slot) = out.get_mut(mi_idx) {
        slot.der = der_idx;
    }
    mi_idx
}

pub(super) fn dibujar_arreglo_heap(sub: &mut Lienzo, vals: &[String], sin_valores: bool) -> Punto {
    let cap = vals.len().clamp(1, 16);
    let x0 = 78.0_f64;
    let celda_w = 64.0_f64;
    let celda_h = 54.0_f64;
    let y = 30.0_f64;

    sub.t(
        x0 - 10.0,
        y - 8.0,
        "Índice [i]:",
        10.0,
        600,
        "textSub",
        "end",
        MONO,
    );
    sub.t(
        x0 - 10.0,
        y + celda_h / 2.0 + 4.0,
        "Valor:",
        10.5,
        700,
        "textMain",
        "end",
        MONO,
    );

    for i in 0..cap {
        let cx = x0 + i as f64 * celda_w;
        let centro = cx + celda_w / 2.0;
        sub.t(
            centro,
            y - 7.0,
            &format!("[{i}]"),
            11.0,
            700,
            "textSub",
            "middle",
            MONO,
        );
        sub.r(cx, y, celda_w, celda_h, "fillCell", 1.75, 0.0);
        let valor = vals.get(i).map(String::as_str).unwrap_or("");
        if !valor.is_empty() && !sin_valores {
            sub.t(
                centro,
                y + celda_h / 2.0 + 5.0,
                valor,
                15.0,
                700,
                "textMain",
                "middle",
                MONO,
            );
        } else {
            sub.vacio(cx + 10.0, cx + celda_w - 10.0, y + celda_h - 12.0);
        }
    }

    (x0 + cap as f64 * celda_w + 20.0, y + celda_h + 12.0)
}

pub(super) fn arbol(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let Some(raiz) = construir_arbol(b)? else {
        return Err(ErrorDiagrama::new(
            "el árbol no tiene nodos (usar values, insert o root)",
        ));
    };
    let variante = b
        .get("variant")
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_else(|| "binary".to_string());
    let estructura = b.get("nodeStyle").and_then(Value::as_str) == Some("struct");
    let sin_valores = b.get("blankValues").is_some_and(es_truthy);
    let nulls = b.get("nullLeaves").map_or(estructura, es_truthy);
    let resaltados = strings_set(b, "highlight")?;
    let top = encabezado(c, b, "");

    let paso_x = if estructura {
        112.0
    } else if variante == "avl" || variante == "heap" {
        58.0
    } else {
        50.0
    };
    let nivel_h = if estructura { 78.0 } else { 66.0 };
    let margen = 30.0 + if nulls { 24.0 } else { 0.0 };
    let radio = 19.0_f64;
    let nodo_w = 100.0_f64;
    let nodo_h = 36.0_f64;

    let mut nodos = Vec::new();
    recolectar_inorden(&raiz, 0, paso_x, nivel_h, margen, top, &mut nodos);

    let mut puntos: Vec<Punto> = Vec::new();
    for n in &nodos {
        let (x, y) = (n.x, n.y);
        for (signo, hijo_opt) in [(-1.0_f64, n.izq), (1.0_f64, n.der)] {
            if estructura {
                let Some(h_idx) = hijo_opt.and_then(|idx| nodos.get(idx)) else {
                    continue;
                };
                let sx = x + signo * (nodo_w / 2.0 - 13.0);
                let sy = y + 6.0;
                puntos.push((sx, sy));
                c.linea(
                    sx,
                    sy,
                    h_idx.x,
                    h_idx.y - nodo_h / 2.0 - 2.0,
                    "accentPrimary",
                    1.5,
                    Some("main"),
                    "",
                );
            } else if let Some(h_idx) = hijo_opt.and_then(|idx| nodos.get(idx)) {
                let largo = (h_idx.x - x).hypot(h_idx.y - y);
                if largo > 0.0 {
                    let ux = (h_idx.x - x) / largo;
                    let uy = (h_idx.y - y) / largo;
                    c.linea(
                        x + ux * radio,
                        y + uy * radio,
                        h_idx.x - ux * radio,
                        h_idx.y - uy * radio,
                        "strokeMain",
                        1.5,
                        None,
                        "",
                    );
                }
            } else if nulls {
                let sx = x + signo * radio * 0.7;
                let sy = y + radio * 0.7;
                c.linea(
                    sx,
                    sy,
                    sx + signo * 16.0,
                    sy + 22.0,
                    "strokeMuted",
                    1.0,
                    None,
                    "3 2",
                );
                c.t(
                    sx + signo * 16.0,
                    sy + 32.0,
                    "NULL",
                    7.5,
                    400,
                    "textMuted",
                    "middle",
                    MONO,
                );
            }
        }
    }

    let mostrar_balance = b.get("showBalance").is_none_or(es_truthy);
    let balance_blanco = b.get("blankBalance").is_some_and(es_truthy);

    for n in &nodos {
        let (x, y) = (n.x, n.y);
        let resaltado = resaltados.contains(&n.valor);
        let relleno = if resaltado {
            "fillHighlight"
        } else {
            "fillCell"
        };
        let trazo = if resaltado { 2.6 } else { 1.6 };

        if estructura {
            let izq_x = x - nodo_w / 2.0;
            let cel = 26.0_f64;
            c.r(izq_x, y - nodo_h / 2.0, nodo_w, nodo_h, relleno, trazo, 3.0);
            c.r(
                izq_x,
                y - nodo_h / 2.0,
                cel,
                nodo_h,
                "fillPointerBox",
                1.5,
                0.0,
            );
            c.r(
                izq_x + nodo_w - cel,
                y - nodo_h / 2.0,
                cel,
                nodo_h,
                "fillPointerBox",
                1.5,
                0.0,
            );
            c.t(
                izq_x + cel / 2.0,
                y - nodo_h / 2.0 - 4.0,
                "*izq",
                7.5,
                400,
                "textMuted",
                "middle",
                MONO,
            );
            c.t(
                izq_x + nodo_w - cel / 2.0,
                y - nodo_h / 2.0 - 4.0,
                "*der",
                7.5,
                400,
                "textMuted",
                "middle",
                MONO,
            );
            for (lado_izq, hijo_opt) in [(true, n.izq), (false, n.der)] {
                if hijo_opt.is_none() {
                    let cx0 = if lado_izq {
                        izq_x
                    } else {
                        izq_x + nodo_w - cel
                    };
                    c.linea(
                        cx0 + 4.0,
                        y + nodo_h / 2.0 - 4.0,
                        cx0 + cel - 4.0,
                        y - nodo_h / 2.0 + 4.0,
                        "strokeMain",
                        1.3,
                        None,
                        "",
                    );
                }
            }
            if !n.valor.is_empty() && !sin_valores {
                c.t(x, y + 5.0, &n.valor, 13.0, 700, "textMain", "middle", MONO);
            } else {
                c.vacio(x - 18.0, x + 18.0, y + 10.0);
            }
        } else {
            c.add(format!(
                r#"<circle cx="{x:.1}" cy="{y:.1}" r="{}" fill="{}" stroke="{}" stroke-width="{}"/>"#,
                fmt_num_clean(radio),
                c.pal.color(relleno),
                c.pal.stroke_main,
                fmt_num_clean(trazo)
            ));
            if !n.valor.is_empty() && !sin_valores {
                let size = if n.valor.chars().count() < 4 {
                    12.5
                } else {
                    9.5
                };
                c.t(x, y + 4.5, &n.valor, size, 700, "textMain", "middle", MONO);
            } else {
                c.vacio(x - 9.0, x + 9.0, y + 7.0);
            }
        }

        if variante == "avl" && mostrar_balance {
            c.r(
                x + radio - 2.0,
                y - radio - 8.0,
                22.0,
                14.0,
                "fillBadge",
                1.0,
                3.0,
            );
            let txt = if balance_blanco {
                "__".to_string()
            } else if n.balance == 0 {
                "0".to_string()
            } else {
                format!("{:+}", n.balance)
            };
            c.t(
                x + radio + 9.0,
                y - radio + 2.5,
                &txt,
                8.5,
                700,
                "textSub",
                "middle",
                MONO,
            );
        }

        if variante == "heap" {
            if let Some(idx) = n.indice {
                c.t(
                    x,
                    y + radio + 13.0,
                    &format!("[{idx}]"),
                    8.5,
                    400,
                    "textMuted",
                    "middle",
                    MONO,
                );
            }
        }
    }

    for (px, py) in puntos {
        c.punto(px, py, "accentPrimary", 2.8);
    }

    let ancho = margen * 2.0
        + nodos.len().saturating_sub(1) as f64 * paso_x
        + if variante == "avl" { 24.0 } else { 0.0 };
    let alto = top
        + 34.0
        + (raiz.altura().saturating_sub(1)) as f64 * nivel_h
        + if estructura { nodo_h } else { radio }
        + if nulls { 34.0 } else { 22.0 };

    if variante == "heap"
        && b.get("showArray").is_none_or(es_truthy)
        && b.get("values").is_some_and(es_truthy)
    {
        let vals = valores(b)?;
        let mut sub = sub_lienzo(c);
        let (ancho_a, alto_a) = dibujar_arreglo_heap(&mut sub, &vals, sin_valores);
        agregar_sub_lienzo(c, 0.0, alto + 8.0, sub);
        return Ok((ancho.max(ancho_a), alto + 8.0 + alto_a));
    }

    Ok((ancho, alto))
}
