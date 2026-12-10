use super::*;

// --- 1. Molécula -----------------------------------------------------------------------------------------

pub(super) struct Atomo {
    pub(super) id: String,
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) el: String,
    pub(super) carga: Option<Value>,
    pub(super) pares: usize,
    pub(super) radicales: usize,
    pub(super) blanco: bool,
    pub(super) mostrar: bool,
    pub(super) nota: String,
    pub(super) vecinos: Vec<usize>,
    /// Cómo se ubica: dado, o por la disposición automática.
    pub(super) origen: Origen,
    /// `from` cuya posición falta calcular (la base sin ubicar, o sin `angle`).
    pub(super) relativo: Option<Relativo>,
}

/// Cómo se ubica un átomo. El índice es el de `atoms`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Origen {
    /// `at`, `from` con `angle`, el primero (en el origen) o un vértice de un anillo.
    Dado,
    /// Sin `at` ni `from`.
    Libre(usize),
    /// `from` sin `angle`.
    Desde(usize),
}

impl Atomo {
    pub(super) fn new(id: String, x: f64, y: f64) -> Self {
        Self {
            id,
            x,
            y,
            el: "C".to_string(),
            carga: None,
            pares: 0,
            radicales: 0,
            blanco: false,
            mostrar: false,
            nota: String::new(),
            vecinos: Vec::new(),
            origen: Origen::Dado,
            relativo: None,
        }
    }
}

pub(super) struct Enlace {
    pub(super) a: usize,
    pub(super) b: usize,
    pub(super) orden: f64,
    pub(super) estereo: Option<String>,
    pub(super) dashed: bool,
    pub(super) blank: bool,
}

pub(super) struct Anillo {
    pub(super) ids: Vec<usize>,
    pub(super) cx: f64,
    pub(super) cy: f64,
    pub(super) n: usize,
    pub(super) aromatico: bool,
    /// Sin `center`: lo ubica la disposición automática.
    pub(super) auto: bool,
    /// Si tenía `clockwise` (para reescribirlo).
    pub(super) tenia_horario: bool,
    pub(super) plantilla: Option<Plantilla>,
}

pub(super) fn carga_texto(carga: &Option<Value>) -> String {
    let Some(v) = carga else {
        return String::new();
    };
    match v {
        Value::Null | Value::Bool(_) => String::new(),
        Value::Number(num_val) => {
            let Some(f) = num_val.as_f64() else {
                return String::new();
            };
            if !f.is_finite() || f == 0.0 {
                return String::new();
            }
            let n = f as i64;
            if n == 0 {
                return String::new();
            }
            let signo = if n > 0 { "+" } else { "−" };
            if n.unsigned_abs() == 1 {
                signo.to_string()
            } else {
                format!("{}{signo}", n.unsigned_abs())
            }
        }
        Value::String(s) => {
            if s.is_empty() {
                String::new()
            } else {
                s.replace('-', "−")
            }
        }
        otro => {
            let s = valor_str(otro);
            if s.is_empty() || s == "0" {
                String::new()
            } else {
                s.replace('-', "−")
            }
        }
    }
}

pub(super) const MAX_ATOMOS_MOL: usize = 256;
pub(super) const MAX_ANILLOS_MOL: usize = 64;
pub(super) const MAX_ENLACES_MOL: usize = 512;
pub(super) const MAX_COORD_MOL: f64 = 100_000.0;

pub(super) struct Molecula {
    pub(super) donde: String,
    pub(super) atomos: Vec<Atomo>,
    pub(super) indices: HashMap<String, usize>,
    pub(super) alias: HashMap<String, String>,
    pub(super) enlaces: Vec<Enlace>,
    pub(super) anillos: Vec<Anillo>,
    /// Recalcular también los `angle` de los `from` y los `center` de los anillos.
    pub(super) todas: bool,
    /// Desde qué átomo ubicó cada uno la disposición automática.
    pub(super) padre: Vec<Option<usize>>,
}

impl Molecula {
    pub(super) fn from_bloque(b: &Bloque, donde: &str) -> Result<Self, ErrorDiagrama> {
        Self::leer(b, donde, false)
    }

    pub(super) fn leer(b: &Bloque, donde: &str, todas: bool) -> Result<Self, ErrorDiagrama> {
        let mut m = Self {
            donde: donde.to_string(),
            atomos: Vec::new(),
            indices: HashMap::new(),
            alias: HashMap::new(),
            enlaces: Vec::new(),
            anillos: Vec::new(),
            todas,
            padre: Vec::new(),
        };
        if let Some(rings) = opt_lista(b, "rings", &format!("{donde}.rings"))? {
            if rings.len() > MAX_ANILLOS_MOL {
                return Err(ErrorDiagrama::new(format!(
                    "{donde}: demasiados anillos ({}; el máximo es {MAX_ANILLOS_MOL})",
                    rings.len()
                )));
            }
            for (i, anillo) in rings.iter().enumerate() {
                m.agregar_anillo(anillo, i)?;
                if m.atomos.len() > MAX_ATOMOS_MOL {
                    return Err(ErrorDiagrama::new(format!(
                        "{donde}: demasiados átomos (máximo {MAX_ATOMOS_MOL})"
                    )));
                }
            }
        }
        if let Some(atoms) = opt_lista(b, "atoms", &format!("{donde}.atoms"))? {
            if m.atomos.len() + atoms.len() > MAX_ATOMOS_MOL {
                return Err(ErrorDiagrama::new(format!(
                    "{donde}: demasiados átomos ({}; el máximo es {MAX_ATOMOS_MOL})",
                    m.atomos.len() + atoms.len()
                )));
            }
            for (i, dato) in atoms.iter().enumerate() {
                m.agregar_atomo(dato, i)?;
            }
        }
        if let Some(bonds) = opt_lista(b, "bonds", &format!("{donde}.bonds"))? {
            if m.enlaces.len() + bonds.len() > MAX_ENLACES_MOL {
                return Err(ErrorDiagrama::new(format!(
                    "{donde}: demasiados enlaces ({}; el máximo es {MAX_ENLACES_MOL})",
                    m.enlaces.len() + bonds.len()
                )));
            }
            for (i, dato) in bonds.iter().enumerate() {
                m.agregar_enlace(dato, &i.to_string())?;
            }
        }
        if m.atomos.is_empty() {
            return Err(ErrorDiagrama::new(format!(
                "{donde}: faltan atoms (o rings)"
            )));
        }
        for e in &m.enlaces {
            m.atomos[e.a].vecinos.push(e.b);
            m.atomos[e.b].vecinos.push(e.a);
        }
        if m.atomos.iter().any(|a| a.x.is_nan()) || m.anillos.iter().any(|a| a.auto) {
            m.disponer();
        }
        Ok(m)
    }

