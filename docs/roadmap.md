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
| ✅ | **P0** | **8.1** Zero-panic en todo el workspace (`65` `.unwrap()` → `0` y `[workspace.lints.clippy]`) | Medio | Bajo | `0` `.unwrap()` en prod en los `10` crates, `clippy.toml` (`allow-unwrap-in-tests = true`) y `[workspace.lints.clippy]`. |
| ✅ | **P1** | **8.2** Features opcionales en `dibu-core` (`disposicion` fuera de WASM) y poda de exports en shards | Bajo | Bajo | Feature `disposicion` desacoplada de `cs`/`comp`/`chem`/`math`/`core`; feature `coordinador` poda `-1,4` a `-3,0 KB` gzip por shard. |
| ✅ | **P1** | **8.3** Descomposición de `dibu-cli/src/main.rs` (`67 L`) y top `5` funciones `> 500 L` | Medio | Bajo | `comandos.rs` extraído (`main = 67 L`) y `0` funciones `> 400 L` en el top `5` refactorizado. |
| ✅ | **P2** | **9.1** Paridad tipográfica `100%` en `42` medidores puros (`Tipografia::ancho_texto`) | Bajo | Muy bajo | `0` llamadas libres a `ancho_texto` en prod; test de regresión con `typography.scale = 1.4`. |
| ✅ | **P2** | **9.2** Puertos/atributos de `process` en Rust y reducción de `validar.py` (`545 L` → `76 L`) | Medio | Bajo | `dibu validate [--json]` valida puertos/atributos de `process` y `validar.py` delega sin tablas duplicadas. |
| ✅ | **P2** | **9.3** Gradientes multi-stop (`Shading`) y `ClipPath` (`W n`) en `pdf.rs` + `7` tests PDF | Medio | Bajo | `ShadingType 2/3`, `StitchingFunction` multi-stop y `ClipPath` anidado en `pdf.rs` + `5` tests de integración y `2` unitarios. |
| ✅ | **P3** | **10.1** Cobertura unitaria homogénea en `dibu-plot`/`dibu-math`/`dibu-comp`/`dibu-wasm` y tests CLI (`render`/`batch`/`schema`/`validate`) | Medio | Muy bajo | Todos los crates de librería `>= 16` tests (`dibu-plot: 17`, `dibu-math: 27`, `dibu-comp: 32`, `dibu-wasm: 16`) y todos los subcomandos CLI cubiertos. |
| ✅ | **P3** | **10.2** Fuzzing / property-based testing (`11.000` casos) sobre YAML, `$ref`, `apilar_svgs`, `expr` y cuotas anti-DoS | Medio | Bajo | `11.000` casos aleatorios sin panics ni OOM; cuotas `MAX_BLOQUES_EXPANDIDOS = 256` y `MAX_INPUT_BYTES = 2 MiB`. |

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

### Fase 8 — Zero-Panic en Workspace, Modularidad `dibu-core` y Descomposición de Monolitos — ✅ Implementado

- **8.1 (`P0`, ✅) Zero-panic en todo el workspace:**
  - Eliminados los `65` `.unwrap()` en producción en `dibu-comp`, `dibu-control`, `dibu-cli`, `dibu-cs`, `dibu-sheet`, `dibu-chem` y `dibu-math`.
  - `[workspace.lints.clippy] unwrap_used = "warn"` + `clippy.toml` (`allow-unwrap-in-tests = true`) activos en los `10` crates (`cargo clippy --workspace --all-targets -- -D warnings` verde).
- **8.2 (`P1`, ✅) Features opcionales en `dibu-core` y poda de shards WASM:**
  - `crates/dibu-core/Cargo.toml` expone `default = ["disposicion"]`; `dibu-wasm`, `dibu-cs`, `dibu-comp`, `dibu-chem`, `dibu-math` y `dibu-plot` dependen con `default-features = false` (sólo `dibu-control`, `dibu-sheet` y `dibu-cli` habilitan `disposicion`).
  - `crates/dibu-wasm/Cargo.toml` suma la feature `coordinador` (`dibu_core.wasm` compila con `abi-c,coordinador`; los `5` shards sin `coordinador`). Pesos medidos sin `wasm-opt`: `dibu_core` `140,8 KB` gzip, `dibu_math` `209,2 KB` (`-3,0 KB`), `dibu_comp` `259,0 KB` (`-2,9 KB`), `dibu_control` `292,0 KB` (`-2,2 KB`), `dibu_chem` `305,1 KB` (`-1,9 KB`), `dibu_cs` `310,8 KB` (`-1,4 KB`); `test_wasm_shards.mjs` verde.
