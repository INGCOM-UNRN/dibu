[Manual](../../README.md) › [Estructuras de datos y algoritmos](../README.md) › [Programación introductoria](README.md)

# Grilla de formateo (f-strings) (`format_grid`)

Dibuja una grilla de ancho fijo numerada de `1` a `width`, diferenciando caracteres de relleno,
signo, dígitos y punto decimal, con llave inferior de alineación (`left`, `center` o `right`).

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `format_grid` | Obligatorio. |
| `expr` | texto |  | Expresión f-string mostrada como subtítulo. |
| `width` | número |  | Ancho total en celdas (hasta 32). |
| `align` | texto | `left`, `center`, `right`, `<`, `^`, `>` | Alineación del contenido: `left` (`<`), `center` (`^`) o `right` (`>`). |
| `fill` | texto | por defecto ` ` | Carácter de relleno (por omisión espacio). |
| `output` | texto |  | Cadena resultante formateada. |
| `blank` | sí/no |  | Deja las celdas en blanco para completar. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blank`.

## Ejemplos

### Formateo con f-string centrado

```yaml
type: format_grid
title: "Formateo con f-string centrado"
expr: 'f"{42.5:*^10.2f}"'
width: 10
align: center
fill: "*"
output: "**42.50***"
```

[![Formateo con f-string centrado](img/ks_cs_format_grid_fstring.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZm9ybWF0X2dyaWQKdGl0bGU6ICJGb3JtYXRlbyBjb24gZi1zdHJpbmcgY2VudHJhZG8iCmV4cHI6ICdmIns0Mi41OipeMTAuMmZ9IicKd2lkdGg6IDEwCmFsaWduOiBjZW50ZXIKZmlsbDogIioiCm91dHB1dDogIioqNDIuNTAqKioiCg)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZm9ybWF0X2dyaWQKdGl0bGU6ICJGb3JtYXRlbyBjb24gZi1zdHJpbmcgY2VudHJhZG8iCmV4cHI6ICdmIns0Mi41OipeMTAuMmZ9IicKd2lkdGg6IDEwCmFsaWduOiBjZW50ZXIKZmlsbDogIioiCm91dHB1dDogIioqNDIuNTAqKioiCg) para explorarlo y modificarlo.

## Ver también

[`code_anatomy`](code_anatomy.md), [`expr_eval`](expr_eval.md), [`func_box`](func_box.md), [`sequence_op`](sequence_op.md), [`exception_flow`](exception_flow.md)
