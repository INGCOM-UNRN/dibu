[Manual](../../README.md) › [Estructuras de datos y algoritmos](../README.md) › [OOP, JVM y estructuras avanzadas](README.md)

# Trie (árbol de prefijos) (`trie`)

Construye automáticamente el árbol de prefijos a partir de `words`, rotulando cada transición
con su carácter y marcando los nodos terminales con doble círculo. Con `highlight` resalta un
prefijo o palabra buscada.

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `trie` | Obligatorio. |
| `words` | lista |  | Lista de palabras insertadas en el trie (hasta 16). |
| `highlight` | texto |  | Prefijo o palabra cuyo camino se resalta. |
| `blank` | sí/no |  | Oculta las letras de las aristas. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blank`.

## Ejemplos

### Trie de prefijos

```yaml
type: trie
title: "Trie de prefijos"
words: [casa, caso, cama, copa]
highlight: casa
```

[![Trie de prefijos](img/ks_cs_trie_palabras.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogdHJpZQp0aXRsZTogIlRyaWUgZGUgcHJlZmlqb3MiCndvcmRzOiBbY2FzYSwgY2FzbywgY2FtYSwgY29wYV0KaGlnaGxpZ2h0OiBjYXNhCg)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogdHJpZQp0aXRsZTogIlRyaWUgZGUgcHJlZmlqb3MiCndvcmRzOiBbY2FzYSwgY2FzbywgY2FtYSwgY29wYV0KaGlnaGxpZ2h0OiBjYXNhCg) para explorarlo y modificarlo.

## Ver también

[`generics_variance`](generics_variance.md), [`vtable`](vtable.md), [`graph`](graph.md), [`disjoint_set`](disjoint_set.md), [`io_pipeline`](io_pipeline.md), [`flame_graph`](flame_graph.md)
