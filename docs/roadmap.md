# Roadmap de Mejora Arquitectónica — `dibu`

**Base inicial auditada:** `main` (`63.967` líneas de Rust en `10` crates, `80` tipos registrados, `dibu_wasm.wasm` de `2,3 MB`, `323` artefactos en `docs/manual/`).  
**Última actualización de avance:** Fases **1**, **2**, **3**, **4** y **5** implementadas; Fase **6** pendiente.  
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
| **Bloques aislados sin fuente de verdad común** | `leer_bloques` (`dibu-core/src/lib.rs:658-661`) acepta `{blocks: [...]}`, pero descarta cualquier otra clave del objeto raíz (`obj.remove("blocks")`), y `nombre_svg` hashea sólo el texto crudo de cada bloque aislado. | Obliga a duplicar a mano sistemas dinámicos (`bode`/`nyquist`/`root_locus`), catálogos de planta (`process`/`cause_effect`/`loop_diagram`/`single_line`/`fault_tree`/`ics_zone`) y datasets de examen (clave vs `blank: true`), con riesgo de desincronización silenciosa. |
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
        I10["4.1 Namespaces dominio/tipo\n+ tabla de alias planos"]
        I11["4.2 Perfiles de cajetín (ISO/IRAM/IEEE)\ny exportación PDF vectorial"]
    end

    subgraph H5["Fase 5 — Base Común y Vistas Derivadas"]
        I12["5.1 Contexto compartido (defaults, defs, $ref, extends)\ny hash SHA-1 sobre bloque expandido"]
        I13["5.2 Proyectores de dominio (1 modelo -> N vistas)\n+ subcomando dibu expand"]
        I14["5.3 Validación cruzada de integridad referencial\nentre diagramas del proyecto"]
    end

    subgraph H6["Fase 6 — Lazy Load WebAssembly en Bloques"]
        I15["6.1 Features en dibu-wasm: dibu_core.wasm\n+ shards por familia + monolito Typst"]
        I16["6.2 manifest.json + router JS streaming\ny composición multi-shard con dibu_stack"]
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
    I5 --> I12
    I6 --> I12
    I7 --> I13
    I12 --> I13
    I13 --> I14
    I2 --> I15
    I10 --> I15
    I13 --> I15
    I15 --> I16
```

---

## 3. Iniciativas Detalladas (Causa Raíz → Solución → Checkpoint)

### Fase 1: Higiene y Fronteras de Crates (Corto plazo, bajo riesgo)

#### 1.1 Normalización de `rustfmt`, limpieza de `clippy` y bloqueo en CI — ✅ Implementado (`5b1429d`, `9255134`, `f82dbaa`)
- **Causa raíz:** `.github/workflows/ci.yml:112-133` deja `cargo fmt` y `cargo clippy` como pasos informativos; se acumularon `893` bloques sin formatear, `2` warnings de `[workspace.package]` en `Cargo.toml:20-21` y `15+` warnings de `clippy`.
- **Solución:**
  1. Heredar `authors.workspace = true` y `repository.workspace = true` en los miembros (o quitarlos de `[workspace.package]`) y corregir los warnings de `clippy` en `dibu-control`, `dibu-plot`, `dibu-sheet` y `dibu-cli/src/layout.rs:196`.
  2. Ejecutar `cargo fmt --all` en un commit aislado y registrar su SHA en `.git-blame-ignore-revs`.
  3. Cambiar el job `lint` de `.github/workflows/ci.yml` a `cargo fmt --all --check` y `cargo clippy --workspace --all-targets -- -D warnings`.
- **Checkpoint medible:** `cargo fmt --all --check` y `cargo clippy --workspace --all-targets -- -D warnings` salen con código `0` en los 3 sistemas operativos de CI.

#### 1.2 Extracción de lectores tipados a `dibu-core` y corte `dibu-math` → `dibu-comp` — ✅ Implementado (`be5cca6`, `4eadb75`, `5c42206`)
- **Causa raíz:** `dibu-comp/src/comun.rs` define utilidades genéricas de lectura de `Bloque` y formateo de errores (`envolver`, `err`, lectores numéricos/listas) que `crates/dibu-math/src/{lib,expr,probabilidad,circuitos,senales}.rs` importan directamente, mientras otros crates reescriben `texto_opt` y `numero` localmente.
- **Solución:**
  1. Crear `dibu_core::lectura` con lectores tipados conscientes de `!blank` (`str_req`, `str_opt`, `num_req`, `num_opt`, `bool_opt`, `par_coords`, `lista_req`, `envolver_tipo`).
  2. Migrar `dibu-math` y `dibu-comp` a `dibu_core::lectura` y quitar `dibu-comp.workspace = true` de `crates/dibu-math/Cargo.toml`.
- **Checkpoint medible:** `cargo tree -p dibu-math --edges normal` no incluye `dibu-comp`; reducción de al menos `10` implementaciones duplicadas de `texto_opt`/`numero`/`envolver`. *(Nota: `dibu-comp` permanece sólo en `[dev-dependencies]` de `dibu-math` para tests integrados de fixtures).*

#### 1.3 Registro uniforme de `DisponerFn` y desacoplamiento de `dibu layout` — ✅ Implementado (`1a838d8`, `8c96163`)
- **Causa raíz:** `crates/dibu-cli/src/main.rs:13,61` condiciona `dibu layout` a `#[cfg(feature = "sheet")]`, pero `layout.rs` invoca directamente funciones específicas de tres crates (`dibu_sheet::proceso::disponer`, `dibu_control::industrial::disponer`, `dibu_chem::general::structural::disponer`).
- **Solución:**
  1. Agregar `pub type DisponerFn = fn(&Bloque, bool) -> Result<Vec<Posicion>, ErrorDiagrama>` en `dibu_core::Registro` (`reg.registrar_disposicion("process", ...)`).
  2. Definir en `dibu-cli/Cargo.toml` una feature `layout = ["dep:saphyr-parser"]` activada por `sheet`, `control` y `chem`.
- **Checkpoint medible:** `cargo test -p dibu-cli --no-default-features --features control` y `--features chem` compilan sin warnings y ejecutan `dibu layout` sobre `instrumentation` y `molecule` respectivamente. *(Desvío menor: `molecule` devuelve `Vec<Ajuste>` con claves químicas `from`/`angle`/`center`/`start` en vez de `Posicion`, por lo que `layout.rs` mantiene su despacho directo mientras `process` e `instrumentation` usan `Registro::disponer`).*

---

### Fase 2: Núcleo Explícito, Parser YAML Unificado y JSON Schema (Mediano plazo)

#### 2.1 Sustitución de `thread_local!` por `ContextoRender` explícito — ✅ Implementado (`2309c0a`, `7862993`)
- **Causa raíz:** `Lienzo` y `RenderFn` se diseñaron antes de incorporar `Tipografia` escalable por theme, `!blank` numérico y el modo `page`; esas tres capacidades se agregaron mediante variables globales en TLS (`dibu-core/src/lib.rs:51,143,317`), y el patrón se copió en `dibu-cs` (`objetos.rs:227`, `recursion.rs:605`).
- **Solución:**
  1. Incorporar `ContextoRender` dentro de `Lienzo` (conteniendo `escala_tipografia`, `factor_ancho`, `area_pagina: Option<Punto>` y `numeros_en_blanco: Vec<f64>`), exponiendo métodos `c.ancho_texto(...)` y `c.area_pagina()`.
  2. Reemplazar `LENGUAJE` en `objetos.rs` y `PARTIDO` en `recursion.rs` por campos/parámetros explícitos.
