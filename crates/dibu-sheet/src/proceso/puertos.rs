//! Puertos ISO 10628/ISA-5.1 y disposición automática (`disponer`, `rutas_automaticas`).

use super::*;

// --------------------------------------------------------------------------- puertos

impl Equipo {
    /// Lo que ocupa el rótulo debajo del símbolo (tag, nombre, especificaciones), en px; 0 si
    /// el rótulo va en otro lado.
    pub(super) fn alto_rotulo_abajo(&self) -> f64 {
        let lugar = self.datos.get("labelAt").map(texto_plano);
        if es_de_linea(self.kind) || lugar.as_deref().is_some_and(|l| l != "below") {
            return 0.0;
        }
        let extra = match self.kind {
            "pump" => self.h * 0.3,
            "air_cooler" => self.h * 0.9,
            _ => 0.0,
        };
        4.0 + extra + 13.5 + 12.0 * self.nombre.len() as f64 + 11.0 * self.specs.len() as f64
    }

    pub(super) fn es_circular(&self) -> bool {
        matches!(
            self.kind,
            "pump" | "compressor" | "blower" | "exchanger" | "motor" | "steam_trap"
        )
    }

    /// Un punto de un lado: `n`, `s`, `e` u `o`/`w`, a la fracción `f` del lado (0 a 1, de
    /// izquierda a derecha o de arriba hacia abajo).
    pub(super) fn lado(&self, lado: char, f: f64) -> (Punto, Dir) {
        let (x, y, w, h) = (self.x, self.y, self.w, self.h);
        if self.es_circular() {
            let r = w / 2.0;
            let d = (2.0 * f - 1.0) * r;
            let c = (r * r - d * d).max(0.0).sqrt();
            return match lado {
                'n' => ((x + d, y - c), (0.0, -1.0)),
                's' => ((x + d, y + c), (0.0, 1.0)),
                'e' => ((x + c, y + d), (1.0, 0.0)),
                _ => ((x - c, y + d), (-1.0, 0.0)),
            };
        }
        // En un tanque con techo cónico, el lado de arriba sigue la pendiente del techo.
        let techo = if self.kind == "tank" && !bool_opt(&self.datos, "open", false) {
            h * 0.12
        } else {
            0.0
        };
        match lado {
            'n' => (
                (
                    x - w / 2.0 + f * w,
                    y - h / 2.0 + techo * (2.0 * f - 1.0).abs(),
                ),
                (0.0, -1.0),
            ),
            's' => ((x - w / 2.0 + f * w, y + h / 2.0), (0.0, 1.0)),
            'e' => ((x + w / 2.0, y - h / 2.0 + f * h), (1.0, 0.0)),
            _ => ((x - w / 2.0, y - h / 2.0 + f * h), (-1.0, 0.0)),
        }
    }

