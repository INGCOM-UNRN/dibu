use super::*;

// --- Elementos y configuraciones electrónicas -------------------------------------------------------------

pub const SIMBOLOS: [&str; 118] = [
    "H", "He", "Li", "Be", "B", "C", "N", "O", "F", "Ne", "Na", "Mg", "Al", "Si", "P", "S", "Cl",
    "Ar", "K", "Ca", "Sc", "Ti", "V", "Cr", "Mn", "Fe", "Co", "Ni", "Cu", "Zn", "Ga", "Ge", "As",
    "Se", "Br", "Kr", "Rb", "Sr", "Y", "Zr", "Nb", "Mo", "Tc", "Ru", "Rh", "Pd", "Ag", "Cd", "In",
    "Sn", "Sb", "Te", "I", "Xe", "Cs", "Ba", "La", "Ce", "Pr", "Nd", "Pm", "Sm", "Eu", "Gd", "Tb",
    "Dy", "Ho", "Er", "Tm", "Yb", "Lu", "Hf", "Ta", "W", "Re", "Os", "Ir", "Pt", "Au", "Hg", "Tl",
    "Pb", "Bi", "Po", "At", "Rn", "Fr", "Ra", "Ac", "Th", "Pa", "U", "Np", "Pu", "Am", "Cm", "Bk",
    "Cf", "Es", "Fm", "Md", "No", "Lr", "Rf", "Db", "Sg", "Bh", "Hs", "Mt", "Ds", "Rg", "Cn", "Nh",
    "Fl", "Mc", "Lv", "Ts", "Og",
];

pub const GASES_NOBLES: [(&str, u8); 6] = [
    ("He", 2),
    ("Ne", 10),
    ("Ar", 18),
    ("Kr", 36),
    ("Xe", 54),
    ("Rn", 86),
];

/// Electronegatividad de Pauling (H..Ar), para ordenar los orbitales atómicos de una diatómica heteronuclear.
pub const ELECTRONEGATIVIDAD: [(&str, f64); 18] = [
    ("H", 2.20),
    ("He", 0.0),
    ("Li", 0.98),
    ("Be", 1.57),
    ("B", 2.04),
    ("C", 2.55),
    ("N", 3.04),
    ("O", 3.44),
    ("F", 3.98),
    ("Ne", 0.0),
    ("Na", 0.93),
    ("Mg", 1.31),
    ("Al", 1.61),
    ("Si", 1.90),
    ("P", 2.19),
    ("S", 2.58),
    ("Cl", 3.16),
    ("Ar", 0.0),
];

pub fn electronegatividad(simbolo: &str) -> f64 {
    ELECTRONEGATIVIDAD
        .iter()
        .find(|&&(s, _)| s == simbolo)
        .map_or(0.0, |&(_, en)| en)
}

pub const LETRAS: &str = "spdf";

/// Orden de llenado de Madelung `(n + l, n)` para los 22 subniveles hasta 7f.
pub const SUBNIVELES: [(u8, u8); 22] = [
    (1, 0),
    (2, 0),
    (2, 1),
    (3, 0),
    (3, 1),
    (4, 0),
    (3, 2),
    (4, 1),
    (5, 0),
    (4, 2),
    (5, 1),
    (6, 0),
    (4, 3),
    (5, 2),
    (6, 1),
    (7, 0),
    (5, 3),
    (6, 2),
    (7, 1),
    (6, 3),
    (7, 2),
    (7, 3),
];

pub fn excepciones(simbolo: &str) -> &'static [((u8, u8), u8)] {
    match simbolo {
        "Cr" => &[((4, 0), 1), ((3, 2), 5)],
        "Cu" => &[((4, 0), 1), ((3, 2), 10)],
        "Nb" => &[((5, 0), 1), ((4, 2), 4)],
        "Mo" => &[((5, 0), 1), ((4, 2), 5)],
        "Ru" => &[((5, 0), 1), ((4, 2), 7)],
        "Rh" => &[((5, 0), 1), ((4, 2), 8)],
        "Pd" => &[((5, 0), 0), ((4, 2), 10)],
        "Ag" => &[((5, 0), 1), ((4, 2), 10)],
        "Pt" => &[((6, 0), 1), ((5, 2), 9)],
        "Au" => &[((6, 0), 1), ((5, 2), 10)],
        _ => &[],
    }
}

