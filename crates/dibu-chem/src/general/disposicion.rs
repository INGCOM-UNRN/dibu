//! Disposición automática de `molecule`: posiciones para los átomos que no tienen `at` ni
//! `from` con `angle`, y centros para los anillos sin `center`.
//!
//! Es el dibujo de fórmulas de esqueleto de los libros, en versión chica:
//! - un anillo es un polígono regular de lado 1; si comparte un enlace con uno ya ubicado
//!   (anillos fusionados) va del otro lado de ese enlace, y si no, sale del átomo por el que se
//!   entra en la dirección más libre;
//! - una cadena sigue en zigzag a 120° (alternando el giro), y en línea recta después de un
//!   enlace triple o entre dos dobles;
//! - los sustituyentes de un átomo van repartidos en el hueco más grande entre sus vecinos;
//! - si un lugar está ocupado, se busca la dirección con más espacio.
//!
//! Los anillos con puentes (tres o más átomos ya ubicados que no son contiguos) no tienen
//! plantilla: los átomos que faltan se ubican igual, pero el polígono puede quedar irregular.

use std::collections::VecDeque;
use std::f64::consts::PI;

/// Un átomo con `from`: su base, el ángulo (en grados, si se dio) y el largo del enlace.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Relativo {
    pub base: usize,
    pub angulo: Option<f64>,
    pub largo: f64,
}

/// Un anillo de `rings`: sus átomos en orden y si hay que ubicarlo.
#[derive(Debug, Clone)]
pub(crate) struct AnilloDado {
    pub ids: Vec<usize>,
    pub auto: bool,
}

pub(crate) struct Entrada {
    /// La posición de los átomos ya ubicados.
    pub pos: Vec<Option<(f64, f64)>>,
    /// Los enlaces, con su orden (1, 2, 3, 1.5…).
    pub enlaces: Vec<(usize, usize, f64)>,
    pub anillos: Vec<AnilloDado>,
    pub relativos: Vec<Option<Relativo>>,
}

/// La plantilla con que quedó un anillo de `rings`: centro, ángulo de su primer átomo (en
/// grados) y si sus átomos van en sentido horario.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Plantilla {
    pub centro: (f64, f64),
    pub inicio: f64,
    pub horario: bool,
}

pub(crate) struct Salida {
    pub pos: Vec<(f64, f64)>,
    /// Desde qué átomo se ubicó cada uno (para escribirlo como `from`).
    pub padre: Vec<Option<usize>>,
    /// Para cada anillo de `rings` que había que ubicar.
    pub anillos: Vec<Option<Plantilla>>,
}

/// Distancia mínima entre átomos que no están enlazados.
const HOLGURA: f64 = 0.6;
/// Separación entre partes que no están unidas (iones, moléculas sueltas).
const SEP_COMPONENTES: f64 = 1.5;
/// Ciclos más largos que esto no se dibujan como polígono.
const MAX_CICLO: usize = 8;

fn ang(de: (f64, f64), a: (f64, f64)) -> f64 {
    (a.1 - de.1).atan2(a.0 - de.0)
}

fn polar(c: (f64, f64), r: f64, a: f64) -> (f64, f64) {
    (c.0 + r * a.cos(), c.1 + r * a.sin())
}

fn dist(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// Un ángulo en (−π, π].
fn normal(a: f64) -> f64 {
    let mut a = a % (2.0 * PI);
    if a <= -PI {
        a += 2.0 * PI;
    } else if a > PI {
        a -= 2.0 * PI;
    }
    a
}

/// Un ángulo en grados, en [0, 360).
pub(crate) fn grados(a: f64) -> f64 {
    let g = a.to_degrees().rem_euclid(360.0);
    if (g - 360.0).abs() < 1e-9 {
        0.0
    } else {
        g
    }
}

struct Estado<'a> {
    e: &'a Entrada,
    vecinos: Vec<Vec<(usize, f64)>>,
    pos: Vec<Option<(f64, f64)>>,
    padre: Vec<Option<usize>>,
    /// El signo del giro con que se llegó a cada átomo de una cadena (0: ninguno).
    giro: Vec<i8>,
    /// Los ciclos: los anillos dados y los que forman los enlaces. `Some(i)`: el anillo `i`.
    ciclos: Vec<(Vec<usize>, Option<usize>)>,
    plantillas: Vec<Option<Plantilla>>,
    cola: VecDeque<usize>,
}

