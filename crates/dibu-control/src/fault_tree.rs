//! Árbol de fallas (`fault_tree`: FTA con compuertas AND, OR, k-de-n, cálculo de conjuntos
//! mínimos de corte y probabilidad del evento tope) y árbol de eventos (ETA con evento iniciador
//! y barreras secuenciales).

use crate::math::numero;
use dibu_core::lectura::texto_opt;
use dibu_core::{
    bool_opt, encabezado, valor_str, Bloque, ErrorDiagrama, Lienzo, Punto, MONO, SANS,
};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

fn err(msg: impl Into<String>) -> ErrorDiagrama {
    ErrorDiagrama::new(format!("fault_tree: {}", msg.into()))
}

fn fmt_prob(p: f64) -> String {
    if p == 0.0 {
        return "0".into();
    }
    if p.abs() < 1e-3 || p.abs() >= 1e4 {
        format!("{p:.2e}")
    } else if p.abs() < 0.01 {
        format!("{p:.4}")
    } else {
        format!("{p:.3}")
    }
}

// ===========================================================================
// 1. FTA (Fault Tree Analysis)
// ===========================================================================

#[derive(Clone, Debug)]
enum Compuerta {
    And,
    Or,
    KofN(usize),
}

impl Compuerta {
    fn etiqueta(&self) -> String {
        match self {
            Self::And => "AND".into(),
            Self::Or => "OR".into(),
            Self::KofN(k) => format!("{k}/N"),
        }
    }
}

#[derive(Clone, Debug)]
struct NodoFta {
    id: String,
    label: String,
    gate: Option<Compuerta>,
    prob: f64,
    lambda: Option<f64>,
    hijos: Vec<NodoFta>,
    // Layout
    x: f64,
    y: f64,
    sub_w: f64,
    ancho: f64,
}

fn parse_gate(
    s: &str,
    m: &serde_json::Map<String, Value>,
    donde: &str,
) -> Result<Compuerta, ErrorDiagrama> {
    let up = s.trim().to_ascii_uppercase();
    match up.as_str() {
        "AND" => Ok(Compuerta::And),
        "OR" => Ok(Compuerta::Or),
        "VOTING" | "K_OF_N" | "K-OF-N" | "KOFN" => {
            let k = m
                .get("k")
                .filter(|v| !v.is_null())
                .map(|v| numero(v, &format!("{donde}.k")))
                .transpose()?
                .map(|x| x.round() as usize)
                .unwrap_or(2);
            if k == 0 {
                return Err(err(format!("{donde}.k tiene que ser >= 1")));
            }
            Ok(Compuerta::KofN(k))
        }
        other => {
            // Soporta "2oo3" o "2/3"
            if let Some((a, _)) = other.split_once("OO").or_else(|| other.split_once('/')) {
                if let Ok(k) = a.trim().parse::<usize>() {
                    if k >= 1 {
                        return Ok(Compuerta::KofN(k));
                    }
                }
            }
            Err(err(format!(
                "{donde}.gate: {s:?} desconocido (valen AND, OR, k_of_n o 2oo3)"
            )))
        }
    }
}

