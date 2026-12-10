use super::*;

// --- Electroquímica -------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct Semicelda {
    pub pareja: String,
    pub e0: f64,
    pub n: u32,
    pub electrodo: String,
    pub solucion: String,
    pub conc: Option<f64>,
    pub reduccion: String,
}

impl Semicelda {
    pub fn oxidada(&self) -> &str {
        self.pareja.split('/').next().unwrap_or("").trim()
    }

    pub fn reducida(&self) -> &str {
        self.pareja.split('/').next_back().unwrap_or("").trim()
    }

    pub fn oxidacion(&self) -> String {
        match self.reduccion.split_once('→') {
            Some((izq, der)) => format!("{} → {}", der.trim(), izq.trim()),
            None => format!(" → {}", self.reduccion.trim()),
        }
    }
}

pub fn corto(x: Option<f64>) -> String {
    match x {
        Some(v) => fmt_g_py(v).replace('.', ","),
        None => String::new(),
    }
}

pub fn semicelda(dato: &Value, donde: &str) -> Result<Semicelda, ErrorQuimica> {
    let Value::Object(map) = dato else {
        return Err(ErrorQuimica(format!(
            "{donde}: cada semicelda es {{couple: 'Zn^2+/Zn', E0: -0.76, n: 2}}"
        )));
    };
    let (Some(couple_val), Some(e0_val)) = (map.get("couple"), map.get("E0")) else {
        return Err(ErrorQuimica(format!(
            "{donde}: cada semicelda es {{couple: 'Zn^2+/Zn', E0: -0.76, n: 2}}"
        )));
    };
    let pareja = val_a_texto_raw(couple_val);
    let Some((ox, red)) = pareja.split_once('/') else {
        return Err(ErrorQuimica(format!(
            "{donde}.couple: 'oxidada/reducida', por ejemplo 'Cu^2+/Cu'"
        )));
    };
    let n_i32 = match map.get("n") {
        None | Some(Value::Null) => 2,
        Some(v) => entero_val(v, &format!("{donde}.n"))?,
    };
    if n_i32 < 1 {
        return Err(ErrorQuimica(format!(
            "{donde}.n: los electrones son al menos 1"
        )));
    }
    let n = n_i32 as u32;
    let ox_trim = ox.trim();
    let red_trim = red.trim();
    let reduccion = match map.get("reaction") {
        Some(v) if es_truthy(v) => val_a_texto_raw(v),
        _ => {
            let n_txt = if n > 1 { n.to_string() } else { String::new() };
            format!("{ox_trim} + {n_txt}e^- → {red_trim}")
        }
    };
    let conc = match map.get("conc") {
        Some(v) => Some(num(v, &format!("{donde}.conc"), true, None)?),
        None => None,
    };
    let electrodo = match map.get("electrode") {
        Some(v) if es_truthy(v) => val_a_texto_raw(v),
        _ => red_trim.to_string(),
    };
    let solucion = match map.get("solution") {
        Some(v) if es_truthy(v) => val_a_texto_raw(v),
        _ => {
            if conc.is_some() {
                format!("{ox_trim} {} M", corto(conc))
            } else {
                format!("{ox_trim} 1 M")
            }
        }
    };
    let e0 = num(e0_val, &format!("{donde}.E0"), false, None)?;
    Ok(Semicelda {
        pareja,
        e0,
        n,
        electrodo,
        solucion,
        conc,
        reduccion,
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pila {
    pub anodo: Semicelda,
    pub catodo: Semicelda,
    pub n: u32,
    pub e0: f64,
    pub e: Option<f64>,
}

impl Pila {
    pub fn notacion(&self) -> String {
        let lado = |s: &Semicelda| -> String {
            let c = corto(s.conc);
            format!(
                "{} ({} M)",
                s.oxidada(),
                if c.is_empty() { "1" } else { c.as_str() }
            )
        };
        format!(
            "{}(s) | {} || {} | {}(s)",
            self.anodo.electrodo,
            lado(&self.anodo),
            lado(&self.catodo),
            self.catodo.electrodo
        )
    }

    pub fn delta_g(&self) -> f64 {
        -(f64::from(self.n)) * F * self.e0 / 1000.0
    }
}

pub(super) fn gcd_u64(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a.max(1)
}

pub fn pila(mut semiceldas: Vec<Semicelda>) -> Result<Pila, ErrorQuimica> {
    if semiceldas.len() != 2 {
        return Err(ErrorQuimica("galvanic_cell: dos semiceldas".to_string()));
    }
    semiceldas.sort_by(|a, b| a.e0.total_cmp(&b.e0));
    let mut it = semiceldas.into_iter();
    let anodo = it
        .next()
        .ok_or_else(|| ErrorQuimica("galvanic_cell: dos semiceldas".to_string()))?;
    let catodo = it
        .next()
        .ok_or_else(|| ErrorQuimica("galvanic_cell: dos semiceldas".to_string()))?;
    let g = gcd_u64(u64::from(anodo.n), u64::from(catodo.n));
    let n_u64 = u64::from(anodo.n)
        .checked_mul(u64::from(catodo.n))
        .map(|p| p / g)
        .ok_or_else(|| ErrorQuimica("galvanic_cell: n demasiado grande".to_string()))?;
    let n = u32::try_from(n_u64)
        .map_err(|_| ErrorQuimica("galvanic_cell: n demasiado grande".to_string()))?;
    let e0 = catodo.e0 - anodo.e0;
    let e = match (anodo.conc, catodo.conc) {
        (Some(ca), Some(cc)) => {
            let q = ca.powf(f64::from(n) / f64::from(anodo.n))
                / cc.powf(f64::from(n) / f64::from(catodo.n));
            Some(e0 - 0.05916 / f64::from(n) * q.log10())
        }
        _ => None,
    };
    Ok(Pila {
        anodo,
        catodo,
        n,
        e0,
        e,
    })
}

// --- Celdas unidad --------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct Celda {
    pub red: &'static str,
    pub sitios: Vec<(f64, f64, f64, &'static str)>,
    pub z: BTreeMap<&'static str, f64>,
    pub coordinacion: &'static str,
    pub empaquetamiento: Option<f64>,
    pub relacion: &'static str,
}

impl Celda {
    pub fn total(&self) -> f64 {
        self.z.values().sum()
    }
}

pub fn fraccion(x: f64, y: f64, z: f64) -> f64 {
    let bordes = [x, y, z]
        .into_iter()
        .filter(|&v| v == 0.0 || v == 1.0)
        .count() as i32;
    1.0 / 2.0_f64.powi(bordes)
}

pub fn celda_unidad(red: &str) -> Result<Celda, ErrorQuimica> {
    let mut vertices = Vec::with_capacity(8);
    for &x in &[0.0, 1.0] {
        for &y in &[0.0, 1.0] {
            for &z in &[0.0, 1.0] {
                vertices.push((x, y, z));
            }
        }
    }
    let caras = [
        (0.5, 0.5, 0.0),
        (0.5, 0.5, 1.0),
        (0.5, 0.0, 0.5),
        (0.5, 1.0, 0.5),
        (0.0, 0.5, 0.5),
        (1.0, 0.5, 0.5),
    ];
    let mut aristas = Vec::with_capacity(12);
    for &a in &[0.0, 0.5, 1.0] {
        for &b in &[0.0, 0.5, 1.0] {
            for &c in &[0.0, 0.5, 1.0] {
                let n_medios = [a, b, c].into_iter().filter(|&v| v == 0.5).count();
                if n_medios == 1 {
                    aristas.push((a, b, c));
                }
            }
        }
    }
    let centro = [(0.5, 0.5, 0.5)];

    let (red_st, sitios, coord, emp, rel) = match red {
        "sc" => (
            "sc",
            vertices.iter().map(|&(x, y, z)| (x, y, z, "A")).collect(),
            "6",
            Some(PI / 6.0),
            "a = 2r",
        ),
        "bcc" => (
            "bcc",
            vertices
                .iter()
                .chain(centro.iter())
                .map(|&(x, y, z)| (x, y, z, "A"))
                .collect(),
            "8",
            Some(PI * 3.0_f64.sqrt() / 8.0),
            "a = 4r/√3",
        ),
        "fcc" => (
            "fcc",
            vertices
                .iter()
                .chain(caras.iter())
                .map(|&(x, y, z)| (x, y, z, "A"))
                .collect(),
            "12",
            Some(PI / (3.0 * 2.0_f64.sqrt())),
            "a = 2√2 r",
        ),
        "nacl" => (
            "nacl",
            vertices
                .iter()
                .chain(caras.iter())
                .map(|&(x, y, z)| (x, y, z, "A"))
                .chain(
                    aristas
                        .iter()
                        .chain(centro.iter())
                        .map(|&(x, y, z)| (x, y, z, "B")),
                )
                .collect(),
            "6:6",
            None,
            "a = 2(r₊ + r₋)",
        ),
        "cscl" => (
            "cscl",
            vertices
                .iter()
                .map(|&(x, y, z)| (x, y, z, "A"))
                .chain(centro.iter().map(|&(x, y, z)| (x, y, z, "B")))
                .collect(),
            "8:8",
            None,
            "a√3 = 2(r₊ + r₋)",
        ),
        _ => {
            return Err(ErrorQuimica(format!(
                "unit_cell: red '{red}' (valen sc, bcc, fcc, nacl, cscl)"
            )));
        }
    };

    let mut z: BTreeMap<&'static str, f64> = BTreeMap::new();
    for &(x, y, zz, especie) in &sitios {
        *z.entry(especie).or_insert(0.0) += fraccion(x, y, zz);
    }
    Ok(Celda {
        red: red_st,
        sitios,
        z,
        coordinacion: coord,
        empaquetamiento: emp,
        relacion: rel,
    })
}

/// g/cm³: `Z·M / (N_A·a³)`. Con dos especies, `masa_molar` es la de la unidad fórmula.
pub fn densidad(celda: &Celda, a_pm: f64, masa_molar: f64) -> f64 {
    let unidades = if celda.z.len() == 1 {
        celda.z.get("A").copied().unwrap_or(0.0)
    } else {
        celda.z.values().copied().reduce(f64::min).unwrap_or(0.0)
    };
    unidades * masa_molar / (NA * (a_pm * 1e-10).powi(3))
}

// --- RMN -----------------------------------------------------------------------------------------------

pub const MULTIPLICIDAD: [(&str, usize); 7] = [
    ("s", 0),
    ("d", 1),
    ("t", 2),
    ("q", 3),
    ("quint", 4),
    ("sext", 5),
    ("sept", 6),
];

pub fn multiplicidad(clave: &str) -> Option<usize> {
    MULTIPLICIDAD
        .iter()
        .find(|&&(k, _)| k == clave)
        .map(|&(_, v)| v)
}

pub fn pascal(n: usize) -> Vec<u64> {
    let mut fila = vec![1u64];
    for _ in 0..n {
        let mut sig = Vec::with_capacity(fila.len() + 1);
        for i in 0..=fila.len() {
            let izq = if i == 0 { 0 } else { fila[i - 1] };
            let der = if i == fila.len() { 0 } else { fila[i] };
            sig.push(izq.saturating_add(der));
        }
        fila = sig;
    }
    fila
}

pub fn multiplete(desplazamiento: f64, vecinos: usize, j_hz: f64, mhz: f64) -> Vec<(f64, f64)> {
    let intensidades = pascal(vecinos);
    let total: f64 = intensidades.iter().map(|&v| v as f64).sum();
    let paso = j_hz / mhz;
    let centro = (intensidades.len() - 1) as f64 / 2.0;
    intensidades
        .into_iter()
        .enumerate()
        .map(|(i, v)| {
            (
                desplazamiento + (i as f64 - centro) * paso,
                v as f64 / total,
            )
        })
        .collect()
}

// --- Orgánica: prioridades CIP, R/S, Newman y silla ------------------------------------------------------

pub const GRUPOS_CIP: &[(&str, (u8, &[u8]))] = &[
    ("H", (1, &[])),
    ("D", (1, &[0])),
    ("CH3", (6, &[1, 1, 1])),
    ("C2H5", (6, &[6, 1, 1])),
    ("CH2CH3", (6, &[6, 1, 1])),
    ("Et", (6, &[6, 1, 1])),
    ("CH(CH3)2", (6, &[6, 6, 1])),
    ("iPr", (6, &[6, 6, 1])),
    ("C(CH3)3", (6, &[6, 6, 6])),
    ("tBu", (6, &[6, 6, 6])),
    ("C6H5", (6, &[6, 6, 6])),
    ("Ph", (6, &[6, 6, 6])),
    ("CH2OH", (6, &[8, 1, 1])),
    ("CHO", (6, &[8, 8, 1])),
    ("COOH", (6, &[8, 8, 8])),
    ("COCH3", (6, &[8, 8, 6])),
    ("CN", (6, &[7, 7, 7])),
    ("CH2NH2", (6, &[7, 1, 1])),
    ("CONH2", (6, &[8, 8, 7])),
    ("CH2Cl", (6, &[17, 1, 1])),
    ("CH2Br", (6, &[35, 1, 1])),
    ("CH2SH", (6, &[16, 1, 1])),
    ("CCl3", (6, &[17, 17, 17])),
    ("OH", (8, &[1])),
    ("OCH3", (8, &[6])),
    ("NH2", (7, &[1, 1])),
    ("NHCH3", (7, &[6, 1])),
    ("N(CH3)2", (7, &[6, 6])),
    ("NH3^+", (7, &[1, 1, 1])),
    ("NO2", (7, &[8, 8, 8])),
    ("SH", (16, &[1])),
    ("F", (9, &[])),
    ("Cl", (17, &[])),
    ("Br", (35, &[])),
    ("I", (53, &[])),
];

pub fn grupo_cip(nombre: &str) -> Option<(u8, &'static [u8])> {
    GRUPOS_CIP
        .iter()
        .find(|&&(k, _)| k == nombre)
        .map(|&(_, v)| v)
}

pub(super) fn clave_cip(grupo: &str) -> Result<(u8, Vec<u8>), ErrorQuimica> {
    let Some((z, lista_z)) = grupo_cip(grupo.trim()) else {
        return Err(ErrorQuimica(format!(
            "no sé la prioridad CIP de '{grupo}': indicá priorities (de mayor a menor)"
        )));
    };
    let mut ord = lista_z.to_vec();
    ord.sort_by(|a, b| b.cmp(a));
    Ok((z, ord))
}

pub fn prioridades(grupos: &[&str]) -> Result<Vec<usize>, ErrorQuimica> {
    let mut claves = Vec::with_capacity(grupos.len());
    for &g in grupos {
        claves.push(clave_cip(g)?);
    }
    let unicas: BTreeSet<&(u8, Vec<u8>)> = claves.iter().collect();
    if unicas.len() != claves.len() {
        return Err(ErrorQuimica(format!(
            "dos grupos empatan en la primera esfera ({}): indicá priorities",
            grupos.join(", ")
        )));
    }
    let mut orden: Vec<usize> = (0..grupos.len()).collect();
    orden.sort_by(|&a, &b| claves[b].cmp(&claves[a]));
    let mut rango = vec![0usize; grupos.len()];
    for (puesto, i) in orden.into_iter().enumerate() {
        rango[i] = puesto + 1;
    }
    Ok(rango)
}

pub(super) fn coord_fischer(lugar: &str) -> Option<(i32, i32)> {
    match lugar {
        "top" => Some((0, 1)),
        "right" => Some((1, 0)),
        "bottom" => Some((0, -1)),
        "left" => Some((-1, 0)),
        _ => None,
    }
}

pub fn configuracion_fischer(por_lugar: &[(&str, usize)]) -> Result<&'static str, ErrorQuimica> {
    if por_lugar.len() != 4 {
        return Err(ErrorQuimica(
            "Fischer: las prioridades son 1, 2, 3 y 4, una por lugar".to_string(),
        ));
    }
    let mut lugar_de: [&str; 4] = [""; 4];
    let mut coords: [(i32, i32); 4] = [(0, 0); 4];
    let mut vistos = [false; 4];
    let mut lugares_vistos: BTreeSet<&str> = BTreeSet::new();
    for &(sitio, prio) in por_lugar {
        let Some(c) = coord_fischer(sitio) else {
            return Err(ErrorQuimica(
                "Fischer: las prioridades son 1, 2, 3 y 4, una por lugar".to_string(),
            ));
        };
        if !(1..=4).contains(&prio) || !lugares_vistos.insert(sitio) || vistos[prio - 1] {
            return Err(ErrorQuimica(
                "Fischer: las prioridades son 1, 2, 3 y 4, una por lugar".to_string(),
            ));
        }
        vistos[prio - 1] = true;
        lugar_de[prio - 1] = sitio;
        coords[prio - 1] = c;
    }
    let (x1, y1) = coords[0];
    let (x2, y2) = coords[1];
    let (x3, y3) = coords[2];
    let giro = (x2 - x1) * (y3 - y1) - (y2 - y1) * (x3 - x1);
    let mut horario = giro < 0;
    if lugar_de[3] == "left" || lugar_de[3] == "right" {
        horario = !horario;
    }
    Ok(if horario { "R" } else { "S" })
}

pub fn conformacion_newman(diedro: f64) -> String {
    let d = ((diedro + 180.0).rem_euclid(360.0) - 180.0).abs();
    if d < 15.0 {
        "eclipsada (sinperiplanar)".to_string()
    } else if (d - 60.0).abs() < 15.0 {
        "alternada gauche".to_string()
    } else if (d - 120.0).abs() < 15.0 {
        "eclipsada (anticlinal)".to_string()
    } else if d > 165.0 {
        "alternada anti".to_string()
    } else {
        format!("diedro de {}°", fmt_g_py(d))
    }
}

pub const VALORES_A: &[(&str, f64)] = &[
    ("CH3", 7.3),
    ("C2H5", 7.5),
    ("CH2CH3", 7.5),
    ("Et", 7.5),
    ("CH(CH3)2", 9.2),
    ("iPr", 9.2),
    ("C(CH3)3", 21.0),
    ("tBu", 21.0),
    ("C6H5", 12.6),
    ("Ph", 12.6),
    ("OH", 3.9),
    ("OCH3", 2.5),
    ("NH2", 5.9),
    ("F", 1.0),
    ("Cl", 2.2),
    ("Br", 2.0),
    ("I", 1.8),
    ("CN", 0.8),
    ("COOH", 5.9),
    ("CHO", 3.0),
    ("H", 0.0),
];

pub fn valor_a(grupo: &str) -> Option<f64> {
    VALORES_A
        .iter()
        .find(|&&(k, _)| k == grupo)
        .map(|&(_, v)| v)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SustituyenteSilla {
    pub position: u8,
    pub group: String,
    pub axial: bool,
    pub blank: bool,
}

pub fn axial_arriba(carbono: u8) -> bool {
    carbono % 2 == 1
}

pub fn cara(carbono: u8, axial: bool) -> &'static str {
    if axial == axial_arriba(carbono) {
        "arriba"
    } else {
        "abajo"
    }
}

pub fn costo_axial(sustituyentes: &[SustituyenteSilla]) -> Result<f64, ErrorQuimica> {
    let mut total = 0.0_f64;
    for s in sustituyentes {
        if s.axial {
            let val = valor_a(&s.group)
                .ok_or_else(|| ErrorQuimica(format!("chair: no hay valor A para '{}'", s.group)))?;
            total += val;
        }
    }
    Ok(total)
}

pub fn relacion_cis_trans(sustituyentes: &[SustituyenteSilla]) -> Option<&'static str> {
    let distintos: Vec<&SustituyenteSilla> =
        sustituyentes.iter().filter(|s| s.group != "H").collect();
    if distintos.len() != 2 {
        return None;
    }
    let a = distintos[0];
    let b = distintos[1];
    Some(if cara(a.position, a.axial) == cara(b.position, b.axial) {
        "cis"
    } else {
        "trans"
    })
}