    /// Ubica los átomos y los anillos que no tienen posición.
    pub(super) fn disponer(&mut self) {
        let entrada = Entrada {
            pos: self
                .atomos
                .iter()
                .map(|a| (!a.x.is_nan()).then_some((a.x, a.y)))
                .collect(),
            enlaces: self.enlaces.iter().map(|e| (e.a, e.b, e.orden)).collect(),
            anillos: self
                .anillos
                .iter()
                .map(|a| AnilloDado {
                    ids: a.ids.clone(),
                    auto: a.auto,
                })
                .collect(),
            relativos: self
                .atomos
                .iter()
                .map(|a| if a.x.is_nan() { a.relativo } else { None })
                .collect(),
        };
        let s = disposicion::disponer(&entrada);
        for (a, p) in self.atomos.iter_mut().zip(&s.pos) {
            if a.x.is_nan() {
                (a.x, a.y) = *p;
            }
        }
        for (an, pl) in self.anillos.iter_mut().zip(s.anillos) {
            if an.auto {
                if let Some(pl) = pl {
                    (an.cx, an.cy) = pl.centro;
                }
                an.plantilla = pl;
            }
        }
        self.padre = s.padre;
    }

    /// Un átomo sin posición (o el que ya tiene ese id).
    pub(super) fn nuevo_libre(&mut self, id: &str) -> usize {
        let clave = self.alias.get(id).map_or(id, String::as_str);
        if let Some(&idx) = self.indices.get(clave) {
            return idx;
        }
        let idx = self.atomos.len();
        self.atomos
            .push(Atomo::new(id.to_string(), f64::NAN, f64::NAN));
        self.indices.insert(id.to_string(), idx);
        idx
    }

    pub(super) fn atomo_idx(&self, id: &str) -> Result<usize, ErrorDiagrama> {
        let clave = self.alias.get(id).map_or(id, String::as_str);
        self.indices
            .get(clave)
            .copied()
            .ok_or_else(|| ErrorDiagrama::new(format!("{}: no hay un átomo '{id}'", self.donde)))
    }

    pub(super) fn nuevo(&mut self, id: &str, x: f64, y: f64) -> usize {
        // El id de un átomo todavía sin posición (de un anillo sin `center`): se la da.
        if let Some(&idx) = self.indices.get(id) {
            if self.atomos[idx].x.is_nan() {
                self.atomos[idx].x = x;
                self.atomos[idx].y = y;
                self.atomos[idx].origen = Origen::Dado;
                self.atomos[idx].relativo = None;
                return idx;
            }
        }
        for (idx, a) in self.atomos.iter().enumerate() {
            if (a.x - x).hypot(a.y - y) < 0.05 {
                self.alias.insert(id.to_string(), a.id.clone());
                return idx;
            }
        }
        let idx = self.atomos.len();
        self.atomos.push(Atomo::new(id.to_string(), x, y));
        self.indices.insert(id.to_string(), idx);
        idx
    }

    pub(super) fn agregar_anillo(&mut self, dato: &Value, i: usize) -> Result<(), ErrorDiagrama> {
        let map = dato.as_object().ok_or_else(|| {
            ErrorDiagrama::new(format!("{}.rings[{i}]: {{size, center, ids}}", self.donde))
        })?;
        let n_i64 = match map.get("size") {
            None | Some(Value::Null) => 6,
            Some(v) => entero(v, &format!("{}.rings[{i}].size", self.donde))?,
        };
        if !(3..=8).contains(&n_i64) {
            return Err(ErrorDiagrama::new(format!(
                "{}.rings[{i}].size: de 3 a 8 átomos",
                self.donde
            )));
        }
        let n = n_i64 as usize;
        // Sin `center`, el primero va en el origen y los demás los ubica la disposición
        // automática.
        let sin_centro = matches!(map.get("center"), None | Some(Value::Null));
        let auto = i > 0 && (sin_centro || self.todas);
        let (cx, cy) = match map.get("center") {
            _ if auto => (f64::NAN, f64::NAN),
            None | Some(Value::Null) => (0.0, 0.0),
            Some(v) => par_coords(v, &format!("{}.rings[{i}].center", self.donde))?,
        };
        let inicio =
            opt_num(map, "start", &format!("{}.rings[{i}].start", self.donde))?.unwrap_or(90.0);
        let sentido = if booleano(map, "clockwise", false) {
            -1.0
        } else {
            1.0
        };
        let ids: Vec<String> = match map.get("ids") {
            None | Some(Value::Null) => (0..n).map(|k| format!("r{i}_{k}")).collect(),
            Some(Value::Array(arr)) if arr.is_empty() => {
                (0..n).map(|k| format!("r{i}_{k}")).collect()
            }
            Some(Value::Array(arr)) => arr.iter().map(valor_str).collect(),
            Some(_) => {
                return Err(ErrorDiagrama::new(format!(
                    "{}.rings[{i}].ids: tienen que ser {n}",
                    self.donde
                )));
            }
        };
        if ids.len() != n {
            return Err(ErrorDiagrama::new(format!(
                "{}.rings[{i}].ids: tienen que ser {n}",
                self.donde
            )));
        }
        let mut vistos = std::collections::HashSet::with_capacity(n);
        for id in &ids {
            if !vistos.insert(id.as_str()) {
                return Err(ErrorDiagrama::new(format!(
                    "{}.rings[{i}].ids: identificador duplicado {id:?}",
                    self.donde
                )));
            }
        }
        let radio = 1.0 / (2.0 * (PI / n as f64).sin());
        let elementos = map.get("el").and_then(Value::as_array);
        let mut reales_idx = Vec::with_capacity(n);
        let mut reales_id = Vec::with_capacity(n);
        for (k, id) in ids.iter().enumerate() {
            let idx = if auto {
                self.nuevo_libre(id)
            } else {
                let ang = (inicio + sentido * 360.0 * k as f64 / n as f64).to_radians();
                let vx = cx + radio * ang.cos();
                let vy = cy + radio * ang.sin();
                if !vx.is_finite() || !vy.is_finite() {
                    return Err(ErrorDiagrama::new(format!(
                        "{}.rings[{i}]: coordenadas fuera de rango",
                        self.donde
                    )));
                }
                self.nuevo(id, vx, vy)
            };
            if let Some(el_arr) = elementos {
                if let Some(el_val) = el_arr.get(k) {
                    if es_truthy_val(el_val) {
                        self.atomos[idx].el = valor_str(el_val);
                    }
                }
            }
            reales_idx.push(idx);
            reales_id.push(self.atomos[idx].id.clone());
        }
        let kekule = booleano(map, "kekule", false);
        for k in 0..n {
            let mut bond_map = serde_json::Map::new();
            bond_map.insert("from".to_string(), Value::String(reales_id[k].clone()));
            bond_map.insert(
                "to".to_string(),
                Value::String(reales_id[(k + 1) % n].clone()),
            );
            bond_map.insert(
                "order".to_string(),
                Value::from(if kekule && k % 2 == 0 { 2 } else { 1 }),
            );
            self.agregar_enlace(&Value::Object(bond_map), &format!("rings[{i}]"))?;
        }
        let aromatico = booleano(map, "aromatic", false);
        self.anillos.push(Anillo {
            ids: reales_idx,
            cx,
            cy,
            n,
            aromatico,
            auto,
            tenia_horario: map.contains_key("clockwise"),
            plantilla: None,
        });
        Ok(())
    }

