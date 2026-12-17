[Manual](../../README.md) › [Estructuras de datos y algoritmos](../README.md) › [Programación introductoria](README.md)

# Propagación de excepciones (`exception_flow`)

Apila los marcos de llamada desde la base (`main`) hasta el tope y traza la propagación de una
excepción lanzada con `raise`, marcando los marcos que se desenrollan sin capturarla y el
bloque `except` donde se detiene (o el `Traceback` final si no es capturada).

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `exception_flow` | Obligatorio. |
| `frames` | lista |  | Lista de marcos desde la base al tope: `{name, code, raises, catches, status}`. |
| `exception` | texto |  | Nombre de la excepción (si no se infiere de `raises`). |
| `unhandled` | sí/no |  | Fuerza la caja final de `Traceback` no capturada. |
| `blank` | sí/no |  | Oculta la etiqueta de captura o el `Traceback` final. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blank`.

## Ejemplos

### Propagación de ValueError en la pila

```yaml
type: exception_flow
title: "Propagación de ValueError en la pila"
frames:
  - { name: main, code: "except ValueError:", catches: ValueError }
  - { name: procesar_datos, code: "return calcular(x)" }
  - { name: calcular, code: "raise ValueError('negativo')", raises: ValueError }
```

[![Propagación de ValueError en la pila](img/ks_cs_exception_flow_captura.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZXhjZXB0aW9uX2Zsb3cKdGl0bGU6ICJQcm9wYWdhY2nDs24gZGUgVmFsdWVFcnJvciBlbiBsYSBwaWxhIgpmcmFtZXM6CiAgLSB7IG5hbWU6IG1haW4sIGNvZGU6ICJleGNlcHQgVmFsdWVFcnJvcjoiLCBjYXRjaGVzOiBWYWx1ZUVycm9yIH0KICAtIHsgbmFtZTogcHJvY2VzYXJfZGF0b3MsIGNvZGU6ICJyZXR1cm4gY2FsY3VsYXIoeCkiIH0KICAtIHsgbmFtZTogY2FsY3VsYXIsIGNvZGU6ICJyYWlzZSBWYWx1ZUVycm9yKCduZWdhdGl2bycpIiwgcmFpc2VzOiBWYWx1ZUVycm9yIH0K)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZXhjZXB0aW9uX2Zsb3cKdGl0bGU6ICJQcm9wYWdhY2nDs24gZGUgVmFsdWVFcnJvciBlbiBsYSBwaWxhIgpmcmFtZXM6CiAgLSB7IG5hbWU6IG1haW4sIGNvZGU6ICJleGNlcHQgVmFsdWVFcnJvcjoiLCBjYXRjaGVzOiBWYWx1ZUVycm9yIH0KICAtIHsgbmFtZTogcHJvY2VzYXJfZGF0b3MsIGNvZGU6ICJyZXR1cm4gY2FsY3VsYXIoeCkiIH0KICAtIHsgbmFtZTogY2FsY3VsYXIsIGNvZGU6ICJyYWlzZSBWYWx1ZUVycm9yKCduZWdhdGl2bycpIiwgcmFpc2VzOiBWYWx1ZUVycm9yIH0K) para explorarlo y modificarlo.

## Ver también

[`code_anatomy`](code_anatomy.md), [`expr_eval`](expr_eval.md), [`func_box`](func_box.md), [`sequence_op`](sequence_op.md), [`format_grid`](format_grid.md)