- **Checkpoint medible:** `grep -rn "thread_local!" crates/dibu-core crates/dibu-cs` devuelve `0` coincidencias; test concurrente `render_concurrente_con_theme_page_y_blank_sin_interferencia` con `std::thread::scope` en verde. *(Desvío menor: la función libre `dibu_core::ancho_texto` se conserva con factores base `(1.0, 0.62)` para retrocompatibilidad).*

#### 2.2 Unificación del parser YAML 1.2 sobre `saphyr` con ubicación `línea:columna` — ✅ Implementado (`c69efcb`)
- **Causa raíz:** `dibu-core` depende de `serde_yaml = "0.9"` (archivado), que descarta las posiciones del texto fuente al convertir a `serde_json::Value` y obliga a mantener `saphyr-parser` por separado en `dibu-cli`.
- **Solución:**
  1. Implementar `leer_bloques_con_span` en `dibu-core` (`crates/dibu-core/src/yaml.rs`) directamente sobre eventos de `saphyr-parser` (con soporte nativo de YAML 1.2, anchors/aliases, merge `<<` y tag `!blank`).
  2. Adjuntar `spans: BTreeMap<String, Ubicacion>` en `BloqueConSpan` para enriquecer `ErrorDiagrama` en CLI y en `dibu-wasm` (`line`/`column`).
  3. Retirar `serde_yaml` de `[workspace.dependencies]` y de todos los crates.
- **Checkpoint medible:** `cargo tree --workspace | grep serde_yaml` vacío; `dibu render` y `dibu-wasm` informan `línea:columna` exacta ante errores sintácticos y de campo. *(Desvío menor: `ErrorDiagrama` conserva el campo `.0: String` por retrocompatibilidad y ubica errores semánticos emparejando claves citadas contra `spans`, con fallback al inicio del bloque).*

#### 2.3 Esquemas JSON Schema autogenerados desde Rust y validación nativa (`--strict` / WASM) — ✅ Implementado con pendientes menores (`c6c2e35`, `6dec2c0`, `56d7447`, `2a7b906`)
- **Causa raíz:** `docs/manual/generar.py` deduce el esquema leyendo archivos `.rs` con expresiones regulares (`RE_CLAVE`, `RE_GET`), genera un formato JSON propietario (`esquema.json`) que no es consumible por servidores de lenguaje YAML estándar, y deja fuera de validación a `dibu-wasm` (`dibu-web`, `dibu-myst`, `dibu-typst`).
- **Solución:**
  1. Definir descriptores estáticos `EsquemaTipo` en `dibu-core` (`esquema.rs`) y registrar tablas tipadas en todos los crates de dominio (`80` tipos, sin requerir `schemars`).
  2. Exportar **JSON Schema (Draft 2020-12)** por tipo (`--type`, `--out-dir`) y unión mediante `dibu schema`, más `--introspect` para `docs/manual/generar.py`.
  3. Implementar `Registro::validar` / `validar_con_span` para `dibu render --strict`, `dibu batch --strict` y `dibu_wasm::validate` / `dibu_validate`, retirando `RE_CLAVE`/`RE_GET`/`RE_LECTOR` de `docs/manual/generar.py`.
- **Checkpoint medible:** `0` coincidencias de `RE_CLAVE`/`RE_GET`/`RE_LECTOR` en `docs/manual/generar.py`; JSON Schema Draft 2020-12 verificado para los `80` tipos; paridad `100%` de avisos de primer nivel entre CLI y WASM. *(Pendiente: portar a Rust las validaciones de subcampos anidados de `validar.py` y publicar artefactos `schemas/*.schema.json` en release).*

---

### Fase 3: Arquitectura en 3 Capas, Motores Compartidos y Rendimiento (Mediano/Largo plazo)

#### 3.1 Partición de monolitos en tres capas (`Spec` → `Solver/Layout` → `SvgRenderer`) — ✅ Implementado (`137df13`, `0ae1572`, `084b128`, `935491a`, `816d7fb`, `51dcb07`, + solvers `dibu-cs`/`dibu-chem`)
- **Causa raíz:** En los `6` archivos mayores (`3.200` a `5.027` líneas), la validación de `serde_json::Value`, la simulación algorítmica/física y el formateo de tags `<path>`/`<text>` conviven en las mismas funciones, obligando a testear matemática mediante búsquedas de subcadenas en el SVG.
- **Estado actual:**
  - Todos los monolitos `> 1.500` líneas (`proceso.rs`, `lineal.rs`, `algos.rs`, `recursion.rs`, `objetos.rs`, `structural.rs`, `plots.rs`, `chem.rs`, `inorganica.rs`, `industrial.rs`) fueron divididos en submódulos temáticos: **`0` archivos `.rs` superan `1.500` líneas** (máximo actual: `1.442`).
  - Los solvers algorítmicos y físico-químicos (`chem::*`, `disposicion_struct`, `construir_arbol`, `rutear`, `resolver_complejidad` → `ModeloComplejidad`, `resolver_cost_table` → `ModeloCosto`, `resolver_perfil_energia` → `ModeloPerfilEnergia`, `resolver_vsepr` → `ModeloVsepr`) cuentan con tests unitarios sobre su modelo resuelto independientes del SVG, con **`0` diffs visuales** en los `323` archivos del manual y fixtures.

#### 3.2 Extracción de motores compartidos basada en duplicación real (Regla de 2+ consumidores) — ✅ Implementado (`55e0e61` + `dibu_core::{simbolos,tabla}`)
- **Causa raíz:** Varios dominios ya reimplementan la misma geometría o álgebra de grafos por separado, y la expansión hacia `>200` tipos multiplicará esa divergencia si no se consolidan primitivas transversales en crates internos o en `dibu-core`.
- **Estado actual:**
  1. **Motor de layout de árboles jerárquicos (`dibu_core::arbol`):** ✅ implementado y consumido por los `4` clientes (`call_tree` en `dibu-cs`, `avl`/`heap` en `dibu-comp`, `fault_tree` y `attack_tree` en `dibu-control`).
  2. **Motor tabular (`dibu_core::tabla`):** ✅ consumido por los `7` módulos tabulares de `dibu-comp` (`dp_table`, `dijkstra`, `truth_table`, `cache`, `cpu_scheduling`, `subnetting`, `transaction_schedule`) y por `dibu-cs::common::tabla` (`anchos_columnas_texto` para `cost_table`, `trace_table`, etc.).
  3. **Simbología ISA-5.1 compartida (`dibu_core::simbolos`):** ✅ `burbuja_isa` y `partir_tag_isa` extraídas y consumidas por `instrumentation` (`dibu-control`) y `process` (`dibu-sheet`) con `0` diffs visuales.
  4. **Motor de redes serie-paralelo:** diferido intencionalmente por regla de 2+ consumidores / guardarraíl #2 (`circuit` en `dibu-math` es hoy el único consumidor hasta incorporar `rbd`).