    pub(super) fn agregar_atomo(&mut self, dato: &Value, i: usize) -> Result<(), ErrorDiagrama> {
        let owned_map;
        let map = match dato {
            Value::String(s) => {
                let mut m = serde_json::Map::new();
                m.insert("el".to_string(), Value::String(s.clone()));
                owned_map = m;
                &owned_map
            }
            Value::Object(m) => m,
            _ => {
                return Err(ErrorDiagrama::new(format!(
                    "{}.atoms[{i}]: {{id, el, at: [x, y]}} o {{id, el, from, angle}}",
                    self.donde
                )));
            }
        };
        let id = map
            .get("id")
            .filter(|v| !v.is_null())
            .map(valor_str)
            .unwrap_or_else(|| format!("a{i}"));
        let clave = self.alias.get(&id).map_or(id.as_str(), String::as_str);
        let existente = self.indices.contains_key(clave)
            && !map.contains_key("at")
            && !map.contains_key("from");

        let idx = if existente {
            self.atomo_idx(&id)?
        } else if let Some(at_val) = map.get("at") {
            let (x, y) = par_coords(at_val, &format!("{}.atoms[{i}].at", self.donde))?;
            self.nuevo(&id, x, y)
        } else if let Some(from_val) = map.get("from") {
            let from_id = valor_str(from_val);
            let base_idx = self.atomo_idx(&from_id)?;
            let base_x = self.atomos[base_idx].x;
            let base_y = self.atomos[base_idx].y;
            let base_id = self.atomos[base_idx].id.clone();
            let angulo = opt_num(map, "angle", &format!("{}.atoms[{i}].angle", self.donde))?;
            let largo = opt_num(map, "length", &format!("{}.atoms[{i}].length", self.donde))?
                .unwrap_or(1.0);
            let angulo = angulo.filter(|_| !self.todas);
            let new_idx = match angulo {
                // Sin `angle`, o con la base todavía sin ubicar: la disposición automática.
                Some(a) if !base_x.is_nan() => {
                    let ang = a.to_radians();
                    let new_x = base_x + largo * ang.cos();
                    let new_y = base_y + largo * ang.sin();
                    if !new_x.is_finite() || !new_y.is_finite() {
                        return Err(ErrorDiagrama::new(format!(
                            "{}.atoms[{i}]: coordenadas fuera de rango",
                            self.donde
                        )));
                    }
                    self.nuevo(&id, new_x, new_y)
                }
                _ => {
                    if !largo.is_finite() || largo.abs() > MAX_COORD_MOL {
                        return Err(ErrorDiagrama::new(format!(
                            "{}.atoms[{i}]: coordenadas fuera de rango",
                            self.donde
                        )));
                    }
                    let idx = self.nuevo_libre(&id);
                    self.atomos[idx].relativo = Some(Relativo {
                        base: base_idx,
                        angulo,
                        largo,
                    });
                    if angulo.is_none() {
                        self.atomos[idx].origen = Origen::Desde(i);
                    }
                    idx
                }
            };
            let new_id = self.atomos[new_idx].id.clone();

            let crear_enlace = match map.get("bond") {
                None => true,
                Some(v) => es_truthy_val(v),
            };
            if crear_enlace {
                let mut bond_map = serde_json::Map::new();
                bond_map.insert("from".to_string(), Value::String(base_id));
                bond_map.insert("to".to_string(), Value::String(new_id));
                match map.get("bond") {
                    None => {
                        bond_map.insert("order".to_string(), Value::from(1));
                    }
                    Some(Value::Object(bm)) => {
                        for (k, v) in bm {
                            bond_map.insert(k.clone(), v.clone());
                        }
                    }
                    Some(v) => {
                        bond_map.insert("order".to_string(), v.clone());
                    }
                }
                self.agregar_enlace(&Value::Object(bond_map), &format!("atoms[{i}]"))?;
            }
            new_idx
        } else if self.atomos.is_empty() {
            self.nuevo(&id, 0.0, 0.0)
        } else {
            // Sin posición: la disposición automática, según los enlaces.
            let idx = self.nuevo_libre(&id);
            self.atomos[idx].origen = Origen::Libre(i);
            idx
        };

        if let Some(el_val) = map.get("el").or_else(|| map.get("label")) {
            if !el_val.is_null() {
                self.atomos[idx].el = valor_str(el_val);
            }
        }
        if let Some(c_val) = map.get("charge") {
            self.atomos[idx].carga = Some(c_val.clone());
        }
        if let Some(lp_val) = map.get("lonePairs").filter(|v| !v.is_null()) {
            let lp = entero(lp_val, &format!("{}.atoms[{i}].lonePairs", self.donde))?;
            if !(0..=MAX_PUNTOS_LEWIS).contains(&lp) {
                return Err(ErrorDiagrama::new(format!(
                    "{}.atoms[{i}].lonePairs: tiene que estar entre 0 y {MAX_PUNTOS_LEWIS}",
                    self.donde
                )));
            }
            self.atomos[idx].pares = lp as usize;
        }
        if let Some(rad_val) = map.get("radical").filter(|v| !v.is_null()) {
            let rad = entero(rad_val, &format!("{}.atoms[{i}].radical", self.donde))?;
            if !(0..=MAX_PUNTOS_LEWIS).contains(&rad) {
                return Err(ErrorDiagrama::new(format!(
                    "{}.atoms[{i}].radical: tiene que estar entre 0 y {MAX_PUNTOS_LEWIS}",
                    self.donde
                )));
            }
            self.atomos[idx].radicales = rad as usize;
        }
        self.atomos[idx].blanco = booleano(map, "blank", self.atomos[idx].blanco);
        self.atomos[idx].mostrar = booleano(map, "show", self.atomos[idx].mostrar);
        if let Some(note_val) = map.get("note") {
            if es_truthy_val(note_val) {
                self.atomos[idx].nota = valor_str(note_val);
            } else {
                self.atomos[idx].nota.clear();
            }
        }
        Ok(())
    }

