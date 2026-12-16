[Manual](../../README.md) › [Estructuras de datos y algoritmos](../README.md) › [Análisis de algoritmos](README.md)

# Diagrama de flujo (`flowchart`)

Arma el diagrama de flujo a partir de la estructura del algoritmo: pasos, entradas y salidas,
condicionales y ciclos anidados. Cada paso con `blank: true` sale vacío para completar.

Los saltos van a su destino por un carril lateral: `break` a la salida del lazo más interno,
`continue` a su condición y `return` al fin. Un `return` sale por el lado del diagrama en el que
está (a la izquierda si queda en una rama de la izquierda), para no cruzar otras ramas; con
`side` se elige el lado a mano. Después de un salto no hay arista hacia el paso siguiente. Un `try` dibuja su región, los `except` a la derecha (a los que se llega con
flechas con guiones, las excepcionales), el `else` en el camino sin excepción y el `finally`,
al que llegan todos los caminos; con `propagate: true`, una excepción no capturada pasa por
el `finally` y se propaga.

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `flowchart` | Obligatorio. |
| `steps` | lista |  | Los pasos: un texto, `{io}` (entrada o salida), `{step}`, `{if, then, else}`, `{while, do}`, `{for, do}`, `{doWhile, do}` (el cuerpo antes de la condición), `{break: true}`, `{continue: true}`, `{return: expresión}` o `{try, except, else, finally, propagate}`; cada uno con `blank`, `highlight` y, en `return`, `break` y `continue`, `side`. |
| `start` | texto |  | Rótulo del inicio (por omisión `Inicio`); `false` lo quita. |
| `end` | texto |  | Rótulo del fin (por omisión `Fin`); `false` lo quita. |
| `blankValues` | sí/no |  | Deja en blanco el texto de todos los pasos. |
| `style` | texto | `blockly` | `blockly`: dibuja el algoritmo como pilas de bloques de hijitus (rótulos Python, colores de sus categorías, sin flechas). Por omisión, el diagrama clásico. |
| `monochrome` | sí/no |  | Con `style: blockly`, dibuja los bloques en blanco y negro (sin los colores de hijitus). |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blankValues`.

## Ejemplos

### Bucle con condición < & >

```yaml
type: flowchart
title: "Bucle con condición < & >"
steps:
  - {io: "leer n"}
  - "i = 0"
  - while: "i < n && n > 0"
    do:
      - if: "par(i)"
        then: ["s = s + i"]
        else: ["s = s - i"]
      - "i = i + 1"
```

[![Bucle con condición < & >](img/ks_cs_flowchart_completo.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZmxvd2NoYXJ0CnRpdGxlOiAiQnVjbGUgY29uIGNvbmRpY2nDs24gPCAmID4iCnN0ZXBzOgogIC0ge2lvOiAibGVlciBuIn0KICAtICJpID0gMCIKICAtIHdoaWxlOiAiaSA8IG4gJiYgbiA-IDAiCiAgICBkbzoKICAgICAgLSBpZjogInBhcihpKSIKICAgICAgICB0aGVuOiBbInMgPSBzICsgaSJdCiAgICAgICAgZWxzZTogWyJzID0gcyAtIGkiXQogICAgICAtICJpID0gaSArIDEiCg)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZmxvd2NoYXJ0CnRpdGxlOiAiQnVjbGUgY29uIGNvbmRpY2nDs24gPCAmID4iCnN0ZXBzOgogIC0ge2lvOiAibGVlciBuIn0KICAtICJpID0gMCIKICAtIHdoaWxlOiAiaSA8IG4gJiYgbiA-IDAiCiAgICBkbzoKICAgICAgLSBpZjogInBhcihpKSIKICAgICAgICB0aGVuOiBbInMgPSBzICsgaSJdCiAgICAgICAgZWxzZTogWyJzID0gcyAtIGkiXQogICAgICAtICJpID0gaSArIDEiCg) para explorarlo y modificarlo.

### Lazo do-while: el cuerpo se ejecuta al menos una vez

```yaml
type: flowchart
title: "Lazo do-while: el cuerpo se ejecuta al menos una vez"
steps:
  - "i = 0"
  - doWhile: "i < 3"
    do:
      - "procesar(i)"
      - "i = i + 1"
  - {io: "mostrar i"}