- **8.3 (`P1`, ✅) Descomposición de `dibu-cli/src/main.rs` y funciones `> 500 L`:**
  - Subcomandos extraídos a `crates/dibu-cli/src/comandos.rs` (`main()` reducido de `459 L` a **`67 L`**).
  - Top `5` funciones `> 500 L` partidas en helpers: `trazar_equipo` (`789 L` → `20 L` + 4 helpers), `dibujar_proceso` (`787 L` → `363 L` + 2 helpers), `render_alcances` (`606 L` → `< 390 L` + 4 helpers), `render_spectrum` (`534 L` → `18 L` + 4 helpers) y `render_kinetics` (`530 L` → `21 L` + 4 helpers). `0` cambios visuales en `sync-md --verificar` y `docs/manual/generar.py --verificar`.

### Fase 9 — Paridad Tipográfica Total, Retiro de `validar.py` y PDF Vectorial Completo — ✅ Implementado

- **9.1 (`P2`, ✅) Medición tipográfica `100%` acoplada a `Tipografia`:**
  - Agregado `Tipografia::ancho_texto` en `crates/dibu-core/src/theme.rs` y migrados los `42` medidores puros restantes en `11` archivos (`0` llamadas libres a `ancho_texto` en producción).
  - Test `tipografia_escala_ancho_proporcional` verifica escalado proporcional con `typography.scale = 1.4`.
- **9.2 (`P2`, ✅) Reglas completas de `process` en Rust y reducción de `validar.py`:**
  - Portados `EQUIPOS_PROCESS`, `puertos_por_kind`, `es_puerto_cardinal`, `atrib_permitido_en_kind` y validación de `lines[].from/to` a `crates/dibu-core/src/esquema.rs`.
  - Agregado subcomando `dibu validate [--json] [--check-coverage] <archivo|->` en `dibu-cli`.
  - `docs/manual/datos/agentes/validar.py` reducido de `545 L` a **`76 L`** (`< 80 L`) delegando en `dibu validate --json`; `docs/manual/generar.py --verificar` (`323` archivos) en verde.
- **9.3 (`P2`, ✅) Exportación PDF vectorial completa (`crates/dibu-cli/src/pdf.rs`):**
  - Implementados `Shading` Type 2 (axial) y Type 3 (radial) con `StitchingFunction` multi-stop (`FunctionType 3`) + `ExponentialFunction`, `ClipPath` anidado con `FillRule::EvenOdd` y `clip.transform()`.
  - `2` tests unitarios en `pdf.rs` + `5` tests de integración en `crates/dibu-cli/tests/pdf.rs` en verde.

### Fase 10 — Cobertura Homogénea y Pruebas de Robustez / Fuzzing — ✅ Implementado

- **10.1 (`P3`, ✅) Cobertura unitaria homogénea y tests de regresión CLI:**
  - Densidad elevada en todos los crates menos cubiertos: `dibu-plot` (`2` → `17` tests), `dibu-math` (`10` → `27` tests), `dibu-comp` (`14` → `32` tests), `dibu-wasm` (`6` → `16` tests).
  - Nueva suite de integración `crates/dibu-cli/tests/cli_comandos.rs` cubriendo `dibu render` con fallo parcial (exit `!= 0`), `dibu batch --strict` en streaming, `dibu schema --out-dir` y `dibu validate --json -`.
- **10.2 (`P3`, ✅) Fuzzing / property-based testing y límites anti-DoS:**
  - `11.000` casos aleatorios determinísticos sin pánicos ni OOM en `crates/dibu-core/tests/fuzz_propiedades.rs` (`4.000` sobre `leer_documento_con_span`/`expandir_documento` + `3.500` sobre `apilar_svgs`) y `crates/dibu-math/tests/fuzz_expr.rs` (`3.500` sobre `dibu_math::expr`).
  - Cuotas explícitas anti-DoS implementadas y testeadas: `MAX_BLOQUES_EXPANDIDOS = 256` en `crates/dibu-core/src/composicion.rs` y `MAX_INPUT_BYTES = 2 MiB` en `crates/dibu-wasm/src/lib.rs`.

