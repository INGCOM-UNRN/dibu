[Manual](../../README.md) › [Estructuras de datos y algoritmos](../README.md) › [Sistemas, memoria y concurrencia en C](README.md)

# Operaciones bit a bit (`bitwise_op`)

Alinea operandos en binario bit por bit con el resultado calculado automáticamente (en binario
y hexadecimal). Soporta desplazamientos lógicos y aritméticos (`variant: shift`) y mapas de
banderas nombradas por posición de bit (`variant: bitmask`).

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `bitwise_op` | Obligatorio. |
| `variant` | texto | `binary_op`, `shift`, `bitmask` · por defecto `binary_op` | `binary_op` (por omisión), `shift` o `bitmask`. |
| `bits` | número | por defecto `8` | Cantidad de bits (4 a 32; por omisión 8). |
| `op` | texto | `&`, `|`, `^`, `~`, `<<`, `>>` | Operador: `&`, `\|`, `^`, `~`, `<<` o `>>`. |
| `operands` | lista |  | Lista de operandos `{label, value, highlight, note}` (`value` acepta `0b…`, `0x…` o decimal). |
| `result` | objeto |  | Resultado opcional `{label, value, hex, note}` (se calcula automáticamente si se omite). |
| `amount` | número |  | En `shift`, cantidad de posiciones a desplazar. |
| `arithmetic` | sí/no |  | En `shift` con `>>`, conserva el bit de signo (desplazamiento aritmético). |
| `shift` |  |  | Objeto opcional `{amount, arithmetic}` como alternativa a los campos planos. |
| `flags` | lista |  | En `bitmask`, lista de banderas `{bit, name, set}`. |
| `blank` | sí/no |  | Deja en blanco los bits del resultado. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blank`.

## Ejemplos

### Activación de flags de error con máscara (OR)

```yaml
type: bitwise_op
title: "Activación de flags de error con máscara (OR)"
variant: binary_op
bits: 8
op: "|"
operands:
  - { label: estado, value: "0b00000101", note: "ERR_IO | ERR_EOF" }
  - { label: mascara, value: "0b00010000", highlight: [4], note: "ERR_PERM (1 << 4)" }
result: { label: nuevo, value: "0b00010101", hex: "0x15" }
```

[![Activación de flags de error con máscara (OR)](img/ks_cs_bitwise_op_or.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogYml0d2lzZV9vcAp0aXRsZTogIkFjdGl2YWNpw7NuIGRlIGZsYWdzIGRlIGVycm9yIGNvbiBtw6FzY2FyYSAoT1IpIgp2YXJpYW50OiBiaW5hcnlfb3AKYml0czogOApvcDogInwiCm9wZXJhbmRzOgogIC0geyBsYWJlbDogZXN0YWRvLCB2YWx1ZTogIjBiMDAwMDAxMDEiLCBub3RlOiAiRVJSX0lPIHwgRVJSX0VPRiIgfQogIC0geyBsYWJlbDogbWFzY2FyYSwgdmFsdWU6ICIwYjAwMDEwMDAwIiwgaGlnaGxpZ2h0OiBbNF0sIG5vdGU6ICJFUlJfUEVSTSAoMSA8PCA0KSIgfQpyZXN1bHQ6IHsgbGFiZWw6IG51ZXZvLCB2YWx1ZTogIjBiMDAwMTAxMDEiLCBoZXg6ICIweDE1IiB9Cg)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogYml0d2lzZV9vcAp0aXRsZTogIkFjdGl2YWNpw7NuIGRlIGZsYWdzIGRlIGVycm9yIGNvbiBtw6FzY2FyYSAoT1IpIgp2YXJpYW50OiBiaW5hcnlfb3AKYml0czogOApvcDogInwiCm9wZXJhbmRzOgogIC0geyBsYWJlbDogZXN0YWRvLCB2YWx1ZTogIjBiMDAwMDAxMDEiLCBub3RlOiAiRVJSX0lPIHwgRVJSX0VPRiIgfQogIC0geyBsYWJlbDogbWFzY2FyYSwgdmFsdWU6ICIwYjAwMDEwMDAwIiwgaGlnaGxpZ2h0OiBbNF0sIG5vdGU6ICJFUlJfUEVSTSAoMSA8PCA0KSIgfQpyZXN1bHQ6IHsgbGFiZWw6IG51ZXZvLCB2YWx1ZTogIjBiMDAwMTAxMDEiLCBoZXg6ICIweDE1IiB9Cg) para explorarlo y modificarlo.

## Ver también

[`memory_map`](memory_map.md), [`heap_allocator`](heap_allocator.md), [`stream_io`](stream_io.md), [`contract_box`](contract_box.md), [`concurrency_timeline`](concurrency_timeline.md)