fn parse_nodo_fta(
    v: &Value,
    t_mision: f64,
    basicos: &mut BTreeMap<String, f64>,
    contador: &mut usize,
    donde: &str,
) -> Result<NodoFta, ErrorDiagrama> {
    let Some(m) = v.as_object() else {
        return Err(err(format!("{donde}: se espera un objeto de nodo")));
    };
    *contador += 1;
    let id_raw = texto_opt(m, "id");
    let label_raw = texto_opt(m, "label");
    let id = if !id_raw.is_empty() {
        id_raw
    } else if !label_raw.is_empty() {
        label_raw.clone()
    } else {
        format!("E{}", *contador)
    };
    let label = if label_raw.is_empty() {
        id.clone()
    } else {
        label_raw
    };

    let hijos_v = m
        .get("children")
        .or_else(|| m.get("inputs"))
        .and_then(Value::as_array);

    if let Some(arr) = hijos_v {
        if arr.is_empty() {
            return Err(err(format!(
                "{donde}: una compuerta necesita al menos un hijo"
            )));
        }
        let gate_s = {
            let g = texto_opt(m, "gate");
            if g.is_empty() {
                "OR".into()
            } else {
                g
            }
        };
        let gate = parse_gate(&gate_s, m, donde)?;
        if let Compuerta::KofN(k) = gate {
            if k > arr.len() {
                return Err(err(format!(
                    "{donde}: compuerta {k}-de-{} inválida (k > cantidad de hijos)",
                    arr.len()
                )));
            }
        }
        let mut hijos = Vec::with_capacity(arr.len());
        for (i, ch) in arr.iter().enumerate() {
            hijos.push(parse_nodo_fta(
                ch,
                t_mision,
                basicos,
                contador,
                &format!("{donde}.children[{i}]"),
            )?);
        }
        let prob = eval_prob_arbol(&gate, &hijos);
        Ok(NodoFta {
            id,
            label,
            gate: Some(gate),
            prob,
            lambda: None,
            hijos,
            x: 0.0,
            y: 0.0,
            sub_w: 0.0,
            ancho: 0.0,
        })
    } else {
        let lambda = m
            .get("lambda")
            .filter(|v| !v.is_null())
            .map(|v| numero(v, &format!("{donde}.lambda")))
            .transpose()?;
        let p_opt = m
            .get("p")
            .or_else(|| m.get("prob"))
            .filter(|v| !v.is_null())
            .map(|v| numero(v, &format!("{donde}.p")))
            .transpose()?;
        let prob = match (p_opt, lambda) {
            (Some(p), _) => {
                if !(0.0..=1.0).contains(&p) {
                    return Err(err(format!(
                        "{donde}.p: tiene que estar entre 0 y 1 (no {p})"
                    )));
                }
                p
            }
            (None, Some(lam)) => {
                if lam < 0.0 {
                    return Err(err(format!(
                        "{donde}.lambda: no puede ser negativa ({lam})"
                    )));
                }
                1.0 - (-lam * t_mision).exp()
            }
            (None, None) => {
                return Err(err(format!(
                    "{donde} ({id}): un evento básico necesita 'p'/'prob' o 'lambda'"
                )));
            }
        };
        basicos.insert(id.clone(), prob);
        Ok(NodoFta {
            id,
            label,
            gate: None,
            prob,
            lambda,
            hijos: Vec::new(),
            x: 0.0,
            y: 0.0,
            sub_w: 0.0,
            ancho: 0.0,
        })
    }
}

fn eval_prob_arbol(gate: &Compuerta, hijos: &[NodoFta]) -> f64 {
    match gate {
        Compuerta::And => hijos.iter().map(|h| h.prob).product(),
        Compuerta::Or => 1.0 - hijos.iter().map(|h| 1.0 - h.prob).product::<f64>(),
        Compuerta::KofN(k) => {
            // Distribución exacta de Poisson-binomial para >= k de n independientes.
            let n = hijos.len();
            let mut dp = vec![0.0_f64; n + 1];
            dp[0] = 1.0;
            for h in hijos {
                let p = h.prob;
                for j in (1..=n).rev() {
                    dp[j] = dp[j] * (1.0 - p) + dp[j - 1] * p;
                }
                dp[0] *= 1.0 - p;
            }
            dp[*k..=n].iter().sum::<f64>().clamp(0.0, 1.0)
        }
    }
}