pub fn nombre_subnivel(nl: (u8, u8)) -> String {
    let letra = LETRAS.chars().nth(nl.1 as usize).unwrap_or('?');
    format!("{}{}", nl.0, letra)
}

pub fn capacidad(nl: (u8, u8)) -> u8 {
    2 * (2 * nl.1 + 1)
}

pub fn numero_atomico_str(elemento: &str) -> Result<u8, ErrorQuimica> {
    let texto = elemento.trim();
    let z: i64 = if !texto.is_empty() && texto.chars().all(|c| c.is_ascii_digit()) {
        texto
            .parse::<i64>()
            .map_err(|_| ErrorQuimica(format!("número atómico fuera de rango: {texto}")))?
    } else if let Some(pos) = SIMBOLOS.iter().position(|&s| s == texto) {
        (pos + 1) as i64
    } else {
        return Err(ErrorQuimica(format!("elemento desconocido: '{elemento}'")));
    };
    if !(1..=SIMBOLOS.len() as i64).contains(&z) {
        return Err(ErrorQuimica(format!("número atómico fuera de rango: {z}")));
    }
    Ok(z as u8)
}

pub fn numero_atomico(elemento: &Value) -> Result<u8, ErrorQuimica> {
    let z: i64 = match elemento {
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i
            } else if let Some(u) = n.as_u64() {
                i64::try_from(u).map_err(|_| {
                    ErrorQuimica(format!("número atómico fuera de rango: {elemento}"))
                })?
            } else if let Some(f) = n.as_f64() {
                if f.is_finite() && (f - f.round()).abs() < 1e-12 && (0.0..=1e9).contains(&f) {
                    f.round() as i64
                } else {
                    return Err(ErrorQuimica(format!("elemento desconocido: {elemento}")));
                }
            } else {
                return Err(ErrorQuimica(format!("elemento desconocido: {elemento}")));
            }
        }
        Value::String(s) => return numero_atomico_str(s),
        _ => {
            return Err(ErrorQuimica(format!("elemento desconocido: {elemento}")));
        }
    };
    if !(1..=SIMBOLOS.len() as i64).contains(&z) {
        return Err(ErrorQuimica(format!("número atómico fuera de rango: {z}")));
    }
    Ok(z as u8)
}

pub fn superindice(texto: &str) -> String {
    texto
        .chars()
        .map(|ch| match ch {
            '0' => '⁰',
            '1' => '¹',
            '2' => '²',
            '3' => '³',
            '4' => '⁴',
            '5' => '⁵',
            '6' => '⁶',
            '7' => '⁷',
            '8' => '⁸',
            '9' => '⁹',
            '+' => '⁺',
            '-' => '⁻',
            otro => otro,
        })
        .collect()
}

