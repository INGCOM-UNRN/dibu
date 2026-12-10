//! Árbol de ataque (`attack_tree`): nodos objetivo con compuertas AND/OR, hojas con costo y/o
//! probabilidad, cálculo automático de la ruta crítica de ataque (mínimo costo o máxima
//! probabilidad) y resaltado visual.

use crate::math::numero;
use dibu_core::lectura::texto_opt;
use dibu_core::{
    bool_opt, encabezado, valor_str, Bloque, ErrorDiagrama, Lienzo, Punto, MONO, SANS,
};
use serde_json::Value;

fn err(msg: impl Into<String>) -> ErrorDiagrama {
    ErrorDiagrama::new(format!("attack_tree: {}", msg.into()))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Modo {
    Costo,
    Prob,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Gate {
    And,
    Or,
}

struct NodoAtk {
    id: String,
    label: String,
    gate: Option<Gate>,
    costo: Option<f64>,
    prob: Option<f64>,
    mitigado: bool,
    en_ruta_critica: bool,
    hijos: Vec<NodoAtk>,
    x: f64,
    y: f64,
    sub_w: f64,
    ancho: f64,
}

fn parse_nodo(v: &Value, contador: &mut usize, donde: &str) -> Result<NodoAtk, ErrorDiagrama> {
    let Some(m) = v.as_object() else {
        return Err(err(format!("{donde}: se espera un objeto")));
    };
    *contador += 1;
    let id_r = texto_opt(m, "id");
    let lab_r = texto_opt(m, "label");
    let id = if !id_r.is_empty() {
        id_r
    } else if !lab_r.is_empty() {
        lab_r.clone()
    } else {
        format!("A{}", *contador)
    };
    let label = if lab_r.is_empty() { id.clone() } else { lab_r };
    let mitigado = bool_opt(m, "mitigated", false);

    if let Some(arr) = m.get("children").and_then(Value::as_array) {
        if arr.is_empty() {
            return Err(err(format!("{donde}: children no puede estar vacío")));
        }
        let g = match texto_opt(m, "gate").to_ascii_uppercase().as_str() {
            "AND" => Gate::And,
            "" | "OR" => Gate::Or,
            otro => return Err(err(format!("{donde}.gate: {otro:?} (valen AND u OR)"))),
        };
        let mut hijos = Vec::with_capacity(arr.len());
        for (i, ch) in arr.iter().enumerate() {
            hijos.push(parse_nodo(ch, contador, &format!("{donde}.children[{i}]"))?);
        }
        Ok(NodoAtk {
            id,
            label,
            gate: Some(g),
            costo: None,
            prob: None,
            mitigado,
            en_ruta_critica: false,
            hijos,
            x: 0.0,
            y: 0.0,
            sub_w: 0.0,
            ancho: 0.0,
        })
    } else {
        let costo = m
            .get("cost")
            .filter(|v| !v.is_null())
            .map(|v| numero(v, &format!("{donde}.cost")))
            .transpose()?;
        let prob = m
            .get("prob")
            .or_else(|| m.get("p"))
            .or_else(|| m.get("likelihood"))
            .filter(|v| !v.is_null())
            .map(|v| numero(v, &format!("{donde}.prob")))
            .transpose()?;
        if let Some(p) = prob {
            if !(0.0..=1.0).contains(&p) {
                return Err(err(format!("{donde}.prob fuera de [0, 1] ({p})")));
            }
        }
        Ok(NodoAtk {
            id,
            label,
            gate: None,
            costo,
            prob,
            mitigado,
            en_ruta_critica: false,
            hijos: Vec::new(),
            x: 0.0,
            y: 0.0,
            sub_w: 0.0,
            ancho: 0.0,
        })
    }
}

/// Evalúa costo mínimo y probabilidad máxima de abajo hacia arriba.
fn evaluar(n: &mut NodoAtk) {
    if n.hijos.is_empty() {
        return;
    }
    for h in &mut n.hijos {
        evaluar(h);
    }
    let activos: Vec<&NodoAtk> = n.hijos.iter().filter(|h| !h.mitigado).collect();
    if activos.is_empty() {
        n.mitigado = true;
        return;
    }
    match n.gate.unwrap_or(Gate::Or) {
        Gate::Or => {
            n.costo = activos.iter().filter_map(|h| h.costo).reduce(f64::min);
            n.prob = activos.iter().filter_map(|h| h.prob).reduce(f64::max);
        }
        Gate::And => {
            if activos.len() < n.hijos.len() {
                // Si una rama obligatoria está mitigada, la compuerta AND queda mitigada.
                n.mitigado = true;
                return;
            }
            if activos.iter().all(|h| h.costo.is_some()) {
                n.costo = Some(activos.iter().filter_map(|h| h.costo).sum());
            }
            if activos.iter().all(|h| h.prob.is_some()) {
                n.prob = Some(activos.iter().filter_map(|h| h.prob).product());
            }
        }
    }
}

/// Marca la ruta crítica (mínimo costo si `modo == Costo`, máxima probabilidad si `modo == Prob`).
fn marcar_critica(n: &mut NodoAtk, modo: Modo, hojas_criticas: &mut Vec<String>) {
    if n.mitigado {
        return;
    }
    n.en_ruta_critica = true;
    if n.hijos.is_empty() {
        hojas_criticas.push(n.id.clone());
        return;
    }
    match n.gate.unwrap_or(Gate::Or) {
        Gate::And => {
            for h in &mut n.hijos {
                marcar_critica(h, modo, hojas_criticas);
            }
        }
        Gate::Or => {
            let mut mejor: Option<usize> = None;
            for (i, h) in n.hijos.iter().enumerate() {
                if h.mitigado {
                    continue;
                }
                let es_mejor = match (modo, mejor) {
                    (_, None) => true,
                    (Modo::Costo, Some(m)) => {
                        h.costo.unwrap_or(f64::INFINITY) < n.hijos[m].costo.unwrap_or(f64::INFINITY)
                    }
                    (Modo::Prob, Some(m)) => {
                        h.prob.unwrap_or(-1.0) > n.hijos[m].prob.unwrap_or(-1.0)
                    }
                };
                if es_mejor {
                    mejor = Some(i);
                }
            }
            if let Some(idx) = mejor {
                marcar_critica(&mut n.hijos[idx], modo, hojas_criticas);
            }
        }
    }
}

const BOX_W: f64 = 122.0;
const BOX_H: f64 = 38.0;
const SEP_X: f64 = 20.0;
const LEVEL_H: f64 = 84.0;

impl NodoAtk {
    fn ajustar_anchos(&mut self, tip: &dibu_core::Tipografia) {
        self.ancho = (tip.ancho_texto(&self.label, 8.5) + 20.0).max(BOX_W);
        for h in &mut self.hijos {
            h.ajustar_anchos(tip);
        }
    }
}

impl dibu_core::arbol::NodoJerarquico for NodoAtk {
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

fn fmt_metrica(costo: Option<f64>, prob: Option<f64>, mitigado: bool) -> String {
    if mitigado {
        return "MITIGADO".into();
    }
    let mut partes = Vec::new();
    if let Some(c) = costo {
        if (c - c.round()).abs() < 1e-6 {
            partes.push(format!("${:.0}", c));
        } else {
            partes.push(format!("${c:.1}"));
        }
    }
    if let Some(p) = prob {
        partes.push(format!("p={p:.2}"));
    }
    partes.join(" · ")
}

fn dibujar(c: &mut Lienzo, n: &NodoAtk, es_raiz: bool, blank: bool, max_y: &mut f64) {
    let w = (c.ancho_texto(&n.label, 8.5) + 20.0).max(BOX_W);
    let bx = n.x - w / 2.0;
    let by = n.y;
    let fill = if n.mitigado {
        "background"
    } else if n.en_ruta_critica {
        "fillHeader"
    } else {
        "fillCell"
    };
    let grosor = if n.en_ruta_critica { 2.1 } else { 1.2 };
    let dash = if n.mitigado {
        " stroke-dasharray=\"4 3\""
    } else {
        ""
    };
    let fill_col = match fill {
        "fillHeader" => &c.pal.fill_header,
        "fillCell" => &c.pal.fill_cell,
        _ => &c.pal.background,
    };
    let stroke_col = if n.en_ruta_critica {
        &c.pal.accent_primary
    } else {
        &c.pal.stroke_main
    };
    c.add(format!(
        r#"<rect x="{bx:.1}" y="{by:.1}" width="{w:.1}" height="{BOX_H:.1}" rx="4" fill="{fill_col}" stroke="{stroke_col}" stroke-width="{grosor}"{dash}/>"#
    ));
    c.t(
        n.x,
        by + 15.0,
        &n.label,
        8.5,
        700,
        "textMain",
        "middle",
        SANS,
    );
    let met = fmt_metrica(n.costo, n.prob, n.mitigado);
    if blank && es_raiz {
        c.vacio(n.x - 28.0, n.x + 28.0, by + 30.0);
    } else if !met.is_empty() {
        c.t(n.x, by + 30.0, &met, 7.8, 600, "textSub", "middle", MONO);
    }

    if let Some(gate) = n.gate {
        let y_mid = by + BOX_H + 22.0;
        let g_txt = if gate == Gate::And { "AND" } else { "OR" };
        // Etiqueta de compuerta en píldora bajo el nodo padre.
        let pw = 28.0;
        c.r(
            n.x - pw / 2.0,
            by + BOX_H + 4.0,
            pw,
            14.0,
            "fillCell",
            1.0,
            7.0,
        );
        c.t(
            n.x,
            by + BOX_H + 14.0,
            g_txt,
            7.2,
            700,
            "textMain",
            "middle",
            MONO,
        );
        for h in &n.hijos {
            let col = if n.en_ruta_critica && h.en_ruta_critica {
                "accentPrimary"
            } else {
                "strokeSub"
            };
            let sw = if n.en_ruta_critica && h.en_ruta_critica {
                2.0
            } else {
                1.2
            };
            c.linea(n.x, by + BOX_H + 18.0, n.x, y_mid, col, sw, None, "");
            c.linea(n.x, y_mid, h.x, y_mid, col, sw, None, "");
            c.linea(h.x, y_mid, h.x, h.y, col, sw, None, "");
            dibujar(c, h, false, blank, max_y);
        }
    }
    *max_y = max_y.max(by + BOX_H + 10.0);
}

pub fn render_attack_tree(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let root_v = b
        .get("root")
        .or_else(|| b.get("goal"))
        .ok_or_else(|| err("falta 'root' (o 'goal')"))?;
    let mut contador = 0usize;
    let mut raiz = parse_nodo(root_v, &mut contador, "root")?;
    evaluar(&mut raiz);

    let modo = match b.get("optimize").map(valor_str).as_deref() {
        Some("prob") | Some("probability") | Some("likelihood") => Modo::Prob,
        Some("cost") => Modo::Costo,
        None => {
            if raiz.costo.is_some() {
                Modo::Costo
            } else {
                Modo::Prob
            }
        }
        Some(otro) => return Err(err(format!("optimize: {otro:?} (valen cost o prob)"))),
    };

    let mut hojas_criticas = Vec::new();
    marcar_critica(&mut raiz, modo, &mut hojas_criticas);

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

    let mut max_y = top + 70.0;
    dibujar(c, &raiz, true, blank, &mut max_y);

    let y_panel = max_y + 12.0;
    let criterio = if modo == Modo::Costo {
        "mínimo costo"
    } else {
        "máxima probabilidad"
    };
    let resumen = if blank {
        format!("Ruta crítica ({criterio}): ________________")
    } else if raiz.mitigado {
        "Objetivo mitigado (no existe ruta de ataque activa)".into()
    } else {
        let met = fmt_metrica(raiz.costo, raiz.prob, false);
        format!(
            "Ruta crítica ({criterio}): {}   [{}]",
            hojas_criticas.join(" + "),
            met
        )
    };
    let panel_w = ancho_arbol.max(c.ancho_texto(&resumen, 8.8) + 24.0);
    let panel_h = 28.0;
    c.r(16.0, y_panel, panel_w, panel_h, "fillHeader", 1.1, 3.0);
    c.t(
        26.0,
        y_panel + 18.0,
        &resumen,
        8.8,
        700,
        "textMain",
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
    fn attack_tree_calcula_ruta_critica_por_costo_y_mitigacion() {
        let mut reg = Registro::new();
        crate::registrar(&mut reg);
        let b = json!({
            "type": "attack_tree",
            "title": "Comprometer PLC de Seguridad",
            "root": {
                "id": "G0",
                "label": "Alterar lógica PLC",
                "gate": "OR",
                "children": [
                    {
                        "id": "G1",
                        "label": "Acceso remoto IT→OT",
                        "gate": "AND",
                        "children": [
                            {"id": "A1", "label": "Phishing corporativo", "cost": 500, "prob": 0.4},
                            {"id": "A2", "label": "Pivote por DMZ", "cost": 3000, "prob": 0.2}
                        ]
                    },
                    {"id": "A3", "label": "USB en estación ingeniería", "cost": 1200, "prob": 0.3}
                ]
            }
        });
        let svg = reg.renderizar(b.as_object().unwrap(), true).unwrap();
        // Ruta más barata: A3 ($1200) vs A1+A2 ($3500).
        assert!(svg.contains("Ruta crítica (mínimo costo): A3"));
        assert!(svg.contains("$1200"));
    }
}
