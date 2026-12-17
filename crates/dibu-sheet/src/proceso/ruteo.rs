//! Ruteo ortogonal, detección de cruces, saltos y señales.

use super::*;
use std::fmt::Write as _;

// --------------------------------------------------------------------------- líneas

/// Un extremo de una línea: el punto, la dirección del puerto (si tiene) y la pieza (si no tiene
/// puerto, el punto se ajusta al borde al final).
#[derive(Clone, Copy)]
pub(super) enum Pieza<'a> {
    Equipo(&'a Equipo),
    Instrumento(&'a Instrumento),
}

impl Pieza<'_> {
    /// La caja (x0, y0, x1, y1) en px.
    pub(super) fn id(&self) -> &str {
        match self {
            Pieza::Equipo(e) => &e.id,
            Pieza::Instrumento(i) => &i.id,
        }
    }

    pub(super) fn caja(&self) -> (f64, f64, f64, f64) {
        match self {
            Pieza::Equipo(e) => (
                e.x - e.w / 2.0,
                e.y - e.h / 2.0,
                e.x + e.w / 2.0,
                e.y + e.h / 2.0,
            ),
            Pieza::Instrumento(i) => (i.x - i.r, i.y - i.r, i.x + i.r, i.y + i.r),
        }
    }

    /// Si la ubicó la disposición automática.
    pub(super) fn automatica(&self) -> bool {
        match self {
            Pieza::Equipo(e) => !e.fijo,
            Pieza::Instrumento(i) => !i.fijo,
        }
    }

    pub(super) fn borde(&self, hacia: Punto) -> Punto {
        match self {
            Pieza::Equipo(e) => e.borde(hacia),
            Pieza::Instrumento(i) => i.borde(hacia),
        }
    }
}

pub(super) struct Extremo<'a> {
    pub(super) punto: Punto,
    pub(super) dir: Option<Dir>,
    pub(super) pieza: Option<Pieza<'a>>,
}

/// `"P-101.discharge"` en id y puerto. El id termina en el primer punto que deja un id
/// conocido (un puerto puede llevar decimales, como `n@0.25`, y un id puede tener puntos).
pub(super) fn partir_ref(ref_txt: &str, conocido: impl Fn(&str) -> bool) -> (&str, Option<&str>) {
    if conocido(ref_txt) {
        return (ref_txt, None);
    }
    let corte = ref_txt
        .match_indices('.')
        .map(|(k, _)| k)
        .find(|k| conocido(&ref_txt[..*k]))
        .or_else(|| ref_txt.find('.'));
    match corte {
        Some(k) => (&ref_txt[..k], Some(&ref_txt[k + 1..])),
        None => (ref_txt, None),
    }
}

pub(super) fn quitar_colineales(puntos: Vec<Punto>) -> Vec<Punto> {
    let mut v: Vec<Punto> = Vec::with_capacity(puntos.len());
    for p in puntos {
        if let Some(u) = v.last() {
            if (u.0 - p.0).abs() < 0.05 && (u.1 - p.1).abs() < 0.05 {
                continue;
            }
        }
        if v.len() >= 2 {
            let a = v[v.len() - 2];
            let b = v[v.len() - 1];
            let cruz = (b.0 - a.0) * (p.1 - b.1) - (b.1 - a.1) * (p.0 - b.0);
            // Alineados: si sigue en el mismo sentido, el punto del medio sobra; si vuelve sobre
            // sus pasos (una espiga, por el tramo de un puerto que mira al otro lado), también.
            if cruz.abs() < 0.01 {
                v.pop();
            }
        }
        v.push(p);
    }
    v
}

