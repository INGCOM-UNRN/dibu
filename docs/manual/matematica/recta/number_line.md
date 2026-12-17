[Manual](../../README.md) › [Matemática aplicada](../README.md) › [Recta real, geometría y vectores](README.md)

# Recta numérica (`number_line`)

Dibuja una o varias rectas numéricas alineadas a la misma escala, con intervalos en notación
estándar (`[-2, 3)`, `(-inf, 1]`, `[2, +∞)`), puntos marcados y resaltes personalizables en
color, estilo (`bar`, `band`, `hatch`, `dashed`) y extremos (círculos abiertos/cerrados o
corchetes/paréntesis).

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `number_line` | Obligatorio. |
| `range` | lista |  | El rango visible `[desde, hasta]`; si se omite, se calcula de los extremos. |
| `step` | número |  | El paso entre marcas principales (por omisión automático). |
| `subticks` | número |  | Cantidad de subdivisiones menores entre marcas principales. |
| `notation` | texto | `circles`, `brackets` · por defecto `circles` | Estilo de los extremos: `circles` (○/●, por omisión) o `brackets` (`(` `[` `]` `)`). |
| `label` | texto |  | Rótulo del eje a la derecha (por ejemplo `ℝ` o `x`). |
| `interval` |  |  | Un único intervalo (cadena o objeto). |
| `intervals` | lista |  | Lista de intervalos: cadenas (`"[-2, 3)"`, `"(-∞, 1]"`) u objetos `{interval \| from, to, leftOpen, rightOpen, open, color, style, label, layer}`. Estilos: `bar`, `band`, `hatch`, `dashed`. |
| `points` | lista |  | Puntos marcados: números/expresiones u objetos `{value, label, open, color, position}` (`above` o `below`). |
| `jumps` | lista |  | Arcos o saltos dirigidos entre valores: `{from, to, label, color, position}` (alias `arcs`). |
| `arcs` |  |  | Alias de `jumps`. |
| `scale` | texto | `linear`, `log` · por defecto `linear` | Escala del eje: `linear` (por omisión) o `log` (base 10, rango positivo). |
| `symbolic` | texto | `pi`, `pi/2`, `e`, `sqrt2` | Marcas simbólicas en el eje: `pi`, `pi/2`, `e` o `sqrt2`. |
| `lines` | lista |  | Varias rectas apiladas con la misma escala: lista de `{label, intervals, points, jumps, notation, op, of}`. Con `op: union \| intersection \| difference` calcula automáticamente el resultado. |
| `rows` |  |  | Alias de `lines`. |
| `guides` | sí/no |  | Guías verticales punteadas en los extremos entre filas (por omisión sí cuando hay `lines`). |
| `showNotation` | sí/no |  | Muestra la notación de intervalos formateada a la derecha. |
| `width` | número |  | Ancho del eje en píxeles (por omisión 520). |
| `blank` | sí/no |  | Dibuja la recta con su escala pero sin los intervalos ni puntos, para completar. |
| `probes` | lista |  | Puntos de prueba transversales `[{value, label, color}]` que trazan una línea punteada sobre todas las filas y resaltan las que contienen el valor. |
| `variant` | texto | `range` | Con `range`, genera automáticamente los enteros discretos visitados por `range(start, stop, step)`, sus saltos y el `stop` excluido. |
| `discrete` | sí/no |  | Alias booleano de `variant: range`. |
| `start` | número |  | Inicio de `variant: range` (por omisión 0). |
| `stop` | número |  | Límite excluido de `variant: range`. |
| `tickStep` | número |  | Paso de las marcas del eje en `variant: range`. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blank`.

## Ejemplos

### Recta numérica — intervalos y puntos

```yaml
type: number_line
title: Recta numérica — intervalos y puntos
range: [-5, 6]
step: 1
label: "ℝ"
showNotation: true
intervals:
  - { interval: "(-inf, -2]", color: blue, label: "x ≤ −2" }
  - { interval: "(0, 4)", color: green, style: band, label: "0 < x < 4" }
points:
  - { value: -1, label: "−1", color: red }
  - { value: 5, label: "5", open: true, color: purple }
