[Manual](../../README.md) › [Estructuras de datos y algoritmos](../README.md) › [Programación introductoria](README.md)

# Evaluación de expresiones (`expr_eval`)

Muestra cómo se reduce una expresión paso a paso: en cada paso subraya la subexpresión de
mayor precedencia, dibuja la flecha hacia el valor intermedio, indica la regla aplicada y
opcionalmente muestra los tipos (`showTypes: true`) o ramas omitidas por cortocircuito.

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `expr_eval` | Obligatorio. |
| `expr` | texto |  | La expresión inicial. |
| `steps` | lista |  | Lista de pasos `{sub, result, rule, type, skipped, blank}` (hasta 12). |
| `showTypes` | sí/no |  | Muestra insignias de tipo (`int`, `float`, `bool`, `str`, etc.) en cada paso y en el resultado final. |
| `blank` | sí/no |  | Deja en blanco las reducciones intermedias y el resultado final. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blank`.

## Ejemplos

### Orden de precedencia aritmética

```yaml
type: expr_eval
title: "Orden de precedencia aritmética"
expr: "2 + 3 * 4 ** 2"
showTypes: true
steps:
  - { sub: "4 ** 2", result: "16", rule: "1. Potencia (**)" }
  - { sub: "3 * 16", result: "48", rule: "2. Multiplicación (*)" }
  - { sub: "2 + 48", result: "50", rule: "3. Suma (+)" }
```

[![Orden de precedencia aritmética](img/ks_cs_expr_eval_precedencia.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZXhwcl9ldmFsCnRpdGxlOiAiT3JkZW4gZGUgcHJlY2VkZW5jaWEgYXJpdG3DqXRpY2EiCmV4cHI6ICIyICsgMyAqIDQgKiogMiIKc2hvd1R5cGVzOiB0cnVlCnN0ZXBzOgogIC0geyBzdWI6ICI0ICoqIDIiLCByZXN1bHQ6ICIxNiIsIHJ1bGU6ICIxLiBQb3RlbmNpYSAoKiopIiB9CiAgLSB7IHN1YjogIjMgKiAxNiIsIHJlc3VsdDogIjQ4IiwgcnVsZTogIjIuIE11bHRpcGxpY2FjacOzbiAoKikiIH0KICAtIHsgc3ViOiAiMiArIDQ4IiwgcmVzdWx0OiAiNTAiLCBydWxlOiAiMy4gU3VtYSAoKykiIH0K)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZXhwcl9ldmFsCnRpdGxlOiAiT3JkZW4gZGUgcHJlY2VkZW5jaWEgYXJpdG3DqXRpY2EiCmV4cHI6ICIyICsgMyAqIDQgKiogMiIKc2hvd1R5cGVzOiB0cnVlCnN0ZXBzOgogIC0geyBzdWI6ICI0ICoqIDIiLCByZXN1bHQ6ICIxNiIsIHJ1bGU6ICIxLiBQb3RlbmNpYSAoKiopIiB9CiAgLSB7IHN1YjogIjMgKiAxNiIsIHJlc3VsdDogIjQ4IiwgcnVsZTogIjIuIE11bHRpcGxpY2FjacOzbiAoKikiIH0KICAtIHsgc3ViOiAiMiArIDQ4IiwgcmVzdWx0OiAiNTAiLCBydWxlOiAiMy4gU3VtYSAoKykiIH0K) para explorarlo y modificarlo.

## Ver también

[`code_anatomy`](code_anatomy.md), [`func_box`](func_box.md), [`sequence_op`](sequence_op.md), [`format_grid`](format_grid.md), [`exception_flow`](exception_flow.md)
