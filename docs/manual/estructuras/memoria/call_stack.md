[Manual](../../README.md) › [Estructuras de datos y algoritmos](../README.md) › [Memoria, tipos y recursión](README.md)

# Pila de llamadas (`call_stack`)

Dibuja los marcos de activación desde `main` (abajo) hasta el tope, que se resalta. Los
parámetros van en negrita y figuran en el título del marco. Con `steps`, la pila aparece en
varios momentos alineados en la base; un marco con `popped: true` y `returns` es el que acaba
de retornar y se dibuja punteado.

## Qué calcula

- Las direcciones de las variables, desde `baseAddr` hacia abajo, según el tamaño de cada una.

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `call_stack` | Obligatorio. |
| `frames` | lista |  | Los marcos, de `main` al tope. Cada uno con `function`, `params`, `vars`, `returnTo`, `returns` y `popped`. Las variables van como `{x: 5}`, `"x = 5"` o `{name, value, type, addr, size, blank}`. |
| `steps` | lista |  | La pila en varios momentos: cada paso con `label` y `frames` (hasta 8 pasos). |
| `pointers` | texto |  | Flechas entre variables, como `"1.p -> 0.x"`: el marco por su índice desde `main` o por el nombre de la función. |
| `showAddresses` | sí/no |  | Muestra la dirección de cada variable. |
| `baseAddr` | número |  | Dirección de la primera variable de `main` (por omisión `0x7FFC`); las siguientes bajan. |
| `typeSize` | número |  | Tamaño de una variable que no es puntero (por omisión 4); los punteros ocupan 8. |
| `showTypes` | sí/no |  | Muestra el tipo de cada variable. |
| `blankValues` | sí/no |  | Deja los valores en blanco. |
| `blankAddrs` | sí/no |  | Deja las direcciones en blanco. |
| `links` | lista |  | Flechas tipadas entre marcos `[{from, to, kind, label}]` (`kind`: `copy` punteada, `pointer` sólida o `return`). |
| `variant` | texto | `exception_unwinding` | Con `exception_unwinding`, dibuja marcos con bloques `try`/`catch`/`finally`, propagación roja y objeto excepción en el heap. |
| `exception` | texto |  | En `exception_unwinding`, nombre de la clase de excepción. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blankValues`, `blankAddrs`.

## Ejemplos

### Marcos de activación con punteros

```yaml
type: call_stack
title: Marcos de activación con punteros
showAddresses: true
showTypes: true
frames:
  - function: main
    vars:
      - {name: a, value: 3, type: int}
      - {name: b, value: 7, type: int}
  - function: intercambiar
    returnTo: main
    params:
      - {name: x, value: "&a", type: "int *"}
      - {name: y, value: "&b", type: "int *"}
    vars: ["aux = 3"]
pointers: "1.x -> 0.a; intercambiar.y -> main.b"
```

[![Marcos de activación con punteros](img/ks_cs_call_stack_marcos.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY2FsbF9zdGFjawp0aXRsZTogTWFyY29zIGRlIGFjdGl2YWNpw7NuIGNvbiBwdW50ZXJvcwpzaG93QWRkcmVzc2VzOiB0cnVlCnNob3dUeXBlczogdHJ1ZQpmcmFtZXM6CiAgLSBmdW5jdGlvbjogbWFpbgogICAgdmFyczoKICAgICAgLSB7bmFtZTogYSwgdmFsdWU6IDMsIHR5cGU6IGludH0KICAgICAgLSB7bmFtZTogYiwgdmFsdWU6IDcsIHR5cGU6IGludH0KICAtIGZ1bmN0aW9uOiBpbnRlcmNhbWJpYXIKICAgIHJldHVyblRvOiBtYWluCiAgICBwYXJhbXM6CiAgICAgIC0ge25hbWU6IHgsIHZhbHVlOiAiJmEiLCB0eXBlOiAiaW50ICoifQogICAgICAtIHtuYW1lOiB5LCB2YWx1ZTogIiZiIiwgdHlwZTogImludCAqIn0KICAgIHZhcnM6IFsiYXV4ID0gMyJdCnBvaW50ZXJzOiAiMS54IC0-IDAuYTsgaW50ZXJjYW1iaWFyLnkgLT4gbWFpbi5iIgo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY2FsbF9zdGFjawp0aXRsZTogTWFyY29zIGRlIGFjdGl2YWNpw7NuIGNvbiBwdW50ZXJvcwpzaG93QWRkcmVzc2VzOiB0cnVlCnNob3dUeXBlczogdHJ1ZQpmcmFtZXM6CiAgLSBmdW5jdGlvbjogbWFpbgogICAgdmFyczoKICAgICAgLSB7bmFtZTogYSwgdmFsdWU6IDMsIHR5cGU6IGludH0KICAgICAgLSB7bmFtZTogYiwgdmFsdWU6IDcsIHR5cGU6IGludH0KICAtIGZ1bmN0aW9uOiBpbnRlcmNhbWJpYXIKICAgIHJldHVyblRvOiBtYWluCiAgICBwYXJhbXM6CiAgICAgIC0ge25hbWU6IHgsIHZhbHVlOiAiJmEiLCB0eXBlOiAiaW50ICoifQogICAgICAtIHtuYW1lOiB5LCB2YWx1ZTogIiZiIiwgdHlwZTogImludCAqIn0KICAgIHZhcnM6IFsiYXV4ID0gMyJdCnBvaW50ZXJzOiAiMS54IC0-IDAuYTsgaW50ZXJjYW1iaWFyLnkgLT4gbWFpbi5iIgo) para explorarlo y modificarlo.

### Pila de llamadas por pasos

```yaml
type: call_stack
title: Pila de llamadas por pasos
blankValues: true
steps:
  - label: "llama a fact(2)"
    frames:
      - {function: main, vars: {r: "?"}}
      - {function: fact, params: {n: 2}}
  - label: "fact(1) devuelve 1"
    frames:
      - {function: main, vars: {r: "?"}}
      - {function: fact, params: {n: 2}}
      - {function: fact, params: {n: 1}, returns: 1, popped: true}
