[Manual](../../README.md) › [Estructuras de datos y algoritmos](../README.md) › [OOP, JVM y estructuras avanzadas](README.md)

# Conjuntos disjuntos (Union-Find) (`disjoint_set`)

Representa un bosque Union-Find a partir del arreglo `parent[]`, dibujando las raíces, las
flechas al padre, los rangos opcionales (`rank`) y el arreglo subyacente. Con `snapshots`
muestra el antes y después de una compresión de caminos.

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `disjoint_set` | Obligatorio. |
| `parent` | lista |  | Lista de índices padre (un nodo es raíz si `parent[i] == i`). |
| `rank` | lista |  | Lista opcional de rangos por nodo. |
| `snapshots` | lista |  | Lista de instantes `{label, parent, rank}` para comparar antes y después. |
| `blank` | sí/no |  | Oculta los valores del arreglo `parent[]` y los nodos. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blank`.

## Ejemplos

### Union-Find con compresión de caminos

```yaml
type: disjoint_set
title: "Union-Find con compresión de caminos"
snapshots:
  - { label: "Antes de find(3)", parent: [0, 0, 1, 2], rank: [2, 1, 0, 0] }
  - { label: "Después de find(3)", parent: [0, 0, 0, 0], rank: [2, 0, 0, 0] }
```

[![Union-Find con compresión de caminos](img/ks_cs_disjoint_set_compresion.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZGlzam9pbnRfc2V0CnRpdGxlOiAiVW5pb24tRmluZCBjb24gY29tcHJlc2nDs24gZGUgY2FtaW5vcyIKc25hcHNob3RzOgogIC0geyBsYWJlbDogIkFudGVzIGRlIGZpbmQoMykiLCBwYXJlbnQ6IFswLCAwLCAxLCAyXSwgcmFuazogWzIsIDEsIDAsIDBdIH0KICAtIHsgbGFiZWw6ICJEZXNwdcOpcyBkZSBmaW5kKDMpIiwgcGFyZW50OiBbMCwgMCwgMCwgMF0sIHJhbms6IFsyLCAwLCAwLCAwXSB9Cg)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZGlzam9pbnRfc2V0CnRpdGxlOiAiVW5pb24tRmluZCBjb24gY29tcHJlc2nDs24gZGUgY2FtaW5vcyIKc25hcHNob3RzOgogIC0geyBsYWJlbDogIkFudGVzIGRlIGZpbmQoMykiLCBwYXJlbnQ6IFswLCAwLCAxLCAyXSwgcmFuazogWzIsIDEsIDAsIDBdIH0KICAtIHsgbGFiZWw6ICJEZXNwdcOpcyBkZSBmaW5kKDMpIiwgcGFyZW50OiBbMCwgMCwgMCwgMF0sIHJhbms6IFsyLCAwLCAwLCAwXSB9Cg) para explorarlo y modificarlo.

## Ver también

[`generics_variance`](generics_variance.md), [`vtable`](vtable.md), [`graph`](graph.md), [`trie`](trie.md), [`io_pipeline`](io_pipeline.md), [`flame_graph`](flame_graph.md)
