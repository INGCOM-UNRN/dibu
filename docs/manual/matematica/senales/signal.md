[Manual](../../README.md) › [Matemática aplicada](../README.md) › [Señales y sistemas](README.md)

# Señal (`signal`)

Evalúa una o varias expresiones de t (continuas) o de n (discretas) y las grafica. Las
continuas se dibujan como curvas, juntas con su leyenda o una debajo de la otra; las
discretas, como varillas, una por gráfico.

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `signal` | Obligatorio. |
| `expr` | texto |  | La expresión: `+ − * / ^`, multiplicación implícita (`2t`, `3(t+1)`), `pi` y `e`, y las funciones `sin`, `cos`, `tan`, `exp`, `log` (ln), `log10`, `sqrt`, `abs`, `sgn`, `u` (escalón), `rect`, `tri`, `sinc`, `ramp`, `floor`, `ceil`, `round`, `min`, `max`, `pow`, `mod`, `delta`. |
| `label` | texto |  | El nombre de la señal (`x(t)`). |
| `signals` | lista |  | Varias señales: `{expr, label}` o una lista de expresiones (hasta 6). |
| `domain` | texto | `continuous`, `discrete` · por defecto `continuous` | `continuous` o `discrete`. |
| `variable` | texto |  | La variable (por omisión `t`, o `n` en las discretas). |
| `range` | lista |  | El intervalo de la variable, `[desde, hasta]` (hasta 400 muestras en las discretas). |
| `yrange` | lista |  | El rango del eje vertical, si no se calcula solo. |
| `stack` | sí/no |  | Un gráfico por señal (por omisión, en las discretas). |
| `height` | número |  | La altura de cada gráfico, en píxeles. |
| `area` | lista |  | Intervalo `[a, b]` o `{range, between}` para sombrear el área bajo la curva o entre dos curvas. |
| `riemann` | objeto |  | Sumas de Riemann: `{range: [a, b], n, method}` (`left`, `right` o `mid`). |
| `tangents` | lista |  | Rectas tangentes en los valores `x` dados (números u objetos `{x, label}`). |
| `secants` | lista |  | Rectas secantes entre pares `[x1, x2]` u objetos `{from, to, label}`. |
| `blank` | sí/no |  | Dibuja los ejes sin las curvas, para graficarlas. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blank`.

## Ejemplos

### Operaciones sobre señales continuas

```yaml
type: signal
title: Operaciones sobre señales continuas
signals:
  - { expr: "rect((t-1)/2)", label: "x(t)" }
  - { expr: "rect((2t-1)/2)", label: "x(2t)" }
range: [-1, 4]
```

[![Operaciones sobre señales continuas](img/ks_sen_senal_continua.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogc2lnbmFsCnRpdGxlOiBPcGVyYWNpb25lcyBzb2JyZSBzZcOxYWxlcyBjb250aW51YXMKc2lnbmFsczoKICAtIHsgZXhwcjogInJlY3QoKHQtMSkvMikiLCBsYWJlbDogIngodCkiIH0KICAtIHsgZXhwcjogInJlY3QoKDJ0LTEpLzIpIiwgbGFiZWw6ICJ4KDJ0KSIgfQpyYW5nZTogWy0xLCA0XQo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogc2lnbmFsCnRpdGxlOiBPcGVyYWNpb25lcyBzb2JyZSBzZcOxYWxlcyBjb250aW51YXMKc2lnbmFsczoKICAtIHsgZXhwcjogInJlY3QoKHQtMSkvMikiLCBsYWJlbDogIngodCkiIH0KICAtIHsgZXhwcjogInJlY3QoKDJ0LTEpLzIpIiwgbGFiZWw6ICJ4KDJ0KSIgfQpyYW5nZTogWy0xLCA0XQo) para explorarlo y modificarlo.

### Señal discreta exponencial

```yaml
type: signal
title: Señal discreta exponencial
domain: discrete
expr: "0.8^n u(n)"
label: "x[n]"
range: [-4, 12]
```

[![Señal discreta exponencial](img/ks_sen_senal_discreta.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogc2lnbmFsCnRpdGxlOiBTZcOxYWwgZGlzY3JldGEgZXhwb25lbmNpYWwKZG9tYWluOiBkaXNjcmV0ZQpleHByOiAiMC44Xm4gdShuKSIKbGFiZWw6ICJ4W25dIgpyYW5nZTogWy00LCAxMl0K)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogc2lnbmFsCnRpdGxlOiBTZcOxYWwgZGlzY3JldGEgZXhwb25lbmNpYWwKZG9tYWluOiBkaXNjcmV0ZQpleHByOiAiMC44Xm4gdShuKSIKbGFiZWw6ICJ4W25dIgpyYW5nZTogWy00LCAxMl0K) para explorarlo y modificarlo.

### Análisis — tangente, secante, área y Riemann

```yaml
type: signal
title: Análisis — tangente, secante, área y Riemann
expr: "x^2"
variable: x
range: [-1, 3]
area: [0, 2]
riemann: { range: [0, 2], n: 4, method: mid }
tangents: [{ x: 1, label: "m=2" }]
secants: [[0, 2]]
```

[![Análisis — tangente, secante, área y Riemann](img/ks_math_signal_analisis.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogc2lnbmFsCnRpdGxlOiBBbsOhbGlzaXMg4oCUIHRhbmdlbnRlLCBzZWNhbnRlLCDDoXJlYSB5IFJpZW1hbm4KZXhwcjogInheMiIKdmFyaWFibGU6IHgKcmFuZ2U6IFstMSwgM10KYXJlYTogWzAsIDJdCnJpZW1hbm46IHsgcmFuZ2U6IFswLCAyXSwgbjogNCwgbWV0aG9kOiBtaWQgfQp0YW5nZW50czogW3sgeDogMSwgbGFiZWw6ICJtPTIiIH1dCnNlY2FudHM6IFtbMCwgMl1dCg)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogc2lnbmFsCnRpdGxlOiBBbsOhbGlzaXMg4oCUIHRhbmdlbnRlLCBzZWNhbnRlLCDDoXJlYSB5IFJpZW1hbm4KZXhwcjogInheMiIKdmFyaWFibGU6IHgKcmFuZ2U6IFstMSwgM10KYXJlYTogWzAsIDJdCnJpZW1hbm46IHsgcmFuZ2U6IFswLCAyXSwgbjogNCwgbWV0aG9kOiBtaWQgfQp0YW5nZW50czogW3sgeDogMSwgbGFiZWw6ICJtPTIiIH1dCnNlY2FudHM6IFtbMCwgMl1dCg) para explorarlo y modificarlo.

## Ver también

[`convolution`](convolution.md), [`fourier`](fourier.md), [`sampling`](sampling.md)
