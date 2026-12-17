[Manual](../../README.md) › [Estructuras de datos y algoritmos](../README.md) › [Análisis de algoritmos](README.md)

# Tabla de traza (`trace_table`)

Dibuja una prueba de escritorio: columnas con las variables y una fila por paso. Las filas
que faltan hasta `rowCount` y los `null` quedan para completar. También dibuja las tablas de
traza de statics, con una secuencia de operaciones sobre una estructura de capacidad fija.

## Variantes

| `variant` | Qué dibuja |
| :--- | :--- |
| `stack` | Sólo cambia los rótulos por omisión, para trazas de una pila. |
| `program` | La prueba de escritorio de un programa: cada fila es `{step, stage, input, check, values, output, blanks}` y la tabla suma las columnas de etapa, paso, entrada, condición y salida que se usen. Una cadena vacía se ve como `''`, sin entrada o sin emisión como `—`, y `null` es un casillero para completar. |

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `trace_table` | Obligatorio. |
| `columns` | lista |  | Las columnas (las variables). |
| `rows` | lista |  | Las filas; `null` o una fila corta quedan para completar. |
| `rowCount` | número |  | Cantidad total de filas; las que faltan quedan vacías. |
| `operations` | lista |  | Las operaciones de cada fila, en la primera columna (o la traza de statics). |
| `operationHeader` | texto |  | Encabezado de la columna de operaciones. |
| `capacity` | número |  | En la traza de statics, la capacidad de la estructura. |
| `pointerHeader` | texto |  | En la traza de statics, el encabezado de la columna del puntero. |
| `pointerLabel` | texto |  | En la traza de statics, el nombre del puntero. |
| `showIndexHeader` | sí/no |  | En la traza de statics, muestra los índices `[0]`, `[1]`, … en el encabezado (por omisión `true`). |
| `variant` | texto | `stack`, `program` | Variante, ver arriba. |
| `blankValues` | sí/no |  | Deja los valores en blanco (en `program`, también la condición y la salida). |
| `condition` | texto |  | En `program`, el encabezado de la columna de la condición (por ejemplo `x != 0`). |
| `stepHeader` | texto |  | En `program`, el encabezado de la columna de pasos (por omisión `Paso`). |
| `inputHeader` | texto |  | En `program`, el encabezado de la entrada (por omisión `Entrada`). |
| `outputHeader` | texto |  | En `program`, el encabezado de la salida (por omisión `Salida`). |
| `outerHeader` | texto |  | En `program`, el encabezado de la columna de agrupación externa cuando las filas usan `group` u `outer` (por omisión `Externo`). |
| `highlightChanges` | sí/no |  | En `program`, resalta automáticamente las celdas cuyo valor cambió respecto de la fila anterior (también se puede marcar manualmente por fila con `changed`). |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

En `program`, `blanks` en una fila oculta esas celdas (`[output]`, `[check]`, o el nombre de
una variable): la respuesta no queda en el SVG.

Campos que dejan casilleros para completar: `blankValues`.

## Ejemplos

### Suma hasta leer 0

```yaml
type: trace_table
variant: program
title: "Suma hasta leer 0"
condition: "x != 0"
columns: [x, suma]
rows:
  - {stage: initial, step: "Primera lectura", input: 4, values: [4, 0]}
  - {stage: iteration, step: "Vuelta 1", check: true, values: [4, 4]}
  - {stage: iteration, step: "Lectura", input: 0, values: [0, 4]}
  - {stage: iteration, step: "Centinela", check: false, values: [0, 4]}
  - {stage: output, step: "Mostrar", output: 4}
```