```

[![Lazo do-while: el cuerpo se ejecuta al menos una vez](img/ks_cs_flowchart_do_while.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZmxvd2NoYXJ0CnRpdGxlOiAiTGF6byBkby13aGlsZTogZWwgY3VlcnBvIHNlIGVqZWN1dGEgYWwgbWVub3MgdW5hIHZleiIKc3RlcHM6CiAgLSAiaSA9IDAiCiAgLSBkb1doaWxlOiAiaSA8IDMiCiAgICBkbzoKICAgICAgLSAicHJvY2VzYXIoaSkiCiAgICAgIC0gImkgPSBpICsgMSIKICAtIHtpbzogIm1vc3RyYXIgaSJ9Cg)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZmxvd2NoYXJ0CnRpdGxlOiAiTGF6byBkby13aGlsZTogZWwgY3VlcnBvIHNlIGVqZWN1dGEgYWwgbWVub3MgdW5hIHZleiIKc3RlcHM6CiAgLSAiaSA9IDAiCiAgLSBkb1doaWxlOiAiaSA8IDMiCiAgICBkbzoKICAgICAgLSAicHJvY2VzYXIoaSkiCiAgICAgIC0gImkgPSBpICsgMSIKICAtIHtpbzogIm1vc3RyYXIgaSJ9Cg) para explorarlo y modificarlo.

### break en el lazo interno y continue en el externo

```yaml
type: flowchart
title: break en el lazo interno y continue en el externo
steps:
  - for: "i en range(3)"
    do:
      - if: "i == 1"
        then:
          - continue: true
      - for: "j en range(3)"
        do:
          - if: "j == i"
            then:
              - break: true
          - io: "MOSTRAR i, j"
      - "total = total + 1"
```

[![break en el lazo interno y continue en el externo](img/ks_cs_flowchart_break_continue.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZmxvd2NoYXJ0CnRpdGxlOiBicmVhayBlbiBlbCBsYXpvIGludGVybm8geSBjb250aW51ZSBlbiBlbCBleHRlcm5vCnN0ZXBzOgogIC0gZm9yOiAiaSBlbiByYW5nZSgzKSIKICAgIGRvOgogICAgICAtIGlmOiAiaSA9PSAxIgogICAgICAgIHRoZW46CiAgICAgICAgICAtIGNvbnRpbnVlOiB0cnVlCiAgICAgIC0gZm9yOiAiaiBlbiByYW5nZSgzKSIKICAgICAgICBkbzoKICAgICAgICAgIC0gaWY6ICJqID09IGkiCiAgICAgICAgICAgIHRoZW46CiAgICAgICAgICAgICAgLSBicmVhazogdHJ1ZQogICAgICAgICAgLSBpbzogIk1PU1RSQVIgaSwgaiIKICAgICAgLSAidG90YWwgPSB0b3RhbCArIDEiCg)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZmxvd2NoYXJ0CnRpdGxlOiBicmVhayBlbiBlbCBsYXpvIGludGVybm8geSBjb250aW51ZSBlbiBlbCBleHRlcm5vCnN0ZXBzOgogIC0gZm9yOiAiaSBlbiByYW5nZSgzKSIKICAgIGRvOgogICAgICAtIGlmOiAiaSA9PSAxIgogICAgICAgIHRoZW46CiAgICAgICAgICAtIGNvbnRpbnVlOiB0cnVlCiAgICAgIC0gZm9yOiAiaiBlbiByYW5nZSgzKSIKICAgICAgICBkbzoKICAgICAgICAgIC0gaWY6ICJqID09IGkiCiAgICAgICAgICAgIHRoZW46CiAgICAgICAgICAgICAgLSBicmVhazogdHJ1ZQogICAgICAgICAgLSBpbzogIk1PU1RSQVIgaSwgaiIKICAgICAgLSAidG90YWwgPSB0b3RhbCArIDEiCg) para explorarlo y modificarlo.

### def buscar(xs, x) (para completar)

```yaml
type: flowchart
title: "def buscar(xs, x) (para completar)"
steps:
  - for: "v en xs"
    do:
      - if: "v == x"
        then:
          - {return: "True", blank: true}
  - {return: "False", blank: true}
inkSaver: false
```

[![def buscar(xs, x) (para completar)](img/ks_cs_flowchart_return_blank.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZmxvd2NoYXJ0CnRpdGxlOiAiZGVmIGJ1c2Nhcih4cywgeCkgKHBhcmEgY29tcGxldGFyKSIKc3RlcHM6CiAgLSBmb3I6ICJ2IGVuIHhzIgogICAgZG86CiAgICAgIC0gaWY6ICJ2ID09IHgiCiAgICAgICAgdGhlbjoKICAgICAgICAgIC0ge3JldHVybjogIlRydWUiLCBibGFuazogdHJ1ZX0KICAtIHtyZXR1cm46ICJGYWxzZSIsIGJsYW5rOiB0cnVlfQppbmtTYXZlcjogZmFsc2UK)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZmxvd2NoYXJ0CnRpdGxlOiAiZGVmIGJ1c2Nhcih4cywgeCkgKHBhcmEgY29tcGxldGFyKSIKc3RlcHM6CiAgLSBmb3I6ICJ2IGVuIHhzIgogICAgZG86CiAgICAgIC0gaWY6ICJ2ID09IHgiCiAgICAgICAgdGhlbjoKICAgICAgICAgIC0ge3JldHVybjogIlRydWUiLCBibGFuazogdHJ1ZX0KICAtIHtyZXR1cm46ICJGYWxzZSIsIGJsYW5rOiB0cnVlfQppbmtTYXZlcjogZmFsc2UK) para explorarlo y modificarlo.

### try / except / else / finally

```yaml
type: flowchart
title: try / except / else / finally
steps:
  - {io: "LEER texto"}
  - try:
      - step: "n = int(texto)"
    except:
      - matches: ValueError
        do:
          - io: "MOSTRAR error"
    else:
      - io: "MOSTRAR n"
    finally:
      - step: "Registrar intento"
    propagate: true