/// Si el puerto de `e` (que sale a `s`) mira para el lado contrario a `hacia`, el punto donde
/// la línea termina de rodear la pieza: al costado de la caja, del lado de `hacia` (o del lado
/// del puerto respecto del centro). Sin esto, la línea volvería atravesando el equipo, como en
/// la salida de tubos de un intercambiador, que está del mismo lado que la entrada.
pub(super) fn rodeo(e: &Extremo, s: Punto, hacia: Punto, tramo: f64, auto: Auto) -> Option<Punto> {
    let (d, pieza) = (e.dir?, e.pieza.as_ref()?);
    // Sólo en piezas ubicadas solas (o con `route: auto`): en un dibujo con `at` el autor ya
    // resolvió el recorrido (y una pieza con relleno tapa el tramo que la cruza). Un equipo de
    // línea (válvula, placa orificio) está sobre la cañería: atravesarlo es lo esperable.
    match pieza {
        Pieza::Equipo(eq) if !es_de_linea(eq.kind) && auto.de(!eq.fijo) => {}
        _ => return None,
    }
    // Sólo si el destino queda detrás del puerto y volver cruzaría la caja: el puerto está
    // dentro de ella en el eje perpendicular (no en una esquina ni en el borde).
    let avance = (hacia.0 - e.punto.0) * d.0 + (hacia.1 - e.punto.1) * d.1;
    if avance >= -1.0 {
        return None;
    }
    let (x0, y0, x1, y1) = pieza.caja();
    let adentro = if d.0 != 0.0 {
        e.punto.1 > y0 + 2.0 && e.punto.1 < y1 - 2.0
    } else {
        e.punto.0 > x0 + 2.0 && e.punto.0 < x1 - 2.0
    };
    if !adentro {
        return None;
    }
    if d.0 != 0.0 {
        let centro = (y0 + y1) / 2.0;
        let abajo = if (hacia.1 - e.punto.1).abs() > 1.0 {
            hacia.1 > e.punto.1
        } else {
            e.punto.1 >= centro
        };
        // Por abajo, también por debajo del rótulo.
        let rotulo = match pieza {
            Pieza::Equipo(eq) => eq.alto_rotulo_abajo(),
            Pieza::Instrumento(_) => 0.0,
        };
        Some((
            s.0,
            if abajo {
                y1 + rotulo + tramo
            } else {
                y0 - tramo
            },
        ))
    } else {
        let centro = (x0 + x1) / 2.0;
        let derecha = if (hacia.0 - e.punto.0).abs() > 1.0 {
            hacia.0 > e.punto.0
        } else {
            e.punto.0 >= centro
        };
        Some((if derecha { x1 + tramo } else { x0 - tramo }, s.1))
    }
}

/// Qué piezas se rutean como ubicadas solas (con rodeo y Z).
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Auto {
    /// Las que no tienen `at`.
    Normal,
    /// Todas: `route: auto`, que escribe `dibu layout` para que el dibujo no cambie.
    Todas,
    /// Ninguna: como quedaría con los `at` escritos y sin `route`.
    Ninguna,
}

impl Auto {
    pub(super) fn de(self, automatica: bool) -> bool {
        match self {
            Auto::Normal => automatica,
            Auto::Todas => true,
            Auto::Ninguna => false,
        }
    }
}

/// Una caja en px: x0, y0, x1, y1.
pub(super) type Caja = (f64, f64, f64, f64);

/// Margen alrededor de una pieza que una línea automática no toca.
pub(super) const HOLGURA_LINEA: f64 = 2.0;

/// Índice espacial de tramos ortogonales ordenados por coordenada constante:
/// `horizontales` ordenado por `y`, `verticales` ordenado por `x`.
/// Permite consultar cruces ortogonales y solapes paralelos en O(log S + k).
#[derive(Default)]
pub(super) struct IndiceTramos {
    pub(super) horizontales: Vec<(f64, f64, f64)>,
    pub(super) verticales: Vec<(f64, f64, f64)>,
}