    /// Los puertos con nombre propio de cada equipo.
    pub(super) fn alias(&self) -> Vec<(&'static str, Punto, Dir)> {
        let (x, y, w, h) = (self.x, self.y, self.w, self.h);
        let lado = |l: char, f: f64| self.lado(l, f);
        let mut v: Vec<(&'static str, Punto, Dir)> = Vec::new();
        let mut con = |n: &'static str, (p, d): (Punto, Dir)| v.push((n, p, d));
        match self.kind {
            "pump" => {
                con("suction", lado('w', 0.5));
                con("discharge", ((x + w * 0.55, y - h / 2.0), (1.0, 0.0)));
            }
            "compressor" | "blower" => {
                con("suction", lado('w', 0.5));
                con("discharge", lado('e', 0.5));
            }
            "heat_exchanger" => {
                if self.datos.get("tubeSide").map(texto_plano).as_deref() == Some("right") {
                    con("tube_in", lado('e', 0.25));
                    con("tube_out", lado('e', 0.75));
                    con("shell_in", lado('n', 0.25));
                    con("shell_out", lado('s', 0.65));
                } else {
                    con("tube_in", lado('w', 0.25));
                    con("tube_out", lado('w', 0.75));
                    con("shell_in", lado('n', 0.75));
                    con("shell_out", lado('s', 0.35));
                }
            }
            "reboiler" => {
                con("inlet", lado('w', 0.65));
                con("vapor_out", lado('n', 0.55));
                con("bottoms", lado('s', 0.85));
                con("utility_in", lado('w', 0.25));
                con("utility_out", lado('w', 0.45));
            }
            "cooling_tower" => {
                con("inlet", lado('w', 0.25));
                con("outlet", lado('s', 0.5));
                con("makeup", lado('e', 0.8));
                con("blowdown", lado('w', 0.85));
            }
            "flare" => {
                con("inlet", lado('s', 0.5));
            }
            "dryer" | "adsorber" => {
                con("inlet", lado('n', 0.5));
                con("outlet", lado('s', 0.5));
                con("regen_in", lado('e', 0.8));
                con("regen_out", lado('e', 0.2));
            }
            "separator_3phase" => {
                con("inlet", lado('w', 0.5));
                con("gas_out", lado('n', 0.75));
                con("oil_out", lado('e', 0.65));
                con(
                    "water_out",
                    ((x + w * 0.28, y + h / 2.0 + h * 0.35), (0.0, 1.0)),
                );
            }
            "column" => {
                con("overhead", lado('n', 0.5));
                con("bottoms", lado('s', 0.5));
                con("feed", lado('w', 0.5));
                con("reflux", lado('e', 0.12));
                con("reboil", lado('e', 0.86));
                con("side_draw", lado('e', 0.5));
            }
            "tank" | "silo" => {
                con("inlet", lado('n', 0.3));
                con(
                    "outlet",
                    if self.kind == "silo" {
                        ((x, y + h / 2.0), (0.0, 1.0))
                    } else {
                        lado('e', 0.9)
                    },
                );
            }
            "vessel" | "reactor" => {
                con("inlet", lado('n', 0.3));
                con("outlet", lado('s', 0.5));
                con("vent", lado('n', 0.7));
                if self.kind == "vessel" && bool_opt(&self.datos, "boot", false) {
                    con("gas_out", lado('n', 0.75));
                    con("oil_out", lado('e', 0.65));
                    con(
                        "water_out",
                        ((x + w * 0.28, y + h / 2.0 + h * 0.35), (0.0, 1.0)),
                    );
                }
                if self.kind == "reactor" {
                    con("jacket_in", ((x + w / 2.0 + 6.0, y + h * 0.3), (1.0, 0.0)));
                    con(
                        "jacket_out",
                        ((x - w / 2.0 - 6.0, y - h * 0.05), (-1.0, 0.0)),
                    );
                }
            }
            "furnace" => {
                con("inlet", lado('w', 0.75));
                con("outlet", lado('e', 0.75));
                con("fuel", lado('s', 0.5));
                con("stack", ((x, y - h / 2.0 - h * 0.25), (0.0, -1.0)));
            }
            "cyclone" => {
                con("inlet", lado('w', 0.12));
                con("gas_out", ((x, y - h / 2.0 - h * 0.12), (0.0, -1.0)));
                con("solids_out", lado('s', 0.5));
            }
            "air_cooler" | "mixer" | "filter" | "conveyor" | "orifice" | "steam_trap"
            | "rupture_disk" | "reducer" | "spectacle_blind" => {
                con("in", lado('w', 0.5));
                con("out", lado('e', 0.5));
            }
            "flow_meter" | "analyzer" => {
                con("in", lado('w', 0.5));
                con("out", lado('e', 0.5));
                con("sample", lado('n', 0.5));
            }
            "safety_valve" => {
                con("in", lado('s', 0.5));
                if self.datos.get("direction").map(texto_plano).as_deref() == Some("left") {
                    con("out", lado('w', 0.5));
                } else {
                    con("out", lado('e', 0.5));
                }
            }
            "three_way_valve" => {
                con("in", lado('w', 0.5));
                con("out1", lado('e', 0.5));
                con("out2", lado('s', 0.5));
                let a = self.w.max(self.h) / 2.0;
                con("actuator", ((x, y - a * 2.2), (0.0, -1.0)));
            }
            k if VALVULAS.contains(&k) => {
                if self.vertical {
                    con("in", lado('s', 0.5));
                    con("out", lado('n', 0.5));
                } else {
                    con("in", lado('w', 0.5));
                    con("out", lado('e', 0.5));
                }
                if matches!(k, "control_valve" | "motor_valve" | "solenoid_valve")
                    || self.datos.get("actuator").is_some()
                {
                    let a = self.w.max(self.h) / 2.0;
                    if self.vertical {
                        con("actuator", ((x + a * 2.4, y), (1.0, 0.0)));
                    } else {
                        con("actuator", ((x, y - a * 2.4), (0.0, -1.0)));
                    }
                }
            }
            "offpage" | "offpage_in" | "offpage_out" => {
                con("in", lado('w', 0.5));
                con("out", lado('e', 0.5));
            }
            _ => {}
        }
        v
    }

    pub(super) fn puerto(&self, nombre: &str) -> Result<(Punto, Dir), String> {
        if let Some((_, p, d)) = self.alias().into_iter().find(|(n, _, _)| *n == nombre) {
            return Ok((p, d));
        }
        let (lado, frac) = match nombre.split_once('@') {
            Some((l, f)) => (
                l,
                f.trim()
                    .parse::<f64>()
                    .ok()
                    .filter(|f| (0.0..=1.0).contains(f)),
            ),
            None => (nombre, Some(0.5)),
        };
        let l = match lado {
            "n" | "top" => 'n',
            "s" | "bottom" => 's',
            "e" | "right" => 'e',
            "w" | "o" | "left" => 'w',
            _ => {
                let mut nombres: Vec<&str> = self.alias().iter().map(|a| a.0).collect();
                nombres.extend(["n", "s", "e", "w", "n@0.25"]);
                return Err(format!(
                    "{} ({}) no tiene el puerto {nombre:?} (valen {})",
                    self.id,
                    self.kind,
                    nombres.join(", ")
                ));
            }
        };
        let Some(f) = frac else {
            return Err(format!(
                "puerto {nombre:?}: la fracción va de 0 a 1, como n@0.25"
            ));
        };
        Ok(self.lado(l, f))
    }

    /// El punto del borde en dirección a `hacia`.
    pub(super) fn borde(&self, hacia: Punto) -> Punto {
        let (dx, dy) = (hacia.0 - self.x, hacia.1 - self.y);
        if dx == 0.0 && dy == 0.0 || self.kind == "node" {
            return (self.x, self.y);
        }
        if self.es_circular() {
            let n = dx.hypot(dy);
            return (
                self.x + dx / n * self.w / 2.0,
                self.y + dy / n * self.w / 2.0,
            );
        }
        let tx = if dx != 0.0 {
            self.w / 2.0 / dx.abs()
        } else {
            f64::INFINITY
        };
        let ty = if dy != 0.0 {
            self.h / 2.0 / dy.abs()
        } else {
            f64::INFINITY
        };
        let t = tx.min(ty);
        (self.x + dx * t, self.y + dy * t)
    }
}

impl Instrumento {
    pub(super) fn borde(&self, hacia: Punto) -> Punto {
        let (dx, dy) = (hacia.0 - self.x, hacia.1 - self.y);
        let n = dx.hypot(dy);
        if n == 0.0 {
            return (self.x, self.y);
        }
        if matches!(self.ubicacion, "dcs" | "plc") {
            let t = (self.r / dx.abs().max(1e-9)).min(self.r / dy.abs().max(1e-9));
            return (self.x + dx * t, self.y + dy * t);
        }
        (self.x + dx / n * self.r, self.y + dy / n * self.r)
    }

