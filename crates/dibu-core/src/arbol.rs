//! Motor compartido de layout de árboles jerárquicos (n-arios y binarios in-order).
//!
//! Consumido por `dibu-cs` (`call_tree`), `dibu-comp` (`avl`, `heap`) y `dibu-control`
//! (`fault_tree`, `attack_tree`).

/// Modo de centrado horizontal del nodo padre respecto de sus hijos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CentradoPadre {
    /// Centro geométrico del subárbol (`x_izq + sub_w / 2.0`).
    Subarbol,
    /// Punto medio entre el primer y último hijo (`(prim.x + ult.x) / 2.0`).
    ExtremosHijos,
}

/// Contrato mínimo para medir y ubicar un árbol n-ario jerárquico top-down.
pub trait NodoJerarquico: Sized {
    /// Ancho propio del nodo (sin contar sus hijos).
    fn ancho_propio(&self) -> f64;
    /// Referencia inmutable a los hijos directos.
    fn hijos(&self) -> &[Self];
    /// Referencia mutable a los hijos directos.
    fn hijos_mut(&mut self) -> &mut [Self];
    /// Guarda el ancho total del subárbol calculado por [`medir_jerarquico`].
    fn set_sub_w(&mut self, w: f64);
    /// Devuelve el ancho total del subárbol previamente medido.
    fn sub_w(&self) -> f64;
    /// Guarda la posición `(x, y)` calculada por [`ubicar_jerarquico`].
    fn set_pos(&mut self, x: f64, y: f64);
    /// Devuelve la coordenada `x` ya ubicada.
    fn pos_x(&self) -> f64;
}

/// Mide recursivamente el ancho total de cada subárbol usando un cálculo explícito de ancho propio.
pub fn medir_jerarquico_con<N, F>(n: &mut N, sep_x: f64, ancho_propio: &F) -> f64
where
    N: NodoJerarquico,
    F: Fn(&N) -> f64,
{
    let propio = ancho_propio(n);
    let hijos = n.hijos_mut();
    if hijos.is_empty() {
        n.set_sub_w(propio);
        return propio;
    }
    let mut suma = 0.0;
    for h in hijos.iter_mut() {
        suma += medir_jerarquico_con(h, sep_x, ancho_propio);
    }
    let sep_total = sep_x * hijos.len().saturating_sub(1) as f64;
    let total = propio.max(suma + sep_total);
    n.set_sub_w(total);
    total
}

/// Mide recursivamente el ancho total de cada subárbol y lo almacena mediante `set_sub_w`.
pub fn medir_jerarquico<N: NodoJerarquico>(n: &mut N, sep_x: f64) -> f64 {
    medir_jerarquico_con(n, sep_x, &N::ancho_propio)
}

/// Ubica recursivamente `(x, y)` de cada nodo del árbol a partir de `(x_izq, y)`.
pub fn ubicar_jerarquico<N: NodoJerarquico>(
    n: &mut N,
    x_izq: f64,
    y: f64,
    sep_x: f64,
    level_h: f64,
    centrado: CentradoPadre,
) {
    let sub_w = n.sub_w();
    let x_centro = x_izq + sub_w / 2.0;
    let total_hijos: f64 = n.hijos().iter().map(NodoJerarquico::sub_w).sum::<f64>()
        + sep_x * n.hijos().len().saturating_sub(1) as f64;
    let mut cursor = match centrado {
        CentradoPadre::Subarbol => x_centro - total_hijos / 2.0,
        CentradoPadre::ExtremosHijos => x_izq + (sub_w - total_hijos) / 2.0,
    };
    for h in n.hijos_mut().iter_mut() {
        let hw = h.sub_w();
        ubicar_jerarquico(h, cursor, y + level_h, sep_x, level_h, centrado);
        cursor += hw + sep_x;
    }
    let x_final = match centrado {
        CentradoPadre::Subarbol => x_centro,
        CentradoPadre::ExtremosHijos => match (n.hijos().first(), n.hijos().last()) {
            (Some(prim), Some(ult)) => (prim.pos_x() + ult.pos_x()) / 2.0,
            _ => x_centro,
        },
    };
    n.set_pos(x_final, y);
}