impl IndiceTramos {
    pub(super) fn insertar(&mut self, a: Punto, b: Punto, tol: f64) {
        if (a.1 - b.1).abs() < tol {
            let y = a.1;
            let seg = (y, a.0.min(b.0), a.0.max(b.0));
            let pos = self.horizontales.partition_point(|h| h.0 < y);
            self.horizontales.insert(pos, seg);
        }
        if (a.0 - b.0).abs() < tol {
            let x = a.0;
            let seg = (x, a.1.min(b.1), a.1.max(b.1));
            let pos = self.verticales.partition_point(|v| v.0 < x);
            self.verticales.insert(pos, seg);
        }
    }

    pub(super) fn tiene_encimado_horizontal(&self, y: f64, x0: f64, x1: f64) -> bool {
        let mut idx = self.horizontales.partition_point(|h| h.0 <= y - 2.0);
        while idx < self.horizontales.len() {
            let (hy, hx0, hx1) = self.horizontales[idx];
            if hy >= y + 2.0 {
                break;
            }
            if x1.min(hx1) - x0.max(hx0) > 4.0 {
                return true;
            }
            idx += 1;
        }
        false
    }

    pub(super) fn tiene_encimado_vertical(&self, x: f64, y0: f64, y1: f64) -> bool {
        let mut idx = self.verticales.partition_point(|v| v.0 <= x - 2.0);
        while idx < self.verticales.len() {
            let (vx, vy0, vy1) = self.verticales[idx];
            if vx >= x + 2.0 {
                break;
            }
            if y1.min(vy1) - y0.max(vy0) > 4.0 {
                return true;
            }
            idx += 1;
        }
        false
    }

    pub(super) fn cruces_con_horizontal(&self, a: Punto, b: Punto, r: f64, cortes: &mut Vec<f64>) {
        let (x0, x1) = (a.0.min(b.0), a.0.max(b.0));
        let lo = x0 + 2.0 * r;
        let hi = x1 - 2.0 * r;
        if lo >= hi {
            return;
        }
        let mut idx = self.verticales.partition_point(|v| v.0 <= lo);
        while idx < self.verticales.len() {
            let (xc, y0, y1) = self.verticales[idx];
            if xc >= hi {
                break;
            }
            if a.1 > y0 + r && a.1 < y1 - r {
                cortes.push((xc - a.0).abs());
            }
            idx += 1;
        }
    }

    pub(super) fn cruces_con_vertical(&self, a: Punto, b: Punto, r: f64, cortes: &mut Vec<f64>) {
        let (y0, y1) = (a.1.min(b.1), a.1.max(b.1));
        let lo = y0 + 2.0 * r;
        let hi = y1 - 2.0 * r;
        if lo >= hi {
            return;
        }
        let mut idx = self.horizontales.partition_point(|h| h.0 <= lo);
        while idx < self.horizontales.len() {
            let (yc, x0, x1) = self.horizontales[idx];
            if yc >= hi {
                break;
            }
            if a.0 > x0 + r && a.0 < x1 - r {
                cortes.push((yc - a.1).abs());
            }
            idx += 1;
        }
    }
}

/// Lo que una línea automática evita: las otras piezas (con su rótulo) y las líneas ya
/// dibujadas.
#[derive(Clone, Copy, Default)]
pub(super) struct Entorno<'a> {
    pub(super) piezas: &'a [(&'a str, Caja)],
    pub(super) ignorar: [Option<&'a str>; 2],
    pub(super) lineas: Option<&'a IndiceTramos>,
}

impl Entorno<'_> {
    /// Lo malo de un recorrido: cada pieza atravesada pesa más que cada tramo encimado sobre
    /// otra línea.
    pub(super) fn costo(&self, puntos: &[Punto]) -> usize {
        10 * cruces(puntos, self.piezas, self.ignorar) + encimados(puntos, self.lineas)
    }
}