/// Calcula los conjuntos mínimos de corte (Minimal Cut Sets) usando expansión booleana + absorción.
fn minimal_cut_sets(nodo: &NodoFta) -> Vec<BTreeSet<String>> {
    let Some(gate) = &nodo.gate else {
        let mut s = BTreeSet::new();
        s.insert(nodo.id.clone());
        return vec![s];
    };
    let sub: Vec<Vec<BTreeSet<String>>> = nodo.hijos.iter().map(minimal_cut_sets).collect();
    let bruto = match gate {
        Compuerta::Or => sub.into_iter().flatten().collect(),
        Compuerta::And => producto_cortes(&sub),
        Compuerta::KofN(k) => {
            let mut acc = Vec::new();
            let mut comb = Vec::new();
            combinaciones(sub.len(), *k, 0, &mut comb, &mut |idxs| {
                let elegidos: Vec<Vec<BTreeSet<String>>> =
                    idxs.iter().map(|&i| sub[i].clone()).collect();
                acc.extend(producto_cortes(&elegidos));
            });
            acc
        }
    };
    minimizar_cortes(bruto)
}

fn producto_cortes(listas: &[Vec<BTreeSet<String>>]) -> Vec<BTreeSet<String>> {
    let mut acc: Vec<BTreeSet<String>> = vec![BTreeSet::new()];
    for lista in listas {
        let mut sig = Vec::new();
        for a in &acc {
            for b in lista {
                let mut u = a.clone();
                u.extend(b.iter().cloned());
                sig.push(u);
            }
        }
        acc = minimizar_cortes(sig);
        if acc.len() > 256 {
            acc.truncate(256);
        }
    }
    acc
}

fn combinaciones(
    n: usize,
    k: usize,
    start: usize,
    cur: &mut Vec<usize>,
    f: &mut impl FnMut(&[usize]),
) {
    if cur.len() == k {
        f(cur);
        return;
    }
    for i in start..=(n - (k - cur.len())) {
        cur.push(i);
        combinaciones(n, k, i + 1, cur, f);
        cur.pop();
    }
}

fn minimizar_cortes(mut cortes: Vec<BTreeSet<String>>) -> Vec<BTreeSet<String>> {
    cortes.sort_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)));
    cortes.dedup();
    let mut min: Vec<BTreeSet<String>> = Vec::new();
    for c in cortes {
        if !min.iter().any(|m| m.is_subset(&c)) {
            min.push(c);
        }
    }
    min
}

/// Probabilidad exacta por inclusión-exclusión sobre MCS (hasta 12 cortes) o cota mínima/rare-event.
fn prob_desde_mcs(mcs: &[BTreeSet<String>], basicos: &BTreeMap<String, f64>) -> f64 {
    let prob_corte = |c: &BTreeSet<String>| -> f64 {
        c.iter()
            .map(|id| basicos.get(id).copied().unwrap_or(0.0))
            .product()
    };
    if mcs.is_empty() {
        return 0.0;
    }
    if mcs.len() <= 12 {
        let m = mcs.len();
        let mut total = 0.0_f64;
        for mask in 1usize..(1usize << m) {
            let mut union = BTreeSet::new();
            for (i, c) in mcs.iter().enumerate() {
                if (mask & (1 << i)) != 0 {
                    union.extend(c.iter().cloned());
                }
            }
            let p = prob_corte(&union);
            if mask.count_ones() % 2 == 1 {
                total += p;
            } else {
                total -= p;
            }
        }
        total.clamp(0.0, 1.0)
    } else {
        // Aproximación de eventos independientes sobre cortes (Min-Cut Upper Bound).
        let prod_no: f64 = mcs.iter().map(|c| 1.0 - prob_corte(c)).product();
        (1.0 - prod_no).clamp(0.0, 1.0)
    }
}

const BOX_W: f64 = 112.0;
const BOX_H: f64 = 34.0;
const GATE_H: f64 = 26.0;
const SEP_X: f64 = 22.0;
const LEVEL_H: f64 = 92.0;

impl NodoFta {
    fn ajustar_anchos(&mut self, tip: &dibu_core::Tipografia) {
        self.ancho = (tip.ancho_texto(&self.label, 8.5) + 18.0).max(BOX_W);
        for h in &mut self.hijos {
            h.ajustar_anchos(tip);
        }
    }
}