pub(crate) fn disponer(e: &Entrada) -> Salida {
    let n = e.pos.len();
    let mut vecinos = vec![Vec::new(); n];
    for &(a, b, orden) in &e.enlaces {
        if a != b {
            vecinos[a].push((b, orden));
            vecinos[b].push((a, orden));
        }
    }
    let mut ciclos: Vec<(Vec<usize>, Option<usize>)> = e
        .anillos
        .iter()
        .enumerate()
        .map(|(i, a)| (a.ids.clone(), Some(i)))
        .collect();
    for c in ciclos_de_enlaces(&vecinos) {
        let mut clave = c.clone();
        clave.sort_unstable();
        let repetido = ciclos.iter().any(|(d, _)| {
            let mut k = d.clone();
            k.sort_unstable();
            k == clave
        });
        if !repetido {
            ciclos.push((c, None));
        }
    }
    let mut s = Estado {
        e,
        vecinos,
        pos: e.pos.clone(),
        padre: vec![None; n],
        giro: vec![0; n],
        ciclos,
        plantillas: vec![None; e.anillos.len()],
        cola: (0..n).filter(|&i| e.pos[i].is_some()).collect(),
    };
    // Una cadena entre dos átomos ya ubicados va de uno al otro, antes que nada.
    while s.tender_puente() {}
    loop {
        while let Some(p) = s.cola.pop_front() {
            s.expandir(p);
        }
        let Some(semilla) = (0..n).find(|&i| s.pos[i].is_none()) else {
            break;
        };
        // Otra parte suelta: a la derecha de lo ubicado.
        let ubicados: Vec<(f64, f64)> = s.pos.iter().flatten().copied().collect();
        let lugar = if ubicados.is_empty() {
            (0.0, 0.0)
        } else {
            let max_x = ubicados.iter().map(|p| p.0).fold(f64::MIN, f64::max);
            let min_y = ubicados.iter().map(|p| p.1).fold(f64::MAX, f64::min);
            let max_y = ubicados.iter().map(|p| p.1).fold(f64::MIN, f64::max);
            (max_x + SEP_COMPONENTES, (min_y + max_y) / 2.0)
        };
        s.poner(semilla, lugar, None);
    }
    // Un anillo dado cuyos átomos se ubicaron por otro lado: la plantilla sale de ellos.
    for (i, a) in e.anillos.iter().enumerate() {
        if !a.auto || s.plantillas[i].is_some() || a.ids.len() < 3 {
            continue;
        }
        let k = a.ids.len() as f64;
        let ps: Vec<(f64, f64)> = a
            .ids
            .iter()
            .map(|&v| s.pos[v].unwrap_or((0.0, 0.0)))
            .collect();
        let c = ps
            .iter()
            .fold((0.0, 0.0), |c, p| (c.0 + p.0 / k, c.1 + p.1 / k));
        s.plantillas[i] = Some(Plantilla {
            centro: c,
            inicio: grados(ang(c, ps[0])),
            horario: normal(ang(c, ps[1]) - ang(c, ps[0])) < 0.0,
        });
    }
    // Los anillos dados quedan como su plantilla (salvo los átomos que se dieron), así el
    // centro que se escribe los vuelve a dibujar igual.
    for (i, pl) in s.plantillas.iter().enumerate() {
        let Some(pl) = pl else { continue };
        let ids = &e.anillos[i].ids;
        let k = ids.len() as f64;
        let r = 1.0 / (2.0 * (PI / k).sin());
        let paso = if pl.horario {
            -2.0 * PI / k
        } else {
            2.0 * PI / k
        };
        for (j, &v) in ids.iter().enumerate() {
            if e.pos[v].is_none() {
                s.pos[v] = Some(polar(
                    pl.centro,
                    r,
                    pl.inicio.to_radians() + paso * j as f64,
                ));
            }
        }
    }
    Salida {
        pos: s.pos.into_iter().map(|p| p.unwrap_or((0.0, 0.0))).collect(),
        padre: s.padre,
        anillos: s.plantillas,
    }
}

