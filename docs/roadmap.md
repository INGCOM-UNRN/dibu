# Roadmap de Mejora Arquitectónica — `dibu`

**Base auditada:** `main` (`63.967` líneas de Rust en `10` crates, `80` tipos de diagramas registrados, `dibu_wasm.wasm` de `2,3 MB`, `323` artefactos generados en `docs/manual/`).  
**Documentos relacionados:** [Arquitectura actual](arquitectura/README.md) · [Informe de brechas industriales](industrial.md)

---

## 1. Diagnóstico Cuantitativo Actual

| Dimensión | Evidencia medida en el repositorio | Impacto arquitectónico |
| :--- | :--- | :--- |
| **Estado implícito por hilo (`thread_local!`)** | `6` bloques `thread_local!`: `AREA_PAGINA` (`dibu-core/src/lib.rs:51`), `NUMEROS_EN_BLANCO` (`:143`), `TIPOGRAFIA_ACTIVA` (`:317`), `LENGUAJE` (`dibu-cs/src/objetos.rs:227`), `PARTIDO` (`dibu-cs/src/recursion.rs:605`) y buffer WASM (`dibu-wasm/src/lib.rs:234`). | Acopla funciones de medición (`ancho_texto`, `plano_numerico`) al hilo activo y bloquea el renderizado paralelo en `batch` / `sync-md`. |
| **Doble motor YAML + dependencia archivada** | `serde_yaml = "0.9"` en `Cargo.toml:34` (archivado upstream en 2024) + `saphyr-parser = "0.4"` en `crates/dibu-cli/Cargo.toml:32` + cargador YAML 1.2 propio en `docs/manual/datos/agentes/validar.py:48-65`. | Duplica parsers YAML en el binario CLI, mantiene una dependencia sin soporte de seguridad y pierde `Span` (línea/columna) en errores de `leer_bloques`. |
| **Introspección de esquema por regex** | `docs/manual/generar.py:86-100` infiere campos escaneando `.rs` con `VAR_BLOQUE = r"(?:b\|bloque\|blk\|item\|it)"` y `RE_GET`, mientras `validar.py` replica reglas estructurales fuera de Rust. | Falsos positivos cuando variables locales coinciden con el patrón, ausencia de JSON Schema estándar para autocompletado y falta de validación en `dibu-wasm`. |
| **Monolitos, capas mezcladas y acoplamiento** | `6` archivos superan `3.200` líneas (`lineal.rs`: `5.027`, `structural.rs`: `4.453`, `proceso.rs`: `4.250`, `algos.rs`: `4.179`, `plots.rs`: `3.352`, `chem.rs`: `3.223`) mezclando parseo JSON, cálculo y emisión SVG. `dibu-math` depende de `dibu-comp` (`dibu-math/Cargo.toml:12`) sólo por `dibu_comp::comun::*`. El layout de árboles está reimplementado `4` veces (`recursion.rs`, `estructuras.rs`, `fault_tree.rs`, `attack_tree.rs`). | Dificulta testear algoritmos sin inspeccionar strings `<svg>`, duplica solvers/layouts y fuerza a compilar `dibu-comp` al pedir `--features math`. |
| **Registro asimétrico de `layout`** | `Cmd::Layout` en `crates/dibu-cli/src/main.rs:13,61` exige `#[cfg(feature = "sheet")]`, aunque `layout.rs` también opera sobre `instrumentation` (`control`) y `molecule` (`chem`). Compilar sólo `--features sheet` deja `dead_code` en `layout.rs:196`. | `dibu layout` desaparece en builds parciales sin `sheet` y no escala mediante `Registro` como `RenderFn`. |
| **Escala >200 tipos: nombres planos y peso WASM** | Todos los tipos comparten un espacio de nombres global plano (p. ej. `complex` en `dibu-chem` colisionará con matemática) y `dibu_wasm.wasm` pesa hoy `2,3 MB` con `79` tipos (~`5,8 MB` proyectados a `200` tipos). | Riesgo de colisión semántica de nombres entre disciplinas y aumento lineal del payload inicial en `dibu-web` / `dibu-myst`. |
| **Cajetín único cableado a ISO en español** | `dibu-sheet/src/pagina.rs:38-50,198-218` ya implementa `revision`, `scale`, `drawnBy`, `checkedBy`, `approvedBy`, `drawing` y `revisions`, pero fija una única geometría ISO (`180×32 mm`, `:275-292`) con rótulos fijos en español (`:559-662`) y salida exclusiva SVG. | Limita la adopción en planos bajo normas IRAM, IEEE/ANSI o documentación regulatoria bilingüe y flujos que requieren PDF vectorial directo. |
| **Compuertas de CI desactivadas** | `.github/workflows/ci.yml:112-133` ejecuta `fmt` y `clippy` sólo en modo informativo. Hoy hay `893` diffs en `cargo fmt --all --check` y warnings activos de manifiesto (`Cargo.toml:20-21`) y `clippy` (`13` en `dibu-control`, `1` en `dibu-plot`, `1` en `dibu-sheet`). | Regresiones de estilo y lints entran a `main` sin bloqueo automático. |

