use super::*;

// --- Ácido-base: titulaciones y fracciones de especies ---------------------------------------------------

pub fn fracciones(h: f64, kas: &[f64]) -> Vec<f64> {
    let n = kas.len();
    let mut terminos = Vec::with_capacity(n + 1);
    let mut producto = 1.0_f64;
    for j in 0..=n {
        if j > 0 {
            producto *= kas[j - 1];
        }
        terminos.push(h.powi((n - j) as i32) * producto);
    }
    let total: f64 = terminos.iter().sum();
    if total == 0.0 || !total.is_finite() {
        return vec![0.0; n + 1];
    }
    terminos.into_iter().map(|t| t / total).collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct Analito {
    pub tipo: String,
    pub conc: f64,
    pub volumen: f64,
    pub pkas: Vec<f64>,
    pub carga: i32,
}

impl Analito {
    pub fn es_acido(&self) -> bool {
        self.tipo == "strong_acid" || self.tipo == "weak_acid"
    }

    pub fn equivalentes(&self) -> usize {
        if self.tipo.starts_with("weak") {
            self.pkas.len()
        } else {
            1
        }
    }

    pub fn z0(&self) -> i32 {
        if self.tipo == "weak_acid" {
            self.carga
        } else {
            self.carga
                .saturating_add(i32::try_from(self.pkas.len()).unwrap_or(i32::MAX))
        }
    }

    pub(super) fn z0_i64(&self) -> i64 {
        if self.tipo == "weak_acid" {
            i64::from(self.carga)
        } else {
            i64::from(self.carga) + self.pkas.len() as i64
        }
    }
}

pub fn analito(dato: Option<&Value>) -> Result<Analito, ErrorQuimica> {
    let Some(Value::Object(map)) = dato else {
        return Err(ErrorQuimica(
            "titration: 'analyte' es {kind, conc, volume, pKa}".to_string(),
        ));
    };
    let tipo = match map.get("kind") {
        None | Some(Value::Null) => "weak_acid".to_string(),
        Some(v) => val_a_texto_raw(v),
    };
    if !matches!(
        tipo.as_str(),
        "strong_acid" | "strong_base" | "weak_acid" | "weak_base"
    ) {
        return Err(ErrorQuimica(format!(
            "analyte.kind: '{tipo}' (vale strong_acid, strong_base, weak_acid o weak_base)"
        )));
    }
    let def_conc = serde_json::json!(0.1);
    let def_vol = serde_json::json!(25.0);
    let conc = num(
        map.get("conc")
            .filter(|v| !v.is_null())
            .unwrap_or(&def_conc),
        "analyte.conc",
        true,
        None,
    )?;
    let volumen = num(
        map.get("volume")
            .filter(|v| !v.is_null())
            .unwrap_or(&def_vol),
        "analyte.volume",
        true,
        None,
    )?;
    let mut pkas: Vec<f64> = Vec::new();
    if tipo.starts_with("weak") {
        const MAX_PKA: usize = 20;
        if tipo == "weak_base" && map.contains_key("pKb") {
            let lista_pkb = lista(map.get("pKb"));
            if lista_pkb.len() > MAX_PKA {
                return Err(ErrorQuimica(format!(
                    "analyte: como máximo se admiten {MAX_PKA} valores de pKb"
                )));
            }
            for p in lista_pkb {
                pkas.push(14.0 - num(p, "analyte.pKb", false, None)?);
            }
        } else {
            let lista_pka = lista(map.get("pKa"));
            if lista_pka.len() > MAX_PKA {
                return Err(ErrorQuimica(format!(
                    "analyte: como máximo se admiten {MAX_PKA} valores de pKa"
                )));
            }
            for p in lista_pka {
                pkas.push(num(p, "analyte.pKa", false, None)?);
            }
        }
        if pkas.is_empty() {
            return Err(ErrorQuimica(format!(
                "analyte: un {tipo} necesita pKa (o pKb)"
            )));
        }
        pkas.sort_by(|a, b| a.total_cmp(b));
    }
    let carga = match map.get("charge") {
        None | Some(Value::Null) => 0,
        Some(v) => entero_val(v, "analyte.charge")?,
    };
    Ok(Analito {
        tipo,
        conc,
        volumen,
        pkas,
        carga,
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct Titulacion {
    pub analito: Analito,
    pub titulante: f64,
    pub vmax: f64,
    pub volumenes: Vec<f64>,
    pub phs: Vec<f64>,
    pub equivalencias: Vec<(f64, f64)>,
    pub semi: Vec<(f64, f64, f64)>,
}

impl Titulacion {
    pub fn ph_inicial(&self) -> f64 {
        self.phs.first().copied().unwrap_or(7.0)
    }
}

/// Calcula `Σ (z0 - j) * α_j(h)` sin alocar vectores intermedios.
fn carga_fracciones(h: f64, kas: &[f64], z0: i64) -> f64 {
    let n = kas.len();
    let mut producto = 1.0_f64;
    let mut total = 0.0_f64;
    let mut num = 0.0_f64;
    for j in 0..=n {
        if j > 0 {
            producto *= kas[j - 1];
        }
        let t = h.powi((n - j) as i32) * producto;
        total += t;
        num += ((z0 - j as i64) as f64) * t;
    }
    if total == 0.0 || !total.is_finite() {
        0.0
    } else {
        num / total
    }
}

fn ph_de_con(a: &Analito, kas: &[f64], ct: f64, vt: f64, prev_log_h: Option<f64>) -> f64 {
    let v = a.volumen + vt;
    let c_sist = a.conc * a.volumen / v;
    let c_tit = ct * vt / v;
    let mut fijo = if a.es_acido() { c_tit } else { -c_tit };
    if a.tipo == "strong_acid" {
        fijo -= c_sist;
    } else if a.tipo == "strong_base" {
        fijo += c_sist;
    } else {
        let agregada = if a.tipo == "weak_base" {
            i64::from(a.carga)
        } else {
            a.z0_i64()
        };
        fijo -= (agregada as f64) * c_sist;
    }

    let z0 = a.z0_i64();
    let balance = |log_h: f64| -> f64 {
        let h = (log_h * std::f64::consts::LN_10).exp();
        let mut carga = h - KW / h + fijo;
        if !kas.is_empty() {
            carga += c_sist * carga_fracciones(h, kas, z0);
        }
        carga
    };

    // Bracketing adaptativo alrededor del paso anterior aprovechando la monotonía de pH(V).
    let (mut lo, mut hi) = (-15.5_f64, 1.5_f64);
    let mut flo;
    if let Some(prev) = prev_log_h {
        let p = prev.clamp(-15.5, 1.5);
        if a.es_acido() {
            // Al agregar base, pH sube => log_h baja (<= prev).
            let cand_lo = (p - 0.25).max(-15.5);
            let f_lo = balance(cand_lo);
            let f_hi = balance(p);
            if (f_lo > 0.0) != (f_hi > 0.0) {
                lo = cand_lo;
                hi = p;
                flo = f_lo;
            } else {
                hi = p;
                flo = balance(lo);
            }
        } else {
            // Al agregar ácido, pH baja => log_h sube (>= prev).
            let cand_hi = (p + 0.25).min(1.5);
            let f_lo = balance(p);
            let f_hi = balance(cand_hi);
            if (f_lo > 0.0) != (f_hi > 0.0) {
                lo = p;
                hi = cand_hi;
                flo = f_lo;
            } else {
                lo = p;
                flo = f_lo;
            }
        }
    } else {
        flo = balance(lo);
    }

    for _ in 0..200 {
        let medio = (lo + hi) * 0.5;
        let fm = balance(medio);
        if (fm > 0.0) == (flo > 0.0) {
            lo = medio;
            flo = fm;
        } else {
            hi = medio;
        }
        if hi - lo < 1e-10 {
            break;
        }
    }
    -(lo + hi) * 0.5
}

pub fn ph_de(a: &Analito, ct: f64, vt: f64) -> f64 {
    let kas: Vec<f64> = a.pkas.iter().map(|&p| 10_f64.powf(-p)).collect();
    ph_de_con(a, &kas, ct, vt, None)
}

pub fn titulacion(
    dato_analito: Option<&Value>,
    conc_titulante: &Value,
    vmax: Option<&Value>,
    puntos: usize,
) -> Result<Titulacion, ErrorQuimica> {
    let a = analito(dato_analito)?;
    let ct = num(conc_titulante, "titrant.conc", true, None)?;
    let veq = a.conc * a.volumen / ct;
    let vmax_val = match vmax {
        Some(v) if !v.is_null() => num(v, "vMax", true, None)?,
        _ => veq * (a.equivalentes() as f64 + 0.6),
    };
    let kas: Vec<f64> = a.pkas.iter().map(|&p| 10_f64.powf(-p)).collect();
    let n_pts = puntos.max(1);
    let volumenes: Vec<f64> = (0..=n_pts)
        .map(|i| vmax_val * i as f64 / n_pts as f64)
        .collect();
    let mut phs = Vec::with_capacity(volumenes.len());
    let mut prev_log_h: Option<f64> = None;
    for &v in &volumenes {
        let ph = ph_de_con(&a, &kas, ct, v, prev_log_h);
        prev_log_h = Some(-ph);
        phs.push(ph);
    }
    let mut equivalencias = Vec::new();
    for k in 1..=a.equivalentes() {
        let v = k as f64 * veq;
        if v > vmax_val {
            break;
        }
        let antes = ph_de_con(&a, &kas, ct, v * 0.97, None);
        let despues = ph_de_con(&a, &kas, ct, v * 1.03, None);
        if (despues - antes).abs() >= 1.0 {
            equivalencias.push((v, ph_de_con(&a, &kas, ct, v, None)));
        }
    }
    let mut semi = Vec::new();
    if a.tipo.starts_with("weak") {
        let pkas: Vec<f64> = if a.es_acido() {
            a.pkas.clone()
        } else {
            a.pkas.iter().copied().rev().collect()
        };
        for (k, pka) in pkas.into_iter().enumerate() {
            let v = (k as f64 + 0.5) * veq;
            if v <= vmax_val {
                semi.push((v, ph_de_con(&a, &kas, ct, v, None), pka));
            }
        }
    }
    Ok(Titulacion {
        analito: a,
        titulante: ct,
        vmax: vmax_val,
        volumenes,
        phs,
        equivalencias,
        semi,
    })
}

// --- Cinética ------------------------------------------------------------------------------------------

pub fn concentracion(orden: i32, k: f64, a0: f64, t: f64) -> Result<f64, ErrorQuimica> {
    match orden {
        0 => Ok((a0 - k * t).max(0.0)),
        1 => Ok(a0 * (-k * t).exp()),
        2 => Ok(a0 / (1.0 + a0 * k * t)),
        _ => Err(ErrorQuimica(format!(
            "kinetics: orden {orden} (vale 0, 1 o 2)"
        ))),
    }
}

pub fn vida_media(orden: i32, k: f64, a0: f64) -> Result<f64, ErrorQuimica> {
    match orden {
        0 => Ok(a0 / (2.0 * k)),
        1 => Ok(2.0_f64.ln() / k),
        2 => Ok(1.0 / (k * a0)),
        _ => Err(ErrorQuimica(format!(
            "kinetics: orden {orden} (vale 0, 1 o 2)"
        ))),
    }
}

/// `A → B → C`.
pub fn consecutiva(k1: f64, k2: f64, a0: f64, t: f64) -> (f64, f64, f64) {
    let a = a0 * (-k1 * t).exp();
    let b = if (k1 - k2).abs() < 1e-12 {
        a0 * k1 * t * (-k1 * t).exp()
    } else {
        a0 * k1 / (k2 - k1) * ((-k1 * t).exp() - (-k2 * t).exp())
    };
    (a, b, a0 - a - b)
}

pub fn t_maximo_intermediario(k1: f64, k2: f64) -> f64 {
    if (k1 - k2).abs() < 1e-12 {
        1.0 / k1
    } else {
        (k2 / k1).ln() / (k2 - k1)
    }
}

/// `A ⇌ B`, empezando con A puro.
pub fn reversible(kf: f64, kb: f64, a0: f64, t: f64) -> (f64, f64) {
    let s = kf + kb;
    let a = a0 * (kb + kf * (-s * t).exp()) / s;
    (a, a0 - a)
}

// --- Diagramas de fases ----------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy)]
pub struct SustanciaFases {
    pub nombre: &'static str,
    pub triple: (f64, f64),
    pub critico: (f64, f64),
    pub pendiente_fusion: f64,
    pub normal_melting: Option<f64>,
    pub normal_boiling: Option<f64>,
    pub normal_sublimation: Option<f64>,
}

pub fn sustancia_fases(nombre: &str) -> Option<SustanciaFases> {
    match nombre {
        "water" => Some(SustanciaFases {
            nombre: "H2O",
            triple: (273.16, 0.00604),
            critico: (647.1, 217.7),
            pendiente_fusion: -134.0,
            normal_melting: Some(273.15),
            normal_boiling: Some(373.15),
            normal_sublimation: None,
        }),
        "co2" => Some(SustanciaFases {
            nombre: "CO2",
            triple: (216.55, 5.11),
            critico: (304.13, 72.8),
            pendiente_fusion: 40.0,
            normal_melting: None,
            normal_boiling: None,
            normal_sublimation: Some(194.65),
        }),
        _ => None,
    }
}

pub(super) fn interpolar_cc(anclas: &[(f64, f64)], t: f64) -> f64 {
    if anclas.len() < 2 {
        return anclas.first().map_or(1.0, |a| a.1);
    }
    let mut ord = anclas.to_vec();
    ord.sort_by(|a, b| a.0.total_cmp(&b.0));
    let ultimo = ord[ord.len() - 1];
    for w in ord.windows(2) {
        let (t0, p0) = w[0];
        let (t1, p1) = w[1];
        if t <= t1 || (t1, p1) == ultimo {
            let b = (p1 / p0).ln() / (1.0 / t0 - 1.0 / t1);
            return (p0.ln() - b * (1.0 / t - 1.0 / t0)).exp();
        }
    }
    ultimo.1
}

pub(super) fn t_de_p_cc(anclas: &[(f64, f64)], p: f64) -> f64 {
    if anclas.len() < 2 {
        return anclas.first().map_or(0.0, |a| a.0);
    }
    let mut ord = anclas.to_vec();
    ord.sort_by(|a, b| a.0.total_cmp(&b.0));
    let ultimo = ord[ord.len() - 1];
    for w in ord.windows(2) {
        let (t0, p0) = w[0];
        let (t1, p1) = w[1];
        if p <= p1 || (t1, p1) == ultimo {
            let b = (p1 / p0).ln() / (1.0 / t0 - 1.0 / t1);
            return 1.0 / (1.0 / t0 - (p / p0).ln() / b);
        }
    }
    ultimo.0
}

#[derive(Debug, Clone, PartialEq)]
pub struct Fases {
    pub nombre: String,
    pub triple: (f64, f64),
    pub critico: (f64, f64),
    pub pendiente_fusion: f64,
    pub anclas_vap: Vec<(f64, f64)>,
    pub anclas_sub: Vec<(f64, f64)>,
    pub normales: BTreeMap<String, f64>,
}

impl Fases {
    pub fn p_vapor(&self, t: f64) -> f64 {
        interpolar_cc(&self.anclas_vap, t)
    }

    pub fn p_sublimacion(&self, t: f64) -> f64 {
        interpolar_cc(&self.anclas_sub, t)
    }

    pub fn t_fusion(&self, p: f64) -> f64 {
        self.triple.0 + (p - self.triple.1) / self.pendiente_fusion
    }

    pub fn t_de_p(&self, p: f64) -> (&'static str, f64) {
        if p < self.triple.1 {
            ("sublimación", t_de_p_cc(&self.anclas_sub, p))
        } else {
            ("ebullición", t_de_p_cc(&self.anclas_vap, p))
        }
    }
}

pub(super) fn par_nums(v: &Value) -> Option<(f64, f64)> {
    let arr = v.as_array()?;
    if arr.len() != 2 {
        return None;
    }
    let a = num(&arr[0], "par[0]", false, None).ok()?;
    let b = num(&arr[1], "par[1]", false, None).ok()?;
    Some((a, b))
}

pub fn fases(dato: &Bloque) -> Result<Fases, ErrorQuimica> {
    let sub_opt = dato.get("substance").filter(|v| !v.is_null());
    let base = match sub_opt {
        Some(v) if es_truthy(v) => {
            let clave = val_a_texto_raw(v).to_lowercase();
            let s = sustancia_fases(&clave).ok_or_else(|| {
                ErrorQuimica(format!(
                    "phase_diagram: sustancia '{}' (valen water, co2; si no, triple y critical)",
                    val_a_texto_raw(v)
                ))
            })?;
            Some(s)
        }
        _ => None,
    };

    let triple = match dato.get("triple").filter(|v| !v.is_null()) {
        Some(v) => par_nums(v),
        None => base.map(|b| b.triple),
    }
    .ok_or_else(|| {
        ErrorQuimica(
            "phase_diagram: faltan triple: [T, P] y critical: [T, P] (o substance)".to_string(),
        )
    })?;

    let critico = match dato.get("critical").filter(|v| !v.is_null()) {
        Some(v) => par_nums(v),
        None => base.map(|b| b.critico),
    }
    .ok_or_else(|| {
        ErrorQuimica(
            "phase_diagram: faltan triple: [T, P] y critical: [T, P] (o substance)".to_string(),
        )
    })?;

    let (tt, pt) = triple;
    let (tc, pc) = critico;
    if !(0.0 < tt && tt < tc && 0.0 < pt && pt < pc) {
        return Err(ErrorQuimica(
            "phase_diagram: el punto crítico tiene que estar arriba y a la derecha del triple"
                .to_string(),
        ));
    }

    let pendiente = match dato.get("meltingSlope").filter(|v| !v.is_null()) {
        Some(v) => num(v, "meltingSlope", false, None)?,
        None => base.map_or(50.0, |b| b.pendiente_fusion),
    };
    if pendiente == 0.0 {
        return Err(ErrorQuimica(
            "phase_diagram: meltingSlope no puede ser 0".to_string(),
        ));
    }

    let mut normales: BTreeMap<String, f64> = BTreeMap::new();
    if let Some(b) = base {
        if let Some(v) = b.normal_melting {
            normales.insert("normalMelting".to_string(), v);
        }
        if let Some(v) = b.normal_boiling {
            normales.insert("normalBoiling".to_string(), v);
        }
        if let Some(v) = b.normal_sublimation {
            normales.insert("normalSublimation".to_string(), v);
        }
    }
    for k in ["normalMelting", "normalBoiling", "normalSublimation"] {
        if let Some(v) = dato.get(k).filter(|v| !v.is_null()) {
            normales.insert(k.to_string(), num(v, k, false, None)?);
        }
    }

    let mut vap = vec![(tt, pt), (tc, pc)];
    if let Some(&tb_norm) = normales.get("normalBoiling") {
        if pt < 1.0 && 1.0 < pc {
            vap.push((tb_norm, 1.0));
        }
    }
    let b_vap = (pc / pt).ln() / (1.0 / tt - 1.0 / tc);
    let sub = if let Some(&tsub) = normales.get("normalSublimation").filter(|_| pt > 1.0) {
        vec![(tsub, 1.0), (tt, pt)]
    } else {
        let ratio = match dato.get("sublimationRatio").filter(|v| !v.is_null()) {
            Some(v) => num(v, "sublimationRatio", false, None)?,
            None => 1.3,
        };
        let b_sub = b_vap * ratio;
        let t_bajo = tt * 0.8;
        vec![
            (t_bajo, pt * (-b_sub * (1.0 / t_bajo - 1.0 / tt)).exp()),
            (tt, pt),
        ]
    };

    let nombre = match dato.get("name").filter(|v| !v.is_null()) {
        Some(v) => val_a_texto_raw(v),
        None => base.map_or_else(String::new, |b| b.nombre.to_string()),
    };

    Ok(Fases {
        nombre,
        triple: (tt, pt),
        critico: (tc, pc),
        pendiente_fusion: pendiente,
        anclas_vap: vap,
        anclas_sub: sub,
        normales,
    })
}

// --- Curva de calentamiento -------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy)]
pub struct DatosCalentamiento {
    pub nombre: &'static str,
    pub cp_solid: f64,
    pub cp_liquid: f64,
    pub cp_gas: f64,
    pub melting: f64,
    pub boiling: f64,
    pub h_fusion: f64,
    pub h_vaporization: f64,
}

pub fn sustancia_calentamiento(nombre: &str) -> Option<DatosCalentamiento> {
    if nombre.eq_ignore_ascii_case("water") {
        Some(DatosCalentamiento {
            nombre: "H2O",
            cp_solid: 2.09,
            cp_liquid: 4.18,
            cp_gas: 2.01,
            melting: 0.0,
            boiling: 100.0,
            h_fusion: 334.0,
            h_vaporization: 2257.0,
        })
    } else {
        None
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tramo {
    pub fase: &'static str,
    pub q0: f64,
    pub q1: f64,
    pub t0: f64,
    pub t1: f64,
}

impl Tramo {
    pub fn q(&self) -> f64 {
        self.q1 - self.q0
    }
}

pub(super) fn leer_campo_termico(
    dato: &Bloque,
    clave: &str,
    base_val: Option<f64>,
) -> Result<f64, ErrorQuimica> {
    match dato.get(clave).filter(|v| !v.is_null()) {
        Some(v) => num(v, clave, false, None).map_err(|_| {
            ErrorQuimica(
                "heating_curve: faltan datos (melting, boiling, cpSolid, cpLiquid, cpGas, hFusion, hVaporization) o substance".to_string(),
            )
        }),
        None => base_val.ok_or_else(|| {
            ErrorQuimica(
                "heating_curve: faltan datos (melting, boiling, cpSolid, cpLiquid, cpGas, hFusion, hVaporization) o substance".to_string(),
            )
        }),
    }
}

pub fn calentamiento(dato: &Bloque) -> Result<Vec<Tramo>, ErrorQuimica> {
    let sub_nombre = match dato.get("substance").filter(|v| !v.is_null()) {
        Some(v) => val_a_texto_raw(v).to_lowercase(),
        None => "water".to_string(),
    };
    let base = sustancia_calentamiento(&sub_nombre);

    let def_masa = serde_json::json!(100.0);
    let def_from = serde_json::json!(-20.0);
    let def_to = serde_json::json!(120.0);

    let masa = num(
        dato.get("mass")
            .filter(|v| !v.is_null())
            .unwrap_or(&def_masa),
        "mass (g)",
        true,
        None,
    )?;
    let t0 = num(
        dato.get("from")
            .filter(|v| !v.is_null())
            .unwrap_or(&def_from),
        "from (°C)",
        false,
        None,
    )?;
    let t1 = num(
        dato.get("to").filter(|v| !v.is_null()).unwrap_or(&def_to),
        "to (°C)",
        false,
        None,
    )?;

    let tm = leer_campo_termico(dato, "melting", base.map(|b| b.melting))?;
    let tb = leer_campo_termico(dato, "boiling", base.map(|b| b.boiling))?;
    let cps = leer_campo_termico(dato, "cpSolid", base.map(|b| b.cp_solid))?;
    let cpl = leer_campo_termico(dato, "cpLiquid", base.map(|b| b.cp_liquid))?;
    let cpg = leer_campo_termico(dato, "cpGas", base.map(|b| b.cp_gas))?;
    let hf = leer_campo_termico(dato, "hFusion", base.map(|b| b.h_fusion))?;
    let hv = leer_campo_termico(dato, "hVaporization", base.map(|b| b.h_vaporization))?;

    if !(t0 < t1 && tm < tb) {
        return Err(ErrorQuimica(
            "heating_curve: tiene que ser from < to y melting < boiling".to_string(),
        ));
    }

    let mut tramos = Vec::new();
    let mut q = 0.0_f64;
    let mut t = t0;

    let calentar = |tramos: &mut Vec<Tramo>,
                    q: &mut f64,
                    t: &mut f64,
                    fase: &'static str,
                    hasta: f64,
                    cp: f64| {
        if hasta > *t {
            let dq = masa * cp * (hasta - *t) / 1000.0;
            tramos.push(Tramo {
                fase,
                q0: *q,
                q1: *q + dq,
                t0: *t,
                t1: hasta,
            });
            *q += dq;
            *t = hasta;
        }
    };

    let cambio =
        |tramos: &mut Vec<Tramo>, q: &mut f64, t_actual: f64, fase: &'static str, h: f64| {
            let dq = masa * h / 1000.0;
            tramos.push(Tramo {
                fase,
                q0: *q,
                q1: *q + dq,
                t0: t_actual,
                t1: t_actual,
            });
            *q += dq;
        };

    if t0 <= tm {
        calentar(&mut tramos, &mut q, &mut t, "sólido", tm.min(t1), cps);
        if t1 > tm {
            cambio(&mut tramos, &mut q, t, "fusión", hf);
        }
    }
    if t0 <= tb && t1 > tm {
        calentar(&mut tramos, &mut q, &mut t, "líquido", tb.min(t1), cpl);
        if t1 > tb {
            cambio(&mut tramos, &mut q, t, "vaporización", hv);
        }
    }
    if t1 > tb {
        calentar(&mut tramos, &mut q, &mut t, "gas", t1, cpg);
    }
    Ok(tramos)
}