/// Los ciclos cortos del grafo: para cada enlace que cierra un ciclo (fuera de un árbol de
/// recorrido), el camino más corto entre sus extremos sin usarlo.
fn ciclos_de_enlaces(vecinos: &[Vec<(usize, f64)>]) -> Vec<Vec<usize>> {
    let n = vecinos.len();
    let mut visto = vec![false; n];
    let mut arbol = std::collections::HashSet::new();
    for r in 0..n {
        if visto[r] {
            continue;
        }
        visto[r] = true;
        let mut cola = VecDeque::from([r]);
        while let Some(u) = cola.pop_front() {
            for &(v, _) in &vecinos[u] {
                if !visto[v] {
                    visto[v] = true;
                    arbol.insert((u.min(v), u.max(v)));
                    cola.push_back(v);
                }
            }
        }
    }
    let mut salida = Vec::new();
    for u in 0..n {
        for &(v, _) in &vecinos[u] {
            if u < v && !arbol.contains(&(u, v)) {
                if let Some(camino) = camino_sin(vecinos, u, v) {
                    if (3..=MAX_CICLO).contains(&camino.len()) {
                        salida.push(camino);
                    }
                }
            }
        }
    }
    salida
}

/// El camino más corto de `u` a `v` sin el enlace directo entre ellos.
fn camino_sin(vecinos: &[Vec<(usize, f64)>], u: usize, v: usize) -> Option<Vec<usize>> {
    let mut previo = vec![usize::MAX; vecinos.len()];
    previo[u] = u;
    let mut cola = VecDeque::from([u]);
    while let Some(x) = cola.pop_front() {
        if x == v {
            break;
        }
        for &(y, _) in &vecinos[x] {
            if previo[y] == usize::MAX && !(x == u && y == v) {
                previo[y] = x;
                cola.push_back(y);
            }
        }
    }
    if previo[v] == usize::MAX {
        return None;
    }
    let mut camino = vec![v];
    let mut x = v;
    while x != u {
        x = previo[x];
        camino.push(x);
    }
    camino.reverse();
    Some(camino)
}

