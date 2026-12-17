//! Tabla de métodos virtuales (`vtable`): puntero `klass` desde la instancia en el heap hacia
//! la vtable de su clase dinámica y resolución de despacho dinámico de un método sobrescrito.

use crate::common::{
    encabezado, es_truthy, texto, Bloque, ErrorDiagrama, Lienzo, Punto, MONO, SANS,
};
use serde_json::Value;

struct MetodoVt {
    nombre: String,
    destino: String,
    sobrescrito: bool,
}

struct ClaseVt {
    nombre: String,
    metodos: Vec<MetodoVt>,
}

pub fn render(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama> {
    let instancia = b
        .get("instance")
        .filter(|v| !v.is_null())
        .map(texto)
        .unwrap_or_else(|| "p : Perro".to_string());
    let llamada = b.get("call").filter(|v| !v.is_null()).map(texto);
    let en_blanco = b.get("blank").is_some_and(es_truthy);

    let clases: Vec<ClaseVt> = match b.get("classes").and_then(Value::as_array) {
        Some(arr) if !arr.is_empty() => arr
            .iter()
            .take(4)
            .filter_map(Value::as_object)
            .map(|o| {
                let nombre = o
                    .get("name")
                    .map(texto)
                    .unwrap_or_else(|| "Clase".to_string());
                let metodos = o
                    .get("methods")
                    .and_then(Value::as_array)
                    .map(|ms| {
                        ms.iter()
                            .filter_map(Value::as_object)
                            .map(|m| MetodoVt {
                                nombre: m.get("name").map(texto).unwrap_or_default(),
                                destino: m.get("target").map(texto).unwrap_or_default(),
                                sobrescrito: m.get("overridden").is_some_and(es_truthy),
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                ClaseVt { nombre, metodos }
            })
            .collect(),
        _ => vec![ClaseVt {
            nombre: "Perro".into(),
            metodos: vec![
                MetodoVt {
                    nombre: "hablar()".into(),
                    destino: "Perro::hablar".into(),
                    sobrescrito: true,
                },
                MetodoVt {
                    nombre: "respirar()".into(),
                    destino: "Animal::respirar".into(),
                    sobrescrito: false,
                },
            ],
        }],
    };

    let top = encabezado(
        c,
        b,
        llamada
            .as_deref()
            .map_or("", |l| if l.is_empty() { "" } else { l }),
    );
    let x_inst = 14.0;
    let y0 = top + 16.0;
    let inst_w = (c.ancho_texto(&instancia, 11.0) + 34.0).max(134.0);
    let inst_h = 64.0;

    // Instancia en el Heap con puntero klass
    c.r(x_inst, y0, inst_w, inst_h, "fillCell", 1.6, 5.0);
    c.r(x_inst, y0, inst_w, 22.0, "fillHeader", 1.6, 5.0);
    c.t(
        x_inst + 8.0,
        y0 + 15.0,
        &instancia,
        10.5,
        700,
        "textMain",
        "start",
        MONO,
    );
    c.t(
        x_inst + 8.0,
        y0 + 40.0,
        "klass →",
        10.5,
        700,
        "accentPrimary",
        "start",
        MONO,
    );
    c.t(
        x_inst + 8.0,
        y0 + 56.0,
        "campos...",
        9.5,
        400,
        "textMuted",
        "start",
        SANS,
    );

    let x_vt = x_inst + inst_w + 54.0;
    let vt_w = clases
        .iter()
        .flat_map(|cl| cl.metodos.iter())
        .map(|m| c.ancho_texto(&m.nombre, 10.0) + c.ancho_texto(&m.destino, 10.0) + 46.0)
        .fold(220.0_f64, f64::max);

    // Flecha klass -> primera vtable
    c.linea(
        x_inst + inst_w + 2.0,
        y0 + 36.0,
        x_vt - 3.0,
        y0 + 36.0,
        "accentPrimary",
        1.8,
        Some("main"),
        "",
    );

    let mut y = y0;
    let row_h = 26.0;
    for cl in &clases {
        let h = 24.0 + (cl.metodos.len().max(1) as f64) * row_h + 4.0;
        c.r(x_vt, y, vt_w, h, "fillCell", 1.5, 5.0);
        c.r(x_vt, y, vt_w, 24.0, "fillHeader", 1.5, 5.0);
        c.t(
            x_vt + 10.0,
            y + 16.0,
            &format!("vtable({})", cl.nombre),
            10.5,
            700,
            "textMain",
            "start",
            MONO,
        );
        for (mi, m) in cl.metodos.iter().enumerate() {
            let ry = y + 24.0 + mi as f64 * row_h;
            let activo = llamada
                .as_deref()
                .is_some_and(|l| l.contains(&m.nombre) || m.nombre.contains(l));
            let fill = if activo {
                "fillHighlight"
            } else if m.sobrescrito {
                "fillBadge"
            } else {
                "fillCell"
            };
            c.r(
                x_vt + 4.0,
                ry + 2.0,
                vt_w - 8.0,
                row_h - 4.0,
                fill,
                1.0,
                3.0,
            );
            c.t(
                x_vt + 10.0,
                ry + 17.0,
                &m.nombre,
                10.0,
                700,
                "textMain",
                "start",
                MONO,
            );
            if en_blanco {
                c.vacio(x_vt + vt_w * 0.52, x_vt + vt_w - 10.0, ry + 19.0);
            } else {
                c.t(
                    x_vt + vt_w - 10.0,
                    ry + 17.0,
                    &format!("→ {}", m.destino),
                    10.0,
                    if activo || m.sobrescrito { 700 } else { 500 },
                    if activo || m.sobrescrito {
                        "accentPrimary"
                    } else {
                        "textSub"
                    },
                    "end",
                    MONO,
                );
            }
        }
        y += h + 16.0;
    }

    Ok((x_vt + vt_w + 18.0, y.max(y0 + inst_h + 16.0)))
}
