[Manual](../../README.md) › [Estructuras de datos y algoritmos](../README.md) › [Memoria, tipos y recursión](README.md)

# Struct (`struct`)

Con la variante `layout` (por omisión) dibuja los campos de un struct como los ubica gcc en 64
bits: offset, tamaño y relleno de cada uno, y el `sizeof` total. Con `opaque` muestra qué ve
cada archivo de un tipo opaco: el `.h` con el `typedef` y las operaciones, el cliente con un
puntero y el `.c` con los campos. Con `union`, los miembros superpuestos desde el offset 0.

## Qué calcula

- El offset, el relleno y el `sizeof` con los tamaños y alineaciones de gcc en 64 bits (`char` 1, `short` 2, `int` y `float` 4, `long`, `double`, `size_t` y punteros 8, y los `intN_t`).

## Variantes

| `variant` | Qué dibuja |
| :--- | :--- |
| `layout` | Por omisión. La disposición en memoria. |
| `opaque` | Lo que ve cada archivo de un tipo opaco. |
| `union` | Una `union`: cada miembro como una barra desde el offset 0, sobre el lugar que ocupa la union (el mayor de los miembros, redondeado a la alineación más exigente, con el relleno final). Con `tag`, el registro exterior con el discriminante; con `active`, el miembro que elige el ejemplo, con su valor. |

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `struct` | Obligatorio. |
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

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blankValues`, `blankOffsets`, `blankSizes`, `blankPadding`, `blankSizeof`, `blankLayout`, `blankTag`.

## Ejemplos

### Layout LP64 con padding

```yaml
type: struct
title: Layout LP64 con padding
name: struct outer
fields:
  - {name: c, type: char}
  - {name: pos, type: struct punto, size: 8, align: 4}