---

## 2. Mapa de Dependencias del Roadmap

```mermaid
flowchart LR
    subgraph H1["Fase 1 — Higiene y Fronteras"]
        I1["1.1 Compuertas bloqueantes fmt + clippy"]
        I2["1.2 Lectores en dibu-core\ny corte dibu-math -> dibu-comp"]
        I3["1.3 DisponerFn en Registro\ny feature layout autónoma"]
    end

    subgraph H2["Fase 2 — Núcleo Explícito y JSON Schema"]
        I4["2.1 ContextoRender explícito\n(sin thread_local!)"]
        I5["2.2 Migrar serde_yaml a saphyr\ncon Span línea:col"]
        I6["2.3 Esquema en Rust + JSON Schema\npor tipo + --strict en CLI/WASM"]
    end

    subgraph H3["Fase 3 — 3 Capas, Motores Comunes y Rendimiento"]
        I7["3.1 Partición < 1.500 L en 3 capas\n(Spec -> Solver -> SVG)"]
        I8["3.2 Extracción de motores compartidos\n(árboles, tablas DP, serie-paralelo, ISA/ISO)"]
        I9["3.3 Índice O(S log S) de saltos\ny paralelismo rayon en CLI"]
    end

    subgraph H4["Fase 4 — Escala >200 Tipos y Salida Profesional"]
        I10["4.1 Namespaces dominio/tipo + alias planos\ny bundles WASM por features"]
        I11["4.2 Perfiles de cajetín (ISO/IRAM/IEEE)\ny exportación PDF vectorial"]
    end

    I1 --> I2
    I2 --> I4
    I3 --> I6
    I4 --> I7
    I4 --> I9
    I5 --> I6
    I6 --> I7
    I7 --> I8
    I6 --> I10
    I8 --> I10
    I4 --> I11
```

---

## 3. Iniciativas Detalladas (Causa Raíz → Solución → Checkpoint)

### Fase 1: Higiene y Fronteras de Crates (Corto plazo, bajo riesgo)

#### 1.1 Normalización de `rustfmt`, limpieza de `clippy` y bloqueo en CI
- **Causa raíz:** `.github/workflows/ci.yml:112-133` deja `cargo fmt` y `cargo clippy` como pasos informativos; se acumularon `893` bloques sin formatear, `2` warnings de `[workspace.package]` en `Cargo.toml:20-21` y `15+` warnings de `clippy`.
- **Solución:**
  1. Heredar `authors.workspace = true` y `repository.workspace = true` en los miembros (o quitarlos de `[workspace.package]`) y corregir los warnings de `clippy` en `dibu-control`, `dibu-plot`, `dibu-sheet` y `dibu-cli/src/layout.rs:196`.
  2. Ejecutar `cargo fmt --all` en un commit aislado y registrar su SHA en `.git-blame-ignore-revs`.
  3. Cambiar el job `lint` de `.github/workflows/ci.yml` a `cargo fmt --all --check` y `cargo clippy --workspace --all-targets -- -D warnings`.
