# Changelog

Todos los cambios notables de este proyecto se documentan en este archivo.
Formato basado en [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/);
versiones según la política uniforme `<año-release.minor>` (`AAAA-L.M`).

## [Sin publicar]

### Agregado

- **page**: modo de página completa para cualquier tipo: hojas A0 a A6 (A4 por omisión), apaisadas o verticales, con marco, zonas de referencia, marcas de centrado, cajetín (ISO 7200), tabla de revisiones y notas. El SVG tiene el tamaño físico de la hoja. Sólo en la CLI: no se compila para `dibu-wasm`
- **process**: diagrama de proceso industrial (P&ID / PFD) para la hoja entera: 27 equipos de ISO 10628, instrumentos de ISA-5.1, puertos con nombre, ruteo ortogonal, saltos en los cruces de cañerías, números de línea y de corriente, áreas, banda de equipos, tabla de corrientes y leyenda. Con `page`, la grilla llena el área de dibujo
- **fixtures/laminas**: láminas A4, A3, A4 vertical y un stress test A0 de 16 unidades (`generar_stress.py`)
- **fixtures/laminas**: stress test A0 con layout complejo: un complejo químico de siete áreas con rack de servicios (`generar_complejo.py`)
- **process**: disposición automática: el `at` de equipos e instrumentos es opcional; lo que no lo tiene se ubica por capas en la dirección del flujo, con las cañerías rectas, y los instrumentos al lado de lo que miden. Las posiciones dadas se respetan. `dibu_core::disposicion` tiene el algoritmo y `proceso::disponer` devuelve las posiciones (`fixtures/laminas/auto_control_nivel.yaml`)
- **instrumentation**: disposición automática, como en `process`: el `at` de equipos e instrumentos es opcional (también en la web) y `dibu layout` lo escribe
- **process**: `areas` con `members`: el rectángulo envuelve a esos equipos e instrumentos, y la disposición automática acomoda cada área como un bloque propio
- **process**: ruteo entre piezas ubicadas solas: una línea cuyo puerto mira al revés (la salida de tubos de un `heat_exchanger`) rodea la pieza por debajo de su rótulo, y dos puertos enfrentados se unen con una Z. Lo que tiene `at` se dibuja igual que antes
- **process**, **instrumentation**: en la disposición automática, los extremos `[x, y]` de las líneas anclan lo que sólo se conecta con ellos
- **cli**: `dibu layout` escribe en el archivo de origen (`.yaml`, `.json` o los bloques de un `.md`) las posiciones que elige la disposición automática; sólo inserta o reemplaza `at`, sin tocar comentarios ni formato. `--write`, `--reset`, `--check` y `-` (stdin a stdout)
- **molecule**: disposición automática (también en la web): un átomo sin `at` ni `from` se ubica según sus enlaces (cadenas en zigzag a 120°, lineales en un triple, sustituyentes en el hueco más libre), un `from` sin `angle` elige el ángulo, y un anillo sin `center` (salvo el primero) se arma como polígono regular al lado de lo que lo toca, o del otro lado del enlace que comparte con otro anillo (dos ids en común). Los ciclos que forman los `bonds` también se dibujan como polígonos. Lo que tiene posición se dibuja igual que antes
- **molecule**: `rings[].clockwise`, los vértices en sentido horario
- **process**: `route: auto`, el ruteo de las piezas ubicadas solas (rodeo y Z) en una línea con `at`; `dibu layout` lo escribe (y `route: vh` en `instrumentation`) en las líneas cuyo recorrido cambiaría al escribir los `at`, así el archivo escrito se dibuja igual
- **process**: disposición automática más cuidadosa: los extremos `[x, y]` de las cañerías anclan su cadena (antes quedaba suelta arriba a la izquierda); lo que no tiene nada fijo va debajo de los instrumentos con `at`; un conector `offpage` se mide con su texto; entre piezas ubicadas solas, una línea que atravesaría otra pieza prueba la otra L y una U por debajo o por encima (el reciclo pasa por debajo de la planta), y la leyenda va debajo de la línea más baja. Lo que tiene `at` se dibuja igual que antes
- **process**: en la disposición automática, los escalones chicos de una cadena se enderezan y el desnivel queda en un solo escalón contra lo fijo; las líneas con una punta automática no rozan otras piezas (dejan 2 px) ni se enciman sobre líneas ya dibujadas, y la U de un reciclo corre sus patas hacia afuera si chocan con algo
- **molecule**: una cadena de átomos sin posición entre dos átomos ubicados va de uno al otro en zigzag, con enlaces de largo 1 (derecha si no alcanza)
- **fixtures/disposicion**: fixtures de la disposición automática, sin posiciones y con posiciones parciales, para `process`, `instrumentation` y `molecule`, validados por `crates/dibu-cli/tests/disposicion.rs` (sin superposiciones, lo dado se respeta, los enlaces miden 1, `dibu layout --write` no cambia el dibujo)
- **cli**: `dibu layout` en `molecule`: escribe `from` y `angle` desde un vecino anterior (o `at`), el `angle` de los `from` sin ángulo y el `center` y `start` de los anillos
- **core**: composición (`defaults`, `defs`, `$ref`, `extends`, `fromModel`), hash canónico e integridad cruzada (`792bf6b`)
- **proyectores**: proyectores `fromModel` en `dibu-control`, `dibu-sheet` y `dibu-comp` (`e121d88`)
- **cli, wasm**: comandos `dibu expand`, `imports`, `--check-coverage`, `sync-md` con `defs` y `dibu_wasm::expand` (`e23d12c`)
- **core, control, sheet**: `Lienzo::t_halo` con borde de color de fondo para textos sobre figuras (`2221280`)
- **wasm**: partición de `dibu-wasm` por features de familia (`dibu_core` + shards), router JS multi-shard, `build_wasm_shards` y test de paridad (`5db608a`, `30a4cda`, `1447994`)
- **wasm**: los errores de `render_md` y `render` indican el bloque que falla (`c725535`)
- **core, sheet, control**: validaciones anidadas en `esquema.rs` y símbolos ISO 10628 compartidos (`f519ca9`)
- **core, cli, manual**: puertos `process` en Rust, `dibu validate` y `validar.py` reducido (`66630e6`)
- **pdf**: `Shading` axial/radial multi-stop y `ClipPath` anidado en exportación PDF (`d81259f`)
- **cs**: diagramas de flujo (`flowchart`) con lados de `return`, resaltado (`highlight`), `try` resaltado, `propagate` con `raise` en Blockly, `side` en `break`/`continue` con carriles a la izquierda, estilo `blockly` con bordes, `start`/`end` como bloques y modo `monochrome` (`e665aba`, `620e435`, `ed39ae6`, `e5503f8`, `a5eaccd`)
- **cs**: diferenciación de lazos `for` y `while` en `flowchart`: hexágono de preparación (`para cada … en …`, salidas `siguiente`/`terminó`) en clásico y `for … in …:` en `style: blockly` (`85d2863`)
- **math**: diagrama `number_line` para rectas numéricas con notación de intervalos, semirrectas, puntos, filas apiladas y resaltes personalizables (`4fecfb0`)
- **fixtures**: planta industrial compleja `PTCG-400` (`bf17b6d`), fixtures de fase 11 (`8ed80c6`, `357e7b7`) y fixtures de `number_line` (`7c3d42f`)