/// Cuántos tramos del recorrido van encima de una línea ya dibujada (paralelos, a menos de
/// 2 px, compartiendo más de 4 px).
pub(super) fn encimados(puntos: &[Punto], lineas: Option<&IndiceTramos>) -> usize {
    let Some(idx) = lineas else {
        return 0;
    };
    puntos
        .windows(2)
        .filter(|t| {
            let (a, b) = (t[0], t[1]);
            let horiz = (a.1 - b.1).abs() < 0.5;
            let vert = (a.0 - b.0).abs() < 0.5;
            (horiz && idx.tiene_encimado_horizontal(a.1, a.0.min(b.0), a.0.max(b.0)))
                || (vert && idx.tiene_encimado_vertical(a.0, a.1.min(b.1), a.1.max(b.1)))
        })
        .count()
}

/// Cuántas cajas atraviesa (o roza) el recorrido (tramos ortogonales).
pub(super) fn cruces(
    puntos: &[Punto],
    cajas: &[(&str, Caja)],
    ignorar: [Option<&str>; 2],
) -> usize {
    let m = HOLGURA_LINEA;
    cajas
        .iter()
        .filter(|(id, c)| {
            if ignorar.iter().flatten().any(|ig| ig == id) {
                return false;
            }
            let (x0, y0, x1, y1) = (c.0 - m, c.1 - m, c.2 + m, c.3 + m);
            puntos.windows(2).any(|t| {
                let (a, b) = (t[0], t[1]);
                a.0.min(b.0) < x1 && a.0.max(b.0) > x0 && a.1.min(b.1) < y1 && a.1.max(b.1) > y0
            })
        })
        .count()
}

