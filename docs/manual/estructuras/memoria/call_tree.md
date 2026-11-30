[Manual](../../README.md) › [Estructuras de datos y algoritmos](../README.md) › [Memoria, tipos y recursión](README.md)

# Árbol de llamadas (`call_tree`)

Dibuja el árbol de llamadas de una función recursiva con lo que devuelve cada una. Sirve para
seguir la ejecución (`showOrder` numera el orden), para mostrar subproblemas repetidos
(`highlight`) y para resolver una recurrencia sumando el costo de cada nivel. Con `values`, cada
nodo es un pequeño arreglo; con `layout: split_merge`, debajo de la división va la fase de
fusión, de las hojas al arreglo ordenado.

## Qué calcula

- En `split_merge`, la fusión de cada nodo que no trae `merged`: los resultados de sus hijos, ordenados (como números si todos lo son). Una hoja se fusiona tal cual.
- En el árbol, `merged` se escribe como lo que devuelve la llamada; si alguna lo trae, cada hoja (el caso base) devuelve su propio arreglo.

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `call_tree` | Obligatorio. |
| `root` | objeto |  | La llamada inicial: `call`, `returns`, `children` (las llamadas que hace) y `blank`; además `values` (el subarreglo de la llamada, como una fila de celdas; con él, `call` es opcional) y `merged` (el resultado de la fusión). Hasta 40 llamadas y 16 valores por nodo. |
| `layout` | texto |  | `tree` (por omisión) o `split_merge`: divide y vencerás, con la división hacia abajo y, debajo, la fusión como un árbol espejado. Cada nodo necesita `values`. |
| `blankMerged` | sí/no |  | En `split_merge`, deja en blanco los resultados de la fusión. |
| `showOrder` | sí/no |  | Numera las llamadas en el orden en que se hacen. |
| `highlight` | lista |  | Llamadas resaltadas, por su texto (por ejemplo `["fib(1)"]`). |
| `levelCosts` | lista |  | El costo de cada nivel, al costado. |
| `total` | texto |  | El costo total, debajo. |
| `blankReturns` | sí/no |  | Deja en blanco lo que devuelve cada llamada. |
| `blankCalls` | sí/no |  | Deja en blanco las llamadas. |
| `blankLevelCosts` | sí/no |  | Deja en blanco los costos por nivel. |
| `blankTotal` | sí/no |  | Deja en blanco el total. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blankMerged`, `blankReturns`, `blankCalls`, `blankLevelCosts`, `blankTotal`.

## Ejemplos

### Árbol de llamadas fib(3)

```yaml
type: call_tree
title: Árbol de llamadas fib(3)
showOrder: true
levelCosts: ["1", "2", "2"]
total: "2^n"
root:
  call: "fib(3)"
  returns: 2
  children:
    - call: "fib(2)"
      returns: 1
      children:
        - {call: "fib(1)", returns: 1}
        - {call: "fib(0)", returns: 0}
    - {call: "fib(1)", returns: 1}
```

[![Árbol de llamadas fib(3)](img/ks_cs_call_tree_fib3_costos.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY2FsbF90cmVlCnRpdGxlOiDDgXJib2wgZGUgbGxhbWFkYXMgZmliKDMpCnNob3dPcmRlcjogdHJ1ZQpsZXZlbENvc3RzOiBbIjEiLCAiMiIsICIyIl0KdG90YWw6ICIyXm4iCnJvb3Q6CiAgY2FsbDogImZpYigzKSIKICByZXR1cm5zOiAyCiAgY2hpbGRyZW46CiAgICAtIGNhbGw6ICJmaWIoMikiCiAgICAgIHJldHVybnM6IDEKICAgICAgY2hpbGRyZW46CiAgICAgICAgLSB7Y2FsbDogImZpYigxKSIsIHJldHVybnM6IDF9CiAgICAgICAgLSB7Y2FsbDogImZpYigwKSIsIHJldHVybnM6IDB9CiAgICAtIHtjYWxsOiAiZmliKDEpIiwgcmV0dXJuczogMX0K)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY2FsbF90cmVlCnRpdGxlOiDDgXJib2wgZGUgbGxhbWFkYXMgZmliKDMpCnNob3dPcmRlcjogdHJ1ZQpsZXZlbENvc3RzOiBbIjEiLCAiMiIsICIyIl0KdG90YWw6ICIyXm4iCnJvb3Q6CiAgY2FsbDogImZpYigzKSIKICByZXR1cm5zOiAyCiAgY2hpbGRyZW46CiAgICAtIGNhbGw6ICJmaWIoMikiCiAgICAgIHJldHVybnM6IDEKICAgICAgY2hpbGRyZW46CiAgICAgICAgLSB7Y2FsbDogImZpYigxKSIsIHJldHVybnM6IDF9CiAgICAgICAgLSB7Y2FsbDogImZpYigwKSIsIHJldHVybnM6IDB9CiAgICAtIHtjYWxsOiAiZmliKDEpIiwgcmV0dXJuczogMX0K) para explorarlo y modificarlo.

### Árbol de llamadas (retornos en blanco)

```yaml
type: call_tree
title: Árbol de llamadas (retornos en blanco)
blankReturns: true
blankLevelCosts: true
levelCosts: ["n", "2n"]
total: "n^2"
root:
  call: "f(2)"
  returns: 2
  children:
    - {call: "f(1)", returns: 1}
    - {call: "f(0)", returns: 0}
