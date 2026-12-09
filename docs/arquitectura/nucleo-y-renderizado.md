# Núcleo de Renderizado (`dibu-core`, `dibu-plot`, `dibu-sheet`)

[← Volver al índice de arquitectura](README.md)

## 1. `Registro` y contrato de renderizado (`crates/dibu-core/src/lib.rs`)

Cada familia registra sus tipos mediante funciones puras con firma:

```rust
pub type Punto = (f64, f64);
pub type Bloque = serde_json::Map<String, Value>;
pub type RenderFn = fn(&mut Lienzo, &Bloque) -> Result<Punto, ErrorDiagrama>;
```

El contrato de `RenderFn` exige:
1. Dibujar todas las primitivas en `c: &mut Lienzo` en coordenadas locales a partir de `(0, 0)`.
2. Devolver el tamaño lógico `(ancho, alto)` del contenido dibujado.
3. No devolver dimensiones no finitas, negativas ni superiores a `MAX_SVG_DIM` (`1_000_000.0`). `Registro` valida las dimensiones devueltas antes de cerrar el `<svg>`.

### Aislamiento de `<defs>` en documentos con múltiples SVGs

Cuando un documento HTML (MyST, editor web) o PDF incrusta decenas de SVGs inline, los IDs de `<marker>` (flechas) o `<clipPath>` colisionarían si fueran constantes. `Lienzo` genera un `sufijo` determinístico por diagrama (derivado del hash del contenido o contador de render) para todos sus marcadores (`#flecha-main-<sufijo>`, etc.), garantizando que cada SVG sea autocontenido y componible mediante `apilar_svgs`.

---

## 2. Sistema de `Theme` y `Paleta` (`crates/dibu-core/src/theme.rs`)

Un `Theme` separa **semántica visual** de **geometría**:

- **`Paleta`**: roles semánticos (`background`, `stroke_main`, `stroke_sub`, `stroke_muted`, `fill_cell`, `fill_header`, `accent_primary`, `text_main`, `text_sub`, `text_muted`, etc.). Los renderizadores referencian claves semánticas (`"strokeMain"`, `"fillHeader"`, `"accentPrimary"`), nunca colores literales.
- **`Tipografia`**: familias `sans` (`SANS`) y `mono` (`MONO`), factor de escala de fuente y factor de ancho por carácter para `ancho_texto`.
- **Presets integrados (`PRESETS`)**: `ink` (por defecto, pensado para impresión), `color`, `high-contrast` y `dark`.
- **Resolución en cascada**:
  1. Theme global de sesión (flag `--theme`, variable `DIBU_THEME` o `--color`).
  2. Campo `inkSaver: true | false` del bloque (fuerza `ink` o `color`).
  3. Campo `theme` del bloque (nombre de preset o diccionario `{extends, colors, typography}`).

---

## 3. Valores en blanco (`!blank` y `.blank`)

Para generar versiones de examen a partir de la misma fuente de datos que la clave de corrección, `dibu-core` implementa un canal lateral transparente sobre `serde_json::Value`:

```mermaid
flowchart LR
    A["YAML: !blank 40  o  40.blank"] --> B["leer_bloques: envuelve con marcas PUA"]
    B --> C["\\uE002 40 \\uE001 (escalar)\n\\uE000 texto \\uE001 (texto)"]
    C --> D["plano() / plano_numerico()"]
    D --> E["Cálculo matemático real (usa 40)\n+ registra 40 en NUMEROS_EN_BLANCO"]
    C --> F["Lienzo::t()"]
    F --> G["Dibuja renglón vacío del ancho\nexacto de '40' (no delata respuesta)"]
```

- **Marcadores Unicode PUA**: `BLANCO_TEXTO` (`\u{E000}`), `BLANCO_FIN` (`\u{E001}`), `BLANCO_ESCALAR` (`\u{E002}`).
- **Preservación de tipo**: `plano(v)` reconstruye el tipo escalar original (`f64`, `i64`, `bool`) cuando detecta `BLANCO_ESCALAR`, permitiendo que los algoritmos de cálculo (Bode, AVL, Dijkstra, pH, etc.) operen sin cambios.
- **Anti-fuga por valor derivado**: `plano_numerico(v)` anota el número leído en el `thread_local! NUMEROS_EN_BLANCO` del render en curso. Las funciones que imprimen valores de datos consultan `numero_en_blanco(x)` para ocultar también valores repetidos o derivados del dato oculto.

---

## 4. Gancho del modo de página completa (`page`)

El modo `page` (formatos `A0` a `A6` en `landscape` o `portrait`, marco, zonas de referencia, tabla de revisiones, notas y cajetín ISO 5457 / ISO 7200) vive en `crates/dibu-sheet/src/pagina.rs`, pero se integra en el ciclo de render de `dibu-core` mediante inversión de dependencias:

```rust
pub type MedirPaginaFn = fn(&Bloque) -> Result<Pagina, ErrorDiagrama>;
pub type ComponerPaginaFn = fn(&mut Lienzo, &Bloque, &Pagina, Lienzo, Punto) -> Result<(), ErrorDiagrama>;
```

1. `dibu_sheet::registrar(&mut reg)` registra `pagina::medir` y `pagina::componer` vía `reg.registrar_pagina(...)`.
2. Al renderizar un bloque con `pide_pagina(bloque) == true`:
   - Si no hay gancho registrado (por ejemplo en `dibu-wasm`), `Registro` devuelve un error explícito.
   - Si hay gancho, `medir` devuelve `Pagina { ancho_mm, alto_mm, ancho, alto, area }` en píxeles a 96 dpi (`PX_MM = 96.0 / 25.4`).
   - `Registro` activa `AREA_PAGINA` en un `thread_local!` protegido por `GuardiaArea` (RAII con `Drop`) para que los tipos diseñados para llenar la hoja (`process`) puedan consultar `dibu_core::area_pagina()` y distribuir su grilla antes de renderizar.
   - Finalmente, `componer` encuadra el `Lienzo` del contenido en `pagina.area` (respetando `scale` o `fit` acotado por `maxScale`), y dibuja el marco exterior/interior, las zonas alfanuméricas, el cajetín (con salto a 2 líneas para títulos largos y aviso por `stderr` si aún se truncan), la tabla de revisiones y las notas.

---

## 5. Motor de gráficos científicos (`dibu-plot`)

`crates/dibu-plot/src/lib.rs` concentra las primitivas compartidas por `dibu-control`, `dibu-chem` y `dibu-math`:

- Transformaciones de coordenadas mundo → pantalla en escala lineal y logarítmica (`log10`).
- Cálculo automático de marcas (*ticks*) legibles con formato limpio (`fmt_num_clean`).
- Recorte seguro (*clipping*) de curvas y protección contra valores `NaN`/`inf` o polos verticales.
- Grillas primarias/secundarias, ejes con flechas, bandas sombreadas, anotaciones y leyendas.