impl Estado<'_> {
    /// Ubica la cadena más corta de átomos sin ubicar (fuera de los ciclos) que une dos átomos
    /// ubicados no enlazados: en zigzag con enlaces de largo 1 si alcanza, y si no, derecha.
    /// Devuelve si ubicó alguna.
    fn tender_puente(&mut self) -> bool {
        let n = self.pos.len();
        let en_ciclo: Vec<bool> = (0..n)
            .map(|i| self.ciclos.iter().any(|(ids, _)| ids.contains(&i)))
            .collect();
        let libre =
            |i: usize| self.pos[i].is_none() && !en_ciclo[i] && self.e.relativos[i].is_none();
        for a in 0..n {
            if self.pos[a].is_none() {
                continue;
            }
            // Recorrido a lo ancho por átomos libres, desde `a`.
            let mut previo = vec![usize::MAX; n];
            previo[a] = a;
            let mut cola = VecDeque::from([a]);
            let mut destino = None;
            'buscar: while let Some(x) = cola.pop_front() {
                for &(y, _) in &self.vecinos[x] {
                    if previo[y] != usize::MAX {
                        continue;
                    }
                    if self.pos[y].is_some() {
                        if x != a {
                            previo[y] = x;
                            destino = Some(y);
                            break 'buscar;
                        }
                        continue;
                    }
                    if libre(y) {
                        previo[y] = x;
                        cola.push_back(y);
                    }
                }
            }
            let Some(b) = destino else { continue };
            let mut camino = vec![b];
            let mut x = b;
            while x != a {
                x = previo[x];
                camino.push(x);
            }
            camino.reverse();
            let (Some(pa), Some(pb)) = (self.pos[a], self.pos[b]) else {
                continue;
            };
            let m = (camino.len() - 1) as f64;
            let d = dist(pa, pb);
            let base = ang(pa, pb);
            // Zigzag: los átomos alternan entre el eje y un costado a distancia h, con paso s a
            // lo largo; con una cantidad impar de enlaces el eje queda girado para que el
            // último caiga del costado.
            let impar = (camino.len() - 1) % 2 == 1;
            let (s_paso, h, giro) = if d >= m {
                (d / m, 0.0, 0.0)
            } else if impar {
                let s2 = ((d * d - 1.0) / (m * m - 1.0)).max(0.0);
                let (sp, h) = (s2.sqrt(), (1.0 - s2).max(0.0).sqrt());
                (sp, h, -(h).atan2(m * sp))
            } else {
                let sp = d / m;
                (sp, (1.0 - sp * sp).max(0.0).sqrt(), 0.0)
            };
            let eje = base + giro;
            let lado = eje + PI / 2.0;
            for (k, &v) in camino.iter().enumerate().skip(1).take(camino.len() - 2) {
                let afuera = if k % 2 == 1 { h } else { 0.0 };
                let p = polar(polar(pa, s_paso * k as f64, eje), afuera, lado);
                self.poner(v, p, Some(camino[k - 1]));
            }
            return true;
        }
        false
    }

    fn poner(&mut self, i: usize, p: (f64, f64), padre: Option<usize>) {
        self.pos[i] = Some(p);
        self.padre[i] = padre;
        self.cola.push_back(i);
    }

    /// Ubica lo que cuelga del átomo `p`, ya ubicado.
    fn expandir(&mut self, p: usize) {
        let pp = self.pos[p].expect("ubicado");
        // 1. Los `from` con ángulo que salen de `p`.
        for c in 0..self.pos.len() {
            if self.pos[c].is_some() {
                continue;
            }
            if let Some(Relativo {
                base,
                angulo: Some(a),
                largo,
            }) = self.e.relativos[c]
            {
                if base == p {
                    self.poner(c, polar(pp, largo, a.to_radians()), Some(p));
                }
            }
        }
        // 2. Los anillos de `p` que faltan, primero los que tienen más átomos ubicados.
        loop {
            let pendiente = self
                .ciclos
                .iter()
                .enumerate()
                .filter(|(_, (ids, _))| {
                    ids.contains(&p) && ids.iter().any(|&v| self.pos[v].is_none())
                })
                .max_by_key(|(i, (ids, _))| {
                    (
                        ids.iter().filter(|&&v| self.pos[v].is_some()).count(),
                        usize::MAX - i,
                    )
                })
                .map(|(i, _)| i);
            let Some(i) = pendiente else { break };
            self.ubicar_ciclo(i);
        }
        // 3. Los vecinos que faltan: cadena o sustituyentes.
        let hijos: Vec<usize> = self.vecinos[p]
            .iter()
            .map(|&(v, _)| v)
            .filter(|&v| self.pos[v].is_none())
            // Un `from` desde otro átomo se ubica desde ese.
            .filter(|&v| self.e.relativos[v].is_none_or(|r| r.base == p))
            .fold(Vec::new(), |mut l, v| {
                if !l.contains(&v) {
                    l.push(v);
                }
                l
            });
        if !hijos.is_empty() {
            self.ubicar_hijos(p, hijos);
        }
    }

    fn vecinos_ubicados(&self, p: usize) -> Vec<f64> {
        let pp = self.pos[p].expect("ubicado");
        self.vecinos[p]
            .iter()
            .filter_map(|&(v, _)| self.pos[v].map(|q| ang(pp, q)))
            .collect()
    }

    /// La dirección del medio del hueco más grande entre los vecinos ubicados de `p` y su
    /// tamaño (arriba, si no tiene).
    fn hueco(&self, p: usize) -> (f64, f64) {
        let mut d = self.vecinos_ubicados(p);
        if d.is_empty() {
            return (PI / 2.0, 2.0 * PI);
        }
        d.sort_by(f64::total_cmp);
        let mut mejor = (d[0] + PI, 2.0 * PI);
        if d.len() > 1 {
            mejor = (0.0, -1.0);
            for k in 0..d.len() {
                let a = d[k];
                let b = if k + 1 < d.len() {
                    d[k + 1]
                } else {
                    d[0] + 2.0 * PI
                };
                if b - a > mejor.1 + 1e-9 {
                    mejor = ((a + b) / 2.0, b - a);
                }
            }
        }
        mejor
    }

    /// La distancia del punto al átomo ubicado más cercano, salvo los de `salvo`.
    fn espacio(&self, q: (f64, f64), salvo: &[usize]) -> f64 {
        self.pos
            .iter()
            .enumerate()
            .filter(|(i, _)| !salvo.contains(i))
            .filter_map(|(_, p)| p.map(|p| dist(p, q)))
            .fold(f64::INFINITY, f64::min)
    }

    fn ubicar_ciclo(&mut self, i: usize) {
        let ids = self.ciclos[i].0.clone();
        let dado = self.ciclos[i].1;
        let k = ids.len();
        let kf = k as f64;
        let ubicado: Vec<bool> = ids.iter().map(|&v| self.pos[v].is_some()).collect();
        // El tramo más largo de átomos ubicados contiguos (en el orden del ciclo).
        let mut mejor = (0, 0);
        for ini in 0..k {
            // Un tramo empieza en un ubicado cuyo anterior no lo está (hay alguno sin ubicar).
            if !ubicado[ini] || ubicado[(ini + k - 1) % k] {
                continue;
            }
            let largo = (0..k).take_while(|&j| ubicado[(ini + j) % k]).count();
            if largo > mejor.1 {
                mejor = (ini, largo);
            }
        }
        let (ini, largo) = mejor;
        if largo == 0 {
            return;
        }
        let a = ids[ini];
        let pa = self.pos[a].expect("ubicado");
        let mut candidatos: Vec<((f64, f64), f64, f64, f64)> = Vec::new(); // centro, radio, θa, paso
        if largo >= 2 {
            // Comparte un enlace (o más): del otro lado.
            let b = ids[(ini + 1) % k];
            let pb = self.pos[b].expect("ubicado");
            let lado = dist(pa, pb).max(1e-6);
            let r = lado / (2.0 * (PI / kf).sin());
            let apotema = lado / (2.0 * (PI / kf).tan());
            let medio = ((pa.0 + pb.0) / 2.0, (pa.1 + pb.1) / 2.0);
            let perpendicular = ang(pa, pb) + PI / 2.0;
            for giro in [0.0, PI] {
                let c = polar(medio, apotema, perpendicular + giro);
                let paso = normal(ang(c, pb) - ang(c, pa));
                candidatos.push((c, r, ang(c, pa), paso.signum() * 2.0 * PI / kf));
            }
        } else {
            // Se entra por un átomo: el centro en la dirección más libre.
            let r = 1.0 / (2.0 * (PI / kf).sin());
            let (dir, _) = self.hueco(a);
            let c = polar(pa, r, dir);
            for signo in [1.0, -1.0] {
                candidatos.push((c, r, dir + PI, signo * 2.0 * PI / kf));
            }
        }
        // El que deja más espacio a los átomos que se agregan.
        let mut elegido = None;
        let mut mejor_espacio = f64::NEG_INFINITY;
        for (c, r, ta, paso) in candidatos {
            let nuevos: Vec<(usize, (f64, f64))> = (0..k)
                .filter(|&j| !ubicado[(ini + j) % k])
                .map(|j| (ids[(ini + j) % k], polar(c, r, ta + paso * j as f64)))
                .collect();
            let mut esp = self.espacio(c, &ids);
            for (_, q) in &nuevos {
                esp = esp.min(self.espacio(*q, &ids));
            }
            if esp > mejor_espacio + 1e-9 {
                mejor_espacio = esp;
                elegido = Some((c, r, ta, paso, nuevos));
            }
        }
        let Some((c, _, ta, paso, nuevos)) = elegido else {
            return;
        };
        for &(v, q) in &nuevos {
            // El padre: el vecino del ciclo que ya está ubicado o el anterior.
            let pos_en = ids.iter().position(|&x| x == v).unwrap_or(0);
            let anterior = ids[(pos_en + k - 1) % k];
            self.poner(v, q, Some(anterior));
        }
        if let Some(d) = dado {
            if self.e.anillos[d].auto {
                let idx0 = (k - ini) % k;
                self.plantillas[d] = Some(Plantilla {
                    centro: c,
                    inicio: grados(ta + paso * idx0 as f64),
                    horario: paso < 0.0,
                });
            }
        }
    }

    fn ubicar_hijos(&mut self, p: usize, mut hijos: Vec<usize>) {
        let pp = self.pos[p].expect("ubicado");
        let d = self.vecinos_ubicados(p);
        let triple = self.vecinos[p].iter().any(|&(_, o)| o >= 3.0);
        let dobles = self.vecinos[p].iter().filter(|&&(_, o)| o == 2.0).count();
        let lineal = triple || dobles >= 2;
        // La rama más grande sigue la cadena.
        let tam: Vec<usize> = hijos.iter().map(|&h| self.rama(p, h)).collect();
        let mut orden: Vec<usize> = (0..hijos.len()).collect();
        orden.sort_by_key(|&i| std::cmp::Reverse(tam[i]));
        hijos = orden.iter().map(|&i| hijos[i]).collect();
        let k = hijos.len();
        let sesenta = PI / 3.0;
        // Ángulos propuestos y el giro de cada hijo.
        let mut propuestos: Vec<(f64, i8)> = Vec::new();
        match d.len() {
            0 => {
                let angs: Vec<f64> = match k {
                    1 => vec![PI / 6.0],
                    2 => vec![-5.0 * PI / 6.0, -PI / 6.0],
                    3 => vec![PI / 2.0, -5.0 * PI / 6.0, -PI / 6.0],
                    _ => (0..k).map(|j| 2.0 * PI * j as f64 / k as f64).collect(),
                };
                let giro = if k == 1 { 1 } else { 0 };
                propuestos.extend(angs.into_iter().map(|a| (a, giro)));
            }
            1 => {
                let entra = d[0] + PI;
                let s = match self.giro[p] {
                    0 => {
                        // Sin giro previo: hacia lo más horizontal.
                        if (entra + sesenta).sin().abs() <= (entra - sesenta).sin().abs() {
                            1
                        } else {
                            -1
                        }
                    }
                    g => -g,
                };
                let sf = f64::from(s);
                if lineal && k == 1 {
                    propuestos.push((entra, self.giro[p]));
                } else if k <= 2 {
                    propuestos.push((entra + sf * sesenta, s));
                    if k == 2 {
                        propuestos.push((entra - sf * sesenta, -s));
                    }
                } else {
                    for j in 1..=k {
                        propuestos.push((d[0] + 2.0 * PI * j as f64 / (k + 1) as f64, 0));
                    }
                }
            }
            _ => {
                let (medio, tam) = self.hueco(p);
                let ini = medio - tam / 2.0;
                for j in 1..=k {
                    propuestos.push((ini + tam * j as f64 / (k + 1) as f64, 0));
                }
            }
        }
        for (h, (a, g)) in hijos.into_iter().zip(propuestos) {
            let largo = self.e.relativos[h].map_or(1.0, |r| r.largo);
            let mut q = polar(pp, largo, a);
            if self.espacio(q, &[p]) < HOLGURA {
                // Ocupado: la dirección con más espacio, lejos de los otros enlaces de `p`.
                let usados = self.vecinos_ubicados(p);
                let mut mejor = (f64::NEG_INFINITY, q);
                for paso in 0..24 {
                    let b = a + PI * f64::from(paso) / 12.0;
                    if usados.iter().any(|&u| normal(b - u).abs() < PI / 7.0) {
                        continue;
                    }
                    let cand = polar(pp, largo, b);
                    let esp = self.espacio(cand, &[p]);
                    if esp > mejor.0 + 1e-9 {
                        mejor = (esp, cand);
                    }
                }
                q = mejor.1;
            }
            self.giro[h] = g;
            self.poner(h, q, Some(p));
        }
    }

    /// Cuántos átomos sin ubicar cuelgan de `h` (sin pasar por `p`), hasta 64.
    fn rama(&self, p: usize, h: usize) -> usize {
        let mut visto = vec![false; self.pos.len()];
        visto[p] = true;
        visto[h] = true;
        let mut cola = VecDeque::from([h]);
        let mut n = 0;
        while let Some(x) = cola.pop_front() {
            n += 1;
            if n >= 64 {
                break;
            }
            for &(y, _) in &self.vecinos[x] {
                if !visto[y] && self.pos[y].is_none() {
                    visto[y] = true;
                    cola.push_back(y);
                }
            }
        }
        n
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entrada(n: usize, enlaces: &[(usize, usize, f64)]) -> Entrada {
        let mut pos = vec![None; n];
        pos[0] = Some((0.0, 0.0));
        Entrada {
            pos,
            enlaces: enlaces.to_vec(),
            anillos: Vec::new(),
            relativos: vec![None; n],
        }
    }

    fn cerca(a: (f64, f64), b: (f64, f64)) -> bool {
        dist(a, b) < 1e-6
    }

    fn sin_choques(pos: &[(f64, f64)]) {
        for i in 0..pos.len() {
            for j in i + 1..pos.len() {
                assert!(dist(pos[i], pos[j]) > 0.5, "{i} y {j} se pisan: {pos:?}");
            }
        }
    }

    #[test]
    fn una_cadena_va_en_zigzag() {
        let e = entrada(5, &[(0, 1, 1.0), (1, 2, 1.0), (2, 3, 1.0), (3, 4, 1.0)]);
        let s = disponer(&e);
        // Todos los enlaces miden 1 y los ángulos alternan: 30°, −30°, 30°, −30°.
        for (i, esperado) in [30.0, 330.0, 30.0, 330.0].iter().enumerate() {
            let a = grados(ang(s.pos[i], s.pos[i + 1]));
            assert!((a - esperado).abs() < 1e-6, "enlace {i}: {a}");
            assert!((dist(s.pos[i], s.pos[i + 1]) - 1.0).abs() < 1e-9);
        }
    }

    #[test]
    fn un_triple_sigue_derecho() {
        let e = entrada(4, &[(0, 1, 1.0), (1, 2, 3.0), (2, 3, 1.0)]);
        let s = disponer(&e);
        let a1 = ang(s.pos[0], s.pos[1]);
        let a2 = ang(s.pos[1], s.pos[2]);
        let a3 = ang(s.pos[2], s.pos[3]);
        // Los dos carbonos del triple son lineales: los cuatro átomos en fila.
        assert!(normal(a2 - a1).abs() < 1e-9);
        assert!(normal(a3 - a2).abs() < 1e-9);
    }

    #[test]
    fn un_ciclo_de_enlaces_es_un_hexagono_regular() {
        let enlaces: Vec<(usize, usize, f64)> = (0..6)
            .map(|i| (i, (i + 1) % 6, 1.0))
            .chain([(0, 6, 1.0)])
            .collect();
        let e = entrada(7, &enlaces);
        let s = disponer(&e);
        for i in 0..6 {
            assert!((dist(s.pos[i], s.pos[(i + 1) % 6]) - 1.0).abs() < 1e-9);
        }
        // El centro, a distancia 1 de todos.
        let c = (0..6).fold((0.0, 0.0), |c, i| {
            (c.0 + s.pos[i].0 / 6.0, c.1 + s.pos[i].1 / 6.0)
        });
        for &p in &s.pos[..6] {
            assert!((dist(c, p) - 1.0).abs() < 1e-9);
        }
        // El sustituyente, hacia afuera.
        assert!(dist(c, s.pos[6]) > 1.9);
        sin_choques(&s.pos);
    }

    #[test]
    fn dos_anillos_que_comparten_un_enlace_quedan_uno_al_lado_del_otro() {
        // Naftaleno: dos hexágonos que comparten 0-5 (el anillo dado 1 sin centro).
        let mut e = entrada(10, &[]);
        let a: Vec<usize> = (0..6).collect();
        let b = vec![5, 0, 6, 7, 8, 9];
        for anillo in [&a, &b] {
            for j in 0..6 {
                e.enlaces.push((anillo[j], anillo[(j + 1) % 6], 1.0));
            }
        }
        // El primero, ubicado (como `center`, `start: 90`).
        for (j, &v) in a.iter().enumerate() {
            e.pos[v] = Some(polar((0.0, 0.0), 1.0, PI / 2.0 + PI / 3.0 * j as f64));
        }
        e.anillos = vec![
            AnilloDado {
                ids: a.clone(),
                auto: false,
            },
            AnilloDado { ids: b, auto: true },
        ];
        let s = disponer(&e);
        sin_choques(&s.pos);
        let pl = s.anillos[1].expect("plantilla");
        assert!((dist(pl.centro, (0.0, 0.0)) - 3f64.sqrt()).abs() < 1e-9);
        // La plantilla reproduce las posiciones.
        let paso = if pl.horario { -PI / 3.0 } else { PI / 3.0 };
        for (j, &v) in [5, 0, 6, 7, 8, 9].iter().enumerate() {
            let q = polar(pl.centro, 1.0, pl.inicio.to_radians() + paso * j as f64);
            assert!(cerca(q, s.pos[v]), "{v}: {q:?} {:?}", s.pos[v]);
        }
    }

    #[test]
    fn un_from_sin_angulo_va_al_hueco_y_con_angulo_se_respeta() {
        // Un carbono con dos vecinos dados y un tercero sin ángulo.
        let mut e = entrada(4, &[(0, 1, 1.0), (0, 2, 1.0), (0, 3, 1.0)]);
        e.relativos[1] = Some(Relativo {
            base: 0,
            angulo: Some(90.0),
            largo: 1.0,
        });
        e.relativos[2] = Some(Relativo {
            base: 0,
            angulo: Some(210.0),
            largo: 1.0,
        });
        e.relativos[3] = Some(Relativo {
            base: 0,
            angulo: None,
            largo: 1.2,
        });
        let s = disponer(&e);
        assert!(cerca(s.pos[1], (0.0, 1.0)));
        let a = grados(ang(s.pos[0], s.pos[3]));
        assert!((a - 330.0).abs() < 1e-6, "{a}");
        assert!((dist(s.pos[0], s.pos[3]) - 1.2).abs() < 1e-9);
    }

    #[test]
    fn una_cadena_entre_dos_fijos_los_une_con_enlaces_de_largo_1() {
        for (n_medio, d) in [(3, 3.2), (4, 3.6), (2, 1.5), (3, 6.0)] {
            let n = n_medio + 2;
            let mut e = entrada(n, &[]);
            e.pos[1] = Some((d, 0.0));
            e.enlaces.push((0, 2, 1.0));
            for k in 2..n - 1 {
                e.enlaces.push((k, k + 1, 1.0));
            }
            e.enlaces.push((n - 1, 1, 1.0));
            let s = disponer(&e);
            let camino: Vec<usize> = std::iter::once(0).chain(2..n).chain([1]).collect();
            for t in camino.windows(2) {
                let l = dist(s.pos[t[0]], s.pos[t[1]]);
                let esperado = (d / (n_medio + 1) as f64).max(1.0);
                assert!((l - esperado).abs() < 1e-9, "{n_medio} en {d}: {l}");
            }
        }
    }

    #[test]
    fn las_partes_sueltas_van_a_la_derecha() {
        let e = entrada(4, &[(0, 1, 1.0), (2, 3, 1.0)]);
        let s = disponer(&e);
        assert!(s.pos[2].0 > s.pos[1].0 + 1.0);
        sin_choques(&s.pos);
    }

    #[test]
    fn un_carbono_con_cuatro_sustituyentes_en_cruz() {
        let e = entrada(5, &[(0, 1, 1.0), (0, 2, 1.0), (0, 3, 1.0), (0, 4, 1.0)]);
        let s = disponer(&e);
        sin_choques(&s.pos);
        for i in 1..5 {
            assert!((dist(s.pos[0], s.pos[i]) - 1.0).abs() < 1e-9);
        }
    }
}