    pub(super) fn puerto(&self, nombre: &str) -> Result<(Punto, Dir), String> {
        let r = self.r;
        match nombre {
            "n" | "top" => Ok(((self.x, self.y - r), (0.0, -1.0))),
            "s" | "bottom" => Ok(((self.x, self.y + r), (0.0, 1.0))),
            "e" | "right" => Ok(((self.x + r, self.y), (1.0, 0.0))),
            "w" | "o" | "left" => Ok(((self.x - r, self.y), (-1.0, 0.0))),
            _ => Err(format!(
                "el instrumento {} no tiene el puerto {nombre:?} (valen n, s, e, w)",
                self.id
            )),
        }
    }
}

// --------------------------------------------------------------------------- disposición

/// Escala con que se miden los puertos para la disposición: algunos se corren unos px fijos
/// del borde, que con esta escala quedan en una fracción chica de unidad.
pub(super) const G_DISPOSICION: f64 = 40.0;

/// El tamaño de un equipo para la disposición: un conector se estira para que entre su texto
/// (como al dibujarlo, con la grilla por omisión).
pub(super) fn tam_disposicion(e: &Equipo) -> Punto {
    if e.kind != "offpage" {
        return e.tam;
    }
    let g = G_DISPOSICION;
    let t = e
        .datos
        .get("label")
        .map(valor_str)
        .unwrap_or_else(|| e.tag.clone());
    let tip = dibu_core::Tipografia::default();
    let ancho = tip.ancho_texto(&dibu_core::sin_marcas(&t), 9.0) + e.tam.1 * g * 0.6 + 14.0;
    (e.tam.0.max(ancho / g), e.tam.1)
}

/// Completa las posiciones de los equipos e instrumentos sin `at` (ver
/// `dibu_core::disposicion`). Las referencias o puertos inválidos se ignoran acá: el error lo
/// da el dibujo de las líneas.
pub(super) fn completar_posiciones(
    equipos: &mut [Equipo],
    instrumentos: &mut [Instrumento],
    lineas: &[Bloque],
    grupos: &HashMap<String, usize>,
) {
    use dibu_core::disposicion::{disponer, Arista, Clase, Nodo, Tipo};
    if equipos.iter().all(|e| e.fijo) && instrumentos.iter().all(|i| i.fijo) {
        return;
    }
    let g = G_DISPOSICION;
    let medidos: Vec<Equipo> = equipos
        .iter()
        .map(|e| {
            let mut m = e.clone();
            (m.x, m.y, m.w, m.h) = (0.0, 0.0, e.tam.0 * g, e.tam.1 * g);
            m
        })
        .collect();
    let medidos_i: Vec<Instrumento> = instrumentos
        .iter()
        .map(|i| {
            let mut m = i.clone();
            (m.x, m.y, m.r) = (0.0, 0.0, 0.45 * g);
            m
        })
        .collect();
    let n_e = equipos.len();
    let indice: HashMap<&str, usize> = equipos
        .iter()
        .map(|e| e.id.as_str())
        .chain(instrumentos.iter().map(|i| i.id.as_str()))
        .enumerate()
        .map(|(k, id)| (id, k))
        .collect();
    let mut nodos: Vec<Nodo> = equipos
        .iter()
        .map(|e| Nodo {
            tam: tam_disposicion(e),
            fijo: e.fijo.then_some(e.u),
            clase: Clase::Equipo,
            // El tag, el nombre y las especificaciones van debajo, salvo en los equipos de
            // línea (con la grilla típica, unos 14 px por renglón).
            rotulo: if es_de_linea(e.kind) {
                0.0
            } else {
                0.35 * (1 + e.nombre.len() + e.specs.len()) as f64 + 0.2
            },
            grupo: grupos.get(&e.id).copied(),
        })
        .collect();
    nodos.extend(instrumentos.iter().map(|i| Nodo {
        tam: (0.9, 0.9),
        fijo: i.fijo.then_some(i.u),
        clase: Clase::Instrumento,
        rotulo: 0.0,
        grupo: grupos.get(&i.id).copied(),
    }));
    // Los extremos `[x, y]`: puntos fijos, que anclan lo que sólo se conecta con ellos.
    let mut anclas: Vec<Punto> = Vec::new();
    for l in lineas {
        for clave in ["from", "to"] {
            if let Some(p) = l
                .get(clave)
                .filter(|v| v.is_array())
                .and_then(|v| par_proceso(v, "").ok())
            {
                if !anclas.contains(&p) {
                    anclas.push(p);
                }
            }
        }
    }
    let n_piezas = nodos.len();
    nodos.extend(anclas.iter().map(|&p| Nodo {
        tam: (0.0, 0.0),
        fijo: Some(p),
        clase: Clase::Punto,
        rotulo: 0.0,
        grupo: None,
    }));
    // Un extremo: el nodo, el desplazamiento del puerto (en unidades) y su dirección.
    let extremo = |v: Option<&Value>| -> Option<(usize, Punto, Option<Dir>)> {
        let v = v?;
        if v.is_array() {
            let p = par_proceso(v, "").ok()?;
            let k = anclas.iter().position(|q| *q == p)?;
            return Some((n_piezas + k, (0.0, 0.0), None));
        }
        let txt = texto_plano(Some(v).filter(|v| v.is_string() || v.is_number())?);
        let (id, puerto) = partir_ref(&txt, |id| indice.contains_key(id));
        let &k = indice.get(id)?;
        let Some(p) = puerto else {
            return Some((k, (0.0, 0.0), None));
        };
        let (punto, dir) = if k < n_e {
            medidos[k].puerto(p).ok()?
        } else {
            medidos_i[k - n_e].puerto(p).ok()?
        };
        Some((k, (punto.0 / g, punto.1 / g), Some(dir)))
    };
    let aristas: Vec<Arista> = lineas
        .iter()
        .filter_map(|l| {
            let (a, off_a, dir_a) = extremo(l.get("from"))?;
            let (b, off_b, dir_b) = extremo(l.get("to"))?;
            let tipo = l
                .get("kind")
                .map(texto_plano)
                .unwrap_or_else(|| "process".into());
            Some(Arista {
                a,
                b,
                off_a,
                dir_a,
                off_b,
                dir_b,
                tipo: match tipo.as_str() {
                    "process" | "minor" => Tipo::Proceso,
                    "utility" => Tipo::Servicio,
                    _ => Tipo::Senial,
                },
            })
        })
        .collect();
    let pos = disponer(&nodos, &aristas);
    for (e, p) in equipos.iter_mut().zip(&pos) {
        e.u = *p;
    }
    for (i, p) in instrumentos.iter_mut().zip(&pos[n_e..]) {
        i.u = *p;
    }
}

pub use dibu_core::disposicion::Posicion;

/// Un área: un rectángulo dado (`from`, `to`) o el que envuelve a sus miembros (`members`).
pub(super) enum Area {
    Caja(Punto, Punto),
    Miembros(Vec<String>),
}

pub(super) fn leer_areas(b: &Bloque) -> Result<Vec<(Area, String)>, ErrorDiagrama> {
    let Some(v) = b.get("areas").filter(|v| !v.is_null()) else {
        return Ok(Vec::new());
    };
    let Some(lista) = v.as_array() else {
        return Err(error_proceso(
            "areas tiene que ser una lista de {label, from, to} o {label, members}",
        ));
    };
    let mut salida = Vec::with_capacity(lista.len());
    for (i, a) in lista.iter().enumerate() {
        let Some(m) = a.as_object() else {
            return Err(error_proceso(format!(
                "areas[{i}] tiene que ser {{label, from, to}} o {{label, members}}"
            )));
        };
        let rotulo = m.get("label").map(valor_str).unwrap_or_default();
        let area = match (m.get("from"), m.get("to"), m.get("members")) {
            (Some(f), Some(t), None) => Area::Caja(
                par_proceso(f, &format!("areas[{i}].from"))?,
                par_proceso(t, &format!("areas[{i}].to"))?,
            ),
            (None, None, Some(Value::Array(ids))) if !ids.is_empty() => {
                Area::Miembros(ids.iter().map(texto_plano).collect())
            }
            (None, None, Some(_)) => {
                return Err(error_proceso(format!(
                    "areas[{i}].members tiene que ser una lista de ids"
                )))
            }
            (_, _, Some(_)) => {
                return Err(error_proceso(format!(
                    "areas[{i}]: from y to, o members (no los dos)"
                )))
            }
            _ => {
                return Err(error_proceso(format!(
                    "areas[{i}]: faltan from y to (o members)"
                )))
            }
        };
        salida.push((area, rotulo));
    }
    Ok(salida)
}

/// El área de cada miembro (por id), para que la disposición los deje juntos.
pub(super) fn grupos_de(areas: &[(Area, String)]) -> HashMap<String, usize> {
    let mut grupos = HashMap::new();
    for (k, (a, _)) in areas.iter().enumerate() {
        if let Area::Miembros(ids) = a {
            for id in ids {
                grupos.entry(id.clone()).or_insert(k);
            }
        }
    }
    grupos
}

/// Las cajas de las áreas, en unidades: las dadas, y las de `members` envolviendo a sus
/// miembros (con su rótulo de abajo y lugar para el nombre del área arriba).
pub(super) fn cajas_de_areas(
    areas: &[(Area, String)],
    equipos: &[Equipo],
    instrumentos: &[Instrumento],
) -> Result<Vec<(Punto, Punto, String)>, ErrorDiagrama> {
    let mut salida = Vec::with_capacity(areas.len());
    for (k, (a, rotulo)) in areas.iter().enumerate() {
        match a {
            Area::Caja(f, t) => salida.push((*f, *t, rotulo.clone())),
            Area::Miembros(ids) => {
                let mut c = (
                    f64::INFINITY,
                    f64::INFINITY,
                    f64::NEG_INFINITY,
                    f64::NEG_INFINITY,
                );
                for id in ids {
                    let (x0, y0, x1, y1) = if let Some(e) = equipos.iter().find(|e| &e.id == id) {
                        let abajo = if es_de_linea(e.kind) {
                            0.0
                        } else {
                            0.35 * (1 + e.nombre.len() + e.specs.len()) as f64 + 0.2
                        };
                        (
                            e.u.0 - e.tam.0 / 2.0,
                            e.u.1 - e.tam.1 / 2.0,
                            e.u.0 + e.tam.0 / 2.0,
                            e.u.1 + e.tam.1 / 2.0 + abajo,
                        )
                    } else if let Some(i) = instrumentos.iter().find(|i| &i.id == id) {
                        (i.u.0 - 0.45, i.u.1 - 0.45, i.u.0 + 0.45, i.u.1 + 0.45)
                    } else {
                        return Err(error_proceso(format!(
                            "areas[{k}].members: no hay un equipo ni un instrumento {id:?}"
                        )));
                    };
                    c = (c.0.min(x0), c.1.min(y0), c.2.max(x1), c.3.max(y1));
                }
                let margen_arriba = if rotulo.is_empty() { 0.7 } else { 1.25 };
                salida.push((
                    (c.0 - 0.65, c.1 - margen_arriba),
                    (c.2 + 0.65, c.3 + 0.5),
                    rotulo.clone(),
                ));
            }
        }
    }
    Ok(salida)
}

pub(super) fn lineas_de(b: &Bloque) -> Result<Vec<Bloque>, ErrorDiagrama> {
    match b.get("lines") {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(l)) => l
            .iter()
            .enumerate()
            .map(|(i, v)| {
                v.as_object().cloned().ok_or_else(|| {
                    error_proceso(format!(
                        "lines[{i}] tiene que ser un diccionario {{from, to}}"
                    ))
                })
            })
            .collect(),
        Some(_) => Err(error_proceso("lines tiene que ser una lista")),
    }
}

