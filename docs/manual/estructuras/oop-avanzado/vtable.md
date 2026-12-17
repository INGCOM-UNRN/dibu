[Manual](../../README.md) › [Estructuras de datos y algoritmos](../README.md) › [OOP, JVM y estructuras avanzadas](README.md)

# Tabla de métodos virtuales (vtable) (`vtable`)

Muestra un objeto en el heap con su puntero `klass` apuntando a la tabla de métodos virtuales
de su clase dinámica, distinguiendo métodos heredados y sobrescritos y resaltando la llamada
despachada (`call`).

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `vtable` | Obligatorio. |
| `instance` | texto |  | Encabezado de la instancia en el heap (por ejemplo `e : Gerente`). |
| `call` | texto |  | Llamada resaltada para ilustrar el despacho dinámico. |
| `classes` | lista |  | Lista de tablas `{name, methods: [{name, target, overridden}]}`. |
| `blank` | sí/no |  | Oculta los destinos de los métodos en la vtable. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blank`.

## Ejemplos

### Despacho dinámico mediante vtable

```yaml
type: vtable
title: "Despacho dinámico mediante vtable"
instance: "e : Gerente"
call: "calcularBono()"
classes:
  - name: Gerente
    methods:
      - { name: "calcularBono()", target: "Gerente::calcularBono", overridden: true }
      - { name: "getNombre()", target: "Empleado::getNombre" }
```

[![Despacho dinámico mediante vtable](img/ks_cs_vtable_polimorfismo.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogdnRhYmxlCnRpdGxlOiAiRGVzcGFjaG8gZGluw6FtaWNvIG1lZGlhbnRlIHZ0YWJsZSIKaW5zdGFuY2U6ICJlIDogR2VyZW50ZSIKY2FsbDogImNhbGN1bGFyQm9ubygpIgpjbGFzc2VzOgogIC0gbmFtZTogR2VyZW50ZQogICAgbWV0aG9kczoKICAgICAgLSB7IG5hbWU6ICJjYWxjdWxhckJvbm8oKSIsIHRhcmdldDogIkdlcmVudGU6OmNhbGN1bGFyQm9ubyIsIG92ZXJyaWRkZW46IHRydWUgfQogICAgICAtIHsgbmFtZTogImdldE5vbWJyZSgpIiwgdGFyZ2V0OiAiRW1wbGVhZG86OmdldE5vbWJyZSIgfQo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogdnRhYmxlCnRpdGxlOiAiRGVzcGFjaG8gZGluw6FtaWNvIG1lZGlhbnRlIHZ0YWJsZSIKaW5zdGFuY2U6ICJlIDogR2VyZW50ZSIKY2FsbDogImNhbGN1bGFyQm9ubygpIgpjbGFzc2VzOgogIC0gbmFtZTogR2VyZW50ZQogICAgbWV0aG9kczoKICAgICAgLSB7IG5hbWU6ICJjYWxjdWxhckJvbm8oKSIsIHRhcmdldDogIkdlcmVudGU6OmNhbGN1bGFyQm9ubyIsIG92ZXJyaWRkZW46IHRydWUgfQogICAgICAtIHsgbmFtZTogImdldE5vbWJyZSgpIiwgdGFyZ2V0OiAiRW1wbGVhZG86OmdldE5vbWJyZSIgfQo) para explorarlo y modificarlo.

## Ver también

[`generics_variance`](generics_variance.md), [`graph`](graph.md), [`trie`](trie.md), [`disjoint_set`](disjoint_set.md), [`io_pipeline`](io_pipeline.md), [`flame_graph`](flame_graph.md)
