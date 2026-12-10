use super::*;

// --- Inorgánica: campo cristalino, Latimer y Frost, Born-Haber y complejos ---------------------------------

pub fn electrones_d(metal: &str, oxidacion: i32) -> Result<u8, ErrorQuimica> {
    let z = i64::from(numero_atomico_str(metal)?);
    for &(inicio, fin, base) in &[(21_i64, 30_i64, 18_i64), (39, 48, 36), (72, 80, 68)] {
        if inicio <= z && z <= fin {
            let n = z - base - i64::from(oxidacion);
            if !(0..=10).contains(&n) {
                return Err(ErrorQuimica(format!(
                    "{metal} con estado de oxidación {oxidacion:+} no queda con 0 a 10 electrones d"
                )));
            }
            return Ok(n as u8);
        }
    }
    if z == 57 {
        return Ok((1_i64 - i64::from(oxidacion) + 2).clamp(0, 255) as u8);
    }
    Err(ErrorQuimica(format!(
        "{metal} no es un metal de transición del bloque d"
    )))
}

pub const SERIE_ESPECTROQUIMICA: [&str; 20] = [
    "I^-", "Br^-", "S^2-", "SCN^-", "Cl^-", "NO3^-", "F^-", "OH^-", "C2O4^2-", "H2O", "NCS^-",
    "CH3CN", "NH3", "en", "bipy", "phen", "NO2^-", "PPh3", "CN^-", "CO",
];

pub const CAMPO_FUERTE_DESDE: usize = 12;

#[derive(Debug, Clone, Copy)]
pub struct NivelCampo {
    pub nombre: &'static str,
    pub orbitales: &'static [&'static str],
    pub energia: f64,
}

pub const NIVELES_OCTAHEDRAL: &[NivelCampo] = &[
    NivelCampo {
        nombre: "t2g",
        orbitales: &["dxy", "dxz", "dyz"],
        energia: -0.4,
    },
    NivelCampo {
        nombre: "eg",
        orbitales: &["dz²", "dx²−y²"],
        energia: 0.6,
    },
];

pub const NIVELES_TETRAHEDRAL: &[NivelCampo] = &[
    NivelCampo {
        nombre: "e",
        orbitales: &["dz²", "dx²−y²"],
        energia: -0.6,
    },
    NivelCampo {
        nombre: "t2",
        orbitales: &["dxy", "dxz", "dyz"],
        energia: 0.4,
    },
];

pub const NIVELES_SQUARE_PLANAR: &[NivelCampo] = &[
    NivelCampo {
        nombre: "",
        orbitales: &["dxz", "dyz"],
        energia: -0.514,
    },
    NivelCampo {
        nombre: "",
        orbitales: &["dz²"],
        energia: -0.428,
    },
    NivelCampo {
        nombre: "",
        orbitales: &["dxy"],
        energia: 0.228,
    },
    NivelCampo {
        nombre: "",
        orbitales: &["dx²−y²"],
        energia: 1.228,
    },
];

