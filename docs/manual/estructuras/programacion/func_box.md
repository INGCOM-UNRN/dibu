[Manual](../../README.md) › [Estructuras de datos y algoritmos](../README.md) › [Programación introductoria](README.md)

# Función como caja negra (`func_box`)

Representa una función como una caja negra con argumentos entrando por la izquierda, el valor
de retorno saliendo por la derecha (con flecha punteada cuando `style: implicit`) y efectos
secundarios hacia abajo (por ejemplo salida a consola con `print()`).

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `func_box` | Obligatorio. |
| `name` | texto |  | Nombre o firma de la función dentro de la caja. |
| `body` | texto |  | Línea breve opcional que resume el proceso interno. |
| `inputs` | lista |  | Lista de entradas `{name, value, type}` (o valores simples). |
| `output` | objeto |  | Salida `{value, type, style, label}` (`style`: `explicit`, `implicit` o `none`). |
| `sideEffects` | lista |  | Lista de efectos secundarios `{target, label}` dibujados hacia abajo. |
| `blank` | sí/no |  | Deja en blanco la salida y los efectos secundarios. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blank`.

## Ejemplos

### print() vs return implícito None

```yaml
type: func_box
title: "print() vs return implícito None"
name: "sumar_mal(a, b)"
inputs:
  - { name: a, value: "3" }
  - { name: b, value: "5" }
sideEffects:
  - { target: consola, label: "print(8)" }
output: { value: "None", style: implicit }
```

[![print() vs return implícito None](img/ks_cs_func_box_print_vs_return.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZnVuY19ib3gKdGl0bGU6ICJwcmludCgpIHZzIHJldHVybiBpbXBsw61jaXRvIE5vbmUiCm5hbWU6ICJzdW1hcl9tYWwoYSwgYikiCmlucHV0czoKICAtIHsgbmFtZTogYSwgdmFsdWU6ICIzIiB9CiAgLSB7IG5hbWU6IGIsIHZhbHVlOiAiNSIgfQpzaWRlRWZmZWN0czoKICAtIHsgdGFyZ2V0OiBjb25zb2xhLCBsYWJlbDogInByaW50KDgpIiB9Cm91dHB1dDogeyB2YWx1ZTogIk5vbmUiLCBzdHlsZTogaW1wbGljaXQgfQo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZnVuY19ib3gKdGl0bGU6ICJwcmludCgpIHZzIHJldHVybiBpbXBsw61jaXRvIE5vbmUiCm5hbWU6ICJzdW1hcl9tYWwoYSwgYikiCmlucHV0czoKICAtIHsgbmFtZTogYSwgdmFsdWU6ICIzIiB9CiAgLSB7IG5hbWU6IGIsIHZhbHVlOiAiNSIgfQpzaWRlRWZmZWN0czoKICAtIHsgdGFyZ2V0OiBjb25zb2xhLCBsYWJlbDogInByaW50KDgpIiB9Cm91dHB1dDogeyB2YWx1ZTogIk5vbmUiLCBzdHlsZTogaW1wbGljaXQgfQo) para explorarlo y modificarlo.

## Ver también

[`code_anatomy`](code_anatomy.md), [`expr_eval`](expr_eval.md), [`sequence_op`](sequence_op.md), [`format_grid`](format_grid.md), [`exception_flow`](exception_flow.md)