impl dibu_core::arbol::NodoJerarquico for NodoFta {
    fn ancho_propio(&self) -> f64 {
        self.ancho
    }
    fn hijos(&self) -> &[Self] {
        &self.hijos
    }
    fn hijos_mut(&mut self) -> &mut [Self] {
        &mut self.hijos
    }
    fn set_sub_w(&mut self, w: f64) {
        self.sub_w = w;
    }
    fn sub_w(&self) -> f64 {
        self.sub_w
    }
    fn set_pos(&mut self, x: f64, y: f64) {
        self.x = x;
        self.y = y;
    }
    fn pos_x(&self) -> f64 {
        self.x
    }
}

fn dibujar_compuerta_fta(c: &mut Lienzo, x: f64, y_top: f64, gate: &Compuerta) {
    let w = 26.0;
    let h = GATE_H;
    let bg = c.pal.background.clone();
    let st = c.pal.stroke_main.clone();
    match gate {
        Compuerta::And => {
            // Compuerta AND (domo semicircular arriba, base plana).
            c.add(format!(
                r#"<path d="M {:.1} {:.1} L {:.1} {:.1} A {:.1} {:.1} 0 0 1 {:.1} {:.1} L {:.1} {:.1} Z" fill="{bg}" stroke="{st}" stroke-width="1.5"/>"#,
                x - w / 2.0, y_top + h,
                x - w / 2.0, y_top + h * 0.45,
                w / 2.0, h * 0.45,
                x + w / 2.0, y_top + h * 0.45,
                x + w / 2.0, y_top + h
            ));
        }
        Compuerta::Or => {
            // Compuerta OR (punta arriba, base cóncava).
            c.add(format!(
                r#"<path d="M {x:.1} {y_top:.1} Q {:.1} {:.1} {:.1} {:.1} Q {x:.1} {:.1} {:.1} {:.1} Q {:.1} {:.1} {x:.1} {y_top:.1} Z" fill="{bg}" stroke="{st}" stroke-width="1.5"/>"#,
                x + w * 0.55, y_top + h * 0.35,
                x + w / 2.0, y_top + h,
                y_top + h * 0.72,
                x - w / 2.0, y_top + h,
                x - w * 0.55, y_top + h * 0.35
            ));
        }
        Compuerta::KofN(_) => {
            // Compuerta k-de-n (pentágono/casa con rótulo k/N).
            c.add(format!(
                r#"<path d="M {x:.1} {y_top:.1} L {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} Z" fill="{bg}" stroke="{st}" stroke-width="1.5"/>"#,
                x + w * 0.55, y_top + h * 0.4,
                x + w * 0.55, y_top + h,
                x - w * 0.55, y_top + h,
                x - w * 0.55, y_top + h * 0.4
            ));
        }
    }
    c.t(
        x,
        y_top + h * 0.72,
        &gate.etiqueta(),
        7.5,
        700,
        "textMain",
        "middle",
        MONO,
    );
}

