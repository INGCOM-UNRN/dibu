# Integraciones, Protocolos y Extensibilidad

[← Volver al índice de arquitectura](README.md)

## 1. Interfaz de línea de comandos (`crates/dibu-cli`)

`dibu-cli` compila un único binario (`dibu`) con features condicionales por familia (`default = ["cs", "control", "chem", "comp", "math", "sheet"]`).

| Subcomando | Propósito | Detalle de diseño |
| :--- | :--- | :--- |
| `dibu render <archivo>` | Renderiza YAML/JSON a SVGs en `-o <dir>`. | Valida `id_archivo_seguro` para evitar path traversal al escribir `<id>.svg`. |
| `dibu batch` | Protocolo JSONL por `stdin`/`stdout`. | Un solo proceso para cientos de diagramas (usado por `validar.py`, `alucarD` y scripts de exámenes). Cada línea recibe `{"id", "block", "tinta"?, "theme"?}` y responde `{"id", "svg"}` o `{"id", "error"}`. |
| `dibu sync-md <rutas...>` | Sincroniza SVGs embebidos en Markdown. | Extrae fences `estructura`/`statics`/`dibu`, calcula `estructura-<sha1[..12]>.svg` vía `dibu_core::nombre_svg`, escribe o verifica (`--verificar`) diferencias en CI. |
| `dibu layout <rutas...>` | Materializa coordenadas `at` automáticas. | Disponible con feature `sheet`; soporta `--write`, `--reset` y `--check`. |
| `dibu list-types` / `list-themes` | Introspección del binario. | Lista exactamente las familias compiladas en esa build. |

---

## 2. Motor WebAssembly (`crates/dibu-wasm`)

`dibu-wasm` compila con dos `crate-type`:

- **`rlib`**: expone la API pura en Rust (`render`, `render_md`, `parse`, `stack`, `tipos`, `themes`, `leer_tema`) sobre texto y `serde_json::Value`. La consumen plugins en Rust como `dibu-typst`.
- **`cdylib` (`feature = "abi-c"`, por defecto)**: genera `dibu_wasm.wasm` sin `wasm-bindgen` ni imports externos (perfil `[profile.wasm]`: `opt-level = "s"`, `lto = true`, `panic = "abort"`).

### Protocolo C-ABI de memoria compartida

```mermaid
sequenceDiagram
    participant Host as JS / Host (dibu-web, dibu-myst)
    participant Wasm as dibu_wasm.wasm

    Host->>Wasm: ptr = dibu_alloc(len)
    Host->>Wasm: copia bytes UTF-8 del sobre JSON en memoria[ptr..ptr+len]
    Host->>Wasm: out_len = dibu_render(ptr, len)
    Note over Wasm: Libera buffer de entrada internamente\ny escribe JSON de salida en buffer estático
    Host->>Wasm: out_ptr = dibu_out_ptr()
    Host->>Host: lee UTF-8 desde memoria[out_ptr..out_ptr+out_len]
```

El registro global vive en un `OnceLock<Registro>` inicializado una sola vez con las 5 familias educativas (`cs`, `control`, `chem`, `comp`, `math`, 76 tipos). `dibu-sheet` no se vincula aquí.

---

## 3. Pipeline de documentación y validación (`docs/manual/`)

El manual publicado y la guía para agentes se mantienen sincronizados con el código mediante dos herramientas en Python:

1. **`docs/manual/generar.py`**: genera páginas del manual, `docs/manual/agentes/referencia.md` y `docs/manual/agentes/esquema.json` a partir de `docs/manual/datos/`, inspecciones del código Rust y ejemplos verificados. En CI corre con `--verificar` para fallar si falta documentar un tipo o campo.
2. **`docs/manual/agentes/validar.py`**:
   - Usa un `Cargador(yaml.SafeLoader)` custom compatible con **YAML 1.2** (solo `true`/`false` son booleanos; `yes`/`no`/`on`/`off` y fechas quedan como texto, igual que en `dibu`).
   - Contrasta claves de primer nivel contra `esquema.json` y valida estructuras anidadas (`page`, `page.titleBlock` con estimación de truncamiento, `process.equipment[]`, `instruments[]`, `lines[]`, puertos `from`/`to`, `areas[].members`, `streamTable` e incompatibilidades de atributos por `kind`).
   - Si encuentra el binario `dibu`, envía todos los bloques en una sola llamada a `dibu batch` para detectar errores de renderizado reales.

---

## 4. Guía para agregar un nuevo tipo de diagrama

Para sumar un tipo `mi_tipo` manteniendo las invariantes del repositorio:

1. **Elegir el crate de familia** según el dominio (`dibu-cs`, `dibu-comp`, `dibu-control`, `dibu-chem`, `dibu-math`, o `dibu-sheet` si es exclusivo de página completa CLI).
2. **Implementar `render_mi_tipo(c: &mut Lienzo, b: &Bloque) -> Result<Punto, ErrorDiagrama>`**:
   - Usar siempre `dibu_core::plano` / `plano_numerico` al leer datos que admitan `!blank`.
   - Usar claves semánticas de `c.pal` (`"strokeMain"`, `"fillHeader"`, `"textMain"`, etc.) y nunca colores fijos.
   - Validar cotas y rechazar/acotar entradas extremas (`NaN`, `inf`, rangos invertidos, listas desmedidas) para cumplir las pruebas adversariales.
3. **Registrar el tipo** en `registrar(reg: &mut Registro)` del crate elegido.
4. **Tests y fixtures**:
   - Agregar tests unitarios (caso normal, errores de entrada y modo `blank` si aplica).
   - Agregar ejemplos en `fixtures/` (y verificar que `cargo test --workspace` pase sin warnings).
5. **Esquema y documentación**:
   - Actualizar `docs/manual/agentes/esquema.json` (y `docs/manual/datos/` si corresponde para `generar.py`), `docs/manual/agentes/README.md` y las reglas anidadas en `docs/manual/agentes/validar.py`.
   - Comprobar con `python3 docs/manual/agentes/validar.py --estricto` sobre los nuevos fixtures.
