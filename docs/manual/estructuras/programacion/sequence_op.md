[Manual](../../README.md) › [Estructuras de datos y algoritmos](../README.md) › [Programación introductoria](README.md)

# Transformación de colección (`sequence_op`)

Dibuja el estado inicial de una colección, una flecha rotulada con la operación ejecutada y su
valor de retorno, y el estado final, destacando elementos agregados o eliminados e indicando si
la operación mutó el objeto original (`inPlace: true`) o creó una nueva copia.

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `sequence_op` | Obligatorio. |
| `before` | objeto |  | Colección inicial `{id, type, items, removed}`. |
| `op` | texto |  | Operación aplicada (por ejemplo `L.pop(1)` o `s.split(",")`). |
| `returns` | texto |  | Valor retornado por la operación. |
| `inPlace` | sí/no |  | Si es `true`, indica mutación sobre el mismo objeto; si no, creación de una nueva copia. |
| `after` | objeto |  | Colección final `{id, type, items, added, removed}`. |
| `blank` | sí/no |  | Oculta los valores del estado final y el retorno. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blank`.

## Ejemplos

### Mutación in-place con pop()

```yaml
type: sequence_op
title: "Mutación in-place con pop()"
before: { id: L, type: list, items: [10, 20, 30] }
op: "L.pop(1)"
returns: "20"
inPlace: true
after: { id: L, type: list, items: [10, 30], removed: [1] }
```

[![Mutación in-place con pop()](img/ks_cs_sequence_op_pop.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogc2VxdWVuY2Vfb3AKdGl0bGU6ICJNdXRhY2nDs24gaW4tcGxhY2UgY29uIHBvcCgpIgpiZWZvcmU6IHsgaWQ6IEwsIHR5cGU6IGxpc3QsIGl0ZW1zOiBbMTAsIDIwLCAzMF0gfQpvcDogIkwucG9wKDEpIgpyZXR1cm5zOiAiMjAiCmluUGxhY2U6IHRydWUKYWZ0ZXI6IHsgaWQ6IEwsIHR5cGU6IGxpc3QsIGl0ZW1zOiBbMTAsIDMwXSwgcmVtb3ZlZDogWzFdIH0K)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogc2VxdWVuY2Vfb3AKdGl0bGU6ICJNdXRhY2nDs24gaW4tcGxhY2UgY29uIHBvcCgpIgpiZWZvcmU6IHsgaWQ6IEwsIHR5cGU6IGxpc3QsIGl0ZW1zOiBbMTAsIDIwLCAzMF0gfQpvcDogIkwucG9wKDEpIgpyZXR1cm5zOiAiMjAiCmluUGxhY2U6IHRydWUKYWZ0ZXI6IHsgaWQ6IEwsIHR5cGU6IGxpc3QsIGl0ZW1zOiBbMTAsIDMwXSwgcmVtb3ZlZDogWzFdIH0K) para explorarlo y modificarlo.

## Ver también

[`code_anatomy`](code_anatomy.md), [`expr_eval`](expr_eval.md), [`func_box`](func_box.md), [`format_grid`](format_grid.md), [`exception_flow`](exception_flow.md)