fn dibujar_fta(c: &mut Lienzo, n: &NodoFta, es_raiz: bool, blank: bool, max_y: &mut f64) {
    let w = (c.ancho_texto(&n.label, 8.5) + 18.0).max(BOX_W);
    let bx = n.x - w / 2.0;
    let by = n.y;

    if let Some(gate) = &n.gate {
        // Evento tope o intermedio: rectángulo + compuerta debajo.
        let fill = if es_raiz { "fillHeader" } else { "fillCell" };
        c.r(bx, by, w, BOX_H, fill, if es_raiz { 1.8 } else { 1.4 }, 3.0);
        c.t(
            n.x,
            by + 14.0,
            &n.label,
            8.5,
            700,
            "textMain",
            "middle",
            SANS,
        );
        if blank && es_raiz {
            c.vacio(n.x - 24.0, n.x + 24.0, by + 27.0);
        } else {
            c.t(
                n.x,
                by + 27.0,
                &format!("P = {}", fmt_prob(n.prob)),
                7.8,
                600,
                "textSub",
                "middle",
                MONO,
            );
        }
        let y_gate = by + BOX_H + 8.0;
        c.linea(n.x, by + BOX_H, n.x, y_gate, "strokeMain", 1.3, None, "");
        dibujar_compuerta_fta(c, n.x, y_gate, gate);
        let y_bus = y_gate + GATE_H + 10.0;
        c.linea(
            n.x,
            y_gate + GATE_H,
            n.x,
            y_bus,
            "strokeMain",
            1.3,
            None,
            "",
        );
        if let (Some(prim), Some(ult)) = (n.hijos.first(), n.hijos.last()) {
            c.linea(prim.x, y_bus, ult.x, y_bus, "strokeMain", 1.3, None, "");
        }
        for h in &n.hijos {
            c.linea(h.x, y_bus, h.x, h.y, "strokeMain", 1.3, None, "");
            dibujar_fta(c, h, false, blank, max_y);
        }
        *max_y = max_y.max(y_bus + 10.0);
    } else {
        // Evento básico: rectángulo superior de etiqueta + círculo abajo (símbolo estándar FTA).
        let r = 18.0;
        c.r(bx, by, w, 24.0, "fillCell", 1.2, 2.0);
        c.t(
            n.x,
            by + 15.0,
            &n.label,
            8.2,
            600,
            "textMain",
            "middle",
            SANS,
        );
        let cy = by + 24.0 + 6.0 + r;
        c.linea(n.x, by + 24.0, n.x, cy - r, "strokeMain", 1.2, None, "");
        c.add(format!(
            r#"<circle cx="{:.1}" cy="{cy:.1}" r="{r}" fill="{}" stroke="{}" stroke-width="1.5"/>"#,
            n.x, c.pal.background, c.pal.stroke_main
        ));
        c.t_halo(
            n.x,
            cy - 2.0,
            &n.id,
            8.5,
            700,
            "textMain",
            "middle",
            MONO,
            3.0,
        );
        let det = if let Some(lam) = n.lambda {
            format!("λ={}", fmt_prob(lam))
        } else {
            format!("p={}", fmt_prob(n.prob))
        };
        c.t_halo(
            n.x,
            cy + 9.5,
            &det,
            7.2,
            400,
            "textSub",
            "middle",
            MONO,
            3.0,
        );
        *max_y = max_y.max(cy + r + 8.0);
    }
}

// ===========================================================================
// 2. ETA (Event Tree Analysis)
// ===========================================================================

struct BarreraEta {
    label: String,
    p_fail: f64,
}

