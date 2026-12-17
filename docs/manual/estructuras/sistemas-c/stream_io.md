[Manual](../../README.md) › [Estructuras de datos y algoritmos](../README.md) › [Sistemas, memoria y concurrencia en C](README.md)

# Flujos estándar y cursor FILE * (`stream_io`)

Con `variant: std_streams`, muestra los canales `0: stdin`, `1: stdout` y `2: stderr` de un
proceso y sus redirecciones. Con `variant: file_cursor`, dibuja el buffer opcional, los
registros/bytes en disco con offsets, el cursor actual y las anclas `SEEK_SET`, `SEEK_CUR` y
`SEEK_END`.

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `stream_io` | Obligatorio. |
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

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blank`.

## Ejemplos

### Posicionamiento aleatorio con fseek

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

[![Posicionamiento aleatorio con fseek](img/ks_cs_stream_io_fseek.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogc3RyZWFtX2lvCnRpdGxlOiAiUG9zaWNpb25hbWllbnRvIGFsZWF0b3JpbyBjb24gZnNlZWsiCnZhcmlhbnQ6IGZpbGVfY3Vyc29yCmZpbGU6ICJyZWdpc3Ryb3MuYmluIgpyZWNvcmRzOiBbInJlZ1swXSIsICJyZWdbMV0iLCAicmVnWzJdIiwgInJlZ1szXSJdCnJlY29yZFNpemU6IDE2CmN1cnNvcjogMgphbmNob3JzOgogIC0geyBraW5kOiBTRUVLX1NFVCwgaW5kZXg6IDAgfQogIC0geyBraW5kOiBTRUVLX0NVUiwgaW5kZXg6IDIsIGxhYmVsOiAiZnRlbGwoKSA9IDMyIiB9CiAgLSB7IGtpbmQ6IFNFRUtfRU5ELCBpbmRleDogNCB9Cg)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogc3RyZWFtX2lvCnRpdGxlOiAiUG9zaWNpb25hbWllbnRvIGFsZWF0b3JpbyBjb24gZnNlZWsiCnZhcmlhbnQ6IGZpbGVfY3Vyc29yCmZpbGU6ICJyZWdpc3Ryb3MuYmluIgpyZWNvcmRzOiBbInJlZ1swXSIsICJyZWdbMV0iLCAicmVnWzJdIiwgInJlZ1szXSJdCnJlY29yZFNpemU6IDE2CmN1cnNvcjogMgphbmNob3JzOgogIC0geyBraW5kOiBTRUVLX1NFVCwgaW5kZXg6IDAgfQogIC0geyBraW5kOiBTRUVLX0NVUiwgaW5kZXg6IDIsIGxhYmVsOiAiZnRlbGwoKSA9IDMyIiB9CiAgLSB7IGtpbmQ6IFNFRUtfRU5ELCBpbmRleDogNCB9Cg) para explorarlo y modificarlo.

## Ver también

[`memory_map`](memory_map.md), [`heap_allocator`](heap_allocator.md), [`bitwise_op`](bitwise_op.md), [`contract_box`](contract_box.md), [`concurrency_timeline`](concurrency_timeline.md)