    pub(super) fn agregar_enlace(
        &mut self,
        dato: &Value,
        donde_bond: &str,
    ) -> Result<(), ErrorDiagrama> {
        let owned_map;
        let map = match dato {
            Value::Array(arr) => {
                if arr.len() < 2 {
                    return Err(ErrorDiagrama::new(format!(
                        "{}.bonds[{donde_bond}]: [a, b] o [a, b, orden]",
                        self.donde
                    )));
                }
                let mut m = serde_json::Map::new();
                m.insert("from".to_string(), arr[0].clone());
                m.insert("to".to_string(), arr[1].clone());
                if let Some(ord) = arr.get(2) {
                    m.insert("order".to_string(), ord.clone());
                }
                owned_map = m;
                &owned_map
            }
            Value::Object(m) => m,
            _ => {
                return Err(ErrorDiagrama::new(format!(
                    "{}.bonds[{donde_bond}]: [a, b, orden] o {{from, to, order, stereo}}",
                    self.donde
                )));
            }
        };
        let a_id = map
            .get("from")
            .or_else(|| map.get("a"))
            .filter(|v| !v.is_null())
            .map(valor_str)
            .unwrap_or_else(|| "None".to_string());
        let b_id = map
            .get("to")
            .or_else(|| map.get("b"))
            .filter(|v| !v.is_null())
            .map(valor_str)
            .unwrap_or_else(|| "None".to_string());
        let a_idx = self.atomo_idx(&a_id)?;
        let b_idx = self.atomo_idx(&b_id)?;

        let orden = match map.get("order") {
            None | Some(Value::Null) => 1.0,
            Some(Value::Bool(true)) => 1.0,
            Some(v) => match num(v, &format!("{}.bonds[{donde_bond}].order", self.donde)) {
                Ok(x) => x,
                Err(_) => {
                    return Err(ErrorDiagrama::new(format!(
                        "{}.bonds[{donde_bond}].order: 1, 2, 3, 1.5 (resonancia) o 0.5 (parcial)",
                        self.donde
                    )));
                }
            },
        };
        if !matches!(orden, 0.5 | 1.0 | 1.5 | 2.0 | 3.0) {
            return Err(ErrorDiagrama::new(format!(
                "{}.bonds[{donde_bond}].order: 1, 2, 3, 1.5 (resonancia) o 0.5 (parcial)",
                self.donde
            )));
        }

        let estereo = match map.get("stereo") {
            None | Some(Value::Null) => None,
            Some(Value::String(s)) if s == "wedge" || s == "hash" => Some(s.clone()),
            Some(_) => {
                return Err(ErrorDiagrama::new(format!(
                    "{}.bonds[{donde_bond}].stereo: wedge (cuña) o hash (rayas)",
                    self.donde
                )));
            }
        };

        let nuevo = Enlace {
            a: a_idx,
            b: b_idx,
            orden,
            estereo,
            dashed: booleano(map, "dashed", false),
            blank: booleano(map, "blank", false),
        };
        for e in &mut self.enlaces {
            if (e.a == a_idx && e.b == b_idx) || (e.a == b_idx && e.b == a_idx) {
                *e = nuevo;
                return Ok(());
            }
        }
        self.enlaces.push(nuevo);
        Ok(())
    }
}

pub(super) fn atomo_visible(a: &Atomo, esqueletal: bool) -> bool {
    !esqueletal
        || a.el != "C"
        || a.mostrar
        || a.blanco
        || !carga_texto(&a.carga).is_empty()
        || a.pares > 0
        || a.radicales > 0
        || a.vecinos.is_empty()
}

pub(super) fn semiejes(a: &Atomo, esqueletal: bool, size: f64) -> Punto {
    if !atomo_visible(a, esqueletal) {
        return (0.0, 0.0);
    }
    if a.blanco {
        return (9.0, 9.0);
    }
    (ancho_formula(&a.el, size) / 2.0 + 1.5, size * 0.62)
}