fn render_eta(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let init = b
        .get("initiating")
        .and_then(Value::as_object)
        .ok_or_else(|| err("ETA necesita 'initiating: {label, freq|p}'"))?;
    let init_label = {
        let s = texto_opt(init, "label");
        if s.is_empty() {
            "Evento iniciador".into()
        } else {
            s
        }
    };
    let init_freq = init
        .get("freq")
        .or_else(|| init.get("p"))
        .or_else(|| init.get("prob"))
        .ok_or_else(|| err("initiating necesita 'freq' o 'p'"))
        .and_then(|v| numero(v, "initiating.freq"))?;

    let bar_v = b
        .get("barriers")
        .and_then(Value::as_array)
        .ok_or_else(|| err("ETA necesita 'barriers' (lista de {label, pFail|pSuccess})"))?;
    if bar_v.is_empty() || bar_v.len() > 5 {
        return Err(err("ETA admite entre 1 y 5 barreras"));
    }
    let mut barreras = Vec::with_capacity(bar_v.len());
    for (i, v) in bar_v.iter().enumerate() {
        let Some(m) = v.as_object() else {
            return Err(err(format!("barriers[{i}] tiene que ser un objeto")));
        };
        let label = texto_opt(m, "label");
        let p_fail = if let Some(pf) = m.get("pFail").or_else(|| m.get("p_fail")) {
            numero(pf, &format!("barriers[{i}].pFail"))?
        } else if let Some(ps) = m.get("pSuccess").or_else(|| m.get("p_success")) {
            1.0 - numero(ps, &format!("barriers[{i}].pSuccess"))?
        } else {
            return Err(err(format!("barriers[{i}] necesita pFail o pSuccess")));
        };
        if !(0.0..=1.0).contains(&p_fail) {
            return Err(err(format!("barriers[{i}].pFail fuera de [0, 1]")));
        }
        barreras.push(BarreraEta {
            label: if label.is_empty() {
                format!("B{}", i + 1)
            } else {
                label
            },
            p_fail,
        });
    }
    let consecuencias: Vec<String> = b
        .get("consequences")
        .and_then(Value::as_array)
        .map(|a| a.iter().map(valor_str).collect())
        .unwrap_or_default();
    let blank = bool_opt(b, "blank", false);

    let top = encabezado(c, b, "");
    let n = barreras.len();
    let hojas = 1usize << n;
    let col_w = 128.0;
    let x0 = 16.0;
    let y_cab = top + 8.0;
    let cab_h = 34.0;
    let row_h = 28.0;
    let y_body = y_cab + cab_h + 14.0;

    // Encabezados de columnas (Iniciador + Barreras + Resultado).
    let cab_col = |c: &mut Lienzo, x: f64, w: f64, titulo: &str, sub: &str| {
        c.r(x, y_cab, w, cab_h, "fillHeader", 1.0, 0.0);
        c.t(
            x + w / 2.0,
            y_cab + 14.0,
            titulo,
            8.5,
            700,
            "textMain",
            "middle",
            SANS,
        );
        if !sub.is_empty() {
            c.t(
                x + w / 2.0,
                y_cab + 26.0,
                sub,
                7.5,
                400,
                "textSub",
                "middle",
                MONO,
            );
        }
    };
    cab_col(
        c,
        x0,
        col_w,
        &init_label,
        &format!("f = {}", fmt_prob(init_freq)),
    );
    for (k, bar) in barreras.iter().enumerate() {
        cab_col(
            c,
            x0 + (k + 1) as f64 * col_w,
            col_w,
            &bar.label,
            &format!("Pf={}", fmt_prob(bar.p_fail)),
        );
    }
    let x_res = x0 + (n + 1) as f64 * col_w;
    let res_w = 180.0;
    cab_col(c, x_res, res_w, "Secuencia / Frecuencia", "");

    // Posición vertical de cada hoja.
    let ys_hoja: Vec<f64> = (0..hojas)
        .map(|i| y_body + (i as f64 + 0.5) * row_h)
        .collect();

    // Trazar árbol binario recursivamente.
    #[allow(clippy::too_many_arguments)]
    fn trazar_rama(
        c: &mut Lienzo,
        nivel: usize,
        idx_inicio: usize,
        cantidad: usize,
        x0: f64,
        col_w: f64,
        ys_hoja: &[f64],
        barreras: &[BarreraEta],
    ) -> f64 {
        let x_izq = x0 + nivel as f64 * col_w;
        let x_der = x_izq + col_w;
        if cantidad == 1 {
            let y = ys_hoja[idx_inicio];
            c.linea(x_izq, y, x_der, y, "strokeMain", 1.4, None, "");
            return y;
        }
        let mitad = cantidad / 2;
        let y_arriba = trazar_rama(
            c,
            nivel + 1,
            idx_inicio,
            mitad,
            x0,
            col_w,
            ys_hoja,
            barreras,
        );
        let y_abajo = trazar_rama(
            c,
            nivel + 1,
            idx_inicio + mitad,
            mitad,
            x0,
            col_w,
            ys_hoja,
            barreras,
        );
        let y_mid = (y_arriba + y_abajo) / 2.0;
        let x_split = x_der;
        c.linea(x_izq, y_mid, x_split, y_mid, "strokeMain", 1.4, None, "");
        c.linea(
            x_split,
            y_arriba,
            x_split,
            y_abajo,
            "strokeMain",
            1.4,
            None,
            "",
        );
        if nivel < barreras.len() {
            let pf = barreras[nivel].p_fail;
            c.t(
                x_split + 4.0,
                y_arriba - 4.0,
                &format!("Éxito ({})", fmt_prob(1.0 - pf)),
                7.2,
                600,
                "textSub",
                "start",
                MONO,
            );
            c.t(
                x_split + 4.0,
                y_abajo + 10.0,
                &format!("Falla ({})", fmt_prob(pf)),
                7.2,
                600,
                "textMain",
                "start",
                MONO,
            );
        }
        y_mid
    }

    trazar_rama(c, 0, 0, hojas, x0, col_w, &ys_hoja, &barreras);

    // Calcular frecuencia de cada hoja (bit 0 = Éxito, bit 1 = Falla).
    for (i, &y) in ys_hoja.iter().enumerate() {
        let mut f = init_freq;
        let mut cod = String::new();
        for (bit, bar) in barreras.iter().enumerate() {
            let falla = ((i >> (n - 1 - bit)) & 1) == 1;
            if falla {
                f *= bar.p_fail;
                cod.push('F');
            } else {
                f *= 1.0 - bar.p_fail;
                cod.push('S');
            }
        }
        let cons = consecuencias.get(i).map(String::as_str).unwrap_or("");
        if blank {
            c.t(
                x_res + 8.0,
                y + 3.5,
                &format!("{cod}:"),
                8.5,
                700,
                "textMain",
                "start",
                MONO,
            );
            c.vacio(x_res + 46.0, x_res + 110.0, y + 3.5);
        } else {
            let txt = if cons.is_empty() {
                format!("{cod}: {}", fmt_prob(f))
            } else {
                format!("{cod}: {} ({cons})", fmt_prob(f))
            };
            c.t(
                x_res + 8.0,
                y + 3.5,
                &txt,
                8.2,
                600,
                "textMain",
                "start",
                MONO,
            );
        }
    }

    Ok((x_res + res_w + 16.0, y_body + hojas as f64 * row_h + 14.0))
}