---

### Fase 11 — Diagramas de flujo: estilo Blockly, caminos resaltados, cruces y errores en Myst — ✅ Implementado (con alcance acotado)

> **Origen:** notas de revisión sobre `flowchart` (`crates/dibu-cs/src/algos/flujo.rs`), expandidas antes de implementarlas. Las claves nuevas siguen la convención de dibu (inglés, como `blankValues` o `inkSaver`): `style`, `highlight` y `side`.
>
> **Medido antes de cambiar nada:** el diagrama de ejemplo del pedido (`11.4`) renderizaba con **`2` cruces**: (a) el carril de `return None` (`y≈480`) cortaba la rama `No` (`x≈610`); (b) el carril de `return a / b` (`y≈710`) cortaba el carril de `return None` (`x≈637`).
>
> **Estado final:** el mismo ejemplo renderiza con **`0` cruces** (test `flujo_ejemplo_dividir_seguro_sin_cruces`).

#### 11.1 Diagrama de flujo con estilo Blockly (alineado con hijitus) — ✅

- **Pedido original:** "Implementar un diagrama de flujo 'blockly' alineado con los bloques disponibles de hijitus, para poder mostrar estáticamente diagramas de este tipo."
- **Causa raíz:** `flowchart` sólo dibujaba la notación clásica (rombos, cajas y flechas). En hijitus los algoritmos son bloques con rótulos Python (`if b == 0:`, `return None`), y el diagrama estático no se parecía a lo que el alumno resuelve.
- **Solución implementada:** `style: blockly` en `flowchart` (`crates/dibu-cs/src/algos/flujo_blockly.rs`).
  - Tonos de `hijitus/src/blocks/palette.ts`, por tipo de bloque de hijitus: control `210` (`py_if`, `py_while`, `py_for`, `py_try`, `break`, `continue`), funciones `290` (`py_return`), variables `330` (`py_assign`, detectada por `=` que no es `==`, `<=`, `>=`, `!=`), y E/S `30` (`py_expr`: una llamada usada como sentencia, como `print(...)`, y las entradas). Color final con `S = 0,45` y `V = 0,50`, con el mismo cálculo que `hsvToHex`.
  - `if`/`else`, `while`, `try`/`except`/`else`/`finally` son bloques en C con su rótulo Python. `do … while` se dibuja como `while True:` con un `if not (cond): break` al final.
  - Sin flechas, no hay cruces. `start` y `end` son píldoras, como en el estilo clásico.
- **Checkpoints verificados:**
  - El ejemplo del pedido con `style: blockly` no tiene `data-arista` ni `<line>` (test `flujo_blockly_pilas_con_rotulos_python_y_colores_de_hijitus`).
  - Los colores coinciden con `hsvToHex` (test `colores_de_hijitus`).
  - `try` con `except`/`finally` y `do … while` tienen sus rótulos (test `flujo_blockly_try_y_do_while_con_rotulos_python`).
  - Sin `style`, los diagramas no cambian: pasan los tests de paridad de `dibu-cs` y `docs/manual/generar.py --verificar`.
- **Fuera de alcance por ahora:** ~~`propagate` no se dibuja en este estilo~~ → resuelto en `12.2`.
- **Revisión (tercera pasada):** los bloques tienen borde (un tono más oscuro que el relleno); cada estructura en C es un solo contorno, sin juntas entre el brazo, las barras y el pie; inicio y fin son bloques con el mismo contorno en gris neutro; y `monochrome: true` dibuja todo en blanco y negro. Tests `flujo_blockly_inicio_y_fin_son_bloques_como_los_demas` y `flujo_blockly_monocromo_sin_colores_de_categoria`.
- **Revisión (segunda pasada):** una llamada como sentencia pasó de funciones (`290`) a E/S (`30`), como `py_expr` en hijitus. Test `flujo_blockly_llamada_es_de_entrada_salida_como_en_hijitus`.

