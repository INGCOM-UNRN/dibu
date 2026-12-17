[Manual](../../README.md) › [Estructuras de datos y algoritmos](../README.md) › [Sistemas, memoria y concurrencia en C](README.md)

# Contratos y Triples de Hoare (`contract_box`)

Diagrama contratos formales en tres variantes: triple de Hoare (`hoare`), ciclo completo de un
invariante de lazo (`loop_invariant`) y tabla de obligaciones/beneficios cliente vs proveedor
(`responsibility`).

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `contract_box` | Obligatorio. |
| `variant` | texto | `hoare`, `loop_invariant`, `responsibility` · por defecto `hoare` | `hoare` (por omisión), `loop_invariant` o `responsibility`. |
| `pre` | texto |  | Precondición `{P}`. |
| `stmt` | texto |  | Sentencia u operación `S`. |
| `code` |  |  | Alias de `stmt`. |
| `post` | texto |  | Postcondición `{Q}`. |
| `roles` | objeto |  | En `hoare`, `{client, provider}` con las obligaciones al pie. |
| `init` | texto |  | En `loop_invariant`, inicialización antes del lazo. |
| `invariant` | texto |  | En `loop_invariant`, el invariante `{I}`. |
| `guard` | texto |  | En `loop_invariant`, la guarda `B`. |
| `body` | texto |  | En `loop_invariant`, el cuerpo del lazo. |
| `blank` | sí/no |  | Oculta la postcondición, el invariante o las celdas de obligaciones. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blank`.

## Ejemplos

### Triple de Hoare para división segura

```yaml
type: contract_box
title: "Triple de Hoare para división segura"
variant: hoare
pre: "b != 0 && res != NULL"
stmt: "dividir(a, b, res)"
post: "*res == a / b && ret == OK"
roles:
  client: "Garantiza precondición"
  provider: "Garantiza postcondición"
```

[![Triple de Hoare para división segura](img/ks_cs_contract_box_hoare.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY29udHJhY3RfYm94CnRpdGxlOiAiVHJpcGxlIGRlIEhvYXJlIHBhcmEgZGl2aXNpw7NuIHNlZ3VyYSIKdmFyaWFudDogaG9hcmUKcHJlOiAiYiAhPSAwICYmIHJlcyAhPSBOVUxMIgpzdG10OiAiZGl2aWRpcihhLCBiLCByZXMpIgpwb3N0OiAiKnJlcyA9PSBhIC8gYiAmJiByZXQgPT0gT0siCnJvbGVzOgogIGNsaWVudDogIkdhcmFudGl6YSBwcmVjb25kaWNpw7NuIgogIHByb3ZpZGVyOiAiR2FyYW50aXphIHBvc3Rjb25kaWNpw7NuIgo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY29udHJhY3RfYm94CnRpdGxlOiAiVHJpcGxlIGRlIEhvYXJlIHBhcmEgZGl2aXNpw7NuIHNlZ3VyYSIKdmFyaWFudDogaG9hcmUKcHJlOiAiYiAhPSAwICYmIHJlcyAhPSBOVUxMIgpzdG10OiAiZGl2aWRpcihhLCBiLCByZXMpIgpwb3N0OiAiKnJlcyA9PSBhIC8gYiAmJiByZXQgPT0gT0siCnJvbGVzOgogIGNsaWVudDogIkdhcmFudGl6YSBwcmVjb25kaWNpw7NuIgogIHByb3ZpZGVyOiAiR2FyYW50aXphIHBvc3Rjb25kaWNpw7NuIgo) para explorarlo y modificarlo.

## Ver también

[`memory_map`](memory_map.md), [`heap_allocator`](heap_allocator.md), [`bitwise_op`](bitwise_op.md), [`stream_io`](stream_io.md), [`concurrency_timeline`](concurrency_timeline.md)