#### 3.3 Índice espacial para cruces de líneas y paralelismo multi-hilo en CLI — ✅ Implementado (`08d4271`, `707c8f7`)
- **Causa raíz:** `trazado_con_saltos` (`crates/dibu-sheet/src/proceso/ruteo.rs`) busca intersecciones en $O(S^2)$ contra todos los tramos previos, y `dibu sync-md` / `dibu render` procesan bloques en un único hilo.
- **Solución:**
  1. `IndiceTramos` en `proceso/ruteo.rs` indexa segmentos horizontales y verticales ordenados para consultar cruces ortogonales y encimados en $O(\log S + k)$ y elimina la clonación de obstáculos por línea.
  2. `rayon` en `dibu-cli` paraleliza `render`, `sync-md` y ráfagas de hasta `64` líneas en `batch` preservando orden determinista.
- **Checkpoint medible:** `stress_planta_generada_escala` bajó de `0.33s` a `0.10s` (`-70%`, superando el objetivo `>= 40%`); tests de workspace y `generar.py --verificar` en verde.

---

### Fase 4: Escala >200 Tipos y Salida Profesional (Largo plazo)

#### 4.1 Namespaces por dominio con alias planos retrocompatibles — ✅ Implementado (`c175c65`)
- **Causa raíz:** Con `>200` tipos en `10+` disciplinas, el espacio plano de `type` producirá colisiones semánticas (p. ej. `complex` en química inorgánica vs variable compleja, `network` en redes IP vs grafos eléctricos).
- **Solución:**
  1. `Registro::en_dominio` registra cada tipo bajo su dominio (`cs`, `comp`, `control`, `chem`, `math`, `sheet`), habilitando tanto `dominio/tipo` como el alias plano retrocompatible en `render`, `disponer`, `esquema`, `validar`, `dibu schema --type` y `dibu list-types --qualified` / `--aliases`.
- **Checkpoint medible:** `schema_y_validacion::namespaces_dominio_tipo_y_alias_planos_son_identicos` verifica `0` colisiones en `80` pares y paridad byte a byte entre `type: array` y `type: cs/array`. *(Pendiente menor: emitir `"enum": [alias, calificado]` en `properties.type` de `esquema_json_tipo` para que `yaml-language-server` acepte ambos).*

#### 4.2 Perfiles normativos de cajetín (`page`) y exportación profesional a PDF vectorial — ✅ Implementado con pendiente documental (`2218322`, `75ab04d`)
- **Causa raíz:** `crates/dibu-sheet/src/pagina.rs` fijaba una única geometría (`180×32 mm`) con rótulos en español y `dibu-cli` sólo emitía `.svg`.
- **Solución:**
  1. Incorporados `page.titleBlock.profile` (`iso`, `iram`, `ieee`/`ansi`, `compact`, `audit`), `lang: es | en` y `customFields: [{label, value}]` en `crates/dibu-sheet/src/pagina.rs`.
  2. Exportación vectorial directa a PDF (`dibu render --format pdf`) detrás de la feature `pdf` (`svg2pdf`, exclusiva de `dibu-cli`).
- **Checkpoint medible:** `perfiles_normativos_cajetin_y_custom_fields` (en `laminas.rs`) y `render_pdf_respeta_dimensiones_fisicas_en_mm` (verificando `/MediaBox` exacto de `297×210 mm` para A4 y `420×297 mm` para A3) en verde. *(Pendiente menor: documentar `profile`, `lang` y `customFields` en `docs/manual/datos/paginas/pagina-completa.md` y sumarlos a `_CLAVES_TITLEBLOCK` en `docs/manual/datos/agentes/validar.py`).*

---

### Fase 5: Base Común y Vistas Derivadas ("Single Source of Truth" Multi-Diagrama) — ✅ Implementado

#### 5.1 Contexto compartido (`defaults`, `defs`, `$ref`, `extends`) e invalidación canónica en `sync-md` — ✅ Implementado
- **Causa raíz:** En `crates/dibu-core/src/lib.rs:658-661`, `leer_bloques` reconoce `{blocks: [...]}`, pero descarta el resto del objeto raíz (`obj.remove("blocks")`). Esto fuerza a copiar y pegar la misma función de transferencia en `5` diagramas de control (`fixtures/diagramas_control.yaml`), el mismo lote de procesos en varios algoritmos de planificación (`fixtures/kitchen_sink/kitchen_sink.yaml:1753-1785`), el mismo `page.titleBlock` en todas las láminas de un proyecto, o el bloque entero para generar la variante `blank: true` de un examen. Además, `nombre_svg` calcula el SHA-1 sobre el texto crudo de cada bloque Markdown aislado, por lo que un cambio en datos compartidos no invalidaría `estructura-<hash>.svg`.
- **Solución:**
  1. Preservar en `leer_bloques` las claves de nivel documento `{defaults?, defs?, blocks: [...]}`:
     - `defaults`: valores base fusionados en todos los bloques del documento (p. ej. `theme`, `page.titleBlock: {company, project, drawnBy}`).
     - `defs`: diccionario de fragmentos con nombre reutilizables mediante punteros JSON Reference (`$ref: "#/defs/planta_g1"`, RFC 6901) acíclicos y con cota de profundidad.
     - `extends: <id_bloque>`: hereda un bloque previo del mismo documento aplicando overrides puntuales (p. ej. `{id: ej1_alumno, extends: ej1_clave, blank: true}` o cambiar `algorithm: rr` sobre los mismos `processes`).
  2. En documentos Markdown/MyST/Typst, admitir bloques declarativos `type: defs` (que acumulan definiciones en la sesión sin emitir SVG) y permitir en el host (`dibu-cli`, plugin Node de `dibu-myst`, `#read()` en `dibu-typst`) pre-cargar archivos externos (`imports: ["modelo.yaml"]`) en `defs` antes de invocar `dibu-core`/`dibu-wasm`, conservando `0` imports de filesystem en `dibu_wasm.wasm`.
  3. Calcular `nombre_svg` sobre la representación canónica **ya expandida** del bloque para que cualquier edición en `defs` o `defaults` regenere automáticamente los SVGs afectados en `dibu sync-md`.
- **Checkpoint medible:** Un único archivo `{defaults, defs, blocks}` genera clave docente + versión `blank` + múltiples vistas sin repetir datos; modificar un valor en `defs` actualiza el hash `estructura-<sha1>.svg` detectado por `dibu sync-md --verificar`.