/// Calcula posiciones `(orden_inorden, profundidad)`, cantidad de nodos visitados y
/// profundidad máxima de un árbol binario indexado en un arreglo de tamaño `n` a partir de `raiz`.
pub fn ubicar_binario_inorden<F>(n: usize, raiz: usize, hijos: F) -> (Vec<(f64, f64)>, usize, usize)
where
    F: Fn(usize) -> (Option<usize>, Option<usize>),
{
    fn recorrer<F>(
        i: usize,
        prof: usize,
        orden: &mut usize,
        pos: &mut [(f64, f64)],
        prof_max: &mut usize,
        hijos: &F,
    ) where
        F: Fn(usize) -> (Option<usize>, Option<usize>),
    {
        let (izq, der) = hijos(i);
        if let Some(l) = izq {
            recorrer(l, prof + 1, orden, pos, prof_max, hijos);
        }
        pos[i] = (*orden as f64, prof as f64);
        *orden += 1;
        *prof_max = (*prof_max).max(prof);
        if let Some(r) = der {
            recorrer(r, prof + 1, orden, pos, prof_max, hijos);
        }
    }

    let mut pos = vec![(0.0, 0.0); n];
    let mut orden = 0usize;
    let mut prof_max = 0usize;
    if raiz < n {
        recorrer(raiz, 0, &mut orden, &mut pos, &mut prof_max, &hijos);
    }
    (pos, orden, prof_max)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct NodoTest {
        w: f64,
        sub_w: f64,
        x: f64,
        y: f64,
        hijos: Vec<NodoTest>,
    }

    impl NodoTest {
        fn hoja(w: f64) -> Self {
            Self {
                w,
                sub_w: 0.0,
                x: 0.0,
                y: 0.0,
                hijos: Vec::new(),
            }
        }
    }

    impl NodoJerarquico for NodoTest {
        fn ancho_propio(&self) -> f64 {
            self.w
        }
        fn hijos(&self) -> &[Self] {
            &self.hijos
        }
        fn hijos_mut(&mut self) -> &mut [Self] {
            &mut self.hijos
        }
        fn set_sub_w(&mut self, w: f64) {
            self.sub_w = w;
        }
        fn sub_w(&self) -> f64 {
            self.sub_w
        }
        fn set_pos(&mut self, x: f64, y: f64) {
            self.x = x;
            self.y = y;
        }
        fn pos_x(&self) -> f64 {
            self.x
        }
    }

    #[test]
    fn mide_y_ubica_arbol_nario() {
        let mut raiz = NodoTest {
            w: 40.0,
            sub_w: 0.0,
            x: 0.0,
            y: 0.0,
            hijos: vec![NodoTest::hoja(30.0), NodoTest::hoja(50.0)],
        };
        let total = medir_jerarquico(&mut raiz, 20.0);
        assert_eq!(total, 100.0);
        ubicar_jerarquico(&mut raiz, 0.0, 10.0, 20.0, 50.0, CentradoPadre::Subarbol);
        assert_eq!((raiz.x, raiz.y), (50.0, 10.0));
        assert_eq!((raiz.hijos[0].x, raiz.hijos[0].y), (15.0, 60.0));
        assert_eq!((raiz.hijos[1].x, raiz.hijos[1].y), (75.0, 60.0));
    }

    #[test]
    fn ubica_binario_inorden_equilibrado() {
        //     0
        //    / \
        //   1   2
        let (pos, orden, prof_max) = ubicar_binario_inorden(3, 0, |i| match i {
            0 => (Some(1), Some(2)),
            _ => (None, None),
        });
        assert_eq!(orden, 3);
        assert_eq!(prof_max, 1);
        assert_eq!(pos[1], (0.0, 1.0));
        assert_eq!(pos[0], (1.0, 0.0));
        assert_eq!(pos[2], (2.0, 1.0));
    }
}