[![Suma hasta leer 0](img/ks_cs_trace_table_programa.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogdHJhY2VfdGFibGUKdmFyaWFudDogcHJvZ3JhbQp0aXRsZTogIlN1bWEgaGFzdGEgbGVlciAwIgpjb25kaXRpb246ICJ4ICE9IDAiCmNvbHVtbnM6IFt4LCBzdW1hXQpyb3dzOgogIC0ge3N0YWdlOiBpbml0aWFsLCBzdGVwOiAiUHJpbWVyYSBsZWN0dXJhIiwgaW5wdXQ6IDQsIHZhbHVlczogWzQsIDBdfQogIC0ge3N0YWdlOiBpdGVyYXRpb24sIHN0ZXA6ICJWdWVsdGEgMSIsIGNoZWNrOiB0cnVlLCB2YWx1ZXM6IFs0LCA0XX0KICAtIHtzdGFnZTogaXRlcmF0aW9uLCBzdGVwOiAiTGVjdHVyYSIsIGlucHV0OiAwLCB2YWx1ZXM6IFswLCA0XX0KICAtIHtzdGFnZTogaXRlcmF0aW9uLCBzdGVwOiAiQ2VudGluZWxhIiwgY2hlY2s6IGZhbHNlLCB2YWx1ZXM6IFswLCA0XX0KICAtIHtzdGFnZTogb3V0cHV0LCBzdGVwOiAiTW9zdHJhciIsIG91dHB1dDogNH0K)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogdHJhY2VfdGFibGUKdmFyaWFudDogcHJvZ3JhbQp0aXRsZTogIlN1bWEgaGFzdGEgbGVlciAwIgpjb25kaXRpb246ICJ4ICE9IDAiCmNvbHVtbnM6IFt4LCBzdW1hXQpyb3dzOgogIC0ge3N0YWdlOiBpbml0aWFsLCBzdGVwOiAiUHJpbWVyYSBsZWN0dXJhIiwgaW5wdXQ6IDQsIHZhbHVlczogWzQsIDBdfQogIC0ge3N0YWdlOiBpdGVyYXRpb24sIHN0ZXA6ICJWdWVsdGEgMSIsIGNoZWNrOiB0cnVlLCB2YWx1ZXM6IFs0LCA0XX0KICAtIHtzdGFnZTogaXRlcmF0aW9uLCBzdGVwOiAiTGVjdHVyYSIsIGlucHV0OiAwLCB2YWx1ZXM6IFswLCA0XX0KICAtIHtzdGFnZTogaXRlcmF0aW9uLCBzdGVwOiAiQ2VudGluZWxhIiwgY2hlY2s6IGZhbHNlLCB2YWx1ZXM6IFswLCA0XX0KICAtIHtzdGFnZTogb3V0cHV0LCBzdGVwOiAiTW9zdHJhciIsIG91dHB1dDogNH0K) para explorarlo y modificarlo.

### Cero vueltas (para completar)

```yaml
type: trace_table
variant: program
title: "Cero vueltas (para completar)"
condition: "x != 0"
columns: [x, suma]
rows:
  - {step: "Primera lectura", input: 0, values: [0, 0]}
  - {step: "Condición", check: false, values: [0, null], blanks: [check]}
  - {step: "Mostrar", output: 0, blanks: [output]}
  - {step: "print('')", output: ""}
inkSaver: false
```