pub fn superindice_num(n: u8) -> String {
    superindice(&n.to_string())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Configuracion {
    pub simbolo: String,
    pub z: u8,
    pub carga: i32,
    /// Ocupación en orden de llenado de Madelung (`SUBNIVELES`), conservando subniveles `s` vacíos no finales.
    pub ocupacion: Vec<((u8, u8), u8)>,
}

impl Configuracion {
    pub fn electrones(&self) -> u16 {
        self.ocupacion.iter().map(|&(_, e)| u16::from(e)).sum()
    }

    pub fn ocupacion_de(&self, nl: (u8, u8)) -> u8 {
        self.ocupacion
            .iter()
            .find(|&&(k, _)| k == nl)
            .map_or(0, |&(_, e)| e)
    }

    pub fn nucleo(&self) -> Option<(&'static str, Vec<(u8, u8)>)> {
        let e_tot = self.electrones();
        let mut previo: Option<(&'static str, u8)> = None;
        for &(simbolo, z) in &GASES_NOBLES {
            if z < self.z && u16::from(z) <= e_tot {
                previo = Some((simbolo, z));
            }
        }
        let (simbolo, z_gas) = previo?;
        let mut llenos = Vec::new();
        let mut cuenta: u8 = 0;
        for &nl in &SUBNIVELES {
            if cuenta >= z_gas {
                break;
            }
            llenos.push(nl);
            cuenta = cuenta.saturating_add(capacidad(nl));
        }
        Some((simbolo, llenos))
    }

    pub fn texto(&self, nucleo: bool) -> String {
        let gas = if nucleo { self.nucleo() } else { None };
        let prefijo = match &gas {
            Some((sym, _)) => format!("[{sym}] "),
            None => String::new(),
        };
        let partes: Vec<String> = self
            .ocupacion
            .iter()
            .filter(|&&(nl, e)| {
                e > 0 && gas.as_ref().is_none_or(|(_, llenos)| !llenos.contains(&nl))
            })
            .map(|&(nl, e)| format!("{}{}", nombre_subnivel(nl), superindice_num(e)))
            .collect();
        format!("{prefijo}{}", partes.join(" "))
    }

    pub fn desapareados(&self) -> usize {
        let mut total = 0usize;
        for &(nl, e) in &self.ocupacion {
            let cajas = usize::from(2 * nl.1 + 1);
            let e = usize::from(e);
            total += if e <= cajas {
                e
            } else {
                (2 * cajas).saturating_sub(e)
            };
        }
        total
    }
}

pub fn configuracion(elemento: &Value, carga: i32) -> Result<Configuracion, ErrorQuimica> {
    let z = numero_atomico(elemento)?;
    let simbolo = SIMBOLOS[(z - 1) as usize].to_string();
    let electrones = i64::from(z) - i64::from(carga);
    if electrones < 0 {
        return Err(ErrorQuimica(format!(
            "{simbolo} con carga {carga:+} no tiene electrones"
        )));
    }
    let mut ocupacion: BTreeMap<(u8, u8), u8> = BTreeMap::new();
    let mut quedan = z;
    for &nl in &SUBNIVELES {
        if quedan == 0 {
            break;
        }
        let pone = capacidad(nl).min(quedan);
        ocupacion.insert(nl, pone);
        quedan -= pone;
    }
    for &(nl, e) in excepciones(&simbolo) {
        ocupacion.insert(nl, e);
    }
    if carga > 0 {
        for _ in 0..carga {
            let nl_opt = ocupacion
                .iter()
                .filter(|&(_, &e)| e > 0)
                .map(|(&k, _)| k)
                .max_by_key(|&(n, l)| (n, l));
            if let Some(nl) = nl_opt {
                if let Some(entry) = ocupacion.get_mut(&nl) {
                    *entry -= 1;
                }
            } else {
                break;
            }
        }
    } else if carga < 0 {
        let mut extra = u64::from(carga.unsigned_abs());
        for &nl in &SUBNIVELES {
            if extra == 0 {
                break;
            }
            let actual = ocupacion.get(&nl).copied().unwrap_or(0);
            let libre = u64::from(capacidad(nl).saturating_sub(actual));
            if libre > 0 {
                let pone = libre.min(extra) as u8;
                ocupacion.insert(nl, actual + pone);
                extra -= u64::from(pone);
            }
        }
    }
    let mut ordenada: Vec<((u8, u8), u8)> = SUBNIVELES
        .iter()
        .copied()
        .filter_map(|nl| {
            ocupacion
                .get(&nl)
                .copied()
                .filter(|&e| e > 0 || nl.1 == 0)
                .map(|e| (nl, e))
        })
        .collect();
    while ordenada.last().is_some_and(|&(_, e)| e == 0) {
        ordenada.pop();
    }
    Ok(Configuracion {
        simbolo,
        z,
        carga,
        ocupacion: ordenada,
    })
}

/// Regla de Hund: primero uno en cada caja (↑) y después se aparean (↑↓). 1 = ↑, 2 = ↑↓.
pub fn llenar_cajas(electrones: usize, cajas: usize) -> Vec<u8> {
    if cajas == 0 {
        return Vec::new();
    }
    let base = u8::try_from(electrones / cajas).unwrap_or(u8::MAX);
    let resto = electrones % cajas;
    (0..cajas)
        .map(|i| {
            if i < resto {
                base.saturating_add(1)
            } else {
                base
            }
        })
        .collect()
}

// --- Orbitales moleculares de diatómicas ---------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NivelOM {
    pub nombre: &'static str,
    pub enlazante: bool,
    pub degenerado: usize,
    pub electrones: usize,
    pub origen: &'static str,
}

impl NivelOM {
    pub(super) fn new(
        nombre: &'static str,
        enlazante: bool,
        degenerado: usize,
        origen: &'static str,
    ) -> Self {
        Self {
            nombre,
            enlazante,
            degenerado,
            electrones: 0,
            origen,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagramaOM {
    pub atomos: (String, String),
    pub carga: i32,
    pub niveles: Vec<NivelOM>,
    pub electrones: i32,
    pub mezcla_sp: bool,
    pub capa: u8,
}

impl DiagramaOM {
    pub fn orden_enlace(&self) -> f64 {
        let enl: usize = self
            .niveles
            .iter()
            .filter(|n| n.enlazante)
            .map(|n| n.electrones)
            .sum();
        let anti: usize = self
            .niveles
            .iter()
            .filter(|n| !n.enlazante)
            .map(|n| n.electrones)
            .sum();
        (enl as f64 - anti as f64) / 2.0
    }

    pub fn desapareados(&self) -> usize {
        self.niveles
            .iter()
            .map(|n| {
                llenar_cajas(n.electrones, n.degenerado)
                    .into_iter()
                    .filter(|&e| e == 1)
                    .count()
            })
            .sum()
    }

    pub fn magnetismo(&self) -> &'static str {
        if self.desapareados() > 0 {
            "paramagnética"
        } else {
            "diamagnética"
        }
    }
}

pub(super) fn electrones_de_valencia(simbolo: &str) -> Result<i32, ErrorQuimica> {
    let z = numero_atomico_str(simbolo)?;
    if z <= 2 {
        Ok(i32::from(z))
    } else if z <= 10 {
        Ok(i32::from(z - 2))
    } else {
        Err(ErrorQuimica(format!(
            "orbitales moleculares: sólo diatómicas de los dos primeros períodos ({simbolo} no)"
        )))
    }
}

pub fn orbitales_moleculares(atomos: &Value, carga: i32) -> Result<DiagramaOM, ErrorQuimica> {
    let mut items: Vec<String> = lista(Some(atomos))
        .into_iter()
        .map(|v| val_a_texto_raw(v).trim().to_string())
        .collect();
    if items.len() == 1 {
        items.push(items[0].clone());
    }
    if items.len() != 2 {
        return Err(ErrorQuimica(
            "orbitales moleculares: 'atoms' son los dos átomos de la diatómica".to_string(),
        ));
    }
    let a = &items[0];
    let b = &items[1];
    let za = numero_atomico_str(a)?;
    let zb = numero_atomico_str(b)?;
    let capa = if za <= 2 && zb <= 2 { 1 } else { 2 };
    let (electrones, mezcla, mut niveles) = if capa == 1 {
        (
            i64::from(za) + i64::from(zb) - i64::from(carga),
            false,
            vec![
                NivelOM::new("σ1s", true, 1, "1s"),
                NivelOM::new("σ*1s", false, 1, "1s"),
            ],
        )
    } else {
        if za <= 2 || zb <= 2 {
            return Err(ErrorQuimica(
                "orbitales moleculares: las dos capas tienen que ser la misma (H2 o N2, no NH)"
                    .to_string(),
            ));
        }
        let electrones = i64::from(electrones_de_valencia(a)?)
            + i64::from(electrones_de_valencia(b)?)
            - i64::from(carga);
        let mezcla = electrones <= 10;
        let pi = NivelOM::new("π2p", true, 2, "2p");
        let sigma = NivelOM::new("σ2p", true, 1, "2p");
        let mut lv = vec![
            NivelOM::new("σ2s", true, 1, "2s"),
            NivelOM::new("σ*2s", false, 1, "2s"),
        ];
        if mezcla {
            lv.push(pi);
            lv.push(sigma);
        } else {
            lv.push(sigma);
            lv.push(pi);
        }
        lv.push(NivelOM::new("π*2p", false, 2, "2p"));
        lv.push(NivelOM::new("σ*2p", false, 1, "2p"));
        (electrones, mezcla, lv)
    };
    let capacidad_total: i64 = niveles.iter().map(|n| 2 * n.degenerado as i64).sum();
    if !(0..=capacidad_total).contains(&electrones) {
        return Err(ErrorQuimica(format!(
            "orbitales moleculares: {electrones} electrones no entran en los niveles"
        )));
    }
    let electrones_i32 = electrones as i32;
    let mut quedan = electrones as usize;
    for n in &mut niveles {
        let cap = 2 * n.degenerado;
        n.electrones = quedan.min(cap);
        quedan -= n.electrones;
    }
    Ok(DiagramaOM {
        atomos: (
            SIMBOLOS[(za - 1) as usize].to_string(),
            SIMBOLOS[(zb - 1) as usize].to_string(),
        ),
        carga,
        niveles,
        electrones: electrones_i32,
        mezcla_sp: mezcla,
        capa,
    })
}
