[Manual](../../README.md) › [Estructuras de datos y algoritmos](../README.md) › [Sistemas, memoria y concurrencia en C](README.md)

# Asignador del heap (`heap_allocator`)

Representa una franja física contigua de bloques del heap con su cabecera de metadatos
(`size|flag`), estado (`free`, `allocated`, `corrupted`), fusión de bloques libres
(`variant: coalesce` con `steps`) y escritura fuera de límites (`variant: overflow`).

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `heap_allocator` | Obligatorio. |
| `variant` | texto | `blocks`, `coalesce`, `overflow` · por defecto `blocks` | `blocks` (por omisión), `coalesce` u `overflow`. |
| `blocks` | lista |  | Lista de bloques `{id, size, state, header, label, mergedFrom}`. |
| `steps` | lista |  | Lista de estados `{label, blocks}` para mostrar antes y después (coalescing). |
| `overflow` | objeto |  | En `variant: overflow`, `{label}` dibuja la invasión roja sobre bloques vecinos. |
| `blank` | sí/no |  | Deja en blanco cabeceras y contenido de los bloques. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blank`.

## Ejemplos

### Coalescing de bloques libres adyacentes

```yaml
type: heap_allocator
title: "Coalescing de bloques libres adyacentes"
variant: coalesce
steps:
  - label: "Antes de free(B)"
    blocks:
      - { id: A, size: 32, state: free, header: "32|0" }
      - { id: B, size: 64, state: allocated, header: "64|1", label: "bloque a liberar" }
      - { id: C, size: 32, state: free, header: "32|0" }
  - label: "Después de free(B) + coalescing"
    blocks:
      - { id: ABC, size: 128, state: free, header: "128|0", mergedFrom: [A, B, C] }
```

[![Coalescing de bloques libres adyacentes](img/ks_cs_heap_allocator_coalesce.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogaGVhcF9hbGxvY2F0b3IKdGl0bGU6ICJDb2FsZXNjaW5nIGRlIGJsb3F1ZXMgbGlicmVzIGFkeWFjZW50ZXMiCnZhcmlhbnQ6IGNvYWxlc2NlCnN0ZXBzOgogIC0gbGFiZWw6ICJBbnRlcyBkZSBmcmVlKEIpIgogICAgYmxvY2tzOgogICAgICAtIHsgaWQ6IEEsIHNpemU6IDMyLCBzdGF0ZTogZnJlZSwgaGVhZGVyOiAiMzJ8MCIgfQogICAgICAtIHsgaWQ6IEIsIHNpemU6IDY0LCBzdGF0ZTogYWxsb2NhdGVkLCBoZWFkZXI6ICI2NHwxIiwgbGFiZWw6ICJibG9xdWUgYSBsaWJlcmFyIiB9CiAgICAgIC0geyBpZDogQywgc2l6ZTogMzIsIHN0YXRlOiBmcmVlLCBoZWFkZXI6ICIzMnwwIiB9CiAgLSBsYWJlbDogIkRlc3B1w6lzIGRlIGZyZWUoQikgKyBjb2FsZXNjaW5nIgogICAgYmxvY2tzOgogICAgICAtIHsgaWQ6IEFCQywgc2l6ZTogMTI4LCBzdGF0ZTogZnJlZSwgaGVhZGVyOiAiMTI4fDAiLCBtZXJnZWRGcm9tOiBbQSwgQiwgQ10gfQo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogaGVhcF9hbGxvY2F0b3IKdGl0bGU6ICJDb2FsZXNjaW5nIGRlIGJsb3F1ZXMgbGlicmVzIGFkeWFjZW50ZXMiCnZhcmlhbnQ6IGNvYWxlc2NlCnN0ZXBzOgogIC0gbGFiZWw6ICJBbnRlcyBkZSBmcmVlKEIpIgogICAgYmxvY2tzOgogICAgICAtIHsgaWQ6IEEsIHNpemU6IDMyLCBzdGF0ZTogZnJlZSwgaGVhZGVyOiAiMzJ8MCIgfQogICAgICAtIHsgaWQ6IEIsIHNpemU6IDY0LCBzdGF0ZTogYWxsb2NhdGVkLCBoZWFkZXI6ICI2NHwxIiwgbGFiZWw6ICJibG9xdWUgYSBsaWJlcmFyIiB9CiAgICAgIC0geyBpZDogQywgc2l6ZTogMzIsIHN0YXRlOiBmcmVlLCBoZWFkZXI6ICIzMnwwIiB9CiAgLSBsYWJlbDogIkRlc3B1w6lzIGRlIGZyZWUoQikgKyBjb2FsZXNjaW5nIgogICAgYmxvY2tzOgogICAgICAtIHsgaWQ6IEFCQywgc2l6ZTogMTI4LCBzdGF0ZTogZnJlZSwgaGVhZGVyOiAiMTI4fDAiLCBtZXJnZWRGcm9tOiBbQSwgQiwgQ10gfQo) para explorarlo y modificarlo.

## Ver también

[`memory_map`](memory_map.md), [`bitwise_op`](bitwise_op.md), [`stream_io`](stream_io.md), [`contract_box`](contract_box.md), [`concurrency_timeline`](concurrency_timeline.md)
