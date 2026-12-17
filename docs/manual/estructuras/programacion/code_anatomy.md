[Manual](../../README.md) › [Estructuras de datos y algoritmos](../README.md) › [Programación introductoria](README.md)

# Anatomía de código (`code_anatomy`)

Dibuja un fragmento corto de código (de 1 a 16 líneas) resaltando subcadenas exactas con
etiquetas arriba, abajo o a la derecha (`pos: top | bottom | right`) y guías verticales de
indentación opcionales (`showIndent: true`).

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `code_anatomy` | Obligatorio. |
| `variant` | texto | `c_decl` | Con `c_decl`, numera las anotaciones en orden (`1.`, `2.`, …) para la regla de la espiral en declaraciones de C. |
| `code` | texto |  | El fragmento de código (cadena multilínea o lista de líneas). |
| `lang` | texto |  | Lenguaje mostrado como insignia en la esquina superior derecha (`python`, `c`, `java`). |
| `showIndent` | sí/no |  | Dibuja guías verticales punteadas por nivel de indentación. |
| `indentSize` | número | por defecto `4` | Cantidad de espacios por nivel de indentación (por omisión 4). |
| `showLineNumbers` | sí/no |  | Muestra números de línea a la izquierda (por omisión sí si hay más de una línea). |
| `annotations` | lista |  | Lista de anotaciones `{line, match, label, pos, color, occurrence}` (hasta 16). |
| `blank` | sí/no |  | Oculta las etiquetas de las anotaciones para completarlas. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blank`.

## Ejemplos

### Anatomía de una función en Python

```yaml
type: code_anatomy
title: "Anatomía de una función en Python"
lang: python
showIndent: true
code: |
  def saludar(nombre, saludo="Hola"):
      mensaje = f"{saludo}, {nombre}"
      return mensaje
annotations:
  - { line: 1, match: "def", label: "Palabra clave", pos: top }
  - { line: 1, match: "saludar", label: "Nombre (snake_case)", pos: top }
  - { line: 1, match: "nombre", label: "Parámetro posicional", pos: bottom }
  - { line: 1, match: 'saludo="Hola"', label: "Parámetro por defecto", pos: bottom }
  - { line: 3, match: "return mensaje", label: "Valor de retorno", pos: right }
```

[![Anatomía de una función en Python](img/ks_cs_code_anatomy_funcion.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY29kZV9hbmF0b215CnRpdGxlOiAiQW5hdG9tw61hIGRlIHVuYSBmdW5jacOzbiBlbiBQeXRob24iCmxhbmc6IHB5dGhvbgpzaG93SW5kZW50OiB0cnVlCmNvZGU6IHwKICBkZWYgc2FsdWRhcihub21icmUsIHNhbHVkbz0iSG9sYSIpOgogICAgICBtZW5zYWplID0gZiJ7c2FsdWRvfSwge25vbWJyZX0iCiAgICAgIHJldHVybiBtZW5zYWplCmFubm90YXRpb25zOgogIC0geyBsaW5lOiAxLCBtYXRjaDogImRlZiIsIGxhYmVsOiAiUGFsYWJyYSBjbGF2ZSIsIHBvczogdG9wIH0KICAtIHsgbGluZTogMSwgbWF0Y2g6ICJzYWx1ZGFyIiwgbGFiZWw6ICJOb21icmUgKHNuYWtlX2Nhc2UpIiwgcG9zOiB0b3AgfQogIC0geyBsaW5lOiAxLCBtYXRjaDogIm5vbWJyZSIsIGxhYmVsOiAiUGFyw6FtZXRybyBwb3NpY2lvbmFsIiwgcG9zOiBib3R0b20gfQogIC0geyBsaW5lOiAxLCBtYXRjaDogJ3NhbHVkbz0iSG9sYSInLCBsYWJlbDogIlBhcsOhbWV0cm8gcG9yIGRlZmVjdG8iLCBwb3M6IGJvdHRvbSB9CiAgLSB7IGxpbmU6IDMsIG1hdGNoOiAicmV0dXJuIG1lbnNhamUiLCBsYWJlbDogIlZhbG9yIGRlIHJldG9ybm8iLCBwb3M6IHJpZ2h0IH0K)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY29kZV9hbmF0b215CnRpdGxlOiAiQW5hdG9tw61hIGRlIHVuYSBmdW5jacOzbiBlbiBQeXRob24iCmxhbmc6IHB5dGhvbgpzaG93SW5kZW50OiB0cnVlCmNvZGU6IHwKICBkZWYgc2FsdWRhcihub21icmUsIHNhbHVkbz0iSG9sYSIpOgogICAgICBtZW5zYWplID0gZiJ7c2FsdWRvfSwge25vbWJyZX0iCiAgICAgIHJldHVybiBtZW5zYWplCmFubm90YXRpb25zOgogIC0geyBsaW5lOiAxLCBtYXRjaDogImRlZiIsIGxhYmVsOiAiUGFsYWJyYSBjbGF2ZSIsIHBvczogdG9wIH0KICAtIHsgbGluZTogMSwgbWF0Y2g6ICJzYWx1ZGFyIiwgbGFiZWw6ICJOb21icmUgKHNuYWtlX2Nhc2UpIiwgcG9zOiB0b3AgfQogIC0geyBsaW5lOiAxLCBtYXRjaDogIm5vbWJyZSIsIGxhYmVsOiAiUGFyw6FtZXRybyBwb3NpY2lvbmFsIiwgcG9zOiBib3R0b20gfQogIC0geyBsaW5lOiAxLCBtYXRjaDogJ3NhbHVkbz0iSG9sYSInLCBsYWJlbDogIlBhcsOhbWV0cm8gcG9yIGRlZmVjdG8iLCBwb3M6IGJvdHRvbSB9CiAgLSB7IGxpbmU6IDMsIG1hdGNoOiAicmV0dXJuIG1lbnNhamUiLCBsYWJlbDogIlZhbG9yIGRlIHJldG9ybm8iLCBwb3M6IHJpZ2h0IH0K) para explorarlo y modificarlo.

### Regla de la espiral en C

```yaml
type: code_anatomy
variant: c_decl
title: "Regla de la espiral en C"
lang: c
code: "int (*f)(int, int);"
annotations:
  - { line: 1, match: "f", label: "identificador", pos: top }
  - { line: 1, match: "*", label: "puntero a", pos: bottom }
  - { line: 1, match: "(int, int)", label: "función(int, int)", pos: top }
  - { line: 1, match: "int", label: "retorna int", pos: bottom }