```

[![Layout LP64 con padding](img/ks_cs_struct_layout.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogc3RydWN0CnRpdGxlOiBMYXlvdXQgTFA2NCBjb24gcGFkZGluZwpuYW1lOiBzdHJ1Y3Qgb3V0ZXIKZmllbGRzOgogIC0ge25hbWU6IGMsIHR5cGU6IGNoYXJ9CiAgLSB7bmFtZTogcG9zLCB0eXBlOiBzdHJ1Y3QgcHVudG8sIHNpemU6IDgsIGFsaWduOiA0fQo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogc3RydWN0CnRpdGxlOiBMYXlvdXQgTFA2NCBjb24gcGFkZGluZwpuYW1lOiBzdHJ1Y3Qgb3V0ZXIKZmllbGRzOgogIC0ge25hbWU6IGMsIHR5cGU6IGNoYXJ9CiAgLSB7bmFtZTogcG9zLCB0eXBlOiBzdHJ1Y3QgcHVudG8sIHNpemU6IDgsIGFsaWduOiA0fQo) para explorarlo y modificarlo.

### TAD opaco en C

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

[![TAD opaco en C](img/ks_cs_struct_opaque.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogc3RydWN0CnRpdGxlOiBUQUQgb3BhY28gZW4gQwp2YXJpYW50OiBvcGFxdWUKbmFtZTogc3RydWN0IHBpbGEKdHlwZWRlZjogcGlsYV90Cm9wZXJhdGlvbnM6IFsidm9pZCBmKHBpbGFfdCBwKSJdCmZpZWxkczogWyJpbnQgKmRhdG9zIiwgInNpemVfdCB0b3BlIl0KaGlkZGVuOiB0cnVlCmlua1NhdmVyOiBmYWxzZQo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogc3RydWN0CnRpdGxlOiBUQUQgb3BhY28gZW4gQwp2YXJpYW50OiBvcGFxdWUKbmFtZTogc3RydWN0IHBpbGEKdHlwZWRlZjogcGlsYV90Cm9wZXJhdGlvbnM6IFsidm9pZCBmKHBpbGFfdCBwKSJdCmZpZWxkczogWyJpbnQgKmRhdG9zIiwgInNpemVfdCB0b3BlIl0KaGlkZGVuOiB0cnVlCmlua1NhdmVyOiBmYWxzZQo) para explorarlo y modificarlo.

### Unión con discriminante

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

[![Unión con discriminante](img/ks_cs_struct_union.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogc3RydWN0CnZhcmlhbnQ6IHVuaW9uCnRpdGxlOiBVbmnDs24gY29uIGRpc2NyaW1pbmFudGUKbmFtZTogdW5pb24gZGF0bwpmaWVsZHM6IFsiY2hhciBjID0gJ0EnIiwgImludCBpID0gNjUiLCAiZG91YmxlIGQiXQphY3RpdmU6IGkKdGFnOiB7b3V0ZXI6IHN0cnVjdCB2YWxvciwgbmFtZTogdGlwbywgdHlwZTogZW51bSB0aXBvLCB2YWx1ZTogRU5URVJPfQpjb21wYXJlU3RydWN0OiB0cnVlCg)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogc3RydWN0CnZhcmlhbnQ6IHVuaW9uCnRpdGxlOiBVbmnDs24gY29uIGRpc2NyaW1pbmFudGUKbmFtZTogdW5pb24gZGF0bwpmaWVsZHM6IFsiY2hhciBjID0gJ0EnIiwgImludCBpID0gNjUiLCAiZG91YmxlIGQiXQphY3RpdmU6IGkKdGFnOiB7b3V0ZXI6IHN0cnVjdCB2YWxvciwgbmFtZTogdGlwbywgdHlwZTogZW51bSB0aXBvLCB2YWx1ZTogRU5URVJPfQpjb21wYXJlU3RydWN0OiB0cnVlCg) para explorarlo y modificarlo.

### union con char e int (para completar)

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

[![union con char e int (para completar)](img/ks_cs_struct_union_blank.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogc3RydWN0CnZhcmlhbnQ6IHVuaW9uCnRpdGxlOiAidW5pb24gY29uIGNoYXIgZSBpbnQgKHBhcmEgY29tcGxldGFyKSIKbmFtZTogdW5pb24gdQpmaWVsZHM6IFsiY2hhciBjIiwgImludCBpIl0KYWN0aXZlOiBjCnRhZzoge291dGVyOiBzdHJ1Y3QgbWFyY2FkbywgbmFtZTogbWFyY2EsIHZhbHVlOiBDQVJBQ1RFUn0KYmxhbmtMYXlvdXQ6IHRydWUKYmxhbmtUYWc6IHRydWUKaW5rU2F2ZXI6IGZhbHNlCg)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogc3RydWN0CnZhcmlhbnQ6IHVuaW9uCnRpdGxlOiAidW5pb24gY29uIGNoYXIgZSBpbnQgKHBhcmEgY29tcGxldGFyKSIKbmFtZTogdW5pb24gdQpmaWVsZHM6IFsiY2hhciBjIiwgImludCBpIl0KYWN0aXZlOiBjCnRhZzoge291dGVyOiBzdHJ1Y3QgbWFyY2FkbywgbmFtZTogbWFyY2EsIHZhbHVlOiBDQVJBQ1RFUn0KYmxhbmtMYXlvdXQ6IHRydWUKYmxhbmtUYWc6IHRydWUKaW5rU2F2ZXI6IGZhbHNlCg) para explorarlo y modificarlo.

### Partícula en un arreglo de structs (AoS)

```yaml
type: struct
title: "Partícula en un arreglo de structs (AoS)"
name: struct particula
fields: ["float x", "float y", "float z", "float m"]
summary: ["Recorrer sólo x lee 4 de cada 16 bytes", "el resto de la línea de caché se desperdicia"]
```

[![Partícula en un arreglo de structs (AoS)](img/ks_cs_struct_resumen.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogc3RydWN0CnRpdGxlOiAiUGFydMOtY3VsYSBlbiB1biBhcnJlZ2xvIGRlIHN0cnVjdHMgKEFvUykiCm5hbWU6IHN0cnVjdCBwYXJ0aWN1bGEKZmllbGRzOiBbImZsb2F0IHgiLCAiZmxvYXQgeSIsICJmbG9hdCB6IiwgImZsb2F0IG0iXQpzdW1tYXJ5OiBbIlJlY29ycmVyIHPDs2xvIHggbGVlIDQgZGUgY2FkYSAxNiBieXRlcyIsICJlbCByZXN0byBkZSBsYSBsw61uZWEgZGUgY2FjaMOpIHNlIGRlc3BlcmRpY2lhIl0K)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogc3RydWN0CnRpdGxlOiAiUGFydMOtY3VsYSBlbiB1biBhcnJlZ2xvIGRlIHN0cnVjdHMgKEFvUykiCm5hbWU6IHN0cnVjdCBwYXJ0aWN1bGEKZmllbGRzOiBbImZsb2F0IHgiLCAiZmxvYXQgeSIsICJmbG9hdCB6IiwgImZsb2F0IG0iXQpzdW1tYXJ5OiBbIlJlY29ycmVyIHPDs2xvIHggbGVlIDQgZGUgY2FkYSAxNiBieXRlcyIsICJlbCByZXN0byBkZSBsYSBsw61uZWEgZGUgY2FjaMOpIHNlIGRlc3BlcmRpY2lhIl0K) para explorarlo y modificarlo.

### Bit-fields en C (8 bits)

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

[![Bit-fields en C (8 bits)](img/ks_cs_struct_bitfield.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogc3RydWN0CnZhcmlhbnQ6IGJpdGZpZWxkCnRpdGxlOiAiQml0LWZpZWxkcyBlbiBDICg4IGJpdHMpIgpuYW1lOiAic3RydWN0IHBlcm1pc29zIgp1bml0Qml0czogOApmaWVsZHM6CiAgLSB7IG5hbWU6IHIsIGJpdHM6IDEgfQogIC0geyBuYW1lOiB3LCBiaXRzOiAxIH0KICAtIHsgbmFtZTogeCwgYml0czogMSB9CiAgLSB7IG5hbWU6IG1vZGUsIGJpdHM6IDMgfQo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogc3RydWN0CnZhcmlhbnQ6IGJpdGZpZWxkCnRpdGxlOiAiQml0LWZpZWxkcyBlbiBDICg4IGJpdHMpIgpuYW1lOiAic3RydWN0IHBlcm1pc29zIgp1bml0Qml0czogOApmaWVsZHM6CiAgLSB7IG5hbWU6IHIsIGJpdHM6IDEgfQogIC0geyBuYW1lOiB3LCBiaXRzOiAxIH0KICAtIHsgbmFtZTogeCwgYml0czogMSB9CiAgLSB7IG5hbWU6IG1vZGUsIGJpdHM6IDMgfQo) para explorarlo y modificarlo.

## Ver también

[`call_stack`](call_stack.md), [`call_tree`](call_tree.md), [`scopes`](scopes.md), [`byte_layout`](byte_layout.md), [`object_heap`](object_heap.md), [`adt`](adt.md)