pub fn niveles_campo(geometria: &str) -> Option<&'static [NivelCampo]> {
    match geometria {
        "octahedral" => Some(NIVELES_OCTAHEDRAL),
        "tetrahedral" => Some(NIVELES_TETRAHEDRAL),
        "square_planar" => Some(NIVELES_SQUARE_PLANAR),
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CampoCristalino {
    pub geometria: &'static str,
    pub electrones: u8,
    pub alto_espin: bool,
    pub llenado: Vec<Vec<u8>>,
}

impl CampoCristalino {
    pub fn desapareados(&self) -> usize {
        self.llenado
            .iter()
            .flat_map(|nivel| nivel.iter())
            .filter(|&&e| e == 1)
            .count()
    }

    pub fn momento(&self) -> f64 {
        let n = self.desapareados() as f64;
        (n * (n + 2.0)).sqrt()
    }

    pub fn eecc(&self) -> f64 {
        let Some(niveles) = niveles_campo(self.geometria) else {
            return 0.0;
        };
        self.llenado
            .iter()
            .zip(niveles.iter())
            .map(|(nivel, nc)| {
                let suma: u8 = nivel.iter().sum();
                f64::from(suma) * nc.energia
            })
            .sum()
    }

    pub fn pares(&self) -> usize {
        self.llenado
            .iter()
            .flat_map(|nivel| nivel.iter())
            .filter(|&&e| e == 2)
            .count()
    }
}

pub fn campo_cristalino(
    geometria: &str,
    electrones: i32,
    alto_espin: bool,
) -> Result<CampoCristalino, ErrorQuimica> {
    let (geom_st, niveles) = match geometria {
        "octahedral" => ("octahedral", NIVELES_OCTAHEDRAL),
        "tetrahedral" => ("tetrahedral", NIVELES_TETRAHEDRAL),
        "square_planar" => ("square_planar", NIVELES_SQUARE_PLANAR),
        _ => {
            return Err(ErrorQuimica(format!(
                "crystal_field: geometry '{geometria}' (vale octahedral, tetrahedral o square_planar)"
            )));
        }
    };
    if !(0..=10).contains(&electrones) {
        return Err(ErrorQuimica(
            "crystal_field: de 0 a 10 electrones d".to_string(),
        ));
    }
    let mut llenado: Vec<Vec<u8>> = niveles
        .iter()
        .map(|nc| vec![0u8; nc.orbitales.len()])
        .collect();
    let mut quedan = electrones as u8;
    if alto_espin {
        let mut orden = Vec::new();
        for (i, nc) in niveles.iter().enumerate() {
            for j in 0..nc.orbitales.len() {
                orden.push((i, j));
            }
        }
        for vuelta in [1u8, 2u8] {
            for &(i, j) in &orden {
                if quedan > 0 && llenado[i][j] < vuelta {
                    llenado[i][j] += 1;
                    quedan -= 1;
                }
            }
        }
    } else {
        for (i, _nc) in niveles.iter().enumerate() {
            for vuelta in [1u8, 2u8] {
                for slot in &mut llenado[i] {
                    if quedan > 0 && *slot < vuelta {
                        *slot += 1;
                        quedan -= 1;
                    }
                }
            }
        }
    }
    Ok(CampoCristalino {
        geometria: geom_st,
        electrones: electrones as u8,
        alto_espin,
        llenado,
    })
}

pub fn es_campo_fuerte(ligando: &str) -> Result<bool, ErrorQuimica> {
    let pos = SERIE_ESPECTROQUIMICA
        .iter()
        .position(|&l| l == ligando)
        .ok_or_else(|| {
            ErrorQuimica(format!(
                "el ligando '{ligando}' no está en la serie espectroquímica: indicá spin"
            ))
        })?;
    Ok(pos >= CAMPO_FUERTE_DESDE)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Latimer {
    pub especies: Vec<String>,
    pub oxidacion: Vec<f64>,
    pub potenciales: Vec<f64>,
}

impl Latimer {
    pub fn electrones(&self, i: usize) -> f64 {
        self.oxidacion[i] - self.oxidacion[i + 1]
    }

    pub fn potencial(&self, mut i: usize, mut j: usize) -> f64 {
        if i > j {
            std::mem::swap(&mut i, &mut j);
        }
        if i == j || j >= self.especies.len() {
            return 0.0;
        }
        let n: f64 = (i..j).map(|k| self.electrones(k)).sum();
        if n == 0.0 {
            return 0.0;
        }
        let suma: f64 = (i..j)
            .map(|k| self.electrones(k) * self.potenciales[k])
            .sum();
        suma / n
    }

    pub fn frost(&self) -> Vec<f64> {
        let ref_idx = self
            .oxidacion
            .iter()
            .position(|&o| o == 0.0)
            .unwrap_or_else(|| self.especies.len().saturating_sub(1));
        (0..self.especies.len())
            .map(|k| {
                if k == ref_idx {
                    0.0
                } else if k < ref_idx {
                    (k..ref_idx)
                        .map(|m| self.electrones(m) * self.potenciales[m])
                        .sum()
                } else {
                    -(ref_idx..k)
                        .map(|m| self.electrones(m) * self.potenciales[m])
                        .sum::<f64>()
                }
            })
            .collect()
    }

    pub fn desproporcionan(&self) -> Vec<usize> {
        if self.especies.len() < 3 {
            return Vec::new();
        }
        (1..self.especies.len() - 1)
            .filter(|&k| self.potenciales[k] > self.potenciales[k - 1])
            .collect()
    }
}

pub fn latimer(dato: &Bloque) -> Result<Latimer, ErrorQuimica> {
    let especies: Vec<String> = lista(dato.get("species"))
        .into_iter()
        .map(val_a_texto_raw)
        .collect();
    let mut oxidacion = Vec::new();
    for (i, v) in lista(dato.get("oxidation")).into_iter().enumerate() {
        oxidacion.push(num(v, &format!("latimer.oxidation[{i}]"), false, None)?);
    }
    let mut potenciales = Vec::new();
    for (i, v) in lista(dato.get("potentials")).into_iter().enumerate() {
        potenciales.push(num(v, &format!("latimer.potentials[{i}]"), false, None)?);
    }
    if especies.len() < 2
        || oxidacion.len() != especies.len()
        || potenciales.len() != especies.len() - 1
    {
        return Err(ErrorQuimica(
            "latimer: species y oxidation (uno por especie) y potentials (uno entre cada par), de la más oxidada a la más reducida".to_string(),
        ));
    }
    if oxidacion.windows(2).any(|w| w[0] <= w[1]) {
        return Err(ErrorQuimica(
            "latimer: los estados de oxidación tienen que bajar de izquierda a derecha".to_string(),
        ));
    }
    Ok(Latimer {
        especies,
        oxidacion,
        potenciales,
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct BornHaber {
    pub pasos: Vec<(String, f64)>,
    pub formacion: f64,
    pub producto: String,
    pub inicio: String,
}

impl BornHaber {
    pub fn energia_red(&self) -> f64 {
        let suma: f64 = self.pasos.iter().map(|(_, dh)| dh).sum();
        self.formacion - suma
    }
}

pub fn born_haber(dato: &Bloque) -> Result<BornHaber, ErrorQuimica> {
    let mut pasos = Vec::new();
    for (i, p) in lista(dato.get("steps")).into_iter().enumerate() {
        let Value::Object(map) = p else {
            return Err(ErrorQuimica(format!(
                "born_haber: steps[{i}] es {{to: estado, dH: kJ/mol, label}}"
            )));
        };
        let Some(dh_val) = map.get("dH") else {
            return Err(ErrorQuimica(format!(
                "born_haber: steps[{i}] es {{to: estado, dH: kJ/mol, label}}"
            )));
        };
        let to = match map.get("to").filter(|v| !v.is_null()) {
            Some(v) => val_a_texto_raw(v),
            None => String::new(),
        };
        let dh = num(dh_val, &format!("steps[{i}].dH"), false, None)?;
        pasos.push((to, dh));
    }
    let Some(formacion_val) = dato.get("formation") else {
        return Err(ErrorQuimica(
            "born_haber: faltan steps (de los elementos a los iones gaseosos) y formation (ΔHf)"
                .to_string(),
        ));
    };
    if pasos.is_empty() {
        return Err(ErrorQuimica(
            "born_haber: faltan steps (de los elementos a los iones gaseosos) y formation (ΔHf)"
                .to_string(),
        ));
    }
    let formacion = num(formacion_val, "formation", false, None)?;
    let producto = match dato.get("product").filter(|v| !v.is_null()) {
        Some(v) => val_a_texto_raw(v),
        None => "MX(s)".to_string(),
    };
    let inicio = match dato.get("start").filter(|v| !v.is_null()) {
        Some(v) => val_a_texto_raw(v),
        None => "elementos".to_string(),
    };
    Ok(BornHaber {
        pasos,
        formacion,
        producto,
        inicio,
    })
}

pub const CARGA_LIGANDOS: &[(&str, i32)] = &[
    ("NH3", 0),
    ("H2O", 0),
    ("CO", 0),
    ("en", 0),
    ("py", 0),
    ("PPh3", 0),
    ("NO", 0),
    ("Cl", -1),
    ("Cl^-", -1),
    ("Br", -1),
    ("Br^-", -1),
    ("I", -1),
    ("I^-", -1),
    ("F", -1),
    ("F^-", -1),
    ("CN", -1),
    ("CN^-", -1),
    ("OH", -1),
    ("OH^-", -1),
    ("NO2", -1),
    ("NO2^-", -1),
    ("SCN", -1),
    ("SCN^-", -1),
    ("NCS^-", -1),
    ("ox", -2),
    ("C2O4^2-", -2),
    ("O^2-", -2),
];

pub fn carga_ligando(lig: &str) -> Option<i32> {
    CARGA_LIGANDOS
        .iter()
        .find(|&&(k, _)| k == lig)
        .map(|&(_, c)| c)
}

pub const SITIOS_COMPLEJO: &[(&str, usize)] =
    &[("octahedral", 6), ("square_planar", 4), ("tetrahedral", 4)];

pub fn sitios_complejo(geometria: &str) -> Option<usize> {
    SITIOS_COMPLEJO
        .iter()
        .find(|&&(k, _)| k == geometria)
        .map(|&(_, s)| s)
}

pub fn opuestos(geometria: &str) -> &'static [(usize, usize)] {
    match geometria {
        "octahedral" => &[(0, 1), (2, 3), (4, 5)],
        "square_planar" => &[(0, 1), (2, 3)],
        _ => &[],
    }
}

pub fn isomero(geometria: &str, ligandos: &[&str]) -> Option<&'static str> {
    let ops = opuestos(geometria);
    let mut conteo: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, &lig) in ligandos.iter().enumerate() {
        conteo.entry(lig).or_default().push(i);
    }
    let mut tamanos: Vec<usize> = conteo.values().map(|v| v.len()).collect();
    tamanos.sort_unstable();
    if (geometria == "octahedral" || geometria == "square_planar")
        && tamanos.contains(&2)
        && conteo.len() == 2
    {
        if let Some(par) = conteo.values().find(|v| v.len() == 2) {
            let mut p = [par[0], par[1]];
            p.sort_unstable();
            return Some(if ops.contains(&(p[0], p[1])) {
                "trans"
            } else {
                "cis"
            });
        }
    }
    if geometria == "octahedral" && tamanos == [3, 3] {
        if let Some(tres) = conteo.values().next() {
            let mut alguno_opuesto = false;
            for &a in tres {
                for &b in tres {
                    if a < b && ops.contains(&(a, b)) {
                        alguno_opuesto = true;
                    }
                }
            }
            return Some(if alguno_opuesto { "mer" } else { "fac" });
        }
    }
    None
}

pub fn oxidacion_metal(carga: i32, ligandos: &[&str]) -> Result<i32, ErrorQuimica> {
    let mut total: i64 = 0;
    for &lig in ligandos {
        let c = carga_ligando(lig).ok_or_else(|| {
            ErrorQuimica(format!(
                "complex: no sé la carga del ligando '{lig}': indicá oxidation"
            ))
        })?;
        total += i64::from(c);
    }
    i32::try_from(i64::from(carga) - total).map_err(|_| {
        ErrorQuimica(format!(
            "complex: estado de oxidación fuera de rango para carga {carga}"
        ))
    })
}