/// El recorrido ortogonal entre dos extremos. Entre piezas ubicadas solas, si el recorrido de
/// siempre atraviesa otra pieza (`otras`), prueba la otra L y una U por debajo o por encima.
pub(super) fn rutear(
    a: &Extremo,
    z: &Extremo,
    via: &[Punto],
    ruta: Option<&str>,
    tramo: f64,
    auto: Auto,
    entorno: Entorno,
) -> Vec<Punto> {
    let otras = entorno.piezas;
    let auto = if ruta == Some("auto") {
        Auto::Todas
    } else {
        auto
    };
    let ruta = ruta.filter(|r| *r != "auto");
    let sa = a
        .dir
        .map(|d| (a.punto.0 + d.0 * tramo, a.punto.1 + d.1 * tramo));
    let sz = z
        .dir
        .map(|d| (z.punto.0 + d.0 * tramo, z.punto.1 + d.1 * tramo));
    let mut puntos = vec![a.punto];
    if let Some(s) = sa {
        puntos.push(s);
    }
    if !via.is_empty() {
        // Con `via`, cada tramo entre puntos es ortogonal: si dos puntos no están alineados, se
        // dobla primero en la dirección de `route`.
        let mut objetivo: Vec<Punto> = via.to_vec();
        objetivo.push(sz.unwrap_or(z.punto));
        for q in objetivo {
            let u = puntos.last().copied().unwrap_or(a.punto);
            if (u.0 - q.0).abs() > 0.05 && (u.1 - q.1).abs() > 0.05 {
                if ruta == Some("vh") {
                    puntos.push((u.0, q.1));
                } else {
                    puntos.push((q.0, u.1));
                }
            }
            puntos.push(q);
        }
    } else {
        let q = sz.unwrap_or(z.punto);
        // Un puerto que mira al revés rodea su pieza antes de seguir.
        if ruta.is_none() {
            if let Some(r) = sa.and_then(|s| rodeo(a, s, q, tramo, auto)) {
                puntos.push(r);
            }
        }
        let u = puntos.last().copied().unwrap_or(a.punto);
        let rz = if ruta.is_none() {
            sz.and_then(|s| rodeo(z, s, u, tramo, auto))
        } else {
            None
        };
        let q = rz.unwrap_or(q);
        let ambos_auto = a.pieza.as_ref().is_some_and(|p| auto.de(p.automatica()))
            && z.pieza.as_ref().is_some_and(|p| auto.de(p.automatica()));
        let enfrentados = match (a.dir, z.dir) {
            (Some(da), Some(dz)) => {
                da.0 * dz.0 + da.1 * dz.1 < -0.5 && (q.0 - u.0) * da.0 + (q.1 - u.1) * da.1 > 0.0
            }
            _ => false,
        };
        if ruta.is_none()
            && ambos_auto
            && enfrentados
            && rz.is_none()
            && (u.0 - q.0).abs() > 0.05
            && (u.1 - q.1).abs() > 0.05
        {
            // Dos puertos enfrentados, entre piezas ubicadas solas: una Z con el quiebre a
            // mitad de camino.
            let horizontal = a.dir.is_some_and(|d| d.0 != 0.0);
            if horizontal {
                let mx = (u.0 + q.0) / 2.0;
                puntos.push((mx, u.1));
                puntos.push((mx, q.1));
            } else {
                let my = (u.1 + q.1) / 2.0;
                puntos.push((u.0, my));
                puntos.push((q.0, my));
            }
        } else {
            let alineados = (u.0 - q.0).abs() <= 0.05 || (u.1 - q.1).abs() <= 0.05;
            // Por omisión, se sale en la dirección del puerto de salida.
            let primero_h = match ruta {
                Some("hv") => true,
                Some("vh") => false,
                _ => match a.dir {
                    Some(d) => d.0 != 0.0,
                    None => match z.dir {
                        Some(d) => d.0 == 0.0,
                        None => true,
                    },
                },
            };
            let (hv, vh) = ((q.0, u.1), (u.0, q.1));
            let mut opciones: Vec<Vec<Punto>> = vec![if alineados {
                Vec::new()
            } else if primero_h {
                vec![hv]
            } else {
                vec![vh]
            }];
            let tramo_de = |m: &[Punto]| {
                let mut v = vec![u];
                v.extend_from_slice(m);
                v.push(q);
                v
            };
            let alguna_auto = a.pieza.as_ref().is_some_and(|p| auto.de(p.automatica()))
                || z.pieza.as_ref().is_some_and(|p| auto.de(p.automatica()));
            if ruta.is_none() && alguna_auto && entorno.costo(&tramo_de(&opciones[0])) > 0 {
                if !alineados {
                    opciones.push(vec![if primero_h { vh } else { hv }]);
                }
                // Una U por debajo (o por encima) de lo que queda entre los dos extremos.
                let (xa, xb) = (u.0.min(q.0), u.0.max(q.0));
                // Las puntas no cuentan como cruce, pero la U pasa también fuera de ellas y de
                // sus rótulos.
                let propias: Vec<Caja> = [a.pieza.as_ref(), z.pieza.as_ref()]
                    .into_iter()
                    .flatten()
                    .map(|p| {
                        let c = p.caja();
                        let rotulo = match p {
                            Pieza::Equipo(e) => e.alto_rotulo_abajo(),
                            Pieza::Instrumento(_) => 0.0,
                        };
                        (c.0, c.1, c.2, c.3 + rotulo)
                    })
                    .collect();
                let entre: Vec<&Caja> = otras
                    .iter()
                    .filter(|(id, _)| !entorno.ignorar.iter().flatten().any(|ig| ig == id))
                    .map(|(_, c)| c)
                    .chain(&propias)
                    .filter(|c| c.0 < xb && c.2 > xa)
                    .collect();
                let abajo = entre.iter().map(|c| c.3).fold(u.1.max(q.1), f64::max) + tramo;
                let arriba = entre.iter().map(|c| c.1).fold(u.1.min(q.1), f64::min) - tramo;
                // Cada pata de la U, corrida hacia afuera (en la dirección de su puerto) si
                // choca con algo.
                let pata = |x: f64, y0: f64, y1: f64, dir: Option<Dir>| -> f64 {
                    let Some(d) = dir.filter(|d| d.0 != 0.0) else {
                        return x;
                    };
                    let tocadas: Vec<&Caja> = otras
                        .iter()
                        .filter(|entry| {
                            cruces(
                                &[(x, y0), (x, y1)],
                                std::slice::from_ref(*entry),
                                entorno.ignorar,
                            ) > 0
                        })
                        .map(|(_, c)| c)
                        .collect();
                    if tocadas.is_empty() {
                        return x;
                    }
                    let m = HOLGURA_LINEA + tramo / 2.0;
                    if d.0 > 0.0 {
                        tocadas.iter().map(|c| c.2 + m).fold(x, f64::max)
                    } else {
                        tocadas.iter().map(|c| c.0 - m).fold(x, f64::min)
                    }
                };
                for nivel in [abajo, arriba] {
                    let xa = pata(u.0, u.1, nivel, a.dir);
                    let xz = pata(q.0, nivel, q.1, z.dir);
                    let mut u_ruta = Vec::new();
                    if xa != u.0 {
                        u_ruta.push((xa, u.1));
                    }
                    u_ruta.extend([(xa, nivel), (xz, nivel)]);
                    if xz != q.0 {
                        u_ruta.push((xz, q.1));
                    }
                    opciones.push(u_ruta);
                }
                let mejor = (0..opciones.len())
                    .min_by_key(|&k| (entorno.costo(&tramo_de(&opciones[k])), k))
                    .unwrap_or(0);
                opciones.swap(0, mejor);
            }
            puntos.extend(opciones.swap_remove(0));
        }
        if let Some(r) = rz {
            puntos.push(r);
        }
        if let Some(s) = sz {
            puntos.push(s);
        }
    }
    puntos.push(z.punto);
    // Sin puerto, el extremo va al borde de la pieza, hacia el punto vecino.
    let n = puntos.len();
    if let (Some(pieza), None) = (a.pieza, a.dir) {
        if n >= 2 {
            puntos[0] = pieza.borde(puntos[1]);
        }
    }
    if let (Some(pieza), None) = (z.pieza, z.dir) {
        if n >= 2 {
            puntos[n - 1] = pieza.borde(puntos[n - 2]);
        }
    }
    quitar_colineales(puntos)
}