### Cambiado

- **molecule**: un átomo sin `at` ni `from` (salvo el primero) ya no es un error, y un `from` sin `angle` ya no va a 0°: los ubica la disposición automática
- **workspace**: eliminación de `unwrap()` en producción y habilitación global de `clippy::unwrap_used` (`71eb28a`, `0c619ea`)
- **core, wasm**: feature `disposicion` y poda de exports del coordinador en shards (`cf09c4d`)
- **cli, sheet, cs, chem**: partición de funciones grandes y organización de `comandos.rs` (`1a97413`)
- **workspace**: `Tipografia::ancho_texto` en 42 medidores puros (`9d4167b`)
- **core, cli**: fachada `lib.rs`, código de salida estricto y `enum` con namespaces en JSON Schema (`ee8e1da`)

### Corregido

- **ci, deps**: retiro de `ignores` de `cargo audit` tras eliminar `unsafe-libyaml`, `ttf-parser` y `rustybuzz`, y actualización de `serde_json >= 1.0.157` (`9dbb9c8`, `966e55e`)

### Documentación

- **manual**: actualización del manual y esquemas para `style`, `highlight`, `side`, `monochrome`, `propagate`, `for` en `flowchart` y el nuevo diagrama `number_line` (`4db1cea`, `ee66d7b`, `dfc6315`, `b9791fe`, `2fcf5ba`)
- **roadmap**: cierre de fases 5, 6, 7, 8, 9, 10, 11 y 12 (`7f6ad67`, `31505f0`, `9a276cb`, `d43f2a6`, `a8252bf`, `b566748`, `ad7a3b3`, `c6ebc61`)

