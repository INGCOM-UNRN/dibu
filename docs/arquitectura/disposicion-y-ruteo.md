# Disposición Automática, Ruteo Ortogonal y Diagramas Industriales

[← Volver al índice de arquitectura](README.md)

## 1. Motor de disposición automática (`crates/dibu-core/src/disposicion.rs`)

Los diagramas topológicos (`process`, `instrumentation`, y la variante molecular de `molecule`) permiten omitir coordenadas `at` en todos o algunos elementos. `dibu_core::disposicion` provee un motor determinístico de ubicación en unidades de grilla diseñado específicamente para diagramas de flujo de proceso e instrumentación.

### Modelo de entrada

- **`Nodo`**: `id`, `clase` (`Equipo` o `Instrumento`), `tam: (f64, f64)`, `grupo: Option<usize>` (área por `members`), `at: Option<Punto>` (posición fija si el autor la dio).
- **`Arista`**: `a`, `b`, `tipo` (flujo de proceso principal/secundario vs señal de control) y dirección de puertos de salida/entrada.

### Fases del algoritmo

```mermaid
flowchart TD
    S0["1. Separación de clases"] --> S1["Equipos principales vs Satélites\n(instrumentos y nodos ancla)"]
    S1 --> S2{"¿Hay áreas (grupos)\ny sin equipos fijos?"}
    S2 -- Sí --> S3["2a. por_bloques:\n- Cada área se acomoda aislada por capas\n- Macro-grafo de bloques por capas\n- Separación SEP_BLOQUES (3.2) y SEP_BLOQUES_Y (4.6)"]
    S2 -- No --> S4["2b. Componentes conexos:\n- Capas topológicas de izquierda a derecha\n- Respeta equipos fijos\n- Apila componentes libres debajo"]
    S3 --> S5["3. Ubicación de satélites:\n- Instrumentos sobre/bajo el equipo conectado\n- Resolución de colisiones locales"]
    S4 --> S5
```

- **Estabilidad ante posiciones parciales**: cuando el autor fija `at` en un subconjunto de equipos o instrumentos, esos nodos actúan como anclas inamovibles y el algoritmo ubica el resto a su alrededor sin pisarlos.
- **Separación de áreas**: en `process`, `cajas_de_areas` calcula los envolventes de `areas[].members` reservando margen lateral (`0.65` u) y margen superior explícito (`1.25` u cuando hay rótulo) para evitar encimado entre títulos de áreas adyacentes y equipos.

---

## 2. Ruteo ortogonal y saltos (`crates/dibu-sheet/src/proceso.rs`)

### Sistema de puertos

Cada equipo expone:
1. **Alias semánticos por `kind`** (por ejemplo `pump`: `suction`, `discharge`; `column`: `overhead`, `bottoms`, `feed`, `reflux`, `reboil`, `side_draw`; `separator_3phase`: `inlet`, `gas_out`, `oil_out`, `water_out`; `reboiler`: `inlet`, `vapor_out`, `bottoms`, `utility_in`, `utility_out`; `cooling_tower`: `inlet`, `outlet`, `makeup`, `blowdown`).
2. **Puertos cardinales paramétricos**: `n`, `s`, `e`, `w` (y alias `top`, `bottom`, `right`, `left`, `o`), opcionalmente con fracción `@0.0..1.0` (ej. `n@0.25`).

### Selección de ruta sin atravesar piezas

Para cada línea (`from` → `to`) sin puntos intermedios `via`:
1. Se extiende un tramo corto de salida en la dirección `Dir` de cada puerto.
2. Se evalúa la ruta candidata por defecto (`hv` o `vh` según la orientación de los puertos).
3. Si alguna punta fue ubicada automáticamente y la ruta cruza un obstáculo (`Caja` de otro equipo/instrumento más su rótulo inferior), se prueban la alternativa ortogonal inversa y dos rodeos en **U** (por encima y por debajo de las cajas intermedias), eligiendo la de menor costo en `Entorno::costo`.
4. **Saltos de cruce (`trazado_con_saltos`)**: para cañerías (`process`, `minor`, `utility`) con `hops: true`, cada segmento horizontal o vertical detecta intersecciones ortogonales con segmentos ya dibujados y reemplaza el cruce por un arco SVG (`A 4.5 4.5 0 0 <barrido>`).
5. **Resguardo de rombos de corriente**: si una línea con `stream` conecta un `offpage`/`offpage_in`/`offpage_out`, el rombo se desplaza al menos `0.8 * g` desde el borde del conector para no solapar el texto del pentágono.