```

[![try / except / else / finally](img/ks_cs_flowchart_try.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZmxvd2NoYXJ0CnRpdGxlOiB0cnkgLyBleGNlcHQgLyBlbHNlIC8gZmluYWxseQpzdGVwczoKICAtIHtpbzogIkxFRVIgdGV4dG8ifQogIC0gdHJ5OgogICAgICAtIHN0ZXA6ICJuID0gaW50KHRleHRvKSIKICAgIGV4Y2VwdDoKICAgICAgLSBtYXRjaGVzOiBWYWx1ZUVycm9yCiAgICAgICAgZG86CiAgICAgICAgICAtIGlvOiAiTU9TVFJBUiBlcnJvciIKICAgIGVsc2U6CiAgICAgIC0gaW86ICJNT1NUUkFSIG4iCiAgICBmaW5hbGx5OgogICAgICAtIHN0ZXA6ICJSZWdpc3RyYXIgaW50ZW50byIKICAgIHByb3BhZ2F0ZTogdHJ1ZQo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZmxvd2NoYXJ0CnRpdGxlOiB0cnkgLyBleGNlcHQgLyBlbHNlIC8gZmluYWxseQpzdGVwczoKICAtIHtpbzogIkxFRVIgdGV4dG8ifQogIC0gdHJ5OgogICAgICAtIHN0ZXA6ICJuID0gaW50KHRleHRvKSIKICAgIGV4Y2VwdDoKICAgICAgLSBtYXRjaGVzOiBWYWx1ZUVycm9yCiAgICAgICAgZG86CiAgICAgICAgICAtIGlvOiAiTU9TVFJBUiBlcnJvciIKICAgIGVsc2U6CiAgICAgIC0gaW86ICJNT1NUUkFSIG4iCiAgICBmaW5hbGx5OgogICAgICAtIHN0ZXA6ICJSZWdpc3RyYXIgaW50ZW50byIKICAgIHByb3BhZ2F0ZTogdHJ1ZQo) para explorarlo y modificarlo.

### try / finally (para completar)

```yaml
type: flowchart
title: try / finally (para completar)
blankValues: true
steps:
  - try:
      - step: "f = abrir(ruta)"
      - step: "procesar(f)"
    finally:
      - step: "f.close()"
    propagate: true
```

[![try / finally (para completar)](img/ks_cs_flowchart_try_finally_blank.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZmxvd2NoYXJ0CnRpdGxlOiB0cnkgLyBmaW5hbGx5IChwYXJhIGNvbXBsZXRhcikKYmxhbmtWYWx1ZXM6IHRydWUKc3RlcHM6CiAgLSB0cnk6CiAgICAgIC0gc3RlcDogImYgPSBhYnJpcihydXRhKSIKICAgICAgLSBzdGVwOiAicHJvY2VzYXIoZikiCiAgICBmaW5hbGx5OgogICAgICAtIHN0ZXA6ICJmLmNsb3NlKCkiCiAgICBwcm9wYWdhdGU6IHRydWUK)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZmxvd2NoYXJ0CnRpdGxlOiB0cnkgLyBmaW5hbGx5IChwYXJhIGNvbXBsZXRhcikKYmxhbmtWYWx1ZXM6IHRydWUKc3RlcHM6CiAgLSB0cnk6CiAgICAgIC0gc3RlcDogImYgPSBhYnJpcihydXRhKSIKICAgICAgLSBzdGVwOiAicHJvY2VzYXIoZikiCiAgICBmaW5hbGx5OgogICAgICAtIHN0ZXA6ICJmLmNsb3NlKCkiCiAgICBwcm9wYWdhdGU6IHRydWUK) para explorarlo y modificarlo.

### Diagrama de flujo — lazo for (hexágono)

```yaml
type: flowchart
title: Diagrama de flujo — lazo for (hexágono)
steps:
  - "total = 0"
  - for: "i in range(4)"
    do:
      - "total = total + i"
  - { io: "mostrar total" }
