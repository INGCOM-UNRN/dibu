use super::*;

// --- 6. Espectros ----------------------------------------------------------------------------------------

pub(super) fn leer_picos<'a>(b: &'a Bloque, clave: &str) -> Result<Vec<&'a Bloque>, ErrorDiagrama> {
    let val = b
        .get(clave)
        .filter(|v| !v.is_null() && !matches!(v, Value::Array(a) if a.is_empty()))
        .or_else(|| {
            b.get("signals")
                .filter(|v| !v.is_null() && !matches!(v, Value::Array(a) if a.is_empty()))
        });
    let Some(Value::Array(arr)) = val else {
        return Err(ErrorDiagrama::new(format!(
            "spectrum: falta {clave} (una lista)"
        )));
    };
    if arr.is_empty() {
        return Err(ErrorDiagrama::new(format!(
            "spectrum: falta {clave} (una lista)"
        )));
    }
    let mut salida = Vec::with_capacity(arr.len());
    for (i, item) in arr.iter().enumerate() {
        let obj = item
            .as_object()
            .ok_or_else(|| ErrorDiagrama::new(format!("spectrum.{clave}[{i}]: un diccionario")))?;
        salida.push(obj);
    }
    Ok(salida)
}

pub(super) struct Rotulador {
    pub(super) y0: f64,
    pub(super) h: f64,
    pub(super) blanco: bool,
    pub(super) puestos: Vec<(f64, f64, f64)>,
}

impl Rotulador {
    pub(super) fn new(y0: f64, h: f64, blanco: bool) -> Self {
        Self {
            y0,
            h,
            blanco,
            puestos: Vec::new(),
        }
    }

    pub(super) fn rotular(&mut self, c: &mut Lienzo, x: f64, y_raw: f64, texto: &str, ancla: &str) {
        if texto.is_empty() || !x.is_finite() || !y_raw.is_finite() {
            return;
        }
        let ancho = if self.blanco {
            40.0
        } else {
            ancho_formula(texto, 9.0)
        };
        let mut y = y_raw.clamp(self.y0 + 10.0, self.y0 + self.h - 4.0);
        let mut iter = 0;
        while iter < 50
            && self.puestos.iter().any(|&(a, z, yy)| {
                a < x + ancho / 2.0 + 3.0 && x - ancho / 2.0 - 3.0 < z && (yy - y).abs() < 11.0
            })
        {
            y -= 12.0;
            iter += 1;
        }
        self.puestos.push((x - ancho / 2.0, x + ancho / 2.0, y));
        if self.blanco {
            caja_vacia(c, x, y - 4.0, 40.0, 13.0);
        } else {
            tq(c, x, y, texto, 9.0, 400, "textSub", ancla, SANS, true);
        }
    }
}