#### 11.2 Resaltar un camino en el diagrama de flujo — ✅

- **Pedido original:** "Incluir una forma de 'resaltar un camino' en diagramas de flujo."
- **Causa raíz:** no había forma de señalar la secuencia de pasos que recorre un caso concreto (por ejemplo, `b == 0`). El docente tenía que marcarla a mano o duplicar el diagrama.
- **Solución implementada:** `highlight: true` en un paso (texto, `if`, `while`, `for`, `doWhile`, `break`, `continue`, `return`).
  - Un paso resaltado usa el relleno `fill_highlight` y el trazo de acento de 2,6 px (clase `resaltado` en el SVG).
  - Un conector se resalta si **ambos** extremos lo están. Para la entrada a una rama, el extremo es el rombo y el primer paso de la rama. Para el cierre de una rama, el último paso de la rama y el rombo.
  - Una rama vacía **no** se resalta: no se sabe si es la que se recorre.
  - El inicio se resalta si lo está el primer paso; el fin, si lo está el último paso de primer nivel o algún `return` que llega a él.
  - Un `return` resaltado resalta su carril. En `style: blockly`, el bloque resaltado tiene borde de acento.
- **Checkpoints verificados:**
  - El ejemplo `if b == 0 → return None` con `highlight` en el `if` y en el `return` marca 7 elementos (test `flujo_resaltado_marca_solo_el_camino`).
  - Sin `highlight`, el SVG no cambia (paridad de los tests existentes).
  - `highlight` con un valor que no es booleano es un error de lectura (test `flujo_errores_de_estilo_highlight_y_side`).
- **Fuera de alcance por ahora:** ~~`try` no se resalta~~ → resuelto en `12.1`.

#### 11.3 Mejor reporte de errores en la integración con Myst — ✅

- **Pedido original:** "Mejorar el reporte de errores en la integración con Myst."
- **Causa raíz (medida):**
  - `dibu-wasm` (`render_md`) devolvía `line`/`column` relativos al cuerpo del bloque, sin decir qué bloque del documento falla ni de qué tipo.
  - `dibu-myst` (`nodoDiagrama`) mostraba esa línea como si fuera la del Markdown: la línea `3` del YAML aparecía como `línea 3` del `.md`.
  - `nodoError` mostraba el cuerpo entero del bloque, no el contexto del error.
  - `validarYReportar` descartaba en silencio el `error` de `validar`.
- **Solución implementada:**
  - `dibu-wasm`: los errores de `render`/`render_md` agregan `bloque` (1-based), `tipo` y `bloques` (cantidad). `render_md` identifica el primer bloque que no dibuja por sí solo.
  - `dibu-myst`: `mensajeDeError` convierte la línea del cuerpo en línea del Markdown (la valla o la directiva más el desplazamiento) y dice `bloque 2 de 3 (no_existe)`. El nodo de error muestra las líneas alrededor del error. Un `validar` con error se reporta.
- **Checkpoints verificados:**
  - `crates/dibu-wasm`: `render_md` con tres bloques y el segundo inválido reporta `bloque: 2`, `tipo` y `bloques: 3` (test `render_y_errores`).
  - `dibu-myst/pruebas/plugin.test.mjs`: un bloque en la línea 3 de una valla en la línea 4 se reporta en la línea 7 del Markdown, como `bloque 2 de 2 (no_existe)` (test `un error dice qué bloque falla…`).
  - El motor WebAssembly se recompiló para estas pruebas (`cargo build --profile wasm -p dibu-wasm --target wasm32-unknown-unknown`). `wasm-opt` no está instalado, así que el `dibu.wasm` de `dist/` del plugin no se regeneró.
- **Pendiente:** el `dibu-myst` real (mystmd) no se probó con un sitio completo; las pruebas usan árboles mdast armados a mano.

#### 11.4 Reducir los cruces del diagrama de flujo — ✅