inkSaver: false
```

[![Pila de llamadas por pasos](img/ks_cs_call_stack_steps_blank.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY2FsbF9zdGFjawp0aXRsZTogUGlsYSBkZSBsbGFtYWRhcyBwb3IgcGFzb3MKYmxhbmtWYWx1ZXM6IHRydWUKc3RlcHM6CiAgLSBsYWJlbDogImxsYW1hIGEgZmFjdCgyKSIKICAgIGZyYW1lczoKICAgICAgLSB7ZnVuY3Rpb246IG1haW4sIHZhcnM6IHtyOiAiPyJ9fQogICAgICAtIHtmdW5jdGlvbjogZmFjdCwgcGFyYW1zOiB7bjogMn19CiAgLSBsYWJlbDogImZhY3QoMSkgZGV2dWVsdmUgMSIKICAgIGZyYW1lczoKICAgICAgLSB7ZnVuY3Rpb246IG1haW4sIHZhcnM6IHtyOiAiPyJ9fQogICAgICAtIHtmdW5jdGlvbjogZmFjdCwgcGFyYW1zOiB7bjogMn19CiAgICAgIC0ge2Z1bmN0aW9uOiBmYWN0LCBwYXJhbXM6IHtuOiAxfSwgcmV0dXJuczogMSwgcG9wcGVkOiB0cnVlfQppbmtTYXZlcjogZmFsc2UK)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY2FsbF9zdGFjawp0aXRsZTogUGlsYSBkZSBsbGFtYWRhcyBwb3IgcGFzb3MKYmxhbmtWYWx1ZXM6IHRydWUKc3RlcHM6CiAgLSBsYWJlbDogImxsYW1hIGEgZmFjdCgyKSIKICAgIGZyYW1lczoKICAgICAgLSB7ZnVuY3Rpb246IG1haW4sIHZhcnM6IHtyOiAiPyJ9fQogICAgICAtIHtmdW5jdGlvbjogZmFjdCwgcGFyYW1zOiB7bjogMn19CiAgLSBsYWJlbDogImZhY3QoMSkgZGV2dWVsdmUgMSIKICAgIGZyYW1lczoKICAgICAgLSB7ZnVuY3Rpb246IG1haW4sIHZhcnM6IHtyOiAiPyJ9fQogICAgICAtIHtmdW5jdGlvbjogZmFjdCwgcGFyYW1zOiB7bjogMn19CiAgICAgIC0ge2Z1bmN0aW9uOiBmYWN0LCBwYXJhbXM6IHtuOiAxfSwgcmV0dXJuczogMSwgcG9wcGVkOiB0cnVlfQppbmtTYXZlcjogZmFsc2UK) para explorarlo y modificarlo.

### Pasaje por valor (copia) vs puntero

```yaml
type: call_stack
title: "Pasaje por valor (copia) vs puntero"
frames:
  - { function: main, vars: [{ name: x, value: 5 }, { name: y, value: 9 }] }
  - { function: modificar, params: [{ name: a, value: 5 }, { name: p, value: "&y" }] }
links:
  - { from: "main.x", to: "modificar.a", kind: copy }
  - { from: "modificar.p", to: "main.y", kind: pointer }
