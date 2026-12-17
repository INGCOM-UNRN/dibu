[Manual](../../README.md) › [Estructuras de datos y algoritmos](../README.md) › [Árboles y tablas](README.md)

# Tabla de hash (`hash_table`)

Inserta las claves en una tabla de `size` cubetas con h(k) = k mod m y dibuja la tabla
resultante junto al registro de cada inserción: su hash, la secuencia de sondeos y la
posición final. Las colisiones se resuelven por encadenamiento o con sondeo lineal,
cuadrático o doble hashing.

## Qué calcula

- El hash de cada clave (los textos, por la suma de sus caracteres o el polinomio de base 31).
- La secuencia de sondeos y la posición final, o «sin lugar» si la tabla está llena.
- El factor de carga α y la cantidad de inserciones con colisión.

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `hash_table` | Obligatorio. |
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

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blank`.

## Ejemplos

### Hashing con sondeo lineal

```yaml
type: hash_table
title: Hashing con sondeo lineal
size: 11
keys: [22, 1, 13, 11, 24, 33, 18, 42, 31]
collision: linear
```

[![Hashing con sondeo lineal](img/ks_alg_hash_lineal.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogaGFzaF90YWJsZQp0aXRsZTogSGFzaGluZyBjb24gc29uZGVvIGxpbmVhbApzaXplOiAxMQprZXlzOiBbMjIsIDEsIDEzLCAxMSwgMjQsIDMzLCAxOCwgNDIsIDMxXQpjb2xsaXNpb246IGxpbmVhcgo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogaGFzaF90YWJsZQp0aXRsZTogSGFzaGluZyBjb24gc29uZGVvIGxpbmVhbApzaXplOiAxMQprZXlzOiBbMjIsIDEsIDEzLCAxMSwgMjQsIDMzLCAxOCwgNDIsIDMxXQpjb2xsaXNpb246IGxpbmVhcgo) para explorarlo y modificarlo.

### Hashing con encadenamiento

```yaml
type: hash_table
title: Hashing con encadenamiento
size: 7
keys: [50, 700, 76, 85, 92, 73, 101]
collision: chaining
```

[![Hashing con encadenamiento](img/ks_alg_hash_encadenado.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogaGFzaF90YWJsZQp0aXRsZTogSGFzaGluZyBjb24gZW5jYWRlbmFtaWVudG8Kc2l6ZTogNwprZXlzOiBbNTAsIDcwMCwgNzYsIDg1LCA5MiwgNzMsIDEwMV0KY29sbGlzaW9uOiBjaGFpbmluZwo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogaGFzaF90YWJsZQp0aXRsZTogSGFzaGluZyBjb24gZW5jYWRlbmFtaWVudG8Kc2l6ZTogNwprZXlzOiBbNTAsIDcwMCwgNzYsIDg1LCA5MiwgNzMsIDEwMV0KY29sbGlzaW9uOiBjaGFpbmluZwo) para explorarlo y modificarlo.

### HashMap de Java: hashCode, buckets y equals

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

[![HashMap de Java: hashCode, buckets y equals](img/ks_comp_hash_table_java_hashmap.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogaGFzaF90YWJsZQp2YXJpYW50OiBqYXZhX2hhc2htYXAKdGl0bGU6ICJIYXNoTWFwIGRlIEphdmE6IGhhc2hDb2RlLCBidWNrZXRzIHkgZXF1YWxzIgpjYXBhY2l0eTogOAp0cmVlaWZ5VGhyZXNob2xkOiA4CmVudHJpZXM6CiAgLSB7IGtleTogIkFuYSIsIHZhbHVlOiAiMTAiIH0KICAtIHsga2V5OiAiTHVpcyIsIHZhbHVlOiAiMjAiIH0KICAtIHsga2V5OiAiRXZhIiwgdmFsdWU6ICIzMCIgfQo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogaGFzaF90YWJsZQp2YXJpYW50OiBqYXZhX2hhc2htYXAKdGl0bGU6ICJIYXNoTWFwIGRlIEphdmE6IGhhc2hDb2RlLCBidWNrZXRzIHkgZXF1YWxzIgpjYXBhY2l0eTogOAp0cmVlaWZ5VGhyZXNob2xkOiA4CmVudHJpZXM6CiAgLSB7IGtleTogIkFuYSIsIHZhbHVlOiAiMTAiIH0KICAtIHsga2V5OiAiTHVpcyIsIHZhbHVlOiAiMjAiIH0KICAtIHsga2V5OiAiRXZhIiwgdmFsdWU6ICIzMCIgfQo) para explorarlo y modificarlo.

## Ver también

[`tree`](tree.md), [`heap`](heap.md), [`avl`](avl.md), [`bplus_tree`](bplus_tree.md)
