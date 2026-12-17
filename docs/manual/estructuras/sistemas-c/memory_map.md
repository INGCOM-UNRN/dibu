[Manual](../../README.md) › [Estructuras de datos y algoritmos](../README.md) › [Sistemas, memoria y concurrencia en C](README.md)

# Mapa de segmentos del proceso (`memory_map`)

Dibuja el espacio de direcciones virtuales de un proceso C (`.text`, `.rodata`, `.data`, `.bss`,
`Heap`, espacio libre y `Stack`) con sus direcciones, permisos (`r-x`, `rw-`) y flechas de
crecimiento (`up`/`down`). Con `variant: threads`, agrega pilas privadas y TLS por hilo.

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `memory_map` | Obligatorio. |
| `variant` | texto | `process`, `threads` · por defecto `process` | `process` (por omisión) o `threads`. |
| `direction` | texto | `low_to_high`, `high_to_low` · por defecto `low_to_high` | `low_to_high` (direcciones bajas abajo, por omisión) o `high_to_low`. |
| `segments` | lista |  | Lista de segmentos `{name, addr, perms, grow, note, kind}` (`kind: gap` dibuja espacio libre punteado). |
| `threads` | lista |  | En `variant: threads`, lista de nombres de hilos. |
| `blank` | sí/no |  | Oculta nombres, permisos y notas de los segmentos. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blank`.

## Ejemplos

### Espacio de direcciones virtuales de un proceso C

```yaml
type: memory_map
title: "Espacio de direcciones virtuales de un proceso C"
variant: process
direction: low_to_high
segments:
  - { name: ".text", addr: "0x00400000", perms: "r-x", note: "código máquina" }
  - { name: ".rodata", addr: "0x00600000", perms: "r--", note: "literales" }
  - { name: ".data", addr: "0x00601000", perms: "rw-", note: "globales" }
  - { name: "Heap", perms: "rw-", grow: up, note: "malloc / free" }
  - { name: "Libre", kind: gap }
  - { name: "Stack", addr: "0x7fffffff", perms: "rw-", grow: down, note: "frames locales" }
```

[![Espacio de direcciones virtuales de un proceso C](img/ks_cs_memory_map_proceso.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogbWVtb3J5X21hcAp0aXRsZTogIkVzcGFjaW8gZGUgZGlyZWNjaW9uZXMgdmlydHVhbGVzIGRlIHVuIHByb2Nlc28gQyIKdmFyaWFudDogcHJvY2VzcwpkaXJlY3Rpb246IGxvd190b19oaWdoCnNlZ21lbnRzOgogIC0geyBuYW1lOiAiLnRleHQiLCBhZGRyOiAiMHgwMDQwMDAwMCIsIHBlcm1zOiAici14Iiwgbm90ZTogImPDs2RpZ28gbcOhcXVpbmEiIH0KICAtIHsgbmFtZTogIi5yb2RhdGEiLCBhZGRyOiAiMHgwMDYwMDAwMCIsIHBlcm1zOiAici0tIiwgbm90ZTogImxpdGVyYWxlcyIgfQogIC0geyBuYW1lOiAiLmRhdGEiLCBhZGRyOiAiMHgwMDYwMTAwMCIsIHBlcm1zOiAicnctIiwgbm90ZTogImdsb2JhbGVzIiB9CiAgLSB7IG5hbWU6ICJIZWFwIiwgcGVybXM6ICJydy0iLCBncm93OiB1cCwgbm90ZTogIm1hbGxvYyAvIGZyZWUiIH0KICAtIHsgbmFtZTogIkxpYnJlIiwga2luZDogZ2FwIH0KICAtIHsgbmFtZTogIlN0YWNrIiwgYWRkcjogIjB4N2ZmZmZmZmYiLCBwZXJtczogInJ3LSIsIGdyb3c6IGRvd24sIG5vdGU6ICJmcmFtZXMgbG9jYWxlcyIgfQo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogbWVtb3J5X21hcAp0aXRsZTogIkVzcGFjaW8gZGUgZGlyZWNjaW9uZXMgdmlydHVhbGVzIGRlIHVuIHByb2Nlc28gQyIKdmFyaWFudDogcHJvY2VzcwpkaXJlY3Rpb246IGxvd190b19oaWdoCnNlZ21lbnRzOgogIC0geyBuYW1lOiAiLnRleHQiLCBhZGRyOiAiMHgwMDQwMDAwMCIsIHBlcm1zOiAici14Iiwgbm90ZTogImPDs2RpZ28gbcOhcXVpbmEiIH0KICAtIHsgbmFtZTogIi5yb2RhdGEiLCBhZGRyOiAiMHgwMDYwMDAwMCIsIHBlcm1zOiAici0tIiwgbm90ZTogImxpdGVyYWxlcyIgfQogIC0geyBuYW1lOiAiLmRhdGEiLCBhZGRyOiAiMHgwMDYwMTAwMCIsIHBlcm1zOiAicnctIiwgbm90ZTogImdsb2JhbGVzIiB9CiAgLSB7IG5hbWU6ICJIZWFwIiwgcGVybXM6ICJydy0iLCBncm93OiB1cCwgbm90ZTogIm1hbGxvYyAvIGZyZWUiIH0KICAtIHsgbmFtZTogIkxpYnJlIiwga2luZDogZ2FwIH0KICAtIHsgbmFtZTogIlN0YWNrIiwgYWRkcjogIjB4N2ZmZmZmZmYiLCBwZXJtczogInJ3LSIsIGdyb3c6IGRvd24sIG5vdGU6ICJmcmFtZXMgbG9jYWxlcyIgfQo) para explorarlo y modificarlo.

## Ver también

[`heap_allocator`](heap_allocator.md), [`bitwise_op`](bitwise_op.md), [`stream_io`](stream_io.md), [`contract_box`](contract_box.md), [`concurrency_timeline`](concurrency_timeline.md)