---

## 3. Materialización de coordenadas (`dibu layout`)

`crates/dibu-cli/src/layout.rs` expone el subcomando `dibu layout [--write] [--reset] [--check]`:

- Ejecuta el mismo motor `disponer` de `process`, `instrumentation` y `molecule`.
- Parsea el YAML original con `saphyr-parser` para ubicar las líneas/columnas exactas de cada elemento de `equipment`, `instruments` o `atoms` e insertar o reemplazar `at: [x, y]` preservando comentarios, sangría y formato del documento (incluidos bloques ```` ```dibu ```` dentro de archivos Markdown).
- Recomendación operativa: en PFDs complejos con más de 2 áreas por `members`, reciclos múltiples o `banner` + `streamTable`, conviene correr `dibu layout --write` y ajustar manualmente las coordenadas `at` resultantes.

---

## 4. Diseño de los diagramas industriales extendidos

Además de `process` (ISO 10628 / ISA-5.1 en `dibu-sheet`), `dibu-control` implementa tres tipos especializados que funcionan tanto standalone como dentro de `page: A4/A3` y en `dibu-wasm`:

| Tipo | Módulo | Norma / Uso | Diseño de layout |
| :--- | :--- | :--- | :--- |
| `cause_effect` | `crates/dibu-control/src/cause_effect.rs` | IEC 61511 (ESD / F&G) | Columnas dinámicas de causas a la izquierda (`tag`, `description`, `voting`, `sil`) + encabezados de efectos rotados a `-45°` en paralelogramos + grilla de intersecciones (`X`, `T`, `A`) con soporte `blank`. |
| `loop_diagram` | `crates/dibu-control/src/loop_diagram.rs` | ISA-5.4 (lazos de control) | Columnas verticales por zona física (`field`, `junction_box`, `marshalling`, `dcs`), cajas de dispositivos y regletas de borneras con pines direccionables (`id.pin`) y cableado ortogonal (`signal`, `pair`, `shielded`, `power`, `pneumatic`). |
| `single_line` | `crates/dibu-control/src/single_line.rs` | IEC 60617 (unifilar eléctrico) | Grilla de elementos (`bus`, `transformer`, `breaker`, `motor`, `generator`, `ups`, `relay`, `load`, `feeder`) con ubicación manual (`at`) o por niveles eléctricos automáticos y derivaciones ortogonales sobre barras. |
| `fault_tree` | `crates/dibu-control/src/fault_tree.rs` | IEC 61025 / APS (FTA y ETA) | Árbol jerárquico con compuertas `AND`, `OR`, `k_of_n`/`2oo3`, expansión booleana de conjuntos mínimos de corte (MCS) y probabilidad exacta por inclusión-exclusión; en modo ETA, árbol binario de barreras secuenciales con frecuencias terminales. |
| `attack_tree` | `crates/dibu-control/src/attack_tree.rs` | Seguridad OT/IT (árbol de ataque) | Evaluación bottom-up de costo mínimo y probabilidad máxima sobre compuertas `AND`/`OR` con soporte de nodos mitigados y resaltado automático de la ruta crítica. |
| `ics_zone` | `crates/dibu-control/src/ics_zone.rs` | Purdue / IEC 62443 | Bandas horizontales por nivel (Nivel 5 a Nivel 0 + Nivel 3.5 DMZ), zonas con `SL-T` y activos, conductos con símbolo `FW` y auditoría automática de aislamiento (cruce IT→OT sin DMZ, falta de firewall, saltos de nivel). |
