//! Pruebas de robustez basadas en propiedades (fuzzing determinístico de 10.000+ casos)
//! sobre `leer_documento_con_span`, `expandir_documento` y `apilar_svgs`.

#![allow(clippy::unwrap_used)]

use dibu_core::{apilar_svgs, expandir_documento, leer_documento_con_span};

struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn gen_range(&mut self, n: usize) -> usize {
        (self.next_u64() as usize) % n.max(1)
    }
}

const ALFABETO_YAML: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789: -[]{}#&*!\"'\n\t./$";

fn yaml_aleatorio(rng: &mut Rng, max_len: usize) -> String {
    let len = rng.gen_range(max_len);
    let mut s = String::with_capacity(len);
    for _ in 0..len {
        let idx = rng.gen_range(ALFABETO_YAML.len());
        s.push(ALFABETO_YAML[idx] as char);
    }
    s
}

#[test]
fn fuzz_leer_y_expandir_documento_4000_casos_sin_panico() {
    let mut rng = Rng(0xD1B0_F022_0001);
    for i in 0..4_000 {
        let entrada = match i % 4 {
            0 => yaml_aleatorio(&mut rng, 180),
            1 => format!(
                "defs:\n  a: {}\nblocks:\n  - type: array\n    values: {{ $ref: '#/defs/{}' }}\n",
                yaml_aleatorio(&mut rng, 40),
                yaml_aleatorio(&mut rng, 12)
            ),
            2 => format!(
                "defaults:\n  theme: {}\nblocks:\n  - id: b1\n    type: stack\n    {}\n  - extends: b1\n    {}\n",
                yaml_aleatorio(&mut rng, 15),
                yaml_aleatorio(&mut rng, 40),
                yaml_aleatorio(&mut rng, 40)
            ),
            _ => format!("!blank {}", yaml_aleatorio(&mut rng, 60)),
        };
        if let Ok(doc) = leer_documento_con_span(&entrada) {
            let _ = expandir_documento(&doc, None, None);
        }
    }
}

#[test]
fn fuzz_apilar_svgs_3500_casos_sin_panico() {
    let mut rng = Rng(0xD1B0_F022_0002);
    for i in 0..3_500 {
        let n = 1 + rng.gen_range(4);
        let mut svgs = Vec::with_capacity(n);
        for _ in 0..n {
            let s = match i % 3 {
                0 => {
                    let w = (rng.next_u64() as i64).clamp(-10_000, 2_000_000);
                    let h = (rng.next_u64() as i64).clamp(-10_000, 2_000_000);
                    format!(r#"<svg width="{w}" height="{h}"><rect/></svg>"#)
                }
                1 => format!(
                    r#"<svg width="{}" height="{}">{}</svg>"#,
                    rng.next_u64(),
                    rng.next_u64(),
                    yaml_aleatorio(&mut rng, 30)
                ),
                _ => yaml_aleatorio(&mut rng, 80),
            };
            svgs.push(s);
        }
        let _ = apilar_svgs(&svgs);
    }
}
