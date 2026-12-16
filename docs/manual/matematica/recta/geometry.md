[Manual](../../README.md) › [Matemática aplicada](../README.md) › [Recta real, geometría y vectores](README.md)

# Geometría plana (`geometry`)

Dibuja figuras de geometría euclidiana plana a escala isotrópica 1:1 (sin deformar
circunferencias ni ángulos rectos), con marcas de congruencia en segmentos y ángulos rectos o
arcos rotulados.

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `geometry` | Obligatorio. |
| `points` | lista |  | Lista de puntos `{id, x, y, label}`. |
| `segments` | lista |  | Lista de segmentos `{from, to, label, ticks, dashed}` (`ticks` agrega marcas de congruencia). |
| `lines` | lista |  | Lista de rectas extendidas `{from, to, dashed}`. |
| `circles` | lista |  | Lista de circunferencias `{center, radius \| through, label, dashed}`. |
| `polygons` | lista |  | Lista de polígonos `{vertices, fill, label}`. |
| `angles` | lista |  | Lista de ángulos `{vertex, from, to, label, right}` (`right: true` dibuja el cuadrado de 90°). |
| `grid` | sí/no |  | Muestra la grilla unitaria. |
| `axes` | sí/no |  | Muestra los ejes cartesianos. |
| `range` | lista |  | Rango horizontal `[min, max]`. |
| `yrange` | lista |  | Rango vertical `[min, max]`. |
| `blank` | sí/no |  | Oculta las etiquetas de puntos, lados, polígonos y ángulos. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blank`.

## Ejemplos

### Geometría plana — triángulo rectángulo

```yaml
type: geometry
title: Geometría plana — triángulo rectángulo
grid: true
axes: true
points:
  - { id: A, x: 0, y: 0 }
  - { id: B, x: 4, y: 0 }
  - { id: C, x: 0, y: 3 }
polygons:
  - { vertices: [A, B, C] }
segments:
  - { from: A, to: B, label: "4", ticks: 1 }
  - { from: A, to: C, label: "3", ticks: 2 }
  - { from: B, to: C, label: "5" }
lines:
  - { from: A, to: B, dashed: true }
angles:
  - { vertex: A, from: B, to: C, right: true, label: "90°" }
circles:
  - { center: A, radius: 3, dashed: true }
```

[![Geometría plana — triángulo rectángulo](img/ks_math_geometry.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZ2VvbWV0cnkKdGl0bGU6IEdlb21ldHLDrWEgcGxhbmEg4oCUIHRyacOhbmd1bG8gcmVjdMOhbmd1bG8KZ3JpZDogdHJ1ZQpheGVzOiB0cnVlCnBvaW50czoKICAtIHsgaWQ6IEEsIHg6IDAsIHk6IDAgfQogIC0geyBpZDogQiwgeDogNCwgeTogMCB9CiAgLSB7IGlkOiBDLCB4OiAwLCB5OiAzIH0KcG9seWdvbnM6CiAgLSB7IHZlcnRpY2VzOiBbQSwgQiwgQ10gfQpzZWdtZW50czoKICAtIHsgZnJvbTogQSwgdG86IEIsIGxhYmVsOiAiNCIsIHRpY2tzOiAxIH0KICAtIHsgZnJvbTogQSwgdG86IEMsIGxhYmVsOiAiMyIsIHRpY2tzOiAyIH0KICAtIHsgZnJvbTogQiwgdG86IEMsIGxhYmVsOiAiNSIgfQpsaW5lczoKICAtIHsgZnJvbTogQSwgdG86IEIsIGRhc2hlZDogdHJ1ZSB9CmFuZ2xlczoKICAtIHsgdmVydGV4OiBBLCBmcm9tOiBCLCB0bzogQywgcmlnaHQ6IHRydWUsIGxhYmVsOiAiOTDCsCIgfQpjaXJjbGVzOgogIC0geyBjZW50ZXI6IEEsIHJhZGl1czogMywgZGFzaGVkOiB0cnVlIH0K)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZ2VvbWV0cnkKdGl0bGU6IEdlb21ldHLDrWEgcGxhbmEg4oCUIHRyacOhbmd1bG8gcmVjdMOhbmd1bG8KZ3JpZDogdHJ1ZQpheGVzOiB0cnVlCnBvaW50czoKICAtIHsgaWQ6IEEsIHg6IDAsIHk6IDAgfQogIC0geyBpZDogQiwgeDogNCwgeTogMCB9CiAgLSB7IGlkOiBDLCB4OiAwLCB5OiAzIH0KcG9seWdvbnM6CiAgLSB7IHZlcnRpY2VzOiBbQSwgQiwgQ10gfQpzZWdtZW50czoKICAtIHsgZnJvbTogQSwgdG86IEIsIGxhYmVsOiAiNCIsIHRpY2tzOiAxIH0KICAtIHsgZnJvbTogQSwgdG86IEMsIGxhYmVsOiAiMyIsIHRpY2tzOiAyIH0KICAtIHsgZnJvbTogQiwgdG86IEMsIGxhYmVsOiAiNSIgfQpsaW5lczoKICAtIHsgZnJvbTogQSwgdG86IEIsIGRhc2hlZDogdHJ1ZSB9CmFuZ2xlczoKICAtIHsgdmVydGV4OiBBLCBmcm9tOiBCLCB0bzogQywgcmlnaHQ6IHRydWUsIGxhYmVsOiAiOTDCsCIgfQpjaXJjbGVzOgogIC0geyBjZW50ZXI6IEEsIHJhZGl1czogMywgZGFzaGVkOiB0cnVlIH0K) para explorarlo y modificarlo.

## Ver también

[`number_line`](number_line.md), [`vector_2d`](vector_2d.md)