### Mantenimiento

- **ci, wasm**: verificación de `dibu_core.wasm` sin imports (< 160 KB gzip), validación multi-shard y publicación de `dibu.schema.json` y `dibu-schemas.tar.gz` en releases (`4d2a133`, `72a0501`, `320cca8`)
- **test**: cobertura homogénea en `plot`, `math`, `comp`, `cli`, cuotas anti-DoS y 11.000 casos property-based (`b566748`, `38a8081`)
- **fixtures**: limpieza de SVGs generados en `fixtures/kitchen_sink/diagramas` (`95070a5`)

## [2027-A.0] - 2026-12-02

Primera versión con registro de cambios; lo anterior está en el historial de git.

### Agregado

- **matrix**: variante mapping, de la vista lógica al arreglo plano (`38b1fa4`)
- **call_tree**: arreglos en los nodos y layout split_merge para divide y vencerás (`411dcc6`)
- **object_heap**: dirección de las variables de los marcos en C (`0953373`)
- **array**: struct descriptor con header y vuelta circular (`d69d1ba`)
- **scopes**: note y state por nombre, y ámbitos sin código (`4653d8b`)
- **struct**: líneas de resumen al pie con summary en struct y byte_layout (`e2b1374`)
- **cli**: reconocer los fences ```dibu en sync-md (`9ee5078`)
- **core**: valores en blanco con !blank X o X.blank en todos los tipos (`bfd96da`)
- **control**: varias entradas y perturbaciones en block_diagram (`176374e`)
- **cs**: tipo scopes para ámbitos y visibilidad, como en Python Tutor (`0fab3a5`)
- **cs**: tipo byte_layout para campos binarios y filas de BMP (`88e3a31`)
- **cs**: variante union de struct (`3d018e7`)
- **cs**: límites y cadenas de C en array, cola por cantidad y matriz de un bloque (`969dced`)
- **cs**: variante c de object_heap (`ca35584`)
- **cs**: saltos y try en flowchart, y variante program de trace_table (`76e737a`)
- **cs**: variante python de object_heap (`b2268c2`)
- **cs**: variante python_sequence de array (`6f96e87`)
- **cs**: tipo object_heap para el stack y el heap de Java (`1af12b7`)
- **cs**: paso doWhile en flowchart (`d900c9e`)
- **cs**: variante java de matrix (`bc9fb7a`)
- **manual**: guía de la sintaxis para agentes de IA (`8d230a8`)
- **wasm**: reexportar Theme desde dibu-wasm (`179fd72`)
- **wasm**: crate dibu-wasm con el motor para WebAssembly (`9edae2b`)
- **core**: dimensionar el texto según la tipografía del theme (`0f4c5e8`)
- **cli**: elegir el theme con --theme, DIBU_THEME o por ítem en batch (`e719999`)
- **core**: agregar themes con presets, herencia y tipografía (`8450ab4`)
- **kitchen-sink**: incluir los 26 tipos de dibu-comp y dibu-math (`3dd3992`)
- **cli**: registrar las familias comp y math (`af7b448`)
- **math**: agregar diagramas de señales, probabilidad y circuitos (`fbd9f83`)
- **comp**: agregar diagramas de ingeniería en computación (`7fd5b30`)
- **kitchen-sink**: agregar catálogo de 44 tipos, stress test comparativo y reporte (`e76be9b`)
- **chem**: portar motor químico y 21 tipos de diagramas de química (`e206981`)
- **cs**: portá los 14 diagramas CS, arreglá sync-md y agregá paridad (`e90d2b3`)
- **control**: implementar motor matemático y 9 diagramas de control de procesos (`d5fc29a`)
- **core,plot,cli**: implementar núcleo SVG, ejes cartesianos y CLI con batch y sync-md (`aca63a1`)

### Cambiado

- **control**: validar sign de block_diagram con un match (`e93f570`)

### Corregido

- **object_heap**: entrar por arriba a un puntero del stack del que sale otra flecha (`20d3986`)
- **manual**: enlaces al editor sin comprimir, iguales en cualquier máquina (`7b98f49`)
- **manual**: reescribir los enlaces de la guía para agentes (`92a2680`)
- **fixtures**: quitar el blank sin efecto del block_diagram en cascada (`28af380`)
- **manual**: mostrar como texto un punto de «Qué calcula» de ieee754 (`d1b83da`)
- **ci**: generar el index.html de cada carpeta del manual (`31643b2`)
- **docs**: versionar las imágenes del manual (`a81c775`)
- **ci**: pruebas en Windows, diff del manual y aviso de unsafe-libyaml (`9bebc0b`)
- **hardening**: endurecer validación XML, límites geométricos y cotas DoS (Tier 5) (`8ea3cef`)
- **control**: evitar panics en grafcet sin ramas y delay extremo en time_response (`72c7d63`)

### Documentación

- **manual**: variante mapping de matrix (`540dfc4`)
- **manual**: summary, notas de scopes, header de array, direcciones y split_merge (`74ad3a0`)
- **manual**: documentar los fences ```dibu en Markdown y sync-md (`3c131ab`)
- **manual**: documentar scopes (`2e1b7e8`)
- **manual**: documentar los diagramas de C (`8630d3c`)
- mover propuestas de diagramas a docs/ y agregar c.md (`03cb472`)
- agregar propuestas de diagramas para Java y Python (`472f215`)
- **manual**: enlazar el editor web como playground y desde cada ejemplo (`ee7e045`)
- **manual**: documentar los diagramas de Python (`022af07`)
- **manual**: documentar object_heap, matrix java y doWhile (`7bc09ef`)
- **manual**: generar el manual de los 70 tipos (`6bfb6bb`)
- **manual**: datos y generador del manual por tipo de diagrama (`5a4d59e`)
- documentar los themes (`91dd4ba`)
- documentar los tipos de dibu-comp y dibu-math (`0b7c3b2`)
- **kitchen-sink**: actualizar STRESS_REPORT.md tras hardening Tier 5 (`90466f7`)

