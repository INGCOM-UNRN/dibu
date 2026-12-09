# Roadmap de Mejora Arquitectónica — `dibu`

**Base auditada:** `main` (`63.967` líneas de Rust en `10` crates, `80` tipos de diagramas registrados, `323` artefactos generados en `docs/manual/`).  
**Documentos relacionados:** [Arquitectura actual](arquitectura/README.md) · [Informe de brechas industriales](industrial.md)

---

## 1. Diagnóstico Cuantitativo Actual

| Dimensión | Evidencia medida en el repositorio | Impacto arquitectónico |
| :--- | :--- | :--- |
| **Estado implícito por hilo (`thread_local!`)** | `6` bloques `thread_local!`: `AREA_PAGINA` (`dibu-core/src/lib.rs:51`), `NUMEROS_EN_BLANCO` (`:143`), `TIPOGRAFIA_ACTIVA` (`:317`), `LENGUAJE` (`dibu-cs/src/objetos.rs:227`), `PARTIDO` (`dibu-cs/src/recursion.rs:605`) y buffer WASM (`dibu-wasm/src/lib.rs:234`). | Acopla funciones de medición (`ancho_texto`, `plano_numerico`) al hilo activo y bloquea el renderizado paralelo en `batch` / `sync-md`. |
| **Doble motor YAML + dependencia archivada** | `serde_yaml = "0.9"` en `Cargo.toml:34` (archivado upstream en 2024) + `saphyr-parser = "0.4"` en `crates/dibu-cli/Cargo.toml:32` + cargador YAML 1.2 propio en `docs/manual/datos/agentes/validar.py:48-65`. | Duplica parsers YAML en el binario CLI, mantiene una dependencia sin soporte de seguridad y pierde `Span` (línea/columna) en errores de `leer_bloques`. |
| **Introspección de esquema por regex** | `docs/manual/generar.py:86-100` infiere campos escaneando `.rs` con `VAR_BLOQUE = r"(?:b\|bloque\|blk\|item\|it)"` y `RE_GET`, mientras `validar.py` replica reglas estructurales fuera de Rust. | Falsos positivos cuando variables locales coinciden con el patrón, y ausencia de validación de campos desconocidos en `dibu-wasm` (`dibu-web`, `dibu-myst`, `dibu-typst`). |
| **Monolitos y acoplamiento entre familias** | `6` archivos superan `3.200` líneas (`lineal.rs`: `5.027`, `structural.rs`: `4.453`, `proceso.rs`: `4.250`, `algos.rs`: `4.179`, `plots.rs`: `3.352`, `chem.rs`: `3.223`). `dibu-math` depende de `dibu-comp` (`dibu-math/Cargo.toml:12`) sólo por `dibu_comp::comun::*`. | Tiempos de recompilación altos por crate, duplicación de lectores JSON en `12+` módulos y compilación forzada de `dibu-comp` al pedir sólo `--features math`. |
| **Registro asimétrico de `layout`** | `Cmd::Layout` en `crates/dibu-cli/src/main.rs:13,61` exige `#[cfg(feature = "sheet")]`, aunque `layout.rs` también opera sobre `instrumentation` (`control`) y `molecule` (`chem`). Compilar sólo `--features sheet` deja `dead_code` en `layout.rs:196`. | `dibu layout` desaparece en builds parciales sin `sheet` y no escala mediante `Registro` como `RenderFn`. |
| **Compuertas de CI desactivadas** | `.github/workflows/ci.yml:112-133` ejecuta `fmt` y `clippy` sólo en modo informativo. Hoy hay `893` diffs en `cargo fmt --all --check` y warnings activos de manifiesto (`Cargo.toml:20-21`) y `clippy` (`13` en `dibu-control`, `1` en `dibu-plot`, `1` en `dibu-sheet`). | Regresiones de estilo y lints entran a `main` sin bloqueo automático. |

---

## 2. Mapa de Dependencias del Roadmap