- **Checkpoint medible:** `cargo fmt --all --check` y `cargo clippy --workspace --all-targets -- -D warnings` salen con código `0` en los 3 sistemas operativos de CI.

#### 1.2 Extracción de lectores tipados a `dibu-core` y corte `dibu-math` → `dibu-comp`
- **Causa raíz:** `dibu-comp/src/comun.rs` define utilidades genéricas de lectura de `Bloque` y formateo de errores (`envolver`, `err`, lectores numéricos/listas) que `crates/dibu-math/src/{lib,expr,probabilidad,circuitos,senales}.rs` importan directamente, mientras otros crates reescriben `texto_opt` y `numero` localmente.
- **Solución:**
  1. Crear `dibu_core::lectura` con lectores tipados conscientes de `!blank` (`str_req`, `str_opt`, `num_req`, `num_opt`, `bool_opt`, `par_coords`, `lista_req`, `envolver_tipo`).
  2. Migrar `dibu-math` y `dibu-comp` a `dibu_core::lectura` y quitar `dibu-comp.workspace = true` de `crates/dibu-math/Cargo.toml`.
- **Checkpoint medible:** `cargo tree -p dibu-math --edges normal` no incluye `dibu-comp`; reducción de al menos `10` implementaciones duplicadas de `texto_opt`/`numero`/`envolver`.

#### 1.3 Registro uniforme de `DisponerFn` y desacoplamiento de `dibu layout`
- **Causa raíz:** `crates/dibu-cli/src/main.rs:13,61` condiciona `dibu layout` a `#[cfg(feature = "sheet")]`, pero `layout.rs` invoca directamente funciones específicas de tres crates (`dibu_sheet::proceso::disponer`, `dibu_control::industrial::disponer`, `dibu_chem::general::structural::disponer`).
- **Solución:**
  1. Agregar `pub type DisponerFn = fn(&Bloque, bool) -> Result<Vec<Posicion>, ErrorDiagrama>` en `dibu_core::Registro` (`reg.registrar_disposicion("process", ...)`).
  2. Definir en `dibu-cli/Cargo.toml` una feature `layout = ["dep:saphyr-parser"]` activada por `sheet`, `control` y `chem`.
- **Checkpoint medible:** `cargo test -p dibu-cli --no-default-features --features control` y `--features chem` compilan sin warnings y ejecutan `dibu layout` sobre `instrumentation` y `molecule` respectivamente.

---

### Fase 2: Núcleo Explícito, Parser YAML Unificado y JSON Schema (Mediano plazo)

#### 2.1 Sustitución de `thread_local!` por `ContextoRender` explícito
- **Causa raíz:** `Lienzo` y `RenderFn` se diseñaron antes de incorporar `Tipografia` escalable por theme, `!blank` numérico y el modo `page`; esas tres capacidades se agregaron mediante variables globales en TLS (`dibu-core/src/lib.rs:51,143,317`), y el patrón se copió en `dibu-cs` (`objetos.rs:227`, `recursion.rs:605`).
- **Solución:**
  1. Incorporar `ContextoRender` dentro de `Lienzo` (conteniendo `Theme`, `area_pagina: Option<Punto>` y `numeros_en_blanco: Vec<f64>`), exponiendo métodos `c.ancho_texto(...)` y `c.area_pagina()`.
  2. Reemplazar `LENGUAJE` en `objetos.rs` y `PARTIDO` en `recursion.rs` por campos en los structs de estado local de cada renderizador.