pub(super) fn salida(hw: f64, hh: f64, ux: f64, uy: f64) -> f64 {
    if hw == 0.0 || (ux.abs() <= 1e-9 && uy.abs() <= 1e-9) {
        return 0.0;
    }
    let tx = if ux.abs() > 1e-9 {
        hw / ux.abs()
    } else {
        f64::INFINITY
    };
    let ty = if uy.abs() > 1e-9 {
        hh / uy.abs()
    } else {
        f64::INFINITY
    };
    let m = tx.min(ty);
    if m.is_finite() {
        m + 2.0
    } else {
        0.0
    }
}

pub(super) fn par_ordenado(a: usize, b: usize) -> (usize, usize) {
    if a <= b {
        (a, b)
    } else {
        (b, a)
    }
}

pub(super) fn dibujar_molecula(
    c: &mut Lienzo,
    b: &Bloque,
    donde: &str,
) -> Result<Punto, ErrorDiagrama> {
    let m = Molecula::from_bloque(b, donde)?;
    let largo = opt_num(b, "bondLength", &format!("{donde}.bondLength"))?.unwrap_or(34.0);
    if !(largo > 0.0 && largo.is_finite()) {
        return Err(ErrorDiagrama::new(format!(
            "{donde}.bondLength: tiene que ser positivo"
        )));
    }
    let esqueletal = booleano(b, "skeletal", false);
    let size = opt_num(b, "fontSize", &format!("{donde}.fontSize"))?.unwrap_or(12.0);
    if !(size > 0.0 && size <= MAX_FONT_SIZE_MOL && size.is_finite()) {
        return Err(ErrorDiagrama::new(format!(
            "{donde}.fontSize: tiene que ser positivo y como máximo {MAX_FONT_SIZE_MOL}"
        )));
    }
    let pos: Vec<Punto> = m
        .atomos
        .iter()
        .map(|a| (a.x * largo, -a.y * largo))
        .collect();
    if pos.iter().any(|&(x, y)| {
        !x.is_finite() || !y.is_finite() || x.abs() > MAX_COORD_MOL || y.abs() > MAX_COORD_MOL
    }) {
        return Err(ErrorDiagrama::new(format!(
            "{donde}: coordenadas escaladas fuera de rango"
        )));
    }
    let mut sub = c.sub_lienzo();
    let trazo = c.pal.stroke_main.clone();

    let mut centros_anillo: HashMap<(usize, usize), Punto> = HashMap::new();
    for an in &m.anillos {
        let (acx, acy) = (an.cx * largo, -an.cy * largo);
        if !acx.is_finite() || !acy.is_finite() {
            return Err(ErrorDiagrama::new(format!(
                "{donde}: coordenadas de anillo fuera de rango"
            )));
        }
        for i in 0..an.ids.len() {
            let key = par_ordenado(an.ids[i], an.ids[(i + 1) % an.ids.len()]);
            centros_anillo.insert(key, (acx, acy));
        }
    }
    let mut puntos_extra: Vec<Punto> = Vec::new();

    for e in &m.enlaces {
        let a = &m.atomos[e.a];
        let z = &m.atomos[e.b];
        let (x1, y1) = pos[e.a];
        let (x2, y2) = pos[e.b];
        let dist = {
            let d = (x2 - x1).hypot(y2 - y1);
            if !d.is_finite() {
                return Err(ErrorDiagrama::new(format!(
                    "{donde}: distancia entre átomos fuera de rango"
                )));
            }
            if d == 0.0 {
                1.0
            } else {
                d
            }
        };
        let (ux, uy) = ((x2 - x1) / dist, (y2 - y1) / dist);
        let (hw1, hh1) = semiejes(a, esqueletal, size);
        let (hw2, hh2) = semiejes(z, esqueletal, size);
        if !hw1.is_finite() || !hh1.is_finite() || !hw2.is_finite() || !hh2.is_finite() {
            return Err(ErrorDiagrama::new(format!(
                "{donde}: tamaño de etiqueta fuera de rango"
            )));
        }
        let s1 = salida(hw1, hh1, ux, uy);
        let s2 = salida(hw2, hh2, ux, uy);
        let (ax, ay) = (x1 + ux * s1, y1 + uy * s1);
        let (bx, by) = (x2 - ux * s2, y2 - uy * s2);
        if !ax.is_finite()
            || !ay.is_finite()
            || !bx.is_finite()
            || !by.is_finite()
            || !(bx - ax).is_finite()
            || !(by - ay).is_finite()
        {
            return Err(ErrorDiagrama::new(format!(
                "{donde}: extremos de enlace fuera de rango"
            )));
        }
        let (px, py) = (-uy, ux);
        let guiones = if e.dashed || e.orden == 0.5 {
            r#" stroke-dasharray="4 3""#
        } else {
            ""
        };
        if e.blank {
            sub.add(format!(
                r#"<line x1="{ax:.1}" y1="{ay:.1}" x2="{bx:.1}" y2="{by:.1}" stroke="{}" stroke-width="1" stroke-dasharray="2 3"/>"#,
                c.pal.stroke_muted
            ));
            continue;
        }
        if e.estereo.as_deref() == Some("wedge") {
            sub.add(format!(
                r#"<polygon points="{ax:.1},{ay:.1} {:.1},{:.1} {:.1},{:.1}" fill="{trazo}" stroke="{trazo}" stroke-width="0.6"/>"#,
                bx + px * 3.6,
                by + py * 3.6,
                bx - px * 3.6,
                by - py * 3.6
            ));
            continue;
        }
        if e.estereo.as_deref() == Some("hash") {
            for k in 1..=7 {
                let t = k as f64 / 7.0;
                let (hx, hy) = (ax + (bx - ax) * t, ay + (by - ay) * t);
                let ancho = 0.6 + 3.2 * t;
                sub.add(format!(
                    r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{trazo}" stroke-width="1.1"/>"#,
                    hx + px * ancho,
                    hy + py * ancho,
                    hx - px * ancho,
                    hy - py * ancho
                ));
            }
            continue;
        }

        let emitir_linea = |lienzo: &mut Lienzo,
                            lx1: f64,
                            ly1: f64,
                            lx2: f64,
                            ly2: f64,
                            extra: &str| {
            lienzo.add(format!(
                r#"<line x1="{lx1:.1}" y1="{ly1:.1}" x2="{lx2:.1}" y2="{ly2:.1}" stroke="{trazo}" stroke-width="1.5" stroke-linecap="round"{extra}/>"#
            ));
        };

        let orden = e.orden;
        let centro = centros_anillo.get(&par_ordenado(e.a, e.b)).copied();
        if (orden == 2.0 || orden == 1.5) && centro.is_some() {
            let centro_pt = centro.unwrap_or((0.0, 0.0));
            emitir_linea(&mut sub, ax, ay, bx, by, "");
            let (mx, my) = (ax + (bx - ax) * 0.5, ay + (by - ay) * 0.5);
            let hacia = if (centro_pt.0 - mx) * px + (centro_pt.1 - my) * py > 0.0 {
                1.0
            } else {
                -1.0
            };
            let o = 5.0 * hacia;
            let recorte = 0.16;
            emitir_linea(
                &mut sub,
                ax + (bx - ax) * recorte + px * o,
                ay + (by - ay) * recorte + py * o,
                bx - (bx - ax) * recorte + px * o,
                by - (by - ay) * recorte + py * o,
                if orden == 1.5 {
                    r#" stroke-dasharray="3 2.5""#
                } else {
                    ""
                },
            );
        } else if orden == 2.0 || orden == 1.5 {
            emitir_linea(
                &mut sub,
                ax + px * 2.6,
                ay + py * 2.6,
                bx + px * 2.6,
                by + py * 2.6,
                "",
            );
            emitir_linea(
                &mut sub,
                ax - px * 2.6,
                ay - py * 2.6,
                bx - px * 2.6,
                by - py * 2.6,
                if orden == 1.5 {
                    r#" stroke-dasharray="3 2.5""#
                } else {
                    ""
                },
            );
        } else if orden == 3.0 {
            for o in [-4.0_f64, 0.0_f64, 4.0_f64] {
                emitir_linea(
                    &mut sub,
                    ax + px * o,
                    ay + py * o,
                    bx + px * o,
                    by + py * o,
                    "",
                );
            }
        } else {
            emitir_linea(&mut sub, ax, ay, bx, by, guiones);
        }
    }

    for an in &m.anillos {
        if an.aromatico {
            let interior = largo / (2.0 * (PI / an.n as f64).tan());
            let radio_aro = interior * 0.6;
            if !interior.is_finite() || !radio_aro.is_finite() {
                return Err(ErrorDiagrama::new(format!(
                    "{donde}: radio de anillo aromático fuera de rango"
                )));
            }
            sub.add(format!(
                r#"<circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="none" stroke="{trazo}" stroke-width="1.4"/>"#,
                an.cx * largo,
                -an.cy * largo,
                radio_aro
            ));
        }
    }

    for (idx, a) in m.atomos.iter().enumerate() {
        let (x, y) = pos[idx];
        if !atomo_visible(a, esqueletal) {
            continue;
        }
        let (hw, hh) = semiejes(a, esqueletal, size);
        if !hw.is_finite() || !hh.is_finite() {
            return Err(ErrorDiagrama::new(format!(
                "{donde}: tamaño de etiqueta fuera de rango"
            )));
        }
        if a.blanco {
            caja_vacia(&mut sub, x, y, 18.0, 18.0);
        } else {
            tq(
                &mut sub,
                x,
                y + size * 0.36,
                &a.el,
                size,
                500,
                "textMain",
                "middle",
                SANS,
                false,
            );
        }
        let carga = carga_texto(&a.carga);
        if !carga.is_empty() {
            let (cx_q, cy_q) = (x + hw + 1.5, y - hh + 1.0);
            let (px_q, py_q) = (x + hw + 10.0, y - hh - 6.0);
            if !cx_q.is_finite() || !cy_q.is_finite() || !px_q.is_finite() || !py_q.is_finite() {
                return Err(ErrorDiagrama::new(format!(
                    "{donde}: posición de carga fuera de rango"
                )));
            }
            sub.t(
                cx_q,
                cy_q,
                &carga,
                size * 0.8,
                700,
                "textMain",
                "start",
                SANS,
            );
            puntos_extra.push((px_q, py_q));
        }
        if !a.nota.is_empty() {
            let (ny, py_n) = (y - hh - 5.0, y - hh - 14.0);
            if !ny.is_finite() || !py_n.is_finite() {
                return Err(ErrorDiagrama::new(format!(
                    "{donde}: posición de nota fuera de rango"
                )));
            }
            sub.t(x, ny, &a.nota, size * 0.7, 400, "textSub", "middle", SANS);
            puntos_extra.push((x, py_n));
        }
        let mut enlaces_ang: Vec<f64> = a
            .vecinos
            .iter()
            .map(|&v| (pos[v].1 - y).atan2(pos[v].0 - x))
            .collect();
        if !carga.is_empty() {
            enlaces_ang.push((-hh).atan2(hw));
        }
        let mut elegidas: Vec<f64> = Vec::new();
        for _ in 0..(a.pares + a.radicales) {
            let mut mejor = 0.0_f64;
            let mut puntaje = -1.0_f64;
            for k in 0..24 {
                let ang = (k as f64 * 15.0).to_radians();
                let mut lejos = PI;
                let mut hay_ocupadas = false;
                for &o in enlaces_ang.iter().chain(elegidas.iter()) {
                    hay_ocupadas = true;
                    let diff = (ang - o).sin().atan2((ang - o).cos()).abs();
                    if diff < lejos {
                        lejos = diff;
                    }
                }
                if !hay_ocupadas {
                    lejos = PI;
                }
                let valor = lejos + if k % 6 == 0 { 0.05 } else { 0.0 };
                if valor > puntaje + 1e-9 {
                    mejor = ang;
                    puntaje = valor;
                }
            }
            elegidas.push(mejor);
        }
        for (i, ang) in elegidas.into_iter().enumerate() {
            let (ux, uy) = (ang.cos(), ang.sin());
            let r = salida(hw.max(5.0), hh.max(5.0), ux, uy) + 4.0;
            let (cx_, cy_) = (x + ux * r, y + uy * r);
            puntos_extra.push((cx_ + ux * 4.0, cy_ + uy * 4.0));
            if i < a.pares {
                for s in [-2.8_f64, 2.8_f64] {
                    sub.punto(cx_ - uy * s, cy_ + ux * s, "strokeMain", 1.4);
                }
            } else {
                sub.punto(cx_, cy_, "strokeMain", 1.6);
            }
        }
    }

    if let Some(arrows) = opt_lista(b, "arrows", &format!("{donde}.arrows"))? {
        let lugar = |ref_val: &Value, i: usize| -> Result<Punto, ErrorDiagrama> {
            if let Some(arr) = ref_val.as_array() {
                if arr.len() < 2 {
                    return Err(ErrorDiagrama::new(format!(
                        "{donde}.arrows[{i}]: {{from: átomo o [a, b], to: átomo o [a, b]}}"
                    )));
                }
                let p1 = pos[m.atomo_idx(&valor_str(&arr[0]))?];
                let p2 = pos[m.atomo_idx(&valor_str(&arr[1]))?];
                let (mx, my) = (p1.0 + (p2.0 - p1.0) * 0.5, p1.1 + (p2.1 - p1.1) * 0.5);
                if !mx.is_finite() || !my.is_finite() {
                    return Err(ErrorDiagrama::new(format!(
                        "{donde}.arrows[{i}]: punto medio fuera de rango"
                    )));
                }
                Ok((mx, my))
            } else {
                Ok(pos[m.atomo_idx(&valor_str(ref_val))?])
            }
        };
        for (i, flecha_val) in arrows.iter().enumerate() {
            let Some(f_map) = flecha_val.as_object() else {
                return Err(ErrorDiagrama::new(format!(
                    "{donde}.arrows[{i}]: {{from: átomo o [a, b], to: átomo o [a, b]}}"
                )));
            };
            let (Some(from_val), Some(to_val)) = (f_map.get("from"), f_map.get("to")) else {
                return Err(ErrorDiagrama::new(format!(
                    "{donde}.arrows[{i}]: {{from: átomo o [a, b], to: átomo o [a, b]}}"
                )));
            };
            let (mut sx, mut sy) = lugar(from_val, i)?;
            let (mut ex, mut ey) = lugar(to_val, i)?;
            let dist = {
                let d = (ex - sx).hypot(ey - sy);
                if !d.is_finite() {
                    return Err(ErrorDiagrama::new(format!(
                        "{donde}.arrows[{i}]: longitud de flecha fuera de rango"
                    )));
                }
                if d == 0.0 {
                    1.0
                } else {
                    d
                }
            };
            let (nx, ny) = (-(ey - sy) / dist, (ex - sx) / dist);
            let curva =
                opt_num(f_map, "bend", &format!("{donde}.arrows[{i}].bend"))?.unwrap_or(1.0);
            sx += nx * 9.0 * curva;
            sy += ny * 9.0 * curva;
            ex += nx * 9.0 * curva;
            ey += ny * 9.0 * curva;
            let (kx, ky) = (
                sx + (ex - sx) * 0.5 + nx * dist * 0.45 * curva,
                sy + (ey - sy) * 0.5 + ny * dist * 0.45 * curva,
            );
            if !sx.is_finite()
                || !sy.is_finite()
                || !ex.is_finite()
                || !ey.is_finite()
                || !kx.is_finite()
                || !ky.is_finite()
            {
                return Err(ErrorDiagrama::new(format!(
                    "{donde}.arrows[{i}]: coordenadas de flecha fuera de rango"
                )));
            }
            puntos_extra.push((kx, ky));
            let acento = c.pal.accent_primary.clone();
            if booleano(f_map, "half", false) {
                let (mut tx, mut ty) = (ex - kx, ey - ky);
                let nt = {
                    let h = tx.hypot(ty);
                    if !h.is_finite() {
                        return Err(ErrorDiagrama::new(format!(
                            "{donde}.arrows[{i}]: vector tangente de flecha fuera de rango"
                        )));
                    }
                    if h == 0.0 {
                        1.0
                    } else {
                        h
                    }
                };
                tx /= nt;
                ty /= nt;
                let ang = 28.0_f64.to_radians();
                let hx = ex - 8.0 * (tx * ang.cos() - ty * ang.sin());
                let hy = ey - 8.0 * (tx * ang.sin() + ty * ang.cos());
                if !hx.is_finite() || !hy.is_finite() {
                    return Err(ErrorDiagrama::new(format!(
                        "{donde}.arrows[{i}]: punta de flecha fuera de rango"
                    )));
                }
                sub.add(format!(
                    r#"<path d="M {sx:.1} {sy:.1} Q {kx:.1} {ky:.1} {ex:.1} {ey:.1}" fill="none" stroke="{acento}" stroke-width="1.3"/>"#
                ));
                sub.add(format!(
                    r#"<line x1="{ex:.1}" y1="{ey:.1}" x2="{hx:.1}" y2="{hy:.1}" stroke="{acento}" stroke-width="1.3"/>"#
                ));
            } else {
                sub.add(format!(
                    r#"<path d="M {sx:.1} {sy:.1} Q {kx:.1} {ky:.1} {ex:.1} {ey:.1}" fill="none" stroke="{acento}" stroke-width="1.3" marker-end="url(#flecha-main-{})"/>"#,
                    c.sufijo
                ));
            }
        }
    }

    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for &(px, py) in pos.iter().chain(puntos_extra.iter()) {
        min_x = min_x.min(px);
        max_x = max_x.max(px);
        min_y = min_y.min(py);
        max_y = max_y.max(py);
    }
    let margen = 14.0;
    let (x0, y0) = (min_x - margen, min_y - margen);
    let (w, h) = (max_x - x0 + margen, max_y - y0 + margen);
    if !x0.is_finite()
        || !y0.is_finite()
        || !w.is_finite()
        || !h.is_finite()
        || x0.abs() > MAX_COORD_MOL
        || y0.abs() > MAX_COORD_MOL
        || w > MAX_COORD_MOL
        || h > MAX_COORD_MOL
    {
        return Err(ErrorDiagrama::new(format!(
            "{donde}: dimensiones del diagrama fuera de rango"
        )));
    }
    incrustar(c, &sub, -x0, -y0);
    Ok((w, h))
}