- **Pedido original:** "Este diagrama tiene muchos cruces" (diagrama de `dividir_seguro`), con la nota: "Explora soluciones posibles para su mitigación; quizás, un 'hint' sobre el lado del que conecta o sale."
- **Causa raíz (medida):**
  - Todos los `return` salían por un carril a la derecha del diagrama, aunque estuvieran en la rama `Sí` de la izquierda: su carril cruzaba la rama `No`.
  - El orden de los carriles era el inverso del necesario: el `return` de arriba quedaba por dentro, y su tramo horizontal cortaba el vertical del de abajo.
- **Solución implementada:**
  1. **Lado automático:** un `return` sale por la izquierda si su caja queda a la izquierda del eje del diagrama. Para saberlo se hace una pasada de prueba en un lienzo descartable (las posiciones relativas no cambian al mover el eje) y el margen izquierdo se reserva sólo si hay carriles a la izquierda.
  2. **Orden de carriles:** los de arriba van por fuera, los de abajo por dentro. Ningún tramo horizontal corta el vertical de un carril más alto.
  3. **Hint:** `side: left` o `side: right` en un `return` fuerza el lado.
- **Checkpoints verificados:**
  - El ejemplo del pedido renderiza con `0` cruces (test geométrico `flujo_ejemplo_dividir_seguro_sin_cruces`, que compara los segmentos de `<line>` y `<path fill="none">`).
  - `side: right` en el `return` de la rama izquierda reproduce el cruce, y `side: left` da el mismo diagrama que el automático (test `flujo_side_explicito_gana_sobre_el_automatico`).
  - Cambió `docs/manual/estructuras/algoritmos/img/ks_cs_flowchart_return_blank.svg`: ese diagrama tiene `return` a los dos lados, y el resultado tiene un cruce menos (el de la vuelta del lazo, que es inherente).
- **Límites conocidos (pasan a la fase 12):**
  - Un carril que sale de un lazo puede cruzar la vuelta de ese mismo lazo → tarea `12.4`.
  - `break` y `continue` no tienen hint de lado → tarea `12.3`.

---

### Fase 12 — Pendientes de la fase 11 (diagramas de flujo) — ✅

> **Origen:** lo que quedó fuera de alcance al cerrar la fase 11. Cada tarea se expande con el mismo formato (causa raíz → solución → checkpoint) y se implementa por separado.

#### 12.1 Resaltar un `try` en el diagrama de flujo — ✅

- **Causa raíz:** `dibujar_try` no recibe el indicador de `highlight`: la región del `try`, sus `except` y sus conectores se dibujan siempre con el color normal, y el `highlight` sobre un `try` se ignora en silencio.
- **Solución:** pasar `resaltar` a `dibujar_try` y `region_try`. Resaltar el marco de la región y su rótulo, y los conectores de entrada y salida del `try` según la regla de la fase 11 (un extremo resaltado con el otro resaltado). Los `except` se resaltan sólo si su propio `do` lo está.
- **Checkpoints:**
  - Un `try` con `highlight: true` y su `except` resaltado produce `class="resaltado"` en el marco y en el conector de entrada.
  - Sin `highlight`, el SVG de los `try` existentes (fixtures de `dibu-cs`) no cambia.
  - **Resultado:** test `flujo_try_resaltado_marca_su_marco_y_sus_conectores`; la paridad de fixtures sigue en verde.

#### 12.2 `propagate` en el estilo Blockly — ✅

- **Causa raíz:** `propagate: true` (una excepción no capturada que sigue hacia afuera) no tiene representación en `style: blockly`; el diagrama lo omite.
- **Solución:** cuando `propagate` es verdadero, agregar después del bloque `try` un bloque `raise` de la categoría de control (`210`), como `py_raise` en hijitus si existe; si no existe, documentarlo y usar el texto `raise`.
- **Checkpoints:**
  - Un `try` con `propagate: true` en `style: blockly` produce un bloque con el texto `raise`, después del `try`.
  - Sin `propagate`, el diagrama no cambia.
  - **Resultado:** hijitus no tiene `py_raise`, así que el bloque usa el texto `raise` (categoría de control). Test `flujo_blockly_propagate_agrega_raise_despues_del_try`.

#### 12.3 Hint de lado (`side`) para `break` y `continue` — ✅

