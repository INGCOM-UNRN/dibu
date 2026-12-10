//! Pruebas de robustez basadas en propiedades (3.500 casos aleatorios determinísticos)
//! sobre el parser y evaluador de expresiones `dibu_math::expr`.

#![allow(clippy::unwrap_used)]

use dibu_math::expr::{evaluar, parsear, valor_si};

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

const TOKENS: &[&str] = &[
    "t", "x", "0", "1", "2.5", "pi", "e", "+", "-", "*", "/", "^", "(", ")", "sin(", "cos(",
    "exp(", "ln(", "abs(", "sqrt(", " ", "??", "1e308",
];

#[test]
fn fuzz_expr_parsear_y_evaluar_3500_casos_sin_panico() {
    let mut rng = Rng(0xD1B0_E792_0003);
    for _ in 0..3_500 {
        let len = 1 + rng.gen_range(16);
        let mut s = String::new();
        for _ in 0..len {
            s.push_str(TOKENS[rng.gen_range(TOKENS.len())]);
        }
        if let Ok(ex) = parsear(&s, "t") {
            for x in [-1e6, -1.0, 0.0, 0.5, 1.0, 1e6, f64::NAN, f64::INFINITY] {
                let _ = evaluar(&ex, x);
            }
        }
        let _ = valor_si(&s);
    }
}