/// Las posiciones de todos los equipos e instrumentos de un bloque `process`: las que trae y
/// las que elige la disposición automática para los que no tienen `at`. Con `todas`, se
/// recalculan también las que trae.
pub fn disponer(b: &Bloque, todas: bool) -> Result<Vec<Posicion>, ErrorDiagrama> {
    let mut equipos = leer_equipos(b)?;
    let mut instrumentos = leer_instrumentos(b)?;
    if todas {
        equipos.iter_mut().for_each(|e| e.fijo = false);
        instrumentos.iter_mut().for_each(|i| i.fijo = false);
    }
    let grupos = grupos_de(&leer_areas(b)?);
    completar_posiciones(&mut equipos, &mut instrumentos, &lineas_de(b)?, &grupos);
    let mut salida: Vec<Posicion> = equipos
        .iter()
        .enumerate()
        .map(|(k, e)| Posicion {
            lista: "equipment",
            indice: k,
            id: e.id.clone(),
            at: e.u,
            tam: tam_disposicion(e),
            automatica: !e.fijo,
        })
        .collect();
    salida.extend(instrumentos.iter().enumerate().map(|(k, i)| Posicion {
        lista: "instruments",
        indice: k,
        id: i.id.clone(),
        at: i.u,
        tam: (0.9, 0.9),
        automatica: !i.fijo,
    }));
    Ok(salida)
}