pub fn render_fault_tree(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    if b.contains_key("initiating") || b.get("mode").map(valor_str).as_deref() == Some("eta") {
        return render_eta(c, b);
    }

    let t_mision = match b
        .get("missionTime")
        .or_else(|| b.get("t"))
        .filter(|v| !v.is_null())
    {
        Some(v) => numero(v, "fault_tree.missionTime")?.max(0.0),
        None => 1.0,
    };
    let root_v = b
        .get("top")
        .or_else(|| b.get("root"))
        .ok_or_else(|| err("falta 'top' (o 'initiating' para modo ETA)"))?;

    let mut basicos: BTreeMap<String, f64> = BTreeMap::new();
    let mut contador = 0usize;
    let mut raiz = parse_nodo_fta(root_v, t_mision, &mut basicos, &mut contador, "top")?;

    let mcs = minimal_cut_sets(&raiz);
    let p_top_exact = prob_desde_mcs(&mcs, &basicos);
    raiz.prob = p_top_exact;

    let blank = bool_opt(b, "blank", false);
    let top = encabezado(c, b, "");
    raiz.ajustar_anchos(&c.typography);
    let ancho_arbol = dibu_core::arbol::medir_jerarquico(&mut raiz, SEP_X);
    dibu_core::arbol::ubicar_jerarquico(
        &mut raiz,
        16.0,
        top + 10.0,
        SEP_X,
        LEVEL_H,
        dibu_core::arbol::CentradoPadre::Subarbol,
    );

    let mut max_y = top + 80.0;
    dibujar_fta(c, &raiz, true, blank, &mut max_y);

    // Panel inferior con probabilidad del evento tope y conjuntos mínimos de corte (MCS).
    let y_panel = max_y + 12.0;
    let mcs_strs: Vec<String> = mcs
        .iter()
        .map(|s| {
            let items: Vec<&str> = s.iter().map(String::as_str).collect();
            format!("{{{}}}", items.join(", "))
        })
        .collect();
    let linea_mcs = format!(
        "Conjuntos mínimos de corte ({}): {}",
        mcs.len(),
        mcs_strs.join("  |  ")
    );
    let linea_prob = if blank {
        "P(Evento Tope) = ________".to_string()
    } else {
        format!(
            "P(Evento Tope) = {}   (t = {})",
            fmt_prob(p_top_exact),
            fmt_prob(t_mision)
        )
    };
    let panel_w = ancho_arbol
        .max(c.ancho_texto(&linea_mcs, 8.5) + 24.0)
        .max(c.ancho_texto(&linea_prob, 9.0) + 24.0);
    let panel_h = 44.0;
    c.r(16.0, y_panel, panel_w, panel_h, "fillHeader", 1.1, 3.0);
    c.t(
        26.0,
        y_panel + 17.0,
        &linea_prob,
        9.0,
        700,
        "textMain",
        "start",
        MONO,
    );
    c.t(
        26.0,
        y_panel + 34.0,
        &linea_mcs,
        8.3,
        400,
        "textSub",
        "start",
        MONO,
    );

    Ok((panel_w + 32.0, y_panel + panel_h + 14.0))
}