```

[![Pasaje por valor (copia) vs puntero](img/ks_cs_call_stack_links.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY2FsbF9zdGFjawp0aXRsZTogIlBhc2FqZSBwb3IgdmFsb3IgKGNvcGlhKSB2cyBwdW50ZXJvIgpmcmFtZXM6CiAgLSB7IGZ1bmN0aW9uOiBtYWluLCB2YXJzOiBbeyBuYW1lOiB4LCB2YWx1ZTogNSB9LCB7IG5hbWU6IHksIHZhbHVlOiA5IH1dIH0KICAtIHsgZnVuY3Rpb246IG1vZGlmaWNhciwgcGFyYW1zOiBbeyBuYW1lOiBhLCB2YWx1ZTogNSB9LCB7IG5hbWU6IHAsIHZhbHVlOiAiJnkiIH1dIH0KbGlua3M6CiAgLSB7IGZyb206ICJtYWluLngiLCB0bzogIm1vZGlmaWNhci5hIiwga2luZDogY29weSB9CiAgLSB7IGZyb206ICJtb2RpZmljYXIucCIsIHRvOiAibWFpbi55Iiwga2luZDogcG9pbnRlciB9Cg)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY2FsbF9zdGFjawp0aXRsZTogIlBhc2FqZSBwb3IgdmFsb3IgKGNvcGlhKSB2cyBwdW50ZXJvIgpmcmFtZXM6CiAgLSB7IGZ1bmN0aW9uOiBtYWluLCB2YXJzOiBbeyBuYW1lOiB4LCB2YWx1ZTogNSB9LCB7IG5hbWU6IHksIHZhbHVlOiA5IH1dIH0KICAtIHsgZnVuY3Rpb246IG1vZGlmaWNhciwgcGFyYW1zOiBbeyBuYW1lOiBhLCB2YWx1ZTogNSB9LCB7IG5hbWU6IHAsIHZhbHVlOiAiJnkiIH1dIH0KbGlua3M6CiAgLSB7IGZyb206ICJtYWluLngiLCB0bzogIm1vZGlmaWNhci5hIiwga2luZDogY29weSB9CiAgLSB7IGZyb206ICJtb2RpZmljYXIucCIsIHRvOiAibWFpbi55Iiwga2luZDogcG9pbnRlciB9Cg) para explorarlo y modificarlo.

### Desenrollado de pila con try/catch/finally

```yaml
type: call_stack
variant: exception_unwinding
title: "Desenrollado de pila con try/catch/finally"
exception: IOException
frames:
  - { function: main, catchBlock: IOException }
  - { function: leerConfig, finallyBlock: "cerrar()", unwound: true }
  - { function: abrirArchivo, throws: IOException }
```

[![Desenrollado de pila con try/catch/finally](img/ks_cs_call_stack_exception_unwinding.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY2FsbF9zdGFjawp2YXJpYW50OiBleGNlcHRpb25fdW53aW5kaW5nCnRpdGxlOiAiRGVzZW5yb2xsYWRvIGRlIHBpbGEgY29uIHRyeS9jYXRjaC9maW5hbGx5IgpleGNlcHRpb246IElPRXhjZXB0aW9uCmZyYW1lczoKICAtIHsgZnVuY3Rpb246IG1haW4sIGNhdGNoQmxvY2s6IElPRXhjZXB0aW9uIH0KICAtIHsgZnVuY3Rpb246IGxlZXJDb25maWcsIGZpbmFsbHlCbG9jazogImNlcnJhcigpIiwgdW53b3VuZDogdHJ1ZSB9CiAgLSB7IGZ1bmN0aW9uOiBhYnJpckFyY2hpdm8sIHRocm93czogSU9FeGNlcHRpb24gfQo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY2FsbF9zdGFjawp2YXJpYW50OiBleGNlcHRpb25fdW53aW5kaW5nCnRpdGxlOiAiRGVzZW5yb2xsYWRvIGRlIHBpbGEgY29uIHRyeS9jYXRjaC9maW5hbGx5IgpleGNlcHRpb246IElPRXhjZXB0aW9uCmZyYW1lczoKICAtIHsgZnVuY3Rpb246IG1haW4sIGNhdGNoQmxvY2s6IElPRXhjZXB0aW9uIH0KICAtIHsgZnVuY3Rpb246IGxlZXJDb25maWcsIGZpbmFsbHlCbG9jazogImNlcnJhcigpIiwgdW53b3VuZDogdHJ1ZSB9CiAgLSB7IGZ1bmN0aW9uOiBhYnJpckFyY2hpdm8sIHRocm93czogSU9FeGNlcHRpb24gfQo) para explorarlo y modificarlo.

## Notas

- Hasta 10 marcos.
- El árbol de las llamadas recursivas es [`call_tree`](call_tree.md).

## Ver también

[`call_tree`](call_tree.md), [`scopes`](scopes.md), [`struct`](struct.md), [`byte_layout`](byte_layout.md), [`object_heap`](object_heap.md), [`adt`](adt.md)