/// El `d` de la línea, con un salto (medio círculo) donde cruza un tramo de una línea anterior.
pub(super) fn trazado_con_saltos(
    puntos: &[Punto],
    previos: &IndiceTramos,
    saltar: bool,
) -> (String, usize) {
    let r = 4.5;
    let mut d = String::with_capacity(puntos.len() * 24);
    let _ = write!(&mut d, "M {:.1} {:.1}", puntos[0].0, puntos[0].1);
    let mut saltos = 0;
    let mut cortes: Vec<f64> = Vec::new();
    for w in puntos.windows(2) {
        let (a, b) = (w[0], w[1]);
        let largo = (b.0 - a.0).hypot(b.1 - a.1);
        let horizontal = (a.1 - b.1).abs() < 0.05;
        let vertical = (a.0 - b.0).abs() < 0.05;
        cortes.clear();
        if saltar && largo > 0.0 {
            if horizontal {
                previos.cruces_con_horizontal(a, b, r, &mut cortes);
            } else if vertical {
                previos.cruces_con_vertical(a, b, r, &mut cortes);
            }
        }
        cortes.sort_by(f64::total_cmp);
        cortes.dedup_by(|x, y| (*x - *y).abs() < 2.5 * r);
        let (ux, uy) = if largo > 0.0 {
            ((b.0 - a.0) / largo, (b.1 - a.1) / largo)
        } else {
            (0.0, 0.0)
        };
        // El salto se curva hacia arriba (en horizontal) o hacia la derecha (en vertical).
        let barrido = if horizontal {
            u8::from(ux > 0.0)
        } else {
            u8::from(uy > 0.0)
        };
        for &s in &cortes {
            let (p, q) = (
                (a.0 + ux * (s - r), a.1 + uy * (s - r)),
                (a.0 + ux * (s + r), a.1 + uy * (s + r)),
            );
            let _ = write!(
                &mut d,
                " L {:.1} {:.1} A {r} {r} 0 0 {barrido} {:.1} {:.1}",
                p.0, p.1, q.0, q.1
            );
            saltos += 1;
        }
        let _ = write!(&mut d, " L {:.1} {:.1}", b.0, b.1);
    }
    (d, saltos)
}