- **Causa raíz:** los carriles de `break` y `continue` se dibujan siempre a la derecha del lazo (`lazo.carril`). Si un `break` está en una rama izquierda del lazo, su carril puede cruzar la rama derecha del mismo lazo, y no hay forma de elegir el lado.
- **Solución:** aceptar `side` en `break` y `continue`, con la misma regla que `return` (lado automático por posición, `side` lo fuerza). Un carril a la izquierda del lazo reserva ancho a la izquierda, con el mismo orden de carriles de `11.4`.
- **Checkpoints:**
  - Un `break` en la rama izquierda de un lazo, con `side: left`, no cruza la rama derecha (test de cruces de `dibu-cs`).
  - Un `side` sobre un paso que no es salto da error (test de lectura).
  - **Resultado:** el diagrama de `break` y `continue` con `side: left` tiene 3 cruces, contra 5 con la derecha (`flujo_break_y_continue_con_side_left_cruzan_menos`). Por omisión, siguen yendo a la derecha, así que ningún diagrama existente cambia.

#### 12.4 Carril de `return` que cruza la vuelta de un lazo — ✅ (mínimo documentado: 1 cruce)

- **Causa raíz (medida en `ks_cs_flowchart_return_blank.svg`):** la vuelta de un lazo (`camino` de `x - m.izq + 4`) baja por todo el cuerpo del lazo, y un `return` dentro del lazo que sale por la izquierda cruza esa vuelta. Con el lado automático de `11.4`, el cruce cambia de lugar, pero no desaparece.
- **Solución a explorar:** enrutar la vuelta del lazo por el lado derecho cuando el lazo tiene un `return` a la izquierda, o desplazar el carril del `return` por debajo de la vuelta. Antes de implementar, comparar las dos opciones en los diagramas del manual y elegir la de menos cruces.
- **Checkpoints:**
  - `ks_cs_flowchart_return_blank` renderiza con 0 cruces, o con la cantidad mínima documentada si no es posible llegar a 0.
  - **Resultado:** se midieron las dos opciones. Con el lado automático (izquierda), el diagrama tiene 1 cruce, contra 2 si el `return` sale por la derecha. Llegar a 0 exige que el carril comparta el tramo de salida del lazo, y se confunde con el flujo normal. Así que el mínimo documentado es 1, y no se cambió la regla (`flujo_return_en_lazo_cruza_la_vuelta_una_vez`).
  - Los diagramas sin `return` dentro de un lazo no cambian (paridad de fixtures).

---

### Fase 13 — Lazos `for` en `flowchart` y recta numérica (`number_line`) — ✅

#### 13.1 Diferenciar `for` de `while` en `flowchart` — ✅

- **Spec:** [lazos.md](lazos.md).
- **Causa raíz:** `flowchart` parseaba `{for, do}` al mismo nodo `PasoFlujo::Mientras` que `{while, do}`, por lo que en `style: blockly` salía como `while …:` y en el estilo clásico era indistinguible de un `while`.
- **Solución implementada:**
  - `PasoFlujo::Para` con `variables`, `iterable` y `texto` original, más `PasoFlujo::es_lazo()`.
  - Parseo de `for` en texto (`VARS (in|en) ITERABLE`) y forma explícita (`{var, in}` / `{var, en}`), con validaciones de cuerpo, `in` y `var`.
  - En clásico (opción A): hexágono de preparación (`para cada … en …`) con etiquetas `siguiente` y `terminó`. Los `for` no descomponibles conservan el rombo con `Sí`/`No`.
  - En `style: blockly`: `for … in …:` (traduciendo `en` a `in`), `for _____ in _____:` en `blank`, y `for {texto}:` si no se descompone.
- **Checkpoints:** 8 tests en `crates/dibu-cs/tests/fixtures_fase11.rs` y fixtures en `fixtures/diagramas_cs_fase11.yaml`; paridad de `while` intacta.

#### 13.2 Diagrama `number_line` (`math/number_line`) — ✅