- **Checkpoint medible:** `grep -rn "thread_local!" crates/dibu-core crates/dibu-cs` devuelve `0` coincidencias; un test concurrente con `std::thread::scope` renderiza simultáneamente bloques con distintos `theme`, `page` y `!blank` sin interferencia.

#### 2.2 Unificación del parser YAML 1.2 sobre `saphyr` con ubicación `línea:columna`
- **Causa raíz:** `dibu-core` depende de `serde_yaml = "0.9"` (archivado), que descarta las posiciones del texto fuente al convertir a `serde_json::Value` y obliga a mantener `saphyr-parser` por separado en `dibu-cli`.
- **Solución:**
  1. Implementar `leer_bloques_con_span` en `dibu-core` directamente sobre eventos de `saphyr-parser` (con soporte nativo de YAML 1.2 y del tag `!blank`).
  2. Adjuntar un mapa opcional `ruta_clave -> (linea, columna)` al bloque parseado para enriquecer `ErrorDiagrama` en CLI y en el editor web (`dibu-wasm`).
  3. Retirar `serde_yaml` de `[workspace.dependencies]`.
- **Checkpoint medible:** `cargo tree --workspace | grep serde_yaml` vacío; ante un error en un bloque YAML, `dibu render` y `dibu-wasm` informan `línea:columna` exacta del campo inválido.

#### 2.3 Esquemas JSON Schema autogenerados desde Rust y validación nativa (`--strict` / WASM)
- **Causa raíz:** `docs/manual/generar.py` deduce el esquema leyendo archivos `.rs` con expresiones regulares (`RE_CLAVE`, `RE_GET`), genera un formato JSON propietario (`esquema.json`) que no es consumible por servidores de lenguaje YAML estándar, y deja fuera de validación a `dibu-wasm` (`dibu-web`, `dibu-myst`, `dibu-typst`).
- **Solución:**
  1. Definir descriptores tipados `EsquemaTipo` en `dibu-core` (derivados de los structs `Spec` de entrada o tablas estáticas `&'static`, manteniendo `schemars` detrás de una feature `schema` de CLI para no aumentar el peso de `dibu_wasm.wasm`).
  2. Exportar **JSON Schema (Draft 2020-12)** por tipo (`schemas/<tipo>.schema.json` y un esquema unión discriminado por `type`) mediante `dibu schema`, alimentando autocompletado en `dibu-web` (Monaco/CodeMirror), VS Code (`yaml-language-server`) y generación estructurada en agentes de IA.
  3. Implementar `Registro::validar(bloque) -> Vec<Aviso>` en Rust para `dibu render --strict`, `dibu batch` y `dibu_wasm::validate`, retirando el escaneo por regex de `docs/manual/generar.py`.
- **Checkpoint medible:** Eliminación de `RE_CLAVE`/`RE_GET`/`RE_LECTOR` en `docs/manual/generar.py`; generación automática de JSON Schema válido (verificado contra Draft 2020-12) para los `80+` tipos y paridad `100%` de avisos entre CLI y WASM.

---

### Fase 3: Arquitectura en 3 Capas, Motores Compartidos y Rendimiento (Mediano/Largo plazo)

