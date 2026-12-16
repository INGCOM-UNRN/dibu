# Arquitectura y Diseño de `dibu`

Esta documentación describe la arquitectura interna, las decisiones de diseño y los algoritmos centrales de `dibu`. Complementa (sin reemplazar) el [manual de usuario](../manual/README.md) que se publica en GitHub Pages.

## Documentos de esta serie

| Documento | Contenido |
| :--- | :--- |
| [README.md](README.md) | Visión general, principios de diseño, mapa de crates y flujo end-to-end. |
| [nucleo-y-renderizado.md](nucleo-y-renderizado.md) | `dibu-core`, `Registro`, `Lienzo`, themes, mecanismo `!blank`, gancho `page` y `dibu-plot`. |
| [disposicion-y-ruteo.md](disposicion-y-ruteo.md) | Disposición automática por capas y áreas, ruteo ortogonal con saltos, `dibu layout` y diagramas industriales. |
| [integraciones-y-extensibilidad.md](integraciones-y-extensibilidad.md) | `dibu-cli`, protocolo `dibu-wasm` (C-ABI y `rlib`), pipeline de documentación/validación y guía para agregar nuevos tipos. |
| [../roadmap.md](../roadmap.md) | Diagnóstico cuantitativo de deuda técnica y roadmap arquitectónico en 3 fases con checkpoints verificables. |

---

## Principios de diseño

1. **Datos del problema → SVG vectorial determinístico.** El autor describe los datos del problema (nodos, ecuaciones, procesos, operaciones) en YAML/JSON; `dibu` calcula geometría, escalas, trazas y minimizaciones, y emite SVG puro sin depender de librerías gráficas del sistema operativo ni fuentes medidas externamente.
2. **Núcleo desacoplado de las familias.** `dibu-core` no conoce ningún tipo de diagrama concreto. Cada familia vive en su propio crate y se registra mediante punteros a función (`RenderFn`) en un `Registro`.
3. **Mismo motor en CLI y WebAssembly, sin imports en WASM.** `dibu-wasm` compila todas las familias educativas a un módulo `wasm32-unknown-unknown` autocontenido sin `wasm-bindgen` ni dependencias de runtime del navegador.
4. **Separación estricta de página completa (`dibu-sheet`).** El modo `page` (hojas físicas A0–A6 con marco y cajetín ISO 5457/7200) y `process` entran únicamente en `dibu-cli` bajo la feature `sheet`. En `dibu-wasm` quedan excluidos explícitamente y pedir `page` devuelve error en lugar de degradar silenciosamente.
5. **Modo ejercicio sin fuga de respuestas.** Tanto los campos `blank*` de cada tipo como el mecanismo transversal `!blank` / `.blank` calculan el diagrama usando los valores reales pero reemplazan los resultados en el SVG por renglones del mismo ancho.

---

## Mapa de crates del workspace

El workspace (`Cargo.toml`) se compone de **10 crates** organizados en tres capas: núcleo compartido, familias de dominio y superficies de entrega.

| Crate | Capa | Tipos | Responsabilidad principal |
| :--- | :--- | ---: | :--- |
| `dibu-core` | Núcleo | — | `Registro`, `Lienzo` SVG, `Theme`/`Paleta`, `Tipografia`, parseo YAML 1.2/JSON, `!blank`, `composicion`, `esquema`, `integridad`, apilado de SVGs, hash SHA-1, gancho `page` y `disposicion`. |
| `dibu-plot` | Núcleo | — | Ejes cartesianos lineales/logarítmicos, grillas, marcas, curvas y leyendas científicas. |
| `dibu-cs` | Familia | 17 | Estructuras lineales, memoria/stack/heap, recursión, ámbitos, structs, octetos, complejidad, flujogramas y trazas. |
| `dibu-comp` | Familia | 18 | Sistemas digitales, arquitectura, SO, redes, bases de datos, árboles balanceados/B+, hashing, PD, Dijkstra y Turing. |
| `dibu-control` | Familia | 15 | Modelado (`block_diagram`), respuesta temporal/frecuencia, plano s, P&ID (`instrumentation`), `ladder`, `grafcet`, `cause_effect`, `loop_diagram`, `single_line`, `fault_tree`, `attack_tree`, `ics_zone`. |
| `dibu-chem` | Familia | 21 | Química general, orgánica (`newman`, `chair`, `fischer`) e inorgánica (`crystal_field`, `latimer`, `frost`, `born_haber`). |
| `dibu-math` | Familia | 11 | Señales y sistemas (con análisis), convolución, Fourier, muestreo, probabilidad, recta numérica (`number_line`), geometría plana (`geometry`), vectores 2D (`vector_2d`) y circuitos eléctricos/fasores. |
| `dibu-sheet` | Familia (CLI) | 1 | Modo de página completa (`page`) y diagramas de proceso industrial (`process`, ISO 10628 / ISA-5.1). |
| `dibu-cli` | Entrega | 83 | Binario `dibu`: `render`, `batch` (JSONL), `sync-md`, `watch`, `layout`, `expand`, `validate`, `list-types`, `list-themes`. |
| `dibu-wasm` | Entrega | 82 | Biblioteca `rlib` (API pura texto→JSON) y `cdylib` (`dibu.wasm` y shards multi-dominio con puente C-ABI). |