pub(super) fn render_spectrum(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let tipo = opt_texto(b, "kind").unwrap_or_else(|| "ir".to_string());
    let top = encabezado_q(c, b);
    let (x0, y0, w, h) = (58.0, top + 22.0, 480.0, 220.0);
    let blanco = booleano(b, "blankLabels", false);
    let mut rot = Rotulador::new(y0, h, blanco);

    match tipo.as_str() {
        "ir" => {
            let picos_raw = leer_picos(b, "peaks")?;
            let (r0, r1) = match b.get("range").filter(|v| !v.is_null()) {
                Some(v) => extraer_rango(v, "spectrum.range")?,
                None => (4000.0, 400.0),
            };
            if r0 == r1 {
                return Err(ErrorDiagrama::new(
                    "spectrum: range tiene que tener extremos distintos",
                ));
            }
            if !rango_ejes_valido(r0, r1) {
                return Err(ErrorDiagrama::new(
                    "spectrum: range inválido o fuera de rango finito",
                ));
            }
            struct PicoIr {
                pub(super) at: f64,
                pub(super) ancho: f64,
                pub(super) prof: f64,
                pub(super) label: String,
            }
            let mut picos = Vec::with_capacity(picos_raw.len());
            for (i, p) in picos_raw.iter().enumerate() {
                let at_val = p.get("at").ok_or_else(|| {
                    ErrorDiagrama::new(format!("spectrum.peaks[{i}]: falta 'at'"))
                })?;
                let at = num(at_val, &format!("spectrum.peaks[{i}].at"))?;
                let def_ancho = if booleano(p, "broad", false) {
                    120.0
                } else {
                    22.0
                };
                let ancho = opt_num(p, "width", &format!("spectrum.peaks[{i}].width"))?
                    .unwrap_or(def_ancho);
                if ancho <= 0.0 {
                    return Err(ErrorDiagrama::new(format!(
                        "spectrum.peaks[{i}].width: tiene que ser positivo"
                    )));
                }
                let prof =
                    opt_num(p, "depth", &format!("spectrum.peaks[{i}].depth"))?.unwrap_or(0.7);
                let label = p
                    .get("label")
                    .filter(|v| !v.is_null())
                    .map(valor_str)
                    .unwrap_or_default();
                picos.push(PicoIr {
                    at,
                    ancho,
                    prof,
                    label,
                });
            }

            let ejes = Ejes::dibujar(
                c,
                EjesConfig {
                    x0,
                    y0,
                    w,
                    h,
                    xr: (r0, r1),
                    yr: (0.0, 100.0),
                    xlabel: "número de onda (cm⁻¹)",
                    ylabel: "transmitancia (%)",
                    log: false,
                    grilla: true,
                    origen: false,
                    ypaso: Some(20.0),
                },
            );
            let transmitancia = |nu: f64| -> f64 {
                let mut total = 0.0;
                for p in &picos {
                    total += p.prof / (1.0 + ((nu - p.at) / (p.ancho / 2.0)).powi(2));
                }
                (100.0 * (1.0 - total.min(0.96)) - 4.0).max(2.0)
            };
            let pts: Vec<Punto> = (0..=900)
                .map(|i| {
                    let nu = r0 + (r1 - r0) * (i as f64 / 900.0);
                    (nu, transmitancia(nu))
                })
                .collect();
            curva_segura(c, &ejes, &pts, 0, 1.5, "strokeMain");
            for p in &picos {
                let px = ejes.px(p.at);
                let py = ejes.py(transmitancia(p.at));
                if px.is_finite() && py.is_finite() && px >= x0 - 2.0 && px <= x0 + w + 2.0 {
                    rot.rotular(c, px, py + 14.0, &p.label, "middle");
                }
            }
            Ok((x0 + w + 10.0, y0 + h + 40.0))
        }
        "nmr" | "c13" => {
            let es_nmr = tipo == "nmr";
            let picos_raw = leer_picos(b, "signals")?;
            let mhz = opt_num(b, "MHz", "spectrum.MHz")?.unwrap_or(400.0);
            if mhz <= 0.0 {
                return Err(ErrorDiagrama::new("spectrum: MHz tiene que ser positivo"));
            }
            let separacion = opt_num(b, "lineSpacing", "spectrum.lineSpacing")?.unwrap_or(5.0);
            if separacion < 0.0 {
                return Err(ErrorDiagrama::new(
                    "spectrum: lineSpacing no puede ser negativo",
                ));
            }

            struct Signal {
                pub(super) shift: f64,
                pub(super) intensity: f64,
                pub(super) vecinos: usize,
                pub(super) j_hz: f64,
                pub(super) integracion: f64,
                pub(super) label: String,
            }
            let mut signals = Vec::with_capacity(picos_raw.len());
            for (i, p) in picos_raw.iter().enumerate() {
                let shift_val = p.get("shift").ok_or_else(|| {
                    ErrorDiagrama::new(format!("spectrum.signals[{i}]: falta 'shift'"))
                })?;
                let shift = num(shift_val, &format!("spectrum.signals[{i}].shift"))?;
                let label = p
                    .get("label")
                    .filter(|v| !v.is_null())
                    .map(valor_str)
                    .unwrap_or_default();
                if !es_nmr {
                    let intensity =
                        opt_num(p, "intensity", &format!("spectrum.signals[{i}].intensity"))?
                            .unwrap_or(0.8);
                    if intensity < 0.0 {
                        return Err(ErrorDiagrama::new(format!(
                            "spectrum.signals[{i}].intensity: no puede ser negativo"
                        )));
                    }
                    signals.push(Signal {
                        shift,
                        intensity,
                        vecinos: 0,
                        j_hz: 0.0,
                        integracion: 1.0,
                        label,
                    });
                    continue;
                }
                let vecinos = match p.get("neighbors").filter(|v| !v.is_null()) {
                    Some(v) => {
                        let n = entero(v, &format!("spectrum.signals[{i}].neighbors"))?;
                        if !(0..=MAX_VECINOS_NMR).contains(&n) {
                            return Err(ErrorDiagrama::new(format!(
                                "spectrum: neighbors ({n}) tiene que estar entre 0 y {MAX_VECINOS_NMR}"
                            )));
                        }
                        n as usize
                    }
                    None => {
                        let mult = p
                            .get("multiplicity")
                            .filter(|v| !v.is_null())
                            .map(valor_str)
                            .unwrap_or_else(|| "s".to_string());
                        if mult == "m" {
                            4
                        } else if let Some(n) = chem::multiplicidad(&mult) {
                            n
                        } else {
                            return Err(ErrorDiagrama::new(format!(
                                "spectrum: multiplicidad '{mult}' (s, d, t, q, quint, sext, sept, m)"
                            )));
                        }
                    }
                };
                let j_hz = opt_num(p, "J", &format!("spectrum.signals[{i}].J"))?.unwrap_or(7.0);
                let integracion = opt_num(
                    p,
                    "integration",
                    &format!("spectrum.signals[{i}].integration"),
                )?
                .unwrap_or(1.0);
                if integracion < 0.0 {
                    return Err(ErrorDiagrama::new(format!(
                        "spectrum.signals[{i}].integration: no puede ser negativo"
                    )));
                }
                signals.push(Signal {
                    shift,
                    intensity: 0.0,
                    vecinos,
                    j_hz,
                    integracion,
                    label,
                });
            }

            let maximo: f64 = if es_nmr { 12.0 } else { 220.0 };
            let max_shift = signals
                .iter()
                .map(|s| s.shift)
                .fold(f64::NEG_INFINITY, f64::max);
            let hi = maximo.max(max_shift + 1.0);
            if !rango_ejes_valido(hi, 0.0) || hi <= 0.0 {
                return Err(ErrorDiagrama::new(
                    "spectrum: rango de desplazamiento δ inválido",
                ));
            }

            let mut lineas: Vec<(f64, f64, usize)> = Vec::new();
            for (idx, sig) in signals.iter().enumerate() {
                if !es_nmr {
                    lineas.push((sig.shift, sig.intensity, idx));
                } else {
                    for (delta_l, rel) in chem::multiplete(sig.shift, sig.vecinos, sig.j_hz, mhz) {
                        lineas.push((delta_l, rel * sig.integracion, idx));
                    }
                }
            }

            let tope = lineas.iter().map(|l| l.1).fold(f64::NEG_INFINITY, f64::max);
            if es_nmr && (!tope.is_finite() || tope <= 0.0) {
                return Err(ErrorDiagrama::new(
                    "spectrum: la intensidad máxima de RMN tiene que ser positiva",
                ));
            }

            let ejes = Ejes::dibujar(
                c,
                EjesConfig {
                    x0,
                    y0,
                    w,
                    h,
                    xr: (hi, 0.0),
                    yr: (0.0, 1.15),
                    xlabel: "δ (ppm)",
                    ylabel: "",
                    log: false,
                    grilla: false,
                    origen: false,
                    ypaso: None,
                },
            );

            for &(delta, v, idx) in &lineas {
                let altura = if es_nmr { 0.95 * v / tope } else { v.min(1.0) };
                let mut x = ejes.px(delta);
                if es_nmr {
                    let centro = ejes.px(signals[idx].shift);
                    let real = x - centro;
                    let paso_real = (ejes.px(0.0) - ejes.px(signals[idx].j_hz / mhz)).abs();
                    if 0.0 < paso_real && paso_real < separacion {
                        x = centro + real * separacion / paso_real;
                    }
                }
                let y_top = ejes.py(altura).clamp(y0, y0 + h);
                let y_base = ejes.py(0.0).clamp(y0, y0 + h);
                if x.is_finite()
                    && y_top.is_finite()
                    && y_base.is_finite()
                    && x >= x0 - 2.0
                    && x <= x0 + w + 2.0
                {
                    c.linea(x, y_base, x, y_top, "strokeMain", 1.3, None, "");
                }
            }

            let mostrar_integ = booleano(b, "showIntegration", true);
            for (idx, sig) in signals.iter().enumerate() {
                let x_sig = ejes.px(sig.shift);
                if !x_sig.is_finite() || x_sig < x0 - 2.0 || x_sig > x0 + w + 2.0 {
                    continue;
                }
                let propias_max = lineas
                    .iter()
                    .filter(|l| l.2 == idx)
                    .map(|l| l.1)
                    .fold(f64::NEG_INFINITY, f64::max);
                let altura = if es_nmr {
                    0.95 * propias_max / tope
                } else {
                    sig.intensity.min(1.0)
                };
                let mut texto = sig.label.clone();
                if es_nmr && mostrar_integ {
                    if !texto.is_empty() {
                        texto.push(' ');
                    }
                    let _ = write!(&mut texto, "{}H", fmt_g(Some(sig.integracion), 3));
                }
                rot.rotular(
                    c,
                    x_sig,
                    ejes.py(altura).clamp(y0, y0 + h) - 6.0,
                    &texto,
                    "middle",
                );
            }

            if booleano(b, "tms", false) {
                let (x_tms, y_tms0, y_tms1) = (ejes.px(0.0), ejes.py(0.0), ejes.py(0.35));
                if x_tms.is_finite() && y_tms0.is_finite() && y_tms1.is_finite() {
                    c.linea(x_tms, y_tms0, x_tms, y_tms1, "strokeSub", 1.2, None, "");
                    c.t(
                        x_tms,
                        y_tms1 - 4.0,
                        "TMS",
                        8.5,
                        400,
                        "textSub",
                        "middle",
                        SANS,
                    );
                }
            }

            let leyenda = if es_nmr {
                format!("RMN de ¹H, {} MHz", fmt_g(Some(mhz), 3))
            } else {
                "RMN de ¹³C".to_string()
            };
            c.t(
                x0 + 6.0,
                y0 + 14.0,
                &leyenda,
                9.5,
                400,
                "textSub",
                "start",
                SANS,
            );
            Ok((x0 + w + 10.0, y0 + h + 40.0))
        }
        "uv" => {
            let bandas_raw = leer_picos(b, "bands")?;
            let (r0, r1) = match b.get("range").filter(|v| !v.is_null()) {
                Some(v) => extraer_rango(v, "spectrum.range")?,
                None => (200.0, 800.0),
            };
            if r0 == r1 {
                return Err(ErrorDiagrama::new(
                    "spectrum: range tiene que tener extremos distintos",
                ));
            }
            if !rango_ejes_valido(r0, r1) {
                return Err(ErrorDiagrama::new(
                    "spectrum: range inválido o fuera de rango finito",
                ));
            }
            struct BandaUv {
                pub(super) at: f64,
                pub(super) absorbance: f64,
                pub(super) width: f64,
                pub(super) label: String,
            }
            let mut bandas = Vec::with_capacity(bandas_raw.len());
            for (i, p) in bandas_raw.iter().enumerate() {
                let at_val = p.get("at").ok_or_else(|| {
                    ErrorDiagrama::new(format!("spectrum.bands[{i}]: falta 'at'"))
                })?;
                let at = num(at_val, &format!("spectrum.bands[{i}].at"))?;
                let absorbance =
                    opt_num(p, "absorbance", &format!("spectrum.bands[{i}].absorbance"))?
                        .unwrap_or(1.0);
                let width =
                    opt_num(p, "width", &format!("spectrum.bands[{i}].width"))?.unwrap_or(25.0);
                if width <= 0.0 {
                    return Err(ErrorDiagrama::new(format!(
                        "spectrum.bands[{i}].width: tiene que ser positivo"
                    )));
                }
                let label = match p.get("label") {
                    None => format!("λmáx = {} nm", fmt_g(Some(at), 3)),
                    Some(Value::Null) => String::new(),
                    Some(v) => valor_str(v),
                };
                bandas.push(BandaUv {
                    at,
                    absorbance,
                    width,
                    label,
                });
            }

            let a_max = bandas
                .iter()
                .map(|p| p.absorbance)
                .fold(f64::NEG_INFINITY, f64::max)
                * 1.15;
            if !rango_ejes_valido(0.0, a_max) || a_max <= 0.0 {
                return Err(ErrorDiagrama::new(
                    "spectrum: la absorbancia máxima tiene que ser positiva",
                ));
            }
            let ejes = Ejes::dibujar(
                c,
                EjesConfig {
                    x0,
                    y0,
                    w,
                    h,
                    xr: (r0, r1),
                    yr: (0.0, a_max),
                    xlabel: "λ (nm)",
                    ylabel: "absorbancia",
                    log: false,
                    grilla: true,
                    origen: false,
                    ypaso: None,
                },
            );
            let absorbancia = |lam: f64| -> f64 {
                bandas
                    .iter()
                    .map(|p| p.absorbance * (-((lam - p.at) / p.width).powi(2)).exp())
                    .sum()
            };
            let pts: Vec<Punto> = (0..=600)
                .map(|i| {
                    let lam = r0 + (r1 - r0) * (i as f64 / 600.0);
                    (lam, absorbancia(lam))
                })
                .collect();
            curva_segura(c, &ejes, &pts, 0, 1.8, "strokeMain");
            for p in &bandas {
                let px = ejes.px(p.at);
                let py = ejes.py(absorbancia(p.at));
                if px.is_finite() && py.is_finite() && px >= x0 - 2.0 && px <= x0 + w + 2.0 {
                    rot.rotular(c, px, py - 6.0, &p.label, "middle");
                }
            }
            Ok((x0 + w + 10.0, y0 + h + 40.0))
        }
        "ms" => {
            let picos_raw = leer_picos(b, "peaks")?;
            struct PicoMs {
                pub(super) mz: f64,
                pub(super) intensity: f64,
                pub(super) label: Option<String>,
            }
            let mut picos = Vec::with_capacity(picos_raw.len());
            for (i, p) in picos_raw.iter().enumerate() {
                let mz_val = p.get("mz").ok_or_else(|| {
                    ErrorDiagrama::new(format!("spectrum.peaks[{i}]: falta 'mz'"))
                })?;
                let mz = num(mz_val, &format!("spectrum.peaks[{i}].mz"))?;
                if mz < 0.0 {
                    return Err(ErrorDiagrama::new(format!(
                        "spectrum.peaks[{i}].mz: no puede ser negativo"
                    )));
                }
                let intensity = opt_num(p, "intensity", &format!("spectrum.peaks[{i}].intensity"))?
                    .unwrap_or(100.0);
                if intensity < 0.0 {
                    return Err(ErrorDiagrama::new(format!(
                        "spectrum.peaks[{i}].intensity: no puede ser negativo"
                    )));
                }
                let label = p
                    .get("label")
                    .filter(|v| !v.is_null())
                    .map(valor_str)
                    .filter(|s| !s.is_empty());
                picos.push(PicoMs {
                    mz,
                    intensity,
                    label,
                });
            }

            let max_mz = picos.iter().map(|p| p.mz).fold(f64::NEG_INFINITY, f64::max);
            if !rango_ejes_valido(0.0, max_mz * 1.1) || max_mz <= 0.0 {
                return Err(ErrorDiagrama::new(
                    "spectrum: el máximo m/z tiene que ser positivo y finito",
                ));
            }
            let tope = picos
                .iter()
                .map(|p| p.intensity)
                .fold(f64::NEG_INFINITY, f64::max);
            if !tope.is_finite() || tope <= 0.0 {
                return Err(ErrorDiagrama::new(
                    "spectrum: la intensidad máxima tiene que ser positiva",
                ));
            }

            let ejes = Ejes::dibujar(
                c,
                EjesConfig {
                    x0,
                    y0,
                    w,
                    h,
                    xr: (0.0, max_mz * 1.1),
                    yr: (0.0, 110.0),
                    xlabel: "m/z",
                    ylabel: "intensidad relativa (%)",
                    log: false,
                    grilla: true,
                    origen: false,
                    ypaso: Some(20.0),
                },
            );

            for p in &picos {
                let v = 100.0 * (p.intensity / tope);
                let (x, y0_px, y1_px) = (ejes.px(p.mz), ejes.py(0.0), ejes.py(v));
                if !(v.is_finite() && x.is_finite() && y0_px.is_finite() && y1_px.is_finite()) {
                    return Err(ErrorDiagrama::new(
                        "spectrum: coordenadas de MS fuera de rango finito",
                    ));
                }
                c.linea(x, y0_px, x, y1_px, "strokeMain", 2.2, None, "");
                let texto = match &p.label {
                    Some(l) => format!("{} {l}", fmt_g(Some(p.mz), 4)),
                    None => fmt_g(Some(p.mz), 4),
                };
                rot.rotular(c, x, y1_px - 5.0, &texto, "middle");
            }
            Ok((x0 + w + 10.0, y0 + h + 40.0))
        }
        otro => Err(ErrorDiagrama::new(format!(
            "spectrum: kind '{otro}' (vale ir, nmr, c13, uv o ms)"
        ))),
    }
}