```

[![Recta numérica — intervalos y puntos](img/ks_math_number_line.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogbnVtYmVyX2xpbmUKdGl0bGU6IFJlY3RhIG51bcOpcmljYSDigJQgaW50ZXJ2YWxvcyB5IHB1bnRvcwpyYW5nZTogWy01LCA2XQpzdGVwOiAxCmxhYmVsOiAi4oSdIgpzaG93Tm90YXRpb246IHRydWUKaW50ZXJ2YWxzOgogIC0geyBpbnRlcnZhbDogIigtaW5mLCAtMl0iLCBjb2xvcjogYmx1ZSwgbGFiZWw6ICJ4IOKJpCDiiJIyIiB9CiAgLSB7IGludGVydmFsOiAiKDAsIDQpIiwgY29sb3I6IGdyZWVuLCBzdHlsZTogYmFuZCwgbGFiZWw6ICIwIDwgeCA8IDQiIH0KcG9pbnRzOgogIC0geyB2YWx1ZTogLTEsIGxhYmVsOiAi4oiSMSIsIGNvbG9yOiByZWQgfQogIC0geyB2YWx1ZTogNSwgbGFiZWw6ICI1Iiwgb3BlbjogdHJ1ZSwgY29sb3I6IHB1cnBsZSB9Cg)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogbnVtYmVyX2xpbmUKdGl0bGU6IFJlY3RhIG51bcOpcmljYSDigJQgaW50ZXJ2YWxvcyB5IHB1bnRvcwpyYW5nZTogWy01LCA2XQpzdGVwOiAxCmxhYmVsOiAi4oSdIgpzaG93Tm90YXRpb246IHRydWUKaW50ZXJ2YWxzOgogIC0geyBpbnRlcnZhbDogIigtaW5mLCAtMl0iLCBjb2xvcjogYmx1ZSwgbGFiZWw6ICJ4IOKJpCDiiJIyIiB9CiAgLSB7IGludGVydmFsOiAiKDAsIDQpIiwgY29sb3I6IGdyZWVuLCBzdHlsZTogYmFuZCwgbGFiZWw6ICIwIDwgeCA8IDQiIH0KcG9pbnRzOgogIC0geyB2YWx1ZTogLTEsIGxhYmVsOiAi4oiSMSIsIGNvbG9yOiByZWQgfQogIC0geyB2YWx1ZTogNSwgbGFiZWw6ICI1Iiwgb3BlbjogdHJ1ZSwgY29sb3I6IHB1cnBsZSB9Cg) para explorarlo y modificarlo.

### Recta numérica — corchetes y rayado

```yaml
type: number_line
title: Recta numérica — corchetes y rayado
range: [-4, 5]
notation: brackets
subticks: 2
intervals:
  - { interval: "[-3, 1)", color: "#1d4ed8", style: hatch, label: "A" }
  - { interval: "[2, +inf)", color: amber, style: bar, label: "B" }
```

[![Recta numérica — corchetes y rayado](img/ks_math_number_line_brackets.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogbnVtYmVyX2xpbmUKdGl0bGU6IFJlY3RhIG51bcOpcmljYSDigJQgY29yY2hldGVzIHkgcmF5YWRvCnJhbmdlOiBbLTQsIDVdCm5vdGF0aW9uOiBicmFja2V0cwpzdWJ0aWNrczogMgppbnRlcnZhbHM6CiAgLSB7IGludGVydmFsOiAiWy0zLCAxKSIsIGNvbG9yOiAiIzFkNGVkOCIsIHN0eWxlOiBoYXRjaCwgbGFiZWw6ICJBIiB9CiAgLSB7IGludGVydmFsOiAiWzIsICtpbmYpIiwgY29sb3I6IGFtYmVyLCBzdHlsZTogYmFyLCBsYWJlbDogIkIiIH0K)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogbnVtYmVyX2xpbmUKdGl0bGU6IFJlY3RhIG51bcOpcmljYSDigJQgY29yY2hldGVzIHkgcmF5YWRvCnJhbmdlOiBbLTQsIDVdCm5vdGF0aW9uOiBicmFja2V0cwpzdWJ0aWNrczogMgppbnRlcnZhbHM6CiAgLSB7IGludGVydmFsOiAiWy0zLCAxKSIsIGNvbG9yOiAiIzFkNGVkOCIsIHN0eWxlOiBoYXRjaCwgbGFiZWw6ICJBIiB9CiAgLSB7IGludGVydmFsOiAiWzIsICtpbmYpIiwgY29sb3I6IGFtYmVyLCBzdHlsZTogYmFyLCBsYWJlbDogIkIiIH0K) para explorarlo y modificarlo.

### Intersección de intervalos

```yaml
type: number_line
title: Intersección de intervalos
range: [-4, 6]
step: 1
showNotation: true
guides: true
lines:
  - label: "A"
    intervals:
      - { interval: "[-2, 3)", color: blue, style: hatch }
  - label: "B"
    intervals:
      - { interval: "(0, 5]", color: red, style: hatch }
  - label: "A ∩ B"
    intervals:
      - { interval: "(0, 3)", color: green, style: band }