pub(super) fn marcas_senial(c: &mut Lienzo, puntos: &[Punto], tipo: &str) {
    let mut resto = 14.0;
    for w in puntos.windows(2) {
        let ((x1, y1), (x2, y2)) = (w[0], w[1]);
        let largo = (x2 - x1).hypot(y2 - y1);
        if largo == 0.0 {
            continue;
        }
        let (ux, uy) = ((x2 - x1) / largo, (y2 - y1) / largo);
        let mut s = resto;
        while s < largo - 6.0 {
            let (px, py) = (x1 + ux * s, y1 + uy * s);
            match tipo {
                "pneumatic" => {
                    for corrido in [-2.5, 2.5] {
                        let (qx, qy) = (px + ux * corrido, py + uy * corrido);
                        c.linea(
                            qx - uy * 4.5 + ux * 2.5,
                            qy + ux * 4.5 + uy * 2.5,
                            qx + uy * 4.5 - ux * 2.5,
                            qy - ux * 4.5 - uy * 2.5,
                            "strokeMain",
                            1.0,
                            None,
                            "",
                        );
                    }
                }
                "data" | "software" => {
                    c.add(format!(r#"<circle cx="{px:.1}" cy="{py:.1}" r="2.4" fill="{}" stroke="{}" stroke-width="1"/>"#, c.pal.background, c.pal.stroke_main));
                }
                "capillary" => {
                    c.linea(
                        px - 3.0,
                        py - 3.0,
                        px + 3.0,
                        py + 3.0,
                        "strokeMain",
                        1.0,
                        None,
                        "",
                    );
                    c.linea(
                        px - 3.0,
                        py + 3.0,
                        px + 3.0,
                        py - 3.0,
                        "strokeMain",
                        1.0,
                        None,
                        "",
                    );
                }
                _ => {}
            }
            s += if tipo == "software" { 18.0 } else { 26.0 };
        }
        resto = s - largo;
    }
}

pub(super) fn estilo_linea(tipo: &str) -> (&'static str, &'static str) {
    match tipo {
        "process" => ("2.4", ""),
        "minor" => ("1.4", ""),
        "utility" => ("1.4", "10 4"),
        "electric" => ("1.0", "6 3"),
        "software" => ("1.0", "4 3"),
        _ => ("1.0", ""),
    }
}

pub(super) fn muestra_linea(c: &mut Lienzo, x: f64, y: f64, largo: f64, tipo: &str) {
    let (ancho, guiones) = estilo_linea(tipo);
    let dash = if guiones.is_empty() {
        String::new()
    } else {
        format!(r#" stroke-dasharray="{guiones}""#)
    };
    c.add(format!(r#"<line x1="{x:.1}" y1="{y:.1}" x2="{:.1}" y2="{y:.1}" stroke="{}" stroke-width="{ancho}"{dash}/>"#, x + largo, c.pal.stroke_main));
    marcas_senial(c, &[(x, y), (x + largo, y)], tipo);
}

/// El rombo con el número de corriente.
pub(super) fn rombo(c: &mut Lienzo, x: f64, y: f64, n: &str) {
    let s = (c.ancho_texto(n, 8.5) / 2.0 + 5.0).max(8.5);
    c.add(format!(
        r#"<path d="M {x:.1} {:.1} L {:.1} {y:.1} L {x:.1} {:.1} L {:.1} {y:.1} Z" fill="{}" stroke="{}" stroke-width="1.1"/>"#,
        y - 8.5,
        x + s,
        y + 8.5,
        x - s,
        c.pal.background,
        c.pal.stroke_main
    ));
    c.t(x, y + 3.2, n, 8.5, 700, "textMain", "middle", MONO);
}
