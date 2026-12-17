[Manual](../../README.md) › [Estructuras de datos y algoritmos](../README.md) › [OOP, JVM y estructuras avanzadas](README.md)

# Grafo genérico (`graph`)

Dibuja un grafo genérico con disposición circular automática (o coordenadas explícitas `x, y`),
pesos opcionales y estados visuales para algoritmos (`unvisited`, `frontier`, `visited`,
`tree`, `cycle`).

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `graph` | Obligatorio. |
| `directed` | sí/no |  | Si es `true`, las aristas llevan flechas dirigidas. |
| `nodes` | lista |  | Lista de nodos (nombres u objetos `{id, state, x, y}`). |
| `edges` | lista |  | Lista de aristas (`"A-B:4"`, `"A->B:4"` u objetos `{from, to, weight, state, directed}`). |
| `blank` | sí/no |  | Oculta las etiquetas de los nodos. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blank`.

## Ejemplos

### Recorrido BFS en grafo ponderado

```yaml
type: graph
title: "Recorrido BFS en grafo ponderado"
directed: true
nodes:
  - { id: A, state: visited }
  - { id: B, state: visited }
  - { id: C, state: frontier }
  - { id: D, state: unvisited }
edges:
  - { from: A, to: B, weight: 4, state: tree }
  - { from: A, to: C, weight: 2, state: tree }
  - { from: B, to: D, weight: 5 }
  - { from: C, to: D, weight: 1 }
```

[![Recorrido BFS en grafo ponderado](img/ks_cs_graph_bfs.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZ3JhcGgKdGl0bGU6ICJSZWNvcnJpZG8gQkZTIGVuIGdyYWZvIHBvbmRlcmFkbyIKZGlyZWN0ZWQ6IHRydWUKbm9kZXM6CiAgLSB7IGlkOiBBLCBzdGF0ZTogdmlzaXRlZCB9CiAgLSB7IGlkOiBCLCBzdGF0ZTogdmlzaXRlZCB9CiAgLSB7IGlkOiBDLCBzdGF0ZTogZnJvbnRpZXIgfQogIC0geyBpZDogRCwgc3RhdGU6IHVudmlzaXRlZCB9CmVkZ2VzOgogIC0geyBmcm9tOiBBLCB0bzogQiwgd2VpZ2h0OiA0LCBzdGF0ZTogdHJlZSB9CiAgLSB7IGZyb206IEEsIHRvOiBDLCB3ZWlnaHQ6IDIsIHN0YXRlOiB0cmVlIH0KICAtIHsgZnJvbTogQiwgdG86IEQsIHdlaWdodDogNSB9CiAgLSB7IGZyb206IEMsIHRvOiBELCB3ZWlnaHQ6IDEgfQo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZ3JhcGgKdGl0bGU6ICJSZWNvcnJpZG8gQkZTIGVuIGdyYWZvIHBvbmRlcmFkbyIKZGlyZWN0ZWQ6IHRydWUKbm9kZXM6CiAgLSB7IGlkOiBBLCBzdGF0ZTogdmlzaXRlZCB9CiAgLSB7IGlkOiBCLCBzdGF0ZTogdmlzaXRlZCB9CiAgLSB7IGlkOiBDLCBzdGF0ZTogZnJvbnRpZXIgfQogIC0geyBpZDogRCwgc3RhdGU6IHVudmlzaXRlZCB9CmVkZ2VzOgogIC0geyBmcm9tOiBBLCB0bzogQiwgd2VpZ2h0OiA0LCBzdGF0ZTogdHJlZSB9CiAgLSB7IGZyb206IEEsIHRvOiBDLCB3ZWlnaHQ6IDIsIHN0YXRlOiB0cmVlIH0KICAtIHsgZnJvbTogQiwgdG86IEQsIHdlaWdodDogNSB9CiAgLSB7IGZyb206IEMsIHRvOiBELCB3ZWlnaHQ6IDEgfQo) para explorarlo y modificarlo.

## Ver también

[`generics_variance`](generics_variance.md), [`vtable`](vtable.md), [`trie`](trie.md), [`disjoint_set`](disjoint_set.md), [`io_pipeline`](io_pipeline.md), [`flame_graph`](flame_graph.md)
