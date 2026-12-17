[Manual](../../README.md) › [Estructuras de datos y algoritmos](../README.md) › [OOP, JVM y estructuras avanzadas](README.md)

# Gráfico de llamas (Flame Graph) (`flame_graph`)

Apila marcos de ejecución desde la base hacia arriba con anchos proporcionales al porcentaje
de muestras de CPU (`pct`), para leer perfiles de `async-profiler` o JFR de forma reproducible.

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `flame_graph` | Obligatorio. |
| `root` | objeto |  | Árbol jerárquico `{name, pct, children}` (profundidad máxima 8). |
| `blank` | sí/no |  | Oculta los porcentajes de los marcos superiores. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blank`.

## Ejemplos

### Perfil de CPU (Flame Graph)

```yaml
type: flame_graph
title: "Perfil de CPU (Flame Graph)"
root:
  name: main
  pct: 100
  children:
    - name: "procesar()"
      pct: 70
      children:
        - { name: "ordenar()", pct: 45 }
        - { name: "filtrar()", pct: 25 }
    - { name: "io()", pct: 30 }
```

[![Perfil de CPU (Flame Graph)](img/ks_cs_flame_graph_cpu.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZmxhbWVfZ3JhcGgKdGl0bGU6ICJQZXJmaWwgZGUgQ1BVIChGbGFtZSBHcmFwaCkiCnJvb3Q6CiAgbmFtZTogbWFpbgogIHBjdDogMTAwCiAgY2hpbGRyZW46CiAgICAtIG5hbWU6ICJwcm9jZXNhcigpIgogICAgICBwY3Q6IDcwCiAgICAgIGNoaWxkcmVuOgogICAgICAgIC0geyBuYW1lOiAib3JkZW5hcigpIiwgcGN0OiA0NSB9CiAgICAgICAgLSB7IG5hbWU6ICJmaWx0cmFyKCkiLCBwY3Q6IDI1IH0KICAgIC0geyBuYW1lOiAiaW8oKSIsIHBjdDogMzAgfQo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZmxhbWVfZ3JhcGgKdGl0bGU6ICJQZXJmaWwgZGUgQ1BVIChGbGFtZSBHcmFwaCkiCnJvb3Q6CiAgbmFtZTogbWFpbgogIHBjdDogMTAwCiAgY2hpbGRyZW46CiAgICAtIG5hbWU6ICJwcm9jZXNhcigpIgogICAgICBwY3Q6IDcwCiAgICAgIGNoaWxkcmVuOgogICAgICAgIC0geyBuYW1lOiAib3JkZW5hcigpIiwgcGN0OiA0NSB9CiAgICAgICAgLSB7IG5hbWU6ICJmaWx0cmFyKCkiLCBwY3Q6IDI1IH0KICAgIC0geyBuYW1lOiAiaW8oKSIsIHBjdDogMzAgfQo) para explorarlo y modificarlo.

## Ver también

[`generics_variance`](generics_variance.md), [`vtable`](vtable.md), [`graph`](graph.md), [`trie`](trie.md), [`disjoint_set`](disjoint_set.md), [`io_pipeline`](io_pipeline.md)