/// Un valor que escribe `dibu layout`.
#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Num(f64),
    Par(f64, f64),
    Texto(String),
    Bool(bool),
}

/// Lo que hay que escribir en un elemento de `atoms` o de `rings` para fijar la posición que
/// eligió la disposición automática.
#[derive(Debug, Clone, PartialEq)]
pub struct Ajuste {
    /// `atoms` o `rings`.
    pub lista: &'static str,
    /// El índice en esa lista.
    pub indice: usize,
    /// El id del átomo, o `rings[i]`.
    pub id: String,
    pub claves: Vec<(&'static str, Valor)>,
}

/// Las posiciones de los átomos sin `at` ni `from` (como `from` y `angle` desde un vecino
/// anterior, o `at` si no hay), el `angle` de los `from` sin ángulo y el `center` y `start`
/// de los anillos sin centro. Con `todas`, también recalcula los `angle` de los `from` y los
/// centros de los anillos (salvo el primero); los `at` quedan.
pub fn disponer(b: &Bloque, todas: bool) -> Result<Vec<Ajuste>, ErrorDiagrama> {
    let m = Molecula::leer(b, "molecule", todas)?;
    let mut salida = Vec::new();
    for (i, an) in m.anillos.iter().enumerate() {
        let Some(pl) = an.plantilla.filter(|_| an.auto) else {
            continue;
        };
        let mut claves = vec![
            ("center", Valor::Par(pl.centro.0, pl.centro.1)),
            ("start", Valor::Num(pl.inicio)),
        ];
        if pl.horario || an.tenia_horario {
            claves.push(("clockwise", Valor::Bool(pl.horario)));
        }
        salida.push(Ajuste {
            lista: "rings",
            indice: i,
            id: format!("rings[{i}]"),
            claves,
        });
    }
    let angulo = |de: usize, a: usize| {
        let (p, q) = (&m.atomos[de], &m.atomos[a]);
        grados((q.y - p.y).atan2(q.x - p.x))
    };
    for (idx, a) in m.atomos.iter().enumerate() {
        let claves = match a.origen {
            Origen::Dado => continue,
            Origen::Desde(item) => {
                let base = a.relativo.map_or(idx, |r| r.base);
                (item, vec![("angle", Valor::Num(angulo(base, idx)))])
            }
            Origen::Libre(item) => {
                // Desde un vecino que ya existe al leer este átomo: el que lo ubicó o el más
                // cercano a un enlace de largo 1.
                let largo = |j: usize| (m.atomos[j].x - a.x).hypot(m.atomos[j].y - a.y);
                let padre = m.padre.get(idx).copied().flatten().filter(|&p| p < idx);
                let base = padre.or_else(|| {
                    a.vecinos
                        .iter()
                        .copied()
                        .filter(|&j| j < idx)
                        .min_by(|&x, &y| (largo(x) - 1.0).abs().total_cmp(&(largo(y) - 1.0).abs()))
                });
                match base {
                    Some(q) => {
                        let mut c = vec![
                            ("from", Valor::Texto(m.atomos[q].id.clone())),
                            ("angle", Valor::Num(angulo(q, idx))),
                        ];
                        if (largo(q) - 1.0).abs() > 0.005 {
                            c.push(("length", Valor::Num(largo(q))));
                        }
                        (item, c)
                    }
                    None => (item, vec![("at", Valor::Par(a.x, a.y))]),
                }
            }
        };
        salida.push(Ajuste {
            lista: "atoms",
            indice: claves.0,
            id: a.id.clone(),
            claves: claves.1,
        });
    }
    Ok(salida)
}

/// Un átomo ya ubicado, para validar la disposición: id, posición (en largos de enlace) y si
/// la eligió la disposición automática.
#[derive(Debug, Clone, PartialEq)]
pub struct AtomoUbicado {
    pub id: String,
    pub at: Punto,
    pub automatico: bool,
}

/// Los enlaces de [`ubicar`], como índices en la lista de átomos.
pub type Enlaces = Vec<(usize, usize)>;

/// Los átomos con su posición final y los enlaces (índices en esa lista).
pub fn ubicar(b: &Bloque) -> Result<(Vec<AtomoUbicado>, Enlaces), ErrorDiagrama> {
    let m = Molecula::from_bloque(b, "molecule")?;
    let anillo_auto: HashSet<usize> = m
        .anillos
        .iter()
        .filter(|a| a.auto)
        .flat_map(|a| a.ids.iter().copied())
        .collect();
    let atomos = m
        .atomos
        .iter()
        .enumerate()
        .map(|(i, a)| AtomoUbicado {
            id: a.id.clone(),
            at: (a.x, a.y),
            automatico: a.origen != Origen::Dado
                || a.relativo.is_some()
                || (anillo_auto.contains(&i) && m.padre.get(i).copied().flatten().is_some()),
        })
        .collect();
    Ok((atomos, m.enlaces.iter().map(|e| (e.a, e.b)).collect()))
}

pub(super) fn render_molecule(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let top = encabezado_q(c, b);
    let mut sub = c.sub_lienzo();
    let (w, h) = dibujar_molecula(&mut sub, b, "molecule")?;
    let mut alto = top + h;
    let cap = opt_texto(b, "caption");
    let alto_final = if cap.is_some() { alto + 22.0 } else { alto };
    if !w.is_finite() || !alto_final.is_finite() {
        return Err(ErrorDiagrama::new(
            "molecule: dimensiones del diagrama fuera de rango",
        ));
    }
    incrustar(c, &sub, 0.0, top);
    if let Some(cap) = cap {
        alto += 4.0;
        tq(
            c,
            w / 2.0,
            alto + 12.0,
            &cap,
            11.0,
            400,
            "textMain",
            "middle",
            SANS,
            false,
        );
        alto += 18.0;
    }
    Ok((w, alto))
}