### Mantenimiento

- **git**: ignorar artefactos de Python y registrar uv.lock (`51d6f2e`)
- **fixtures**: matriz mapping en el kitchen sink de Markdown (`a29b60d`)
- **fixtures**: regenerar el SVG de scopes del kitchen sink con sync-md (`bc81c9d`)
- **cli**: cubrir los fences ```dibu de sync-md (`4db2e9f`)
- **control**: valores imposibles en los nueve diagramas de control (`f3b76ab`)
- **lint**: activar clippy::missing_safety_doc en todos los crates (`24f1ede`)
- **manual**: comprobar sólo los enlaces relativos a .md (`4e62d0a`)
- **manual**: mostrar los enlaces a .md que no se convirtieron (`1d37d2e`)
- publicar el manual en GitHub Pages (`4c70475`)
- verificar que el manual esté al día y enlazarlo desde el README (`d0a9944`)
- **stress**: limitar la paridad con alucarD a los tipos portados (`f0cf605`)
- reportar fmt y clippy como avisos sin marcar el job como fallido (`6652c6b`)
- agregar CI, releases binarios multiplataforma y tareas de mantenimiento (`8192a00`)
- **packaging**: configurar maturin con bindings = bin para instalar dibu vía uv (`32d8ccc`)
- **e2e**: agregá la suite opaque-box de 4 tiers (605 casos) con TEST_INFRA.md y TEST_READY.md (`20f4d8a`)
- inicializar workspace Cargo y fixtures de referencia (`6829ca4`)