```

[![Intersección de intervalos](img/ks_math_number_line_ops.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogbnVtYmVyX2xpbmUKdGl0bGU6IEludGVyc2VjY2nDs24gZGUgaW50ZXJ2YWxvcwpyYW5nZTogWy00LCA2XQpzdGVwOiAxCnNob3dOb3RhdGlvbjogdHJ1ZQpndWlkZXM6IHRydWUKbGluZXM6CiAgLSBsYWJlbDogIkEiCiAgICBpbnRlcnZhbHM6CiAgICAgIC0geyBpbnRlcnZhbDogIlstMiwgMykiLCBjb2xvcjogYmx1ZSwgc3R5bGU6IGhhdGNoIH0KICAtIGxhYmVsOiAiQiIKICAgIGludGVydmFsczoKICAgICAgLSB7IGludGVydmFsOiAiKDAsIDVdIiwgY29sb3I6IHJlZCwgc3R5bGU6IGhhdGNoIH0KICAtIGxhYmVsOiAiQSDiiKkgQiIKICAgIGludGVydmFsczoKICAgICAgLSB7IGludGVydmFsOiAiKDAsIDMpIiwgY29sb3I6IGdyZWVuLCBzdHlsZTogYmFuZCB9Cg)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogbnVtYmVyX2xpbmUKdGl0bGU6IEludGVyc2VjY2nDs24gZGUgaW50ZXJ2YWxvcwpyYW5nZTogWy00LCA2XQpzdGVwOiAxCnNob3dOb3RhdGlvbjogdHJ1ZQpndWlkZXM6IHRydWUKbGluZXM6CiAgLSBsYWJlbDogIkEiCiAgICBpbnRlcnZhbHM6CiAgICAgIC0geyBpbnRlcnZhbDogIlstMiwgMykiLCBjb2xvcjogYmx1ZSwgc3R5bGU6IGhhdGNoIH0KICAtIGxhYmVsOiAiQiIKICAgIGludGVydmFsczoKICAgICAgLSB7IGludGVydmFsOiAiKDAsIDVdIiwgY29sb3I6IHJlZCwgc3R5bGU6IGhhdGNoIH0KICAtIGxhYmVsOiAiQSDiiKkgQiIKICAgIGludGVydmFsczoKICAgICAgLSB7IGludGVydmFsOiAiKDAsIDMpIiwgY29sb3I6IGdyZWVuLCBzdHlsZTogYmFuZCB9Cg) para explorarlo y modificarlo.

### Recta numérica — inecuaciones, saltos y simbólico

```yaml
type: number_line
title: Recta numérica — inecuaciones, saltos y simbólico
symbolic: "pi/2"
range: ["-pi", "pi"]
intervals:
  - { interval: "|x| <= pi/2", color: blue, style: band }
jumps:
  - { from: 0, to: "pi/2", label: "+π/2", color: red }
```

[![Recta numérica — inecuaciones, saltos y simbólico](img/ks_math_number_line_v2.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogbnVtYmVyX2xpbmUKdGl0bGU6IFJlY3RhIG51bcOpcmljYSDigJQgaW5lY3VhY2lvbmVzLCBzYWx0b3MgeSBzaW1iw7NsaWNvCnN5bWJvbGljOiAicGkvMiIKcmFuZ2U6IFsiLXBpIiwgInBpIl0KaW50ZXJ2YWxzOgogIC0geyBpbnRlcnZhbDogInx4fCA8PSBwaS8yIiwgY29sb3I6IGJsdWUsIHN0eWxlOiBiYW5kIH0KanVtcHM6CiAgLSB7IGZyb206IDAsIHRvOiAicGkvMiIsIGxhYmVsOiAiK8-ALzIiLCBjb2xvcjogcmVkIH0K)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogbnVtYmVyX2xpbmUKdGl0bGU6IFJlY3RhIG51bcOpcmljYSDigJQgaW5lY3VhY2lvbmVzLCBzYWx0b3MgeSBzaW1iw7NsaWNvCnN5bWJvbGljOiAicGkvMiIKcmFuZ2U6IFsiLXBpIiwgInBpIl0KaW50ZXJ2YWxzOgogIC0geyBpbnRlcnZhbDogInx4fCA8PSBwaS8yIiwgY29sb3I6IGJsdWUsIHN0eWxlOiBiYW5kIH0KanVtcHM6CiAgLSB7IGZyb206IDAsIHRvOiAicGkvMiIsIGxhYmVsOiAiK8-ALzIiLCBjb2xvcjogcmVkIH0K) para explorarlo y modificarlo.

### Condicionales mal ordenados (probes + unreachable)

```yaml
type: number_line
title: "Condicionales mal ordenados (probes + unreachable)"
range: [0, 30]
step: 5
probes:
  - { value: 25, label: "edad = 25" }
