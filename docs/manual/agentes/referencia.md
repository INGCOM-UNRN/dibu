[Guía para agentes](README.md)

# Referencia de los tipos de dibu

Los 102 tipos, con todos sus campos. Los valores admitidos y por defecto salen del código; los ejemplos se dibujan sin errores y pasan `validar.py` sin avisos. Además de los campos de cada tipo, todos aceptan `title`, `subtitle`, `id`, `inkSaver` y `theme`.

- **Estructuras de datos y algoritmos**: [`array`](#array), [`matrix`](#matrix), [`linked_list`](#linked_list), [`stack`](#stack), [`queue`](#queue), [`call_stack`](#call_stack), [`call_tree`](#call_tree), [`scopes`](#scopes), [`struct`](#struct), [`byte_layout`](#byte_layout), [`object_heap`](#object_heap), [`adt`](#adt), [`tree`](#tree), [`heap`](#heap), [`avl`](#avl), [`bplus_tree`](#bplus_tree), [`hash_table`](#hash_table), [`complexity`](#complexity), [`flowchart`](#flowchart), [`cost_table`](#cost_table), [`trace_table`](#trace_table), [`dp_table`](#dp_table), [`dijkstra`](#dijkstra), [`turing`](#turing), [`code_anatomy`](#code_anatomy), [`expr_eval`](#expr_eval), [`func_box`](#func_box), [`sequence_op`](#sequence_op), [`format_grid`](#format_grid), [`exception_flow`](#exception_flow), [`memory_map`](#memory_map), [`heap_allocator`](#heap_allocator), [`bitwise_op`](#bitwise_op), [`stream_io`](#stream_io), [`contract_box`](#contract_box), [`concurrency_timeline`](#concurrency_timeline), [`generics_variance`](#generics_variance), [`vtable`](#vtable), [`graph`](#graph), [`trie`](#trie), [`disjoint_set`](#disjoint_set), [`io_pipeline`](#io_pipeline), [`flame_graph`](#flame_graph)
- **Sistemas de computación**: [`truth_table`](#truth_table), [`karnaugh`](#karnaugh), [`logic_circuit`](#logic_circuit), [`pipeline`](#pipeline), [`ieee754`](#ieee754), [`cache`](#cache), [`cpu_scheduling`](#cpu_scheduling), [`page_table`](#page_table), [`page_replacement`](#page_replacement), [`subnetting`](#subnetting), [`transaction_schedule`](#transaction_schedule)
- **Control de procesos**: [`block_diagram`](#block_diagram), [`time_response`](#time_response), [`bode`](#bode), [`nyquist`](#nyquist), [`pole_zero`](#pole_zero), [`root_locus`](#root_locus), [`instrumentation`](#instrumentation), [`ladder`](#ladder), [`grafcet`](#grafcet), [`cause_effect`](#cause_effect), [`loop_diagram`](#loop_diagram), [`single_line`](#single_line), [`fault_tree`](#fault_tree), [`attack_tree`](#attack_tree), [`ics_zone`](#ics_zone)
- **Química**: [`molecule`](#molecule), [`vsepr`](#vsepr), [`orbitals`](#orbitals), [`unit_cell`](#unit_cell), [`reaction`](#reaction), [`energy_profile`](#energy_profile), [`kinetics`](#kinetics), [`phase_diagram`](#phase_diagram), [`heating_curve`](#heating_curve), [`titration`](#titration), [`speciation`](#speciation), [`spectrum`](#spectrum), [`galvanic_cell`](#galvanic_cell), [`latimer`](#latimer), [`frost`](#frost), [`newman`](#newman), [`chair`](#chair), [`fischer`](#fischer), [`crystal_field`](#crystal_field), [`complex`](#complex), [`born_haber`](#born_haber)
- **Matemática aplicada**: [`signal`](#signal), [`convolution`](#convolution), [`fourier`](#fourier), [`sampling`](#sampling), [`distribution`](#distribution), [`venn`](#venn), [`number_line`](#number_line), [`geometry`](#geometry), [`vector_2d`](#vector_2d), [`circuit`](#circuit), [`phasor`](#phasor)
- **Láminas de página completa**: [`process`](#process)

<a id="array"></a>

## `array`: Arreglo

*Estructuras de datos y algoritmos › Estructuras lineales.* Arreglos en memoria, con índices, direcciones, offsets, punteros que los recorren y su límite excluido, cadenas de C y secuencias de Python con sus cortes.

Dibuja un arreglo como una fila de celdas contiguas, con el índice de cada una y,
opcionalmente, su dirección de memoria y su offset desde el comienzo. Los punteros o índices
que lo recorren se dibujan como flechas sobre la celda a la que apuntan; uno en la posición
`n` señala el límite excluido (`a + n`), en el borde derecho y sin una celda `a[n]`. `range`
marca un intervalo semiabierto `[start, stop)`. Con `variant: c_string`, un arreglo de `char`
con su terminador; con `variant: python_sequence`, una lista, tupla o cadena de Python, con
índices negativos, fronteras y un corte (`slice`).

**Calcula:** La dirección de cada celda a partir de `baseAddr` y del tamaño del elemento (`typeSize`). En `python_sequence`, las celdas que elige un corte, con las reglas de `slice.indices(n)`: los límites fuera de rango se ajustan, y el resultado se escribe como en Python (`[4, 1]`, `(4,)`, `'aloh'`).

| `variant` | Qué dibuja |
| :--- | :--- |
| `c_string` | Una cadena de C en un arreglo de `capacity` bytes: el primer `'\0'` fija la longitud (`strlen`), los bytes declarados después del terminador se ven atenuados y la capacidad sin datos declarados, punteada. Sin terminador dentro de la capacidad, lo dice y no muestra un `strlen`. `char s[4] = "hola"` (con `text` y `capacity: 4`) no lleva terminador, como en C. |
| `python_sequence` | Una secuencia de Python (`kind`): el índice positivo y, con `showNegativeIndices`, el negativo de cada elemento; con `showBoundaries`, las fronteras entre celdas (de `0` a `n`). Con `slice`, resalta las celdas elegidas, numera el orden de visita si el paso no es 1, marca el inicio y el fin (el límite excluido) y escribe el resultado. |

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `header` | objeto |  | El struct descriptor a la izquierda (una pila o una cola sobre el arreglo): `name`, `type` y `fields` (`"elementos -> 0"` con una flecha a esa celda, `"tope = 3"`). |
| `circular` | sí/no |  | Una flecha de la última celda a la primera, con `índice % N`: una cola circular sobre el arreglo. |
| `values` | lista o texto |  | Los valores, en orden. Un valor vacío (`""`) deja la celda sin contenido. |
| `capacity` | número |  | Cantidad total de celdas; las que sobran después de `values` se dibujan vacías (el espacio reservado sin usar). |
| `pointers` | texto |  | Punteros o índices sobre el arreglo, como texto `"p:0, q:3"` (nombre y posición). La posición `n` (una más que la última celda) es el límite excluido: se marca en el borde, sin una celda. |
| `range` | objeto |  | Un intervalo semiabierto `{start, stop, label, order, blank}` debajo de las celdas: `[` en el inicio (incluido) y `)` en el fin (excluido), de `0` a `n`; `start` igual a `stop` es el intervalo vacío. `order: true` (o `reverse`) numera el orden de visita; `blank: true` lo deja para dibujar. |
| `showIndices` | sí/no |  | Muestra el índice de cada celda (por omisión, sí). |
| `showAddresses` | sí/no |  | Muestra la dirección de cada celda. |
| `showOffsets` | sí/no |  | Muestra el desplazamiento en bytes de cada celda respecto del comienzo. |
| `baseAddr` | número |  | Dirección de la primera celda, en hexadecimal (`0x1000`) o simbólica (`"@A"`). |
| `typeSize` | número |  | Tamaño de cada elemento en bytes (por omisión 4, un `int`). |
| `blankValues` | sí/no |  | Deja los valores en blanco, para completar. |
| `blankAddrs` | sí/no |  | Deja las direcciones en blanco, para calcularlas. |
| `variant` | texto | `c_string`, `python_sequence`, `pointer_arith`, `dynamic_array`, `stream_buffer` | Variante, ver arriba. |
| `text` | texto |  | En `c_string`, la cadena (ASCII); se le agrega el terminador si entra en `capacity`. |
| `bytes` | lista |  | En `c_string`, los bytes uno por uno: un carácter (`'a'`), `'\0'` o `0` (el terminador), `'\n'`, un número de 0 a 255, o `null` (una posición sin dato declarado). |
| `blank` | lista |  | En `c_string`, los índices de las celdas que se dejan en blanco, para completar. |
| `blankLength` | sí/no |  | En `c_string`, deja en blanco la longitud (`strlen`) y las bandas que la delatan. |
| `kind` | texto |  | En `python_sequence`: `list` (por omisión), `tuple` o `str`. En `str`, `values` es un texto y cada celda es un carácter; un espacio se ve como `␣`. |
| `name` | texto |  | En `python_sequence` y `c_string`, el nombre de la variable (por omisión `a`, `t` o `s`). |
| `showNegativeIndices` | sí/no |  | En `python_sequence`, el índice negativo de cada elemento. |
| `showBoundaries` | sí/no |  | En `python_sequence`, las fronteras entre celdas, de `0` a `n`. |
| `slice` | objeto |  | Un corte `{start, stop, step, blankSelection}`; cualquiera se puede omitir, y `{step: -1}` es `[::-1]`. El paso 0 es un error. En `python_sequence` o arreglo estándar resalta las celdas elegidas y dibuja arcos direccionales cuando `step != 1`. |
| `dualIndices` | sí/no |  | Muestra índices positivos arriba (`0..n-1`) y negativos abajo (`-n..-1`). |
| `cursor` | objeto |  | Cursor de iteración `{index, label}` o `{before, after, removed, label}` para ilustrar `for x in lista` y mutaciones al iterar. |
| `basePtr` | texto |  | En `pointer_arith`, nombre del puntero base (por omisión `p`). |
| `showGarbage` | sí/no |  | En `c_string`, muestra `?` (basura) en las celdas no inicializadas. |
| `showSizeof` | sí/no |  | En `c_string`, agrega una llave inferior con `sizeof(nombre) = capacity`. |
| `size` | número |  | En `dynamic_array`, cantidad de elementos ocupados (`0..size-1`). |
| `credits` | lista |  | En `dynamic_array`, monedas/créditos amortizados sobre cada celda. |
| `pos` | número |  | En `stream_buffer`, posición actual del cursor. |
| `cursorLabel` | texto |  | En `stream_buffer`, rótulo del cursor (por omisión `pos`). |
| `buffer` | texto |  | En `stream_buffer`, alias de `text`. |

**Modo ejercicio:** En `python_sequence`, `slice` con `blankSelection: true` deja el corte para resolver: se ve la
expresión (`a[-4:-1:2]`) y un casillero para el resultado. Campos: `blankValues`, `blankAddrs`, `blank`, `blankLength`.

Ejemplo: Arreglo v[0..2] con <p & q> → α·β

```yaml
type: array
title: "Arreglo v[0..2] con <p & q> → α·β"
values: [3, 1, 4]
pointers: "p:0, q:2"
showAddresses: true
showOffsets: true
```

Ejemplo: Arreglo para completar

```yaml
type: array
title: Arreglo para completar
values: [41, 42]
blankValues: true
inkSaver: false
```

Ejemplo: Cola circular sobre arreglo, con su struct

```yaml
type: array
title: "Cola circular sobre arreglo, con su struct"
values: ["", 15, 27, 41, 56, ""]
pointers: "frente:1, final:5"
circular: true
header:
  name: struct cola
  fields: ["elementos -> 0", "frente = 1", "final = 5", "tamanio = 4", "capacidad = 6"]
```

Ejemplo: Corte con paso: a[-4:-1:2]

```yaml
type: array
title: "Corte con paso: a[-4:-1:2]"
variant: python_sequence
kind: list
values: [2, 4, 7, 1, 8]
showNegativeIndices: true
showBoundaries: true
slice: {start: -4, stop: -1, step: 2}
```

Ejemplo: Corte de una cadena (para completar)

```yaml
type: array
title: Corte de una cadena (para completar)
variant: python_sequence
kind: str
values: "hola mundo"
showNegativeIndices: true
slice: {step: -2, blankSelection: true}
inkSaver: false
```

Ejemplo: Recorrido de [a+1, a+n): fin señala el límite excluido

```yaml
type: array
title: "Recorrido de [a+1, a+n): fin señala el límite excluido"
values: [3, 1, 4, 1, 5]
pointers: "p:1, fin:5"
range: {start: 1, stop: 5, label: "[a+1, a+n)", order: true}
```

Ejemplo: Cadena terminada con espacio sobrante y cursores

```yaml
type: array
variant: c_string
title: "Cadena terminada con espacio sobrante y cursores"
name: s
bytes: ['h', 'o', 'l', 'a', '\0', 'x', null, null]
pointers: "w:1, r:2"
```

Ejemplo: a, \0, b, \0 (para completar)

```yaml
type: array
variant: c_string
title: "a, \\0, b, \\0 (para completar)"
bytes: ['a', 0, 'b', 0]
blank: [1]
blankLength: true
inkSaver: false
```

Ejemplo: Índices duales, slice con paso negativo y cursor

```yaml
type: array
title: "Índices duales, slice con paso negativo y cursor"
values: [10, 20, 30, 40]
dualIndices: true
slice: { start: 3, stop: null, step: -2 }
cursor: { before: 1, after: 2, removed: 1, label: "for x" }
```

Ejemplo: Aritmética de punteros (+ i * sizeof(int))

```yaml
type: array
variant: pointer_arith
title: "Aritmética de punteros (+ i * sizeof(int))"
values: [10, 20, 30, 40]
typeSize: 4
basePtr: p
```

Ejemplo: strlen vs sizeof y celdas sin inicializar

```yaml
type: array
variant: c_string
title: "strlen vs sizeof y celdas sin inicializar"
text: "hi"
capacity: 6
showGarbage: true
showSizeof: true
```

Ejemplo: ArrayList: size vs capacity y créditos amortizados

```yaml
type: array
variant: dynamic_array
title: "ArrayList: size vs capacity y créditos amortizados"
values: [10, 20, 30]
size: 3
capacity: 6
credits: [0, 0, 2]
```

Ejemplo: Búfer de Scanner y salto de línea residual

```yaml
type: array
variant: stream_buffer
title: "Búfer de Scanner y salto de línea residual"
text: "25\nJuan\n"
pos: 2
cursorLabel: "nextInt()"
```

- Para un arreglo de dos dimensiones, ver [`matrix`](#matrix).
- En `python_sequence` no hay direcciones de memoria; hasta 16 elementos. En `c_string`, hasta 24 bytes.

<a id="matrix"></a>

## `matrix`: Matriz

*Estructuras de datos y algoritmos › Estructuras lineales.* Matrices estáticas, dinámicas, dentadas, planas, con punteros a filas de un solo bloque y de Java, como están en memoria, y el mapeo de una matriz de C a su arreglo plano.

Dibuja una matriz y cómo está guardada en memoria. La estática muestra la declaración
(`int m[3][4]`) y, con `showAddresses`, la dirección de cada celda en orden de filas; la
dinámica, el puntero, el arreglo de punteros a filas y cada fila; la dentada, filas de distinto
largo con el arreglo de largos o un centinela; la plana, un único bloque contiguo con la cuenta
`m[i * C + j]`; el mapeo, la vista lógica arriba y el arreglo plano abajo, con el tramo que
ocupa cada fila y la cuenta de cada celda elegida; la de Java, un arreglo de arreglos (`int[][]`) con cada fila como objeto aparte.

**Calcula:** La dirección de cada celda en orden de filas. En la plana, el índice lineal de cada `(i, j)`. En el mapeo, el tramo de cada fila (o columna) y, para cada celda de `trace`, `k = i * C + j` y su dirección. En la dentada, el arreglo de largos a partir de las filas.

| `variant` | Qué dibuja |
| :--- | :--- |
| `static` | Por omisión. `int m[F][C]` en un bloque, con `showLinear` también fila por fila en memoria. |
| `dynamic` | Un `int **`: el puntero, el arreglo de punteros a filas y cada fila por separado; `null` es un puntero a NULL. |
| `jagged` | Dinámica con filas de distinto largo, con el arreglo de largos (`showLengths`) o un `sentinel` al final de cada fila. |
| `flat` | Un `int *` con `F * C` elementos contiguos: cada celda con su índice `[k]` y su `(i, j)`. |
| `mapping` | La matriz como la piensa el programa y como está en memoria, una fila detrás de la otra: cada fila ocupa un tramo del arreglo (`fila 1: [3..5]`). Las celdas de `trace` llevan una flecha a su lugar y la cuenta (`m[1][2] → k = 1 * 3 + 2 = 5 → 0x1000 + 5 * 4 = 0x1014`). Con `storage: heap` es un `int *` de `malloc` y la cuenta se escribe `m[1 * 3 + 2]`; con `order: column`, el orden por columnas (`k = j * F + i`), para comparar. |
| `row_pointers` | Un `int **` con una tabla de punteros a filas y un solo bloque de `F * C` datos: `m[i]` apunta al índice `i * C` del bloque (para 2×3, la fila 1 empieza en el 3). Son dos reservas y se liberan las dos (`free(m[0]); free(m);`). Para comparar con `dynamic`, que reserva cada fila por separado. |
| `java` | Un `int[][]` de Java: la variable refiere al arreglo exterior, que guarda una referencia por fila; cada fila es un objeto con su `length`. `null` es una referencia nula y `[]`, una fila de largo cero; `values: []` es un arreglo exterior vacío. |

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `values` | lista |  | Lista de filas (o lista plana junto con `cols`). En la dinámica, `null` es una fila que es NULL; en la de Java, una referencia `null`, y `[]` una fila de largo cero. |
| `rows` | número |  | Cantidad de filas, si no salen de `values` (de 1 a 10). |
| `cols` | número |  | Cantidad de columnas (de 1 a 10). |
| `variant` | texto | `static`, `dynamic`, `jagged`, `flat`, `mapping`, `row_pointers`, `java`, `multiply`, `3d_slice` | Variante, ver arriba. |
| `name` | texto |  | Nombre de la variable (por omisión `m`). |
| `elementType` | texto |  | Tipo de los elementos, para la declaración (por omisión `int`). |
| `typeSize` | número |  | Tamaño de cada elemento en bytes. |
| `showIndices` | sí/no |  | Muestra los índices de filas y columnas. |
| `showAddresses` | sí/no |  | Muestra la dirección de cada celda. |
| `baseAddr` | texto |  | Dirección de la primera celda (o del bloque, en la plana). |
| `rowAddresses` | lista |  | En la dinámica, la dirección de cada fila. |
| `rowsBaseAddr` | número |  | En la dinámica, la dirección del arreglo de punteros a filas. |
| `highlight` | lista |  | Celdas resaltadas, como `"1,2; 0,0"` o `[[1, 2]]`. |
| `highlightRows` | lista |  | Filas resaltadas. |
| `highlightCols` | lista |  | Columnas resaltadas. |
| `blankValues` | sí/no |  | Deja los valores en blanco. |
| `blankAddrs` | sí/no |  | Deja las direcciones en blanco. |
| `blankPointers` | sí/no |  | En `row_pointers`, deja la tabla de punteros sin flechas, para deducir a qué índice apunta cada fila. |
| `showLinear` | sí/no |  | En la estática, dibuja además la matriz como está en memoria, una fila detrás de la otra. |
| `showLengths` | sí/no |  | En la dentada, el arreglo de largos (por omisión, sí). |
| `lengths` | lista |  | En la dentada, los largos, si no salen de las filas. |
| `lengthsName` | texto |  | Nombre del arreglo de largos. |
| `lengthsType` | texto |  | Tipo de los largos (por omisión `size_t`). |
| `lengthsAddr` | texto |  | Dirección del arreglo de largos. |
| `blankLengths` | sí/no |  | Deja los largos en blanco (en la de Java, cada `length`). |
| `sentinel` | texto |  | En la dentada, un valor centinela al final de cada fila, como `"'\\0'"` o `-1`. |
| `showCoords` | sí/no |  | En la plana y en el mapeo, el `(i, j)` de cada celda (por omisión, sí). |
| `showFormula` | sí/no |  | En la plana, la fórmula `m[i * C + j]`; en el mapeo, `k = i * C + j` y la inversa (por omisión, sí). |
| `storage` | texto |  | En el mapeo, `static` (por omisión, `int m[F][C]`) o `heap` (`int *m = malloc(F * C * sizeof(int))`). |
| `order` | texto |  | En el mapeo, `row` (por omisión, el de C) o `column`, sólo con `storage: heap`. |
| `trace` | texto o lista |  | En el mapeo, las celdas que se siguen hasta el arreglo, como `"1,2; 0,1"` o `[[1, 2]]`. |
| `blankMapping` | sí/no |  | En el mapeo, deja para completar el arreglo plano: los valores, los `(i, j)`, los tramos, las flechas y el resultado de las cuentas. |
| `showLogical` | sí/no |  | En la plana, agrega la matriz como la piensa el programa. |
| `zones` | sí/no |  | Enmarca el stack y el heap; `true` usa esos títulos, o `{stack, heap}` con títulos propios. |
| `owner` | objeto |  | Una estructura dueña de la matriz en lugar del puntero: `name`, `type` y `fields` (`"filas -> rows"`, `"largos -> lengths"`). |
| `a` | lista |  | En `multiply`, la matriz izquierda A (`m×k`). |
| `b` | lista |  | En `multiply`, la matriz derecha B (`k×n`). |
| `highlightRow` | número |  | En `multiply`, la fila resaltada de A (por omisión 0). |
| `highlightCol` | número |  | En `multiply`, la columna resaltada de B (por omisión 0). |
| `layers` | lista |  | En `3d_slice`, lista de capas 2D (`m[Z][Y][X]`). |
| `highlightLayer` | número |  | En `3d_slice`, índice de la capa resaltada. |

**Modo ejercicio:** Campos: `blankValues`, `blankAddrs`, `blankPointers`, `blankLengths`, `blankMapping`.

Ejemplo: Matriz estática row-major

```yaml
type: matrix
title: Matriz estática row-major
values: [[1, 2, 3], [4, 5, 6]]
baseAddr: "0x1000"
typeSize: 4
showAddresses: true
showLinear: true
highlight: [[0, 0], [1, 2]]
```

Ejemplo: Punteros a filas de un solo bloque (2×3)

```yaml
type: matrix
variant: row_pointers
title: "Punteros a filas de un solo bloque (2×3)"
values: [[1, 2, 3], [4, 5, 6]]
```

Ejemplo: ¿A qué índice apunta cada fila? (para completar)

```yaml
type: matrix
variant: row_pointers
title: "¿A qué índice apunta cada fila? (para completar)"
rows: 3
cols: 2
blankPointers: true
blankValues: true
inkSaver: false
```

Ejemplo: Matriz dentada con dueña y zonas

```yaml
type: matrix
title: Matriz dentada con dueña y zonas
variant: jagged
name: filas
values: [[4, 8], [9]]
showAddresses: true
baseAddr: "@F"
rowAddresses: ["@R0", "@R1"]
lengthsType: int
lengthsAddr: "@L"
zones: true
owner:
  name: d
  type: dentada_t
  fields:
    - "n = 2"
    - "largos -> lengths"
    - "filas -> rows"
```

Ejemplo: Matriz plana con vista lógica

```yaml
type: matrix
title: Matriz plana con vista lógica
variant: flat
values: [[1, 2], [3, 4]]
showLogical: true
showAddresses: true
inkSaver: false
```

Ejemplo: int m[2][3] como arreglo plano

```yaml
type: matrix
title: int m[2][3] como arreglo plano
variant: mapping
values: [[1, 2, 3], [4, 5, 6]]
showAddresses: true
trace: "1,2; 0,1"
```

Ejemplo: Por columnas, para completar el mapeo

```yaml
type: matrix
title: Por columnas, para completar el mapeo
variant: mapping
storage: heap
order: column
name: a
elementType: double
typeSize: 8
values: [[1.5, 2, 3], [4, 5, 6]]
showAddresses: true
trace: [[1, 2]]
blankMapping: true
```

Ejemplo: Arreglo de arreglos en Java

```yaml
type: matrix
title: "Arreglo de arreglos en Java"
variant: java
name: matriz
values:
  - [1, 2, 3]
  - [4]
  - null
  - []
zones: true
```

Ejemplo: Arreglo exterior de largo cero (para completar)

```yaml
type: matrix
title: Arreglo exterior de largo cero (para completar)
variant: java
name: vacia
values: []
blankLengths: true
inkSaver: false
```

Ejemplo: Multiplicación de matrices A × B = C

```yaml
type: matrix
variant: multiply
title: "Multiplicación de matrices A × B = C"
a: [[1, 2, 3], [4, 5, 6]]
b: [[7, 8], [9, 10], [11, 12]]
highlightRow: 0
highlightCol: 1
```

Ejemplo: Matriz tridimensional por capas

```yaml
type: matrix
variant: 3d_slice
title: "Matriz tridimensional por capas"
layers:
  - [[1, 2], [3, 4]]
  - [[5, 6], [7, 8]]
highlightLayer: 1
```

- El máximo es 10 filas por 10 columnas; en la plana, en el mapeo y en `row_pointers`, 24 celdas.
- Para una reserva parcial de filas (un `malloc` que falla a mitad de camino), ver [`object_heap`](#object_heap) con `variant: c` y un instante por paso.
- Las direcciones simbólicas (`"@F"`) van entre comillas en YAML.

<a id="linked_list"></a>

## `linked_list`: Lista enlazada

*Estructuras de datos y algoritmos › Estructuras lineales.* Listas simples, dobles y circulares, con direcciones, cursores y estructura cabecera.

Dibuja los nodos de una lista enlazada con su valor y el puntero al siguiente (y al anterior,
en las dobles), la cabeza y los cursores que la recorren. Puede mostrar dónde vive cada cosa:
la cabeza o una estructura cabecera en el stack y los nodos en el heap.

| `variant` | Qué dibuja |
| :--- | :--- |
| `singly` | Por omisión. Cada nodo apunta al siguiente; el último, a NULL. |
| `doubly` | Cada nodo apunta al siguiente y al anterior. |
| `circular` | El último apunta al primero. |
| `circular_doubly` | Doble y circular. |

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `values` | lista |  | Los valores de los nodos, en orden (hasta 7). `[]` es la lista vacía. |
| `variant` | texto | `singly`, `doubly`, `circular`, `circular_doubly` | Variante, ver arriba. |
| `addresses` | lista |  | La dirección de cada nodo (hexadecimal o simbólica, como `"@N1"`). |
| `headLabel` | texto |  | El rótulo de la cabeza (por omisión `HEAD`). |
| `pointers` | texto |  | Cursores sobre la lista, como `"ant:0, actual:1"`. |
| `drawArrows` | sí/no |  | Dibuja las flechas entre nodos (por omisión, sí). |
| `nodeType` | texto |  | Rotula cada nodo con su tipo, `@N1 (nodo_t)`. |
| `header` | objeto |  | Una estructura cabecera en lugar de la cabeza: `name`, `type` y `fields` (`"primero -> 0"`, `"cant = 3"`). |
| `zones` | objeto |  | Enmarca el stack y el heap; `true` o `{stack, heap}` con títulos propios. |
| `blankValues` | sí/no |  | Deja los valores en blanco. |
| `blankNextAddrs` | sí/no |  | Deja en blanco las direcciones de los punteros al siguiente. |

**Modo ejercicio:** Campos: `blankValues`, `blankNextAddrs`.

Ejemplo: Lista enlazada con cabecera y zonas

```yaml
type: linked_list
title: Lista enlazada con cabecera y zonas
values: [12, 25, 8]
addresses: ["@N1", "@N2", "@N3"]
nodeType: nodo_t
zones:
  stack: "Stack: main"
  heap: Heap
header:
  name: mi_lista
  type: lista_t
  fields:
    - "primero -> 0"
    - "ultimo -> 2"
    - "cant = 3"
```

Ejemplo: Lista circular doblemente enlazada

```yaml
type: linked_list
title: Lista circular doblemente enlazada
variant: circular_doubly
values: ["α", "β", "γ"]
pointers: "actual:1"
inkSaver: false
```

<a id="stack"></a>

## `stack`: Pila

*Estructuras de datos y algoritmos › Estructuras lineales.* Pilas en arreglo, con el tope, y su evolución paso a paso.

Dibuja una pila de abajo hacia arriba, con el tope marcado. Con `layout: vertical_multi`
muestra varios momentos de la misma pila uno al lado del otro, para seguir una secuencia de
apilar y desapilar.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `values` | lista |  | Los valores desde la base hasta el tope. Con `vertical_multi`, una lista de estados. |
| `capacity` | número |  | Cantidad de lugares de la pila; los libres se dibujan vacíos. |
| `topIndex` | número |  | Índice del tope, si no es el último valor. |
| `topLabel` | texto |  | Rótulo del tope (por omisión `tope`). |
| `label` | texto |  | Rótulo de la pila. |
| `layout` | texto |  | `vertical_multi` dibuja varios estados uno al lado del otro. |
| `traceLabels` | lista |  | Con `vertical_multi`, el rótulo de cada estado (por ejemplo, la operación). |
| `showAddresses` | sí/no |  | Muestra la dirección de cada lugar. |
| `baseAddr` | número |  | Dirección de la base. |
| `typeSize` | número |  | Tamaño de cada elemento en bytes. |
| `blankValues` | sí/no |  | Deja los valores en blanco. |
| `blankPointers` | sí/no |  | Deja el tope en blanco. |

**Modo ejercicio:** Campos: `blankValues`, `blankPointers`.

Ejemplo: Pila con traza vertical

```yaml
type: stack
title: Pila con traza vertical
layout: vertical_multi
values: [1]
traceLabels: ["Inicio", "push(2)", "pop()"]
```

<a id="queue"></a>

## `queue`: Cola

*Estructuras de datos y algoritmos › Estructuras lineales.* Colas lineales y circulares, con frente y final o con frente y cantidad, y deques circulares.

Dibuja una cola en arreglo con los índices de frente y final. La circular se dibuja como un
anillo y, con `showPanel`, con un panel que resume frente, final y cantidad. Las variantes
`ring` y `deque` usan otra convención: la capacidad, el índice del frente y los valores en
orden lógico; dibu ubica cada valor en su celda física, con la vuelta del índice.

**Calcula:** En `ring` y `deque`: la celda de cada valor, `(frente + k) % N`; la cantidad (el largo de `values`); el último ocupado, `(frente + cantidad - 1) % N`, y el siguiente para agregar al final, `(frente + cantidad) % N`, que en una cola llena coincide con el frente.

| `variant` | Qué dibuja |
| :--- | :--- |
| `linear` | Por omisión. Un arreglo con frente y final. |
| `circular` | Un anillo de `capacity` lugares, con `values` en orden físico (`values[i]` en la celda `i`) y `FINAL` como el último insertado. |
| `ring` | Una cola circular por frente y cantidad, con `values` en orden lógico, el orden de cada valor y un panel con frente, cantidad, último y siguiente, y encolar y desencolar. |
| `deque` | Como `ring`, con las operaciones de una deque (agregar y quitar en los dos extremos). |

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `values` | lista |  | Los valores en la cola, del frente al final. En `circular`, en orden físico; en `ring` y `deque`, en orden lógico (el primero va en `frontIndex`). |
| `variant` | texto | `linear`, `circular`, `ring`, `circular_buffer`, `deque` | Variante, ver arriba. |
| `capacity` | número |  | Cantidad de lugares. |
| `frontIndex` | número |  | Índice del frente. |
| `rearIndex` | número |  | Índice del final. |
| `showPanel` | sí/no |  | En la circular, un panel con frente, final y cantidad. |
| `blankValues` | sí/no |  | Deja los valores en blanco. |
| `blankPointers` | sí/no |  | Deja frente y final en blanco. |
| `blank` | lista |  | En `ring` y `deque`, lo que se deja en blanco, por separado: `front`, `last`, `count`, `next`, `values` y `order`. |

**Modo ejercicio:** Campos: `blankValues`, `blankPointers`, `blank`.

Ejemplo: Cola circular en arreglo de capacidad 8

```yaml
type: queue
title: Cola circular en arreglo de capacidad 8
variant: circular
capacity: 8
frontIndex: 5
rearIndex: 1
inkSaver: false
```

Ejemplo: Cola envuelta: capacidad 5, frente 4

```yaml
type: queue
variant: ring
title: "Cola envuelta: capacidad 5, frente 4"
capacity: 5
frontIndex: 4
values: [7, 9]
```

Ejemplo: Deque llena (para completar último y cantidad)

```yaml
type: queue
variant: deque
title: "Deque llena (para completar último y cantidad)"
capacity: 4
frontIndex: 2
values: [1, 2, 3, 4]
blank: [last, count, order]
inkSaver: false
```

<a id="call_stack"></a>

## `call_stack`: Pila de llamadas

*Estructuras de datos y algoritmos › Memoria, tipos y recursión.* Los marcos de activación de una ejecución, con parámetros, variables y punteros entre marcos.

Dibuja los marcos de activación desde `main` (abajo) hasta el tope, que se resalta. Los
parámetros van en negrita y figuran en el título del marco. Con `steps`, la pila aparece en
varios momentos alineados en la base; un marco con `popped: true` y `returns` es el que acaba
de retornar y se dibuja punteado.

**Calcula:** Las direcciones de las variables, desde `baseAddr` hacia abajo, según el tamaño de cada una.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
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

**Modo ejercicio:** Campos: `blankValues`, `blankAddrs`.

Ejemplo: Marcos de activación con punteros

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

Ejemplo: Pila de llamadas por pasos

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

Ejemplo: Pasaje por valor (copia) vs puntero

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

Ejemplo: Desenrollado de pila con try/catch/finally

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

- Hasta 10 marcos.
- El árbol de las llamadas recursivas es [`call_tree`](#call_tree).

<a id="call_tree"></a>

## `call_tree`: Árbol de llamadas

*Estructuras de datos y algoritmos › Memoria, tipos y recursión.* Las llamadas de una función recursiva, su orden, sus resultados y el costo por nivel, y las de divide y vencerás con sus subarreglos y la fusión.

Dibuja el árbol de llamadas de una función recursiva con lo que devuelve cada una. Sirve para
seguir la ejecución (`showOrder` numera el orden), para mostrar subproblemas repetidos
(`highlight`) y para resolver una recurrencia sumando el costo de cada nivel. Con `values`, cada
nodo es un pequeño arreglo; con `layout: split_merge`, debajo de la división va la fase de
fusión, de las hojas al arreglo ordenado.

**Calcula:** En `split_merge`, la fusión de cada nodo que no trae `merged`: los resultados de sus hijos, ordenados (como números si todos lo son). Una hoja se fusiona tal cual. En el árbol, `merged` se escribe como lo que devuelve la llamada; si alguna lo trae, cada hoja (el caso base) devuelve su propio arreglo.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `root` | objeto |  | La llamada inicial: `call`, `returns`, `children` (las llamadas que hace) y `blank`; además `values` (el subarreglo de la llamada, como una fila de celdas; con él, `call` es opcional) y `merged` (el resultado de la fusión). Hasta 40 llamadas y 16 valores por nodo. |
| `layout` | texto |  | `tree` (por omisión) o `split_merge`: divide y vencerás, con la división hacia abajo y, debajo, la fusión como un árbol espejado. Cada nodo necesita `values`. |
| `blankMerged` | sí/no |  | En `split_merge`, deja en blanco los resultados de la fusión. |
| `showOrder` | sí/no |  | Numera las llamadas en el orden en que se hacen. |
| `highlight` | lista |  | Llamadas resaltadas, por su texto (por ejemplo `["fib(1)"]`). |
| `levelCosts` | lista |  | El costo de cada nivel, al costado. |
| `total` | texto |  | El costo total, debajo. |
| `blankReturns` | sí/no |  | Deja en blanco lo que devuelve cada llamada. |
| `blankCalls` | sí/no |  | Deja en blanco las llamadas. |
| `blankLevelCosts` | sí/no |  | Deja en blanco los costos por nivel. |
| `blankTotal` | sí/no |  | Deja en blanco el total. |

**Modo ejercicio:** Campos: `blankMerged`, `blankReturns`, `blankCalls`, `blankLevelCosts`, `blankTotal`.

Ejemplo: Árbol de llamadas fib(3)

```yaml
type: call_tree
title: Árbol de llamadas fib(3)
showOrder: true
levelCosts: ["1", "2", "2"]
total: "2^n"
root:
  call: "fib(3)"
  returns: 2
  children:
    - call: "fib(2)"
      returns: 1
      children:
        - {call: "fib(1)", returns: 1}
        - {call: "fib(0)", returns: 0}
    - {call: "fib(1)", returns: 1}
```

Ejemplo: Árbol de llamadas (retornos en blanco)

```yaml
type: call_tree
title: Árbol de llamadas (retornos en blanco)
blankReturns: true
blankLevelCosts: true
levelCosts: ["n", "2n"]
total: "n^2"
root:
  call: "f(2)"
  returns: 2
  children:
    - {call: "f(1)", returns: 1}
    - {call: "f(0)", returns: 0}
inkSaver: false
```

Ejemplo: Merge sort: dividir y combinar

```yaml
type: call_tree
title: "Merge sort: dividir y combinar"
layout: split_merge
root:
  call: "ms(0, 3)"
  values: [38, 27, 43, 3]
  children:
    - {call: "ms(0, 1)", values: [38, 27], children: [{values: [38]}, {values: [27]}]}
    - {call: "ms(2, 3)", values: [43, 3], merged: [3, 43], children: [{values: [43]}, {values: [3]}]}
```

Ejemplo: Traza de mergeSort con [5, 2, 7]

```yaml
type: call_tree
title: "Traza de mergeSort con [5, 2, 7]"
showOrder: true
root:
  call: "mergeSort(0, 2)"
  values: [5, 2, 7]
  merged: [2, 5, 7]
  children:
    - {call: "mergeSort(0, 1)", values: [5, 2], merged: [2, 5], children: [{call: "mergeSort(0, 0)", values: [5]}, {call: "mergeSort(1, 1)", values: [2]}]}
    - {call: "mergeSort(2, 2)", values: [7]}
```

<a id="scopes"></a>

## `scopes`: Ámbitos y visibilidad

*Estructuras de datos y algoritmos › Memoria, tipos y recursión.* Qué nombres se ven desde una línea del programa y a qué variable se refiere cada uno, como en Python Tutor, con las reglas de C, Python o Java.

Dibuja el código con la próxima línea a ejecutar (flecha llena) y la recién ejecutada
(punteada), una barra por cada ámbito sobre las líneas que abarca y, al lado, cada ámbito con
sus nombres y valores. Arriba va la cadena de búsqueda desde el ámbito actual, del más cercano
al más lejano; debajo, los ámbitos activos que no se ven desde ahí, como el marco de quien
llamó. Con `lookup`, una tabla dice a qué ámbito se refiere cada nombre y con qué valor, o el
error que daría el compilador o el intérprete.

**Calcula:** La cadena de búsqueda desde el ámbito actual (`current`, por omisión el último): el ámbito y sus padres. En Python, el cuerpo de una clase no es envolvente para los métodos y se saltea (en Java, los campos sí se ven). Qué nombres quedan ocultos por otro del mismo nombre en un ámbito más cercano (tachados, con «oculta por [n]»), y qué ámbitos activos quedan fuera de la cadena (punteados). Dónde se resuelve cada nombre de `lookup`: en Python, con LEGB, `global` y `nonlocal`; en Java, `this.x` llega al campo aunque un parámetro lo oculte. Los errores: `NameError` y `UnboundLocalError` en Python, `undeclared` y el valor indeterminado de una variable sin inicializar en C, `cannot find symbol` y `might not have been initialized` en Java, y `no binding for nonlocal`.

| `variant` | Qué dibuja |
| :--- | :--- |
| `python` | Por omisión. Ámbitos integrados (B), global (G), envolventes (E) y local (L), con `global` y `nonlocal`. |
| `c` | Archivo (global), funciones y bloques; una variable sin inicializar tiene un valor indeterminado. |
| `java` | Clase (los campos), métodos y bloques, con `this.x`. |

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `code` | texto |  | El código, hasta 40 líneas. La sangría se conserva. Sin código, se dibujan sólo los ámbitos. |
| `line` | número |  | La próxima línea a ejecutar (desde 1); tiene que estar dentro del ámbito actual. |
| `prev` | número |  | La línea recién ejecutada. |
| `scopes` | lista |  | Los ámbitos, del más externo al actual (hasta 10). Cada uno con `name` (único: `f#1`, `f#2` para dos llamadas), `kind` (`builtins`, `global`/`module`/`file`, `function`/`method`, `class` o `block`; por omisión el primero es global y los demás funciones), `parent` (el nombre de un ámbito anterior; por omisión el anterior de la lista, `false` para ninguno), `lines` (`[desde, hasta]`) y `vars`. |
| `vars` | lista |  | Los nombres de un ámbito (hasta 12): un mapa `{x: 1}` (se ordena alfabéticamente), o una lista de nombres sueltos o de `{name, type, value}`, en el orden dado. Además: `unbound: true` (o `indeterminate: true`) para uno declarado y todavía sin valor, `declare: global` o `declare: nonlocal` en Python (sin valor propio: el valor está en el otro ámbito), `blank: true`, `note` (una nota corta al costado, como «oculta dentro del for») y `state`: `shadowed` (atenuado y tachado, aunque dibu no lo calcule oculto) o `active` (resaltado). |
| `current` |  |  | El ámbito actual, por su nombre (por omisión el último de la lista). |
| `lookup` | lista |  | Los nombres a resolver desde el ámbito actual (hasta 12), como lista o separados por comas. |
| `variant` | texto | `python`, `python_legb`, `c`, `java` | Variante, ver arriba. |
| `blankValues` | sí/no |  | Deja los valores en blanco. |
| `blankVisibility` | sí/no |  | Oculta la visibilidad: sin cadena de búsqueda, sin «oculta por» ni las notas y los `state`, sin rótulos local o envolvente, y los ámbitos van del último de la lista al primero. |
| `blankLookup` | sí/no |  | Deja en blanco dónde se resuelve cada nombre de `lookup` y su valor. |

**Modo ejercicio:** Con `blankVisibility` y `blankLookup`, quedan el código, la línea y los ámbitos con sus
nombres: el ejercicio es armar la cadena de búsqueda, marcar qué nombres quedan ocultos y
completar la tabla. Con `blankValues`, además, los valores. Campos: `blankValues`, `blankVisibility`, `blankLookup`.

Ejemplo: LEGB: el x de f oculta al global

```yaml
type: scopes
variant: python
title: "LEGB: el x de f oculta al global"
code: |
  x = 10
  def externa():
      y = 1
      def f(z):
          x = y + z
          return x
      return f(2)
  print(externa())
line: 6
prev: 5
scopes:
  - {name: builtins, kind: builtins, parent: false, vars: {print: "función", len: "función"}}
  - {name: global, kind: global, parent: builtins, lines: [1, 8], vars: {x: 10, externa: "función"}}
  - {name: externa, kind: function, lines: [2, 7], vars: {y: 1, f: "función"}}
  - {name: f, kind: function, lines: [4, 6], vars: {z: 2, x: 3}}
lookup: [x, y, len, w]
```

Ejemplo: global, nonlocal y UnboundLocalError

```yaml
type: scopes
variant: python
title: "global, nonlocal y UnboundLocalError"
code: |
  n = 0
  def contador():
      total = 0
      def sumar():
          nonlocal total
          global n
          total += 1
          n += 1
          print(k)
          k = total
      sumar()
  contador()
line: 9
prev: 8
scopes:
  - {name: global, kind: global, lines: [1, 12], vars: {n: 1, contador: "función"}}
  - {name: contador, kind: function, lines: [2, 11], vars: {total: 1, sumar: "función"}}
  - name: sumar
    kind: function
    lines: [4, 10]
    vars:
      - {name: total, declare: nonlocal}
      - {name: n, declare: global}
      - {name: k, unbound: true}
lookup: [total, n, k]
```

Ejemplo: C: bloques, ocultamiento y marcos activos que no se ven

```yaml
type: scopes
variant: c
title: "C: bloques, ocultamiento y marcos activos que no se ven"
code: |
  int g = 1;
  void f(int a) {
    int g;
    g = a * 2;
  }
  int main(void) {
    int x = 2;
    {
      int x = 3;
      f(x);
    }
    return 0;
  }
line: 4
scopes:
  - {name: archivo, kind: file, lines: [1, 13], vars: [{name: g, type: int, value: 1}, {name: f, value: "función"}, {name: main, value: "función"}]}
  - {name: main, kind: function, parent: archivo, lines: [6, 13], vars: [{name: x, type: int, value: 2}]}
  - {name: "bloque 8–11", kind: block, parent: main, lines: [8, 11], vars: [{name: x, type: int, value: 3}]}
  - {name: f, kind: function, parent: archivo, lines: [2, 5], vars: [{name: a, type: int, value: 3}, {name: g, type: int, indeterminate: true}]}
lookup: [g, a, x]
```

Ejemplo: Java: el parámetro oculta al campo; this.x llega al campo

```yaml
type: scopes
variant: java
title: "Java: el parámetro oculta al campo; this.x llega al campo"
code: |
  class Punto {
    int x = 1;
    int y = 2;
    void mover(int x) {
      for (int i = 0; i < 1; i++) {
        this.x = x + i;
      }
    }
  }
line: 6
scopes:
  - {name: Punto, kind: class, lines: [1, 9], vars: [{name: x, type: int, value: 1}, {name: y, type: int, value: 2}]}
  - {name: mover, kind: method, lines: [4, 8], vars: [{name: x, type: int, value: 5}]}
  - {name: for, kind: block, lines: [5, 7], vars: [{name: i, type: int, value: 0}]}
lookup: [x, this.x, y, i, j]
```

Ejemplo: Shadowing: la i del for oculta la de main

```yaml
type: scopes
variant: c
title: "Shadowing: la i del for oculta la de main"
scopes:
  - name: "main()"
    kind: function
    vars:
      - {name: i, type: int, value: 10, note: "oculta dentro del for"}
  - name: "for (...)"
    kind: block
    vars:
      - {name: i, type: int, value: 0, state: active, note: "toma precedencia"}
```

Ejemplo: ¿Qué ámbitos se ven y a qué se refiere cada nombre? (para completar)

```yaml
type: scopes
variant: python
title: "¿Qué ámbitos se ven y a qué se refiere cada nombre? (para completar)"
code: |
  x = 10
  def externa():
      y = 1
      def f(z):
          x = y + z
          return x
      return f(2)
  print(externa())
line: 6
scopes:
  - {name: builtins, kind: builtins, parent: false, vars: {print: "función"}}
  - {name: global, kind: global, parent: builtins, lines: [1, 8], vars: {x: 10, externa: "función"}}
  - {name: externa, kind: function, lines: [2, 7], vars: {y: 1, f: "función"}}
  - {name: f, kind: function, lines: [4, 6], vars: {z: 2, x: 3}}
lookup: [x, y, print]
blankLookup: true
blankVisibility: true
inkSaver: false
```

- Dos llamadas activas de la misma función son dos ámbitos con nombres distintos (`f#1`, `f#2`), cada uno con su `parent`: en C y Java, el archivo o la clase, no quien llamó.
- Para las referencias y los objetos del heap, ver [`object_heap`](#object_heap); para los marcos con sus direcciones, [`call_stack`](#call_stack).

<a id="struct"></a>

## `struct`: Struct

*Estructuras de datos y algoritmos › Memoria, tipos y recursión.* La disposición de un struct en memoria (offsets, relleno, sizeof), las uniones con su discriminante y los tipos opacos.

Con la variante `layout` (por omisión) dibuja los campos de un struct como los ubica gcc en 64
bits: offset, tamaño y relleno de cada uno, y el `sizeof` total. Con `opaque` muestra qué ve
cada archivo de un tipo opaco: el `.h` con el `typedef` y las operaciones, el cliente con un
puntero y el `.c` con los campos. Con `union`, los miembros superpuestos desde el offset 0.

**Calcula:** El offset, el relleno y el `sizeof` con los tamaños y alineaciones de gcc en 64 bits (`char` 1, `short` 2, `int` y `float` 4, `long`, `double`, `size_t` y punteros 8, y los `intN_t`).

| `variant` | Qué dibuja |
| :--- | :--- |
| `layout` | Por omisión. La disposición en memoria. |
| `opaque` | Lo que ve cada archivo de un tipo opaco. |
| `union` | Una `union`: cada miembro como una barra desde el offset 0, sobre el lugar que ocupa la union (el mayor de los miembros, redondeado a la alineación más exigente, con el relleno final). Con `tag`, el registro exterior con el discriminante; con `active`, el miembro que elige el ejemplo, con su valor. |

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `fields` | lista |  | Los campos: `"char nombre[8]"`, `"int edad = 30"` o `{name, type, value, size, align, blank}` (hasta 16). `size` y `align` sirven para un tipo que dibu no conoce, como un struct anidado. |
| `name` | texto |  | Nombre del struct (`struct persona`). |
| `typedef` | texto |  | Nombre del `typedef`. |
| `variant` | texto | `layout`, `opaque`, `union`, `bitfield` | Variante, ver arriba. |
| `packed` | sí/no |  | Sin relleno, como `__attribute__((packed))`. |
| `showAddresses` | sí/no |  | Muestra la dirección de cada campo. |
| `baseAddr` | número |  | Dirección del comienzo del struct. |
| `variable` | texto |  | El nombre de la variable de ese tipo. |
| `blankValues` | sí/no |  | Deja los valores en blanco. |
| `blankOffsets` | sí/no |  | Deja los offsets en blanco. |
| `blankSizes` | sí/no |  | Deja los tamaños en blanco. |
| `blankPadding` | sí/no |  | Saca las filas de relleno, para deducirlas de los offsets. |
| `blankSizeof` | sí/no |  | Deja el `sizeof` en blanco. |
| `summary` | lista |  | Una o varias líneas de resumen al pie (texto o lista): el `sizeof`, el relleno, el patrón de acceso (AoS o SoA). |
| `operations` | lista |  | En `opaque`, las operaciones del `.h`. |
| `header` | texto |  | En `opaque`, el nombre del `.h`. |
| `source` | texto |  | En `opaque`, el nombre del `.c`. |
| `client` | texto |  | En `opaque`, el código del cliente. |
| `hidden` | sí/no |  | En `opaque`, oculta los campos (lo que ve el cliente); no hace falta `fields`. |
| `active` | texto |  | En `union`, el miembro activo. |
| `tag` | objeto |  | En `union`, el discriminante del registro exterior: `{outer, name, type, value}`. |
| `compareStruct` | sí/no |  | En `union`, compara con el `sizeof` de una struct con los mismos campos. |
| `blankLayout` | sí/no |  | En `union`, deja en blanco los tamaños, los offsets y el `sizeof`. |
| `blankTag` | sí/no |  | En `union`, deja en blanco el valor del discriminante y qué miembro está activo. |
| `unitBits` | número | por defecto `32` | En `bitfield`, ancho de la palabra en bits (8, 16 o 32; por omisión 32). |

**Modo ejercicio:** Campos: `blankValues`, `blankOffsets`, `blankSizes`, `blankPadding`, `blankSizeof`, `blankLayout`, `blankTag`.

Ejemplo: Layout LP64 con padding

```yaml
type: struct
title: Layout LP64 con padding
name: struct outer
fields:
  - {name: c, type: char}
  - {name: pos, type: struct punto, size: 8, align: 4}
```

Ejemplo: TAD opaco en C

```yaml
type: struct
title: TAD opaco en C
variant: opaque
name: struct pila
typedef: pila_t
operations: ["void f(pila_t p)"]
fields: ["int *datos", "size_t tope"]
hidden: true
inkSaver: false
```

Ejemplo: Unión con discriminante

```yaml
type: struct
variant: union
title: Unión con discriminante
name: union dato
fields: ["char c = 'A'", "int i = 65", "double d"]
active: i
tag: {outer: struct valor, name: tipo, type: enum tipo, value: ENTERO}
compareStruct: true
```

Ejemplo: union con char e int (para completar)

```yaml
type: struct
variant: union
title: "union con char e int (para completar)"
name: union u
fields: ["char c", "int i"]
active: c
tag: {outer: struct marcado, name: marca, value: CARACTER}
blankLayout: true
blankTag: true
inkSaver: false
```

Ejemplo: Partícula en un arreglo de structs (AoS)

```yaml
type: struct
title: "Partícula en un arreglo de structs (AoS)"
name: struct particula
fields: ["float x", "float y", "float z", "float m"]
summary: ["Recorrer sólo x lee 4 de cada 16 bytes", "el resto de la línea de caché se desperdicia"]
```

Ejemplo: Bit-fields en C (8 bits)

```yaml
type: struct
variant: bitfield
title: "Bit-fields en C (8 bits)"
name: "struct permisos"
unitBits: 8
fields:
  - { name: r, bits: 1 }
  - { name: w, bits: 1 }
  - { name: x, bits: 1 }
  - { name: mode, bits: 3 }
```

<a id="byte_layout"></a>

## `byte_layout`: Disposición de octetos

*Estructuras de datos y algoritmos › Memoria, tipos y recursión.* Los campos de un formato binario con su ancho, offset y orden de bytes, y las filas de píxeles de un BMP con su stride y su relleno.

Dibuja un búfer octeto por octeto. Con la variante `fields` (por omisión), los campos de una
cabecera o una trama: cada uno con su offset, su ancho y sus bytes, que dibu calcula a partir
del valor y del orden de bytes, el relleno entre campos y, con `length`, lo que falta de una
entrada corta. Con `bmp_rows`, las filas de píxeles de un BMP: el stride, los bytes de datos y
de relleno de cada fila, el offset en el archivo y a qué fila visual corresponde.

**Calcula:** Los bytes de cada campo a partir de `value` y `endian`: `0x1234` es `12 34` en orden de red y `34 12` en little-endian. Un valor que no entra en `size` bytes es un error, sin dibujar un rango imposible. El offset de cada campo y el relleno que deja un `offset` explícito. En `bmp_rows`, el stride (`((ancho × bpp + 31) / 32) × 4`), el relleno de cada fila y el offset de cada una según el orden de filas; los píxeles de 24 bits se escriben en el orden del archivo (B G R: un rojo es `00 00 FF`).

| `variant` | Qué dibuja |
| :--- | :--- |
| `fields` | Por omisión. Los campos de un formato binario, con una tabla de offset, campo, tamaño y valor. |
| `bmp_rows` | Las filas de píxeles de un BMP de 24 u 8 bits. |

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `fields` | lista |  | Los campos, en orden: `{name, size, value, endian}` (de 1 a 8 bytes; `value` en decimal o `"0x1234"`, negativo en complemento a dos), `{name, bytes}` (los octetos tal cual) o `{padding: n}`. `offset` ubica un campo más adelante, con relleno en el medio; `blank: true` deja sus bytes en blanco. Hasta 12 campos y 32 bytes. |
| `endian` |  |  | `little` (por omisión) o `big` (orden de red), para todos los campos; cada campo puede llevar el suyo. |
| `length` | número |  | Los bytes que llegaron, si son menos que los de los campos; el resto se dibuja como truncado. |
| `variant` | texto | `fields`, `bmp_rows` | Variante, ver arriba. |
| `width` | número |  | En `bmp_rows`, el ancho en píxeles (de 1 a 8). |
| `height` | número |  | En `bmp_rows`, el alto en píxeles (de 1 a 6). |
| `bitsPerPixel` | número |  | En `bmp_rows`, 24 (por omisión) u 8 (indexado, con paleta). |
| `offset` | número |  | En `bmp_rows`, el offset de los píxeles en el archivo (por omisión 54). |
| `order` | texto |  | En `bmp_rows`, `bottom_up` (por omisión: la primera fila del archivo es la de abajo) o `top_down`. |
| `pixels` | lista |  | En `bmp_rows`, las filas visuales, la de arriba primero: en 24 bits, colores `"RRGGBB"` o `[r, g, b]`; en 8 bits, índices de la paleta. Sin `pixels`, los datos quedan para completar. |
| `paletteSize` | número |  | En `bmp_rows` de 8 bits, la cantidad de colores; un índice fuera de la paleta se tacha (el relleno no se valida). |
| `available` | número |  | En `bmp_rows`, los bytes de filas que hay; el resto se dibuja como truncado. |
| `summary` |  |  | Una o varias líneas de resumen al pie (texto o lista), como en `struct`. |
| `blank` | lista |  | Lo que se deja en blanco: en `fields`, `fields` (los nombres), `offsets`, `bytes` y `values`; en `bmp_rows`, `stride`, `offsets`, `bytes` y `padding`. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Cabecera de una trama, con una entrada corta

```yaml
type: byte_layout
title: "Cabecera de una trama, con una entrada corta"
fields:
  - {name: tipo, size: 1, value: 2}
  - {padding: 1}
  - {name: longitud, size: 2, value: "0x1234", endian: big}
  - {name: id, size: 4, value: "0x0A0B0C0D"}
  - {name: datos, bytes: [0x41, 0x42]}
length: 9
```

Ejemplo: BMP de 24 bits de ancho 3: stride 12

```yaml
type: byte_layout
variant: bmp_rows
title: "BMP de 24 bits de ancho 3: stride 12"
width: 3
height: 2
pixels: [["FF0000", "00FF00", "0000FF"], ["FFFFFF", "000000", "808080"]]
```

Ejemplo: BMP indexado de ancho 2, de arriba hacia abajo (para completar)

```yaml
type: byte_layout
variant: bmp_rows
title: "BMP indexado de ancho 2, de arriba hacia abajo (para completar)"
bitsPerPixel: 8
width: 2
height: 3
offset: 54
order: top_down
paletteSize: 4
pixels: [[0, 1], [2, 7], [3, 3]]
available: 10
blank: [stride, offsets, padding]
inkSaver: false
```

- Las clases de octeto se distinguen también en monocromo: el dato con borde lleno, el relleno rayado y el truncado punteado, cada uno con su rótulo.
- El tamaño de un archivo y el layout en memoria de un `struct` son cosas distintas: para el segundo, ver [`struct`](#struct).

<a id="object_heap"></a>

## `object_heap`: Stack y heap (objetos)

*Estructuras de datos y algoritmos › Memoria, tipos y recursión.* Variables, objetos y referencias en el stack y el heap, como en Java, Python o C, también en varios instantes.

Dibuja los marcos activos en el stack (del tope, arriba, a `main`) y los objetos en el heap,
con una flecha por cada referencia. Cada objeto tiene un ID: dos referencias al mismo ID llegan
a la misma caja, y dos objetos con el mismo contenido son cajas distintas. Las referencias
entre objetos (y a sí mismos) rodean el heap por la derecha. Con `snapshots`, el estado en
varios instantes, para mostrar copia, mutación y reasignación de referencias: un ID que sigue
en el instante siguiente queda en el mismo lugar, así se ve cuál flecha cambió. En C, los
punteros llegan también a variables, campos y celdas, y un bloque liberado queda visible con
la vida terminada.

**Calcula:** Qué objetos son alcanzables desde el stack, siguiendo las referencias; los demás se marcan como inalcanzables (en C, como fugas). En C, qué punteros quedan colgantes: los que apuntan a un objeto con la vida terminada.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `frames` | lista |  | Los marcos, de `main` al tope. Cada uno con `function` y `params` y `vars`: listas de `{name, type, value}` o `{name, type, ref}` (`ref: null` es una referencia nula), o `{x: 3}` para valores. |
| `objects` | lista |  | Los objetos del heap. Cada uno con `id`, `type` y uno de `fields` (como las variables), `elements` (las celdas de un arreglo: valores sueltos, `{value}` o `{ref}`) o `value` (el contenido, como un `String`). `group` los agrupa, como el String Pool. |
| `snapshots` | lista |  | Varios instantes (hasta 6), cada uno con `label`, `frames` y `objects`. Un mismo ID en dos instantes es el mismo objeto. |
| `steps` | lista |  | Alias secuencial de `snapshots`: conecta cada estado de memoria con una flecha rotulada con `statement` (o `label`). En objetos de Python, los tipos inmutables (`int`, `float`, `str`, `bool`, `tuple`) muestran borde doble y candado (también configurable con `immutable: true`). |
| `args` | lista |  | En `variant: argv`, lista de argumentos de línea de comandos (`["./prog", "-v", "datos.txt"]`) para generar automáticamente `argc`, `argv` terminado en `NULL` y sus cadenas. |
| `direction` |  |  | Con `snapshots`, `column` (por omisión) los apila y `row` los pone lado a lado. |
| `variant` | texto |  | `java` (por omisión), `python` o `c`. En Python, los nombres se agrupan por ámbito (`<módulo>`, las funciones activas), una referencia nula es `None` (un valor rotulado, no una flecha sin destino) y los valores se escriben como en Python (`'texto'`, `True`). En C, ver abajo. |
| `zones` |  |  | Los títulos del stack y del heap (`{stack, heap}`); `false` quita los recuadros. |
| `markUnreachable` |  |  | Marca los objetos inalcanzables desde el stack (por omisión, sí). |
| `blankValues` | sí/no |  | Deja los valores en blanco. |
| `blankRefs` | sí/no |  | Deja las referencias en blanco, sin flechas, para dibujarlas. |
| `blankStates` | sí/no |  | En C, oculta los estados: sin «vida terminada», «fuga» ni «colgante», y sin guiones en las flechas; cada objeto fuera del stack lleva un renglón «estado:» para completar. Un bloque terminado igual se dibuja sin valores; para que eso no lo delate, combinar con `blankValues`. |

**Modo ejercicio:** Con `blankRefs`, las cajas de las referencias quedan vacías y sin flechas, para que se dibujen;
con `blankValues`, los valores. Cada variable, campo o celda acepta además `blank: true`. En
C, `blankStates` oculta por separado los estados (vida terminada, fuga, colgante), con la misma
geometría que la versión resuelta. Campos: `blankValues`, `blankRefs`, `blankStates`.

Ejemplo: Dos variables comparten un arreglo

```yaml
type: object_heap
title: Dos variables comparten un arreglo
frames:
  - function: main
    vars:
      - {name: a, type: "int[]", ref: A}
      - {name: b, type: "int[]", ref: A}
      - {name: copia, type: "int[]", ref: B}
      - {name: cantidad, type: int, value: 3}
objects:
  - id: A
    type: "int[]"
    elements: [{value: 1}, {value: 2}, {value: 3}]
  - id: B
    type: "int[]"
    elements: [1, 2, 3]
```

Ejemplo: Instanciación, this y String Pool

```yaml
type: object_heap
title: "Instanciación, this y String Pool"
frames:
  - function: main
    vars:
      - {name: juan, type: Persona, ref: P1}
      - {name: maria, type: Persona, ref: P2}
  - function: saludar
    params:
      - {name: this, type: Persona, ref: P1}
objects:
  - id: P1
    type: Persona
    fields:
      - {name: nombre, type: String, ref: S1}
      - {name: edad, type: int, value: 30}
  - id: P2
    type: Persona
    fields:
      - {name: nombre, type: String, ref: S1}
      - {name: edad, type: int, value: 25}
  - {id: S1, type: String, value: "Hola", group: String Pool}
inkSaver: false
```

Ejemplo: Reasignación de un parámetro

```yaml
type: object_heap
title: Reasignación de un parámetro
snapshots:
  - label: "Al entrar a modificar(numeros)"
    frames:
      - function: main
        vars: [{name: numeros, type: "int[]", ref: A}]
      - function: modificar
        params: [{name: arr, type: "int[]", ref: A}]
    objects:
      - {id: A, type: "int[]", elements: [1, 2, 3]}
  - label: "Después de arr = new int[] {7, 8}"
    frames:
      - function: main
        vars: [{name: numeros, type: "int[]", ref: A}]
      - function: modificar
        params: [{name: arr, type: "int[]", ref: B}]
    objects:
      - {id: A, type: "int[]", elements: [1, 2, 3]}
      - {id: B, type: "int[]", elements: [7, 8]}
```

Ejemplo: Tras p = null (para completar las referencias)

```yaml
type: object_heap
title: "Tras p = null (para completar las referencias)"
frames:
  - function: main
    vars: [{name: p, type: Nodo, ref: null}, {name: lista, type: "Nodo[]", ref: L}]
objects:
  - id: L
    type: "Nodo[]"
    elements: [{ref: N2}, {ref: null}]
  - id: N1
    type: Nodo
    fields: [{name: dato, type: int, value: 1}, {name: sig, type: Nodo, ref: N2}]
  - id: N2
    type: Nodo
    fields: [{name: dato, type: int, value: 2}, {name: sig, type: Nodo, ref: N2}]
blankRefs: true
```

Ejemplo: reservar(&q): un int ** cambia el puntero del llamador

```yaml
type: object_heap
variant: c
title: "reservar(&q): un int ** cambia el puntero del llamador"
frames:
  - function: main
    vars:
      - {name: q, type: "int *", id: q, ref: B1}
      - {name: n, type: int, value: 4}
  - function: reservar
    params:
      - {name: pp, type: "int **", ref: q}
      - {name: i, type: int, indeterminate: true}
objects:
  - {id: B1, type: "int[4]", address: "0x5000", elements: [0, 0, 0, 0]}
```

Ejemplo: inicializar(&v): direcciones en el stack y en el heap

```yaml
type: object_heap
variant: c
title: "inicializar(&v): direcciones en el stack y en el heap"
frames:
  - function: main
    vars:
      - {name: v, type: "int *", id: v, address: "0x7fe0", ref: B}
  - function: inicializar
    params:
      - {name: ptr, type: "int **", address: "0x7fc8", ref: v}
objects:
  - {id: B, type: "int[4]", address: "0x55a0", elements: [1, 2, 3, 4]}
```

Ejemplo: Copia superficial: struct vec b = a;

```yaml
type: object_heap
variant: c
title: "Copia superficial: struct vec b = a;"
frames:
  - function: main
    vars: [{name: fin, type: "int *", ref: "D[3]"}]
objects:
  - id: a
    type: struct vec
    storage: auto
    frame: main
    fields: [{name: datos, type: "int *", ref: D}, {name: largo, type: size_t, value: 3}]
  - id: b
    type: struct vec
    storage: auto
    frame: main
    fields: [{name: datos, type: "int *", ref: D}, {name: largo, type: size_t, value: 3}]
  - {id: D, type: "int[3]", elements: [7, 9, 2]}
  - {id: llamadas, type: int, storage: static, value: 1}
```

Ejemplo: free(p) con dos alias, y la dirección reutilizada

```yaml
type: object_heap
variant: c
title: "free(p) con dos alias, y la dirección reutilizada"
snapshots:
  - label: "Antes de free(p)"
    frames:
      - function: main
        vars: [{name: p, type: "int *", ref: B}, {name: q, type: "int *", ref: "B[1]"}]
    objects:
      - {id: B, type: "int[3]", address: "0x5010", elements: [1, 2, 3]}
  - label: "Después de free(p); r = malloc(...)"
    frames:
      - function: main
        vars: [{name: p, type: "int *", ref: B}, {name: q, type: "int *", ref: "B[1]"}, {name: r, type: "int *", ref: N}]
    objects:
      - {id: B, type: "int[3]", address: "0x5010", ended: true, elements: [1, 2, 3]}
      - {id: N, type: "int[2]", address: "0x5010", elements: [8, 8]}
```

Ejemplo: realloc con éxito y con fallo (para completar los estados)

```yaml
type: object_heap
variant: c
title: "realloc con éxito y con fallo (para completar los estados)"
blankStates: true
blankValues: true
snapshots:
  - label: "Éxito: q = realloc(p, 16)"
    frames:
      - function: main
        vars: [{name: p, type: "int *", ref: A}, {name: q, type: "int *", ref: A2}]
    objects:
      - {id: A, type: "int[2]", ended: true, elements: [1, 2]}
      - {id: A2, type: "int[4]", elements: [1, 2, {indeterminate: true}, {indeterminate: true}]}
  - label: "Fallo: q = realloc(p, 1 << 40)"
    frames:
      - function: main
        vars: [{name: p, type: "int *", ref: A}, {name: q, type: "int *", ref: null}]
    objects:
      - {id: A, type: "int[2]", elements: [1, 2]}
```

Ejemplo: Copia superficial: copia = original.copy()

```yaml
type: object_heap
variant: python
title: "Copia superficial: copia = original.copy()"
frames:
  - function: "<módulo>"
    vars:
      - {name: original, ref: A}
      - {name: copia, ref: B}
      - {name: resultado, value: null}
objects:
  - id: A
    type: list
    elements: [{ref: I}, "x"]
  - id: B
    type: list
    elements: [{ref: I}, "x"]
  - id: I
    type: list
    elements: [{value: 4}, {value: 7}]
```

Ejemplo: def agregar(lista): lista.append(9); lista = [0] (para completar)

```yaml
type: object_heap
variant: python
title: "def agregar(lista): lista.append(9); lista = [0] (para completar)"
blankRefs: true
snapshots:
  - label: "Después de lista.append(9)"
    frames:
      - function: "<módulo>"
        vars: [{name: lista, ref: A}]
      - function: agregar
        params: [{name: lista, ref: A}]
    objects:
      - {id: A, type: list, elements: [1, 2, 9]}
  - label: "Después de lista = [0]"
    frames:
      - function: "<módulo>"
        vars: [{name: lista, ref: A}]
      - function: agregar
        params: [{name: lista, ref: B}]
    objects:
      - {id: A, type: list, elements: [1, 2, 9]}
      - {id: B, type: list, elements: [0]}
```

Ejemplo: Mutabilidad y pasos sucesivos

```yaml
type: object_heap
variant: python
title: "Mutabilidad y pasos sucesivos"
steps:
  - label: "Inicio"
    frames: [{ function: "<módulo>", vars: [{ name: a, ref: L1 }, { name: n, ref: N1 }] }]
    objects:
      - { id: L1, type: list, elements: [1, 2] }
      - { id: N1, type: int, value: 10 }
  - statement: "b = a"
    frames: [{ function: "<módulo>", vars: [{ name: a, ref: L1 }, { name: b, ref: L1 }, { name: n, ref: N1 }] }]
    objects:
      - { id: L1, type: list, elements: [1, 2] }
      - { id: N1, type: int, value: 10 }
```

Ejemplo: Estructura de argc y argv en C

```yaml
type: object_heap
variant: argv
title: "Estructura de argc y argv en C"
args: ["./prog", "-v", "datos.txt"]
```

Ejemplo: Java OOP: static en Metaspace, final y subtipado

```yaml
type: object_heap
variant: java_oop
title: "Java OOP: static en Metaspace, final y subtipado"
frames:
  - function: main
    vars:
      - { name: e, type: Empleado, ref: G1, final: true }
objects:
  - { id: G1, type: Gerente, fields: [{ name: bono, type: int, value: 500 }] }
  - { id: CFG, type: Config, static: true, fields: [{ name: MAX, type: int, value: 10 }] }
```

- En C: Una variable con `id` es un destino: `{name: pp, type: "int **", ref: q}` apunta a la variable `q` del llamador, para un parámetro `T **`.
- En C: Un destino puede ser un objeto (`B`), un campo (`B.sig`) o una celda (`A[2]`); `A[n]`, con `n` celdas, es el límite excluido, que se marca en el borde sin una celda.
- En C: `storage` dice dónde vive un objeto: `heap` (por omisión), `static` (en un recuadro «estático») o `auto`, con `frame` (la función o su índice, 0 es `main`): un local agregado, como un `struct` o un arreglo, dentro de su marco.
- En C: `ended: true` es un objeto con la vida terminada (un bloque liberado, un local de una función que retornó): queda visible, con el rótulo «vida terminada» y sin valores legibles. Los punteros que llegan a él son colgantes: con guiones y rotulados. Un `auto` de un marco que no está en `frames` va en un marco «(terminó)» y tiene que llevar `ended`.
- En C: `indeterminate: true` en una variable es un valor indeterminado (sin inicializar); `ref: null` es `NULL`.
- En C: `address` en una variable de un marco es su dirección (`0x7ffc`), al lado del nombre: sirve para mostrar que un `int **` guarda la dirección de un `int *`.
- En C: `address` es una dirección simbólica. Dos objetos vivos no comparten una dirección, pero uno terminado y el que reutiliza su dirección sí: siguen siendo dos objetos, cada uno con su ID.
- Hasta 8 marcos, 16 objetos y 12 variables, campos o celdas por marco u objeto.
- Una referencia a un ID que no está en `objects`, un ID repetido o `value` junto con `ref` son errores.
- Para la pila de llamadas de C, con direcciones, ver [`call_stack`](#call_stack); para la matriz de Java, [`matrix`](#matrix) con `variant: java`.

<a id="adt"></a>

## `adt`: Tipo abstracto de datos

*Estructuras de datos y algoritmos › Memoria, tipos y recursión.* Un TAD con sus operaciones, precondiciones, invariante y representaciones posibles.

Dibuja un tipo abstracto de datos: el cliente, la tabla de operaciones con su clase
(constructor, modificador, observador…), su precondición y su poscondición, el invariante y
las representaciones posibles con sus campos.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `name` | texto |  | Nombre del TAD. |
| `operations` | lista |  | Las operaciones: texto (la firma) o `{signature, kind, pre, post, blank}`. |
| `invariant` | texto |  | El invariante de la representación. |
| `representations` | lista |  | Las representaciones posibles, cada una `{name, fields}`. |
| `client` | lista |  | Código cliente que usa el TAD. |
| `blankOperations` | sí/no |  | Deja las operaciones en blanco. |
| `blankKinds` | sí/no |  | Deja en blanco la clase de cada operación. |
| `variant` | texto | `algebraic_contract` | Con `algebraic_contract`, organiza el TAD en las 4 fases: Sorts (Σ), Operaciones clasificadas, Axiomas (E) y Contratos. |
| `sorts` | lista |  | En `algebraic_contract`, lista de sorts de la signatura. |
| `axioms` | lista |  | En `algebraic_contract`, lista de axiomas algebraicos. |
| `complexity` | texto |  | En `algebraic_contract`, nota de complejidad contractual. |

**Modo ejercicio:** Campos: `blankOperations`, `blankKinds`.

Ejemplo: Especificación TAD Pila

```yaml
type: adt
title: Especificación TAD Pila
name: Pila
blankKinds: true
operations:
  - {signature: "f()", kind: observador, pre: "p != NULL"}
  - {signature: "g()", post: "tope' > 0", blank: true}
client: ["crear();"]
invariant: "tope >= 0"
representations:
  - Arreglo
  - {name: Lista, fields: ["nodo_t *cabeza"]}
```

Ejemplo: Especificación algebraica del TAD Pila

```yaml
type: adt
variant: algebraic_contract
title: "Especificación algebraica del TAD Pila"
name: Pila
sorts: [Pila, Elem, Boolean]
operations:
  - { signature: "vacia() -> Pila", kind: generador }
  - { signature: "apilar(Pila, Elem) -> Pila", kind: generador }
  - { signature: "tope(Pila) -> Elem", kind: observador }
axioms:
  - "tope(apilar(p, x)) == x"
  - "esVacia(vacia()) == true"
invariant: "tamaño >= 0"
complexity: "O(1) amortizado"
```

<a id="tree"></a>

## `tree`: Árbol binario

*Estructuras de datos y algoritmos › Árboles y tablas.* Árboles binarios, de búsqueda, AVL y montículos, por niveles, por inserciones o anidados.

Dibuja un árbol binario. Los nodos se dan por niveles (`values`), por una secuencia de
inserciones en un árbol de búsqueda (`insert`, que en la variante `avl` rebalancea) o como una
estructura anidada (`root`). El AVL muestra el factor de balance y el montículo, el índice de
cada nodo y el arreglo debajo.

| `variant` | Qué dibuja |
| :--- | :--- |
| `binary` | Por omisión. Un árbol binario cualquiera. |
| `bst` | Un árbol binario de búsqueda. |
| `avl` | Un AVL, con el factor de balance de cada nodo. |
| `heap` | Un montículo, con el arreglo que lo representa. |

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `values` | lista |  | Los nodos por niveles; `""` es una posición sin nodo. |
| `insert` | lista |  | Inserciones en un árbol de búsqueda, en orden; con `avl`, rebalancea. |
| `root` | objeto |  | Un árbol anidado: `value`, `left`, `right`. |
| `variant` | texto | `binary`, `bst`, `avl`, `heap` | Variante, ver arriba. |
| `nodeStyle` | texto |  | `struct` dibuja cada nodo como un struct con `*izq` y `*der`. |
| `nullLeaves` | sí/no |  | Dibuja los punteros a NULL de las hojas. |
| `highlight` | lista |  | Nodos resaltados, por su valor. |
| `showBalance` | sí/no |  | En el AVL, el factor de balance de cada nodo. |
| `showArray` | sí/no |  | En el montículo, el arreglo debajo. |
| `blankValues` | sí/no |  | Deja los valores en blanco. |
| `blankBalance` | sí/no |  | Deja en blanco los factores de balance. |

**Modo ejercicio:** Campos: `blankValues`, `blankBalance`.

Ejemplo: Árbol AVL rebalanceado

```yaml
type: tree
title: Árbol AVL rebalanceado
variant: avl
insert: [10, 20, 30, 40, 50, 25]
```

Ejemplo: Max-Heap con arreglo subyacente

```yaml
type: tree
title: Max-Heap con arreglo subyacente
variant: heap
values: [90, 70, 80, 30]
showArray: true
inkSaver: false
```

- Para seguir las rotaciones de un AVL paso a paso, ver [`avl`](#avl); para las operaciones de un montículo, [`heap`](#heap).

<a id="heap"></a>

## `heap`: Montículo (heap)

*Estructuras de datos y algoritmos › Árboles y tablas.* Min-heaps y max-heaps construidos por inserciones o con heapify, con sus operaciones.

Dibuja un montículo binario como árbol y como arreglo, con el índice de cada posición. Se
construye insertando los valores de a uno (con *sift-up*), con el algoritmo de Floyd
(*heapify*) o tal como se da, y después aplica las operaciones de `ops`. Con `steps` muestra
el estado después de cada paso.

**Calcula:** La reubicación de cada inserción (flotar) y de cada extracción (hundir). El heapify de Floyd, desde la mitad del arreglo hacia la raíz.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `values` | lista |  | Los valores iniciales. |
| `kind` | texto | `min`, `max` · por defecto `min` | `min` (la raíz es el menor) o `max`. |
| `build` | texto | `none`, `insert`, `heapify` · por defecto `insert` | `insert` (de a uno), `heapify` (Floyd) o `none` (el arreglo tal como está). |
| `ops` | lista |  | Operaciones a aplicar después: `"insert 12"` y `"extract"`. |
| `steps` | sí/no |  | Dibuja el estado después de cada inserción y de cada operación (hasta 16). |
| `blank` | sí/no |  | Deja en blanco el estado final (árbol y arreglo), para completar. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Min-heap construido por inserciones

```yaml
type: heap
title: Min-heap construido por inserciones
values: [15, 10, 20, 8, 25, 3]
ops: ["extract", "insert 12"]
steps: true
```

Ejemplo: ¿Dónde queda el 40 y cuál es el arreglo? (el 40, para completar)

```yaml
type: heap
title: "¿Dónde queda el 40 y cuál es el arreglo? (el 40, para completar)"
values: [50, 30, 20, !blank 40, 10]
inkSaver: false
```

Ejemplo: Ejercicio: heapify de un max-heap

```yaml
type: heap
title: "Ejercicio: heapify de un max-heap"
kind: max
build: heapify
values: [4, 10, 3, 5, 1, 8, 9]
blank: true
```

<a id="avl"></a>

## `avl`: Árbol AVL

*Estructuras de datos y algoritmos › Árboles y tablas.* Inserciones y eliminaciones en un AVL, con las rotaciones que hace cada una.

Inserta las claves en un AVL vacío, de a una, y elimina las de `delete`. Dibuja el árbol
final con el factor de balance de cada nodo y, con `steps`, el árbol después de cada operación
con el nombre de la rotación que la rebalanceó.

**Calcula:** Las rotaciones simples y dobles (izquierda-derecha, derecha-izquierda) de cada operación. El factor de balance (altura izquierda menos altura derecha) de cada nodo.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `keys` | lista |  | Las claves a insertar, en orden (hasta 40). Las repetidas se ignoran. |
| `delete` | lista |  | Claves a eliminar después de las inserciones. |
| `steps` | texto | `none`, `rotations`, `all` · por defecto `none` | `none` (sólo el final), `rotations` (los pasos que rotan) o `all` (todos). |
| `balance` | sí/no |  | Muestra el factor de balance de cada nodo (por omisión, sí). |
| `blank` | sí/no |  | Deja en blanco el árbol final, para completar. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Árbol AVL con rotaciones

```yaml
type: avl
title: Árbol AVL con rotaciones
keys: [10, 20, 30, 40, 50, 25]
steps: rotations
```

<a id="bplus_tree"></a>

## `bplus_tree`: Árbol B+

*Estructuras de datos y algoritmos › Árboles y tablas.* Inserciones en un árbol B+, con las divisiones de hojas y nodos internos.

Inserta las claves en un árbol B+ y dibuja sus niveles: los nodos internos con las claves
separadoras y las hojas, con todas las claves y enlazadas entre sí. Con `steps`, muestra el
árbol después de cada inserción que divide un nodo.

**Calcula:** La división de una hoja (sube una copia de la primera clave de la derecha) y la de un nodo interno (sube la clave del medio).

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `keys` | lista |  | Las claves a insertar, en orden (hasta 60). |
| `order` | número |  | Orden del árbol, la cantidad máxima de hijos (por omisión 4). |
| `maxKeys` | número |  | Claves máximas por nodo, si no es `order − 1`. |
| `steps` | sí/no |  | Dibuja el árbol después de cada inserción que divide un nodo (hasta 12). |
| `blank` | sí/no |  | Deja en blanco las claves del árbol final. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Árbol B+ de orden 4

```yaml
type: bplus_tree
title: Árbol B+ de orden 4
order: 4
keys: [5, 15, 25, 35, 45, 20, 30, 10, 40, 50, 55]
```

<a id="hash_table"></a>

## `hash_table`: Tabla de hash

*Estructuras de datos y algoritmos › Árboles y tablas.* Inserciones en una tabla de hash, con encadenamiento o direccionamiento abierto.

Inserta las claves en una tabla de `size` cubetas con h(k) = k mod m y dibuja la tabla
resultante junto al registro de cada inserción: su hash, la secuencia de sondeos y la
posición final. Las colisiones se resuelven por encadenamiento o con sondeo lineal,
cuadrático o doble hashing.

**Calcula:** El hash de cada clave (los textos, por la suma de sus caracteres o el polinomio de base 31). La secuencia de sondeos y la posición final, o «sin lugar» si la tabla está llena. El factor de carga α y la cantidad de inserciones con colisión.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `size` | número |  | Cantidad de cubetas m (de 1 a 101). |
| `keys` | lista |  | Las claves, enteros o textos, en el orden en que se insertan. |
| `collision` | texto | `chaining`, `linear`, `quadratic`, `double` · por defecto `linear` | `chaining`, `linear`, `quadratic` o `double`. |
| `R` | número |  | En doble hashing, el R de h₂(k) = R − (k mod R); por omisión, el primo menor que m. |
| `stringHash` | texto | `sum`, `poly` · por defecto `sum` | Hash de los textos: `sum` (suma de códigos) o `poly` (base 31). |
| `blank` | sí/no |  | Deja en blanco la tabla y el registro, para completar. |
| `variant` | texto | `java_hashmap` | Con `java_hashmap`, dibuja la tubería `clave → hashCode() → h & (n-1) → bucket`, cadenas `equals()`, factor de carga y umbral de treeification. |
| `capacity` | número |  | En `java_hashmap`, capacidad de buckets (potencia de 2). |
| `entries` | lista |  | En `java_hashmap`, lista de entradas `{key, value, hash}`. |
| `treeifyThreshold` | número | por defecto `8` | En `java_hashmap`, umbral a partir del cual un bucket pasa a Árbol Rojo-Negro (por omisión 8). |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Hashing con sondeo lineal

```yaml
type: hash_table
title: Hashing con sondeo lineal
size: 11
keys: [22, 1, 13, 11, 24, 33, 18, 42, 31]
collision: linear
```

Ejemplo: Hashing con encadenamiento

```yaml
type: hash_table
title: Hashing con encadenamiento
size: 7
keys: [50, 700, 76, 85, 92, 73, 101]
collision: chaining
```

Ejemplo: HashMap de Java: hashCode, buckets y equals

```yaml
type: hash_table
variant: java_hashmap
title: "HashMap de Java: hashCode, buckets y equals"
capacity: 8
treeifyThreshold: 8
entries:
  - { key: "Ana", value: "10" }
  - { key: "Luis", value: "20" }
  - { key: "Eva", value: "30" }
```

<a id="complexity"></a>

## `complexity`: Complejidad

*Estructuras de datos y algoritmos › Análisis de algoritmos.* Curvas de crecimiento para comparar órdenes, y jerarquías de clases de complejidad.

Con la variante `growth` (por omisión) dibuja curvas de crecimiento para comparar órdenes;
con `blankLabels` salen rotuladas A, B, C… para asociarlas con su clase. Una curva con
`points` son mediciones, para clasificarlas. Con `classes`, dibuja conjuntos anidados de
clases de complejidad.

| `variant` | Qué dibuja |
| :--- | :--- |
| `growth` | Por omisión. Curvas de crecimiento. |
| `classes` | Conjuntos anidados de clases. |

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `curves` | lista |  | Las curvas: `1`, `log n`, `sqrt n`, `n`, `n log n`, `n^2`, `n^3`, `2^n`, `n!` (también como `O(n²)`), o `{label, points}` para mediciones. |
| `variant` | texto | `growth`, `classes`, `asymptotic_bound` | Variante, ver arriba. |
| `maxN` | número |  | El n máximo del eje horizontal. |
| `maxY` | número |  | El máximo del eje vertical; las curvas que se salen se cortan. |
| `xLabel` | texto |  | Rótulo del eje horizontal. |
| `yLabel` | texto |  | Rótulo del eje vertical. |
| `blankLabels` | sí/no |  | Rotula las curvas A, B, C… en el orden de `curves`. |
| `classes` | lista |  | En `classes`, la jerarquía, de la más chica a la más grande (por omisión los órdenes comunes; también `[P, NP, EXPTIME]`). |
| `items` | objeto |  | En `classes`, ejemplos dentro de cada clase: `{"O(n)": [búsqueda lineal]}`. |
| `blankClasses` | sí/no |  | Deja en blanco los nombres de las clases. |
| `bound` | texto | `O`, `Theta`, `Omega` | En `asymptotic_bound`: `O`, `Theta` (por omisión) u `Omega`. |
| `n0` | número |  | En `asymptotic_bound`: umbral vertical `n₀`. |
| `c1` | número |  | En `asymptotic_bound`: constante inferior `c₁`. |
| `c2` | número |  | En `asymptotic_bound`: constante superior `c₂`. |
| `fLabel` | texto |  | En `asymptotic_bound`: rótulo de `f(n)`. |
| `gLabel` | texto |  | En `asymptotic_bound`: rótulo de `g(n)`. |

**Modo ejercicio:** Campos: `blankLabels`, `blankClasses`.

Ejemplo: Órdenes de crecimiento Θ(n²)

```yaml
type: complexity
title: Órdenes de crecimiento Θ(n²)
curves:
  - "Θ(n²)"
  - "n log n"
  - label: medido
    points: [[2, 5], [10, 90]]
```

Ejemplo: Clases de complejidad P vs NP

```yaml
type: complexity
title: Clases de complejidad P vs NP
variant: classes
classes: ["P", "NP"]
items:
  P: ["ordenar"]
inkSaver: false
```

Ejemplo: Definición de cota ajustada Θ(g(n))

```yaml
type: complexity
variant: asymptotic_bound
title: "Definición de cota ajustada Θ(g(n))"
bound: Theta
n0: 4
c1: 0.55
c2: 1.55
fLabel: "f(n)"
gLabel: "g(n)"
```

<a id="flowchart"></a>

## `flowchart`: Diagrama de flujo

*Estructuras de datos y algoritmos › Análisis de algoritmos.* Diagramas de flujo armados a partir de la estructura del algoritmo.

Arma el diagrama de flujo a partir de la estructura del algoritmo: pasos, entradas y salidas,
condicionales y ciclos anidados. Cada paso con `blank: true` sale vacío para completar.

Los saltos van a su destino por un carril lateral: `break` a la salida del lazo más interno,
`continue` a su condición y `return` al fin. Un `return` sale por el lado del diagrama en el que
está (a la izquierda si queda en una rama de la izquierda), para no cruzar otras ramas; con
`side` se elige el lado a mano. Después de un salto no hay arista hacia el paso siguiente. Un `try` dibuja su región, los `except` a la derecha (a los que se llega con
flechas con guiones, las excepcionales), el `else` en el camino sin excepción y el `finally`,
al que llegan todos los caminos; con `propagate: true`, una excepción no capturada pasa por
el `finally` y se propaga.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `steps` | lista |  | Los pasos: un texto, `{io}` (entrada o salida), `{step}`, `{if, then, else}`, `{while, do}`, `{for, do}`, `{doWhile, do}` (el cuerpo antes de la condición), `{break: true}`, `{continue: true}`, `{return: expresión}` o `{try, except, else, finally, propagate}`; cada uno con `blank`, `highlight` y, en `return`, `break` y `continue`, `side`. |
| `start` | texto |  | Rótulo del inicio (por omisión `Inicio`); `false` lo quita. |
| `end` | texto |  | Rótulo del fin (por omisión `Fin`); `false` lo quita. |
| `blankValues` | sí/no |  | Deja en blanco el texto de todos los pasos. |
| `style` | texto | `blockly` | `blockly`: dibuja el algoritmo como pilas de bloques de hijitus (rótulos Python, colores de sus categorías, sin flechas). Por omisión, el diagrama clásico. |
| `monochrome` | sí/no |  | Con `style: blockly`, dibuja los bloques en blanco y negro (sin los colores de hijitus). |

**Modo ejercicio:** Campos: `blankValues`.

Ejemplo: Bucle con condición < & >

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

Ejemplo: Lazo do-while: el cuerpo se ejecuta al menos una vez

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

Ejemplo: break en el lazo interno y continue en el externo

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

Ejemplo: def buscar(xs, x) (para completar)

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

Ejemplo: try / except / else / finally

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

Ejemplo: try / finally (para completar)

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

Ejemplo: Diagrama de flujo — lazo for (hexágono)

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

Ejemplo: Diagrama de flujo — lazo for en Blockly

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

- `highlight: true` en un paso lo marca como parte de un camino: el paso y los conectores entre pasos marcados se dibujan con el color de acento. Una rama vacía no se resalta, porque no se sabe si es la que se recorre.
- `side: left` o `side: right` en un `return` elige el lado del diagrama por el que sale su carril; por omisión, sale por el lado en el que está. En `break` y `continue` elige el lado por el que sale del lazo; por omisión, sale por la derecha. Con `side: left`, el salto entra a la salida o a la condición del lazo por la izquierda. Sólo se usa en `return`, `break` y `continue`.
- `style` distinto de `blockly` es un error. `highlight` acepta sólo `true`/`false`, y `side` acepta sólo `left`/`right`.
- En `style: blockly`, `propagate: true` agrega un `raise` después del `try`. Un `try` con `highlight: true` resalta su marco y los conectores entre sus partes marcadas.
- Un `for` con forma `VARS in ITERABLE` (o `en`) o forma explícita `{var, in}` (también `{var, en}`) se dibuja como un hexágono de preparación (`para cada … en …`) con salidas `siguiente` y `terminó` en el estilo clásico, y como `for … in …:` en `style: blockly`. Admite `blankVar: true` y `blankIn: true` para dejar en blanco por separado las variables o el iterable. Si el texto no se puede descomponer (por ejemplo, una pregunta manual), en clásico mantiene el rombo con `Sí`/`No` y en `blockly` muestra `for …:`.
- `break` y `continue` fuera de un lazo, y `return` sin el fin del diagrama (`end: false`), son errores.
- `try`: `except` es una lista de `{matches, do}` (`matches` es un tipo, una lista de tipos o nada); `else` necesita algún `except`, y un `try` necesita `except` o `finally`.
- Por ahora, un salto dentro de un `try` o un `try` dentro de otro no se dibujan.

<a id="cost_table"></a>

## `cost_table`: Tabla de costos

*Estructuras de datos y algoritmos › Análisis de algoritmos.* El análisis de un algoritmo línea por línea, con el costo y las veces de cada una.

Dibuja el análisis línea por línea de un algoritmo: el código (con su sangría), el costo de
cada línea y cuántas veces se ejecuta, y el total.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `lines` | lista |  | Las líneas: `[código, costo, veces]` o `{code, cost, times}`. |
| `total` | texto |  | El costo total, debajo. |
| `blankCosts` | sí/no |  | Deja los costos en blanco. |
| `blankTimes` | sí/no |  | Deja en blanco las veces. |
| `blankTotal` | sí/no |  | Deja el total en blanco. |

**Modo ejercicio:** Campos: `blankCosts`, `blankTimes`, `blankTotal`.

Ejemplo: Análisis línea a línea (evaluación)

```yaml
type: cost_table
title: Análisis línea a línea (evaluación)
lines:
  - ["for (;;)", "c1", "n"]
  - ["    x++;", "c2", "n - 1"]
total: 2n
blankCosts: true
blankTotal: true
```

<a id="trace_table"></a>

## `trace_table`: Tabla de traza

*Estructuras de datos y algoritmos › Análisis de algoritmos.* Pruebas de escritorio de variables y trazas de operaciones sobre una estructura.

Dibuja una prueba de escritorio: columnas con las variables y una fila por paso. Las filas
que faltan hasta `rowCount` y los `null` quedan para completar. También dibuja las tablas de
traza de statics, con una secuencia de operaciones sobre una estructura de capacidad fija.

| `variant` | Qué dibuja |
| :--- | :--- |
| `stack` | Sólo cambia los rótulos por omisión, para trazas de una pila. |
| `program` | La prueba de escritorio de un programa: cada fila es `{step, stage, input, check, values, output, blanks}` y la tabla suma las columnas de etapa, paso, entrada, condición y salida que se usen. Una cadena vacía se ve como `''`, sin entrada o sin emisión como `—`, y `null` es un casillero para completar. |

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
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

**Modo ejercicio:** En `program`, `blanks` en una fila oculta esas celdas (`[output]`, `[check]`, o el nombre de
una variable): la respuesta no queda en el SVG. Campos: `blankValues`.

Ejemplo: Suma hasta leer 0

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

Ejemplo: Cero vueltas (para completar)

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

Ejemplo: Tabla de seguimiento de variables

```yaml
type: trace_table
title: Tabla de seguimiento de variables
columns: ["i", "suma"]
rows: [[0, 7], [1, null]]
rowCount: 4
```

Ejemplo: Seguimiento de pila (statics)

```yaml
type: trace_table
title: Seguimiento de pila (statics)
variant: stack
capacity: 5
pointerLabel: "TOPE: ___"
operations: ["1. push(10)", "2. pop()"]
inkSaver: false
```

Ejemplo: Lazos anidados con cambios y saltos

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

- En `program`, `stage` puede ser `initial` (estado inicial), `iteration` (iteración), `output` (salida) u otro texto; se escribe en la primera fila de cada tramo. Una fila sin `values` no muestra las variables.
- En `program` también valen las filas posicionales (una lista de valores).

<a id="dp_table"></a>

## `dp_table`: Tabla de programación dinámica

*Estructuras de datos y algoritmos › Análisis de algoritmos.* LCS, distancia de edición, mochila 0/1 y cambio de monedas, con el camino de reconstrucción.

Llena la tabla de programación dinámica del problema elegido y resalta el camino de
reconstrucción de la solución. Debajo escribe el resultado: la subsecuencia, las operaciones
de edición, los objetos elegidos o las monedas.

**Calcula:** `lcs`: la longitud y una subsecuencia común más larga. `edit`: la distancia de Levenshtein y las operaciones (sustituir, insertar, borrar). `knapsack`: el valor máximo y los objetos elegidos. `coins`: la mínima cantidad de monedas y cuáles.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `problem` | texto | `lcs`, `edit`, `knapsack`, `coins` · por defecto `lcs` | `lcs`, `edit`, `knapsack` o `coins`. |
| `a` | texto |  | En `lcs` y `edit`, el primer texto (hasta 24 caracteres). |
| `b` | texto |  | En `lcs` y `edit`, el segundo texto. |
| `weights` | lista |  | En `knapsack`, los pesos (de 1 a 15 objetos). |
| `values` | lista |  | En `knapsack`, los valores. |
| `capacity` | número |  | En `knapsack`, la capacidad de la mochila (de 1 a 40). |
| `coins` | lista |  | En `coins`, los valores de las monedas. |
| `amount` | número |  | En `coins`, el monto a formar (de 1 a 60). |
| `path` | sí/no |  | Resalta el camino de reconstrucción (por omisión, sí). |
| `blank` | sí/no |  | Deja la tabla en blanco (salvo la primera fila y columna) y el resultado. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Subsecuencia común más larga

```yaml
type: dp_table
title: Subsecuencia común más larga
problem: lcs
a: ABCBDAB
b: BDCABA
```

Ejemplo: Distancia de edición (Levenshtein)

```yaml
type: dp_table
title: Distancia de edición (Levenshtein)
problem: edit
a: kitten
b: sitting
```

Ejemplo: Ejercicio: mochila 0/1

```yaml
type: dp_table
title: "Ejercicio: mochila 0/1"
problem: knapsack
weights: [1, 3, 4, 5]
values: [1, 4, 5, 7]
capacity: 7
blank: true
```

<a id="dijkstra"></a>

## `dijkstra`: Dijkstra

*Estructuras de datos y algoritmos › Análisis de algoritmos.* La tabla de iteraciones del algoritmo de Dijkstra y los caminos mínimos.

Ejecuta Dijkstra desde `source` y dibuja la tabla de iteraciones: en cada paso, el vértice
que se visita y la distancia y el predecesor de cada vértice (✓ si ya fue visitado). Debajo,
la distancia y el camino mínimo a cada destino.

**Calcula:** Las distancias y predecesores de cada iteración; los empates se rompen por el orden de los vértices.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `edges` | lista |  | Las aristas: `"A-B:4"` (no dirigida), `"A->B:4"` (dirigida) o `{from, to, w}`. |
| `source` | texto | por defecto `` | El vértice de origen (por omisión, el primero). |
| `vertices` | lista |  | El orden de los vértices, si no sale de las aristas. |
| `directed` | sí/no |  | Toma como dirigidas las aristas escritas con `-`. |
| `paths` | sí/no |  | Agrega la tabla de caminos mínimos (por omisión, sí). |
| `blank` | sí/no |  | Deja en blanco las iteraciones y los caminos. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Caminos mínimos con Dijkstra

```yaml
type: dijkstra
title: Caminos mínimos con Dijkstra
source: A
edges: ["A-B:4", "A-C:2", "C-B:1", "B-D:5", "C-D:8", "C-E:10", "D-E:2"]
```

- Con pesos negativos es un error, porque Dijkstra no los admite.
- El grafo en sí no se dibuja; para eso alcanza con Mermaid o Graphviz.

<a id="turing"></a>

## `turing`: Máquina de Turing

*Estructuras de datos y algoritmos › Computabilidad.* La traza de configuraciones de una máquina de Turing y su tabla de transiciones.

Simula una máquina de Turing de una cinta sobre la entrada y dibuja cada configuración: el
paso, el estado y la cinta con el cabezal resaltado. Debajo, si acepta, rechaza o no se
detuvo, y la tabla de transiciones δ.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `transitions` | lista |  | Las transiciones: `"q0,1 -> q1,X,R"` (estado, símbolo leído, estado nuevo, símbolo escrito, movimiento `R`, `L` o `S`), o un mapa `"q0,1": "q1,X,R"`. |
| `input` | texto |  | La entrada (hasta 40 símbolos). |
| `start` | texto |  | El estado inicial (por omisión `q0`). |
| `accept` | lista |  | Los estados de aceptación. |
| `blankSymbol` | texto |  | El símbolo blanco (por omisión `_`). |
| `maxSteps` | número |  | Pasos máximos de la simulación (de 1 a 200, por omisión 40). |
| `table` | sí/no |  | Agrega la tabla de transiciones (por omisión, sí). |
| `blank` | sí/no |  | Dibuja sólo la configuración inicial, para completar la traza. |

**Modo ejercicio:** Campos: `blankSymbol`, `blank`.

Ejemplo: Máquina de Turing que suma 1 en binario

```yaml
type: turing
title: Máquina de Turing que suma 1 en binario
input: "1011"
start: q0
accept: [qf]
transitions:
  - "q0,0 -> q0,0,R"
  - "q0,1 -> q0,1,R"
  - "q0,_ -> q1,_,L"
  - "q1,1 -> q1,0,L"
  - "q1,0 -> qf,1,S"
  - "q1,_ -> qf,1,S"
```

<a id="code_anatomy"></a>

## `code_anatomy`: Anatomía de código

*Estructuras de datos y algoritmos › Programación introductoria.* Fragmentos breves de código con subrayados sobre tokens exactos, callouts y guías de indentación.

Dibuja un fragmento corto de código (de 1 a 16 líneas) resaltando subcadenas exactas con
etiquetas arriba, abajo o a la derecha (`pos: top | bottom | right`) y guías verticales de
indentación opcionales (`showIndent: true`).

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `variant` | texto | `c_decl` | Con `c_decl`, numera las anotaciones en orden (`1.`, `2.`, …) para la regla de la espiral en declaraciones de C. |
| `code` | texto |  | El fragmento de código (cadena multilínea o lista de líneas). |
| `lang` | texto |  | Lenguaje mostrado como insignia en la esquina superior derecha (`python`, `c`, `java`). |
| `showIndent` | sí/no |  | Dibuja guías verticales punteadas por nivel de indentación. |
| `indentSize` | número | por defecto `4` | Cantidad de espacios por nivel de indentación (por omisión 4). |
| `showLineNumbers` | sí/no |  | Muestra números de línea a la izquierda (por omisión sí si hay más de una línea). |
| `annotations` | lista |  | Lista de anotaciones `{line, match, label, pos, color, occurrence}` (hasta 16). |
| `blank` | sí/no |  | Oculta las etiquetas de las anotaciones para completarlas. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Anatomía de una función en Python

```yaml
type: code_anatomy
title: "Anatomía de una función en Python"
lang: python
showIndent: true
code: |
  def saludar(nombre, saludo="Hola"):
      mensaje = f"{saludo}, {nombre}"
      return mensaje
annotations:
  - { line: 1, match: "def", label: "Palabra clave", pos: top }
  - { line: 1, match: "saludar", label: "Nombre (snake_case)", pos: top }
  - { line: 1, match: "nombre", label: "Parámetro posicional", pos: bottom }
  - { line: 1, match: 'saludo="Hola"', label: "Parámetro por defecto", pos: bottom }
  - { line: 3, match: "return mensaje", label: "Valor de retorno", pos: right }
```

Ejemplo: Regla de la espiral en C

```yaml
type: code_anatomy
variant: c_decl
title: "Regla de la espiral en C"
lang: c
code: "int (*f)(int, int);"
annotations:
  - { line: 1, match: "f", label: "identificador", pos: top }
  - { line: 1, match: "*", label: "puntero a", pos: bottom }
  - { line: 1, match: "(int, int)", label: "función(int, int)", pos: top }
  - { line: 1, match: "int", label: "retorna int", pos: bottom }
```

<a id="expr_eval"></a>

## `expr_eval`: Evaluación de expresiones

*Estructuras de datos y algoritmos › Programación introductoria.* Cascada de reducción paso a paso de una expresión con precedencia, tipos y cortocircuito.

Muestra cómo se reduce una expresión paso a paso: en cada paso subraya la subexpresión de
mayor precedencia, dibuja la flecha hacia el valor intermedio, indica la regla aplicada y
opcionalmente muestra los tipos (`showTypes: true`) o ramas omitidas por cortocircuito.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `expr` | texto |  | La expresión inicial. |
| `steps` | lista |  | Lista de pasos `{sub, result, rule, type, skipped, blank}` (hasta 12). |
| `showTypes` | sí/no |  | Muestra insignias de tipo (`int`, `float`, `bool`, `str`, etc.) en cada paso y en el resultado final. |
| `blank` | sí/no |  | Deja en blanco las reducciones intermedias y el resultado final. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Orden de precedencia aritmética

```yaml
type: expr_eval
title: "Orden de precedencia aritmética"
expr: "2 + 3 * 4 ** 2"
showTypes: true
steps:
  - { sub: "4 ** 2", result: "16", rule: "1. Potencia (**)" }
  - { sub: "3 * 16", result: "48", rule: "2. Multiplicación (*)" }
  - { sub: "2 + 48", result: "50", rule: "3. Suma (+)" }
```

<a id="func_box"></a>

## `func_box`: Función como caja negra

*Estructuras de datos y algoritmos › Programación introductoria.* Entradas, proceso, valor de retorno (explícito o `None` implícito) y efectos secundarios como `print()`.

Representa una función como una caja negra con argumentos entrando por la izquierda, el valor
de retorno saliendo por la derecha (con flecha punteada cuando `style: implicit`) y efectos
secundarios hacia abajo (por ejemplo salida a consola con `print()`).

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `name` | texto |  | Nombre o firma de la función dentro de la caja. |
| `body` | texto |  | Línea breve opcional que resume el proceso interno. |
| `inputs` | lista |  | Lista de entradas `{name, value, type}` (o valores simples). |
| `output` | objeto |  | Salida `{value, type, style, label}` (`style`: `explicit`, `implicit` o `none`). |
| `sideEffects` | lista |  | Lista de efectos secundarios `{target, label}` dibujados hacia abajo. |
| `blank` | sí/no |  | Deja en blanco la salida y los efectos secundarios. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: print() vs return implícito None

```yaml
type: func_box
title: "print() vs return implícito None"
name: "sumar_mal(a, b)"
inputs:
  - { name: a, value: "3" }
  - { name: b, value: "5" }
sideEffects:
  - { target: consola, label: "print(8)" }
output: { value: "None", style: implicit }
```

<a id="sequence_op"></a>

## `sequence_op`: Transformación de colección

*Estructuras de datos y algoritmos › Programación introductoria.* Comparación visual antes/después de una operación sobre listas, cadenas o diccionarios (in-place vs copia).

Dibuja el estado inicial de una colección, una flecha rotulada con la operación ejecutada y su
valor de retorno, y el estado final, destacando elementos agregados o eliminados e indicando si
la operación mutó el objeto original (`inPlace: true`) o creó una nueva copia.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `before` | objeto |  | Colección inicial `{id, type, items, removed}`. |
| `op` | texto |  | Operación aplicada (por ejemplo `L.pop(1)` o `s.split(",")`). |
| `returns` | texto |  | Valor retornado por la operación. |
| `inPlace` | sí/no |  | Si es `true`, indica mutación sobre el mismo objeto; si no, creación de una nueva copia. |
| `after` | objeto |  | Colección final `{id, type, items, added, removed}`. |
| `blank` | sí/no |  | Oculta los valores del estado final y el retorno. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Mutación in-place con pop()

```yaml
type: sequence_op
title: "Mutación in-place con pop()"
before: { id: L, type: list, items: [10, 20, 30] }
op: "L.pop(1)"
returns: "20"
inPlace: true
after: { id: L, type: list, items: [10, 30], removed: [1] }
```

<a id="format_grid"></a>

## `format_grid`: Grilla de formateo (f-strings)

*Estructuras de datos y algoritmos › Programación introductoria.* Visualización celda por celda del ancho, relleno y alineación de un f-string.

Dibuja una grilla de ancho fijo numerada de `1` a `width`, diferenciando caracteres de relleno,
signo, dígitos y punto decimal, con llave inferior de alineación (`left`, `center` o `right`).

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `expr` | texto |  | Expresión f-string mostrada como subtítulo. |
| `width` | número |  | Ancho total en celdas (hasta 32). |
| `align` | texto | `left`, `center`, `right`, `<`, `^`, `>` | Alineación del contenido: `left` (`<`), `center` (`^`) o `right` (`>`). |
| `fill` | texto | por defecto ` ` | Carácter de relleno (por omisión espacio). |
| `output` | texto |  | Cadena resultante formateada. |
| `blank` | sí/no |  | Deja las celdas en blanco para completar. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Formateo con f-string centrado

```yaml
type: format_grid
title: "Formateo con f-string centrado"
expr: 'f"{42.5:*^10.2f}"'
width: 10
align: center
fill: "*"
output: "**42.50***"
```

<a id="exception_flow"></a>

## `exception_flow`: Propagación de excepciones

*Estructuras de datos y algoritmos › Programación introductoria.* Pila de llamadas mostrando `raise`, desenrollado de marcos y captura en `except` o `Traceback`.

Apila los marcos de llamada desde la base (`main`) hasta el tope y traza la propagación de una
excepción lanzada con `raise`, marcando los marcos que se desenrollan sin capturarla y el
bloque `except` donde se detiene (o el `Traceback` final si no es capturada).

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `frames` | lista |  | Lista de marcos desde la base al tope: `{name, code, raises, catches, status}`. |
| `exception` | texto |  | Nombre de la excepción (si no se infiere de `raises`). |
| `unhandled` | sí/no |  | Fuerza la caja final de `Traceback` no capturada. |
| `blank` | sí/no |  | Oculta la etiqueta de captura o el `Traceback` final. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Propagación de ValueError en la pila

```yaml
type: exception_flow
title: "Propagación de ValueError en la pila"
frames:
  - { name: main, code: "except ValueError:", catches: ValueError }
  - { name: procesar_datos, code: "return calcular(x)" }
  - { name: calcular, code: "raise ValueError('negativo')", raises: ValueError }
```

<a id="memory_map"></a>

## `memory_map`: Mapa de segmentos del proceso

*Estructuras de datos y algoritmos › Sistemas, memoria y concurrencia en C.* Espacio de direcciones virtuales con segmentos, permisos, dirección de crecimiento y variante multihilo.

Dibuja el espacio de direcciones virtuales de un proceso C (`.text`, `.rodata`, `.data`, `.bss`,
`Heap`, espacio libre y `Stack`) con sus direcciones, permisos (`r-x`, `rw-`) y flechas de
crecimiento (`up`/`down`). Con `variant: threads`, agrega pilas privadas y TLS por hilo.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `variant` | texto | `process`, `threads` · por defecto `process` | `process` (por omisión) o `threads`. |
| `direction` | texto | `low_to_high`, `high_to_low` · por defecto `low_to_high` | `low_to_high` (direcciones bajas abajo, por omisión) o `high_to_low`. |
| `segments` | lista |  | Lista de segmentos `{name, addr, perms, grow, note, kind}` (`kind: gap` dibuja espacio libre punteado). |
| `threads` | lista |  | En `variant: threads`, lista de nombres de hilos. |
| `blank` | sí/no |  | Oculta nombres, permisos y notas de los segmentos. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Espacio de direcciones virtuales de un proceso C

```yaml
type: memory_map
title: "Espacio de direcciones virtuales de un proceso C"
variant: process
direction: low_to_high
segments:
  - { name: ".text", addr: "0x00400000", perms: "r-x", note: "código máquina" }
  - { name: ".rodata", addr: "0x00600000", perms: "r--", note: "literales" }
  - { name: ".data", addr: "0x00601000", perms: "rw-", note: "globales" }
  - { name: "Heap", perms: "rw-", grow: up, note: "malloc / free" }
  - { name: "Libre", kind: gap }
  - { name: "Stack", addr: "0x7fffffff", perms: "rw-", grow: down, note: "frames locales" }
```

<a id="heap_allocator"></a>

## `heap_allocator`: Asignador del heap

*Estructuras de datos y algoritmos › Sistemas, memoria y concurrencia en C.* Bloques contiguos del heap con cabeceras, fragmentación, coalescing y desbordamientos.

Representa una franja física contigua de bloques del heap con su cabecera de metadatos
(`size|flag`), estado (`free`, `allocated`, `corrupted`), fusión de bloques libres
(`variant: coalesce` con `steps`) y escritura fuera de límites (`variant: overflow`).

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `variant` | texto | `blocks`, `coalesce`, `overflow` · por defecto `blocks` | `blocks` (por omisión), `coalesce` u `overflow`. |
| `blocks` | lista |  | Lista de bloques `{id, size, state, header, label, mergedFrom}`. |
| `steps` | lista |  | Lista de estados `{label, blocks}` para mostrar antes y después (coalescing). |
| `overflow` | objeto |  | En `variant: overflow`, `{label}` dibuja la invasión roja sobre bloques vecinos. |
| `blank` | sí/no |  | Deja en blanco cabeceras y contenido de los bloques. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Coalescing de bloques libres adyacentes

```yaml
type: heap_allocator
title: "Coalescing de bloques libres adyacentes"
variant: coalesce
steps:
  - label: "Antes de free(B)"
    blocks:
      - { id: A, size: 32, state: free, header: "32|0" }
      - { id: B, size: 64, state: allocated, header: "64|1", label: "bloque a liberar" }
      - { id: C, size: 32, state: free, header: "32|0" }
  - label: "Después de free(B) + coalescing"
    blocks:
      - { id: ABC, size: 128, state: free, header: "128|0", mergedFrom: [A, B, C] }
```

<a id="bitwise_op"></a>

## `bitwise_op`: Operaciones bit a bit

*Estructuras de datos y algoritmos › Sistemas, memoria y concurrencia en C.* Alineación bit a bit de operandos (`&`, `|`, `^`, `~`), desplazamientos (`<<`, `>>`) y bitmasks.

Alinea operandos en binario bit por bit con el resultado calculado automáticamente (en binario
y hexadecimal). Soporta desplazamientos lógicos y aritméticos (`variant: shift`) y mapas de
banderas nombradas por posición de bit (`variant: bitmask`).

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `variant` | texto | `binary_op`, `shift`, `bitmask` · por defecto `binary_op` | `binary_op` (por omisión), `shift` o `bitmask`. |
| `bits` | número | por defecto `8` | Cantidad de bits (4 a 32; por omisión 8). |
| `op` | texto | `&`, `|`, `^`, `~`, `<<`, `>>` | Operador: `&`, `\|`, `^`, `~`, `<<` o `>>`. |
| `operands` | lista |  | Lista de operandos `{label, value, highlight, note}` (`value` acepta `0b…`, `0x…` o decimal). |
| `result` | objeto |  | Resultado opcional `{label, value, hex, note}` (se calcula automáticamente si se omite). |
| `amount` | número |  | En `shift`, cantidad de posiciones a desplazar. |
| `arithmetic` | sí/no |  | En `shift` con `>>`, conserva el bit de signo (desplazamiento aritmético). |
| `shift` |  |  | Objeto opcional `{amount, arithmetic}` como alternativa a los campos planos. |
| `flags` | lista |  | En `bitmask`, lista de banderas `{bit, name, set}`. |
| `blank` | sí/no |  | Deja en blanco los bits del resultado. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Activación de flags de error con máscara (OR)

```yaml
type: bitwise_op
title: "Activación de flags de error con máscara (OR)"
variant: binary_op
bits: 8
op: "|"
operands:
  - { label: estado, value: "0b00000101", note: "ERR_IO | ERR_EOF" }
  - { label: mascara, value: "0b00010000", highlight: [4], note: "ERR_PERM (1 << 4)" }
result: { label: nuevo, value: "0b00010101", hex: "0x15" }
```

<a id="stream_io"></a>

## `stream_io`: Flujos estándar y cursor FILE *

*Estructuras de datos y algoritmos › Sistemas, memoria y concurrencia en C.* Descriptores `stdin`/`stdout`/`stderr`, redirecciones y posicionamiento con `fseek`/`ftell`.

Con `variant: std_streams`, muestra los canales `0: stdin`, `1: stdout` y `2: stderr` de un
proceso y sus redirecciones. Con `variant: file_cursor`, dibuja el buffer opcional, los
registros/bytes en disco con offsets, el cursor actual y las anclas `SEEK_SET`, `SEEK_CUR` y
`SEEK_END`.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `variant` | texto | `std_streams`, `file_cursor` | `std_streams` o `file_cursor`. |
| `process` | texto |  | En `std_streams`, nombre del proceso. |
| `stdin` | texto |  | En `std_streams`, origen de `stdin`. |
| `stdout` | texto |  | En `std_streams`, destino de `stdout`. |
| `stderr` | texto |  | En `std_streams`, destino de `stderr`. |
| `file` | texto |  | En `file_cursor`, nombre del archivo. |
| `records` | lista |  | En `file_cursor`, lista de registros o bloques. |
| `recordSize` | número | por defecto `16` | En `file_cursor`, tamaño en bytes de cada registro (por omisión 16). |
| `cursor` | número |  | En `file_cursor`, índice actual del cursor. |
| `buffer` | texto |  | En `file_cursor`, contenido opcional del buffer en RAM. |
| `anchors` | lista |  | En `file_cursor`, anclas `[{kind, index, label}]` (`SEEK_SET`, `SEEK_CUR`, `SEEK_END`). |
| `blank` | sí/no |  | Oculta etiquetas de destino o desplazamiento del cursor. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Posicionamiento aleatorio con fseek

```yaml
type: stream_io
title: "Posicionamiento aleatorio con fseek"
variant: file_cursor
file: "registros.bin"
records: ["reg[0]", "reg[1]", "reg[2]", "reg[3]"]
recordSize: 16
cursor: 2
anchors:
  - { kind: SEEK_SET, index: 0 }
  - { kind: SEEK_CUR, index: 2, label: "ftell() = 32" }
  - { kind: SEEK_END, index: 4 }
```

<a id="contract_box"></a>

## `contract_box`: Contratos y Triples de Hoare

*Estructuras de datos y algoritmos › Sistemas, memoria y concurrencia en C.* Diseño por contrato, triples `{P} S {Q}`, preservación de invariantes de lazo y obligaciones cliente/proveedor.

Diagrama contratos formales en tres variantes: triple de Hoare (`hoare`), ciclo completo de un
invariante de lazo (`loop_invariant`) y tabla de obligaciones/beneficios cliente vs proveedor
(`responsibility`).

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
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

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Triple de Hoare para división segura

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

<a id="concurrency_timeline"></a>

## `concurrency_timeline`: Cronograma de concurrencia

*Estructuras de datos y algoritmos › Sistemas, memoria y concurrencia en C.* Carriles de hilos, secciones críticas, bloqueos en condvar, barreras y data races.

Muestra la ejecución concurrente de varios hilos en el tiempo (`t0..tN`), distinguiendo
secciones críticas, esperas bloqueadas, condiciones de carrera (`race`), barreras y flechas de
señalización entre hilos (`target`).

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `variant` | texto | `race`, `mutex`, `condvar`, `barrier`, `rwlock` · por defecto `mutex` | `race`, `mutex` (por omisión), `condvar`, `barrier` o `rwlock`. |
| `threads` | lista |  | Lista de nombres de hilos (hasta 6). |
| `events` | lista |  | Lista de eventos `{t, thread, op, state, target, note}` (`state`: `normal`, `critical`, `blocked`, `race`, `barrier`). |
| `blank` | sí/no |  | Oculta notas de los eventos. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Productor-Consumidor con mutex y condvar

```yaml
type: concurrency_timeline
title: "Productor-Consumidor con mutex y condvar"
variant: condvar
threads: ["Consumidor", "Productor"]
events:
  - { t: 0, thread: "Consumidor", op: "lock(m)" }
  - { t: 1, thread: "Consumidor", op: "cond_wait(cv, m)", state: blocked, note: "libera m" }
  - { t: 2, thread: "Productor", op: "lock(m)" }
  - { t: 3, thread: "Productor", op: "push(dato)" }
  - { t: 4, thread: "Productor", op: "cond_signal(cv)", target: "Consumidor" }
  - { t: 5, thread: "Productor", op: "unlock(m)" }
  - { t: 6, thread: "Consumidor", op: "read(dato)", state: critical, note: "readquiere m" }
```

<a id="generics_variance"></a>

## `generics_variance`: Varianza de genéricos

*Estructuras de datos y algoritmos › OOP, JVM y estructuras avanzadas.* Invariancia, covarianza (`? extends T`), contravarianza (`? super T`), regla PECS y type erasure en Java.

Visualiza relaciones de subtipado entre tipos parametrizados (`variant: variance`), la regla
PECS (`variant: pecs`) y la transformación del código genérico a bytecode borrado por `javac`
(`variant: erasure`).

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `variant` | texto | `variance`, `pecs`, `erasure` · por defecto `variance` | `variance` (por omisión), `pecs` o `erasure`. |
| `base` | texto |  | Tipo base (`Animal`, `Number`, `T`). |
| `sub` | texto |  | Subtipo (`Perro`). |
| `container` | texto |  | Contenedor genérico (`List`). |
| `cases` | lista |  | Lista personalizada de casos `{left, right, relation, label}`. |
| `source` | texto |  | En `erasure`, código fuente genérico (`.java`). |
| `bytecode` | texto |  | En `erasure`, código equivalente tras borrado de tipos (`.class`). |
| `blank` | sí/no |  | Oculta las relaciones o el resultado del borrado de tipos. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Varianza de genéricos en Java

```yaml
type: generics_variance
title: "Varianza de genéricos en Java"
variant: variance
base: Animal
sub: Perro
container: List
```

<a id="vtable"></a>

## `vtable`: Tabla de métodos virtuales (vtable)

*Estructuras de datos y algoritmos › OOP, JVM y estructuras avanzadas.* Puntero `klass` desde una instancia en el heap hacia la vtable de su clase dinámica y despacho dinámico.

Muestra un objeto en el heap con su puntero `klass` apuntando a la tabla de métodos virtuales
de su clase dinámica, distinguiendo métodos heredados y sobrescritos y resaltando la llamada
despachada (`call`).

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `instance` | texto |  | Encabezado de la instancia en el heap (por ejemplo `e : Gerente`). |
| `call` | texto |  | Llamada resaltada para ilustrar el despacho dinámico. |
| `classes` | lista |  | Lista de tablas `{name, methods: [{name, target, overridden}]}`. |
| `blank` | sí/no |  | Oculta los destinos de los métodos en la vtable. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Despacho dinámico mediante vtable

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

<a id="graph"></a>

## `graph`: Grafo genérico

*Estructuras de datos y algoritmos › OOP, JVM y estructuras avanzadas.* Grafos dirigidos o no dirigidos, ponderados o no, con estados de recorrido por nodo y arista.

Dibuja un grafo genérico con disposición circular automática (o coordenadas explícitas `x, y`),
pesos opcionales y estados visuales para algoritmos (`unvisited`, `frontier`, `visited`,
`tree`, `cycle`).

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `directed` | sí/no |  | Si es `true`, las aristas llevan flechas dirigidas. |
| `nodes` | lista |  | Lista de nodos (nombres u objetos `{id, state, x, y}`). |
| `edges` | lista |  | Lista de aristas (`"A-B:4"`, `"A->B:4"` u objetos `{from, to, weight, state, directed}`). |
| `blank` | sí/no |  | Oculta las etiquetas de los nodos. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Recorrido BFS en grafo ponderado

```yaml
type: graph
title: "Recorrido BFS en grafo ponderado"
directed: true
nodes:
  - { id: A, state: visited }
  - { id: B, state: visited }
  - { id: C, state: frontier }
  - { id: D, state: unvisited }
edges:
  - { from: A, to: B, weight: 4, state: tree }
  - { from: A, to: C, weight: 2, state: tree }
  - { from: B, to: D, weight: 5 }
  - { from: C, to: D, weight: 1 }
```

<a id="trie"></a>

## `trie`: Trie (árbol de prefijos)

*Estructuras de datos y algoritmos › OOP, JVM y estructuras avanzadas.* Árbol de prefijos con aristas etiquetadas por carácter y marcas de fin de palabra.

Construye automáticamente el árbol de prefijos a partir de `words`, rotulando cada transición
con su carácter y marcando los nodos terminales con doble círculo. Con `highlight` resalta un
prefijo o palabra buscada.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `words` | lista |  | Lista de palabras insertadas en el trie (hasta 16). |
| `highlight` | texto |  | Prefijo o palabra cuyo camino se resalta. |
| `blank` | sí/no |  | Oculta las letras de las aristas. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Trie de prefijos

```yaml
type: trie
title: "Trie de prefijos"
words: [casa, caso, cama, copa]
highlight: casa
```

<a id="disjoint_set"></a>

## `disjoint_set`: Conjuntos disjuntos (Union-Find)

*Estructuras de datos y algoritmos › OOP, JVM y estructuras avanzadas.* Bosque de conjuntos disjuntos con punteros al padre, rango y compresión de caminos.

Representa un bosque Union-Find a partir del arreglo `parent[]`, dibujando las raíces, las
flechas al padre, los rangos opcionales (`rank`) y el arreglo subyacente. Con `snapshots`
muestra el antes y después de una compresión de caminos.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `parent` | lista |  | Lista de índices padre (un nodo es raíz si `parent[i] == i`). |
| `rank` | lista |  | Lista opcional de rangos por nodo. |
| `snapshots` | lista |  | Lista de instantes `{label, parent, rank}` para comparar antes y después. |
| `blank` | sí/no |  | Oculta los valores del arreglo `parent[]` y los nodos. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Union-Find con compresión de caminos

```yaml
type: disjoint_set
title: "Union-Find con compresión de caminos"
snapshots:
  - { label: "Antes de find(3)", parent: [0, 0, 1, 2], rank: [2, 1, 0, 0] }
  - { label: "Después de find(3)", parent: [0, 0, 0, 0], rank: [2, 0, 0, 0] }
```

<a id="io_pipeline"></a>

## `io_pipeline`: Tubería de I/O (Decorator)

*Estructuras de datos y algoritmos › OOP, JVM y estructuras avanzadas.* Encadenamiento de streams/decoradores y orden inverso de cierre (`try-with-resources`).

Muestra el flujo de datos a través de una cadena de envoltorios de I/O (`stages`) y, debajo,
la flecha de cierre en orden inverso tal como la ejecuta `try-with-resources` en Java.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `stages` | lista |  | Lista de etapas (`{name, detail}` o texto, hasta 7). |
| `showCloseOrder` | sí/no | por defecto `true` | Muestra la flecha de cierre inverso (por omisión `true`). |
| `blank` | sí/no |  | Oculta el rótulo del orden de cierre. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Cadena de decoradores I/O y try-with-resources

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

<a id="flame_graph"></a>

## `flame_graph`: Gráfico de llamas (Flame Graph)

*Estructuras de datos y algoritmos › OOP, JVM y estructuras avanzadas.* Distribución jerárquica de muestras de CPU por marco de pila.

Apila marcos de ejecución desde la base hacia arriba con anchos proporcionales al porcentaje
de muestras de CPU (`pct`), para leer perfiles de `async-profiler` o JFR de forma reproducible.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `root` | objeto |  | Árbol jerárquico `{name, pct, children}` (profundidad máxima 8). |
| `blank` | sí/no |  | Oculta los porcentajes de los marcos superiores. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Perfil de CPU (Flame Graph)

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

<a id="truth_table"></a>

## `truth_table`: Tabla de verdad

*Sistemas de computación › Sistemas digitales.* Tablas de verdad de una o varias funciones, con columnas intermedias y formas canónicas.

Evalúa una o varias expresiones booleanas en todas las combinaciones de sus variables y
dibuja la tabla, con los unos resaltados. Con `steps`, agrega una columna por cada
subexpresión, para mostrar cómo se llega al resultado; con `canonical`, la suma de mintérminos
y el producto de maxtérminos.

**Calcula:** El valor de cada salida y de cada subexpresión en cada fila. Las formas canónicas Σm(…) y ΠM(…).

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `expr` | texto |  | La expresión, como `A·B + !C`. NOT: `!A`, `~A`, `¬A`, `A'`; AND: `&`, `·`, `*` o yuxtaposición (`A B`, `AB'C`); OR: `+`, `\|`; XOR: `^`, `⊕`; también `AND`, `OR`, `NOT`, `XOR`, `NAND`, `NOR`, `XNOR`. |
| `outputs` | lista |  | Varias salidas que comparten variables: `[{name, expr}]` o una lista de expresiones (hasta 8). |
| `name` | texto |  | El nombre de la salida (por omisión `F`). |
| `vars` | lista |  | Las variables, en orden (por omisión, alfabético). Obligatorias con `minterms`. |
| `minterms` | lista |  | La función por sus mintérminos, en lugar de `expr`. |
| `maxterms` | lista |  | La función por sus maxtérminos. |
| `dontcares` | lista |  | Las combinaciones indiferentes, que salen como X. |
| `steps` | sí/no |  | Agrega una columna por cada subexpresión (hasta 10). |
| `canonical` | sí/no |  | Escribe las formas canónicas debajo. |
| `index` | sí/no |  | La columna con el número de mintérmino (por omisión, sí). |
| `notation` | texto | `overline`, `prime`, `neg`, `python` | Cómo se escribe la negación en los encabezados: `overline` (barra), `prime` (A'), `neg` (¬A) o `python` (`and`/`or`/`not`). |
| `multiLetterVars` | sí/no |  | Con `true`, `AB` es una variable; por omisión, varias mayúsculas juntas son variables de una letra (en `variant: python` es `true` por omisión). |
| `variant` | texto | `python` | Con `python`, formatea `True`/`False`, acepta `and`/`or`/`not` y oculta la columna `m` por omisión. |
| `shortCircuit` | sí/no |  | Con `true`, atenúa las celdas de los operandos derechos omitidos por cortocircuito en Python. |
| `blank` | sí/no |  | Deja en blanco las salidas, las columnas intermedias y las formas canónicas. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Función mayoría de tres entradas

```yaml
type: truth_table
title: Función mayoría de tres entradas
expr: "A·B + A·C + B·C"
name: M
canonical: true
```

Ejemplo: Tabla con columnas intermedias

```yaml
type: truth_table
title: Tabla con columnas intermedias
outputs:
  - { name: F, expr: "!(A + B) · C" }
  - { name: G, expr: "A XOR C" }
steps: true
```

Ejemplo: Ejercicio: completar la salida

```yaml
type: truth_table
title: "Ejercicio: completar la salida"
vars: [A, B, C, D]
minterms: [1, 3, 7, 11, 15]
dontcares: [0, 2, 5]
blank: true
canonical: true
```

Ejemplo: Cortocircuito lógico en Python (and)

```yaml
type: truth_table
variant: python
shortCircuit: true
title: "Cortocircuito lógico en Python (and)"
expr: "edad_ok and tiene_entrada"
```

<a id="karnaugh"></a>

## `karnaugh`: Mapa de Karnaugh

*Sistemas de computación › Sistemas digitales.* Mapas de 2 a 4 variables con los agrupamientos mínimos y la expresión simplificada.

Dibuja el mapa de Karnaugh de la función, con las filas y columnas en código Gray y el número
de mintérmino en cada celda. Minimiza la función (Quine-McCluskey con cobertura exacta),
dibuja cada grupo, también los que dan la vuelta por los bordes, y escribe la suma de
productos o el producto de sumas mínimo.

**Calcula:** Los implicantes primos y una cobertura mínima (menos términos y, a igualdad, menos literales). La expresión mínima en SOP (agrupando unos) o POS (agrupando ceros), usando las indiferentes.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `expr` | texto |  | La función como expresión (ver [`truth_table`](#truth_table)). |
| `vars` | lista |  | Las variables (de 2 a 4); las primeras van en las filas. |
| `minterms` | lista |  | La función por sus mintérminos. |
| `maxterms` | lista |  | La función por sus maxtérminos. |
| `dontcares` | lista |  | Las combinaciones indiferentes, que salen como X. |
| `name` | texto |  | El nombre de la función (por omisión `F`). |
| `form` | texto | `sop`, `pos` · por defecto `sop` | `sop` (suma de productos) o `pos` (producto de sumas). |
| `groups` | sí/no |  | Dibuja los agrupamientos (por omisión, sí). |
| `implicants` | sí/no |  | Lista debajo cada implicante con los mintérminos que cubre. |
| `result` | sí/no |  | Escribe la expresión simplificada (por omisión, sí). |
| `notation` | texto |  | `overline`, `prime` o `neg`. |
| `multiLetterVars` | sí/no |  | Con `true`, `AB` es una variable. |
| `blank` | sí/no |  | Oculta los grupos y deja la expresión en blanco; las celdas se ven. |
| `blankGroups` | sí/no |  | Oculta sólo los grupos. |
| `blankCells` | sí/no |  | Oculta también los valores de las celdas. |

**Modo ejercicio:** Campos: `blank`, `blankGroups`, `blankCells`.

Ejemplo: Mapa de Karnaugh de 4 variables

```yaml
type: karnaugh
title: Mapa de Karnaugh de 4 variables
vars: [A, B, C, D]
minterms: [0, 1, 2, 5, 6, 7, 8, 9, 10, 14]
implicants: true
```

Ejemplo: Con condiciones indiferentes (forma POS)

```yaml
type: karnaugh
title: Con condiciones indiferentes (forma POS)
vars: [A, B, C, D]
minterms: [1, 3, 7, 11, 15]
dontcares: [0, 2, 5]
form: pos
```

Ejemplo: Ejercicio: agrupar y simplificar

```yaml
type: karnaugh
title: "Ejercicio: agrupar y simplificar"
expr: "A'B'C + A'BC + AB'C + ABC'"
blank: true
```

<a id="logic_circuit"></a>

## `logic_circuit`: Circuito lógico

*Sistemas de computación › Sistemas digitales.* El circuito con compuertas que implementa una expresión booleana.

Convierte la expresión en un circuito con compuertas AND, OR, XOR, NAND, NOR, XNOR y NOT. Las
entradas bajan por rieles verticales a la izquierda y cada compuerta se ubica por su
profundidad; la negación de una AND, OR o XOR se dibuja como la compuerta negada.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `expr` | texto |  | La expresión (ver [`truth_table`](#truth_table)). |
| `output` | texto |  | El nombre de la salida (por omisión `F`). |
| `vars` | lista |  | El orden de las variables en los rieles. |
| `rails` | sí/no |  | Rieles verticales para las entradas (por omisión, sí); sin ellos, cada entrada se rotula en su compuerta. |
| `basicGates` | sí/no |  | Sólo AND, OR, XOR y NOT (una NAND sale como AND y NOT). |
| `showExpr` | sí/no |  | Escribe la expresión debajo (por omisión, sí). |
| `notation` | texto |  | `overline`, `prime` o `neg`. |
| `multiLetterVars` | sí/no |  | Con `true`, `AB` es una variable. |

Ejemplo: Circuito de la función mayoría

```yaml
type: logic_circuit
title: Circuito de la función mayoría
expr: "A·B + A·C + B·C"
output: M
```

Ejemplo: Compuertas negadas y XOR

```yaml
type: logic_circuit
title: Compuertas negadas y XOR
expr: "!(A·B) ⊕ (C + !D)"
output: Y
```

<a id="pipeline"></a>

## `pipeline`: Pipeline

*Sistemas de computación › Arquitectura de computadoras.* El diagrama de ciclos de un pipeline de 5 etapas, con riesgos, burbujas y forwarding.

Ubica cada instrucción en las etapas IF, ID, EX, MEM y WB ciclo por ciclo. Detecta las
dependencias de datos (RAW) entre instrucciones e inserta las burbujas necesarias, con o sin
forwarding; dibuja las flechas de cada dependencia y debajo los ciclos totales, las burbujas y
el CPI.

**Calcula:** Sin forwarding, el consumidor lee en ID en el mismo ciclo del WB del productor (escritura en la primera mitad, lectura en la segunda). Con forwarding, de EX a EX; después de un load, de MEM a EX, con una burbuja (load-use). Mientras una instrucción espera en ID, la siguiente queda retenida en IF.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `instructions` | lista |  | Las instrucciones (hasta 40): `"lw $t0, 0($s0)"`, `"add $t1, $t0, $t2"`. Reconoce cargas, almacenamientos, saltos y operaciones; `$zero` no genera dependencias. También `{text, dest, src, load}` para fijar los registros. |
| `forwarding` | sí/no |  | Con forwarding (por omisión, sí). |
| `arrows` | sí/no |  | Dibuja las flechas de las dependencias (por omisión, sí). |
| `summary` | sí/no |  | Escribe los ciclos totales, las burbujas y el CPI (por omisión, sí). |
| `hazards` | sí/no |  | Lista las dependencias RAW debajo (por omisión, sí). |
| `blank` | sí/no |  | Deja la grilla de ciclos vacía y los resultados en blanco. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Pipeline MIPS de 5 etapas con forwarding

```yaml
type: pipeline
title: Pipeline MIPS de 5 etapas con forwarding
instructions:
  - "lw $t0, 0($s0)"
  - "add $t1, $t0, $t2"
  - "sub $t3, $t1, $t4"
  - "sw $t3, 4($s0)"
  - "and $t5, $t6, $t7"
```

Ejemplo: El mismo código sin forwarding

```yaml
type: pipeline
title: El mismo código sin forwarding
forwarding: false
instructions:
  - "lw $t0, 0($s0)"
  - "add $t1, $t0, $t2"
  - "sub $t3, $t1, $t4"
  - "sw $t3, 4($s0)"
  - "and $t5, $t6, $t7"
```

- No modela riesgos de control (saltos) ni estructurales.

<a id="ieee754"></a>

## `ieee754`: IEEE 754

*Sistemas de computación › Arquitectura de computadoras.* La codificación de un número en punto flotante, en los dos sentidos.

Dibuja los campos de signo, exponente y mantisa de un número en precisión media, simple o
doble, y los pasos: el número en binario y normalizado, el exponente sesgado, la mantisa, el
hexadecimal, el valor que queda guardado y el error de redondeo. Parte de un valor decimal o de
los bits.

**Calcula:** La codificación con redondeo al par más cercano, también para media precisión. Los casos especiales: cero, subnormales, infinito y NaN.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `value` | número |  | El número: `-6.75`, `0.1`, o `"inf"`, `"-inf"`, `"nan"`. |
| `bits` | texto |  | Los bits, en hexadecimal (`"0x41460000"`) o en binario con todos sus dígitos. |
| `hex` | texto |  | Lo mismo que `bits`. |
| `format` | texto | `half`, `single`, `double`, `16`, `32`, `64` · por defecto `single` | `half` (16 bits), `single` (32) o `double` (64). |
| `blank` | sí/no |  | Si se dio el valor, oculta los bits y los pasos; si se dieron los bits, oculta los pasos. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: −6,75 en precisión simple

```yaml
type: ieee754
title: "−6,75 en precisión simple"
value: -6.75
```

Ejemplo: 0,1 no es representable exactamente

```yaml
type: ieee754
title: "0,1 no es representable exactamente"
value: 0.1
format: single
```

Ejemplo: Ejercicio: decodificar

```yaml
type: ieee754
title: "Ejercicio: decodificar"
bits: "0x41460000"
blank: true
```

<a id="cache"></a>

## `cache`: Memoria caché

*Sistemas de computación › Arquitectura de computadoras.* La simulación de una caché directa o asociativa sobre una secuencia de accesos.

Divide la dirección en tag, índice y offset, simula cada acceso y dibuja una tabla con su
tag, índice, offset, si fue acierto o fallo (y de qué tipo) y qué bloque desalojó. Debajo, la
tasa de aciertos y el contenido final de la caché.

**Calcula:** Los bits de tag, índice y offset a partir de los tamaños. Aciertos y fallos con reemplazo LRU o FIFO. El tipo de cada fallo: forzoso (primer acceso al bloque), de capacidad (fallaría también en una caché totalmente asociativa del mismo tamaño) o de conflicto.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `addressBits` | número |  | Bits de la dirección (de 4 a 64, por omisión 16). |
| `cacheSize` | número |  | Tamaño de la caché en bytes, potencia de 2 (`64`, `"1KB"`). |
| `blockSize` | número |  | Tamaño de bloque en bytes, potencia de 2. |
| `associativity` | número |  | `1` (correspondencia directa), 2, 4… vías o `"full"` (totalmente asociativa). |
| `policy` | texto | `lru`, `fifo` · por defecto `lru` | `lru` o `fifo`. |
| `accesses` | lista |  | Las direcciones accedidas: `"0x040"`, `"0b1010"` o enteros (hasta 64). |
| `missTypes` | sí/no |  | La columna con el tipo de fallo (por omisión, sí). |
| `finalState` | sí/no |  | La tabla con el contenido final (por omisión, sí; hasta 64 bloques). |
| `blank` | sí/no |  | Deja en blanco tag, índice, offset, resultado y el contenido final. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Caché de correspondencia directa

```yaml
type: cache
title: Caché de correspondencia directa
addressBits: 12
cacheSize: 64
blockSize: 8
associativity: 1
accesses: ["0x000", "0x004", "0x010", "0x040", "0x000", "0x048", "0x010", "0x080", "0x044"]
```

Ejemplo: La misma secuencia con 2 vías (LRU)

```yaml
type: cache
title: La misma secuencia con 2 vías (LRU)
addressBits: 12
cacheSize: 64
blockSize: 8
associativity: 2
accesses: ["0x000", "0x004", "0x010", "0x040", "0x000", "0x048", "0x010", "0x080", "0x044"]
finalState: false
```

<a id="cpu_scheduling"></a>

## `cpu_scheduling`: Planificación de CPU

*Sistemas de computación › Sistemas operativos.* El diagrama de Gantt y los tiempos de FCFS, SJF, SRTF, Round Robin y prioridades.

Simula la planificación de los procesos y dibuja el diagrama de Gantt, con la CPU ociosa
cuando no hay nadie listo y una flecha en cada llegada. Debajo, la tabla con el instante de
fin y los tiempos de retorno, espera y respuesta de cada proceso, y sus promedios.

**Calcula:** FCFS, SJF y prioridad no expropiativos; SRTF y prioridad expropiativos; Round Robin con quantum. En Round Robin, los que llegan durante un quantum entran a la cola antes que el expropiado. Los empates se rompen por llegada y después por el orden de la lista.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `processes` | lista |  | Los procesos (hasta 26): `{name, arrival, burst, priority}`. `arrival` es 0 por omisión; la prioridad más alta es el número menor. |
| `algorithm` | texto | `fcfs`, `sjf`, `srtf`, `rr`, `priority`, `priority_preemptive` · por defecto `fcfs` | `fcfs`, `sjf`, `srtf`, `rr`, `priority` o `priority_preemptive`. |
| `quantum` | número |  | El quantum de Round Robin (por omisión 2). |
| `blank` | sí/no |  | Deja el Gantt vacío (con la escala de tiempo) y los tiempos en blanco. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Planificación SRTF

```yaml
type: cpu_scheduling
title: Planificación SRTF
algorithm: srtf
processes:
  - { name: P1, arrival: 0, burst: 8 }
  - { name: P2, arrival: 1, burst: 4 }
  - { name: P3, arrival: 2, burst: 9 }
  - { name: P4, arrival: 3, burst: 5 }
```

Ejemplo: Round Robin

```yaml
type: cpu_scheduling
title: Round Robin
algorithm: rr
quantum: 3
processes:
  - { name: A, arrival: 0, burst: 5 }
  - { name: B, arrival: 1, burst: 3 }
  - { name: C, arrival: 2, burst: 6 }
  - { name: D, arrival: 9, burst: 2 }
```

Ejemplo: Ejercicio: prioridad no expropiativa

```yaml
type: cpu_scheduling
title: "Ejercicio: prioridad no expropiativa"
algorithm: priority
blank: true
processes:
  - { name: P1, arrival: 0, burst: 10, priority: 3 }
  - { name: P2, arrival: 0, burst: 1, priority: 1 }
  - { name: P3, arrival: 0, burst: 2, priority: 4 }
  - { name: P4, arrival: 0, burst: 1, priority: 5 }
  - { name: P5, arrival: 0, burst: 5, priority: 2 }
```

<a id="page_table"></a>

## `page_table`: Tabla de páginas

*Sistemas de computación › Sistemas operativos.* La traducción de direcciones lógicas a físicas con paginación.

Dibuja la tabla de páginas (página, marco, bit de validez) y la traducción de cada dirección
lógica: número de página, desplazamiento, marco y dirección física, o el fallo de página.

**Calcula:** página = dirección div tamaño; offset = dirección mod tamaño; física = marco × tamaño + offset.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `pageSize` | número |  | Tamaño de página en bytes, potencia de 2. |
| `table` | lista |  | El marco de cada página; `null` es una página que no está en memoria. |
| `addresses` | lista |  | Las direcciones lógicas, en decimal o en hexadecimal. |
| `base` | texto | `dec`, `hex` · por defecto `dec` | `dec` o `hex`: cómo se escriben las direcciones. |
| `formula` | sí/no |  | Escribe las fórmulas debajo (por omisión, sí). |
| `blank` | sí/no |  | Deja en blanco la traducción. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Traducción de direcciones con paginación

```yaml
type: page_table
title: Traducción de direcciones con paginación
pageSize: 1024
table: [5, 2, null, 7, 0]
addresses: [1500, 3100, 4095, 2100, 6000]
```

<a id="page_replacement"></a>

## `page_replacement`: Reemplazo de páginas

*Sistemas de computación › Sistemas operativos.* FIFO, LRU, óptimo y reloj sobre una cadena de referencias, para compararlos.

Simula los algoritmos de reemplazo sobre la cadena de referencias y dibuja, para cada uno,
una grilla con el contenido de cada marco en cada paso, la página que entra resaltada y los
fallos marcados. Con varios algoritmos, uno debajo del otro, con sus tasas de fallos.

**Calcula:** FIFO, LRU, óptimo (OPT, el que se usa más lejos en el futuro) y reloj (segunda oportunidad, con el bit de referencia marcado *).

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `frames` | número |  | Cantidad de marcos (de 1 a 16, por omisión 3). |
| `references` | lista |  | La cadena de referencias (hasta 60). |
| `algorithm` | texto |  | Un algoritmo, `fifo`, `lru`, `opt` o `clock`. |
| `algorithms` | lista |  | Varios algoritmos para comparar. |
| `blank` | sí/no |  | Deja la grilla y los fallos en blanco. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Algoritmos de reemplazo de páginas

```yaml
type: page_replacement
title: Algoritmos de reemplazo de páginas
frames: 3
references: [7, 0, 1, 2, 0, 3, 0, 4, 2, 3, 0, 3, 2, 1, 2, 0, 1, 7, 0, 1]
algorithms: [fifo, lru, opt]
```

Ejemplo: Algoritmo del reloj

```yaml
type: page_replacement
title: Algoritmo del reloj
frames: 3
references: [1, 2, 3, 2, 4, 1, 5, 2, 1, 2, 3, 5]
algorithm: clock
```

<a id="subnetting"></a>

## `subnetting`: Subnetting

*Sistemas de computación › Redes.* Subredes IPv4 de igual tamaño o con VLSM, con su mapa de direcciones.

Divide una red IPv4 en subredes, de igual tamaño o con VLSM según los hosts que necesita cada
una, y dibuja la tabla con la red, el prefijo, la máscara, el primer y el último host y el
broadcast de cada subred, más un mapa del espacio de direcciones.

**Calcula:** Con VLSM, el prefijo mínimo para cada pedido y la asignación alineada, de la subred más grande a la más chica. Los hosts útiles de cada subred (las /31 y /32, 2 y 1).

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `network` | texto |  | La red, `A.B.C.D/n` (prefijo de 0 a 30). |
| `subnets` | lista |  | Las subredes con VLSM: `{name, hosts}` o sólo la cantidad de hosts (hasta 64). |
| `count` | número |  | Cantidad de subredes iguales, en lugar de `subnets`. |
| `sort` | sí/no |  | Con VLSM, asigna de la más grande a la más chica (por omisión, sí). |
| `summary` | sí/no |  | Escribe cuántas direcciones se usan (por omisión, sí). |
| `map` | sí/no |  | Dibuja el mapa del espacio de direcciones (por omisión, sí). |
| `binary` | sí/no |  | Escribe cada red en binario, con los bits de red y de host. |
| `blank` | sí/no |  | Deja en blanco todo salvo el nombre y los hosts pedidos. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Subnetting VLSM

```yaml
type: subnetting
title: Subnetting VLSM
network: 192.168.10.0/24
subnets:
  - { name: Ventas, hosts: 50 }
  - { name: Desarrollo, hosts: 100 }
  - { name: Admin, hosts: 20 }
  - { name: Enlace WAN, hosts: 2 }
```

Ejemplo: Ejercicio: 8 subredes iguales

```yaml
type: subnetting
title: "Ejercicio: 8 subredes iguales"
network: 10.0.0.0/16
count: 8
blank: true
```

<a id="transaction_schedule"></a>

## `transaction_schedule`: Planificación de transacciones

*Sistemas de computación › Bases de datos.* Conflictos, grafo de precedencia y serializabilidad por conflictos.

Dibuja la planificación con una columna por transacción y una fila por operación, resaltando
las que están en conflicto. Al lado, el grafo de precedencia; debajo, la lista de conflictos y
si la planificación es serializable por conflictos, con un orden serial equivalente o el
ciclo que lo impide.

**Calcula:** Los pares en conflicto (distintas transacciones, el mismo ítem y al menos una escritura). Un orden topológico del grafo de precedencia o un ciclo.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `schedule` | lista |  | Las operaciones en orden: `R1(A)`, `W2(B)`, `C1` (commit), `A3` (abort); también `"T1: R(A)"`. Una lista o un texto separado por comas. |
| `highlight` | sí/no |  | Resalta las operaciones en conflicto (por omisión, sí). |
| `conflicts` | sí/no |  | Lista los conflictos debajo (por omisión, sí). |
| `blank` | sí/no |  | Oculta las aristas del grafo y el veredicto. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Planificación no serializable

```yaml
type: transaction_schedule
title: Planificación no serializable
schedule: [R1(A), R2(A), W1(A), R2(B), W2(A), W1(B), C1, C2]
```

Ejemplo: Planificación serializable por conflictos

```yaml
type: transaction_schedule
title: Planificación serializable por conflictos
schedule: [R1(A), W1(A), R2(A), R1(B), W2(A), W1(B), R3(B), W3(B), C1, C2, C3]
```

<a id="block_diagram"></a>

## `block_diagram`: Diagrama de bloques

*Control de procesos › Modelado.* Lazos de control con realimentación, varias entradas y perturbaciones, y lazos en cascada.

Dibuja un diagrama de bloques: los bloques del camino directo en serie, el sumador con su
signo, la realimentación y las señales con sus nombres. Cada perturbación entra en un sumador
propio, desde arriba o desde abajo, antes del bloque que se indique del camino directo o de la
realimentación (como el ruido del sensor). Las entradas extra se suman a la referencia antes
del comparador. Un bloque puede ser a su vez un lazo interno, con sus propias perturbaciones,
para los esquemas en cascada.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `forward` | lista |  | Los bloques del camino directo: un texto, `{label, out, blank}` (`out` es el nombre de la señal de salida) o `{loop: {forward, feedback}}` para un lazo interno. |
| `feedback` | lista |  | Los bloques de la realimentación; `[]` es realimentación unitaria. Sin la clave, el lazo queda abierto. |
| `sign` | texto |  | El signo de la realimentación en el comparador: `-` (por omisión) o `+`. En una perturbación o una entrada, el signo con el que entra en su sumador: `+` (por omisión) o `-`. |
| `input` | texto | por defecto `R(s)` | El nombre de la entrada, como `R(s)`. |
| `output` | texto | por defecto `Y(s)` | El nombre de la salida, como `Y(s)`. |
| `error` | texto |  | El nombre de la señal de error. |
| `measured` | texto |  | El nombre de la señal medida (la salida de la realimentación). |
| `disturbance` | objeto o lista |  | Una perturbación o una lista (hasta 8): `at` (antes de qué bloque entra, desde 0; el último más uno es a la salida), `label` (por omisión `D(s)`, o `D1(s)`, `D2(s)`… si hay varias), `sign` (`+` o `-`), `block` (un bloque propio por el que pasa), `from` (`top`, por omisión, o `bottom`) y `path` (`forward`, por omisión, o `feedback`: entra en la realimentación, desde abajo, con rótulo `N(s)`; ahí `at` cuenta los bloques de `feedback` desde la toma de la salida y por omisión es 0). Varias en el mismo `at` van en el orden de la lista. |
| `inputs` | lista |  | Entradas que se suman a la referencia antes del comparador (hasta 6): un rótulo o `{label, sign, block, from}`, con rótulos por omisión `R2(s)`, `R3(s)`… |
| `blankSigns` | sí/no |  | Deja en blanco los signos de los sumadores. |

**Modo ejercicio:** Campos: `blankSigns`.

Ejemplo: Lazo con perturbación <D(s) & H(s)>

```yaml
type: block_diagram
title: "Lazo con perturbación <D(s) & H(s)>"
input: "R(s)"
output: "Y(s)"
error: "E(s)"
forward:
  - {label: "Gc(s)", out: "U(s)"}
  - {label: "Gv(s)", out: "M(s)"}
  - "Gp(s)"
disturbance: {at: 2, label: "D(s)", block: "Gd(s)"}
feedback: ["H(s)"]
measured: "B(s)"
inkSaver: true
```

Ejemplo: Control en cascada (evaluación)

```yaml
type: block_diagram
title: Control en cascada (evaluación)
forward:
  - "Gc1(s)"
  - loop:
      forward: ["Gc2(s)", "Gp2(s)"]
      feedback: ["H2(s)"]
  - "Gp1(s)"
feedback: ["H1(s)"]
blankSigns: true
inkSaver: false
```

Ejemplo: Perturbaciones a la entrada de la válvula, a la salida y en el sensor

```yaml
type: block_diagram
title: Perturbaciones a la entrada de la válvula, a la salida y en el sensor
input: "R(s)"
error: "E(s)"
forward:
  - {label: "Gc(s)", out: "U(s)"}
  - {label: "Gv(s)", out: "M(s)"}
  - "Gp(s)"
disturbance:
  - {at: 1, label: "D1(s)"}
  - {at: 3, label: "D2(s)", from: bottom, block: "Gd(s)"}
  - {path: feedback, label: "N(s)"}
feedback: ["H(s)"]
sign: "-"
measured: "B(s)"
```

Ejemplo: Dos referencias y una prealimentación antes del comparador

```yaml
type: block_diagram
title: Dos referencias y una prealimentación antes del comparador
input: "R1(s)"
inputs:
  - {label: "R2(s)", sign: "-"}
  - {label: "V(s)", block: "Gff(s)", from: bottom}
forward: ["Gc(s)", "Gp(s)"]
feedback: []
```

Ejemplo: Cascada con perturbaciones en los dos lazos (signos para completar)

```yaml
type: block_diagram
title: Cascada con perturbaciones en los dos lazos (signos para completar)
forward:
  - "Gc1(s)"
  - loop:
      forward: ["Gc2(s)", "Gp2(s)"]
      feedback: ["H2(s)"]
      disturbance: [{at: 1}, {at: 1, from: bottom, sign: "-"}]
      blankSigns: true
  - "Gp1(s)"
disturbance: [{at: 3, label: "D(s)"}, {path: feedback, sign: "-"}]
feedback: ["H1(s)"]
blankSigns: true
inkSaver: false
```

- Los bloques son rótulos; para calcular la respuesta del lazo se usa `closedLoop` en [`time_response`](#time_response).
- Una entrada extra que no va al comparador sino a otro punto del lazo (una prealimentación, por ejemplo) es una perturbación con su `label` y su `block`.
- Con `blankSigns`, quedan en blanco los signos de todos los sumadores del lazo: el comparador, las perturbaciones y, en el lazo exterior, las entradas. Un lazo interno lleva su propio `blankSigns`.

<a id="time_response"></a>

## `time_response`: Respuesta temporal

*Control de procesos › Respuesta temporal.* La salida de un sistema ante escalón, rampa o impulso, con sobrepico, tiempos y constantes.

Simula la respuesta de uno o varios sistemas (o de un lazo cerrado) a la entrada elegida y la
dibuja con las anotaciones pedidas: valor final, sobrepico, tiempo de pico, de subida y de
establecimiento, la constante de tiempo, el tiempo muerto y la tangente de la curva de
reacción. También dibuja puntos medidos, para comparar.

**Calcula:** La simulación con tiempo muerto; un PID se simula discreto, con el derivativo filtrado. Sobrepico, tiempos de pico, subida y establecimiento (banda del 2 % o del 5 %), τ y θ.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `system` | objeto |  | El sistema (ver la nota sobre sistemas). |
| `systems` | lista |  | Varios sistemas para comparar, cada uno con `label`. |
| `closedLoop` | objeto |  | Un lazo cerrado: `plant`, `controller` (por omisión 1), `feedback` (por omisión 1) y `sign` (por omisión `-`). |
| `input` | texto | por defecto `step` | `step`, `ramp` o `impulse`. |
| `amplitude` | número |  | La amplitud de la entrada (por omisión 1). |
| `tEnd` | número |  | El tiempo final; por omisión, el que hace falta para que se establezca. |
| `disturbance` | objeto |  | Una perturbación en escalón: `at` (el instante), `amplitude` y `where` (`output` o `input`). |
| `annotations` | lista |  | `final`, `overshoot`, `peak`, `rise`, `settling`, `tau`, `delay`, `tangent`, o `all`. |
| `settlingBand` | número |  | La banda del tiempo de establecimiento, `0.02` o `0.05`. |
| `showInput` | sí/no |  | Dibuja también la entrada. |
| `data` | lista |  | Puntos medidos `[t, y]`, que se dibujan como marcas. |
| `dataLabel` | texto | por defecto `medición` | El rótulo de los puntos medidos. |
| `yMin` | número |  | Mínimo del eje vertical. |
| `yMax` | número |  | Máximo del eje vertical. |
| `xLabel` | texto | por defecto `t (s)` | Rótulo del eje horizontal. |
| `yLabel` | texto | por defecto `y(t)` | Rótulo del eje vertical. |
| `blankAnnotations` | sí/no |  | Deja en blanco los valores de las anotaciones. |

**Modo ejercicio:** Campos: `blankAnnotations`.

Ejemplo: Segundo orden subamortiguado (ζ = 0,3)

```yaml
type: time_response
title: Segundo orden subamortiguado (ζ = 0,3)
system: {gain: 1, zeta: 0.3, wn: 2}
annotations: [final, overshoot, peak, rise, settling]
```

Ejemplo: Curva FOPDT con retardo (para completar)

```yaml
type: time_response
title: Curva FOPDT con retardo (para completar)
system: {gain: 2, num: [2], den: [15, 8, 1], delay: 1}
annotations: [final, tangent]
blankAnnotations: true
inkSaver: false
```

Ejemplo: Lazo cerrado con PI y perturbación

```yaml
type: time_response
title: Lazo cerrado con PI y perturbación
closedLoop:
  plant: {gain: 2, tau: 5, delay: 1}
  controller: {kp: 1.2, ki: 0.25}
disturbance: {at: 30, amplitude: -0.5}
tEnd: 60
annotations: [overshoot, settling]
```

- Un sistema se escribe como `num` y `den` (coeficientes en s, de la mayor potencia a la menor), `gain` y `tau` (primer orden K/(τs + 1)), `gain`, `zeta` y `wn` (segundo orden), o `k`, `poles` y `zeros` (`[re, im]` es un par complejo); todos con `delay` (tiempo muerto) opcional. Un controlador PID, como `kp`, `ki` y `kd`.

<a id="bode"></a>

## `bode`: Diagrama de Bode

*Control de procesos › Respuesta en frecuencia.* Magnitud y fase en frecuencia, con asíntotas y márgenes de estabilidad.

Evalúa la respuesta en frecuencia y dibuja la magnitud en dB y la fase en grados, en escala
logarítmica. Opcionalmente, las asíntotas y los márgenes de ganancia y de fase con sus
frecuencias de cruce. Con `closedLoop` dibuja el lazo abierto L(s) = C·G·H.

**Calcula:** El margen de ganancia (en ω180) y el de fase (en ωc). Las asíntotas a partir de los polos y ceros.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `system` | objeto |  | El sistema (ver la nota de [`time_response`](#time_response)). |
| `systems` | lista |  | Varios sistemas para comparar, cada uno con `label`. |
| `closedLoop` | objeto |  | Un lazo; se dibuja su lazo abierto. |
| `wMin` | número |  | La frecuencia mínima, en rad/s. |
| `wMax` | número |  | La frecuencia máxima, en rad/s. |
| `show` | texto | `both`, `magnitude`, `phase` · por defecto `both` | `both`, `magnitude` o `phase`. |
| `asymptotes` | sí/no |  | Dibuja las asíntotas de la magnitud. |
| `margins` | sí/no |  | Marca los márgenes de ganancia y de fase. |
| `blankMargins` | sí/no |  | Deja los márgenes en blanco. |

**Modo ejercicio:** Campos: `blankMargins`.

Ejemplo: Bode de L(s) = 10 / (s(s+1)(s+10))

```yaml
type: bode
title: Bode de L(s) = 10 / (s(s+1)(s+10))
system: {k: 10, poles: [0, -1, -10]}
asymptotes: true
margins: true
```

<a id="nyquist"></a>

## `nyquist`: Diagrama de Nyquist

*Control de procesos › Respuesta en frecuencia.* La curva de Nyquist del lazo abierto, con el círculo unitario y las ω negativas.

Dibuja la curva de Nyquist del lazo abierto en el plano complejo, con el punto −1 marcado.
Opcionalmente, el círculo unitario y la rama de las frecuencias negativas, punteada.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `system` | objeto |  | El sistema (ver la nota de [`time_response`](#time_response)). |
| `systems` | lista |  | Varios sistemas para comparar. |
| `closedLoop` | objeto |  | Un lazo; se dibuja su lazo abierto. |
| `wMin` | número |  | La frecuencia mínima. |
| `wMax` | número |  | La frecuencia máxima. |
| `limit` | número |  | El radio máximo que se dibuja (recorta las ramas que se van al infinito). |
| `unitCircle` | sí/no |  | Dibuja el círculo unitario. |
| `showNegative` | sí/no |  | Dibuja la rama de ω negativas, punteada. |

Ejemplo: Nyquist con círculo unitario

```yaml
type: nyquist
title: Nyquist con círculo unitario
system: {k: 5, poles: [-1, -2, -3]}
unitCircle: true
inkSaver: false
```

<a id="pole_zero"></a>

## `pole_zero`: Polos y ceros

*Control de procesos › Plano s.* Los polos y ceros de un sistema en el plano s.

Ubica los polos (×) y los ceros (○) en el plano s, a partir de las listas o de un sistema (o
los del lazo cerrado). Opcionalmente, las rectas de amortiguamiento constante y los círculos
de frecuencia natural constante.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `poles` | lista |  | Los polos; `[re, im]` es un par complejo. |
| `zeros` | lista |  | Los ceros. |
| `system` | objeto |  | Un sistema, del que salen polos y ceros. |
| `closedLoop` | objeto |  | Un lazo; se dibujan los polos y ceros del lazo cerrado. |
| `showValues` | sí/no |  | Escribe el valor de cada polo y cero. |
| `dampingLines` | lista |  | Rectas de amortiguamiento constante: una lista de valores de ζ (de 0 a 1). |
| `wnCircles` | lista |  | Círculos de frecuencia natural constante: una lista de valores de ωn. |
| `xRange` | lista |  | El rango del eje real. |
| `yRange` | lista |  | El rango del eje imaginario. |
| `blank` | sí/no |  | Dibuja sólo los ejes, para ubicarlos. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Polos y ceros con ζ y ωn

```yaml
type: pole_zero
title: Polos y ceros con ζ y ωn
poles: [-1, [-2, 3]]
zeros: [-4]
dampingLines: [0.5]
wnCircles: [3]
showValues: true
inkSaver: false
```

<a id="root_locus"></a>

## `root_locus`: Lugar de las raíces

*Control de procesos › Plano s.* El lugar de las raíces con asíntotas, cruce con el eje imaginario y ganancias marcadas.

Dibuja cómo se mueven los polos del lazo cerrado al variar la ganancia desde 0 hasta `kMax`,
a partir del lazo abierto. Opcionalmente, las asíntotas, el cruce con el eje imaginario
(ganancia y frecuencia críticas) y la posición de los polos para ganancias elegidas.

**Calcula:** Las raíces para cada ganancia, las asíntotas y su centroide. La ganancia crítica y la frecuencia del cruce.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `system` | objeto |  | El lazo abierto (ver la nota de [`time_response`](#time_response)). |
| `closedLoop` | objeto |  | Un lazo; se usa su lazo abierto. |
| `kMax` | número |  | La ganancia máxima. |
| `asymptotes` | sí/no |  | Dibuja las asíntotas. |
| `showCrossing` | sí/no |  | Marca el cruce con el eje imaginario, con Kcrít y ωcrít. |
| `marks` | lista |  | Ganancias cuyos polos se marcan con ■. |
| `dampingLines` | lista |  | Rectas de amortiguamiento constante: una lista de valores de ζ (de 0 a 1). |
| `xRange` | lista |  | El rango del eje real. |
| `yRange` | lista |  | El rango del eje imaginario. |
| `blankMarks` | sí/no |  | Deja en blanco los valores de las marcas. |

**Modo ejercicio:** Campos: `blankMarks`.

Ejemplo: Lugar de las raíces K / (s(s+1)(s+2))

```yaml
type: root_locus
title: Lugar de las raíces K / (s(s+1)(s+2))
system: {k: 1, poles: [0, -1, -2]}
marks: [1]
```

<a id="instrumentation"></a>

## `instrumentation`: P&ID

*Control de procesos › Instrumentación, automatización y seguridad.* Diagramas de instrumentación con símbolos ISA-5.1.

Dibuja un diagrama de cañerías e instrumentos: equipos (tanques, bombas, válvulas,
intercambiadores), instrumentos con su tag y su ubicación (campo, panel, DCS, PLC) y las
líneas de proceso, eléctricas, neumáticas o de datos que los unen, sobre una grilla.

El `at` es opcional: lo que no lo tiene se ubica solo (por capas en la dirección de las
líneas de proceso, con los instrumentos al lado de lo que miden y los controladores
encima), como en el diagrama de proceso (`process`). `dibu layout --write` escribe esas
posiciones en el archivo para retocarlas.

**Calcula:** La posición de los equipos e instrumentos sin `at` (disposición automática).

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `equipment` | lista |  | Los equipos: `id`, `kind` (`tank`, `vessel`, `reactor`, `column`, `pump`, `control_valve`, `valve`, `heat_exchanger`), `at: [x, y]` en la grilla (sin `at`, se ubica solo), `label`, `size`, `level`, `orientation: v`. |
| `instruments` | lista |  | Los instrumentos: `id`, `tag` (`"LIC 101"`), `at` (opcional, como en los equipos), `location` (`field`, `panel`, `panel_back`, `dcs`, `plc`) y `blank`. |
| `lines` | lista |  | Las líneas: `from` y `to` (un id o `[x, y]`), `kind` (`process`, `electric`, `pneumatic`, `data`, `capillary`), `via`, `route` (`hv` o `vh`), `label`, `arrow`. |
| `grid` | número |  | Píxeles por unidad de la grilla. |
| `legend` | sí/no |  | Agrega la leyenda de los tipos de línea. |

Ejemplo: Control de nivel TK-101 (ISA-5.1)

```yaml
type: instrumentation
title: Control de nivel TK-101 (ISA-5.1)
equipment:
  - {id: TK, kind: tank, at: [3, 3], label: "TK-101", level: 0.6}
  - {id: P1, kind: pump, at: [6, 5.2], label: "P-101"}
  - {id: LV, kind: control_valve, at: [8.5, 4.8], label: "LV-101"}
instruments:
  - {id: LT, tag: "LT 101", at: [5, 2]}
  - {id: LIC, tag: "LIC 101", at: [7, 1], location: dcs}
lines:
  - {from: [0.5, 1.4], to: TK, label: "entrada", via: [[3, 1.4]]}
  - {from: TK, to: P1, via: [[3, 5.2]]}
  - {from: P1, to: LV, via: [[7, 4.8]]}
  - {from: LV, to: [11, 4.8], label: "salida"}
  - {from: TK, to: LT, kind: capillary, via: [[4, 2]]}
  - {from: LT, to: LIC, kind: electric, via: [[5, 1]]}
  - {from: LIC, to: LV, kind: electric, via: [[8.5, 1]]}
inkSaver: false
```

Ejemplo: Instrumento en blanco

```yaml
type: instrumentation
title: Instrumento en blanco
equipment:
  - {id: TK, kind: tank, at: [2, 2], label: "TK-1"}
instruments:
  - {id: LT, tag: "LT 1", at: [5, 1], blank: true}
lines:
  - {from: TK, to: LT, kind: capillary}
```

Ejemplo: Sin posiciones (disposición automática)

```yaml
type: instrumentation
title: Sin posiciones (disposición automática)
equipment:
  - {id: TK, kind: tank, label: "TK-101", level: 0.6}
  - {id: P1, kind: pump, label: "P-101"}
  - {id: LV, kind: control_valve, label: "LV-101"}
  - {id: HX, kind: heat_exchanger, label: "E-101"}
instruments:
  - {id: LT, tag: "LT 101"}
  - {id: LIC, tag: "LIC 101", location: dcs}
  - {id: TT, tag: "TT 101"}
lines:
  - {from: TK, to: P1}
  - {from: P1, to: LV}
  - {from: LV, to: HX}
  - {from: TK, to: LT, kind: capillary}
  - {from: LT, to: LIC, kind: electric}
  - {from: LIC, to: LV, kind: electric}
  - {from: HX, to: TT, kind: capillary}
```

- Con la disposición automática conviene no usar `via`: son coordenadas fijas y no siguen a las piezas. Los extremos `[x, y]` de las líneas sí sirven: lo que sólo se conecta con uno se ubica a su lado.

<a id="ladder"></a>

## `ladder`: Diagrama escalera

*Control de procesos › Instrumentación, automatización y seguridad.* Programas de PLC en lenguaje escalera, con contactos, bobinas, temporizadores y contadores.

Dibuja los escalones de un programa en lenguaje escalera entre los dos rieles de
alimentación. Cada escalón es una secuencia de contactos (en serie, o en paralelo con `or`)
que termina en sus salidas.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `rungs` | lista |  | Los escalones, cada uno con `logic` y `comment`. En `logic`: contactos `no` (o `na`), `nc`, `p`, `n`; salidas `coil`, `ncoil`, `set`, `reset`; temporizadores `ton`, `tof`, `tp` y contadores `ctu`, `ctd` con `preset`; `or` (ramas en paralelo, cada una una lista). Cada elemento con `label` y `blank`. |

Ejemplo: Arranque y parada con enclavamiento

```yaml
type: ladder
title: Arranque y parada con enclavamiento
rungs:
  - comment: "Motor con enclavamiento"
    logic:
      - or:
          - [{"no": "I0.0", label: "Marcha"}]
          - [{"no": "Q0.0"}]
      - {nc: "I0.1", label: "Parada"}
      - {nc: "I0.2", label: "Térmico"}
      - {coil: "Q0.0", label: "Motor"}
  - comment: "Temporizador de llenado"
    logic:
      - {"no": "Q0.0"}
      - {ton: "T1", preset: "10 s"}
  - logic:
      - {"no": "T1"}
      - {set: "Q0.1", label: "Alarma"}
inkSaver: true
```

- YAML lee `no:` como `false`; dibu lo entiende igual, y `na:` también vale.

<a id="grafcet"></a>

## `grafcet`: GRAFCET

*Control de procesos › Instrumentación, automatización y seguridad.* Etapas, transiciones y divergencias en O y en Y.

Dibuja un GRAFCET: etapas con sus acciones, transiciones con su receptividad y divergencias
y convergencias en O y en Y. Por omisión, la última transición vuelve a la etapa inicial.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `steps` | lista |  | En orden: `step` (número, `initial`, `actions`, `blank`), `transition` (la receptividad, `blank`), `or` y `and` (divergencias: listas de secuencias). |
| `loop` | sí/no |  | Vuelve a la etapa inicial al final (por omisión, sí). |

Ejemplo: Llenado y mezcla en paralelo

```yaml
type: grafcet
title: Llenado y mezcla en paralelo
steps:
  - {step: 0, initial: true}
  - {transition: "Marcha · nivel bajo"}
  - {step: 1, actions: ["Abrir V1"]}
  - {transition: "nivel alto"}
  - and:
      - [{step: 2, actions: ["Agitador"]}, {transition: "t/X2/30 s"}, {step: 4}]
      - [{step: 3, actions: ["Calentar"]}, {transition: "T > 60 °C"}, {step: 5}]
  - {transition: "1"}
  - {step: 6, actions: ["Abrir V2"]}
  - {transition: "nivel bajo"}
```

Ejemplo: Divergencia OR con campos en blanco

```yaml
type: grafcet
title: Divergencia OR con campos en blanco
steps:
  - {step: 0, initial: true}
  - {transition: "Auto & <Listo>", blank: true}
  - or:
      - [{step: 1, actions: ["Ciclo A"], blank: true}]
      - [{step: 2, actions: ["Ciclo B"]}]
  - {transition: "Fin"}
inkSaver: false
```

<a id="cause_effect"></a>

## `cause_effect`: Matriz Causa-Efecto

*Control de procesos › Instrumentación, automatización y seguridad.* Enclavamientos de seguridad ESD / F&G (IEC 61511) con encabezados rotados y modo ejercicio.

Dibuja una matriz Causa-Efecto (ESD / F&G) con columnas dinámicas de causas (`tag`,
`description`, `voting`, `sil`), encabezados de efectos rotados a 45° y marcas normalizadas
(`X`, `T`, `A`) en cada intersección.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `causes` | lista |  | Lista de causas `{id, tag, description, voting, sil}`. |
| `effects` | lista |  | Lista de efectos `{id, tag, action, time}`. |
| `matrix` | lista |  | Lista de intersecciones `[cause, effect]` o `{cause, effect, mark, blank}`. |
| `blank` | sí/no |  | Modo ejercicio: reemplaza las marcas activas por casillas punteadas. |
| `legend` | sí/no |  | Muestra la leyenda de marcas al pie. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Matriz Causa-Efecto ESD Nivel 1

```yaml
type: cause_effect
title: Matriz Causa-Efecto ESD Nivel 1
causes:
  - { id: C1, tag: PSHH-051, description: Alta presión descarga, voting: 2oo3, sil: SIL 2 }
  - { id: C2, tag: LSHH-201, description: Alto nivel separador, voting: 1oo2, sil: SIL 1 }
effects:
  - { id: E1, tag: SDV-050, action: Cierre entrada, time: 2s }
  - { id: E2, tag: BDV-050, action: Despresurización, time: 5s }
  - { id: E3, tag: UA-050, action: Alarma sala }
matrix:
  - { cause: C1, effect: E1, mark: X }
  - { cause: C1, effect: E2, mark: T }
  - { cause: C2, effect: E1, mark: X }
  - { cause: C2, effect: E3, mark: A }
```

<a id="loop_diagram"></a>

## `loop_diagram`: Diagrama de Lazo

*Control de procesos › Instrumentación, automatización y seguridad.* Diagramas de lazo ISA-5.4 con columnas por zona física, borneras y cableado.

Dibuja la conexión física de un lazo de instrumentación por zonas (campo, caja de empalme,
gabinete marshalling, DCS), con dispositivos, regletas de borneras y cables apantallados,
pares trenzados, alimentación o neumáticos.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `loop` | texto | por defecto `` | Identificador del lazo (por ejemplo `"LIC-101"`). |
| `zones` |  |  | Columnas de ubicación física (nombres o `{id, label}`). |
| `devices` | lista |  | Dispositivos `{id, tag, label, zone, terminals}`. |
| `terminals` | lista |  | Borneras `{id, label, zone, pins}`. |
| `wires` | lista |  | Cables `{from, to, label, kind}` (`signal`, `pair`, `shielded`, `power`, `pneumatic`). |

Ejemplo: loop_diagram

```yaml
type: loop_diagram
loop: LIC-101
devices:
  - { id: LT101, tag: LT-101, label: Transmisor Nivel, zone: field, terminals: ["+", "-"] }
  - { id: AI01, tag: AI-01, label: Tarjeta DCS, zone: dcs, terminals: ["+", "-"] }
terminals:
  - { id: JB1, label: JB-101, zone: junction_box, pins: ["1", "2"] }
  - { id: TB1, label: TB-M01, zone: marshalling, pins: ["1", "2"] }
wires:
  - { from: LT101.+, to: JB1.1, label: "4-20 mA", kind: shielded }
  - { from: LT101.-, to: JB1.2, kind: shielded }
  - { from: JB1.1, to: TB1.1, kind: pair }
  - { from: JB1.2, to: TB1.2, kind: pair }
  - { from: TB1.1, to: AI01.+, label: "24 VDC", kind: power }
  - { from: TB1.2, to: AI01.-, kind: power }
```

<a id="single_line"></a>

## `single_line`: Diagrama Unifilar Eléctrico

*Control de procesos › Instrumentación, automatización y seguridad.* Esquema unifilar IEC 60617 con barras, transformadores, interruptores, motores y UPS.

Dibuja un diagrama unifilar eléctrico simplificado con barras de media/baja tensión,
transformadores, interruptores (abiertos o cerrados), motores, generadores, relés y UPS.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `elements` | lista |  | Elementos `{id, kind, label, specs, voltage, state, length, at}` (`bus`, `transformer`, `breaker`, `motor`, `ups`, `generator`, `relay`, `load`, `feeder`). |
| `connections` | lista |  | Conexiones `{from, to, label}`. |
| `grid` | número |  | Paso de grilla en píxeles (30 a 200). |

Ejemplo: Unifilar Eléctrico 13.2 kV / 400 V

```yaml
type: single_line
title: Unifilar Eléctrico 13.2 kV / 400 V
elements:
  - { id: G1, kind: generator, label: RED 13.2 kV, at: [3, 0] }
  - { id: T1, kind: transformer, label: TR-01, specs: "1000 kVA", at: [3, 1.4] }
  - { id: B1, kind: bus, label: CCM-01, voltage: "400 V", length: 6, at: [3, 2.8] }
  - { id: CB1, kind: breaker, label: QF-01, at: [1, 4.0] }
  - { id: CB2, kind: breaker, label: QF-02, at: [3, 4.0] }
  - { id: CB3, kind: breaker, label: QF-03, state: open, at: [5, 4.0] }
  - { id: M1, kind: motor, label: C-051A, specs: "250 kW", at: [1, 5.2] }
  - { id: M2, kind: motor, label: P-101A, specs: "45 kW", at: [3, 5.2] }
  - { id: U1, kind: ups, label: UPS-ESD, specs: "20 kVA", at: [5, 5.2] }
connections:
  - { from: G1, to: T1 }
  - { from: T1, to: B1 }
  - { from: B1, to: CB1 }
  - { from: B1, to: CB2 }
  - { from: B1, to: CB3 }
  - { from: CB1, to: M1 }
  - { from: CB2, to: M2 }
  - { from: CB3, to: U1 }
```

<a id="fault_tree"></a>

## `fault_tree`: Árbol de Fallas (FTA) y de Eventos (ETA)

*Control de procesos › Instrumentación, automatización y seguridad.* Análisis probabilístico de confiabilidad y seguridad (FTA con MCS y probabilidad tope; ETA con barreras).

En modo FTA recibe un evento tope (`top`) con compuertas `AND`, `OR` y `k_of_n` / `2oo3` y
eventos básicos con tasa de falla `lambda` o probabilidad `p`; calcula los conjuntos mínimos
de corte (MCS) y la probabilidad del evento tope. En modo ETA (`initiating` + `barriers`)
despliega el árbol de barreras y calcula la frecuencia de cada consecuencia.

**Calcula:** Los conjuntos mínimos de corte (Minimal Cut Sets) por expansión booleana y absorción. La probabilidad del evento tope por inclusión-exclusión (y conversión `1 - exp(-lambda * t)`). Las frecuencias terminales de cada secuencia en modo ETA.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `top` | objeto |  | Nodo raíz FTA `{id, label, gate, k, children}` o evento básico `{id, label, lambda, p}`. |
| `root` | objeto |  | Alias de `top`. |
| `missionTime` | número |  | Tiempo de misión `t` para convertir tasas `lambda`. |
| `t` |  |  | Alias de `missionTime`. |
| `mode` |  |  | Fuerza modo `fta` o `eta`. |
| `initiating` | objeto |  | Evento iniciador ETA `{label, freq}`. |
| `barriers` | lista |  | Barreras secuenciales ETA `{label, pFail}` (o `pSuccess`). |
| `consequences` | lista |  | Rótulos de consecuencia para cada rama terminal en modo ETA. |
| `blank` | sí/no |  | Modo ejercicio: oculta la probabilidad tope o las frecuencias finales. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Árbol de Fallas — Pérdida de Enfriamiento (FTA)

```yaml
type: fault_tree
title: Árbol de Fallas — Pérdida de Enfriamiento (FTA)
missionTime: 1000
top:
  id: TOP
  label: Pérdida de enfriamiento
  gate: OR
  children:
    - id: G1
      label: Falla ambas bombas
      gate: AND
      children:
        - { id: P1, label: Bomba CW-A, lambda: 1.0e-4 }
        - { id: P2, label: Bomba CW-B, lambda: 1.0e-4 }
    - id: G2
      label: Sensores 2oo3
      gate: 2oo3
      children:
        - { id: S1, label: Sensor T1, p: 0.02 }
        - { id: S2, label: Sensor T2, p: 0.02 }
        - { id: S3, label: Sensor T3, p: 0.02 }
    - { id: V1, label: Válvula bloqueo, p: 0.005 }
```

Ejemplo: Árbol de Eventos — Fuga de Gas (ETA)

```yaml
type: fault_tree
title: Árbol de Eventos — Fuga de Gas (ETA)
initiating: { label: Fuga brida, freq: 0.01 }
barriers:
  - { label: Detección F&G, pFail: 0.05 }
  - { label: Cierre ESD, pFail: 0.02 }
consequences: [Fuga controlada, Fuga menor, Fuga mayor, Incendio]
```

<a id="attack_tree"></a>

## `attack_tree`: Árbol de Ataque

*Control de procesos › Instrumentación, automatización y seguridad.* Modelado de amenazas OT/IT con compuertas AND/OR, costo/probabilidad y ruta crítica.

Dibuja un árbol de ataque con compuertas `AND`/`OR`, vectores hoja con costo (`cost`),
probabilidad (`prob`) y mitigación (`mitigated`), y calcula automáticamente la ruta crítica
de ataque (mínimo costo o máxima probabilidad).

**Calcula:** El costo mínimo y la probabilidad agregada en cada nodo del árbol. La ruta crítica de ataque hacia la raíz, resaltada en el diagrama.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `root` | objeto |  | Objetivo raíz `{id, label, gate, children}` con hojas `{id, label, cost, prob, mitigated}`. |
| `goal` |  |  | Alias de `root`. |
| `optimize` | texto |  | Criterio de ruta crítica: `cost` o `prob`. |
| `blank` | sí/no |  | Modo ejercicio: oculta la ruta crítica y el valor en la raíz. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Árbol de Ataque — Alterar Lógica PLC

```yaml
type: attack_tree
title: Árbol de Ataque — Alterar Lógica PLC
optimize: cost
root:
  id: G0
  label: Modificar PLC
  gate: OR
  children:
    - id: G1
      label: Pivote IT a OT
      gate: AND
      children:
        - { id: A1, label: Phishing IT, cost: 500, prob: 0.4 }
        - { id: A2, label: Saltar DMZ, cost: 3500, prob: 0.15 }
    - { id: A3, label: USB ingeniería, cost: 1200, prob: 0.3 }
```

<a id="ics_zone"></a>

## `ics_zone`: Segmentación Purdue / IEC 62443

*Control de procesos › Instrumentación, automatización y seguridad.* Zonas OT/IT por niveles Purdue (0–5 y DMZ), conductos con firewall y auditoría de aislamiento.

Representa zonas de red industrial según el modelo Purdue / IEC 62443 (desde Nivel 5
Enterprise hasta Nivel 0 Proceso, incluyendo Nivel 3.5 DMZ), sus activos y nivel objetivo
`sl_t`, y audita automáticamente el aislamiento de los conductos.

**Calcula:** La auditoría de cumplimiento Purdue / IEC 62443 (cruces directos IT→OT sin DMZ, conductos sin firewall y saltos de nivel).

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `zones` | lista |  | Lista de zonas `{id, level, label, sl_t, assets}` (`level`: `0` a `5` o `DMZ`). |
| `conduits` | lista |  | Lista de conductos `{from, to, label, protocol, firewall}`. |

Ejemplo: Segmentación Purdue / IEC 62443

```yaml
type: ics_zone
title: Segmentación Purdue / IEC 62443
zones:
  - { id: ERP, level: 4, label: Red Planta IT, sl_t: SL-1, assets: [ERP] }
  - { id: DMZ, level: DMZ, label: IDMZ Industrial, sl_t: SL-2, assets: [Jump Host] }
  - { id: OPS, level: 3, label: Operaciones OT, sl_t: SL-2, assets: [Historiador] }
  - { id: SCADA, level: 2, label: SCADA / HMI, sl_t: SL-3, assets: [HMI-01] }
  - { id: PLC, level: 1, label: Control PLC/SIS, sl_t: SL-3, assets: [PLC-01, SIS-01] }
conduits:
  - { from: ERP, to: DMZ, protocol: HTTPS, firewall: true }
  - { from: DMZ, to: OPS, protocol: OPC-UA, firewall: true }
  - { from: OPS, to: SCADA, protocol: OPC-UA, firewall: true }
  - { from: SCADA, to: PLC, protocol: PROFINET, firewall: true }
```

<a id="molecule"></a>

## `molecule`: Molécula

*Química › Estructura y enlace.* Fórmulas de Lewis y esqueletales, con cargas, pares libres, estereoquímica y flechas de mecanismo.

Dibuja una molécula a partir de sus átomos y enlaces: en fórmula de Lewis (con pares libres,
cargas y radicales) o esqueletal (sin carbonos ni hidrógenos explícitos). Los átomos se ubican
por coordenadas o encadenados por ángulo desde otro; los anillos se arman solos y dos que
comparten vértices se fusionan. Las posiciones son opcionales: un átomo sin `at` ni `from`
se ubica según sus enlaces (cadenas en zigzag, sustituyentes en el hueco más libre), un
`from` sin `angle` elige el ángulo y un anillo sin `center` (salvo el primero) se arma al
lado de lo que lo toca, o del otro lado del enlace que comparte con otro anillo.
`dibu layout --write` escribe esas posiciones en el archivo, para retocarlas. Las flechas
curvas muestran un mecanismo.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `atoms` | lista |  | Los átomos: `id`, `el` (el símbolo, también grupos como `OH`), `at: [x, y]` en largos de enlace, o `from` y `angle` (con `length` y `bond`, el orden del enlace con ese átomo); `charge`, `lonePairs`, `radical`, `note` (como δ+), `show`, `blank`. Sin `at` ni `from` (o sin `angle`), la posición la elige la disposición automática. |
| `rings` | lista |  | Anillos: `size`, `center` (sin él, el primero va en el origen y los demás se ubican solos), `start` (el ángulo del primer vértice), `clockwise` (los vértices en sentido horario), `ids` (los ids de sus vértices; dos anillos que comparten dos ids quedan fusionados), `aromatic` (con círculo) o `kekule` (dobles alternados). |
| `bonds` | lista |  | Enlaces extra: `[a, b, orden]` o `{from, to, order, stereo, dashed, blank}`. El orden es 1, 2, 3, 1.5 o 0.5; `stereo` es `wedge` (cuña) o `hash` (rayas). |
| `arrows` | lista |  | Flechas curvas de mecanismo: `from` y `to` (un átomo o un enlace `[a, b]`), `bend` (la curvatura) y `half` (un solo electrón). |
| `skeletal` | sí/no |  | Fórmula esqueletal. |
| `bondLength` | número |  | El largo de un enlace, en píxeles. |
| `caption` | texto |  | Un rótulo debajo de la molécula. |

Ejemplo: Ion nitrato (Lewis resonante)

```yaml
type: molecule
title: Ion nitrato (Lewis resonante)
atoms:
  - {id: n, el: N, at: [0, 0], charge: 1}
  - {id: o1, el: O, from: n, angle: 90, bond: 2, lonePairs: 2}
  - {id: o2, el: O, from: n, angle: 210, lonePairs: 3, charge: -1}
  - {id: o3, el: O, from: n, angle: 330, lonePairs: 3, charge: -1}
```

Ejemplo: Naftaleno (anillos fusionados)

```yaml
type: molecule
title: Naftaleno (anillos fusionados)
skeletal: true
rings:
  - {size: 6, center: [0, 0], start: 30, kekule: true}
  - {size: 6, center: [1.732, 0], start: 30}
bonds:
  - [r1_1, r1_2, 2]
  - [r1_5, r1_0, 2]
inkSaver: false
```

Ejemplo: Mecanismo S_N\2 y carbono quiral

```yaml
type: molecule
title: "Mecanismo S_N\\2 y carbono quiral"
atoms:
  - {id: oh, el: HO, at: [-2.2, 0], charge: -1, lonePairs: 2}
  - {id: c, el: C, at: [0, 0]}
  - {id: br, el: Br, from: c, angle: 0, lonePairs: 3}
  - {id: h1, el: H, from: c, angle: 90, bond: {stereo: hash}}
  - {id: cl, el: Cl, from: c, angle: 225, bond: {stereo: wedge}}
  - {id: h3, el: H, from: c, angle: 135, length: 0.8}
arrows:
  - {from: oh, to: c, bend: 1}
  - {from: [c, br], to: br, bend: -1}
```

Ejemplo: Ibuprofeno sin posiciones (disposición automática)

```yaml
type: molecule
title: Ibuprofeno sin posiciones (disposición automática)
skeletal: true
rings:
  - {size: 6, ids: [r1, r2, r3, r4, r5, r6], aromatic: true}
atoms:
  - {id: c1}
  - {id: c2}
  - {id: c3}
  - {id: c4}
  - {id: c5}
  - {id: c6}
  - {id: c7}
  - {id: o1, el: O}
  - {id: o2, el: OH}
bonds:
  - [r1, c1]
  - [c1, c2]
  - [c2, c3]
  - [c2, c4]
  - [r4, c5]
  - [c5, c6]
  - [c5, c7]
  - [c7, o1, 2]
  - [c7, o2]
```

<a id="vsepr"></a>

## `vsepr`: Geometría molecular (TRePEV)

*Química › Estructura y enlace.* La geometría de una molécula por TRePEV, con ángulo e hibridación.

Dibuja la geometría molecular según la teoría de repulsión de pares electrónicos de valencia,
con el átomo central, los ligandos y los pares libres. La geometría sale de la cantidad de
pares, o se fija con `geometry`. Debajo, la notación AXE, el nombre de la geometría, el ángulo
y la hibridación.

**Calcula:** La geometría, la notación AXE, el ángulo de enlace y la hibridación a partir de los pares.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `central` | texto |  | El átomo central. |
| `ligands` | lista |  | Los ligandos. |
| `lonePairs` | número |  | Los pares libres sobre el átomo central. |
| `geometry` | texto |  | La geometría, si no sale de los pares: `linear`, `trigonal_planar`, `bent_trigonal`, `tetrahedral`, `trigonal_pyramidal`, `bent`, `trigonal_bipyramidal`, `seesaw`, `t_shaped`, `linear_tbp`, `octahedral`, `square_pyramidal`, `square_planar`. |
| `showAngle` | sí/no |  | Escribe el ángulo. |
| `showHybridization` | sí/no |  | Escribe la hibridación. |
| `blank` | lista |  | `true` o una lista de `axe`, `name`, `angle` y `hybridization` para dejar en blanco. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Geometría de SF4 (balancín)

```yaml
type: vsepr
title: Geometría de SF4 (balancín)
central: S
ligands: [F, F, F, F]
lonePairs: 1
```

Ejemplo: XeF4 (para completar)

```yaml
type: vsepr
title: XeF4 (para completar)
central: Xe
ligands: [F, F, F, F]
lonePairs: 2
blank: [name, angle, hybridization]
inkSaver: false
```

<a id="orbitals"></a>

## `orbitals`: Orbitales

*Química › Estructura y enlace.* Diagramas de casilleros atómicos y de orbitales moleculares.

En la variante atómica dibuja los casilleros de la configuración electrónica de un elemento o
ion, con la configuración abreviada y los electrones desapareados. En la molecular, el diagrama
de orbitales moleculares de una molécula diatómica del segundo período, con el orden de enlace
y el magnetismo.

**Calcula:** La configuración electrónica, con las excepciones del Cr y el Cu y los cationes de transición. El llenado de los orbitales moleculares, con o sin mezcla s-p, el orden de enlace y el magnetismo.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `kind` | texto |  | `atomic` (por omisión) o `molecular`. |
| `element` | texto |  | En `atomic`, el elemento. |
| `charge` | número |  | La carga del ion. |
| `core` | sí/no |  | En `atomic`, abrevia con el gas noble (`[Ar]`) y dibuja sólo la capa de valencia. |
| `showConfig` | sí/no |  | Escribe la configuración. |
| `showUnpaired` | sí/no |  | Escribe los electrones desapareados. |
| `atoms` | lista |  | En `molecular`, los dos átomos (`[O, O]`, `[C, O]`; de H a Ne). |
| `maxWidth` | número |  | El ancho máximo, en píxeles. |
| `blank` | sí/no |  | Deja los casilleros vacíos. |
| `blankConfig` | sí/no |  | Deja la configuración en blanco. |
| `blankUnpaired` | sí/no |  | Deja en blanco los desapareados. |
| `blankElectrons` | sí/no |  | En `molecular`, deja los orbitales vacíos. |
| `blankBondOrder` | sí/no |  | En `molecular`, deja el orden de enlace en blanco. |
| `blankMagnetism` | sí/no |  | En `molecular`, deja el magnetismo en blanco. |

**Modo ejercicio:** Campos: `blank`, `blankConfig`, `blankUnpaired`, `blankElectrons`, `blankBondOrder`, `blankMagnetism`.

Ejemplo: Configuración electrónica de Fe

```yaml
type: orbitals
title: Configuración electrónica de Fe
element: Fe
core: true
showUnpaired: true
```

Ejemplo: Ion Cu²⁺ (para completar)

```yaml
type: orbitals
title: Ion Cu²⁺ (para completar)
element: Cu
charge: 2
core: true
blank: true
```

Ejemplo: Diagrama OM de O2

```yaml
type: orbitals
kind: molecular
title: Diagrama OM de O2
atoms: [O, O]
inkSaver: false
```

Ejemplo: Diagrama OM de N2

```yaml
type: orbitals
kind: molecular
title: Diagrama OM de N2
atoms: [N, N]
blankBondOrder: true
```

<a id="unit_cell"></a>

## `unit_cell`: Celda unidad

*Química › Estructura y enlace.* Celdas cúbicas y redes iónicas, con átomos por celda, coordinación, empaquetamiento y densidad.

Dibuja una celda unidad cúbica en perspectiva y calcula sus propiedades: la cantidad de
átomos por celda, el número de coordinación, la fracción de empaquetamiento y, con el lado y
la masa molar, la densidad.

**Calcula:** Z, la coordinación y la fracción de empaquetamiento de cada red. La densidad ρ = Z·M / (N_A·a³).

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `lattice` | texto |  | `sc`, `bcc`, `fcc`, `nacl` o `cscl`. |
| `element` | texto |  | El elemento (en las redes de un solo tipo de átomo). |
| `species` | lista |  | Las especies de una red iónica. |
| `a` | número |  | El lado de la celda, en pm. |
| `molarMass` | número |  | La masa molar, en g/mol (para la densidad). |
| `blank` | sí/no |  | `true` o una lista de `z`, `coordination`, `packing` y `density`. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Celda unitaria Cu (fcc)

```yaml
type: unit_cell
title: Celda unitaria Cu (fcc)
lattice: fcc
element: Cu
a: 361.5
molarMass: 63.55
```

Ejemplo: Celda bcc Fe (para completar)

```yaml
type: unit_cell
title: Celda bcc Fe (para completar)
lattice: bcc
element: Fe
blank: true
inkSaver: false
```

<a id="reaction"></a>

## `reaction`: Reacción

*Química › Reacciones y cinética.* Ecuaciones químicas, equilibrios, resonancia, mecanismos y productos para completar.

Dibuja una ecuación química o un mecanismo: fórmulas, signos más, moléculas dibujadas (como
las de [`molecule`](#molecule)) y flechas de reacción, equilibrio, resonancia o
retrosíntesis con texto arriba y abajo. Un casillero en blanco deja un producto para completar.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `steps` | lista |  | Los elementos en orden: fórmulas, `"+"`, moléculas (bloques de `molecule`), `{arrow: "->", "<=>", "<->" (resonancia) o "=>" (retrosíntesis), above, below, blank}` y `{blank: true, width}` (un producto para completar). |
| `maxWidth` | número |  | El ancho máximo; más largo, la ecuación sigue en otro renglón. |

Ejemplo: Esterificación de Fischer

```yaml
type: reaction
title: Esterificación de Fischer
steps:
  - "CH3COOH"
  - "+"
  - "CH3CH2OH"
  - {arrow: "<=>", above: "H2SO4", below: "Δ"}
  - "CH3COOCH2CH3"
  - "+"
  - "H2O"
```

Ejemplo: Resonancia carboxilato y completar

```yaml
type: reaction
title: Resonancia carboxilato y completar
steps:
  - atoms:
      - {id: c, el: C, at: [0, 0]}
      - {id: r, el: R, from: c, angle: 180}
      - {id: o1, el: O, from: c, angle: 60, bond: 2, lonePairs: 2}
      - {id: o2, el: O, from: c, angle: 300, lonePairs: 3, charge: -1}
  - {arrow: "<->"}
  - {blank: true, width: 60}
inkSaver: false
```

<a id="energy_profile"></a>

## `energy_profile`: Perfil de energía

*Química › Reacciones y cinética.* El perfil de energía de una reacción, con energías de activación y ΔH, catalizada o no.

Dibuja el camino de una reacción: reactivos, intermediarios, estados de transición y
productos, unidos por curvas. Opcionalmente, un camino catalizado punteado, las energías de
activación de cada etapa y el ΔH, y la etapa determinante de la velocidad.

**Calcula:** La Ea de cada etapa, el ΔH y la etapa determinante (la de mayor Ea).

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `states` | lista |  | Los estados en orden: `label`, `energy` y `ts: true` para un estado de transición. |
| `catalyzed` | lista |  | Otro camino, punteado (la misma forma que `states`). |
| `annotations` | lista |  | `Ea` (de cada etapa) y `dH`. |
| `unit` | texto |  | La unidad de energía (por omisión kJ/mol). |
| `showEnergies` | sí/no |  | Escribe la energía de cada estado. |
| `showRateDetermining` | sí/no |  | Marca la etapa determinante. |
| `xLabel` | texto |  | Rótulo del eje horizontal. |
| `yLabel` | texto |  | Rótulo del eje vertical. |
| `blankAnnotations` | sí/no |  | Deja en blanco las anotaciones. |

**Modo ejercicio:** Campos: `blankAnnotations`.

Ejemplo: Reacción exotérmica catalizada

```yaml
type: energy_profile
title: Reacción exotérmica catalizada
states:
  - {label: "A + B", energy: 0}
  - {label: "ET‡", energy: 85, ts: true}
  - {label: "C + D", energy: -40}
catalyzed:
  - {energy: 0}
  - {energy: 45, ts: true}
  - {energy: -40}
```

Ejemplo: Dos etapas con etapa determinante

```yaml
type: energy_profile
title: Dos etapas con etapa determinante
states:
  - {label: Reactivos, energy: 0}
  - {label: "ET1", energy: 60, ts: true}
  - {label: Intermediario, energy: 25}
  - {label: "ET2", energy: 90, ts: true}
  - {label: Productos, energy: 15}
showRateDetermining: true
blankAnnotations: true
inkSaver: false
```

<a id="kinetics"></a>

## `kinetics`: Cinética

*Química › Reacciones y cinética.* Concentración en el tiempo, linealizaciones, Arrhenius y reacciones consecutivas o reversibles.

Dibuja la cinética de una reacción: la concentración en función del tiempo para orden 0, 1 o
2 (o varias curvas para comparar), su linealización, la gráfica de Arrhenius, o los modelos
consecutivo (A → B → C) y reversible.

**Calcula:** Las concentraciones integradas de cada orden y la vida media. En la linealización, la recta de cada orden con su pendiente. En el consecutivo, el máximo del intermediario; en Arrhenius, k a cada temperatura.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `order` | número |  | El orden, 0, 1 o 2. |
| `k` | número |  | La constante de velocidad. |
| `A0` | número |  | La concentración inicial. |
| `curves` | lista |  | Varias curvas para comparar, cada una con su `order`, `k`, `A0` y `label`. |
| `plot` | texto |  | `linear` (la recta de cada orden) o `arrhenius`. |
| `Ea` | número |  | En Arrhenius, la energía de activación en kJ/mol. |
| `A` | número |  | En Arrhenius, el factor preexponencial. |
| `T` | lista |  | En Arrhenius, las temperaturas `[T1, T2]`. |
| `model` | texto |  | `consecutive` (A → B → C) o `reversible`. |
| `k1` | número |  | En el consecutivo, la constante de A → B. |
| `k2` | número |  | En el consecutivo, la constante de B → C. |
| `kf` | número |  | En el reversible, la constante directa. |
| `kb` | número |  | En el reversible, la constante inversa. |
| `species` | lista |  | Los nombres de las especies. |
| `showProduct` | sí/no |  | Dibuja también el producto. |
| `tEnd` | número |  | El tiempo final. |
| `annotations` | lista |  | `halfLife` marca la vida media. |
| `xLabel` | texto |  | Rótulo del eje horizontal. |
| `yLabel` | texto |  | Rótulo del eje vertical. |
| `blankAnnotations` | sí/no |  | Deja en blanco las anotaciones. |

**Modo ejercicio:** Campos: `blankAnnotations`.

Ejemplo: Órdenes 0, 1 y 2

```yaml
type: kinetics
title: Órdenes 0, 1 y 2
curves:
  - {order: 0, k: 0.05, A0: 1}
  - {order: 1, k: 0.1, A0: 1}
  - {order: 2, k: 0.2, A0: 1}
tEnd: 30
```

Ejemplo: Cinética consecutiva A → B → C

```yaml
type: kinetics
title: Cinética consecutiva A → B → C
model: consecutive
k1: 0.5
k2: 0.2
inkSaver: false
```

Ejemplo: Gráfico de Arrhenius

```yaml
type: kinetics
title: Gráfico de Arrhenius
plot: arrhenius
Ea: 75
A: 1.0e+12
T: [290, 360]
```

<a id="phase_diagram"></a>

## `phase_diagram`: Diagrama de fases

*Química › Termodinámica.* Diagramas de fases de una sustancia y diagramas eutécticos de dos componentes.

Dibuja el diagrama P-T de una sustancia con las curvas de fusión, vaporización y sublimación,
los puntos triple y crítico y las regiones sólido, líquido y gas; o, con `kind: eutectic`, el
diagrama de dos componentes con su punto eutéctico y una curva de enfriamiento.

**Calcula:** Las curvas, ajustadas a los puntos triple, crítico y normales.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `kind` | texto |  | `substance` (por omisión) o `eutectic`. |
| `substance` | texto |  | Una sustancia conocida, `water` o `co2`. |
| `triple` | lista |  | El punto triple, `[T en K, P en atm]`. |
| `critical` | lista |  | El punto crítico. |
| `meltingSlope` | número |  | La pendiente de la curva de fusión (negativa en el agua). |
| `normalMelting` | número |  | La temperatura normal de fusión. |
| `normalBoiling` | número |  | La temperatura normal de ebullición. |
| `normalSublimation` | número |  | La temperatura normal de sublimación. |
| `scale` | texto |  | `schematic` (por omisión) o `log` (presión en escala logarítmica). |
| `atm` | sí/no |  | Dibuja la recta de 1 atm. |
| `points` | lista |  | Puntos marcados: `T`, `P` y `label`. |
| `supercritical` | sí/no |  | Marca la región supercrítica. |
| `blankRegions` | sí/no |  | Deja en blanco los nombres de las regiones. |
| `blankPoints` | sí/no |  | Deja en blanco los puntos. |
| `components` | lista |  | En `eutectic`, los dos componentes. |
| `meltingA` | número |  | En `eutectic`, la fusión del componente A. |
| `meltingB` | número |  | En `eutectic`, la fusión del componente B. |
| `eutectic` | lista |  | En `eutectic`, el punto eutéctico `[x %, T]`. |
| `cooling` | número |  | En `eutectic`, una composición para dibujar su enfriamiento. |
| `blankCooling` | sí/no |  | En `eutectic`, deja en blanco el enfriamiento. |
| `yLabel` | texto |  | Rótulo del eje vertical. |

**Modo ejercicio:** Campos: `blankRegions`, `blankPoints`, `blankCooling`.

Ejemplo: CO2 en escala logarítmica

```yaml
type: phase_diagram
title: CO2 en escala logarítmica
substance: co2
scale: log
blankRegions: true
blankPoints: true
```

Ejemplo: Diagrama eutéctico Pb–Sn

```yaml
type: phase_diagram
kind: eutectic
title: Diagrama eutéctico Pb–Sn
components: [Pb, Sn]
meltingA: 327
meltingB: 232
eutectic: [61.9, 183]
cooling: 30
inkSaver: false
```

<a id="heating_curve"></a>

## `heating_curve`: Curva de calentamiento

*Química › Termodinámica.* La temperatura en función del calor entregado, con los cambios de fase.

Dibuja la curva de calentamiento de una masa de sustancia, desde una temperatura inicial hasta
una final: los tramos en cada fase y las mesetas de fusión y ebullición, con el calor de cada
tramo y el total.

**Calcula:** El calor de cada tramo (m·c·ΔT y m·ΔH) y el total.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `substance` | texto |  | Una sustancia conocida, `water`. |
| `cpSolid` | número |  | El calor específico del sólido, en J/g·K. |
| `cpLiquid` | número |  | El calor específico del líquido. |
| `cpGas` | número |  | El calor específico del gas. |
| `melting` | número |  | La temperatura de fusión, en °C. |
| `boiling` | número |  | La temperatura de ebullición. |
| `hFusion` | número |  | El calor de fusión, en J/g. |
| `hVaporization` | número |  | El calor de vaporización. |
| `mass` | número |  | La masa, en g. |
| `from` | número |  | La temperatura inicial. |
| `to` | número |  | La temperatura final. |
| `showHeat` | sí/no |  | Escribe el calor de cada tramo. |
| `showTotal` | sí/no |  | Escribe el calor total. |
| `blankHeat` | sí/no |  | Deja en blanco los calores. |
| `blankPhases` | sí/no |  | Deja en blanco los nombres de las fases. |

**Modo ejercicio:** Campos: `blankHeat`, `blankPhases`.

Ejemplo: 100 g de hielo de −20 °C a 120 °C

```yaml
type: heating_curve
title: 100 g de hielo de −20 °C a 120 °C
substance: water
mass: 100
from: -20
to: 120
```

Ejemplo: Curva de calentamiento (evaluación)

```yaml
type: heating_curve
title: Curva de calentamiento (evaluación)
substance: water
mass: 50
from: -10
to: 110
blankHeat: true
blankPhases: true
inkSaver: false
```

<a id="titration"></a>

## `titration`: Titulación

*Química › Equilibrio y análisis.* Curvas de titulación de ácidos y bases, fuertes, débiles y polipróticos, con indicador.

Calcula y dibuja el pH en función del volumen de titulante, con los puntos de equivalencia
que tienen un salto visible, la semiequivalencia, el pH inicial y la franja de viraje del
indicador. También dibuja puntos medidos.

**Calcula:** El pH de cada punto por balance de cargas, también para ácidos polipróticos. Los puntos de equivalencia, la semiequivalencia y el pH inicial.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `analyte` | objeto |  | El analito: `kind` (`strong_acid`, `strong_base`, `weak_acid`, `weak_base`), `conc`, `volume`, `pKa` (uno o una lista) o `pKb`, y `charge` de la forma agregada (`-2` para el carbonato). |
| `titrant` | objeto |  | El titulante: `conc` y `name`. |
| `vMax` | número |  | El volumen máximo de titulante. |
| `annotations` | lista |  | `equivalence`, `half`, `initial`. |
| `indicator` | objeto |  | El indicador: `name` y `range` (`[8.2, 10]`). |
| `data` | lista |  | Puntos medidos `[V, pH]`. |
| `blankAnnotations` | sí/no |  | Deja en blanco las anotaciones. |

**Modo ejercicio:** Campos: `blankAnnotations`.

Ejemplo: CH3COOH 0,1 M con NaOH 0,1 M

```yaml
type: titration
title: CH3COOH 0,1 M con NaOH 0,1 M
analyte: {kind: weak_acid, pKa: 4.76, conc: 0.1, volume: 25}
titrant: {conc: 0.1, name: NaOH}
indicator: {name: fenolftaleína, range: [8.2, 10]}
annotations: [equivalence, half, initial]
```

Ejemplo: Ácido poliprótico H3PO4 con NaOH

```yaml
type: titration
title: Ácido poliprótico H3PO4 con NaOH
analyte: {kind: weak_acid, pKa: [2.15, 7.2, 12.35], conc: 0.1, volume: 20}
titrant: {conc: 0.1}
inkSaver: false
```

Ejemplo: Base débil NH3 con HCl

```yaml
type: titration
title: Base débil NH3 con HCl
analyte: {kind: weak_base, pKb: 4.75, conc: 0.1, volume: 25}
titrant: {conc: 0.1, name: HCl}
blankAnnotations: true
```

- En la semiequivalencia, el dibujo muestra el pH calculado, que con un pKa bajo ya no es igual al pKa.

<a id="speciation"></a>

## `speciation`: Especiación

*Química › Equilibrio y análisis.* Las fracciones α de cada especie de un ácido en función del pH.

Dibuja las fracciones α de cada especie de un ácido monoprótico o poliprótico en función del
pH, con los pKa marcados donde se cruzan las curvas.

**Calcula:** Las fracciones de cada especie a partir de los pKa.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `pKa` | lista |  | Los pKa. |
| `species` | lista |  | Los nombres de las especies (por omisión H₃A, H₂A⁻…). |
| `blankPKa` | sí/no |  | Deja los pKa en blanco. |
| `blankSpecies` | sí/no |  | Deja en blanco los nombres de las especies. |

**Modo ejercicio:** Campos: `blankPKa`, `blankSpecies`.

Ejemplo: Especiación del ácido fosfórico

```yaml
type: speciation
title: Especiación del ácido fosfórico
pKa: [2.15, 7.2, 12.35]
species: [H3PO4, H2PO4^-, HPO4^2-, PO4^3-]
```

Ejemplo: Sistema carbonato (pKa en blanco)

```yaml
type: speciation
title: Sistema carbonato (pKa en blanco)
pKa: [6.35, 10.33]
species: [H2CO3, HCO3^-, CO3^2-]
blankPKa: true
inkSaver: false
```

<a id="spectrum"></a>

## `spectrum`: Espectro

*Química › Equilibrio y análisis.* Espectros IR, ¹H-RMN, ¹³C-RMN, UV-visible y de masas.

Dibuja un espectro: IR (transmitancia con bandas), RMN de protón (señales con su
multiplicidad e integración) o de carbono, UV-visible (absorbancia) y de masas (picos por
m/z), con sus ejes y rótulos.

**Calcula:** En RMN, las líneas de cada multiplete por la regla n + 1.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `kind` | texto |  | `ir`, `nmr`, `c13`, `uv` o `ms`. |
| `peaks` | lista |  | En `ir`, `at` (cm⁻¹), `depth`, `width`, `broad`, `label`; en `ms`, `mz`, `intensity`, `label`. |
| `signals` | lista |  | En `nmr`, `shift`, `integration`, `multiplicity` (s, d, t, q…) o `neighbors`, `J`, `label`; en `c13`, `shift` y `label`. |
| `bands` | lista |  | En `uv`, `at` (nm), `absorbance`, `width`. |
| `MHz` | número |  | En RMN, la frecuencia del equipo (por omisión 400). |
| `lineSpacing` | número |  | En RMN, la separación entre líneas de un multiplete (por omisión 5). |
| `showIntegration` | sí/no |  | En RMN, escribe la integración (por omisión, sí). |
| `tms` | sí/no |  | En RMN, la señal del TMS en 0. |
| `range` | lista |  | El rango del eje horizontal. |
| `blankLabels` | sí/no |  | Deja los rótulos en blanco. |

**Modo ejercicio:** Campos: `blankLabels`.

Ejemplo: Espectro IR de ácido carboxílico

```yaml
type: spectrum
kind: ir
title: Espectro IR de ácido carboxílico
peaks:
  - {at: 3000, depth: 0.75, broad: true, width: 500, label: "O–H"}
  - {at: 1710, depth: 0.85, label: "C=O"}
  - {at: 1280, depth: 0.55, label: "C–O"}
```

Ejemplo: ¹H-RMN del etanol

```yaml
type: spectrum
kind: nmr
title: ¹H-RMN del etanol
tms: true
signals:
  - {shift: 1.22, integration: 3, neighbors: 2, J: 7, label: "a"}
  - {shift: 3.69, integration: 2, neighbors: 3, J: 7, label: "b"}
  - {shift: 2.6, integration: 1, multiplicity: s, label: "c"}
inkSaver: false
```

Ejemplo: Espectro de masas del etanol

```yaml
type: spectrum
kind: ms
title: Espectro de masas del etanol
peaks:
  - {mz: 46, intensity: 20, label: "M⁺"}
  - {mz: 45, intensity: 45}
  - {mz: 31, intensity: 100, label: "pico base"}
  - {mz: 29, intensity: 25}
```

<a id="galvanic_cell"></a>

## `galvanic_cell`: Pila

*Química › Electroquímica.* Pilas galvánicas con semirreacciones, flujo de electrones, notación, fem y ΔG.

Dibuja una pila con sus dos semiceldas, el puente salino y el circuito externo. El ánodo es la
semicelda de menor E°. Opcionalmente, las semirreacciones, el sentido de los electrones y de
los iones, la notación de la pila, la fem y ΔG.

**Calcula:** El ánodo y el cátodo, la fem estándar y con Nernst, y ΔG = −nFE.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `halfCells` | lista |  | Las dos semiceldas: `{couple: "Zn^2+/Zn", E0, n, conc, electrode, solution, reaction}`. |
| `anode` | objeto |  | La semicelda del ánodo, en lugar de `halfCells`. |
| `cathode` | objeto |  | La semicelda del cátodo. |
| `saltBridge` | objeto |  | El puente salino: `name` (por omisión KNO₃), `cation` y `anion`. |
| `showIons` | sí/no |  | Dibuja el movimiento de los iones del puente. |
| `showNotation` | sí/no |  | Escribe la notación de la pila. |
| `showDeltaG` | sí/no |  | Escribe ΔG. |
| `blankPolarity` | sí/no |  | Deja en blanco el signo de los electrodos. |
| `blankReactions` | sí/no |  | Deja en blanco las semirreacciones. |
| `blankPotential` | sí/no |  | Deja la fem en blanco. |
| `blankFlow` | sí/no |  | Deja en blanco el sentido de los electrones. |
| `blankNotation` | sí/no |  | Deja la notación en blanco. |

**Modo ejercicio:** Campos: `blankPolarity`, `blankReactions`, `blankPotential`, `blankFlow`, `blankNotation`.

Ejemplo: Pila de Daniell (Nernst + ΔG°)

```yaml
type: galvanic_cell
title: Pila de Daniell (Nernst + ΔG°)
halfCells:
  - {couple: "Cu^2+/Cu", E0: 0.34, n: 2, conc: 1}
  - {couple: "Zn^2+/Zn", E0: -0.76, n: 2, conc: 0.01}
showDeltaG: true
```

Ejemplo: Celda galvánica (para completar)

```yaml
type: galvanic_cell
title: Celda galvánica (para completar)
halfCells:
  - {couple: "Ag^+/Ag", E0: 0.80, n: 1}
  - {couple: "Cu^2+/Cu", E0: 0.34, n: 2}
blankPolarity: true
blankPotential: true
blankReactions: true
blankFlow: true
inkSaver: false
```

<a id="latimer"></a>

## `latimer`: Diagrama de Latimer

*Química › Electroquímica.* Potenciales entre estados de oxidación y potenciales entre especies no vecinas.

Dibuja las especies de un elemento de la más oxidada a la más reducida con el potencial
estándar entre cada par. Calcula el potencial entre especies no vecinas y marca las que se
desproporcionan.

**Calcula:** E° entre dos especies cualesquiera, Σ nE° / Σ n. Las especies que se desproporcionan (E° a la derecha mayor que a la izquierda).

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `species` | lista |  | Las especies, de la más oxidada a la más reducida. |
| `oxidation` | lista |  | El estado de oxidación de cada especie. |
| `potentials` | lista |  | El E° entre cada par de vecinas. |
| `compute` | lista |  | Pares de índices `[i, j]` cuyo potencial se calcula. |
| `showDisproportionation` | sí/no |  | Marca las especies que se desproporcionan. |
| `blankPotentials` | lista |  | Índices de los potenciales que quedan en blanco. |
| `blankComputed` | sí/no |  | Deja en blanco los potenciales calculados. |
| `blankDisproportionation` | sí/no |  | Deja en blanco la desproporción. |

**Modo ejercicio:** Campos: `blankPotentials`, `blankComputed`, `blankDisproportionation`.

Ejemplo: Diagrama Latimer del Mn (medio ácido)

```yaml
type: latimer
title: Diagrama Latimer del Mn (medio ácido)
species: [MnO4^-, MnO4^2-, MnO2, Mn^3+, Mn^2+, Mn]
oxidation: [7, 6, 4, 3, 2, 0]
potentials: [0.56, 2.26, 0.95, 1.51, -1.18]
compute: [[0, 2], [0, 4]]
showDisproportionation: true
```

Ejemplo: Latimer Cu (en blanco)

```yaml
type: latimer
title: Latimer Cu (en blanco)
species: [Cu^2+, Cu^+, Cu]
oxidation: [2, 1, 0]
potentials: [0.16, 0.52]
compute: [[0, 2]]
blankComputed: true
showDisproportionation: true
blankDisproportionation: true
inkSaver: false
```

<a id="frost"></a>

## `frost`: Diagrama de Frost

*Química › Electroquímica.* N·E° en función del estado de oxidación, con las especies que se desproporcionan.

Dibuja N·E° de cada especie respecto del estado 0 en función del estado de oxidación, con
los mismos datos que un diagrama de Latimer. Las especies que quedan por encima de la recta
entre sus vecinas se desproporcionan.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `species` | lista |  | Las especies, de la más oxidada a la más reducida. |
| `oxidation` | lista |  | El estado de oxidación de cada especie. |
| `potentials` | lista |  | El E° entre cada par de vecinas. |
| `showDisproportionation` | sí/no |  | Marca las especies que se desproporcionan. |
| `blankLabels` | sí/no |  | Deja en blanco los rótulos. |

**Modo ejercicio:** Campos: `blankLabels`.

Ejemplo: Diagrama de Frost del Mn

```yaml
type: frost
title: Diagrama de Frost del Mn
species: [MnO4^-, MnO4^2-, MnO2, Mn^3+, Mn^2+, Mn]
oxidation: [7, 6, 4, 3, 2, 0]
potentials: [0.56, 2.26, 0.95, 1.51, -1.18]
showDisproportionation: true
inkSaver: false
```

<a id="newman"></a>

## `newman`: Proyección de Newman

*Química › Química orgánica.* Conformaciones alrededor de un enlace C–C, con el diedro y su nombre.

Dibuja la proyección de Newman de un enlace: los tres sustituyentes del carbono de adelante y
los del de atrás, girados según el diedro. Nombra la conformación (anti, gauche, eclipsada).

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `front` | lista |  | Los tres sustituyentes del carbono de adelante. |
| `back` | lista |  | Los tres del de atrás. |
| `dihedral` | número |  | El diedro entre el primero de adelante y el primero de atrás: 180 anti, 60 gauche, 0 eclipsada. |
| `start` | texto |  | El ángulo del primer sustituyente de adelante. |
| `axis` | texto |  | El rótulo del enlace (`C2–C3`). |
| `blank` | sí/no |  | Deja los sustituyentes en blanco. |
| `blankName` | sí/no |  | Deja en blanco el nombre de la conformación. |
| `blankDihedral` | sí/no |  | Deja el diedro en blanco. |

**Modo ejercicio:** Campos: `blank`, `blankName`, `blankDihedral`.

Ejemplo: Butano conformación anti (C2–C3)

```yaml
type: newman
title: Butano conformación anti (C2–C3)
axis: C2–C3
front: [CH3, H, H]
back: [CH3, H, H]
dihedral: 180
```

Ejemplo: Conformación gauche (en blanco)

```yaml
type: newman
title: Conformación gauche (en blanco)
front: [CH3, H, H]
back: [CH3, H, H]
dihedral: 60
blankName: true
inkSaver: false
```

<a id="chair"></a>

## `chair`: Silla del ciclohexano

*Química › Química orgánica.* Conformaciones de silla con sustituyentes axiales y ecuatoriales, cis/trans y estabilidad.

Dibuja la silla del ciclohexano con sus sustituyentes axiales y ecuatoriales y, con `flip`,
también la silla invertida. Dice si los sustituyentes son cis o trans y, con los valores A
conocidos, cuál silla es más estable y por cuánta energía.

**Calcula:** La relación cis/trans y la diferencia de energía entre las sillas por valores A (CH₃ 7,3 kJ/mol, tBu 21…).

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `substituents` | lista |  | Los sustituyentes: `position` (1 a 6), `group`, `axial` y `blank`. |
| `flip` | sí/no |  | Dibuja también la silla invertida (los axiales pasan a ecuatoriales). |
| `showRelation` | sí/no |  | Escribe si es cis o trans (por omisión, sí). |
| `showStability` | sí/no |  | Escribe cuál silla es más estable. |
| `blank` | sí/no |  | Deja los sustituyentes en blanco. |
| `blankRelation` | sí/no |  | Deja en blanco la relación cis/trans. |
| `blankStability` | sí/no |  | Deja en blanco la estabilidad. |

**Modo ejercicio:** Campos: `blank`, `blankRelation`, `blankStability`.

Ejemplo: Metilciclohexano con flip

```yaml
type: chair
title: Metilciclohexano con flip
substituents:
  - {position: 1, group: CH3, axial: true}
flip: true
```

Ejemplo: Ciclohexano disustituido (blanco)

```yaml
type: chair
title: Ciclohexano disustituido (blanco)
substituents:
  - {position: 1, group: tBu, axial: false}
  - {position: 4, group: CH3, axial: false}
flip: true
blank: true
inkSaver: false
```

<a id="fischer"></a>

## `fischer`: Proyección de Fischer

*Química › Química orgánica.* Proyecciones de Fischer con R/S por las reglas CIP y la serie D/L.

Dibuja la proyección de Fischer de una molécula con uno o varios centros quirales, de arriba
hacia abajo. Con un solo centro asigna R o S por las reglas CIP para los grupos comunes; la
serie D o L sale del último centro.

**Calcula:** R/S con prioridades CIP (OH, NH₂, CHO, COOH, CH₂OH, CH₃, halógenos…), o con `priorities`. La serie D/L.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `top` | texto |  | El grupo de arriba. |
| `bottom` | texto |  | El grupo de abajo. |
| `centers` | lista |  | Los centros, de arriba hacia abajo: `left`, `right`, `blank` (`left`, `right` o `true`) y `priorities` (los lugares `top`, `right`, `bottom`, `left` de mayor a menor prioridad). |
| `showConfig` | sí/no |  | Escribe R o S. |
| `showSeries` | sí/no |  | Escribe la serie D o L (por omisión, sí). |
| `blank` | sí/no |  | Deja los grupos en blanco. |
| `blankConfig` | sí/no |  | Deja R/S en blanco. |
| `blankSeries` | sí/no |  | Deja la serie en blanco. |

**Modo ejercicio:** Campos: `blank`, `blankConfig`, `blankSeries`.

Ejemplo: D-glucosa (4 centros quirales)

```yaml
type: fischer
title: D-glucosa (4 centros quirales)
top: CHO
bottom: CH2OH
centers:
  - {left: H, right: OH, priorities: [right, top, bottom, left]}
  - {left: HO, right: H, priorities: [left, top, bottom, right]}
  - {left: H, right: OH, priorities: [right, top, bottom, left]}
  - {left: H, right: OH, priorities: [right, top, bottom, left]}
```

Ejemplo: Alanina (configuración en blanco)

```yaml
type: fischer
title: Alanina (configuración en blanco)
top: COOH
bottom: CH3
centers:
  - {left: NH2, right: H}
blankConfig: true
blankSeries: true
inkSaver: false
```

<a id="crystal_field"></a>

## `crystal_field`: Campo cristalino

*Química › Química inorgánica.* El desdoblamiento de los orbitales d, alto y bajo espín, desapareados, μ y EECC.

Dibuja el desdoblamiento de los orbitales d en un campo octaédrico, tetraédrico o cuadrado
plano y los llena con los electrones d del metal, en alto o bajo espín según el ligando.
Calcula los electrones desapareados, el momento magnético de solo espín y la energía de
estabilización.

**Calcula:** Los electrones d a partir del metal y su estado de oxidación. El espín por la serie espectroquímica (desde el NH₃, campo fuerte), μ = √(n(n+2)) y la EECC.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `geometry` | texto |  | `octahedral`, `tetrahedral` o `square_planar`. |
| `electrons` | número |  | Los electrones d, o `metal` y `oxidation`. |
| `metal` | texto |  | El metal. |
| `oxidation` | número |  | Su estado de oxidación. |
| `spin` | texto |  | `high` o `low`, o el que dé `ligand`. |
| `ligand` | texto |  | El ligando, de la serie espectroquímica. |
| `complex` | texto |  | La fórmula del complejo, de título. |
| `blank` | sí/no |  | Deja los orbitales vacíos. |
| `blankElectrons` | sí/no |  | Deja los electrones en blanco. |
| `blankConfig` | sí/no |  | Deja la configuración en blanco. |
| `blankSpin` | sí/no |  | Deja el espín en blanco. |
| `blankUnpaired` | sí/no |  | Deja los desapareados en blanco. |
| `blankMoment` | sí/no |  | Deja μ en blanco. |
| `blankCFSE` | sí/no |  | Deja la EECC en blanco. |

**Modo ejercicio:** Campos: `blank`, `blankElectrons`, `blankConfig`, `blankSpin`, `blankUnpaired`, `blankMoment`, `blankCFSE`.

Ejemplo: [Co(NH3)6]^3+ (bajo espín)

```yaml
type: crystal_field
title: "[Co(NH3)6]^3+ (bajo espín)"
metal: Co
oxidation: 3
ligand: NH3
inkSaver: false
```

Ejemplo: [Fe(CN)6]^4- (evaluación)

```yaml
type: crystal_field
title: "[Fe(CN)6]^4- (evaluación)"
metal: Fe
oxidation: 2
ligand: CN^-
blankElectrons: true
blank: true
```

<a id="complex"></a>

## `complex`: Complejo de coordinación

*Química › Química inorgánica.* La geometría de un complejo con su fórmula, estado de oxidación e isomería.

Dibuja un complejo de coordinación octaédrico, tetraédrico o cuadrado plano con sus ligandos
en su lugar, y calcula la fórmula, el estado de oxidación del metal, la coordinación, los
electrones d y el isómero (cis/trans, fac/mer).

**Calcula:** La fórmula y el estado de oxidación a partir de las cargas de los ligandos. El isómero geométrico.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `geometry` | texto |  | `octahedral`, `tetrahedral` o `square_planar`. |
| `metal` | texto |  | El metal. |
| `ligands` | lista |  | Los ligandos, en orden: arriba, abajo, izquierda, derecha, adelante, atrás (en el cuadrado plano: izquierda, derecha, adelante, atrás). |
| `charge` | número |  | La carga del complejo. |
| `oxidation` | número |  | El estado de oxidación, si un ligando no es de la tabla. |
| `blank` | lista |  | `true` o una lista de `formula`, `oxidation`, `coordination`, `d` e `isomer`. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: trans-[Co(NH3)4Cl2]^+

```yaml
type: complex
title: "trans-[Co(NH3)4Cl2]^+"
metal: Co
charge: 1
ligands: [NH3, NH3, Cl, Cl, NH3, NH3]
inkSaver: false
```

Ejemplo: Complejo fac (para completar)

```yaml
type: complex
title: Complejo fac (para completar)
metal: Co
ligands: [Cl, NH3, Cl, NH3, Cl, NH3]
blank: [isomer, oxidation]
```

<a id="born_haber"></a>

## `born_haber`: Ciclo de Born-Haber

*Química › Química inorgánica.* La energía de red de un sólido iónico por la ley de Hess.

Dibuja el ciclo de Born-Haber como un diagrama de niveles: desde los elementos, cada paso
hasta los iones gaseosos y la formación del sólido, y calcula la energía de red por la ley de
Hess.

**Calcula:** La energía de red, como la diferencia entre ΔHf y la suma de los pasos.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `start` | texto |  | El estado inicial (los elementos). |
| `steps` | lista |  | Los pasos hasta los iones gaseosos: `to`, `dH`, `label` y `blank`. |
| `formation` | número |  | La entalpía de formación ΔHf. |
| `product` | texto |  | El sólido. |
| `blankLattice` | sí/no |  | Deja la energía de red en blanco. |

**Modo ejercicio:** Campos: `blankLattice`.

Ejemplo: Ciclo de Born-Haber del NaCl

```yaml
type: born_haber
title: Ciclo de Born-Haber del NaCl
start: "Na(s) + ½ Cl2(g)"
product: "NaCl(s)"
formation: -411
steps:
  - {to: "Na(g) + ½ Cl2(g)", dH: 107, label: "ΔH_sub"}
  - {to: "Na^+(g) + ½ Cl2(g)", dH: 496, label: "EI"}
  - {to: "Na^+(g) + Cl(g)", dH: 122, label: "½ D"}
  - {to: "Na^+(g) + Cl^-(g)", dH: -349, label: "AE"}
```

Ejemplo: Ciclo KBr (energía reticular en blanco)

```yaml
type: born_haber
title: Ciclo KBr (energía reticular en blanco)
start: "K(s) + ½ Br2(l)"
product: "KBr(s)"
formation: -394
steps:
  - {to: "K(g)", dH: 89, label: "ΔH_sub"}
  - {to: "K^+(g)", dH: 419, label: "EI"}
  - {to: "K^+(g) + Br(g)", dH: 112, label: "½ D + vap"}
  - {to: "K^+(g) + Br^-(g)", dH: -325, label: "AE"}
blankLattice: true
inkSaver: false
```

<a id="signal"></a>

## `signal`: Señal

*Matemática aplicada › Señales y sistemas.* Señales continuas y discretas definidas por una expresión.

Evalúa una o varias expresiones de t (continuas) o de n (discretas) y las grafica. Las
continuas se dibujan como curvas, juntas con su leyenda o una debajo de la otra; las
discretas, como varillas, una por gráfico.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `expr` | texto |  | La expresión: `+ − * / ^`, multiplicación implícita (`2t`, `3(t+1)`), `pi` y `e`, y las funciones `sin`, `cos`, `tan`, `exp`, `log` (ln), `log10`, `sqrt`, `abs`, `sgn`, `u` (escalón), `rect`, `tri`, `sinc`, `ramp`, `floor`, `ceil`, `round`, `min`, `max`, `pow`, `mod`, `delta`. |
| `label` | texto |  | El nombre de la señal (`x(t)`). |
| `signals` | lista |  | Varias señales: `{expr, label}` o una lista de expresiones (hasta 6). |
| `domain` | texto | `continuous`, `discrete` · por defecto `continuous` | `continuous` o `discrete`. |
| `variable` | texto |  | La variable (por omisión `t`, o `n` en las discretas). |
| `range` | lista |  | El intervalo de la variable, `[desde, hasta]` (hasta 400 muestras en las discretas). |
| `yrange` | lista |  | El rango del eje vertical, si no se calcula solo. |
| `stack` | sí/no |  | Un gráfico por señal (por omisión, en las discretas). |
| `height` | número |  | La altura de cada gráfico, en píxeles. |
| `area` | lista |  | Intervalo `[a, b]` o `{range, between}` para sombrear el área bajo la curva o entre dos curvas. |
| `riemann` | objeto |  | Sumas de Riemann: `{range: [a, b], n, method}` (`left`, `right` o `mid`). |
| `tangents` | lista |  | Rectas tangentes en los valores `x` dados (números u objetos `{x, label}`). |
| `secants` | lista |  | Rectas secantes entre pares `[x1, x2]` u objetos `{from, to, label}`. |
| `blank` | sí/no |  | Dibuja los ejes sin las curvas, para graficarlas. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Operaciones sobre señales continuas

```yaml
type: signal
title: Operaciones sobre señales continuas
signals:
  - { expr: "rect((t-1)/2)", label: "x(t)" }
  - { expr: "rect((2t-1)/2)", label: "x(2t)" }
range: [-1, 4]
```

Ejemplo: Señal discreta exponencial

```yaml
type: signal
title: Señal discreta exponencial
domain: discrete
expr: "0.8^n u(n)"
label: "x[n]"
range: [-4, 12]
```

Ejemplo: Análisis — tangente, secante, área y Riemann

```yaml
type: signal
title: Análisis — tangente, secante, área y Riemann
expr: "x^2"
variable: x
range: [-1, 3]
area: [0, 2]
riemann: { range: [0, 2], n: 4, method: mid }
tangents: [{ x: 1, label: "m=2" }]
secants: [[0, 2]]
```

<a id="convolution"></a>

## `convolution`: Convolución

*Matemática aplicada › Señales y sistemas.* La convolución discreta, con el paso de voltear y desplazar.

Calcula y dibuja la convolución discreta y[n] = Σ x[k]·h[n−k]: las secuencias x[k] y h[k] y
el resultado y[n]. Con `step`, agrega el paso intermedio: h[n−k] volteada y desplazada sobre
x[k], con la cuenta de esa muestra.

**Calcula:** y[n] completa y, con `step`, los productos de la muestra elegida.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `x` | lista |  | Las muestras de x (hasta 64). |
| `xStart` | número |  | El índice de la primera muestra de x (por omisión 0). |
| `h` | lista |  | Las muestras de h. |
| `hStart` | número |  | El índice de la primera muestra de h. |
| `step` | número |  | Un n para mostrar el paso de voltear y desplazar. |
| `values` | sí/no |  | Escribe y[n] como lista debajo (por omisión, sí). |
| `blank` | sí/no |  | Oculta y[n] y el resultado del paso. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Convolución discreta paso a paso

```yaml
type: convolution
title: Convolución discreta paso a paso
x: [1, 2, 1]
h: [1, 1, 1, 1]
step: 2
```

<a id="fourier"></a>

## `fourier`: Fourier

*Matemática aplicada › Señales y sistemas.* La DFT de una secuencia y la serie de Fourier de ondas clásicas.

Con `sequence`, calcula la DFT de una secuencia y dibuja la secuencia, el módulo |X[k]| (y la
fase) y una tabla con cada X[k]. Con `wave`, dibuja el espectro de amplitud de la serie de
Fourier de una onda cuadrada, diente de sierra o triangular, y la suma parcial frente a la
onda ideal.

**Calcula:** La DFT de N puntos. Los coeficientes de la serie y la suma parcial con los primeros armónicos.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `sequence` | lista |  | La secuencia, para la DFT (hasta 128 muestras). |
| `phase` | sí/no |  | Agrega la fase de X[k]. |
| `table` | sí/no |  | La tabla de X[k] (por omisión, sí, hasta 16 muestras). |
| `wave` | texto |  | `square`, `sawtooth` o `triangle`. |
| `harmonics` | número |  | La cantidad de armónicos (de 1 a 60, por omisión 7). |
| `amplitude` | número |  | La amplitud A de la onda. |
| `period` | número |  | El período T. |
| `blank` | sí/no |  | Oculta el espectro (y la suma parcial) y los valores de la tabla. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Serie de Fourier de una onda cuadrada

```yaml
type: fourier
title: Serie de Fourier de una onda cuadrada
wave: square
harmonics: 9
```

Ejemplo: DFT de 8 puntos

```yaml
type: fourier
title: DFT de 8 puntos
sequence: [1, 1, 1, 1, 0, 0, 0, 0]
```

<a id="sampling"></a>

## `sampling`: Muestreo

*Matemática aplicada › Señales y sistemas.* El muestreo de un tono, el aliasing y el criterio de Nyquist.

Dibuja un tono senoidal, sus muestras y, si no se cumple Nyquist, el alias que pasa por las
mismas muestras. Debajo, si hay aliasing y la frecuencia aparente. Con `spectrum`, agrega las
réplicas del espectro en k·fs ± f₀.

**Calcula:** La frecuencia aparente del tono muestreado.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `frequency` | número |  | La frecuencia del tono, en Hz. |
| `fs` | número |  | La frecuencia de muestreo, en Hz. |
| `amplitude` | número |  | La amplitud. |
| `phase` | número |  | La fase, en grados. |
| `periods` | número |  | Cuántos períodos del tono se dibujan (por omisión 3). |
| `reconstruction` | sí/no |  | Dibuja el alias (por omisión, sí). |
| `spectrum` | sí/no |  | Agrega el espectro con las réplicas. |
| `blank` | sí/no |  | Oculta el alias y deja en blanco las conclusiones. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Muestreo con aliasing

```yaml
type: sampling
title: Muestreo con aliasing
frequency: 9
fs: 12
periods: 3
```

Ejemplo: Muestreo que cumple Nyquist

```yaml
type: sampling
title: Muestreo que cumple Nyquist
frequency: 2
fs: 10
periods: 2
spectrum: true
```

<a id="distribution"></a>

## `distribution`: Distribución

*Matemática aplicada › Probabilidad.* Densidades y funciones de masa con el área de un intervalo y su probabilidad exacta.

Dibuja la densidad de una distribución continua o la función de masa de una discreta, sombrea
el intervalo pedido y calcula su probabilidad, además de la esperanza y la varianza.

**Calcula:** La probabilidad exacta con la función de distribución: la normal por la función gamma incompleta, la t por la beta incompleta, la χ² por la gamma incompleta y las discretas sumando la masa.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `dist` | texto | `normal`, `uniform`, `exponential`, `t`, `chi2`, `binomial`, `poisson`, `geometric` · por defecto `normal` | `normal`, `uniform`, `exponential`, `t`, `chi2`, `binomial`, `poisson` o `geometric`. |
| `mean` | número |  | En la normal, la media. |
| `sd` | número |  | En la normal, el desvío. |
| `a` | número |  | En la uniforme, el extremo inferior. |
| `b` | número |  | En la uniforme, el extremo superior. |
| `lambda` | número |  | En la exponencial y la Poisson, λ. |
| `df` | número |  | En la t y la χ², los grados de libertad. |
| `n` | número |  | En la binomial, los ensayos. |
| `p` | número |  | En la binomial y la geométrica, la probabilidad de éxito. |
| `interval` | lista |  | El intervalo `[a, b]`; `null` es −∞ o +∞. En las discretas, los extremos van incluidos. |
| `showMean` | sí/no |  | Marca la media. |
| `blank` | sí/no |  | Oculta el área sombreada y la probabilidad. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Distribución normal estándar

```yaml
type: distribution
title: Distribución normal estándar
dist: normal
mean: 0
sd: 1
interval: [-1.96, 1.96]
```

Ejemplo: Distribución binomial

```yaml
type: distribution
title: Distribución binomial
dist: binomial
n: 10
p: 0.3
interval: [2, 4]
```

Ejemplo: Ejercicio: cola derecha de una t

```yaml
type: distribution
title: "Ejercicio: cola derecha de una t"
dist: t
df: 8
interval: [2.306, null]
blank: true
```

<a id="venn"></a>

## `venn`: Diagrama de Venn

*Matemática aplicada › Probabilidad.* Dos o tres conjuntos con las regiones de una expresión sombreadas.

Dibuja dos o tres conjuntos dentro del universo y sombrea las regiones que forman una
expresión de conjuntos. Con varias expresiones, un diagrama por cada una, rotulados a), b)…
Los elementos o cantidades de cada región se pueden escribir adentro.

**Calcula:** Las regiones de la expresión, con unión, intersección, diferencia, diferencia simétrica y complemento.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `sets` | lista |  | Los nombres de los conjuntos (2 o 3). |
| `shade` | lista o texto |  | Una expresión o una lista (hasta 8): `∪` (`\|`, `+`), `∩` (`&`, `·` o yuxtaposición), `−` (`\`), `Δ` (`^`) y el complemento con `'` o `¬`. `U` es el universo. |
| `regions` | objeto |  | Lo que va en cada región, por los conjuntos que la forman: `"A": [1, 3]`, `"A,B": [7]`, `U` (afuera de todos). |
| `counts` | objeto |  | Cantidades por región, con las mismas claves que `regions`. |
| `blank` | sí/no |  | Dibuja los conjuntos sin sombrear, para sombrear la expresión. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Operaciones con conjuntos

```yaml
type: venn
title: Operaciones con conjuntos
sets: [A, B, C]
shade: ["A ∩ B", "(A ∪ B) − C", "A Δ B", "C'"]
```

Ejemplo: Elementos por región

```yaml
type: venn
title: Elementos por región
sets: [A, B]
shade: "A − B"
regions:
  A: [1, 3, 5]
  "A,B": [7, 9]
  B: [2, 4]
  U: [6, 8]
```

<a id="number_line"></a>

## `number_line`: Recta numérica

*Matemática aplicada › Recta real, geometría y vectores.* Intervalos, semirrectas, puntos y operaciones entre intervalos sobre la recta real.

Dibuja una o varias rectas numéricas alineadas a la misma escala, con intervalos en notación
estándar (`[-2, 3)`, `(-inf, 1]`, `[2, +∞)`), puntos marcados y resaltes personalizables en
color, estilo (`bar`, `band`, `hatch`, `dashed`) y extremos (círculos abiertos/cerrados o
corchetes/paréntesis).

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `range` | lista |  | El rango visible `[desde, hasta]`; si se omite, se calcula de los extremos. |
| `step` | número |  | El paso entre marcas principales (por omisión automático). |
| `subticks` | número |  | Cantidad de subdivisiones menores entre marcas principales. |
| `notation` | texto | `circles`, `brackets` · por defecto `circles` | Estilo de los extremos: `circles` (○/●, por omisión) o `brackets` (`(` `[` `]` `)`). |
| `label` | texto |  | Rótulo del eje a la derecha (por ejemplo `ℝ` o `x`). |
| `interval` |  |  | Un único intervalo (cadena o objeto). |
| `intervals` | lista |  | Lista de intervalos: cadenas (`"[-2, 3)"`, `"(-∞, 1]"`) u objetos `{interval \| from, to, leftOpen, rightOpen, open, color, style, label, layer}`. Estilos: `bar`, `band`, `hatch`, `dashed`. |
| `points` | lista |  | Puntos marcados: números/expresiones u objetos `{value, label, open, color, position}` (`above` o `below`). |
| `jumps` | lista |  | Arcos o saltos dirigidos entre valores: `{from, to, label, color, position}` (alias `arcs`). |
| `arcs` |  |  | Alias de `jumps`. |
| `scale` | texto | `linear`, `log` · por defecto `linear` | Escala del eje: `linear` (por omisión) o `log` (base 10, rango positivo). |
| `symbolic` | texto | `pi`, `pi/2`, `e`, `sqrt2` | Marcas simbólicas en el eje: `pi`, `pi/2`, `e` o `sqrt2`. |
| `lines` | lista |  | Varias rectas apiladas con la misma escala: lista de `{label, intervals, points, jumps, notation, op, of}`. Con `op: union \| intersection \| difference` calcula automáticamente el resultado. |
| `rows` |  |  | Alias de `lines`. |
| `guides` | sí/no |  | Guías verticales punteadas en los extremos entre filas (por omisión sí cuando hay `lines`). |
| `showNotation` | sí/no |  | Muestra la notación de intervalos formateada a la derecha. |
| `width` | número |  | Ancho del eje en píxeles (por omisión 520). |
| `blank` | sí/no |  | Dibuja la recta con su escala pero sin los intervalos ni puntos, para completar. |
| `probes` | lista |  | Puntos de prueba transversales `[{value, label, color}]` que trazan una línea punteada sobre todas las filas y resaltan las que contienen el valor. |
| `variant` | texto | `range` | Con `range`, genera automáticamente los enteros discretos visitados por `range(start, stop, step)`, sus saltos y el `stop` excluido. |
| `discrete` | sí/no |  | Alias booleano de `variant: range`. |
| `start` | número |  | Inicio de `variant: range` (por omisión 0). |
| `stop` | número |  | Límite excluido de `variant: range`. |
| `tickStep` | número |  | Paso de las marcas del eje en `variant: range`. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Recta numérica — intervalos y puntos

```yaml
type: number_line
title: Recta numérica — intervalos y puntos
range: [-5, 6]
step: 1
label: "ℝ"
showNotation: true
intervals:
  - { interval: "(-inf, -2]", color: blue, label: "x ≤ −2" }
  - { interval: "(0, 4)", color: green, style: band, label: "0 < x < 4" }
points:
  - { value: -1, label: "−1", color: red }
  - { value: 5, label: "5", open: true, color: purple }
```

Ejemplo: Recta numérica — corchetes y rayado

```yaml
type: number_line
title: Recta numérica — corchetes y rayado
range: [-4, 5]
notation: brackets
subticks: 2
intervals:
  - { interval: "[-3, 1)", color: "#1d4ed8", style: hatch, label: "A" }
  - { interval: "[2, +inf)", color: amber, style: bar, label: "B" }
```

Ejemplo: Intersección de intervalos

```yaml
type: number_line
title: Intersección de intervalos
range: [-4, 6]
step: 1
showNotation: true
guides: true
lines:
  - label: "A"
    intervals:
      - { interval: "[-2, 3)", color: blue, style: hatch }
  - label: "B"
    intervals:
      - { interval: "(0, 5]", color: red, style: hatch }
  - label: "A ∩ B"
    intervals:
      - { interval: "(0, 3)", color: green, style: band }
```

Ejemplo: Recta numérica — inecuaciones, saltos y simbólico

```yaml
type: number_line
title: Recta numérica — inecuaciones, saltos y simbólico
symbolic: "pi/2"
range: ["-pi", "pi"]
intervals:
  - { interval: "|x| <= pi/2", color: blue, style: band }
jumps:
  - { from: 0, to: "pi/2", label: "+π/2", color: red }
```

Ejemplo: Condicionales mal ordenados (probes + unreachable)

```yaml
type: number_line
title: "Condicionales mal ordenados (probes + unreachable)"
range: [0, 30]
step: 5
probes:
  - { value: 25, label: "edad = 25" }
lines:
  - label: "if >= 13"
    intervals: [{ from: 13, to: inf, label: "Adolescente", color: blue }]
  - label: "elif >= 18"
    intervals: [{ from: 18, to: inf, unreachable: true }]
```

Ejemplo: range(10, 0, -2)

```yaml
type: number_line
variant: range
start: 10
stop: 0
step: -2
title: "range(10, 0, -2)"
```

- Los extremos aceptan expresiones (`pi/2`, `sqrt(2)`, `1/2`), inecuaciones (`x >= -2`, `-1 < x <= 4`, `|x - 2| < 3`) e infinito (`-inf`, `+inf`, `-∞`, `+∞`).
- Los intervalos admiten `unreachable: true` (o `shadowed: true`) para renderizar ramas inalcanzables con patrón rayado, ícono `⊘` y etiqueta consistente entre temas.
- Los colores aceptan nombres (`blue`, `red`, `green`, `amber`, `orange`, `purple`, `teal`, `pink`, `gray`, y sus equivalentes en español) o hex (`#rrggbb`).

<a id="geometry"></a>

## `geometry`: Geometría plana

*Matemática aplicada › Recta real, geometría y vectores.* Construcciones en el plano con puntos, segmentos, rectas, circunferencias, polígonos y ángulos.

Dibuja figuras de geometría euclidiana plana a escala isotrópica 1:1 (sin deformar
circunferencias ni ángulos rectos), con marcas de congruencia en segmentos y ángulos rectos o
arcos rotulados.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `points` | lista |  | Lista de puntos `{id, x, y, label}`. |
| `segments` | lista |  | Lista de segmentos `{from, to, label, ticks, dashed}` (`ticks` agrega marcas de congruencia). |
| `lines` | lista |  | Lista de rectas extendidas `{from, to, dashed}`. |
| `circles` | lista |  | Lista de circunferencias `{center, radius \| through, label, dashed}`. |
| `polygons` | lista |  | Lista de polígonos `{vertices, fill, label}`. |
| `angles` | lista |  | Lista de ángulos `{vertex, from, to, label, right}` (`right: true` dibuja el cuadrado de 90°). |
| `grid` | sí/no |  | Muestra la grilla unitaria. |
| `axes` | sí/no |  | Muestra los ejes cartesianos. |
| `range` | lista |  | Rango horizontal `[min, max]`. |
| `yrange` | lista |  | Rango vertical `[min, max]`. |
| `blank` | sí/no |  | Oculta las etiquetas de puntos, lados, polígonos y ángulos. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Geometría plana — triángulo rectángulo

```yaml
type: geometry
title: Geometría plana — triángulo rectángulo
grid: true
axes: true
points:
  - { id: A, x: 0, y: 0 }
  - { id: B, x: 4, y: 0 }
  - { id: C, x: 0, y: 3 }
polygons:
  - { vertices: [A, B, C] }
segments:
  - { from: A, to: B, label: "4", ticks: 1 }
  - { from: A, to: C, label: "3", ticks: 2 }
  - { from: B, to: C, label: "5" }
lines:
  - { from: A, to: B, dashed: true }
angles:
  - { vertex: A, from: B, to: C, right: true, label: "90°" }
circles:
  - { center: A, radius: 3, dashed: true }
```

<a id="vector_2d"></a>

## `vector_2d`: Vectores 2D

*Matemática aplicada › Recta real, geometría y vectores.* Vectores en el plano, suma, resta, producto escalar, proyección y transformaciones lineales.

Grafica vectores 2D sobre una grilla cartesiana isotrópica, con opciones para mostrar su suma
(con regla del paralelogramo), resta, proyección ortogonal, producto escalar con ángulo y
transformaciones lineales (`rotate`, `scale`, `reflect`, `matrix`), junto a una tabla de
componentes y normas.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `vectors` | lista |  | Lista de vectores `{label, x, y, from}` (hasta 16). |
| `sum` | sí/no |  | Dibuja la suma Σ y el paralelogramo auxiliar. |
| `diff` | sí/no |  | Dibuja la diferencia entre los dos primeros vectores. |
| `dot` | sí/no |  | Muestra el producto escalar y el ángulo entre los dos primeros vectores. |
| `projection` | sí/no |  | Dibuja la proyección ortogonal del primer vector sobre el segundo. |
| `transform` | objeto |  | Transformación lineal: `{rotate}`, `{scale}`, `{reflect}` (`x`, `y`, `origin`, `y=x`) o `{matrix: [[a, b], [c, d]]}`. |
| `table` | sí/no |  | Muestra la tabla de componentes y normas (por omisión sí). |
| `blank` | sí/no |  | Oculta resultados derivados y celdas calculadas en la tabla. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Vectores 2D — suma, proyección y rotación

```yaml
type: vector_2d
title: Vectores 2D — suma, proyección y rotación
vectors:
  - { label: u, x: 3, y: 1 }
  - { label: v, x: 1, y: 2 }
sum: true
diff: true
dot: true
projection: true
transform: { rotate: 90 }
```

<a id="circuit"></a>

## `circuit`: Circuito

*Matemática aplicada › Circuitos eléctricos.* Redes serie y paralelo con su fuente, impedancia equivalente y corriente.

Dibuja un circuito con una fuente y una red de resistencias, inductores, capacitores y
fuentes armada como serie y paralelo anidados. Calcula la resistencia o la impedancia
equivalente (a la frecuencia dada) y la corriente de la fuente.

**Calcula:** La impedancia de cada elemento (R, jωL, 1/(jωC)) y la equivalente, en forma rectangular y polar. La corriente I = V/Z.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `network` | objeto |  | La red: `{series: […]}` o `{parallel: […]}` anidados; cada elemento es un texto (`"R1 = 10k"`, `"C2: 100uF"`) o `{type, name, value}`. Tipos: R, L, C, V, I y Z. |
| `source` | texto |  | La fuente, como un elemento: `"V1 = 12V"` o `{type: I, name, value}`. |
| `frequency` | número |  | La frecuencia, en Hz (para los inductores y capacitores). |
| `style` | texto | `ansi`, `iec` · por defecto `ansi` | `ansi` (resistencias en zigzag) o `iec` (rectángulos). |
| `results` | sí/no |  | Escribe la impedancia equivalente y la corriente (por omisión, sí). |
| `blank` | sí/no |  | Deja los resultados en blanco. |
| `blankValues` | sí/no |  | Con `blank`, oculta también los valores de los elementos. |

**Modo ejercicio:** Campos: `blank`, `blankValues`.

Ejemplo: Circuito serie-paralelo

```yaml
type: circuit
title: Circuito serie-paralelo
source: "V1 = 12V"
network:
  series:
    - "R1 = 100Ω"
    - parallel: ["R2 = 220Ω", "R3 = 330Ω"]
    - "R4 = 47Ω"
```

Ejemplo: RLC en alterna

```yaml
type: circuit
title: RLC en alterna
frequency: 50
source: "V = 220"
network:
  series:
    - "R = 10Ω"
    - "L = 100mH"
    - parallel: ["C = 100uF", "R2 = 50Ω"]
```

- Los valores aceptan prefijos del SI: `4.7k`, `10mH`, `100uF`, `2,2µF`, `1M`.

<a id="phasor"></a>

## `phasor`: Diagrama fasorial

*Matemática aplicada › Circuitos eléctricos.* Fasores en el plano complejo y su suma.

Dibuja los fasores como flechas en el plano complejo, sobre una grilla polar, y opcionalmente
su suma (desde el origen o encadenados punta con cola). Debajo, una tabla con cada fasor en
forma polar y rectangular.

**Calcula:** La suma, en forma polar y rectangular.

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `phasors` | lista |  | Los fasores (hasta 12): `{label, magnitude, angle}` (el ángulo en grados) o `{label, re, im}`. |
| `sum` | sí/no |  | Dibuja la suma. |
| `tipToTail` | sí/no |  | Encadena los fasores punta con cola. |
| `sumLabel` | texto |  | El rótulo de la suma (por omisión Σ). |
| `unit` | texto |  | La unidad, para la tabla. |
| `table` | sí/no |  | La tabla de fasores (por omisión, sí). |
| `blank` | sí/no |  | Oculta la suma y sus valores. |

**Modo ejercicio:** Campos: `blank`.

Ejemplo: Suma de fasores

```yaml
type: phasor
title: Suma de fasores
phasors:
  - { label: V1, magnitude: 10, angle: 30 }
  - { label: V2, magnitude: 6, angle: -45 }
  - { label: V3, magnitude: 4, angle: 120 }
sum: true
unit: V
```

<a id="process"></a>

## `process`: Diagrama de proceso

*Láminas de página completa › Procesos industriales.* P&ID y PFD de una planta entera, para dibujar en una hoja (sólo en la CLI).

Dibuja un diagrama de proceso industrial: equipos con los símbolos de ISO 10628, instrumentos
de ISA-5.1, cañerías y señales que se conectan a puertos con nombre (`P-101.discharge`,
`C-100.reflux`, `T-101.e@0.3`), con ruteo ortogonal y un salto donde se cruzan dos cañerías.
Las líneas llevan su número (`label`) y el de corriente (`stream`, en un rombo). Arriba puede
ir la banda de equipos de un PFD (`banner`) y abajo, la tabla de corrientes y la leyenda.
Con `page`, la grilla se elige para que el diagrama llene el área de dibujo de la hoja; las
letras y los trazos conservan su tamaño. Sin `page`, es un diagrama común.

El `at` de equipos e instrumentos es opcional: lo que no lo tiene se ubica solo, para tener
una primera disposición y después retocarla. Los equipos van por capas en la dirección del
flujo de las cañerías de proceso, a la altura que deja rectas sus cañerías; un equipo que
sólo se conecta por servicios o señales (un conector de vapor) va al lado del puerto al que
se conecta; los instrumentos, al lado de lo que miden, y los controladores, encima de sus
transmisores. Las posiciones que se dan se respetan y lo demás se acomoda alrededor.
`dibu layout --write archivo.yaml` escribe las posiciones elegidas en el archivo, para
retocarlas a mano.

**Calcula:** La grilla que llena el área de dibujo de la hoja (con `page`). El recorrido ortogonal de cada línea desde y hacia los puertos, y los saltos en los cruces. La ubicación de los ítems de la banda de equipos, sin superponerse. La posición de los equipos e instrumentos sin `at` (disposición automática).

| Campo | Tipo | Valores · por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `equipment` | lista |  | Los equipos: `id`, `kind`, `at: [x, y]` (el centro, en unidades de la grilla; sin `at`, se ubica solo), `tag` (por omisión el id), `name` y `specs` (texto o lista), `size: [ancho, alto]`, `orientation` (`h` o `v`), `labelAt` (`below`, `above`, `left`, `right`) y `blank`. Según el tipo: `level` (0 a 1) en `tank`, `vessel` y `silo`; `open` en `tank`; `jacket` y `agitator` en `reactor`; `trays` y `packed` en `column`; `fail` (`open`, `closed`, `last`) en `control_valve`; `label` y `direction: left` en `offpage`. |
| `equipment[].kind` |  |  | `tank`, `vessel`, `reactor`, `column`, `pump`, `compressor`, `blower`, `heat_exchanger` (de tubos y coraza), `exchanger`, `air_cooler`, `furnace`, `filter`, `cyclone`, `mixer`, `silo`, `conveyor`, `motor`, válvulas (`valve`, `globe_valve`, `ball_valve`, `butterfly_valve`, `check_valve`, `control_valve`, `safety_valve`), `orifice`, `offpage` (conector a otra hoja) y `node` (una unión). |
| `instruments` | lista |  | Los instrumentos: `tag` (`"LIC 101"`; también es el id, salvo que se dé `id`), `at` (opcional, como en los equipos), `location` (`field`, `panel`, `panel_back`, `dcs`, `plc`, `computer`, `interlock`) y `blank`. |
| `lines` | lista |  | Las líneas: `from` y `to` (un id, `id.puerto` o `[x, y]`), `kind` (`process`, `minor`, `utility`, `electric`, `pneumatic`, `data`, `software`, `capillary`, `signal`), `via` (puntos intermedios), `route` (`hv`, `vh` o `auto`: el ruteo de las piezas ubicadas solas, con rodeo y Z), `label` (número de línea), `stream` (número de corriente) y `arrow`. |
| `lines[].puertos` |  |  | Cualquier equipo tiene `n`, `s`, `e` y `w`, y `n@0.25` a una fracción del lado. Además: `pump` `suction` y `discharge`; `compressor` y `blower` `suction` y `discharge`; `heat_exchanger` `tube_in`, `tube_out`, `shell_in` y `shell_out`; `column` `overhead`, `bottoms`, `feed`, `reflux`, `reboil` y `side_draw`; `tank` y `silo` `inlet` y `outlet`; `vessel` y `reactor` `inlet`, `outlet` y `vent` (y `jacket_in`, `jacket_out` en el reactor); `furnace` `inlet`, `outlet`, `fuel` y `stack`; `cyclone` `inlet`, `gas_out` y `solids_out`; las válvulas `in` y `out` (y `actuator` en `control_valve`). Un instrumento tiene `n`, `s`, `e` y `w`. |
| `areas` | lista |  | Áreas o límites de batería: `label` y `from: [x, y]` y `to: [x, y]`, o `members` (los ids de los equipos e instrumentos del área: el rectángulo los envuelve, y la disposición automática acomoda cada área como un bloque propio, sin mezclarse con las otras). |
| `banner` | sí/no |  | La banda de equipos de un PFD arriba del diagrama, con el tag, el nombre y los datos de cada equipo; junto al símbolo queda sólo el tag. |
| `streamTable` | objeto |  | La tabla de corrientes abajo: `title`, `columns` y `rows` (una lista por corriente). |
| `legend` | sí/no |  | La leyenda de los tipos de línea que aparecen (por omisión, sí, si hay más de uno). |
| `hops` | sí/no |  | Los saltos donde una cañería cruza otra (por omisión, sí). |
| `grid` | número |  | Píxeles por unidad de la grilla (de 4 a 400). Por omisión, 40; con `page`, la que llena la hoja. |
| `extent` | lista |  | El tamaño de la grilla `[ancho, alto]`, si tiene que ser mayor que lo que ocupan los equipos. |

Ejemplo: Lazo de nivel de un tanque

```yaml
type: process
title: Lazo de nivel de un tanque
equipment:
  - {id: T-101, kind: tank, at: [2, 2], name: Tanque pulmón, level: 0.6}
  - {id: P-101, kind: pump, at: [6, 4], name: Bomba}
  - {id: LV-101, kind: control_valve, at: [9, 3.55], fail: closed}
  - {id: SAL, kind: offpage, at: [12.5, 3.55], label: A PLANTA}
instruments:
  - {tag: LT 101, at: [4.5, 0.6]}
  - {tag: LIC 101, at: [9, 0.6], location: dcs}
lines:
  - {from: T-101.outlet, to: P-101.suction, label: 3"-P-101, stream: 1}
  - {from: P-101.discharge, to: LV-101.in}
  - {from: LV-101.out, to: SAL, stream: 2}
  - {from: T-101.n@0.8, to: LT 101.w, kind: capillary, arrow: false}
  - {from: LT 101, to: LIC 101, kind: electric}
  - {from: LIC 101, to: LV-101.actuator, kind: pneumatic}
```

Ejemplo: Sin posiciones (disposición automática)

```yaml
type: process
title: Sin posiciones (disposición automática)
equipment:
  - {id: ENT, kind: offpage, label: DE CARGA}
  - {id: T-101, kind: tank, name: Tanque pulmón, level: 0.6}
  - {id: P-101, kind: pump, name: Bomba}
  - {id: E-101, kind: exchanger, name: Calentador}
  - {id: TV-101, kind: control_valve, fail: closed}
  - {id: VAPOR, kind: offpage, label: VAPOR}
  - {id: SAL, kind: offpage, label: A PLANTA}
instruments:
  - {tag: LT 101}
  - {tag: TT 101}
  - {tag: TIC 101, location: dcs}
lines:
  - {from: ENT, to: T-101.inlet, stream: 1}
  - {from: T-101.outlet, to: P-101.suction, stream: 2}
  - {from: P-101.discharge, to: E-101.w}
  - {from: E-101.e, to: SAL, stream: 3}
  - {from: VAPOR, to: TV-101.in, kind: utility}
  - {from: TV-101.out, to: E-101.n, kind: utility}
  - {from: T-101.e@0.3, to: LT 101, kind: capillary, arrow: false}
  - {from: E-101.e, to: TT 101, kind: capillary, arrow: false}
  - {from: TT 101, to: TIC 101, kind: electric}
  - {from: TIC 101, to: TV-101.actuator, kind: pneumatic}
```

Ejemplo: Áreas por miembros

```yaml
type: process
title: Áreas por miembros
equipment:
  - {id: TK-101, kind: tank, name: Carga}
  - {id: P-101, kind: pump}
  - {id: E-201, kind: exchanger, name: Calentador}
  - {id: R-201, kind: reactor, name: Reactor}
  - {id: P-201, kind: pump}
  - {id: SAL, kind: offpage, label: A PLANTA}
instruments:
  - {tag: LT 101}
  - {tag: TT 201}
lines:
  - {from: TK-101.outlet, to: P-101.suction}
  - {from: P-101.discharge, to: E-201.w}
  - {from: E-201.e, to: R-201.inlet}
  - {from: R-201.outlet, to: P-201.suction}
  - {from: P-201.discharge, to: SAL}
  - {from: TK-101.e@0.3, to: LT 101, kind: capillary, arrow: false}
  - {from: R-201.e@0.4, to: TT 201, kind: capillary, arrow: false}
areas:
  - {label: Área 100 — Carga, members: [TK-101, P-101, LT 101]}
  - {label: Área 200 — Reacción, members: [E-201, R-201, P-201, TT 201]}
```

Ejemplo: Reactor con precalentamiento (PFD)

```yaml
type: process
title: Reactor con precalentamiento (PFD)
banner: true
hops: true
grid: 36
extent: [16, 7]
equipment:
  - {id: P-201, kind: pump, at: [1.5, 5], name: Bomba de carga, specs: "4 m³/h"}
  - {id: E-201, kind: heat_exchanger, at: [5, 4.55], name: Precalentador, specs: "60 kW"}
  - {id: R-201, kind: reactor, at: [9.5, 3.6], jacket: true, name: Reactor, specs: "2 m³"}
  - {id: C-201, kind: column, at: [13.5, 3.2], size: [0.9, 4.4], packed: true, name: Lavador}
  - {id: VAP, kind: offpage, at: [5.6, 1.2], label: VAPOR}
lines:
  - {from: P-201.discharge, to: E-201.tube_in, stream: 1}
  - {from: E-201.tube_out, to: R-201.inlet, via: [[3.4, 5.6], [7.2, 5.6], [7.2, 1.6], [9.06, 1.6]], stream: 2}
  - {from: R-201.outlet, to: C-201.feed, stream: 3}
  - {from: VAP, to: E-201.shell_in, kind: utility}
  - {from: VAP.out, to: R-201.jacket_in, kind: utility, via: [[11.2, 1.2], [11.2, 4.68]]}
areas:
  - {label: Unidad 200, from: [0.4, 0.4], to: [15, 6.6]}
streamTable:
  title: Corrientes
  columns: [N.º, "T (°C)", "Caudal (kg/h)"]
  rows:
    - [1, 25, 4000]
    - [2, 90, 4000]
    - [3, 120, 3900]
legend: true
```

Ejemplo: Separador flash

```yaml
type: process
title: Separador flash
page:
  size: A5
  titleBlock: {drawing: PID-300, date: "2026-12-02", drawnBy: dibu, sheet: 1/1}
equipment:
  - {id: V-301, kind: vessel, at: [5, 3], name: Separador, level: 0.4}
  - {id: CV-301, kind: control_valve, at: [1.5, 2.55]}
  - {id: PSV-301, kind: safety_valve, at: [7.5, 0.4]}
  - {id: F-301, kind: filter, at: [9, 5.2]}
instruments:
  - {tag: PIC 301, at: [3, 0.4], location: plc}
  - {tag: LAH 301, at: [8, 2.5], location: interlock}
lines:
  - {from: [0, 2.55], to: CV-301.in}
  - {from: CV-301.out, to: V-301.w@0.27}
  - {from: V-301.vent, to: PSV-301.in, kind: minor}
  - {from: V-301.outlet, to: F-301.in, route: vh}
  - {from: PIC 301, to: CV-301.actuator, kind: software}
  - {from: V-301.e@0.6, to: LAH 301, kind: signal}
```

- Las cañerías (`process`, `minor`, `utility`) llevan flecha al llegar y saltan al cruzar otra cañería; las señales se cruzan sin salto.
- Un extremo sin puerto (`from: T-101`) se apoya en el borde del equipo, hacia el tramo vecino.
- Con la disposición automática, los extremos `[x, y]` de las líneas son puntos fijos: lo que sólo se conecta con uno se ubica a su lado. Para las entradas y salidas de la planta conviene `offpage`, que se ubica solo. Las `areas` con `from`/`to` son fijas; con `members` siguen a sus equipos. En plantas grandes (como la A0 de `generar_complejo.py`) da un punto de partida, no un dibujo terminado.
- Entre piezas ubicadas solas, el ruteo es un poco más cuidadoso: una línea cuyo puerto mira al revés (como la salida de tubos de un `heat_exchanger`, del mismo lado que la entrada) rodea la pieza por debajo de su rótulo en lugar de atravesarla, y dos puertos enfrentados se unen con una Z quebrada a mitad de camino. Con `at`, el recorrido es el de siempre (y se ajusta con `via` y `route`); `route: auto` pide el de las piezas ubicadas solas, y `dibu layout` lo escribe en las líneas que lo usan, para que el dibujo no cambie al escribir los `at`.
- El tipo y el modo de página completa están en el crate `dibu-sheet`, que entra en la CLI y no en `dibu-wasm`.
- Para una planta entera en A0, ver `fixtures/laminas/` y sus generadores `generar_stress.py` (unidades iguales en grilla) y `generar_complejo.py` (siete áreas distintas con rack de servicios).

---

Generado por `docs/manual/generar.py`; no se edita a mano.
