[Manual](../../README.md) › [Estructuras de datos y algoritmos](../README.md) › [OOP, JVM y estructuras avanzadas](README.md)

# Varianza de genéricos (`generics_variance`)

Visualiza relaciones de subtipado entre tipos parametrizados (`variant: variance`), la regla
PECS (`variant: pecs`) y la transformación del código genérico a bytecode borrado por `javac`
(`variant: erasure`).

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `generics_variance` | Obligatorio. |
| `variant` | texto | `variance`, `pecs`, `erasure` · por defecto `variance` | `variance` (por omisión), `pecs` o `erasure`. |
| `base` | texto |  | Tipo base (`Animal`, `Number`, `T`). |
| `sub` | texto |  | Subtipo (`Perro`). |
| `container` | texto |  | Contenedor genérico (`List`). |
| `cases` | lista |  | Lista personalizada de casos `{left, right, relation, label}`. |
| `source` | texto |  | En `erasure`, código fuente genérico (`.java`). |
| `bytecode` | texto |  | En `erasure`, código equivalente tras borrado de tipos (`.class`). |
| `blank` | sí/no |  | Oculta las relaciones o el resultado del borrado de tipos. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blank`.

## Ejemplos

### Varianza de genéricos en Java

```yaml
type: generics_variance
title: "Varianza de genéricos en Java"
variant: variance
base: Animal
sub: Perro
container: List
```

[![Varianza de genéricos en Java](img/ks_cs_generics_variance.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZ2VuZXJpY3NfdmFyaWFuY2UKdGl0bGU6ICJWYXJpYW56YSBkZSBnZW7DqXJpY29zIGVuIEphdmEiCnZhcmlhbnQ6IHZhcmlhbmNlCmJhc2U6IEFuaW1hbApzdWI6IFBlcnJvCmNvbnRhaW5lcjogTGlzdAo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZ2VuZXJpY3NfdmFyaWFuY2UKdGl0bGU6ICJWYXJpYW56YSBkZSBnZW7DqXJpY29zIGVuIEphdmEiCnZhcmlhbnQ6IHZhcmlhbmNlCmJhc2U6IEFuaW1hbApzdWI6IFBlcnJvCmNvbnRhaW5lcjogTGlzdAo) para explorarlo y modificarlo.

## Ver también

[`vtable`](vtable.md), [`graph`](graph.md), [`trie`](trie.md), [`disjoint_set`](disjoint_set.md), [`io_pipeline`](io_pipeline.md), [`flame_graph`](flame_graph.md)