/// Las líneas (índices en `lines`) que hay que marcar con `route: auto` al escribir las
/// posiciones: las que se rutean distinto entre piezas ubicadas solas (rodeo o Z) y dejarían
/// de hacerlo con los `at` escritos. Con `todas`, como si ninguna pieza tuviera `at`.
pub fn rutas_automaticas(b: &Bloque, todas: bool) -> Result<Vec<usize>, ErrorDiagrama> {
    let mut b = b.clone();
    if todas {
        for lista in ["equipment", "instruments"] {
            if let Some(Value::Array(l)) = b.get_mut(lista) {
                l.iter_mut().filter_map(Value::as_object_mut).for_each(|e| {
                    e.remove("at");
                });
            }
        }
    }
    // Con `page`, en el área de la hoja (como al dibujar): la grilla cambia los recorridos.
    let area = if dibu_core::pide_pagina(&b) {
        let p = crate::pagina::medir(&b)?;
        Some((p.area.2, p.area.3))
    } else {
        None
    };
    for clave in ["title", "subtitle", "page"] {
        if area.is_some() {
            b.remove(clave);
        }
    }
    let mut marcas = Vec::new();
    let mut c = Lienzo::new(dibu_core::Paleta::para(true), String::new());
    c.ctx.area_pagina = area;
    dibujar_proceso(&mut c, &b, Some(&mut marcas))?;
    Ok(marcas)
}