### Grafo de dependencias entre crates

```mermaid
flowchart TD
    core["dibu-core"]
    plot["dibu-plot"]
    cs["dibu-cs"]
    comp["dibu-comp"]
    control["dibu-control"]
    chem["dibu-chem"]
    math["dibu-math"]
    sheet["dibu-sheet"]
    cli["dibu-cli (binario)"]
    wasm["dibu-wasm (cdylib + rlib)"]

    plot --> core
    cs --> core
    comp --> core
    control --> core
    control --> plot
    chem --> core
    chem --> plot
    math --> core
    math --> plot
    sheet --> core

    cli --> core
    cli -. feature cs .-> cs
    cli -. feature comp .-> comp
    cli -. feature control .-> control
    cli -. feature chem .-> chem
    cli -. feature math .-> math
    cli -. feature sheet .-> sheet

    wasm --> core
    wasm --> cs
    wasm --> comp
    wasm --> control
    wasm --> chem
    wasm --> math
```

---

## Flujo de ejecución end-to-end

```mermaid
sequenceDiagram
    participant Entrada as YAML / JSON / Markdown
    participant Parse as leer_bloques (dibu-core)
    participant Reg as Registro::renderizar_con_tema
    participant Pag as Gancho page (dibu-sheet)
    participant Fam as RenderFn (familia)
    participant SVG as Lienzo -> SVG string

    Entrada->>Parse: Texto fuente (con posibles !blank / .blank)
    Parse->>Reg: Vec<Bloque> (serde_json::Map)
    Reg->>Reg: Resuelve Theme (global + block.theme + inkSaver)
    alt bloque pide page y hay gancho registrado
        Reg->>Pag: medir(&bloque) -> Pagina (ancho_mm, alto_mm, area)
        Reg->>Reg: Activa thread_local AREA_PAGINA con GuardiaArea
    end
    Reg->>Fam: render(&mut lienzo_contenido, &bloque) -> Ok((w, h))
    Fam->>SVG: Emite primitivas SVG en Lienzo
    alt con page
        Reg->>Pag: componer(&mut lienzo_hoja, &bloque, &pagina, contenido, (w, h))
        Pag->>SVG: Traduce/escala contenido, dibuja marco, zonas, cajetín y notas
    end
    Reg-->>Entrada: SVG autocontenido (viewBox + <defs> con sufijo único)
```

## Decisiones arquitectónicas clave

- **Por qué `serde_json::Map<String, Value>` como IR (`Bloque`):** Permite que cualquier entrada YAML 1.2, JSON o sobre JSONL de `batch` converja en una única representación dinámica sin acoplar `dibu-core` a los esquemas de los 77 tipos.
- **Por qué YAML permisivo + validador externo (`validar.py`):** Los renderizadores leen solo los campos que reconocen para mantener compatibilidad hacia adelante con apuntes y bancos de exámenes históricos; `docs/manual/agentes/validar.py` actúa como linter estricto contra `esquema.json` y validaciones anidadas.
- **Por qué `saphyr-parser` solo en `dibu-cli` (`feature = "sheet"`):** `dibu layout --write` necesita modificar `at` en archivos YAML existentes preservando comentarios, formato y orden de claves, lo cual `serde_yaml` no conserva. Mantener `saphyr-parser` detrás de la feature `sheet` evita inflar `dibu-wasm`.