[![Cero vueltas (para completar)](img/ks_cs_trace_table_programa_blank.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogdHJhY2VfdGFibGUKdmFyaWFudDogcHJvZ3JhbQp0aXRsZTogIkNlcm8gdnVlbHRhcyAocGFyYSBjb21wbGV0YXIpIgpjb25kaXRpb246ICJ4ICE9IDAiCmNvbHVtbnM6IFt4LCBzdW1hXQpyb3dzOgogIC0ge3N0ZXA6ICJQcmltZXJhIGxlY3R1cmEiLCBpbnB1dDogMCwgdmFsdWVzOiBbMCwgMF19CiAgLSB7c3RlcDogIkNvbmRpY2nDs24iLCBjaGVjazogZmFsc2UsIHZhbHVlczogWzAsIG51bGxdLCBibGFua3M6IFtjaGVja119CiAgLSB7c3RlcDogIk1vc3RyYXIiLCBvdXRwdXQ6IDAsIGJsYW5rczogW291dHB1dF19CiAgLSB7c3RlcDogInByaW50KCcnKSIsIG91dHB1dDogIiJ9Cmlua1NhdmVyOiBmYWxzZQo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogdHJhY2VfdGFibGUKdmFyaWFudDogcHJvZ3JhbQp0aXRsZTogIkNlcm8gdnVlbHRhcyAocGFyYSBjb21wbGV0YXIpIgpjb25kaXRpb246ICJ4ICE9IDAiCmNvbHVtbnM6IFt4LCBzdW1hXQpyb3dzOgogIC0ge3N0ZXA6ICJQcmltZXJhIGxlY3R1cmEiLCBpbnB1dDogMCwgdmFsdWVzOiBbMCwgMF19CiAgLSB7c3RlcDogIkNvbmRpY2nDs24iLCBjaGVjazogZmFsc2UsIHZhbHVlczogWzAsIG51bGxdLCBibGFua3M6IFtjaGVja119CiAgLSB7c3RlcDogIk1vc3RyYXIiLCBvdXRwdXQ6IDAsIGJsYW5rczogW291dHB1dF19CiAgLSB7c3RlcDogInByaW50KCcnKSIsIG91dHB1dDogIiJ9Cmlua1NhdmVyOiBmYWxzZQo) para explorarlo y modificarlo.

### Tabla de seguimiento de variables

```yaml
type: trace_table
title: Tabla de seguimiento de variables
columns: ["i", "suma"]
rows: [[0, 7], [1, null]]
rowCount: 4
```

[![Tabla de seguimiento de variables](img/ks_cs_trace_table_variables.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogdHJhY2VfdGFibGUKdGl0bGU6IFRhYmxhIGRlIHNlZ3VpbWllbnRvIGRlIHZhcmlhYmxlcwpjb2x1bW5zOiBbImkiLCAic3VtYSJdCnJvd3M6IFtbMCwgN10sIFsxLCBudWxsXV0Kcm93Q291bnQ6IDQK)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogdHJhY2VfdGFibGUKdGl0bGU6IFRhYmxhIGRlIHNlZ3VpbWllbnRvIGRlIHZhcmlhYmxlcwpjb2x1bW5zOiBbImkiLCAic3VtYSJdCnJvd3M6IFtbMCwgN10sIFsxLCBudWxsXV0Kcm93Q291bnQ6IDQK) para explorarlo y modificarlo.

### Seguimiento de pila (statics)

```yaml
type: trace_table
title: Seguimiento de pila (statics)
variant: stack
capacity: 5
pointerLabel: "TOPE: ___"
operations: ["1. push(10)", "2. pop()"]
inkSaver: false
```

[![Seguimiento de pila (statics)](img/ks_cs_trace_table_statics_stack.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogdHJhY2VfdGFibGUKdGl0bGU6IFNlZ3VpbWllbnRvIGRlIHBpbGEgKHN0YXRpY3MpCnZhcmlhbnQ6IHN0YWNrCmNhcGFjaXR5OiA1CnBvaW50ZXJMYWJlbDogIlRPUEU6IF9fXyIKb3BlcmF0aW9uczogWyIxLiBwdXNoKDEwKSIsICIyLiBwb3AoKSJdCmlua1NhdmVyOiBmYWxzZQo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogdHJhY2VfdGFibGUKdGl0bGU6IFNlZ3VpbWllbnRvIGRlIHBpbGEgKHN0YXRpY3MpCnZhcmlhbnQ6IHN0YWNrCmNhcGFjaXR5OiA1CnBvaW50ZXJMYWJlbDogIlRPUEU6IF9fXyIKb3BlcmF0aW9uczogWyIxLiBwdXNoKDEwKSIsICIyLiBwb3AoKSJdCmlua1NhdmVyOiBmYWxzZQo) para explorarlo y modificarlo.

### Lazos anidados con cambios y saltos

```yaml
type: trace_table
variant: program
title: "Lazos anidados con cambios y saltos"
outerHeader: "Externo"
highlightChanges: true
columns: [i, j, suma]
rows:
  - { group: "i = 1", stage: iteration, values: [1, 1, 1] }
  - { group: "i = 1", stage: continue, values: [1, 2, 1] }
  - { group: "i = 2", stage: break, values: [2, 1, 3] }
```

[![Lazos anidados con cambios y saltos](img/ks_cs_trace_table_anidado_cambios.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogdHJhY2VfdGFibGUKdmFyaWFudDogcHJvZ3JhbQp0aXRsZTogIkxhem9zIGFuaWRhZG9zIGNvbiBjYW1iaW9zIHkgc2FsdG9zIgpvdXRlckhlYWRlcjogIkV4dGVybm8iCmhpZ2hsaWdodENoYW5nZXM6IHRydWUKY29sdW1uczogW2ksIGosIHN1bWFdCnJvd3M6CiAgLSB7IGdyb3VwOiAiaSA9IDEiLCBzdGFnZTogaXRlcmF0aW9uLCB2YWx1ZXM6IFsxLCAxLCAxXSB9CiAgLSB7IGdyb3VwOiAiaSA9IDEiLCBzdGFnZTogY29udGludWUsIHZhbHVlczogWzEsIDIsIDFdIH0KICAtIHsgZ3JvdXA6ICJpID0gMiIsIHN0YWdlOiBicmVhaywgdmFsdWVzOiBbMiwgMSwgM10gfQo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogdHJhY2VfdGFibGUKdmFyaWFudDogcHJvZ3JhbQp0aXRsZTogIkxhem9zIGFuaWRhZG9zIGNvbiBjYW1iaW9zIHkgc2FsdG9zIgpvdXRlckhlYWRlcjogIkV4dGVybm8iCmhpZ2hsaWdodENoYW5nZXM6IHRydWUKY29sdW1uczogW2ksIGosIHN1bWFdCnJvd3M6CiAgLSB7IGdyb3VwOiAiaSA9IDEiLCBzdGFnZTogaXRlcmF0aW9uLCB2YWx1ZXM6IFsxLCAxLCAxXSB9CiAgLSB7IGdyb3VwOiAiaSA9IDEiLCBzdGFnZTogY29udGludWUsIHZhbHVlczogWzEsIDIsIDFdIH0KICAtIHsgZ3JvdXA6ICJpID0gMiIsIHN0YWdlOiBicmVhaywgdmFsdWVzOiBbMiwgMSwgM10gfQo) para explorarlo y modificarlo.

## Notas

- En `program`, `stage` puede ser `initial` (estado inicial), `iteration` (iteración), `output` (salida) u otro texto; se escribe en la primera fila de cada tramo. Una fila sin `values` no muestra las variables.
- En `program` también valen las filas posicionales (una lista de valores).

## Ver también

[`complexity`](complexity.md), [`flowchart`](flowchart.md), [`cost_table`](cost_table.md), [`dp_table`](dp_table.md), [`dijkstra`](dijkstra.md)