inkSaver: false
```

[![Árbol de llamadas (retornos en blanco)](img/ks_cs_call_tree_blank.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY2FsbF90cmVlCnRpdGxlOiDDgXJib2wgZGUgbGxhbWFkYXMgKHJldG9ybm9zIGVuIGJsYW5jbykKYmxhbmtSZXR1cm5zOiB0cnVlCmJsYW5rTGV2ZWxDb3N0czogdHJ1ZQpsZXZlbENvc3RzOiBbIm4iLCAiMm4iXQp0b3RhbDogIm5eMiIKcm9vdDoKICBjYWxsOiAiZigyKSIKICByZXR1cm5zOiAyCiAgY2hpbGRyZW46CiAgICAtIHtjYWxsOiAiZigxKSIsIHJldHVybnM6IDF9CiAgICAtIHtjYWxsOiAiZigwKSIsIHJldHVybnM6IDB9Cmlua1NhdmVyOiBmYWxzZQo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY2FsbF90cmVlCnRpdGxlOiDDgXJib2wgZGUgbGxhbWFkYXMgKHJldG9ybm9zIGVuIGJsYW5jbykKYmxhbmtSZXR1cm5zOiB0cnVlCmJsYW5rTGV2ZWxDb3N0czogdHJ1ZQpsZXZlbENvc3RzOiBbIm4iLCAiMm4iXQp0b3RhbDogIm5eMiIKcm9vdDoKICBjYWxsOiAiZigyKSIKICByZXR1cm5zOiAyCiAgY2hpbGRyZW46CiAgICAtIHtjYWxsOiAiZigxKSIsIHJldHVybnM6IDF9CiAgICAtIHtjYWxsOiAiZigwKSIsIHJldHVybnM6IDB9Cmlua1NhdmVyOiBmYWxzZQo) para explorarlo y modificarlo.

### Merge sort: dividir y combinar

```yaml
type: call_tree
title: "Merge sort: dividir y combinar"
layout: split_merge
root:
  call: "ms(0, 3)"
  values: [38, 27, 43, 3]
  children:
    - {call: "ms(0, 1)", values: [38, 27], children: [{values: [38]}, {values: [27]}]}
    - {call: "ms(2, 3)", values: [43, 3], merged: [3, 43], children: [{values: [43]}, {values: [3]}]}
