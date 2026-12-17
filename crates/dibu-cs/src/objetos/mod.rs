//! Modelo de memoria de un lenguaje con referencias (`object_heap`): los marcos activos en el
//! stack, los objetos en el heap y las referencias entre ellos, como se enseña en Java.
//!
//! Cada objeto tiene un ID; las variables, los campos y las celdas guardan un valor (`value`) o
//! una referencia (`ref`, que puede ser `null`). dibu calcula qué objetos son alcanzables desde el
//! stack y marca los demás. Con `snapshots`, varios instantes apilados (o lado a lado).
//!
//! La variante `c` agrega lo propio de C: punteros a variables (con `id`), a campos (`B.sig`) y a
//! celdas (`A[2]`, y `A[n]`, el límite excluido); objetos automáticos dentro de su marco, estáticos
//! y del heap; bloques con la vida terminada (`ended`), punteros colgantes, valores
//! indeterminados, fugas y direcciones simbólicas.

use crate::common::{
    agregar_sub_lienzo, encabezado, es_truthy, nombres_de_zonas, sub_lienzo, texto, zona, Bloque,
    ErrorDiagrama, Lienzo, Punto, ALTO_ZONA, MONO, SANS,
};
use dibu_core::Registro;
use serde_json::Value;
use std::collections::{HashMap, HashSet, VecDeque};

const TIPO: &str = "object_heap";
const MAX_VISTAS: usize = 6;
const MAX_MARCOS: usize = 8;
const MAX_OBJETOS: usize = 16;
const MAX_RANURAS: usize = 12;

const ALTO_CABECERA: f64 = 22.0;
const ALTO_FILA: f64 = 32.0;
const ALTO_CAJA: f64 = 24.0;
const ANCHO_CELDA: f64 = 46.0;
const ALTO_CELDA: f64 = 30.0;
const SEP_MARCOS: f64 = 10.0;
const SEP_OBJETOS: f64 = 22.0;
const PASO_CANAL: f64 = 9.0;
/// Lugar debajo de un objeto automático, dentro de su marco, para los carriles de las flechas.
const BAJO_AUTOMATICO: f64 = 16.0;

const VIDA_TERMINADA: &str = "vida terminada";
const FUGA: &str = "fuga";
const COLGANTE: &str = "colgante";
const INDETERMINADO: &str = "indeterminado";
const ESTATICO: &str = "estático";

pub fn registrar(reg: &mut Registro) {
    reg.registrar("object_heap", render_object_heap);
}

// ---------------------------------------------------------------------------
// Modelo
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
enum Lenguaje {
    Java,
    Python,
    C,
}

#[derive(Clone, Debug, PartialEq)]
enum Valor {
    Dato(String),
    /// `None` es una referencia nula.
    Ref(Option<String>),
}

#[derive(Clone, Debug)]
struct Ranura {
    nombre: String,
    tipo: Option<String>,
    valor: Valor,
    en_blanco: bool,
    /// En C, una variable con `id` es un objeto al que puede apuntar un puntero.
    id: Option<String>,
    /// En C, una variable sin inicializar.
    indeterminado: bool,
    /// En C, la dirección de una variable de un marco (`0x7ffc`), al lado de su nombre.
    direccion: Option<String>,
    /// En C, puntero constante (`int * const p`) o destino constante (`const int *p`).
    const_puntero: bool,
    const_destino: bool,
}

impl Ranura {
    fn rotulo(&self, lang: Lenguaje) -> String {
        match &self.tipo {
            Some(t) if !t.is_empty() => declaracion(t, &self.nombre, lang),
            _ => self.nombre.clone(),
        }
    }
}

/// `int` y `x` dan `int x`; `char *` y `p`, `char *p`; `int[3]` y `a`, `int a[3]`.
fn declaracion(tipo: &str, nombre: &str, lang: Lenguaje) -> String {
    if lang == Lenguaje::C {
        if let Some(i) = tipo.find('[') {
            return format!("{} {nombre}{}", tipo[..i].trim_end(), &tipo[i..]);
        }
        if tipo.ends_with('*') {
            return format!("{tipo}{nombre}");
        }
    }
    format!("{tipo} {nombre}")
}

#[derive(Debug)]
struct Marco {
    funcion: String,
    ranuras: Vec<Ranura>,
}

#[derive(Debug)]
enum Contenido {
    Campos(Vec<Ranura>),
    Elementos(Vec<Ranura>),
    Texto(String),
}

/// Dónde vive un objeto de C: en el heap, en almacenamiento estático o en un marco.
#[derive(Clone, Debug, PartialEq)]
enum Almacen {
    Heap,
    Estatico,
    /// El índice del marco (0 es `main`); `None` si el marco ya terminó.
    Automatico(Option<usize>, String),
}

#[derive(Debug)]
struct Objeto {
    id: String,
    tipo: String,
    contenido: Contenido,
    grupo: Option<String>,
    almacen: Almacen,
    terminado: bool,
    direccion: Option<String>,
    inmutable: bool,
    es_codigo_fn: bool,
}

impl Objeto {
    fn ranuras(&self) -> &[Ranura] {
        match &self.contenido {
            Contenido::Campos(r) | Contenido::Elementos(r) => r,
            Contenido::Texto(_) => &[],
        }
    }

    fn rotulo(&self, lang: Lenguaje) -> String {
        if self.tipo.is_empty() {
            self.id.clone()
        } else if self.almacen != Almacen::Heap {
            // Un objeto automático o estático de C es una variable: se rotula con su declaración.
            declaracion(&self.tipo, &self.id, lang)
        } else {
            format!("{} : {}", self.id, self.tipo)
        }
    }

    fn en_stack(&self) -> bool {
        matches!(self.almacen, Almacen::Automatico(..))
    }
}

#[derive(Debug)]
struct Vista {
    rotulo: Option<String>,
    sentencia: Option<String>,
    marcos: Vec<Marco>,
    objetos: Vec<Objeto>,
    /// Los marcos que ya terminaron y conservan objetos con la vida terminada.
    terminados: Vec<String>,
}

mod lectura;
mod render;

use lectura::*;
use render::*;

#[cfg(test)]
mod tests;