#### 5.2 Proyectores de dominio ("Un Modelo → Múltiples Vistas") y subcomando `dibu expand` — ✅ Implementado
- **Causa raíz:** Las referencias `$ref` resuelven sub-árboles con idéntica estructura sintáctica, pero distintos tipos de diagrama representan facetas diferentes de una misma entidad real (por ejemplo, en una planta industrial —como los `14` diagramas de `docs/industrial.md:3`— un mismo equipo o instrumento participa con su topología en `process`, sus bornes en `loop_diagram`, sus enclavamientos en `cause_effect`, su tasa $\lambda$ en `fault_tree`, su motor/barra en `single_line` y su zona en `ics_zone`).
- **Solución:**
  1. Introducir modelos compartidos tipados en `defs` y funciones puras de proyección registradas en `dibu-core` (`ProyectorFn = fn(&Value, &Bloque) -> Result<Bloque, ErrorDiagrama>`) invocadas mediante `fromModel: {source: "#/defs/...", ...filtro}`, que transforman el modelo común en un `Bloque` estándar antes de pasar a `Spec` → `Solver` → `Renderer` (**3.1**):
     - **Modelo de Sistema de Control (`control_system`):** una única planta `G(s)`, controlador `C(s)` y sensor `H(s)` proyecta `block_diagram`, `time_response`, `bode`, `nyquist`, `pole_zero` y `root_locus`.
     - **Modelo de Planta Industrial (`plant_model`):** un catálogo único de `equipment`, `instruments`, `streams`, `interlocks`, `buses` y `zones` proyecta láminas `process` / `instrumentation` filtradas por `area`, matrices `cause_effect`, lazos `loop_diagram` filtrados por `loop`, unifilares `single_line`, árboles `fault_tree` (tomando `lambda`/`voting` del catálogo) y `ics_zone`.
     - **Modelo Digital / Estructuras (`boolean_fn`, `key_sequence`):** una única función lógica proyecta `truth_table`, `karnaugh` y `logic_circuit`; una misma secuencia de operaciones proyecta `tree`, `avl`, `bplus_tree`, `heap` y `hash_table`.
  2. Agregar `dibu expand <archivo>` en `dibu-cli` (y `dibu_expand` en `dibu-wasm`) para emitir el YAML/JSON plano ya proyectado y autocontenido de cualquier bloque (habilitando enlaces «Abrir en el editor» independientes e inspección directa).
- **Checkpoint medible:** A partir de `1` `plant_model` compartido se renderizan sin duplicar tags al menos `5` tipos distintos (`process`, `cause_effect`, `loop_diagram`, `single_line`, `fault_tree`), y `dibu expand` produce bloques planos que renderizan byte a byte el mismo SVG.

#### 5.3 Validación cruzada de integridad referencial inter-diagrama — ✅ Implementado
- **Causa raíz:** En documentación técnica multi-lámina, el defecto más frecuente es la deriva de identificadores y especificaciones entre planos (un sensor figura como `PSHH-051A` con `SIL 2` en el P&ID, como `PSHH-051` en la Matriz Causa-Efecto, con otra bornera en el Diagrama de Lazo o con distinta potencia en el Unifilar).
- **Solución:**
  1. Implementar un pase de auditoría de conjunto (`Registro::validar_conjunto`) sobre todos los bloques que referencian un mismo `defs` / `model`:
     - Verifica existencia de todo `id`/`tag` referenciado en diagramas satélite contra el catálogo maestro.
     - Verifica coherencia de atributos compartidos (`sil`, `voting`, `zone`, `bus`, `voltage`, unidades) y reporta entidades huérfanas (declaradas en el modelo pero no cubiertas por ningún plano cuando se pide `--check-coverage`).
  2. Integrar los hallazgos con los `Span` (`línea:columna`) de **2.2** tanto en `dibu render --strict` como en `dibu-wasm`.
- **Checkpoint medible:** Suite de tests de integración donde alterar un `tag`, `sil` o `bus` en un diagrama secundario respecto del modelo base hace fallar `dibu render --strict` indicando ambos archivos/líneas en conflicto.

---

### Fase 6: Lazy Load WebAssembly en Bloques (`dibu-web` y `dibu-myst`) — ⬜ Pendiente

> **Condición de activación y dependencia con Fase 5:** Hoy `dibu_wasm.wasm` completo (`79` tipos) mide `2,3 MB` crudo / `789,3 KB` gzip. En `wasm32-unknown-unknown` stable cada `.wasm` separado incluye su propia memoria lineal y su copia de `std` + `dibu-core` + `serde_json` + parser YAML (`~140–180 KB` gzip de piso fijo por bloque), y `dibu-typst` requiere un único `.wasm` estático sin red. Por eso esta fase se ejecuta **después de las Fases 1.2, 4.1 y 5.2** y se activa en producción para `dibu-web` / `dibu-myst` cuando el monolito supere **`~1,5 MB` gzip** (`~150+` tipos) o se incorpore una familia con solvers pesados.

#### 6.1 Partición de `dibu-wasm` por Cargo features (`dibu_core.wasm` + shards + monolito Typst) — ✅ Implementado
- **Causa raíz:** `crates/dibu-wasm/Cargo.toml:23-30` enlaza de forma incondicional todas las familias (`dibu-cs`, `dibu-control`, `dibu-chem`, `dibu-comp`, `dibu-math`), impidiendo compilar módulos `.wasm` por dominio o un coordinador liviano sin renderizadores.
- **Solución:**
  1. Replicar en `crates/dibu-wasm/Cargo.toml` las features opcionales por familia (`cs`, `comp`, `control`, `chem`, `math`, y futuras disciplinas), manteniendo `default = ["abi-c", "cs", "comp", "control", "chem", "math"]` para que el build estándar de `dibu-typst` siga produciendo el módulo único completo.
  2. Compilar en el pipeline de release WASM:
     - **`dibu_core.wasm`** (`--no-default-features --features abi-c`): expone únicamente `dibu_parse`, `dibu_expand` (Fase **5.2**), `dibu_validate` (Fase **2.3**), `dibu_themes` y `dibu_stack` (`crates/dibu-wasm/src/lib.rs:105-114`), sin enlazar ninguna familia gráfica.
     - **`dibu_<familia>.wasm`** (`--no-default-features --features abi-c,<familia>`): un módulo C-ABI sin imports por dominio (`WebAssembly.Module.imports(m).length == 0`), apoyado en el corte previo `dibu-math` → `dibu-comp` (**1.2**) para que los shards sean ortogonales.
- **Checkpoint medible:** `dibu_core.wasm` pesa `< 160 KB` gzip, ningún shard `dibu_<familia>.wasm` declara imports WASM externos y el artefacto monolítico por defecto para `dibu-typst` pasa intacto el test de CI (`.github/workflows/ci.yml:98-110`).
- **Resultado medido (`[profile.wasm]` con `opt-level = "z"`, `lto = true`, `panic = "abort"`, sin `wasm-opt`):**
  - `dibu_core.wasm`: `370,9 KB` crudo / **`136,6 KB` gzip** (`< 160 KB` ✅), `0` imports.
  - Shards (`0` imports todos): `dibu_math` (`212,2 KB` gzip, `8` tipos), `dibu_comp` (`261,9 KB` gzip, `18` tipos), `dibu_control` (`294,2 KB` gzip, `15` tipos), `dibu_chem` (`307,0 KB` gzip, `21` tipos), `dibu_cs` (`312,2 KB` gzip, `17` tipos).
  - Monolítico (`dibu_wasm.wasm`): `2.152,2 KB` crudo / **`712,4 KB` gzip**, `79` tipos, `0` imports.
  - Release (`.github/workflows/release.yml`): publica tanto `dibu-<version>.wasm` (monolítico) como `dibu-wasm-shards-<version>.tar.gz` (optimizado con `wasm-opt -Oz`).

