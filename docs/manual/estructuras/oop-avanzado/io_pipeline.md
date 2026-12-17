[Manual](../../README.md) › [Estructuras de datos y algoritmos](../README.md) › [OOP, JVM y estructuras avanzadas](README.md)

# Tubería de I/O (Decorator) (`io_pipeline`)

Muestra el flujo de datos a través de una cadena de envoltorios de I/O (`stages`) y, debajo,
la flecha de cierre en orden inverso tal como la ejecuta `try-with-resources` en Java.

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `io_pipeline` | Obligatorio. |
| `stages` | lista |  | Lista de etapas (`{name, detail}` o texto, hasta 7). |
| `showCloseOrder` | sí/no | por defecto `true` | Muestra la flecha de cierre inverso (por omisión `true`). |
| `blank` | sí/no |  | Oculta el rótulo del orden de cierre. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blank`.

## Ejemplos

### Cadena de decoradores I/O y try-with-resources

```yaml
type: io_pipeline
title: "Cadena de decoradores I/O y try-with-resources"
showCloseOrder: true
stages:
  - { name: "datos.txt", detail: "bytes" }
  - { name: "FileInputStream", detail: "stream" }
  - { name: "InputStreamReader", detail: "UTF-8" }
  - { name: "BufferedReader", detail: "buffer" }
```

[![Cadena de decoradores I/O y try-with-resources](img/ks_cs_io_pipeline_java.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogaW9fcGlwZWxpbmUKdGl0bGU6ICJDYWRlbmEgZGUgZGVjb3JhZG9yZXMgSS9PIHkgdHJ5LXdpdGgtcmVzb3VyY2VzIgpzaG93Q2xvc2VPcmRlcjogdHJ1ZQpzdGFnZXM6CiAgLSB7IG5hbWU6ICJkYXRvcy50eHQiLCBkZXRhaWw6ICJieXRlcyIgfQogIC0geyBuYW1lOiAiRmlsZUlucHV0U3RyZWFtIiwgZGV0YWlsOiAic3RyZWFtIiB9CiAgLSB7IG5hbWU6ICJJbnB1dFN0cmVhbVJlYWRlciIsIGRldGFpbDogIlVURi04IiB9CiAgLSB7IG5hbWU6ICJCdWZmZXJlZFJlYWRlciIsIGRldGFpbDogImJ1ZmZlciIgfQo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogaW9fcGlwZWxpbmUKdGl0bGU6ICJDYWRlbmEgZGUgZGVjb3JhZG9yZXMgSS9PIHkgdHJ5LXdpdGgtcmVzb3VyY2VzIgpzaG93Q2xvc2VPcmRlcjogdHJ1ZQpzdGFnZXM6CiAgLSB7IG5hbWU6ICJkYXRvcy50eHQiLCBkZXRhaWw6ICJieXRlcyIgfQogIC0geyBuYW1lOiAiRmlsZUlucHV0U3RyZWFtIiwgZGV0YWlsOiAic3RyZWFtIiB9CiAgLSB7IG5hbWU6ICJJbnB1dFN0cmVhbVJlYWRlciIsIGRldGFpbDogIlVURi04IiB9CiAgLSB7IG5hbWU6ICJCdWZmZXJlZFJlYWRlciIsIGRldGFpbDogImJ1ZmZlciIgfQo) para explorarlo y modificarlo.

## Ver también

[`generics_variance`](generics_variance.md), [`vtable`](vtable.md), [`graph`](graph.md), [`trie`](trie.md), [`disjoint_set`](disjoint_set.md), [`flame_graph`](flame_graph.md)
