[Manual](README.md)

# Línea de comandos

```bash
dibu list-types                         # los tipos compilados en este binario
dibu list-themes                        # los presets de theme
dibu render examen.yaml -o salida/      # un SVG por bloque: <id>.svg o <archivo>_<n>.svg
dibu render examen.yaml --color         # theme color
dibu render examen.yaml --theme dark    # o --theme mi-tema.yaml
dibu sync-md apuntes/                   # los bloques ```dibu/```estructura de los .md como SVG versionados
dibu sync-md --verificar apuntes/       # falla si hay SVG faltantes, desactualizados o sobrantes
dibu batch < pedidos.jsonl              # un proceso para muchos diagramas
dibu layout planta.yaml                 # muestra las posiciones que elegiría para los `at` que faltan
dibu layout --write planta.yaml apuntes/  # las escribe en el archivo (también en los .md)
```

## `batch`

Cada línea de la entrada es un JSON `{"id": "...", "block": {...}}`, con `tinta` (`true` o `false`)
y `theme` (preset u objeto) opcionales; cada línea de la salida es `{"id", "svg"}` o
`{"id", "error"}`. Así un programa (alucarD, un generador de exámenes) dibuja cientos de diagramas
con un solo proceso.

```bash
echo '{"id":"a","block":{"type":"array","values":[1,2,3]}}' | dibu batch
```

## `layout`

En un diagrama `process` o `instrumentation`, los equipos e instrumentos sin `at` se ubican
solos al dibujar; en un `molecule`, los átomos sin `at` ni `from` (o sin `angle`) y los anillos
sin `center`.
`dibu layout` escribe esas posiciones en el archivo de origen, para tener una primera
disposición y retocarla a mano:

```bash
dibu layout planta.yaml            # muestra qué `at` escribiría (archivo:línea: id at: [x, y])
dibu layout --write planta.yaml    # los escribe
dibu layout --reset --write planta.yaml   # recalcula también los que ya están
dibu layout --check apuntes/       # termina con 1 si falta escribir alguno (para CI)
dibu layout - < planta.yaml        # lee de stdin y escribe el resultado en stdout
```

Acepta archivos `.yaml`, `.yml`, `.json` y `.md` (los bloques ```` ```dibu ````), y carpetas, que
recorre. Sólo inserta o reemplaza `at: [x, y]` en cada elemento (después de `kind`, o de `tag` en
un instrumento): los comentarios, el orden, las comillas y el estilo quedan como estaban. Las
posiciones que ya están se respetan y lo nuevo se acomoda alrededor; así se pueden fijar algunos
equipos a mano, borrar el `at` de los vecinos y volver a correrlo. Para que el archivo escrito se
dibuje igual, también fija el recorrido de las líneas que se ruteaban distinto por ser
automáticas: `route: auto` en `process` (rodeo y Z) y `route: vh` en `instrumentation` (la
esquina que cruza menos piezas).

En un `molecule` escribe `from` y `angle` desde un vecino que esté antes en la lista (o `at`, si
no hay), así al mover un átomo lo siguen los que cuelgan de él; en un `from` sin `angle`, sólo el
`angle`; y en un anillo sin `center`, `center` y `start` (y `clockwise`, si hace falta). Con
`--reset` recalcula también los `angle` y los centros que ya están; los `at` quedan.

## Familias

El binario trae todas las familias. Para uno más chico se compila sólo lo necesario:

```bash
cargo build --release -p dibu-cli --no-default-features --features cs,comp
```

Familias: `cs` (estructuras), `control`, `chem` (química), `comp` (computación, que también trae
heap, hash, AVL, B+, programación dinámica, Dijkstra y Turing) y `math` (señales, probabilidad y
circuitos).

## Editor web

[dibu-web](https://ingcom-unrn.github.io/dibu-web/) tiene los mismos tipos en el navegador, con
vista previa en vivo, autocompletado de campos y un editor visual: sirve de playground para
probar un bloque antes de llevarlo a un apunte o a un banco. «Compartir» copia un enlace con el
diagrama en la URL (`#z=…` o `#t=…`), que lo abre tal cual; así enlaza el manual cada uno de sus ejemplos.