```

[![Regla de la espiral en C](img/ks_cs_code_anatomy_c_decl.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY29kZV9hbmF0b215CnZhcmlhbnQ6IGNfZGVjbAp0aXRsZTogIlJlZ2xhIGRlIGxhIGVzcGlyYWwgZW4gQyIKbGFuZzogYwpjb2RlOiAiaW50ICgqZikoaW50LCBpbnQpOyIKYW5ub3RhdGlvbnM6CiAgLSB7IGxpbmU6IDEsIG1hdGNoOiAiZiIsIGxhYmVsOiAiaWRlbnRpZmljYWRvciIsIHBvczogdG9wIH0KICAtIHsgbGluZTogMSwgbWF0Y2g6ICIqIiwgbGFiZWw6ICJwdW50ZXJvIGEiLCBwb3M6IGJvdHRvbSB9CiAgLSB7IGxpbmU6IDEsIG1hdGNoOiAiKGludCwgaW50KSIsIGxhYmVsOiAiZnVuY2nDs24oaW50LCBpbnQpIiwgcG9zOiB0b3AgfQogIC0geyBsaW5lOiAxLCBtYXRjaDogImludCIsIGxhYmVsOiAicmV0b3JuYSBpbnQiLCBwb3M6IGJvdHRvbSB9Cg)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY29kZV9hbmF0b215CnZhcmlhbnQ6IGNfZGVjbAp0aXRsZTogIlJlZ2xhIGRlIGxhIGVzcGlyYWwgZW4gQyIKbGFuZzogYwpjb2RlOiAiaW50ICgqZikoaW50LCBpbnQpOyIKYW5ub3RhdGlvbnM6CiAgLSB7IGxpbmU6IDEsIG1hdGNoOiAiZiIsIGxhYmVsOiAiaWRlbnRpZmljYWRvciIsIHBvczogdG9wIH0KICAtIHsgbGluZTogMSwgbWF0Y2g6ICIqIiwgbGFiZWw6ICJwdW50ZXJvIGEiLCBwb3M6IGJvdHRvbSB9CiAgLSB7IGxpbmU6IDEsIG1hdGNoOiAiKGludCwgaW50KSIsIGxhYmVsOiAiZnVuY2nDs24oaW50LCBpbnQpIiwgcG9zOiB0b3AgfQogIC0geyBsaW5lOiAxLCBtYXRjaDogImludCIsIGxhYmVsOiAicmV0b3JuYSBpbnQiLCBwb3M6IGJvdHRvbSB9Cg) para explorarlo y modificarlo.

## Ver también

[`expr_eval`](expr_eval.md), [`func_box`](func_box.md), [`sequence_op`](sequence_op.md), [`format_grid`](format_grid.md), [`exception_flow`](exception_flow.md)