#### 6.2 `manifest.json` autogenerado y router JS con carga streaming y apilado multi-shard — ✅ Implementado (con desvío de tamaño en carga fría)
- **Causa raíz:** Un bloque YAML que usa herencia o proyecciones de Fase **5** (`extends`, `fromModel`) puede no revelar su `type` efectivo ni sus datos completos hasta expandirse, y un mismo fence Markdown (```` ```estructura ````) puede apilar verticalmente bloques pertenecientes a shards distintos (p. ej. un `circuit` de `math` seguido de un `block_diagram` de `control`).
- **Solución:**
  1. Emitir durante el build (`scripts/build_wasm_shards.mjs`) un `manifest.json` estático que mapee cada `dominio/tipo` y cada alias plano (**4.1**) al archivo `dibu_<familia>-<hash>.wasm` correspondiente.
  2. Implementar el cliente JS unificado (`crates/dibu-wasm/js/router.mjs`, compartido por `dibu-web` y `dibu-myst`):
     - Carga inicialmente sólo `dibu_core.wasm` + `manifest.json`.
     - Ejecuta `dibu_expand` en `dibu_core.wasm` para resolver `defaults`/`defs`/`$ref` (conservando `fromModel` para que el shard destinatario proyecte) y obtener la lista de bloques planos con su `type` canónico.
     - Para cada familia requerida no cargada aún, invoca `WebAssembly.instantiateStreaming(fetch(url))` en paralelo y cachea la `WebAssembly.Instance` en un `Map`.
     - Despacha cada bloque plano a `dibu_render_theme` en su shard respectivo y, cuando un fence contiene varios bloques, ensambla los SVGs resultantes llamando a `dibu_stack` en `dibu_core.wasm` y calcula el nombre `estructura-<sha1>.svg` sobre el bloque expandido (**5.1**).
- **Checkpoint medible:** Carga inicial en frío de `dibu-web` `< 250 KB` gzip para renderizar el primer diagrama; un fence Markdown mixto con bloques de `3` familias distintas produce en modo sharded exactamente el mismo SVG byte a byte que el binario monolítico `dibu sync-md`.
- **Resultado medido y desvío:**
  - `scripts/test_wasm_shards.mjs` (ejecutado en CI y release) verifica carga diferida exacta de `[control, cs, math]`, paridad **byte a byte** contra `dibu sync-md` nativo y contra `dibu_wasm.wasm` monolítico tanto en fence mixto (`estructura-3d81871abcb6.svg`, `9.157` bytes) como en composición Fase 5 con `fromModel` (`estructura-3b5ba46d5166.svg`, `6.039` bytes), render con theme `"dark"` y `validate()` multi-shard con `crossWarnings` de integridad referencial. (Nota: gráficos con trascendentales `log10`/`powf` como `bode` pueden diferir `0,1 px` entre `libm` de `glibc` nativo y `compiler_builtins` de `wasm32-unknown-unknown`, pero mantienen paridad byte a byte contra el monolítico WASM).
  - **Desvío de carga fría (`core + 1 shard`, sin `wasm-opt`):** `348,8 KB` (`math`) a `448,8 KB` (`cs`) gzip, superior al objetivo original `< 250 KB` gzip porque cada shard autónomo sin imports duplica `dibu-core` + `saphyr` + `serde_json` (`~137 KB` gzip). Aun así reduce la transferencia inicial entre **`37%` y `51%`** frente al monolítico (`712,4 KB` gzip), y en `release.yml` se aplica `wasm-opt -Oz` adicional.

---

## 4. Guardarraíles Arquitectónicos (Propuestas Descartadas o Condicionadas)

Para sostener la expansión sin introducir complejidad accidental, se fijan tres límites explícitos basados en la arquitectura real de Rust/WASM:

1. **No implementar un "lazy registry" en memoria Rust:** `Registro` guarda punteros `fn(&mut Lienzo, &Bloque)` de `8` bytes (`~1,6 KB` para `200` tipos). Diferir la inserción en el `BTreeMap` no evita que el linker incluya el código máquina en el binario nativo ni ahorra un solo byte en `dibu_wasm.wasm`. La carga perezosa real sólo ocurre a nivel de **features de compilación** (CLI) y **carga dinámica de shards `.wasm` separados en JS** (Fase **6**).
2. **No pre-construir solvers para dominios con `0` tipos actuales (YAGNI):** Motores específicos como un *integrador de ecuaciones de Bateman* (`decay_chain`, `xenon_transient`, `fuel_burnup`) o un *motor de esquemas relacionales/clausura funcional* (`er_diagram`, `fd_closure`, `rel_algebra`) **no** deben agregarse a `dibu-core` por adelantado. Se implementan primero dentro de su crate de dominio con el patrón de 3 capas (**3.1**) y sólo se extraen como motor compartido al incorporar el segundo tipo que los reutilice (**3.2**).
3. **No fragmentar el workspace en >12 crates vacíos antes de tiempo:** Crear hoy paquetes vacíos para disciplinas futuras (`nuclear`, `bio`, `geo`, `civil`, `mech`) penaliza la resolución de Cargo y el mantenimiento de CI. Un nuevo crate de familia se abre recién cuando una disciplina supera `~8–10` tipos propios o requiere dependencias matemáticas pesadas aislables por feature.
4. **No convertir el modelo compartido en un motor de plantillas Turing-completo:** La Fase **5** no debe introducir expresiones arbitrarias, bucles ni scripting (estilo Jinja2/Jsonnet) dentro del YAML. Toda composición debe limitarse a `$ref` acíclicos finitos, `extends` determinístico y proyectores tipados en Rust (`ProyectorFn`) cuya salida siempre pueda materializarse a bloques YAML planos mediante `dibu expand`.

---

## 5. Resumen de Priorización y Estado

| Estado | Prioridad | Iniciativa | Esfuerzo | Riesgo | Valor principal |
| :---: | :---: | :--- | :---: | :---: | :--- |
| ✅ | **P0** | **1.1** Compuertas `rustfmt` + `clippy -D warnings` en CI | Bajo | Muy bajo | Frena acumulación de deuda sintáctica y bugs triviales. |
| ✅ | **P0** | **1.2** `dibu_core::lectura` y corte `dibu-math` → `dibu-comp` | Bajo | Bajo | Limpia el DAG de crates y unifica lectura con `!blank`. |
| ✅ | **P1** | **1.3** `DisponerFn` en `Registro` y feature `layout` independiente | Bajo | Bajo | Habilita `dibu layout` en builds modulares y simplifica nuevos layouts. |
| ✅ | **P1** | **2.1** `ContextoRender` explícito (remoción de `thread_local!`) | Medio | Medio | Desbloquea paralelismo seguro y simplifica tests concurrentes. |
| ✅ | **P1** | **2.2** Migración `serde_yaml` → `saphyr` con `Span` de error | Medio | Medio | Remueve dependencia archivada y agrega `línea:columna` a errores. |
| ✅ | **P1** | **2.3** JSON Schema autogenerado desde Rust + validación en WASM | Medio | Bajo | Autocompletado estándar en web/IDE, agentes IA y fin de regex en `generar.py`. |
| ✅ | **P2** | **3.1** Partición `< 1.500 L` en 3 capas (`Spec` → `Solver` → `SVG`) | Medio | Bajo | `0` archivos `> 1.500 L` y solvers algorítmicos/químicos testeados sin SVG. |
| ✅ | **P2** | **3.2** Motores comunes (`arbol`, `tabla`, `simbolos` ISA-5.1) | Medio | Bajo | Unifica `4` layouts de árboles, tablas `dibu-comp`/`dibu-cs` y burbujas ISA-5.1 (serie-paralelo diferido por YAGNI). |
| ✅ | **P2** | **5.1** Contexto compartido (`defaults`, `defs`, `$ref`, `extends`) + hash expandido | Medio | Bajo | Evita duplicar datos entre ejercicios/vistas y mantiene `sync-md` exacto. |
| ✅ | **P2** | **4.1** Namespaces `dominio/tipo` + tabla de alias planos | Bajo | Muy bajo | Evita colisiones semánticas al escalar a `>200` tipos manteniendo retrocompatibilidad. |
| ✅ | **P3** | **5.2** Proyectores de dominio (`1` modelo → `N` vistas) + `dibu expand` | Medio | Bajo | Genera suites coherentes (control, planta industrial, digital) desde una base única. |
| ✅ | **P3** | **5.3** Validación cruzada de integridad referencial inter-diagrama | Bajo | Muy bajo | Detecta deriva de tags, `SIL`, bornes y buses entre planos de un mismo proyecto. |
| ✅ | **P3** | **3.3** Índice ortogonal de cruces + paralelismo con `rayon` en CLI | Bajo | Bajo | `-70%` en `stress_planta_generada_escala` y lotes paralelos en CLI. |
| ✅ | **P3** | **4.2** Perfiles de cajetín (`ISO`/`IRAM`/`IEEE`) y salida PDF vectorial | Medio | Bajo | Extiende `page` a normas regionales/bilingües y ploteo profesional directo. |
| ✅ | **P3** | **6.1** Partición de `dibu-wasm` (`dibu_core.wasm` + shards + monolito Typst) | Bajo | Bajo | `dibu_core.wasm` (`136,6 KB` gzip) + `5` shards sin imports; monolito (`712,4 KB` gzip) y tarball de shards en `release.yml`. |
| ✅ | **P3** | **6.2** `manifest.json` + router JS streaming y apilado multi-shard | Medio | Bajo | `router.mjs` con `fromModel`, `crossWarnings` y paridad byte a byte en CI; carga fría `348,8–448,8 KB` gzip (`-37%` a `-51%`). |
| ✅ | **P0** | **7.1** Exit code estricto en `dibu render`, fachada `dibu-core/src/lib.rs` (`114 L`) y paridad JSON Schema/`validar.py` | Bajo | Muy bajo | Exit `!= 0` ante fallos parciales, `lib.rs` en `114 L` (`blancos.rs`, `lienzo.rs`, `registro.rs`) y `"enum": ["<alias>", "<dominio>/<alias>"]`. |
| ✅ | **P1** | **7.2** Migración de `123` `ancho_texto` a `c.ancho_texto` y `#![warn(clippy::unwrap_used)]` | Medio | Bajo | `0` llamadas libres a `ancho_texto` donde existe `&Lienzo`; `0` `.unwrap()` en producción en `dibu-core` y `dibu-wasm`. |
| ✅ | **P2** | **7.3** Validaciones anidadas en `esquema.rs`, símbolos ISO 10628 compartidos y `schemas/` en release | Medio | Bajo | `page`/`titleBlock`/`process` validados en Rust, `5` símbolos ISO 10628 en `dibu_core::simbolos` y `dibu-schemas-<ver>.tar.gz` en `release.yml`. |
| ⬜ | **P0** | **8.1** Zero-panic en todo el workspace (`65` `.unwrap()` → `0` y `[workspace.lints.clippy]`) | Medio | Bajo | Elimina riesgo de abortar instancias WASM desde shards de familia (`dibu-comp`, `dibu-control`, `dibu-cs`, `dibu-chem`, `dibu-math`). |
| ⬜ | **P1** | **8.2** Features opcionales en `dibu-core` (`disposicion` fuera de WASM) y poda de exports en shards | Bajo | Bajo | Excluye `1.349 L` de `disposicion.rs` de todos los módulos WASM y achica la carga fría `core + 1 shard`. |
| ⬜ | **P1** | **8.3** Descomposición de `dibu-cli/src/main.rs` (`459 L`) y top `5` funciones `> 500 L` | Medio | Bajo | Divide el CLI por subcomando y baja `trazar_equipo`, `dibujar_proceso`, `render_alcances`, `render_spectrum` y `render_kinetics` a `< 250 L`. |
| ⬜ | **P2** | **9.1** Paridad tipográfica `100%` en `41` medidores puros (`Tipografia::ancho_texto`) | Bajo | Muy bajo | Garantiza que tablas, objetos y bloques respeten `typography.scale != 1.0` incluso fuera de `&Lienzo`. |
| ⬜ | **P2** | **9.2** Puertos/atributos de `process` en Rust y reducción de `validar.py` (`545 L` → `< 80 L`) | Medio | Bajo | Elimina la última fuente de verdad duplicada en Python delegando en `dibu validate --json`. |
| ⬜ | **P2** | **9.3** Gradientes multi-stop (`Shading`) y `ClipPath` (`W n`) en `pdf.rs` + tests PDF | Medio | Bajo | Cierra las limitaciones vectoriales de exportación PDF (`LinearGradient`/`RadialGradient`/`ClipPath`). |
| ⬜ | **P3** | **10.1** Cobertura homogénea en `dibu-plot`/`dibu-math`/`dibu-comp` y tests CLI (`render`/`batch`) | Medio | Muy bajo | Eleva crates con baja densidad de tests (`2–14`) y blinda exit codes de CLI ante regresiones. |
| ⬜ | **P3** | **10.2** Fuzzing / property-based testing sobre YAML, `$ref`, `apilar_svgs` y límites anti-DoS | Medio | Bajo | Verifica robustez ante entradas maliciosas o patológicas en CLI y navegador WASM. |

---

## 6. Auditoría Post-Fase 5: Desvíos, Deuda Remanente y Fase 7 de Endurecimiento

**Snapshot auditado:** `130` archivos `.rs`, `80.063` líneas, `0` archivos `> 1.500 L`, `0` vulnerabilidades/avisos en `cargo audit --deny warnings`.

| Prio | Ítem | Fase origen | Tipo | Evidencia medida y detalle concreto |
| :---: | :--- | :---: | :---: | :--- |
| **P0** | **`dibu render` devuelve exit `0` con fallos parciales** | CLI | Bug / Deuda | En `crates/dibu-cli/src/main.rs`, `Cmd::Render` retorna `ExitCode::SUCCESS` si `escritos > 0`, ocultando bloques fallidos en el mismo YAML. |
| **P0** | **`ancho_texto` libre ignora `Theme::typography` (`96,5%`)** | 2.1 | Deuda | `167` llamadas a `ancho_texto(...)` libre vs `6` a `c.ancho_texto(...)` en producción. Cajas y columnas se subdimensionan si `typography.scale != 1.0`. |
| **P1** | **`dibu-core/src/lib.rs` al límite (`1.486` L)** | 1–5 | Deuda | A `14` L del techo de `1.500 L`; mezcla `Lienzo`, `Registro`, `!blank` y `apilar_svgs`. Extraer a `lienzo.rs`, `blancos.rs` y `registro.rs`. |
| **P1** | **Superficie de pánicos en producción (`75` `.unwrap()`)** | General | Riesgo | `75` `.unwrap()` fuera de tests en `23` archivos (`disposicion.rs`: `10`, `estructuras.rs`: `9`, `main.rs`: `9`, `plc.rs`: `7`, `so.rs`: `7`). En WASM abortan la instancia. |
| **P1** | **Validación de campos anidados aún en Python (`545` L)** | 2.3 / 4.2 | Pendiente | `docs/manual/datos/agentes/validar.py` mantiene reglas de `page`, `titleBlock` y puertos ausentes en `esquema.rs`, y no incluye `profile`/`lang`/`customFields` en `_CLAVES_TITLEBLOCK`. |
| **P1** | **`properties.type` en JSON Schema** | 2.3 / 4.1 | Pendiente | `esquema_json_tipo` emite `"const": "<alias>"`; cambiar a `"enum": ["<alias>", "<dominio>/<alias>"]` para validar ambos en `yaml-language-server`. |
| **P2** | **Funciones monolíticas (`467–842` L) y equipos ISO duplicados** | 3.1 / 3.2 | Deuda | `trazar_equipo` (`842 L`), `dibujar_proceso` (`787 L`), `render_alcances` (`605 L`), `render_union` (`591 L`), `dibujar_equipo` (`477 L`). Los equipos ISO 10628 siguen duplicados entre `dibu-sheet` y `dibu-control`. |
| **P2** | **`pdf.rs` sin gradientes multi-stop ni `<image>`** | 4.2 | Limitación | `crates/dibu-cli/src/pdf.rs` toma sólo el primer stop de `LinearGradient`/`RadialGradient` e ignora `Node::Image`. |
| **P2** | **Publicación de `schemas/*.schema.json` en release** | 2.3 | Pendiente | `dibu schema --out-dir` ya existe en CLI, pero `.github/workflows/release.yml` no adjunta los `.schema.json` al release. |
| **P3** | **`molecule` fuera de `Registro::disponer`** | 1.3 | Desvío | `dibu_chem::general::structural::disponer` devuelve `Vec<Ajuste>` (`from`/`angle`/`center`/`start`) y no `Vec<Posicion>`, por lo que `layout.rs` mantiene su rama dedicada. |
| **P3** | **Motor serie-paralelo diferido** | 3.2 | Desvío (YAGNI) | `circuit` (`dibu-math`) sigue siendo el único consumidor; se extraerá al incorporar `rbd` (guardarraíl #2). |

### Checkpoints de Fase 7 (Endurecimiento) — ✅ Implementado

- **7.1 (✅):** `dibu render` devuelve código `!= 0` ante cualquier bloque fallido en un YAML multi-bloque; `crates/dibu-core/src/lib.rs` reducido a **`114` líneas** (`< 150`); `validar.py` acepta `profile`/`lang`/`customFields` y `esquema_json_tipo_calificado` emite `"enum": ["<alias>", "<dominio>/<alias>"]`.
- **7.2 (✅):** **`0`** llamadas a `ancho_texto(...)` libre donde exista `&Lienzo` (`123` llamadas migradas en `36` archivos; las `41` restantes viven en solvers puros sin `&Lienzo`); `#![cfg_attr(not(test), warn(clippy::unwrap_used))]` limpio en `dibu-core` y `dibu-wasm` (`0` `.unwrap()` en producción).
- **7.3 (✅):** validaciones anidadas (`page`, `page.titleBlock`, `process`) portadas a `dibu-core::esquema`; `5` símbolos ISO 10628 comunes (`tanque_iso`, `recipiente_iso`, `bomba_iso`, `intercambiador_iso`/`intercambiador_carcasa_tubos_iso`, `valvula_monio_iso`) compartidos en `dibu_core::simbolos` y usados por `dibu-sheet` y `dibu-control`; `release.yml` publica `dibu-<ver>.schema.json` y `dibu-schemas-<ver>.tar.gz`. *(Remanente menor no bloqueante: gradientes multi-stop/`Node::Image` en `pdf.rs` y retiro final de `validar.py`).*

---

## 7. Auditoría Post-Fase 7 y Fases Siguientes (8–10)

**Snapshot auditado (`HEAD` post-Fase 7):** `133` archivos `.rs`, `80.572` líneas totales, `357` `#[test]`, `0` archivos `> 1.500 L`, `10` bloques `unsafe` (todos concentrados en el puente C-ABI de `crates/dibu-wasm/src/lib.rs`), `0` vulnerabilidades/avisos en `cargo audit --deny warnings`.

| Prio | Punto flojo / Oportunidad | Evidencia medida exacta | Fase destino |
| :---: | :--- | :--- | :---: |
| **P0** | **`65` `.unwrap()` en producción fuera de `dibu-core`/`dibu-wasm`** | `dibu-comp`: `27` (`estructuras.rs:9`, `so.rs:7`, `arquitectura.rs:3`), `dibu-control`: `13` (`plc.rs:7`, `pid.rs:3`), `dibu-cli`: `10` (`main.rs:9`), `dibu-cs`: `7` (`objetos/render.rs:3`), `dibu-sheet`: `4`, `dibu-chem`: `3`, `dibu-math`: `1`. En WASM (`panic = "abort"`), cualquier `.unwrap()` en un shard aborta la instancia. | **8.1** |
| **P1** | **`dibu-core` sin features opcionales enlaza `disposicion.rs` en WASM** | `crates/dibu-core/Cargo.toml` no tiene `[features]`; `disposicion.rs` (`1.349 L`) se compila en `dibu_core.wasm` y en los `5` shards aunque `dibu-wasm` nunca expone `layout`. Carga fría actual: `348,8–448,8 KB` gzip. | **8.2** |
| **P1** | **`35` funciones `>= 250 L` (top `5` de `530–789 L`) y `main()` de `459 L`** | `trazar_equipo` (`789 L`), `dibujar_proceso` (`787 L`), `render_alcances` (`606 L`), `render_spectrum` (`534 L`), `render_kinetics` (`530 L`), `render_matrix_dinamica` (`513 L`), `render_linked_list_inner` (`509 L`), `dibujar_molecula` (`467 L`), `main` (`459 L` en `dibu-cli/src/main.rs`). | **8.3** |
| **P2** | **`41` llamadas libres a `ancho_texto(...)` en medidores puros** | Solvers/medidores sin `&Lienzo` (`dibu-core/src/tabla.rs`, `dibu-cs/src/objetos/render.rs`, `dibu-control/src/blocks.rs`, `dibu-sheet/src/proceso/tabla.rs`, etc.) ignoran `Theme::typography.scale` y `char_width_factor`. | **9.1** |
| **P2** | **Reglas de puertos y atributos de `process` aún duplicadas en `validar.py`** | `docs/manual/datos/agentes/validar.py` (`545 L`) mantiene `_PUERTOS_POR_KIND`, `_ATRIB_EXCLUSIVOS` y `_EQUIPOS_PROCESS` fuera de Rust, obligando a sincronización manual. | **9.2** |
| **P2** | **`pdf.rs` (`298 L`) sin gradientes multi-stop, `Pattern` ni `ClipPath`** | `crates/dibu-cli/src/pdf.rs:170-186` reduce `LinearGradient`/`RadialGradient` al primer stop, ignora `Node::Image` (`L123`) y no emite `ClipPath`/`Mask`. | **9.3** |
| **P3** | **Densidad de tests desbalanceada y sin fuzzing** | `dibu-plot` (`2` `#[test]`), `dibu-wasm` (`6`), `dibu-math` (`10`), `dibu-comp` (`14`) vs `dibu-cs` (`113`) y `dibu-chem` (`89`). Sin harness de property-based/fuzzing sobre YAML, `$ref` y `apilar_svgs`. | **10.1–10.2** |

### Fase 8 — Zero-Panic en Workspace, Modularidad `dibu-core` y Descomposición de Monolitos

- **8.1 (`P0`) Zero-panic en todo el workspace:**
  - Reemplazar los `65` `.unwrap()` remanentes en producción por manejo de `ErrorDiagrama` / `if let Some` / `unwrap_or`.
  - Declarar `[workspace.lints.clippy] unwrap_used = "warn"` (con `#[cfg_attr(test, allow(clippy::unwrap_used))]` en módulos de test) para impedir regresiones en los `10` crates.
  - **Checkpoint:** `0` `.unwrap()` en código de producción en todo el workspace; `cargo clippy --workspace --lib --bins -- -D warnings` verde.
- **8.2 (`P1`) Features opcionales en `dibu-core` y poda de shards WASM:**
  - Introducir `default = ["disposicion"]` en `crates/dibu-core/Cargo.toml`; en `dibu-wasm/Cargo.toml` depender de `dibu-core` con `default-features = false` (excluyendo `disposicion.rs` de `1.349 L` del target `wasm32`).
  - Evaluar compilar shards de familia con un modo `shard` que omita exports exclusivos del coordinador (`dibu_stack`, `dibu_parse`, `dibu_themes`) conservando `dibu_render_theme`, `dibu_expand`, `dibu_validate` y `dibu_types`.
  - **Checkpoint:** reducción medible de `dibu_core.wasm` y de los `5` shards en KB gzip, manteniendo `0` imports y `test_wasm_shards.mjs` en verde.
- **8.3 (`P1`) Descomposición de `dibu-cli/src/main.rs` y funciones `> 500 L`:**
  - Extraer de `crates/dibu-cli/src/main.rs` (`459 L`) los módulos `cmd_render.rs`, `cmd_batch.rs`, `cmd_sync_md.rs` y `cmd_schema.rs`, dejando `main()` `< 120 L`.
  - Partir las `5` funciones más largas (`trazar_equipo`, `dibujar_proceso`, `render_alcances`, `render_spectrum`, `render_kinetics`) en helpers temáticos `< 250 L`.
  - **Checkpoint:** `0` funciones `> 400 L` en `dibu-cli` y en el top 5 refactorizado; `sync-md --verificar` y `docs/manual/generar.py --verificar` sin cambios visuales.

### Fase 9 — Paridad Tipográfica Total, Retiro de `validar.py` y PDF Vectorial Completo

- **9.1 (`P2`) Medición tipográfica `100%` acoplada a `Tipografia`:**
  - Agregar `Tipografia::ancho_texto(&self, texto: &str, size: f64) -> f64` en `dibu-core/src/theme.rs` y propagar `&Tipografia` a los `41` medidores puros sin `&Lienzo` (`tabla.rs`, `objetos/render.rs`, `blocks.rs`, `proceso/tabla.rs`, `flujo.rs`, `call_tree.rs`, `circuitos.rs`).
  - **Checkpoint:** `0` llamadas a `ancho_texto(...)` libre en producción en todo el workspace (manteniendo el helper sólo como alias legacy o en tests); test de regresión verificando escalado proporcional con `typography.scale = 1.4`.
- **9.2 (`P2`) Reglas completas de `process` en Rust y reducción de `validar.py`:**
  - Portar `_EQUIPOS_PROCESS`, `_PUERTOS_POR_KIND`, `_ATRIB_EXCLUSIVOS` y validación de referencias de `lines[].from/to` a `dibu-core::esquema` (o callback de validación por tipo en `Registro`).
  - Reducir `docs/manual/datos/agentes/validar.py` (`545 L`) a un wrapper `< 80 L` sobre `dibu validate --json` (o deprecarlo documentando `dibu validate`).
  - **Checkpoint:** `dibu validate` reporta puertos desconocidos y atributos exclusivos de `process` con `línea:columna`; `validar.py` `< 80 L` sin tablas duplicadas.
- **9.3 (`P2`) Exportación PDF vectorial completa (`crates/dibu-cli/src/pdf.rs`):**
  - Implementar `Shading` Type 2 (axial) y Type 3 (radial) en `pdf-writer` para gradientes multi-stop (`LinearGradient`/`RadialGradient`), soporte de `ClipPath` (`W n`) y opacidad por grupo.
  - Agregar suite de tests de integración PDF validando header `%PDF-1.7`, presencia de operadores de shading/clip y render exitoso de fixtures complejos (`composicion_fase5.yaml`, `laminas/*.yaml`).
  - **Checkpoint:** gradientes multi-stop y `ClipPath` preservados en `--format pdf`; `>= 5` tests de integración dedicados a PDF en verde.

### Fase 10 — Cobertura Homogénea y Pruebas de Robustez / Fuzzing

- **10.1 (`P3`) Cobertura unitaria homogénea y tests de regresión CLI:**
  - Elevar cobertura unitaria en los crates menos testeados: `dibu-plot` (`2` → `>= 15` tests), `dibu-math` (`10` → `>= 25`), `dibu-comp` (`14` → `>= 30`).
  - Agregar tests de integración CLI en `crates/dibu-cli/tests/` para `dibu render` con fallo parcial (verificando exit code `!= 0` de Fase 7.1), `dibu batch` en streaming y `dibu schema --out-dir`.
  - **Checkpoint:** ningún crate de librería por debajo de `15` tests unitarios/integración; todos los subcomandos CLI cubiertos por tests automáticos.
- **10.2 (`P3`) Fuzzing / property-based testing y límites anti-DoS:**
  - Incorporar tests basados en propiedades (`proptest`) o targets `cargo-fuzz` sobre `leer_documento_con_span`, `expandir_documento`, `apilar_svgs` y el parser de expresiones (`dibu-math::expr`).
  - Fijar cuotas explícitas y configurables (tamaño máximo de entrada YAML en WASM, tope de bloques expandidos tras `extends`/`fromModel`) para prevenir bombas de expansión en navegador.
  - **Checkpoint:** `10.000+` casos aleatorios sin ningún panic ni OOM en parser/compositor/apilador; tests de cuotas anti-DoS en `dibu-core` y `dibu-wasm`.