```

[![Diagrama de flujo — lazo for (hexágono)](img/ks_cs_flowchart_for_clasico.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZmxvd2NoYXJ0CnRpdGxlOiBEaWFncmFtYSBkZSBmbHVqbyDigJQgbGF6byBmb3IgKGhleMOhZ29ubykKc3RlcHM6CiAgLSAidG90YWwgPSAwIgogIC0gZm9yOiAiaSBpbiByYW5nZSg0KSIKICAgIGRvOgogICAgICAtICJ0b3RhbCA9IHRvdGFsICsgaSIKICAtIHsgaW86ICJtb3N0cmFyIHRvdGFsIiB9Cg)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZmxvd2NoYXJ0CnRpdGxlOiBEaWFncmFtYSBkZSBmbHVqbyDigJQgbGF6byBmb3IgKGhleMOhZ29ubykKc3RlcHM6CiAgLSAidG90YWwgPSAwIgogIC0gZm9yOiAiaSBpbiByYW5nZSg0KSIKICAgIGRvOgogICAgICAtICJ0b3RhbCA9IHRvdGFsICsgaSIKICAtIHsgaW86ICJtb3N0cmFyIHRvdGFsIiB9Cg) para explorarlo y modificarlo.

### Diagrama de flujo — lazo for en Blockly

```yaml
type: flowchart
title: Diagrama de flujo — lazo for en Blockly
style: blockly
steps:
  - "total = 0"
  - for: "i, letra in enumerate(palabra)"
    do:
      - { io: "print(i, letra)" }
```

[![Diagrama de flujo — lazo for en Blockly](img/ks_cs_flowchart_for_blockly.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZmxvd2NoYXJ0CnRpdGxlOiBEaWFncmFtYSBkZSBmbHVqbyDigJQgbGF6byBmb3IgZW4gQmxvY2tseQpzdHlsZTogYmxvY2tseQpzdGVwczoKICAtICJ0b3RhbCA9IDAiCiAgLSBmb3I6ICJpLCBsZXRyYSBpbiBlbnVtZXJhdGUocGFsYWJyYSkiCiAgICBkbzoKICAgICAgLSB7IGlvOiAicHJpbnQoaSwgbGV0cmEpIiB9Cg)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZmxvd2NoYXJ0CnRpdGxlOiBEaWFncmFtYSBkZSBmbHVqbyDigJQgbGF6byBmb3IgZW4gQmxvY2tseQpzdHlsZTogYmxvY2tseQpzdGVwczoKICAtICJ0b3RhbCA9IDAiCiAgLSBmb3I6ICJpLCBsZXRyYSBpbiBlbnVtZXJhdGUocGFsYWJyYSkiCiAgICBkbzoKICAgICAgLSB7IGlvOiAicHJpbnQoaSwgbGV0cmEpIiB9Cg) para explorarlo y modificarlo.

## Notas

- `highlight: true` en un paso lo marca como parte de un camino: el paso y los conectores entre pasos marcados se dibujan con el color de acento. Una rama vacía no se resalta, porque no se sabe si es la que se recorre.
- `side: left` o `side: right` en un `return` elige el lado del diagrama por el que sale su carril; por omisión, sale por el lado en el que está. En `break` y `continue` elige el lado por el que sale del lazo; por omisión, sale por la derecha. Con `side: left`, el salto entra a la salida o a la condición del lazo por la izquierda. Sólo se usa en `return`, `break` y `continue`.
- `style` distinto de `blockly` es un error. `highlight` acepta sólo `true`/`false`, y `side` acepta sólo `left`/`right`.
- En `style: blockly`, `propagate: true` agrega un `raise` después del `try`. Un `try` con `highlight: true` resalta su marco y los conectores entre sus partes marcadas.
- Un `for` con forma `VARS in ITERABLE` (o `en`) o forma explícita `{var, in}` (también `{var, en}`) se dibuja como un hexágono de preparación (`para cada … en …`) con salidas `siguiente` y `terminó` en el estilo clásico, y como `for … in …:` en `style: blockly`. Admite `blankVar: true` y `blankIn: true` para dejar en blanco por separado las variables o el iterable. Si el texto no se puede descomponer (por ejemplo, una pregunta manual), en clásico mantiene el rombo con `Sí`/`No` y en `blockly` muestra `for …:`.
- `break` y `continue` fuera de un lazo, y `return` sin el fin del diagrama (`end: false`), son errores.
- `try`: `except` es una lista de `{matches, do}` (`matches` es un tipo, una lista de tipos o nada); `else` necesita algún `except`, y un `try` necesita `except` o `finally`.
- Por ahora, un salto dentro de un `try` o un `try` dentro de otro no se dibujan.

## Ver también

[`complexity`](complexity.md), [`cost_table`](cost_table.md), [`trace_table`](trace_table.md), [`dp_table`](dp_table.md), [`dijkstra`](dijkstra.md)
