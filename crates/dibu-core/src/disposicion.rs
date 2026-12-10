//! Disposición automática de los diagramas con posiciones (P&ID, instrumentación): ubica las
//! piezas que no traen `at` a partir de las conexiones.
//!
//! Los equipos se acomodan por capas, en la dirección del flujo (Sugiyama simplificado): se cortan
//! los reciclos, cada equipo va a la capa de su camino más largo desde una entrada, se ordenan
//! las capas por baricentro y la altura de cada equipo se elige para que sus cañerías queden
//! rectas. Sólo las cañerías de proceso definen las capas: un equipo que se conecta únicamente
//! por servicios o señales (el conector del vapor de un rehervidor, por ejemplo) es un satélite
//! y va al lado del puerto al que se conecta. Los instrumentos van al lado de lo que miden,
//! hacia donde mira el puerto, y los que sólo se conectan con otros instrumentos (los
//! controladores), por encima de ellos.
//!
//! Las posiciones van en unidades de la grilla del diagrama y son centros. Las fijas (las que
//! el autor escribió) se respetan: lo automático se acomoda alrededor.

use crate::Punto;
use std::collections::{BTreeMap, BTreeSet};

/// Dirección hacia afuera de un puerto, `(0, -1)` hacia arriba.
pub type Dir = (f64, f64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Clase {
    Equipo,
    Instrumento,
    /// Un punto fijo (un extremo `[x, y]` de una línea): no se dibuja ni se mueve, pero lo que
    /// sólo se conecta con él se ubica a su lado.
    Punto,
}

/// Una pieza del diagrama.
#[derive(Debug, Clone)]
pub struct Nodo {
    /// Ancho y alto, en unidades.
    pub tam: Punto,
    /// La posición que escribió el autor, si la hay.
    pub fijo: Option<Punto>,
    pub clase: Clase,
    /// El alto del rótulo que va debajo (tag, nombre, especificaciones), en unidades.
    pub rotulo: f64,
    /// El área a la que pertenece, si pertenece a alguna: los de una misma área quedan
    /// contiguos en cada capa, para que el rectángulo del área no se mezcle con otros.
    pub grupo: Option<usize>,
}

/// Una conexión entre dos piezas, con el puerto de cada extremo: su desplazamiento respecto
/// del centro (en unidades) y su dirección, si es un puerto con dirección.
#[derive(Debug, Clone)]
pub struct Arista {
    pub a: usize,
    pub b: usize,
    pub off_a: Punto,
    pub dir_a: Option<Dir>,
    pub off_b: Punto,
    pub dir_b: Option<Dir>,
    pub tipo: Tipo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    /// Cañería de proceso: define la dirección del flujo y las capas.
    Proceso,
    /// Cañería de un servicio (vapor, agua): no define capas, pero no se la pisa.
    Servicio,
    /// Una señal.
    Senial,
}

/// La posición de un equipo o instrumento de un diagrama, como la devuelven los tipos con
/// disposición automática (`process`, `instrumentation`), para escribirla en el archivo.
#[derive(Debug, Clone, PartialEq)]
pub struct Posicion {
    /// `equipment` o `instruments`.
    pub lista: &'static str,
    /// El índice en esa lista.
    pub indice: usize,
    pub id: String,
    /// El centro, en unidades de la grilla.
    pub at: Punto,
    /// El ancho y el alto, en unidades (el de un instrumento es su diámetro).
    pub tam: Punto,
    /// Si la calculó la disposición automática (no tenía `at`).
    pub automatica: bool,
}

/// Separación horizontal entre capas y vertical entre equipos de una misma capa.
const SEP_X: f64 = 1.8;
const SEP_Y: f64 = 1.2;
/// Lo que se aleja una cañería de un puerto vertical antes de doblar.
const SALIDA: f64 = 0.8;
/// Separación entre componentes desconectados, uno debajo del otro.
const SEP_COMPONENTES: f64 = 2.0;
/// Radio de un instrumento y distancia de su centro al puerto que mide.
const RADIO_INSTR: f64 = 0.45;
/// Espacio libre entre un puerto y el satélite o instrumento que se ubica junto a él.
const HUECO_INSTR: f64 = 0.75;
const HUECO_SATELITE: f64 = 1.0;
/// Margen entre piezas al buscar un lugar libre.
const MARGEN: f64 = 0.3;

/// Las posiciones (centros) de todos los nodos, en el mismo orden. Las fijas no cambian.
pub fn disponer(nodos: &[Nodo], aristas: &[Arista]) -> Vec<Punto> {
    let mut pos: Vec<Option<Punto>> = nodos.iter().map(|n| n.fijo).collect();
    let satelites = disponer_equipos(nodos, aristas, &mut pos);
    disponer_satelites(nodos, aristas, &mut pos, satelites);
    let instrumentos: Vec<usize> = (0..nodos.len())
        .filter(|&i| nodos[i].clase == Clase::Instrumento && pos[i].is_none())
        .collect();
    disponer_satelites(nodos, aristas, &mut pos, instrumentos);
    let mut salida: Vec<Punto> = pos.into_iter().map(|p| p.unwrap_or((0.0, 0.0))).collect();
    // Sin nada fijo, el dibujo empieza en (0, 0).
    if nodos.iter().all(|n| n.fijo.is_none()) && !nodos.is_empty() {
        let x0 = nodos
            .iter()
            .zip(&salida)
            .map(|(n, p)| p.0 - medio(n).0)
            .fold(f64::INFINITY, f64::min);
        let y0 = nodos
            .iter()
            .zip(&salida)
            .map(|(n, p)| p.1 - medio(n).1)
            .fold(f64::INFINITY, f64::min);
        for p in &mut salida {
            p.0 -= x0;
            p.1 -= y0;
        }
    }
    for (n, p) in nodos.iter().zip(&mut salida) {
        if n.fijo.is_none() {
            *p = (redondear(p.0), redondear(p.1));
        }
    }
    salida
}

/// Redondeo a centésimos: alinear puertos da valores como 3,96 y un redondeo más grueso
/// dejaría un escalón en la cañería.
fn redondear(v: f64) -> f64 {
    let r = (v * 100.0).round() / 100.0;
    if r == 0.0 {
        0.0
    } else {
        r
    }
}

fn medio(n: &Nodo) -> Punto {
    match n.clase {
        Clase::Equipo => (n.tam.0 / 2.0, n.tam.1 / 2.0),
        Clase::Instrumento => (RADIO_INSTR, RADIO_INSTR),
        Clase::Punto => (0.0, 0.0),
    }
}

// --------------------------------------------------------------------------- equipos

/// Una conexión de flujo vista desde un equipo: el otro extremo y los puertos (el propio y el
/// del otro).
#[derive(Clone, Copy)]
struct Vecino {
    otro: usize,
    off_propio: Punto,
    dir_propio: Option<Dir>,
    off_otro: Punto,
    dir_otro: Option<Dir>,
}

/// Ubica los equipos por capas y devuelve los satélites (sin ubicar).
fn disponer_equipos(nodos: &[Nodo], aristas: &[Arista], pos: &mut [Option<Punto>]) -> Vec<usize> {
    let es_equipo = |i: usize| nodos[i].clase == Clase::Equipo;
    // Un extremo `[x, y]` de una cañería es un nodo fijo de su cadena: la ancla, como un
    // equipo con `at`.
    let en_cadena = |i: usize| es_equipo(i) || nodos[i].clase == Clase::Punto;
    let flujo: Vec<&Arista> = aristas
        .iter()
        .filter(|a| {
            a.tipo == Tipo::Proceso
                && a.a != a.b
                && en_cadena(a.a)
                && en_cadena(a.b)
                && (es_equipo(a.a) || es_equipo(a.b))
        })
        .collect();
    // Satélites: sin cañerías de proceso, pero conectados con algún equipo.
    let satelites: Vec<usize> = (0..nodos.len())
        .filter(|&i| {
            es_equipo(i)
                && pos[i].is_none()
                && !flujo.iter().any(|a| a.a == i || a.b == i)
                && aristas.iter().any(|a| {
                    let ancla = |k: usize| nodos[k].clase != Clase::Instrumento;
                    (a.a == i && a.b != i && ancla(a.b)) || (a.b == i && a.a != i && ancla(a.a))
                })
        })
        .collect();
    let equipos: Vec<usize> = (0..nodos.len())
        .filter(|&i| es_equipo(i) && !satelites.contains(&i))
        .collect();
    if equipos.iter().all(|&i| pos[i].is_some()) {
        return satelites;
    }
    let mut vecinos: Vec<Vec<Vecino>> = vec![Vec::new(); nodos.len()];
    for a in &flujo {
        vecinos[a.a].push(Vecino {
            otro: a.b,
            off_propio: a.off_a,
            dir_propio: a.dir_a,
            off_otro: a.off_b,
            dir_otro: a.dir_b,
        });
        vecinos[a.b].push(Vecino {
            otro: a.a,
            off_propio: a.off_b,
            dir_propio: a.dir_b,
            off_otro: a.off_a,
            dir_otro: a.dir_a,
        });
    }

    // Con áreas (y sin nada fijo), cada área es un bloque que se acomoda solo, y los bloques
    // se acomodan entre sí: así las áreas no se mezclan.
    let hay_grupos = equipos.iter().any(|&i| nodos[i].grupo.is_some());
    if hay_grupos && equipos.iter().all(|&i| pos[i].is_none()) {
        // Los bloques son de equipos: sin las anclas (que van al lado, como satélites).
        let flujo: Vec<&Arista> = flujo
            .into_iter()
            .filter(|a| es_equipo(a.a) && es_equipo(a.b))
            .collect();
        let mut vecinos = vecinos;
        for v in &mut vecinos {
            v.retain(|w| es_equipo(w.otro));
        }
        por_bloques(nodos, &equipos, &flujo, &vecinos, pos);
        return satelites;
    }

    // Componentes conexos (por las cañerías), en el orden del archivo.
    let mut componente = vec![usize::MAX; nodos.len()];
    let mut componentes: Vec<Vec<usize>> = Vec::new();
    for &i in &equipos {
        if componente[i] != usize::MAX {
            continue;
        }
        let k = componentes.len();
        let mut pila = vec![i];
        let mut miembros = Vec::new();
        componente[i] = k;
        while let Some(v) = pila.pop() {
            miembros.push(v);
            for w in &vecinos[v] {
                if componente[w.otro] == usize::MAX {
                    componente[w.otro] = k;
                    pila.push(w.otro);
                }
            }
        }
        miembros.sort_unstable();
        componentes.push(miembros);
    }

    // Los componentes sin nada fijo van debajo de todo lo demás, uno debajo del otro.
    let mut libres: Vec<Vec<usize>> = Vec::new();
    for miembros in componentes {
        let aristas_c: Vec<&Arista> = flujo
            .iter()
            .copied()
            .filter(|a| componente[a.a] == componente[miembros[0]])
            .collect();
        let tiene_fijos = miembros.iter().any(|&i| pos[i].is_some());
        let ubicados = capas(nodos, &miembros, &aristas_c, &vecinos, pos);
        if tiene_fijos {
            for (i, p) in ubicados {
                if pos[i].is_none() {
                    pos[i] = Some(p);
                }
            }
        } else {
            for (i, p) in ubicados {
                pos[i] = Some(p);
            }
            libres.push(miembros);
        }
    }
    let ya: Vec<usize> = equipos
        .iter()
        .copied()
        .filter(|&i| !libres.iter().any(|m| m.contains(&i)))
        .collect();
    // Debajo también de los instrumentos fijos, que no se pueden pisar (sin correrse hacia
    // ellos: la izquierda la marcan los equipos).
    let instr_fijos: Vec<usize> = (0..nodos.len())
        .filter(|&i| nodos[i].clase == Clase::Instrumento && pos[i].is_some())
        .collect();
    let mut fondo = ya
        .iter()
        .chain(&instr_fijos)
        .filter_map(|&i| pos[i].map(|p| p.1 + nodos[i].tam.1 / 2.0))
        .fold(f64::NEG_INFINITY, f64::max);
    let izquierda = ya
        .iter()
        .filter_map(|&i| pos[i].map(|p| p.0 - nodos[i].tam.0 / 2.0))
        .fold(f64::INFINITY, f64::min);
    for miembros in libres {
        let caja = caja_de(nodos, &miembros, pos);
        let dy = if fondo.is_finite() {
            fondo + SEP_COMPONENTES - caja.1
        } else {
            -caja.1
        };
        let dx = if izquierda.is_finite() {
            izquierda - caja.0
        } else {
            -caja.0
        };
        for &i in &miembros {
            if let Some(p) = pos[i] {
                pos[i] = Some((p.0 + dx, p.1 + dy));
            }
        }
        fondo = caja.3 + dy;
    }
    satelites
}

/// Separación entre bloques (áreas): deja lugar para el borde y el nombre de cada área y, en
/// vertical, para los instrumentos que van encima de los equipos.
const SEP_BLOQUES: f64 = 3.2;
const SEP_BLOQUES_Y: f64 = 4.6;

/// La disposición en dos niveles: cada bloque (un área, o un grupo de equipos sin área
/// conectados entre sí) por capas, solo; después, los bloques por capas según las cañerías
/// que los conectan, de izquierda a derecha, y apilados dentro de cada capa.
fn por_bloques(
    nodos: &[Nodo],
    equipos: &[usize],
    flujo: &[&Arista],
    vecinos: &[Vec<Vecino>],
    pos: &mut [Option<Punto>],
) {
    // Los bloques, en el orden del archivo.
    let mut bloque_de: BTreeMap<usize, usize> = BTreeMap::new();
    let mut bloques: Vec<Vec<usize>> = Vec::new();
    let mut de_grupo: BTreeMap<usize, usize> = BTreeMap::new();
    for &i in equipos {
        if let Some(g) = nodos[i].grupo {
            let b = *de_grupo.entry(g).or_insert_with(|| {
                bloques.push(Vec::new());
                bloques.len() - 1
            });
            bloques[b].push(i);
            bloque_de.insert(i, b);
        }
    }
    for &i in equipos {
        if bloque_de.contains_key(&i) {
            continue;
        }
        // Los sin área conectados entre sí (sin pasar por equipos con área).
        let b = bloques.len();
        bloques.push(Vec::new());
        let mut pila = vec![i];
        bloque_de.insert(i, b);
        while let Some(v) = pila.pop() {
            bloques[b].push(v);
            for w in &vecinos[v] {
                if nodos[w.otro].grupo.is_none()
                    && equipos.contains(&w.otro)
                    && !bloque_de.contains_key(&w.otro)
                {
                    bloque_de.insert(w.otro, b);
                    pila.push(w.otro);
                }
            }
        }
    }

    // Cada bloque, solo.
    let mut locales: Vec<Vec<(usize, Punto)>> = Vec::with_capacity(bloques.len());
    let mut cajas: Vec<(f64, f64, f64, f64)> = Vec::with_capacity(bloques.len());
    for (k, miembros) in bloques.iter().enumerate() {
        let mut miembros = miembros.clone();
        miembros.sort_unstable();
        let aristas_b: Vec<&Arista> = flujo
            .iter()
            .copied()
            .filter(|a| bloque_de.get(&a.a) == Some(&k) && bloque_de.get(&a.b) == Some(&k))
            .collect();
        let ubicados = capas(nodos, &miembros, &aristas_b, vecinos, pos);
        let mut tmp: Vec<Option<Punto>> = vec![None; nodos.len()];
        for (i, p) in &ubicados {
            tmp[*i] = Some(*p);
        }
        cajas.push(caja_de(nodos, &miembros, &tmp));
        locales.push(ubicados);
    }

    // Los bloques por capas: reciclos cortados (DFS en orden) y camino más largo.
    let n = bloques.len();
    let mut salientes: Vec<Vec<usize>> = vec![Vec::new(); n];
    for a in flujo {
        let (Some(&x), Some(&y)) = (bloque_de.get(&a.a), bloque_de.get(&a.b)) else {
            continue;
        };
        if x != y && !salientes[x].contains(&y) {
            salientes[x].push(y);
        }
    }
    let mut estado = vec![0u8; n];
    let mut dag: Vec<(usize, usize)> = Vec::new();
    let tiene_entrada: Vec<bool> = (0..n)
        .map(|b| salientes.iter().any(|s| s.contains(&b)))
        .collect();
    let inicios: Vec<usize> = (0..n).filter(|&b| !tiene_entrada[b]).chain(0..n).collect();
    for s0 in inicios {
        if estado[s0] != 0 {
            continue;
        }
        let mut pila = vec![(s0, 0usize)];
        estado[s0] = 1;
        while let Some((v, k)) = pila.pop() {
            if k < salientes[v].len() {
                pila.push((v, k + 1));
                let w = salientes[v][k];
                match estado[w] {
                    1 => dag.push((w, v)),
                    0 => {
                        dag.push((v, w));
                        estado[w] = 1;
                        pila.push((w, 0));
                    }
                    _ => dag.push((v, w)),
                }
            } else {
                estado[v] = 2;
            }
        }
    }
    let mut capa = vec![0usize; n];
    // Camino más largo: como el DAG es chico, alcanza con relajar n veces.
    for _ in 0..n {
        let mut cambio = false;
        for &(a, b) in &dag {
            if capa[b] < capa[a] + 1 {
                capa[b] = capa[a] + 1;
                cambio = true;
            }
        }
        if !cambio {
            break;
        }
    }

    // Ubicación: x por capa de bloques; dentro de la capa, uno debajo del otro.
    let n_capas = capa.iter().max().map_or(0, |m| m + 1);
    let mut x = 0.0;
    for c in 0..n_capas {
        let en_capa: Vec<usize> = (0..n).filter(|&b| capa[b] == c).collect();
        let ancho = en_capa
            .iter()
            .map(|&b| cajas[b].2 - cajas[b].0)
            .fold(0.0, f64::max);
        let mut y = 0.0;
        for b in en_capa {
            let (x0, y0, _, y1) = cajas[b];
            let (dx, dy) = (x - x0, y - y0);
            for &(i, p) in &locales[b] {
                pos[i] = Some((p.0 + dx, p.1 + dy));
            }
            y += y1 - y0 + SEP_BLOQUES_Y;
        }
        x += ancho + SEP_BLOQUES;
    }
}

fn caja_de(nodos: &[Nodo], miembros: &[usize], pos: &[Option<Punto>]) -> (f64, f64, f64, f64) {
    let mut c = (
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    );
    for &i in miembros {
        let Some((x, y)) = pos[i] else {
            continue;
        };
        let (mw, mh) = medio(&nodos[i]);
        c.0 = c.0.min(x - mw);
        c.1 = c.1.min(y - mh);
        c.2 = c.2.max(x + mw);
        c.3 = c.3.max(y + mh + nodos[i].rotulo);
    }
    c
}

/// Las posiciones de un componente, por capas. Los nodos fijos conservan su posición y los
/// demás se acomodan alrededor.
fn capas(
    nodos: &[Nodo],
    miembros: &[usize],
    aristas: &[&Arista],
    vecinos: &[Vec<Vecino>],
    pos: &[Option<Punto>],
) -> Vec<(usize, Punto)> {
    // 1. Ciclos: DFS en el orden del archivo, empezando por las entradas; una arista que vuelve
    // a un nodo de la pila (un reciclo) se da vuelta.
    let mut salientes: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let mut entra: BTreeSet<usize> = BTreeSet::new();
    for a in aristas {
        salientes.entry(a.a).or_default().push(a.b);
        entra.insert(a.b);
    }
    let mut estado: BTreeMap<usize, u8> = BTreeMap::new(); // 1 en la pila, 2 terminado
    let mut dag: Vec<(usize, usize)> = Vec::new();
    let mut orden_dfs: Vec<usize> = Vec::new();
    let inicios: Vec<usize> = miembros
        .iter()
        .copied()
        .filter(|i| !entra.contains(i))
        .chain(miembros.iter().copied())
        .collect();
    for s in inicios {
        if estado.contains_key(&s) {
            continue;
        }
        // DFS iterativa: (nodo, índice de la próxima saliente).
        let mut pila: Vec<(usize, usize)> = vec![(s, 0)];
        estado.insert(s, 1);
        orden_dfs.push(s);
        while let Some((v, k)) = pila.pop() {
            let sal = salientes.get(&v).map(Vec::as_slice).unwrap_or(&[]);
            if k < sal.len() {
                pila.push((v, k + 1));
                let w = sal[k];
                match estado.get(&w) {
                    Some(1) => dag.push((w, v)),
                    Some(_) => dag.push((v, w)),
                    None => {
                        dag.push((v, w));
                        estado.insert(w, 1);
                        orden_dfs.push(w);
                        pila.push((w, 0));
                    }
                }
            } else {
                estado.insert(v, 2);
            }
        }
    }

    // 2. Capas: el camino más largo desde una entrada (Kahn).
    let mut capa: BTreeMap<usize, usize> = miembros.iter().map(|&i| (i, 0)).collect();
    let mut grado: BTreeMap<usize, usize> = miembros.iter().map(|&i| (i, 0)).collect();
    for &(_, b) in &dag {
        if let Some(g) = grado.get_mut(&b) {
            *g += 1;
        }
    }
    let mut cola: Vec<usize> = orden_dfs
        .iter()
        .copied()
        .filter(|i| grado[i] == 0)
        .collect();
    let mut k = 0;
    while k < cola.len() {
        let v = cola[k];
        k += 1;
        for &(a, b) in &dag {
            if a == v {
                let c = capa[&v] + 1;
                if let Some(cb) = capa.get_mut(&b) {
                    *cb = (*cb).max(c);
                }
                if let Some(g) = grado.get_mut(&b) {
                    *g -= 1;
                    if *g == 0 {
                        cola.push(b);
                    }
                }
            }
        }
    }
    let n_capas = capa.values().max().copied().unwrap_or(0) + 1;
    let mut por_capa: Vec<Vec<usize>> = vec![Vec::new(); n_capas];
    for &v in &orden_dfs {
        por_capa[capa[&v]].push(v);
    }

    // 3. Orden dentro de cada capa: baricentro de los vecinos de las capas ya ordenadas, con
    // un sesgo según el puerto (lo que sale por arriba de un equipo va arriba).
    let indice = |por_capa: &Vec<Vec<usize>>| -> BTreeMap<usize, f64> {
        let mut m = BTreeMap::new();
        for c in por_capa {
            for (k, &v) in c.iter().enumerate() {
                m.insert(v, k as f64);
            }
        }
        m
    };
    for barrido in 0..4 {
        let hacia_derecha = barrido % 2 == 0;
        let rango: Vec<usize> = if hacia_derecha {
            (1..n_capas).collect()
        } else {
            (0..n_capas.saturating_sub(1)).rev().collect()
        };
        for l in rango {
            let idx = indice(&por_capa);
            let referencia = if hacia_derecha { l - 1 } else { l + 1 };
            let mut claves: Vec<(f64, usize, usize)> = por_capa[l]
                .iter()
                .enumerate()
                .map(|(k, &v)| {
                    let (suma, n) = vecinos[v]
                        .iter()
                        .filter(|w| capa.get(&w.otro) == Some(&referencia))
                        .fold((0.0, 0usize), |(s, n), w| {
                            let sesgo = w.dir_otro.map(|d| d.1 * 0.4).unwrap_or(0.0)
                                - w.dir_propio.map(|d| d.1 * 0.4).unwrap_or(0.0);
                            (s + idx[&w.otro] + sesgo, n + 1)
                        });
                    let clave = if n > 0 { suma / n as f64 } else { k as f64 };
                    (clave, k, v)
                })
                .collect();
            claves.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            por_capa[l] = claves.into_iter().map(|c| c.2).collect();
        }
    }
    agrupar(nodos, &mut por_capa);

    // 4. x por capa; si hay fijos, las capas se corren para coincidir en promedio con ellos.
    let mut x_capa = Vec::with_capacity(n_capas);
    let mut x = 0.0;
    for c in &por_capa {
        let ancho = c.iter().map(|&v| nodos[v].tam.0).fold(0.0, f64::max);
        x_capa.push(x + ancho / 2.0);
        x += ancho + SEP_X;
    }
    let fijos: Vec<usize> = miembros
        .iter()
        .copied()
        .filter(|&i| pos[i].is_some())
        .collect();
    if !fijos.is_empty() {
        let dx = fijos
            .iter()
            .filter_map(|&i| pos[i].map(|p| p.0 - x_capa[capa[&i]]))
            .sum::<f64>()
            / fijos.len() as f64;
        for xc in &mut x_capa {
            *xc += dx;
        }
    }
    let mut xy: BTreeMap<usize, Punto> = BTreeMap::new();
    for (l, c) in por_capa.iter().enumerate() {
        let mut y = 0.0;
        for &v in c {
            let h = nodos[v].tam.1;
            xy.insert(v, pos[v].unwrap_or((x_capa[l], y + h / 2.0)));
            y += h + nodos[v].rotulo + SEP_Y;
        }
    }

    // 5. y: cada equipo, a la altura que deja rectas sus cañerías, sin superponerse con los de
    // su capa. Barridos de ida y vuelta.
    for barrido in 0..40 {
        let capas_orden: Vec<usize> = if barrido % 2 == 0 {
            (0..n_capas).collect()
        } else {
            (0..n_capas).rev().collect()
        };
        for l in capas_orden {
            let c = &por_capa[l];
            let mut deseado = Vec::with_capacity(c.len());
            let mut peso = Vec::with_capacity(c.len());
            for &v in c {
                if let Some(f) = pos[v] {
                    deseado.push(f.1);
                    peso.push(1000.0);
                    continue;
                }
                let mut suma = 0.0;
                let mut n = 0.0;
                for w in &vecinos[v] {
                    let Some(&(_, yo)) = xy.get(&w.otro) else {
                        continue;
                    };
                    // El puerto propio, a la altura del otro (más lo que se aleja si alguno
                    // de los dos es vertical).
                    // Un puerto que mira hacia abajo sale por debajo del rótulo del equipo.
                    let salida =
                        |d: Dir, rotulo: f64| d.1 * SALIDA + if d.1 > 0.0 { rotulo } else { 0.0 };
                    let puerto_otro = yo
                        + w.off_otro.1
                        + w.dir_otro
                            .map(|d| salida(d, nodos[w.otro].rotulo))
                            .unwrap_or(0.0);
                    let y = puerto_otro
                        - w.dir_propio
                            .map(|d| salida(d, nodos[v].rotulo))
                            .unwrap_or(0.0)
                        - w.off_propio.1;
                    // Un vecino fijo tira más: no se va a mover hacia este.
                    let w_vecino = if pos[w.otro].is_some() { 10.0 } else { 1.0 };
                    suma += y * w_vecino;
                    n += w_vecino;
                }
                if n > 0.0 {
                    deseado.push(suma / n);
                    peso.push(n);
                } else {
                    deseado.push(xy[&v].1);
                    peso.push(0.1);
                }
            }
            let seps: Vec<f64> = c
                .windows(2)
                .map(|p| (nodos[p[0]].tam.1 + nodos[p[1]].tam.1) / 2.0 + nodos[p[0]].rotulo + SEP_Y)
                .collect();
            let ys = con_separacion(&deseado, &peso, &seps);
            for (k, &v) in c.iter().enumerate() {
                if let Some(p) = xy.get_mut(&v) {
                    p.1 = if let Some(f) = pos[v] { f.1 } else { ys[k] };
                }
            }
        }
    }
    enderezar(nodos, &por_capa, &capa, vecinos, pos, &mut xy);
    xy.into_iter().collect()
}

/// Escalón que se endereza: una cañería que queda torcida por menos que esto entre dos
/// equipos de capas vecinas se vuelve recta.
const ESCALON: f64 = 0.35;

/// Endereza los escalones chicos que deja el promedio de las alturas (por ejemplo, entre dos
/// anclas a distinta altura): de izquierda a derecha, un equipo automático se alinea con su
/// vecino de la capa anterior si le falta poco y no se pisa con los de su capa. Así el
/// desnivel se junta en un solo escalón, contra lo fijo.
fn enderezar(
    nodos: &[Nodo],
    por_capa: &[Vec<usize>],
    capa: &BTreeMap<usize, usize>,
    vecinos: &[Vec<Vecino>],
    pos: &[Option<Punto>],
    xy: &mut BTreeMap<usize, Punto>,
) {
    let salida = |d: Dir, rotulo: f64| d.1 * SALIDA + if d.1 > 0.0 { rotulo } else { 0.0 };
    for (l, c) in por_capa.iter().enumerate().skip(1) {
        for (k, &v) in c.iter().enumerate() {
            if pos[v].is_some() {
                continue;
            }
            // Un solo vecino en la capa anterior: con varios, el promedio es lo esperable.
            let previos: Vec<&Vecino> = vecinos[v]
                .iter()
                .filter(|w| capa.get(&w.otro) == Some(&(l - 1)))
                .collect();
            let [w] = previos.as_slice() else { continue };
            let yo = xy[&w.otro].1;
            let puerto_otro = yo
                + w.off_otro.1
                + w.dir_otro
                    .map(|d| salida(d, nodos[w.otro].rotulo))
                    .unwrap_or(0.0);
            let deseado = puerto_otro
                - w.dir_propio
                    .map(|d| salida(d, nodos[v].rotulo))
                    .unwrap_or(0.0)
                - w.off_propio.1;
            let actual = xy[&v].1;
            let dy = deseado - actual;
            if dy.abs() < 1e-6 || dy.abs() >= ESCALON {
                continue;
            }
            // Sin pisarse con los de al lado en la capa.
            let cabe = |j: usize| {
                let u = c[j];
                let sep = (nodos[u].tam.1 + nodos[v].tam.1) / 2.0 + SEP_Y;
                let (arriba, abajo) = if j < k { (u, v) } else { (v, u) };
                let y_u = xy[&u].1;
                let (ya, yb) = if arriba == v {
                    (deseado, y_u)
                } else {
                    (y_u, deseado)
                };
                yb - ya >= sep + nodos[arriba].rotulo - 1e-9 || abajo == arriba
            };
            if (k > 0 && !cabe(k - 1)) || (k + 1 < c.len() && !cabe(k + 1)) {
                continue;
            }
            if let Some(p) = xy.get_mut(&v) {
                p.1 = deseado;
            }
        }
    }
}

/// Deja contiguos, en cada capa, a los de una misma área. Las áreas se ordenan igual en todas
/// las capas (por la posición media de sus miembros) y lo que no tiene área queda donde estaba.
fn agrupar(nodos: &[Nodo], por_capa: &mut [Vec<usize>]) {
    let mut suma: BTreeMap<usize, (f64, f64)> = BTreeMap::new();
    for c in por_capa.iter() {
        for (k, &v) in c.iter().enumerate() {
            if let Some(g) = nodos[v].grupo {
                let e = suma.entry(g).or_insert((0.0, 0.0));
                e.0 += (k as f64 + 0.5) / c.len() as f64;
                e.1 += 1.0;
            }
        }
    }
    if suma.is_empty() {
        return;
    }
    let rango: BTreeMap<usize, f64> = suma.into_iter().map(|(g, (s, n))| (g, s / n)).collect();
    for c in por_capa.iter_mut() {
        let n = c.len() as f64;
        let mut claves: Vec<(f64, usize, usize)> = c
            .iter()
            .enumerate()
            .map(|(k, &v)| match nodos[v].grupo {
                Some(g) => (rango[&g], k, v),
                None => ((k as f64 + 0.5) / n, k, v),
            })
            .collect();
        claves.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        *c = claves.into_iter().map(|t| t.2).collect();
    }
}

/// Las alturas más cercanas (cuadrados mínimos con pesos) a las deseadas que respetan el orden
/// y la separación mínima entre vecinos: regresión isotónica (pool adjacent violators) sobre
/// las alturas menos la separación acumulada.
fn con_separacion(deseado: &[f64], peso: &[f64], seps: &[f64]) -> Vec<f64> {
    let n = deseado.len();
    let mut acumulada = vec![0.0; n];
    for k in 1..n {
        acumulada[k] = acumulada[k - 1] + seps[k - 1];
    }
    // Bloques: (valor medio, peso total, cantidad).
    let mut bloques: Vec<(f64, f64, usize)> = Vec::with_capacity(n);
    for k in 0..n {
        let mut b = (deseado[k] - acumulada[k], peso[k].max(1e-6), 1);
        while let Some(&u) = bloques.last() {
            if u.0 <= b.0 {
                break;
            }
            bloques.pop();
            let w = u.1 + b.1;
            b = ((u.0 * u.1 + b.0 * b.1) / w, w, u.2 + b.2);
        }
        bloques.push(b);
    }
    let mut salida = Vec::with_capacity(n);
    for (v, _, c) in bloques {
        for _ in 0..c {
            salida.push(v + acumulada[salida.len()]);
        }
    }
    salida
}

// --------------------------------------------------------------------------- satélites

/// Ubica los satélites o los instrumentos (`pendientes`) junto a lo que ya está ubicado.
fn disponer_satelites(
    nodos: &[Nodo],
    aristas: &[Arista],
    pos: &mut [Option<Punto>],
    mut pendientes: Vec<usize>,
) {
    // Primero los que se conectan con algo ubicado; después, los que se conectan con esos,
    // hasta que no cambie nada.
    loop {
        let mut avance = false;
        let mut quedan = Vec::new();
        for &i in &pendientes {
            match lugar(i, nodos, aristas, pos) {
                Some(p) => {
                    pos[i] = Some(libre(p, i, nodos, pos));
                    avance = true;
                }
                None => quedan.push(i),
            }
        }
        pendientes = quedan;
        if pendientes.is_empty() || !avance {
            break;
        }
    }
    // Sueltos: en una fila encima de todo.
    if !pendientes.is_empty() {
        let mut x0 = f64::INFINITY;
        let mut y0 = f64::INFINITY;
        for (k, p) in pos.iter().enumerate() {
            if let Some(p) = p.filter(|_| nodos[k].clase != Clase::Punto) {
                let (mw, mh) = medio(&nodos[k]);
                x0 = x0.min(p.0 - mw);
                y0 = y0.min(p.1 - mh);
            }
        }
        let (mut x, base) = if x0.is_finite() {
            (x0, y0 - 1.0)
        } else {
            (0.0, 0.0)
        };
        // Los de un área, encima de lo ya ubicado de esa área; los demás, en la fila.
        for i in pendientes {
            let (mw, mh) = medio(&nodos[i]);
            let del_grupo: Vec<usize> = (0..nodos.len())
                .filter(|&k| {
                    k != i
                        && nodos[i].grupo.is_some()
                        && nodos[k].grupo == nodos[i].grupo
                        && nodos[k].clase != Clase::Punto
                        && pos[k].is_some()
                })
                .collect();
            if del_grupo.is_empty() {
                pos[i] = Some(libre((x + mw, base - mh), i, nodos, pos));
                x += 2.0 * mw + 0.5;
            } else {
                let c = caja_de(nodos, &del_grupo, pos);
                pos[i] = Some(libre((c.0 + mw, c.1 - 1.0 - mh), i, nodos, pos));
            }
        }
    }
}

/// Dónde va un satélite o un instrumento según lo que ya está ubicado: al lado de los puertos
/// de los equipos con los que se conecta o, un instrumento que sólo se conecta con otros
/// instrumentos, encima de ellos.
fn lugar(i: usize, nodos: &[Nodo], aristas: &[Arista], pos: &[Option<Punto>]) -> Option<Punto> {
    let (mw, mh) = medio(&nodos[i]);
    let hueco = match nodos[i].clase {
        Clase::Instrumento => HUECO_INSTR,
        _ => HUECO_SATELITE,
    };
    let mut a_equipos: Vec<Punto> = Vec::new();
    let mut a_instr: Vec<Punto> = Vec::new();
    for a in aristas {
        let (otro, off, dir, off_propio, dir_propio) = if a.a == i && a.b != i {
            (a.b, a.off_b, a.dir_b, a.off_a, a.dir_a)
        } else if a.b == i && a.a != i {
            (a.a, a.off_a, a.dir_a, a.off_b, a.dir_b)
        } else {
            continue;
        };
        let Some(p) = pos[otro] else { continue };
        match nodos[otro].clase {
            Clase::Equipo => {
                let puerto = (p.0 + off.0, p.1 + off.1);
                // Si por ese puerto sale otra cañería, al costado (arriba si la cañería es
                // horizontal), para no quedar encima de ella.
                let con_cano = aristas.iter().any(|c| {
                    !std::ptr::eq(c, a)
                        && c.tipo != Tipo::Senial
                        && ((c.a == otro && cerca(c.off_a, off))
                            || (c.b == otro && cerca(c.off_b, off)))
                });
                let lugar = match dir {
                    Some(d) if con_cano && d.1 == 0.0 => {
                        (puerto.0 + d.0 * 0.6, puerto.1 - hueco - mh)
                    }
                    Some(d) if con_cano => (puerto.0 + hueco + mw, puerto.1 + d.1 * 0.6),
                    Some(d) => (puerto.0 + d.0 * (hueco + mw), puerto.1 + d.1 * (hueco + mh)),
                    // Sin puerto: a la izquierda de un equipo grande y alto (arriba suelen
                    // entrar las cañerías y a la derecha sigue el flujo), encima de uno chico.
                    None if off == (0.0, 0.0) => {
                        let (w, h) = nodos[otro].tam;
                        if h >= w && w * h > 1.5 {
                            (p.0 - w / 2.0 - hueco - mw, p.1 - h / 4.0)
                        } else {
                            (p.0, p.1 - h / 2.0 - hueco - mh)
                        }
                    }
                    None => {
                        // Un punto del borde: hacia afuera desde el centro.
                        let n = off.0.hypot(off.1);
                        (
                            puerto.0 + off.0 / n * (hueco + mw),
                            puerto.1 + off.1 / n * (hueco + mh),
                        )
                    }
                };
                a_equipos.push(lugar);
            }
            Clase::Instrumento if nodos[i].clase == Clase::Instrumento => a_instr.push(p),
            Clase::Instrumento => {}
            Clase::Punto => {
                // Con el puerto propio mirando al punto; sin puerto, encima del punto.
                let lugar = match dir_propio {
                    Some(d) => (
                        p.0 - d.0 * (hueco + mw) - off_propio.0 * (1.0 - d.0.abs()),
                        p.1 - d.1 * (hueco + mh) - off_propio.1 * (1.0 - d.1.abs()),
                    ),
                    None => (p.0, p.1 - hueco - mh),
                };
                a_equipos.push(lugar);
            }
        }
    }
    let media = |v: &[Punto]| {
        let n = v.len() as f64;
        (
            v.iter().map(|p| p.0).sum::<f64>() / n,
            v.iter().map(|p| p.1).sum::<f64>() / n,
        )
    };
    if !a_equipos.is_empty() {
        return Some(media(&a_equipos));
    }
    if !a_instr.is_empty() {
        let (x, _) = media(&a_instr);
        let y = a_instr.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
        return Some((x, y - 1.6));
    }
    None
}

fn cerca(a: Punto, b: Punto) -> bool {
    (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01
}

/// El lugar libre más cercano a `p` (sin pisar lo ya ubicado), en una espiral de pasos de
/// media unidad; arriba y a los costados antes que abajo.
fn libre(p: Punto, i: usize, nodos: &[Nodo], pos: &[Option<Punto>]) -> Punto {
    // Las cajas, con el rótulo de abajo.
    let caja = |k: usize, c: Punto| {
        let (w, h) = medio(&nodos[k]);
        (c.0 - w, c.1 - h, c.0 + w, c.1 + h + nodos[k].rotulo)
    };
    let ocupado = |q: Punto| {
        let a = caja(i, q);
        pos.iter().enumerate().any(|(k, o)| {
            let Some(o) = o else { return false };
            if k == i || nodos[k].clase == Clase::Punto {
                return false;
            }
            let b = caja(k, *o);
            a.0 < b.2 + MARGEN && b.0 < a.2 + MARGEN && a.1 < b.3 + MARGEN && b.1 < a.3 + MARGEN
        })
    };
    if !ocupado(p) {
        return p;
    }
    let paso = 0.5;
    for r in 1..=20i32 {
        let mut candidatos: Vec<(i32, i32)> = Vec::new();
        for dx in -r..=r {
            for dy in -r..=r {
                if dx.abs().max(dy.abs()) == r {
                    candidatos.push((dx, dy));
                }
            }
        }
        candidatos.sort_by(|a, b| {
            let d = |c: &(i32, i32)| {
                ((c.0 * c.0 + c.1 * c.1) as f64).sqrt() + if c.1 > 0 { 0.3 } else { 0.0 }
            };
            d(a).total_cmp(&d(b))
        });
        for (dx, dy) in candidatos {
            let q = (p.0 + dx as f64 * paso, p.1 + dy as f64 * paso);
            if !ocupado(q) {
                return q;
            }
        }
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    fn equipo(w: f64, h: f64) -> Nodo {
        Nodo {
            tam: (w, h),
            fijo: None,
            clase: Clase::Equipo,
            rotulo: 0.0,
            grupo: None,
        }
    }

    fn instrumento() -> Nodo {
        Nodo {
            tam: (0.9, 0.9),
            fijo: None,
            clase: Clase::Instrumento,
            rotulo: 0.0,
            grupo: None,
        }
    }

    fn cano(a: usize, b: usize, off_a: Punto, off_b: Punto) -> Arista {
        Arista {
            a,
            b,
            off_a,
            dir_a: Some((1.0, 0.0)),
            off_b,
            dir_b: Some((-1.0, 0.0)),
            tipo: Tipo::Proceso,
        }
    }

    #[test]
    fn una_cadena_va_de_izquierda_a_derecha_con_las_canierias_rectas() {
        let nodos = vec![equipo(2.0, 2.4), equipo(0.9, 0.9), equipo(0.6, 0.36)];
        let aristas = vec![
            cano(0, 1, (1.0, 0.96), (-0.45, 0.0)),
            cano(1, 2, (0.45, 0.0), (-0.3, 0.0)),
        ];
        let p = disponer(&nodos, &aristas);
        assert!(p[0].0 < p[1].0 && p[1].0 < p[2].0, "{p:?}");
        assert!((p[0].1 + 0.96 - p[1].1).abs() < 0.011, "{p:?}");
        assert!((p[1].1 - p[2].1).abs() < 0.011, "{p:?}");
    }

    #[test]
    fn un_reciclo_no_cuelga_y_todos_quedan_ubicados() {
        let nodos = vec![equipo(1.0, 1.0), equipo(1.0, 1.0), equipo(1.0, 1.0)];
        let aristas = vec![
            cano(0, 1, (0.5, 0.0), (-0.5, 0.0)),
            cano(1, 2, (0.5, 0.0), (-0.5, 0.0)),
            cano(2, 0, (0.5, 0.0), (-0.5, 0.0)),
        ];
        let p = disponer(&nodos, &aristas);
        assert!(p[0].0 < p[1].0 && p[1].0 < p[2].0, "{p:?}");
    }

    #[test]
    fn en_una_capa_no_se_superponen() {
        // Un distribuidor que alimenta a tres equipos.
        let nodos = vec![
            equipo(1.0, 1.0),
            equipo(2.0, 2.0),
            equipo(2.0, 2.0),
            equipo(2.0, 2.0),
        ];
        let aristas: Vec<Arista> = (1..4)
            .map(|k| cano(0, k, (0.5, 0.0), (-1.0, 0.0)))
            .collect();
        let p = disponer(&nodos, &aristas);
        let mut ys: Vec<f64> = (1..4).map(|k| p[k].1).collect();
        ys.sort_by(f64::total_cmp);
        assert!(ys[1] - ys[0] >= 2.0 + SEP_Y - 0.02 && ys[2] - ys[1] >= 2.0 + SEP_Y - 0.02);
    }

    #[test]
    fn los_fijos_no_se_mueven() {
        let mut nodos = vec![equipo(2.0, 2.0), equipo(1.0, 1.0), equipo(1.0, 1.0)];
        nodos[0].fijo = Some((10.0, 20.0));
        let aristas = vec![
            cano(0, 1, (1.0, 0.5), (-0.5, 0.0)),
            cano(1, 2, (0.5, 0.0), (-0.5, 0.0)),
        ];
        let p = disponer(&nodos, &aristas);
        assert_eq!(p[0], (10.0, 20.0));
        assert!(p[1].0 > 11.0 && (p[1].1 - 20.5).abs() < 0.011, "{p:?}");
    }

    #[test]
    fn los_instrumentos_van_al_lado_del_puerto_y_los_controladores_encima() {
        let nodos = vec![equipo(2.0, 2.4), instrumento(), instrumento()];
        let aristas = vec![
            Arista {
                a: 0,
                b: 1,
                off_a: (1.0, -0.5),
                dir_a: Some((1.0, 0.0)),
                off_b: (0.0, 0.0),
                dir_b: None,
                tipo: Tipo::Senial,
            },
            Arista {
                a: 1,
                b: 2,
                off_a: (0.0, 0.0),
                dir_a: None,
                off_b: (0.0, 0.0),
                dir_b: None,
                tipo: Tipo::Senial,
            },
        ];
        let p = disponer(&nodos, &aristas);
        assert!(p[1].0 > p[0].0 + 1.0, "{p:?}");
        assert!(p[2].1 < p[1].1 - 1.0, "{p:?}");
    }

    #[test]
    fn un_servicio_no_define_capas_y_su_conector_va_al_lado_del_puerto() {
        // Un intercambiador entre dos equipos, con el vapor que entra por arriba.
        let nodos = vec![
            equipo(1.0, 1.0),
            equipo(2.4, 0.9),
            equipo(1.0, 1.0),
            equipo(1.6, 0.5),
        ];
        let aristas = vec![
            cano(0, 1, (0.5, 0.0), (-1.2, 0.0)),
            cano(1, 2, (1.2, 0.0), (-0.5, 0.0)),
            Arista {
                a: 3,
                b: 1,
                off_a: (0.8, 0.0),
                dir_a: Some((1.0, 0.0)),
                off_b: (0.6, -0.45),
                dir_b: Some((0.0, -1.0)),
                tipo: Tipo::Servicio,
            },
        ];
        let p = disponer(&nodos, &aristas);
        assert!(p[0].0 < p[1].0 && p[1].0 < p[2].0, "{p:?}");
        assert!(
            p[3].1 < p[1].1 - 1.0,
            "el vapor, encima del intercambiador: {p:?}"
        );
        assert!((p[3].0 - p[1].0).abs() < 2.0, "{p:?}");
    }

    #[test]
    fn entre_dos_anclas_a_distinta_altura_queda_un_solo_escalon() {
        let ancla = |x: f64, y: f64| {
            let mut p = equipo(0.0, 0.0);
            p.clase = Clase::Punto;
            p.fijo = Some((x, y));
            p
        };
        let nodos = vec![
            ancla(0.0, 4.0),
            equipo(0.6, 0.4),
            equipo(1.0, 1.2),
            equipo(1.0, 1.0),
            ancla(12.0, 3.8),
        ];
        let este = Some((1.0, 0.0));
        let oeste = Some((-1.0, 0.0));
        let cano = |a: usize, b: usize, oa: Punto, ob: Punto| Arista {
            a,
            b,
            off_a: oa,
            dir_a: if a == 0 { None } else { este },
            off_b: ob,
            dir_b: if b == 4 { None } else { oeste },
            tipo: Tipo::Proceso,
        };
        let aristas = vec![
            cano(0, 1, (0.0, 0.0), (-0.3, 0.0)),
            cano(1, 2, (0.3, 0.0), (-0.5, 0.0)),
            cano(2, 3, (0.5, 0.0), (-0.5, 0.0)),
            cano(3, 4, (0.5, 0.0), (0.0, 0.0)),
        ];
        let p = disponer(&nodos, &aristas);
        // Los tres equipos en fila: el desnivel de 0,2 queda en la última cañería.
        assert!(
            (p[1].1 - p[2].1).abs() < 1e-9 && (p[2].1 - p[3].1).abs() < 1e-9,
            "{p:?}"
        );
    }

    #[test]
    fn lo_que_solo_se_conecta_con_un_punto_fijo_va_a_su_lado() {
        let mut punto = equipo(0.0, 0.0);
        punto.clase = Clase::Punto;
        punto.fijo = Some((20.0, 5.0));
        let nodos = vec![equipo(2.0, 2.0), equipo(1.0, 1.0), punto, instrumento()];
        let aristas = vec![
            cano(0, 1, (1.0, 0.0), (-0.5, 0.0)),
            Arista {
                a: 3,
                b: 2,
                off_a: (0.0, 0.45),
                dir_a: Some((0.0, 1.0)),
                off_b: (0.0, 0.0),
                dir_b: None,
                tipo: Tipo::Senial,
            },
        ];
        let p = disponer(&nodos, &aristas);
        assert_eq!(p[2], (20.0, 5.0));
        // El instrumento sale por abajo hacia el punto: queda encima, alineado.
        assert!((p[3].0 - 20.0).abs() < 0.01 && p[3].1 < 5.0 - 0.9, "{p:?}");
        // Los equipos no se corren por el punto.
        assert!(p[0].0 < 5.0, "{p:?}");
    }

    #[test]
    fn los_de_una_misma_area_quedan_juntos() {
        // Dos trenes que salen del mismo distribuidor, intercalados en el archivo.
        let mut nodos = vec![equipo(1.0, 1.0)];
        for k in 0..4 {
            let mut n = equipo(1.0, 1.0);
            n.grupo = Some(k % 2);
            nodos.push(n);
        }
        let aristas: Vec<Arista> = (1..5)
            .map(|k| cano(0, k, (0.5, 0.0), (-0.5, 0.0)))
            .collect();
        let p = disponer(&nodos, &aristas);
        let (a, b): (Vec<f64>, Vec<f64>) = (vec![p[1].1, p[3].1], vec![p[2].1, p[4].1]);
        let (a_max, a_min) = (a[0].max(a[1]), a[0].min(a[1]));
        let (b_max, b_min) = (b[0].max(b[1]), b[0].min(b[1]));
        assert!(a_max < b_min || b_max < a_min, "{p:?}");
    }

    #[test]
    fn cada_area_ocupa_su_propio_bloque() {
        // Dos áreas en serie (A → B), con los equipos intercalados en el archivo, y un
        // equipo sin área al final.
        let mut nodos = Vec::new();
        for k in 0..6 {
            let mut n = equipo(1.0, 1.0);
            n.grupo = Some(k % 2);
            nodos.push(n);
        }
        nodos.push(equipo(1.0, 1.0));
        let aristas = vec![
            cano(0, 2, (0.5, 0.0), (-0.5, 0.0)),
            cano(2, 4, (0.5, 0.0), (-0.5, 0.0)),
            cano(4, 1, (0.5, 0.0), (-0.5, 0.0)),
            cano(1, 3, (0.5, 0.0), (-0.5, 0.0)),
            cano(3, 5, (0.5, 0.0), (-0.5, 0.0)),
            cano(5, 6, (0.5, 0.0), (-0.5, 0.0)),
        ];
        let p = disponer(&nodos, &aristas);
        let max_a = [0, 2, 4].iter().map(|&i| p[i].0).fold(f64::MIN, f64::max);
        let min_b = [1, 3, 5].iter().map(|&i| p[i].0).fold(f64::MAX, f64::min);
        assert!(max_a + 1.0 + SEP_BLOQUES - 0.01 <= min_b, "{p:?}");
        assert!(
            p[6].0 > [1, 3, 5].iter().map(|&i| p[i].0).fold(f64::MIN, f64::max),
            "{p:?}"
        );
    }

    #[test]
    fn la_separacion_minima_se_respeta() {
        let y = con_separacion(&[0.0, 0.0, 0.0], &[1.0, 1.0, 1.0], &[2.0, 2.0]);
        assert!((y[1] - y[0] - 2.0).abs() < 1e-9 && (y[2] - y[1] - 2.0).abs() < 1e-9);
        assert!(
            (y[1]).abs() < 1e-9,
            "centrado alrededor de lo deseado: {y:?}"
        );
        let y = con_separacion(&[0.0, 10.0], &[1.0, 1.0], &[2.0]);
        assert_eq!(y, vec![0.0, 10.0]);
    }
}
