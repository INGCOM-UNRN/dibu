[Manual](../../README.md) › [Estructuras de datos y algoritmos](../README.md) › [Análisis de algoritmos](README.md)

# Complejidad (`complexity`)

Con la variante `growth` (por omisión) dibuja curvas de crecimiento para comparar órdenes;
con `blankLabels` salen rotuladas A, B, C… para asociarlas con su clase. Una curva con
`points` son mediciones, para clasificarlas. Con `classes`, dibuja conjuntos anidados de
clases de complejidad.

## Variantes

| `variant` | Qué dibuja |
| :--- | :--- |
| `growth` | Por omisión. Curvas de crecimiento. |
| `classes` | Conjuntos anidados de clases. |

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `complexity` | Obligatorio. |
| `curves` | lista |  | Las curvas: `1`, `log n`, `sqrt n`, `n`, `n log n`, `n^2`, `n^3`, `2^n`, `n!` (también como `O(n²)`), o `{label, points}` para mediciones. |
| `variant` | texto | `growth`, `classes`, `asymptotic_bound` | Variante, ver arriba. |
| `maxN` | número |  | El n máximo del eje horizontal. |
| `maxY` | número |  | El máximo del eje vertical; las curvas que se salen se cortan. |
| `xLabel` | texto |  | Rótulo del eje horizontal. |
| `yLabel` | texto |  | Rótulo del eje vertical. |
| `blankLabels` | sí/no |  | Rotula las curvas A, B, C… en el orden de `curves`. |
| `classes` | lista |  | En `classes`, la jerarquía, de la más chica a la más grande (por omisión los órdenes comunes; también `[P, NP, EXPTIME]`). |
| `items` | objeto |  | En `classes`, ejemplos dentro de cada clase: `{"O(n)": [búsqueda lineal]}`. |
| `blankClasses` | sí/no |  | Deja en blanco los nombres de las clases. |
| `bound` | texto | `O`, `Theta`, `Omega` | En `asymptotic_bound`: `O`, `Theta` (por omisión) u `Omega`. |
| `n0` | número |  | En `asymptotic_bound`: umbral vertical `n₀`. |
| `c1` | número |  | En `asymptotic_bound`: constante inferior `c₁`. |
| `c2` | número |  | En `asymptotic_bound`: constante superior `c₂`. |
| `fLabel` | texto |  | En `asymptotic_bound`: rótulo de `f(n)`. |
| `gLabel` | texto |  | En `asymptotic_bound`: rótulo de `g(n)`. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blankLabels`, `blankClasses`.

## Ejemplos

### Órdenes de crecimiento Θ(n²)

```yaml
type: complexity
title: Órdenes de crecimiento Θ(n²)
curves:
  - "Θ(n²)"
  - "n log n"
  - label: medido
    points: [[2, 5], [10, 90]]
```

[![Órdenes de crecimiento Θ(n²)](img/ks_cs_complexity_growth.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY29tcGxleGl0eQp0aXRsZTogw5NyZGVuZXMgZGUgY3JlY2ltaWVudG8gzpgobsKyKQpjdXJ2ZXM6CiAgLSAizpgobsKyKSIKICAtICJuIGxvZyBuIgogIC0gbGFiZWw6IG1lZGlkbwogICAgcG9pbnRzOiBbWzIsIDVdLCBbMTAsIDkwXV0K)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY29tcGxleGl0eQp0aXRsZTogw5NyZGVuZXMgZGUgY3JlY2ltaWVudG8gzpgobsKyKQpjdXJ2ZXM6CiAgLSAizpgobsKyKSIKICAtICJuIGxvZyBuIgogIC0gbGFiZWw6IG1lZGlkbwogICAgcG9pbnRzOiBbWzIsIDVdLCBbMTAsIDkwXV0K) para explorarlo y modificarlo.

### Clases de complejidad P vs NP

```yaml
type: complexity
title: Clases de complejidad P vs NP
variant: classes
classes: ["P", "NP"]
items:
  P: ["ordenar"]
inkSaver: false
```

[![Clases de complejidad P vs NP](img/ks_cs_complexity_classes.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY29tcGxleGl0eQp0aXRsZTogQ2xhc2VzIGRlIGNvbXBsZWppZGFkIFAgdnMgTlAKdmFyaWFudDogY2xhc3NlcwpjbGFzc2VzOiBbIlAiLCAiTlAiXQppdGVtczoKICBQOiBbIm9yZGVuYXIiXQppbmtTYXZlcjogZmFsc2UK)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY29tcGxleGl0eQp0aXRsZTogQ2xhc2VzIGRlIGNvbXBsZWppZGFkIFAgdnMgTlAKdmFyaWFudDogY2xhc3NlcwpjbGFzc2VzOiBbIlAiLCAiTlAiXQppdGVtczoKICBQOiBbIm9yZGVuYXIiXQppbmtTYXZlcjogZmFsc2UK) para explorarlo y modificarlo.

### Definición de cota ajustada Θ(g(n))

```yaml
type: complexity
variant: asymptotic_bound
title: "Definición de cota ajustada Θ(g(n))"
bound: Theta
n0: 4
c1: 0.55
c2: 1.55
fLabel: "f(n)"
gLabel: "g(n)"
```

[![Definición de cota ajustada Θ(g(n))](img/ks_cs_complexity_asymptotic_bound.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY29tcGxleGl0eQp2YXJpYW50OiBhc3ltcHRvdGljX2JvdW5kCnRpdGxlOiAiRGVmaW5pY2nDs24gZGUgY290YSBhanVzdGFkYSDOmChnKG4pKSIKYm91bmQ6IFRoZXRhCm4wOiA0CmMxOiAwLjU1CmMyOiAxLjU1CmZMYWJlbDogImYobikiCmdMYWJlbDogImcobikiCg)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY29tcGxleGl0eQp2YXJpYW50OiBhc3ltcHRvdGljX2JvdW5kCnRpdGxlOiAiRGVmaW5pY2nDs24gZGUgY290YSBhanVzdGFkYSDOmChnKG4pKSIKYm91bmQ6IFRoZXRhCm4wOiA0CmMxOiAwLjU1CmMyOiAxLjU1CmZMYWJlbDogImYobikiCmdMYWJlbDogImcobikiCg) para explorarlo y modificarlo.

## Ver también

[`flowchart`](flowchart.md), [`cost_table`](cost_table.md), [`trace_table`](trace_table.md), [`dp_table`](dp_table.md), [`dijkstra`](dijkstra.md)
