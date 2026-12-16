[Manual](../../README.md) › [Matemática aplicada](../README.md) › [Recta real, geometría y vectores](README.md)

# Vectores 2D (`vector_2d`)

Grafica vectores 2D sobre una grilla cartesiana isotrópica, con opciones para mostrar su suma
(con regla del paralelogramo), resta, proyección ortogonal, producto escalar con ángulo y
transformaciones lineales (`rotate`, `scale`, `reflect`, `matrix`), junto a una tabla de
componentes y normas.

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `vector_2d` | Obligatorio. |
| `vectors` | lista |  | Lista de vectores `{label, x, y, from}` (hasta 16). |
| `sum` | sí/no |  | Dibuja la suma Σ y el paralelogramo auxiliar. |
| `diff` | sí/no |  | Dibuja la diferencia entre los dos primeros vectores. |
| `dot` | sí/no |  | Muestra el producto escalar y el ángulo entre los dos primeros vectores. |
| `projection` | sí/no |  | Dibuja la proyección ortogonal del primer vector sobre el segundo. |
| `transform` | objeto |  | Transformación lineal: `{rotate}`, `{scale}`, `{reflect}` (`x`, `y`, `origin`, `y=x`) o `{matrix: [[a, b], [c, d]]}`. |
| `table` | sí/no |  | Muestra la tabla de componentes y normas (por omisión sí). |
| `blank` | sí/no |  | Oculta resultados derivados y celdas calculadas en la tabla. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blank`.

## Ejemplos

### Vectores 2D — suma, proyección y rotación

```yaml
type: vector_2d
title: Vectores 2D — suma, proyección y rotación
vectors:
  - { label: u, x: 3, y: 1 }
  - { label: v, x: 1, y: 2 }
sum: true
diff: true
dot: true
projection: true
transform: { rotate: 90 }
```

[![Vectores 2D — suma, proyección y rotación](img/ks_math_vector_2d.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogdmVjdG9yXzJkCnRpdGxlOiBWZWN0b3JlcyAyRCDigJQgc3VtYSwgcHJveWVjY2nDs24geSByb3RhY2nDs24KdmVjdG9yczoKICAtIHsgbGFiZWw6IHUsIHg6IDMsIHk6IDEgfQogIC0geyBsYWJlbDogdiwgeDogMSwgeTogMiB9CnN1bTogdHJ1ZQpkaWZmOiB0cnVlCmRvdDogdHJ1ZQpwcm9qZWN0aW9uOiB0cnVlCnRyYW5zZm9ybTogeyByb3RhdGU6IDkwIH0K)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogdmVjdG9yXzJkCnRpdGxlOiBWZWN0b3JlcyAyRCDigJQgc3VtYSwgcHJveWVjY2nDs24geSByb3RhY2nDs24KdmVjdG9yczoKICAtIHsgbGFiZWw6IHUsIHg6IDMsIHk6IDEgfQogIC0geyBsYWJlbDogdiwgeDogMSwgeTogMiB9CnN1bTogdHJ1ZQpkaWZmOiB0cnVlCmRvdDogdHJ1ZQpwcm9qZWN0aW9uOiB0cnVlCnRyYW5zZm9ybTogeyByb3RhdGU6IDkwIH0K) para explorarlo y modificarlo.

## Ver también

[`number_line`](number_line.md), [`geometry`](geometry.md)