- **Solución implementada:**
  - Nuevo renderizador en `crates/dibu-math/src/recta.rs`, registrado como `number_line` (`math/number_line`) y documentado en `crates/dibu-math/src/esquemas.rs` y `docs/manual/matematica/recta/number_line.md`.
  - Soporta intervalos y semirrectas en notación estándar (`"[-2, 3)"`, `"(-∞, 1]"`, `"[2, +inf)"`, expresiones como `1/2`, `pi/2`, `sqrt(2)`) u objetos con `from`/`to`, `leftOpen`/`rightOpen`/`open`, `color`, `style` (`bar`, `band`, `hatch`, `dashed`), `label` y `layer`.
  - Extremos con `notation: circles` (○/●) o `notation: brackets` (`(` `[` `]` `)`), `points` abiertos/cerrados, filas apiladas (`lines` / `rows`) con `guides`, `subticks`, `showNotation` y modo `blank`.
- **Checkpoints:** test unitario `recta_parsea_intervalos_y_renderiza_variantes`, fixtures en `fixtures/diagramas_math.yaml` y `fixtures/kitchen_sink/kitchen_sink.yaml`, y verificación del manual (`generar.py --verificar`).

---

### Fase 14 — `number_line` v2: inecuaciones, saltos y operaciones automáticas — ✅

- **14.1 Inecuaciones como entrada de intervalos:** aceptar expresiones como `"x >= -2"`, `"-1 < x <= 4"` o `"|x - 2| < 3"` en `intervals` y resolverlas a intervalos/semirrectas automáticamente.
- **14.2 Arcos y saltos sobre la recta (`jumps` / `arcs`):** flechas curvas entre valores con rótulo propio (`+3`, `−2`) para ilustrar suma, resta y desplazamientos.
- **14.3 Operaciones automáticas en `lines`:** permitir `op: union | intersection | difference` entre filas anteriores para calcular y dibujar el intervalo resultante sin escribirlo a mano.
- **14.4 Escala logarítmica y marcas simbólicas en `number_line`:** soportar `scale: log` y ticks simbólicos (`pi`, `pi/2`, `e`, múltiplos de `√2`) con formato fraccionario o irracional en el eje.

---

### Fase 15 — Diagnósticos en `flowchart` y `dibu validate` — ✅

- **15.1 Canal de avisos no fatales (`warnings`):** extender `dibu-core` para emitir advertencias sin abortar el render (compatible con `dibu validate` y `dibu-wasm`).
- **15.2 Avisos en diagramas de flujo:** detectar `for` con texto no descomponible (preguntas manuales que en `blockly` no producen Python válido) y pasos inalcanzables inmediatamente después de `break`, `continue` o `return`.
- **15.3 Modo ejercicio granular en `for`:** agregar `blankVar` y `blankIn` para ocultar por separado la variable de iteración o el iterable.
- **15.4 Consistencia de `highlight` en `flowchart`:** advertir cuando un paso intermedio tiene `highlight: true` pero queda desconectado de `start` o de pasos adyacentes resaltados.

---

### Fase 16 — Funciones y análisis en `dibu-math` — ✅

- **16.1 Rectas tangentes, secantes y áreas bajo la curva en `signal` / `function`:** marcar puntos de tangencia, derivadas numéricas, sumas de Riemann y áreas entre dos curvas en un intervalo `[a, b]`.
- **16.2 Geometría plana básica (`geometry`):** puntos, segmentos, rectas, circunferencias, ángulos y polígonos con etiquetas y marcas de congruencia/perpendicularidad.
- **16.3 Transformaciones y vectores 2D (`vector_2d`):** suma, resta, producto escalar, proyección y transformaciones lineales (rotación, escala, reflexión) sobre grilla cartesiana.

---

### Fase 17 — Tooling de apuntes y exportación (`dibu-cli` / `dibu-wasm`) — ✅

- **17.1 Reporte de cobertura en `dibu validate`:** resumir por archivo Markdown qué bloques usan `blank`, `theme` o composición (`defs`/`$ref`), y detectar IDs duplicados entre archivos de un mismo apunte.
- **17.2 Mejoras de `sync-md` y exportación PDF:** permitir actualizar selectivamente por `id` o bloque modificado en `sync-md`, y soportar fuentes incrustadas/subconjuntos en `dibu-cli` para PDFs portables.
- **17.3 Modo watch y caché incremental en `dibu-cli`:** observar cambios en archivos `.yaml`/`.md` (`dibu watch`) y cachear por hash canónico para regenerar sólo los SVGs modificados.