#### 3.1 Partición de monolitos en tres capas (`Spec` → `Solver/Layout` → `SvgRenderer`)
- **Causa raíz:** En los `6` archivos mayores (`3.200` a `5.027` líneas), la validación de `serde_json::Value`, la simulación algorítmica/física y el formateo de tags `<path>`/`<text>` conviven en las mismas funciones, obligando a testear matemática mediante búsquedas de subcadenas en el SVG.
- **Solución:**
  1. Estandarizar en los tipos algorítmicos y físicos el pipeline de tres etapas:
     - **`Spec` (Parser/Validator):** deserializa y valida rangos/unidades desde `Bloque` (resolviendo marcas `!blank`).
     - **`Solver` / `Layout`:** función pura `fn resolver(&Spec) -> ModeloResuelto` testeable directamente en Rust (raíces, pH, MCS, trazas, coordenadas) sin instanciar `Lienzo`.
     - **`Renderer`:** traduce `ModeloResuelto` a primitivas semánticas de `Lienzo`. *(En diagramas puramente declarativos como `single_line` o `byte_layout`, la capa intermedia se reduce al cálculo geométrico `Layout`).*
  2. Dividir los `6` monolitos bajo esta frontera:
     - `crates/dibu-sheet/src/proceso/` → `spec.rs`, `puertos.rs`, `ruteo.rs`, `simbolos.rs`, `valvulas.rs`, `tabla.rs`.
     - `crates/dibu-cs/src/lineal/` y `algos/` → un submódulo por estructura con `solver` separado de `render`.
     - `crates/dibu-chem/src/general/` → separar cálculo químico (`equilibrio`, `cinetica`, `estereoquimica`) del trazado SVG.
- **Checkpoint medible:** Ningún archivo `.rs` supera `1.500` líneas; los solvers matemáticos/algorítmicos cuentan con tests unitarios sobre `ModeloResuelto` independientes del SVG y `0` diffs visuales en los `898` SVGs de fixtures.

#### 3.2 Extracción de motores compartidos basada en duplicación real (Regla de 2+ consumidores)
- **Causa raíz:** Varios dominios ya reimplementan la misma geometría o álgebra de grafos por separado, y la expansión hacia `>200` tipos multiplicará esa divergencia si no se consolidan primitivas transversales en crates internos o en `dibu-core`.
- **Solución:** Extraer motores compartidos únicamente donde existen **al menos dos tipos reales** que los consumen:
  1. **Motor de layout de árboles jerárquicos (`dibu_core::arbol`):** unifica las `4` implementaciones actuales (`tree`/`call_tree` en `dibu-cs`, `avl`/`bplus_tree`/`heap` en `dibu-comp`, `fault_tree` y `attack_tree` en `dibu-control`) y sirve de base para futuros árboles (`red_black_tree`, `trie`, `huffman`, `segment_tree`).
  2. **Motor tabular y de grillas con trazas (`dibu_core::tabla`):** factoriza medición de columnas, cebrado, celdas en blanco y flechas de reconstrucción entre `dp_table`, `dijkstra`, `cost_table`, `trace_table` y futuros tipos tabulares (`sequence_alignment`, `string_matching`).
  3. **Motor de redes serie-paralelo:** generaliza el árbol `series`/`parallel` ya existente en `crates/dibu-math/src/circuitos.rs` para reutilizarlo en diagramas de bloques de confiabilidad (`rbd`, complemento directo de `fault_tree`) y redes equivalentes.
  4. **Simbología ISA-5.1 / ISO 10628 compartida:** unifica burbujas, actuadores y equipos entre `instrumentation` (`dibu-control`) y `process` (`dibu-sheet`).
- **Checkpoint medible:** Remoción de las `4` rutinas duplicadas de medición/ubicación de árboles (`sub_w`/`medir`/`ubicar`) a favor de un único motor en `dibu-core`, consumido por `dibu-cs`, `dibu-comp` y `dibu-control`.

#### 3.3 Índice espacial para cruces de líneas y paralelismo multi-hilo en CLI
- **Causa raíz:** `trazado_con_saltos` (`crates/dibu-sheet/src/proceso.rs`) busca intersecciones en $O(S^2)$ contra todos los tramos previos, y `dibu sync-md` / `dibu render` procesan bloques en un único hilo.
- **Solución:**
  1. Indexar segmentos horizontales y verticales en listas ordenadas para consultar cruces ortogonales en $O(\log S + k)$.
  2. Tras completar **2.1**, paralelizar lotes en `dibu-cli` (`render`, `sync-md`, `batch` por ráfagas) con `rayon`.