lines:
  - label: "if >= 13"
    intervals: [{ from: 13, to: inf, label: "Adolescente", color: blue }]
  - label: "elif >= 18"
    intervals: [{ from: 18, to: inf, unreachable: true }]
```

[![Condicionales mal ordenados (probes + unreachable)](img/ks_math_number_line_probes_unreachable.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogbnVtYmVyX2xpbmUKdGl0bGU6ICJDb25kaWNpb25hbGVzIG1hbCBvcmRlbmFkb3MgKHByb2JlcyArIHVucmVhY2hhYmxlKSIKcmFuZ2U6IFswLCAzMF0Kc3RlcDogNQpwcm9iZXM6CiAgLSB7IHZhbHVlOiAyNSwgbGFiZWw6ICJlZGFkID0gMjUiIH0KbGluZXM6CiAgLSBsYWJlbDogImlmID49IDEzIgogICAgaW50ZXJ2YWxzOiBbeyBmcm9tOiAxMywgdG86IGluZiwgbGFiZWw6ICJBZG9sZXNjZW50ZSIsIGNvbG9yOiBibHVlIH1dCiAgLSBsYWJlbDogImVsaWYgPj0gMTgiCiAgICBpbnRlcnZhbHM6IFt7IGZyb206IDE4LCB0bzogaW5mLCB1bnJlYWNoYWJsZTogdHJ1ZSB9XQo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogbnVtYmVyX2xpbmUKdGl0bGU6ICJDb25kaWNpb25hbGVzIG1hbCBvcmRlbmFkb3MgKHByb2JlcyArIHVucmVhY2hhYmxlKSIKcmFuZ2U6IFswLCAzMF0Kc3RlcDogNQpwcm9iZXM6CiAgLSB7IHZhbHVlOiAyNSwgbGFiZWw6ICJlZGFkID0gMjUiIH0KbGluZXM6CiAgLSBsYWJlbDogImlmID49IDEzIgogICAgaW50ZXJ2YWxzOiBbeyBmcm9tOiAxMywgdG86IGluZiwgbGFiZWw6ICJBZG9sZXNjZW50ZSIsIGNvbG9yOiBibHVlIH1dCiAgLSBsYWJlbDogImVsaWYgPj0gMTgiCiAgICBpbnRlcnZhbHM6IFt7IGZyb206IDE4LCB0bzogaW5mLCB1bnJlYWNoYWJsZTogdHJ1ZSB9XQo) para explorarlo y modificarlo.

### range(10, 0, -2)

```yaml
type: number_line
variant: range
start: 10
stop: 0
step: -2
title: "range(10, 0, -2)"
```

[![range(10, 0, -2)](img/ks_math_number_line_range.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogbnVtYmVyX2xpbmUKdmFyaWFudDogcmFuZ2UKc3RhcnQ6IDEwCnN0b3A6IDAKc3RlcDogLTIKdGl0bGU6ICJyYW5nZSgxMCwgMCwgLTIpIgo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogbnVtYmVyX2xpbmUKdmFyaWFudDogcmFuZ2UKc3RhcnQ6IDEwCnN0b3A6IDAKc3RlcDogLTIKdGl0bGU6ICJyYW5nZSgxMCwgMCwgLTIpIgo) para explorarlo y modificarlo.

## Notas

- Los extremos aceptan expresiones (`pi/2`, `sqrt(2)`, `1/2`), inecuaciones (`x >= -2`, `-1 < x <= 4`, `|x - 2| < 3`) e infinito (`-inf`, `+inf`, `-∞`, `+∞`).
- Los intervalos admiten `unreachable: true` (o `shadowed: true`) para renderizar ramas inalcanzables con patrón rayado, ícono `⊘` y etiqueta consistente entre temas.
- Los colores aceptan nombres (`blue`, `red`, `green`, `amber`, `orange`, `purple`, `teal`, `pink`, `gray`, y sus equivalentes en español) o hex (`#rrggbb`).

## Ver también

[`geometry`](geometry.md), [`vector_2d`](vector_2d.md)