#[cfg(test)]
mod tests {
    use dibu_core::Registro;
    use serde_json::json;

    #[test]
    fn fta_calcula_mcs_y_probabilidad_tope() {
        let mut reg = Registro::new();
        crate::registrar(&mut reg);
        let b = json!({
            "type": "fault_tree",
            "title": "Falla de enfriamiento de reactor",
            "missionTime": 1000,
            "top": {
                "id": "TOP",
                "label": "Pérdida de enfriamiento",
                "gate": "OR",
                "children": [
                    {
                        "id": "G1",
                        "label": "Falla ambas bombas",
                        "gate": "AND",
                        "children": [
                            {"id": "B1", "label": "Bomba P-101A", "lambda": 1e-4},
                            {"id": "B2", "label": "Bomba P-101B", "lambda": 1e-4}
                        ]
                    },
                    {"id": "V1", "label": "Válvula bloqueada", "p": 0.01}
                ]
            }
        });
        let svg = reg.renderizar(b.as_object().unwrap(), true).unwrap();
        assert!(svg.contains("{B1, B2}") && svg.contains("{V1}"));
        assert!(svg.contains("Conjuntos mínimos de corte (2)"));
        assert!(svg.contains("P(Evento Tope)"));
    }

    #[test]
    fn fta_soporta_compuerta_k_de_n_y_modo_eta() {
        let mut reg = Registro::new();
        crate::registrar(&mut reg);
        let kofn = json!({
            "type": "fault_tree",
            "top": {
                "id": "T",
                "label": "Disparo 2oo3",
                "gate": "2oo3",
                "children": [
                    {"id": "S1", "label": "Sensor 1", "p": 0.1},
                    {"id": "S2", "label": "Sensor 2", "p": 0.1},
                    {"id": "S3", "label": "Sensor 3", "p": 0.1}
                ]
            }
        });
        let svg = reg.renderizar(kofn.as_object().unwrap(), true).unwrap();
        assert!(svg.contains("Conjuntos mínimos de corte (3)"));
        assert!(svg.contains("0.028")); // 3*0.1^2*0.9 + 0.1^3 = 0.028

        let eta = json!({
            "type": "fault_tree",
            "title": "Fuga de gas — Árbol de Eventos",
            "initiating": {"label": "Fuga cañería", "freq": 0.01},
            "barriers": [
                {"label": "Detector F&G", "pFail": 0.05},
                {"label": "Cierre ESD", "pFail": 0.02}
            ],
            "consequences": ["Fuga controlada", "Fuga menor", "Fuga mayor", "Incendio"]
        });
        let svg_eta = reg.renderizar(eta.as_object().unwrap(), true).unwrap();
        assert!(svg_eta.contains("Fuga controlada") && svg_eta.contains("Incendio"));
    }
}