- **Checkpoint medible:** Reducción $\ge 40\%$ del tiempo en `stress_planta_generada_escala` (`576` equipos, `1.008` líneas) y aceleración multi-núcleo verificable en `dibu sync-md`.

---

### Fase 4: Escala >200 Tipos y Salida Profesional (Largo plazo)

#### 4.1 Namespaces por dominio con alias planos y partición de artefactos WASM
- **Causa raíz:** Con `>200` tipos en `10+` disciplinas, el espacio plano de `type` producirá colisiones semánticas (p. ej. `complex` en química inorgánica vs variable compleja, `network` en redes IP vs grafos eléctricos). Paralelamente, un único `dibu_wasm.wasm` monolítico (hoy `2,3 MB` con `79` tipos) superará los `5,5 MB` sin comprimir.
- **Solución:**
  1. **Resolución dual en `Registro`:** registrar cada tipo bajo su nombre canónico calificado `dominio/tipo` (p. ej. `chem/complex`, `control/fault_tree`, `comp/cache`, `sheet/process`) y mantener una tabla de **alias planos congelados** para los tipos existentes y no ambiguos, conservando compatibilidad total con bloques YAML actuales de `alucarD`, `statics`, MyST y Typst.
  2. **Features por familia en `dibu-wasm` y bundles bajo demanda:** replicar en `crates/dibu-wasm/Cargo.toml` las features por dominio que ya tiene `dibu-cli`, permitiendo compilar tanto el bundle completo (para `dibu-typst` offline) como módulos `.wasm` particionados por disciplina (`dibu-wasm-core`, `dibu-wasm-chem`, `dibu-wasm-control`, etc.) que el host JS (`dibu-web`) descarga perezosamente al detectar el dominio del bloque.
- **Checkpoint medible:** Todo bloque existente renderiza idéntico por alias plano y por `dominio/tipo`; el payload WASM inicial en `dibu-web` baja de `2,3 MB` a `< 900 KB` cargando familias adicionales bajo demanda.

#### 4.2 Perfiles normativos de cajetín (`page`) y exportación profesional a PDF vectorial
- **Causa raíz:** `crates/dibu-sheet/src/pagina.rs` ya modela los metadatos de ingeniería (`company`, `project`, `drawing`, `revision`, `date`, `drawnBy`, `checkedBy`, `approvedBy`, `scale`, `sheet` y tabla `revisions`), pero su geometría (`180×32 mm`) y sus rótulos en español están fijos en código (`pagina.rs:546-707`), y `dibu-cli` sólo emite `.svg`.
- **Solución:**
  1. Incorporar `page.titleBlock.profile` (`iso` por omisión, `iram` 4508, `ieee`/`ansi`, `compact` para A4 docente y `audit` con casillas regulatorias adicionales), `lang: es | en` y `customFields: [{label, value}]` para códigos de activo, seguridad funcional o radioprotección.
  2. Agregar exportación vectorial directa a PDF en `dibu-cli` (`dibu render plano.yaml --format pdf`, detrás de una feature opcional `pdf` exclusiva de CLI) respetando dimensiones físicas exactas en milímetros (`A0`–`A6`) para impresión y ploteo sin depender de un navegador headless.
- **Checkpoint medible:** Renderizado verificado de una misma lámina en perfiles `iso`, `iram` e `ieee` (`es`/`en`), y generación de PDF vectorial con dimensiones físicas exactas en `mm` verificadas en tests de integración de `dibu-sheet`.

---

## 4. Guardarraíles Arquitectónicos (Propuestas Descartadas o Condicionadas)

Para sostener la expansión sin introducir complejidad accidental, se fijan tres límites explícitos basados en la arquitectura real de Rust/WASM:

1. **No implementar un "lazy registry" en memoria Rust:** `Registro` guarda punteros `fn(&mut Lienzo, &Bloque)` de `8` bytes (`~1,6 KB` para `200` tipos). Diferir la inserción en el `BTreeMap` no evita que el linker incluya el código máquina en el binario nativo ni ahorra un solo byte en `dibu_wasm.wasm`. La carga perezosa real sólo ocurre a nivel de **features de compilación** (CLI) y **carga dinámica de módulos `.wasm` separados en JS** (Iniciativa **4.1**).
2. **No pre-construir solvers para dominios con `0` tipos actuales (YAGNI):** Motores específicos como un *integrador de ecuaciones de Bateman* (`decay_chain`, `xenon_transient`, `fuel_burnup`) o un *motor de esquemas relacionales/clausura funcional* (`er_diagram`, `fd_closure`, `rel_algebra`) **no** deben agregarse a `dibu-core` por adelantado. Se implementan primero dentro de su crate de dominio con el patrón de 3 capas (**3.1**) y sólo se extraen como motor compartido al incorporar el segundo tipo que los reutilice (**3.2**).
3. **No fragmentar el workspace en >12 crates vacíos antes de tiempo:** Crear hoy paquetes vacíos para disciplinas futuras (`nuclear`, `bio`, `geo`, `civil`, `mech`) penaliza la resolución de Cargo y el mantenimiento de CI. Un nuevo crate de familia se abre recién cuando una disciplina supera `~8–10` tipos propios o requiere dependencias matemáticas pesadas aislables por feature.

---

## 5. Resumen de Priorización

| Prioridad | Iniciativa | Esfuerzo | Riesgo de regresión | Valor principal |
| :---: | :--- | :---: | :---: | :--- |
| **P0** | **1.1** Compuertas `rustfmt` + `clippy -D warnings` en CI | Bajo | Muy bajo | Frena acumulación de deuda sintáctica y bugs triviales. |
| **P0** | **1.2** `dibu_core::lectura` y corte `dibu-math` → `dibu-comp` | Bajo | Bajo | Limpia el DAG de crates y unifica lectura con `!blank`. |
| **P1** | **1.3** `DisponerFn` en `Registro` y feature `layout` independiente | Bajo | Bajo | Habilita `dibu layout` en builds modulares y simplifica nuevos layouts. |
| **P1** | **2.1** `ContextoRender` explícito (remoción de `thread_local!`) | Medio | Medio | Desbloquea paralelismo seguro y simplifica tests concurrentes. |
| **P1** | **2.2** Migración `serde_yaml` → `saphyr` con `Span` de error | Medio | Medio | Remueve dependencia archivada y agrega `línea:columna` a errores. |
| **P1** | **2.3** JSON Schema autogenerado desde Rust + validación en WASM | Medio | Bajo | Autocompletado estándar en web/IDE, agentes IA y fin de regex en `generar.py`. |
| **P2** | **3.1** Partición `< 1.500 L` en 3 capas (`Spec` → `Solver` → `SVG`) | Medio | Bajo (con golden SVGs) | Permite testear solvers sin SVG y acelera compilación incremental. |
| **P2** | **3.2** Motores comunes (árboles, tablas DP, serie-paralelo, ISA/ISO) | Medio | Bajo | Elimina duplicación real existente (`4` layouts de árboles, `2` motores P&ID). |
| **P2** | **4.1** Namespaces `dominio/tipo` + alias planos + bundles WASM | Medio | Bajo | Evita colisiones a `>200` tipos y reduce payload inicial en `dibu-web`. |
| **P3** | **3.3** Índice ortogonal de cruces + paralelismo con `rayon` en CLI | Bajo | Bajo | Acelera láminas A0 densas y generación masiva de apuntes/manual. |
| **P3** | **4.2** Perfiles de cajetín (`ISO`/`IRAM`/`IEEE`) y salida PDF vectorial | Medio | Bajo | Extiende `page` a normas regionales/bilingües y ploteo profesional directo. |