```

[![Merge sort: dividir y combinar](img/ks_cs_call_tree_split_merge.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY2FsbF90cmVlCnRpdGxlOiAiTWVyZ2Ugc29ydDogZGl2aWRpciB5IGNvbWJpbmFyIgpsYXlvdXQ6IHNwbGl0X21lcmdlCnJvb3Q6CiAgY2FsbDogIm1zKDAsIDMpIgogIHZhbHVlczogWzM4LCAyNywgNDMsIDNdCiAgY2hpbGRyZW46CiAgICAtIHtjYWxsOiAibXMoMCwgMSkiLCB2YWx1ZXM6IFszOCwgMjddLCBjaGlsZHJlbjogW3t2YWx1ZXM6IFszOF19LCB7dmFsdWVzOiBbMjddfV19CiAgICAtIHtjYWxsOiAibXMoMiwgMykiLCB2YWx1ZXM6IFs0MywgM10sIG1lcmdlZDogWzMsIDQzXSwgY2hpbGRyZW46IFt7dmFsdWVzOiBbNDNdfSwge3ZhbHVlczogWzNdfV19Cg)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY2FsbF90cmVlCnRpdGxlOiAiTWVyZ2Ugc29ydDogZGl2aWRpciB5IGNvbWJpbmFyIgpsYXlvdXQ6IHNwbGl0X21lcmdlCnJvb3Q6CiAgY2FsbDogIm1zKDAsIDMpIgogIHZhbHVlczogWzM4LCAyNywgNDMsIDNdCiAgY2hpbGRyZW46CiAgICAtIHtjYWxsOiAibXMoMCwgMSkiLCB2YWx1ZXM6IFszOCwgMjddLCBjaGlsZHJlbjogW3t2YWx1ZXM6IFszOF19LCB7dmFsdWVzOiBbMjddfV19CiAgICAtIHtjYWxsOiAibXMoMiwgMykiLCB2YWx1ZXM6IFs0MywgM10sIG1lcmdlZDogWzMsIDQzXSwgY2hpbGRyZW46IFt7dmFsdWVzOiBbNDNdfSwge3ZhbHVlczogWzNdfV19Cg) para explorarlo y modificarlo.

### Traza de mergeSort con [5, 2, 7]

```yaml
type: call_tree
title: "Traza de mergeSort con [5, 2, 7]"
showOrder: true
root:
  call: "mergeSort(0, 2)"
  values: [5, 2, 7]
  merged: [2, 5, 7]
  children:
    - {call: "mergeSort(0, 1)", values: [5, 2], merged: [2, 5], children: [{call: "mergeSort(0, 0)", values: [5]}, {call: "mergeSort(1, 1)", values: [2]}]}
    - {call: "mergeSort(2, 2)", values: [7]}
```

[![Traza de mergeSort con [5, 2, 7]](img/ks_cs_call_tree_arreglos.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY2FsbF90cmVlCnRpdGxlOiAiVHJhemEgZGUgbWVyZ2VTb3J0IGNvbiBbNSwgMiwgN10iCnNob3dPcmRlcjogdHJ1ZQpyb290OgogIGNhbGw6ICJtZXJnZVNvcnQoMCwgMikiCiAgdmFsdWVzOiBbNSwgMiwgN10KICBtZXJnZWQ6IFsyLCA1LCA3XQogIGNoaWxkcmVuOgogICAgLSB7Y2FsbDogIm1lcmdlU29ydCgwLCAxKSIsIHZhbHVlczogWzUsIDJdLCBtZXJnZWQ6IFsyLCA1XSwgY2hpbGRyZW46IFt7Y2FsbDogIm1lcmdlU29ydCgwLCAwKSIsIHZhbHVlczogWzVdfSwge2NhbGw6ICJtZXJnZVNvcnQoMSwgMSkiLCB2YWx1ZXM6IFsyXX1dfQogICAgLSB7Y2FsbDogIm1lcmdlU29ydCgyLCAyKSIsIHZhbHVlczogWzddfQo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY2FsbF90cmVlCnRpdGxlOiAiVHJhemEgZGUgbWVyZ2VTb3J0IGNvbiBbNSwgMiwgN10iCnNob3dPcmRlcjogdHJ1ZQpyb290OgogIGNhbGw6ICJtZXJnZVNvcnQoMCwgMikiCiAgdmFsdWVzOiBbNSwgMiwgN10KICBtZXJnZWQ6IFsyLCA1LCA3XQogIGNoaWxkcmVuOgogICAgLSB7Y2FsbDogIm1lcmdlU29ydCgwLCAxKSIsIHZhbHVlczogWzUsIDJdLCBtZXJnZWQ6IFsyLCA1XSwgY2hpbGRyZW46IFt7Y2FsbDogIm1lcmdlU29ydCgwLCAwKSIsIHZhbHVlczogWzVdfSwge2NhbGw6ICJtZXJnZVNvcnQoMSwgMSkiLCB2YWx1ZXM6IFsyXX1dfQogICAgLSB7Y2FsbDogIm1lcmdlU29ydCgyLCAyKSIsIHZhbHVlczogWzddfQo) para explorarlo y modificarlo.

## Ver también

[`call_stack`](call_stack.md), [`scopes`](scopes.md), [`struct`](struct.md), [`byte_layout`](byte_layout.md), [`object_heap`](object_heap.md), [`adt`](adt.md)