```mermaid
flowchart LR
    subgraph H1["Fase 1 — Higiene y Fronteras de Crates"]
        I1["1.1 Compuertas bloqueantes fmt + clippy"]
        I2["1.2 Mover lectores comunes a dibu-core\ny cortar dibu-math -> dibu-comp"]
        I3["1.3 Desacoplar dibu layout de feature sheet\nvía DisponerFn en Registro"]
    end

    subgraph H2["Fase 2 — Núcleo Explícito y Esquema en Rust"]
        I4["2.1 Reemplazar thread_local! por ContextoRender"]
        I5["2.2 Migrar serde_yaml a saphyr con Span línea:col"]
        I6["2.3 Esquema declarativo en Registro\n+ modo --strict en CLI/WASM"]
    end

    subgraph H3["Fase 3 — Modularización y Escalabilidad"]
        I7["3.1 Partición de los 6 monolitos > 3.200 L\ny simbología ISA/ISO compartida"]
        I8["3.2 Paralelismo en batch/sync-md (rayon)\ne índice espacial O(S log S) para saltos"]
    end

    I1 --> I2
    I2 --> I4
    I3 --> I6
    I4 --> I7
    I4 --> I8
    I5 --> I6
    I6 --> I7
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

### Fase 2: Núcleo Explícito, Parser YAML Unificado y Esquema en Rust (Mediano plazo)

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

#### 2.3 Esquema declarativo en `Registro` y validación nativa (`--strict` y WASM)
- **Causa raíz:** `docs/manual/generar.py` deduce el esquema leyendo archivos `.rs` con expresiones regulares (`RE_CLAVE`, `RE_GET`), y `validar.py` mantiene en Python las tablas de claves anidadas, puertos y atributos exclusivos por `kind`. Las integraciones WASM (`dibu-web`, `dibu-myst`, `dibu-typst`) no ejecutan Python y por eso no advierten campos ignorados.
- **Solución:**
  1. Definir en `dibu-core` structs ligeros `EsquemaTipo` / `EsquemaCampo` registrados junto a cada tipo (o generados en `build.rs` desde `docs/manual/datos/*.yaml` hacia tablas estáticas `&'static`).
  2. Implementar `Registro::validar(bloque) -> Vec<Aviso>` en Rust, reutilizable desde `dibu render --strict`, `dibu batch`, `dibu_wasm::validate` y `validar.py`.
  3. Reemplazar el escaneo por regex en `docs/manual/generar.py` por la consulta directa a `dibu dump-schema` (JSON).
- **Checkpoint medible:** Eliminación del bloque `RE_CLAVE`/`RE_GET`/`RE_LECTOR` en `docs/manual/generar.py`; paridad `100%` entre los avisos de `dibu_wasm` y `validar.py` sobre una suite de tests de entradas mal escritas.

---

### Fase 3: Modularización de Monolitos y Escalabilidad (Mediano/Largo plazo)

#### 3.1 Partición de monolitos (> 3.200 líneas) y unificación de simbología P&ID
- **Causa raíz:** El crecimiento orgánico de `21` tipos en `dibu-chem`, `17` en `dibu-cs` y `46` variantes de equipos en `dibu-sheet` concentró geometría, parseo, layout y render SVG en archivos únicos de `3.200` a `5.027` líneas, además de duplicar símbolos ISA-5.1 / ISO 10628 entre `dibu-control/src/industrial.rs` y `dibu-sheet/src/proceso.rs`.
- **Solución:**
  1. Extraer un módulo compartido de simbología y burbujas ISA-5.1 (en un crate interno ligero `dibu-pid` o en `dibu-control` consumido por `dibu-sheet`) para unificar `instrumentation` y `process`.
  2. Dividir los `6` archivos mayores en submódulos con responsabilidades únicas:
     - `crates/dibu-sheet/src/proceso/` → `modelo.rs`, `puertos.rs`, `simbolos.rs`, `valvulas.rs`, `ruteo.rs`, `tabla.rs`.
     - `crates/dibu-cs/src/lineal/` → `array.rs`, `matrix.rs`, `linked_list.rs`, `stack_queue.rs`.
     - `crates/dibu-cs/src/algos/` → `struct_mem.rs`, `flowchart.rs`, `tablas.rs`, `complexity.rs`.
     - `crates/dibu-chem/src/general/` → separar `molecule/` (layout vs trazo), `reaction.rs`, `celdas.rs`, `titration.rs`, `spectrum.rs`.
- **Checkpoint medible:** `find crates -name "*.rs" -exec wc -l {} +` muestra `< 1.500` líneas en todos los archivos del workspace, manteniendo `0` diffs visuales en los `898` SVGs de fixtures.

#### 3.2 Índice espacial para cruces de líneas y paralelismo multi-hilo en CLI
- **Causa raíz:** En `crates/dibu-sheet/src/proceso.rs` (`trazado_con_saltos`), cada nuevo tramo ortogonal busca cruces iterando linealmente sobre todos los tramos anteriores ($O(S^2)$). Además, `dibu sync-md` y `dibu render` procesan bloques de forma secuencial en un solo hilo.
- **Solución:**
  1. Mantener dos listas ordenadas de intervalos (segmentos horizontales ordenados por `y` y verticales por `x`) para consultar intersecciones en $O(\log S + k)$.
  2. Una vez completada la iniciativa **2.1** (sin estado en TLS), habilitar renderizado paralelo opcional con `rayon` en `dibu-cli` para `render`, `sync-md` y lotes de archivos.
- **Checkpoint medible:** Reducción $\ge 40\%$ en la duración del test `stress_planta_generada_escala` (`576` equipos, `1.008` líneas) y escalado multi-núcleo medible al correr `dibu sync-md` sobre `fixtures/kitchen_sink/kitchen_sink.md` y los `202` diagramas del manual.

---

## 4. Resumen de Priorización

| Prioridad | Iniciativa | Esfuerzo | Riesgo de regresión | Valor principal |
| :---: | :--- | :---: | :---: | :--- |
| **P0** | **1.1** Compuertas `rustfmt` + `clippy -D warnings` en CI | Bajo | Muy bajo | Frena acumulación de deuda sintáctica y bugs triviales. |
| **P0** | **1.2** `dibu_core::lectura` y corte `dibu-math` → `dibu-comp` | Bajo | Bajo | Limpia el DAG de crates y unifica lectura con `!blank`. |
| **P1** | **1.3** `DisponerFn` en `Registro` y feature `layout` independiente | Bajo | Bajo | Habilita `dibu layout` en builds modulares y simplifica nuevos layouts. |
| **P1** | **2.1** `ContextoRender` explícito (remoción de `thread_local!`) | Medio | Medio | Desbloquea paralelismo seguro y simplifica tests concurrentes. |
| **P1** | **2.2** Migración `serde_yaml` → `saphyr` con `Span` de error | Medio | Medio | Remueve dependencia archivada y agrega `línea:columna` a errores. |
| **P2** | **2.3** Esquema declarativo en Rust y validación en `dibu-wasm` | Medio | Bajo | Lleva los avisos de `validar.py` al navegador/MyST/Typst y quita regex de `generar.py`. |
| **P2** | **3.1** Partición de los 6 monolitos y simbología ISA/ISO común | Medio | Bajo (con golden SVGs) | Mejora mantenibilidad y velocidad de compilación incremental. |
| **P3** | **3.2** Índice ortogonal de cruces + paralelismo con `rayon` en CLI | Bajo | Bajo | Acelera láminas A0 densas y generación masiva de apuntes/manual. |
