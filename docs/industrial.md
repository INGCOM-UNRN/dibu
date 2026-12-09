# Informe de Brechas para Documentación de Ingeniería Industrial en `dibu`

**Origen de la evidencia:** Modelado y renderizado de 14 diagramas (`process`, `instrumentation`, `block_diagram`, `grafcet`) de una planta de procesamiento de gas natural de 50 MMSCFD (`synth-plant`: UDP-050 Compresión, UDP-100 Deshidratación TEG, UDP-200 Estabilización/Fraccionamiento y 05-Utilities IA/CW) bajo normas ISO 10628, ISA-5.1 e IEC 61511.  
**Fecha:** 2026-12-04  
**Referencia auditada:** `crates/dibu-sheet/src/proceso.rs`, `docs/manual/agentes/esquema.json`, `docs/manual/agentes/validar.py`, `docs/manual/pagina-completa.md`.

---

## 1. Resumen Ejecutivo

`dibu` ya resuelve con buena calidad vectorial PFDs, P&IDs básicos, lazos PID (`block_diagram`) y secuencias (`grafcet`) en hojas normalizadas serie A. Sin embargo, al documentar una planta industrial completa aparecieron **brechas concretas** en 5 planos:

1. **Defectos de renderizado en etiquetas y simbología existente** (`interlock` descarta el número de lazo, tags largos desbordan la burbuja, disposición automática colapsa áreas con `banner` + `streamTable`).
2. **Equipos y válvulas faltantes en `process` e `instrumentation`** (torre de enfriamiento, antorcha/tea, válvula de 3 vías, válvulas motorizadas/ESD `MOV`/`SDV`/`BDV`, separador trifásico con bota de agua, rehervidor kettle, analizador/medidor fiscal).
3. **Opciones y anotaciones de proceso faltantes** (propiedades de línea: diámetro/especificación/aislación, flecha de sentido en `offpage` de salida vs entrada, notas/callouts sobre equipos, estado normal `NC`/`NO`/`LO`/`LC` en válvulas, nivel de seguridad `SIL` en lazos).
4. **Tipos de diagrama industrial faltantes** (Matriz Causa-Efecto ESD, Diagrama de Lazo ISA-5.4 con bornes/cajas de empalme, Unifilar Eléctrico simplificado, Tabla de Balance de Masa y Energía).
5. **Validación incompleta en `validar.py`** (no valida campos internos de `equipment[]`, `instruments[]`, `lines[]`, `page.titleBlock` ni nombres de puertos).

---

## 2. Defectos Detectados en Tipos Existentes (Evidencia Directa)

### 2.1 `interlock` descarta el número de lazo (`proceso.rs:1678-1679`)
En `crates/dibu-sheet/src/proceso.rs`:
```rust
} else if i.ubicacion == "interlock" {
    c.t(x, y + 3.5, &letras, 9.0, 700, "textMain", "middle", SANS);
}
```
Al declarar `{tag: FSL 051A, location: interlock}`, `{tag: TSHH 110, location: interlock}` o `{tag: PSHH 201, location: interlock}`, el rombo dibuja únicamente `FSL`, `TSHH` o `PSHH`, perdiendo el número de lazo (`051A`, `110`, `201`). En un P&ID industrial esto vuelve ambiguo el enclavamiento cuando hay más de un `PSHH` en la misma hoja.

**Propuesta:** Dibujar ambas líneas dentro del rombo (con fuente `7.5`/`7.0` si `letras.len() >= 4`), igual que en el resto de los instrumentos, o permitir `label` corto + número debajo.

### 2.2 Desborde de texto en burbujas ISA-5.1 con prefijo de unidad (`proceso.rs:1681-1684`)
`partir_tag` separa correctamente `"PI IA-001"` en `("PI", "IA-001")`, pero `&num` se renderiza con tamaño fijo `8.0`. Cuando `num` tiene 5–7 caracteres (`IA-001`, `CW-001`, `051A`), el texto sobresale del borde circular de la burbuja.

**Propuesta:** Escalar el tamaño de fuente de `num` según su longitud (ej.: `<= 4` chars → `8.0`, `5–6` chars → `6.5`, `>= 7` chars → `5.8`) o admitir `size` en el instrumento.

### 2.3 Disposición automática con `areas: [members]` + `banner: true` + `streamTable`
En los 6 PFDs probados (`PFD-PLANTA-INTEGRAL`, `PFD-UDP050-001`, `PFD-UDP100-001`, `PFD-UDP200-001`, `PFD-UTILITIES-IA`, `PFD-UTILITIES-CW`), dejar que el layout automático acomode equipos cuando hay `areas` por `members`, reciclos y `banner`/`streamTable` produjo:
- Encimado de títulos de áreas adyacentes y conectores `offpage` sobre los bordes de área.
- Compresión del grafo en el 30–40 % del área útil de la hoja, dejando media lámina vacía.
- En `process`, los `offpage` de salida con rombo `stream` sobre la línea de llegada superponen el rombo sobre el texto del `offpage` cuando el tramo final es corto.

**Propuesta:**
- Agregar separación mínima horizontal/vertical entre cajas de `areas` en el algoritmo de layout y reservar un margen superior explícito para el rótulo del área.
- Evitar colocar el rombo `stream` a menos de `0.8` unidades del borde de un `offpage`.
- Documentar en `agentes/README.md` cuándo conviene pasar a `dibu layout --write` y ajustar `at` a mano (por ejemplo, cuando hay más de 2 áreas o reciclos).

### 2.4 Truncamiento silencioso en `titleBlock` (`pagina.rs`)
Si `title` o `subtitle` exceden el ancho de la celda del cajetín, se truncan con `...` sin emitir aviso en consola.

**Propuesta:** Emitir un warning en stderr (o en `validar.py`) cuando `title`/`subtitle` superen la longitud estimada para el formato de hoja (`A4`, `A3`), o habilitar salto a 2 líneas en el cajetín.

### 2.5 Roce de etiquetas `out` en `block_diagram`
En `lazo_cw_tic001`, `{label: "PI (Kp=0.5, Ki=0.02)", out: "4-20 mA"}` provocó que `"4-20 mA"` rozara el borde izquierdo del bloque siguiente porque el tramo entre bloques tiene ancho fijo.

**Propuesta:** Calcular el espaciado horizontal entre bloques considerando el ancho de la etiqueta `out` cuando está presente.

---

## 3. Equipos y Válvulas Faltantes en `process` (ISO 10628 / ISA-5.1)

Al modelar `synth-plant` hubo que aproximar varios equipos reales usando símbolos sustitutos:

| Equipo real en planta | Sustituto forzado hoy | `kind` propuesto | Puertos sugeridos |
| :--- | :--- | :--- | :--- |
| Torre de enfriamiento (`T-CW-001`) | `column` con `packed: true` | `cooling_tower` | `inlet`, `outlet`, `makeup`, `blowdown` |
| Antorcha / Tea (`FLARE`) | `offpage` | `flare` | `inlet` (base) |
| Válvula de 3 vías (`V-CW-001`) | `control_valve` (2 vías) | `three_way_valve` | `in`, `out1`, `out2`, `actuator` |
| Válvula motorizada / ESD (`XV-050`, `MOV`, `SDV`, `BDV`) | `control_valve` (actuador diafragma) | `motor_valve` / `solenoid_valve` o campo `actuator: diaphragm \| motor \| solenoid \| piston` en `control_valve` | `in`, `out`, `actuator` |
| Separador trifásico con bota de agua (`V-201` + `V-203`) | `vessel` + segundo `vessel` | `separator_3phase` (o `boot: true` en `vessel`) | `inlet`, `gas_out`, `oil_out`, `water_out` |
| Secador de adsorción / tamiz molecular (`D-IA-001`) | `column` | `dryer` (o `adsorber`) | `inlet`, `outlet`, `regen_in`, `regen_out` |
| Rehervidor kettle / termosifón (`E-201`) | `heat_exchanger` | `reboiler` (con `style: kettle \| thermosiphon`) | `inlet`, `vapor_out`, `bottoms`, `utility_in`, `utility_out` |
| Medidor ultrasónico / Coriolis / Cromatógrafo (`FE-051`, `GC-051`) | `orifice` | `flow_meter` (`style: ultrasonic \| coriolis \| turbine \| vortex`) y `analyzer` | `in`, `out`, `sample` |
| Compresor reciprocante vs centrífugo (`C-051A/B`, `K-IA-001`) | `compressor` único | `subtype: centrifugal \| reciprocating \| screw` en `compressor` | `suction`, `discharge` |
| Trampa de vapor / disco de ruptura (`PSE`) | no existe | `steam_trap`, `rupture_disk` | `in`, `out` |

Además, en `instrumentation` (`dibu-control`), `equipment[].kind` sólo soporta 8 tipos (`tank`, `vessel`, `reactor`, `column`, `pump`, `control_valve`, `valve`, `heat_exchanger`); faltan al menos `compressor`, `air_cooler`, `safety_valve`, `filter`, `orifice`, `offpage`.

---

## 4. Opciones y Etiquetas Faltantes en `process`

1. **Actuador y estado normal en válvulas:**
   - Hoy `control_valve` sólo tiene `fail: open | closed | last`.
   - Falta `actuator: diaphragm | piston | motor | solenoid | manual` y `normal: nc | no | lo | lc` (Normally Closed, Normally Open, Locked Open, Locked Closed) para representar válvulas bypass (`S-052 NC`), ESD (`XV-050` solenoide/MOV) y aislamiento LOTO.
2. **Etiquetas de cañería (Line Numbering) estructuradas:**
   - En P&IDs reales una línea lleva `size`, `service`, `number`, `spec`, `insulation` (ej. `8"-PG-055-600#-HT`). Hoy todo va en un único `label` plano y sin opción de `labelAt` o desplazamiento (`labelOffset`), lo que facilita superposiciones en tramos cortos.
3. **Orientación y dirección de flujo en `safety_valve` y `heat_exchanger`:**
   - `safety_valve` sólo rota con `orientation`; no permite reflejar salida hacia izquierda (`direction: left`).
   - En `heat_exchanger` (tubos y coraza), sería útil poder elegir `tubeSide: left | right` para evitar cruces en reciclos (como `E-101` en UDP-100).
4. **Nivel de integridad de seguridad (`sil`) y función en `instruments`:**
   - Campo opcional `sil: 1 | 2 | 3` y `voting: "2oo3" | "2oo6"` para destacar instrumentos SIF/SIS en P&IDs.
5. **Rótulos de corriente con dirección explícita / `offpage` de salida:**
   - Un `offpage` en `process` acepta `direction: left`, pero la etiqueta larga dentro del pentágono puede chocar con el rombo `stream` si la línea entra por el mismo lado. Agregar `kind: offpage_in | offpage_out` (o `role: in | out`) clarifica la geometría y la orientación automática de flechas.
6. **Notas / Callouts anclados a equipos o líneas:**
   - Hoy las `notes` sólo existen en `page` (lista general al pie). Poder agregar `note: "Standby"` o callouts con flecha punteada sobre un equipo/tramo evita sobrecargar `name` y `specs`.
7. **Símbolo de reducción de diámetro (`reducer`) y brida ciega / figura en 8 (`spectacle_blind`):**
   - Muy frecuentes en límites de batería y mantenimiento (LOTO).

---

## 5. Nuevos Tipos de Diagrama Industrial Propuestos

Durante la documentación de `synth-plant`, estas 4 necesidades industriales tuvieron que quedar en Markdown plano, tablas ASCII o PlantUML porque `dibu` no tiene un tipo específico:

### 5.1 `cause_effect`: Matriz Causa-Efecto (ESD / F&G — IEC 61511)
- **Uso:** Documentar enclavamientos de seguridad (como `ESD-MATRIX.md` Nivel 1/2/3).
- **Datos de entrada propuestos:**
  - `causes`: lista de `{id, tag, description, voting, sil}`
  - `effects`: lista de `{id, tag, action, time}`
  - `matrix`: lista de `[cause_id, effect_id]` o `{cause, effect, mark: "X" | "T" | "A"}` (cierre directo, temporizado, alarma)
- **Valor en `dibu`:** Grilla vectorial limpia en hoja A4/A3 con encabezados rotados a 45°/90°, marcas normalizadas y modo ejercicio (`blank`) para capacitación de operadores.

### 5.2 `loop_diagram`: Diagrama de Lazo de Control (ISA-5.4)
- **Uso:** Los 33 documentos `LOOP-*.md` de `synth-plant` (conexión física campo → caja de empalme → gabinete marshalling → tarjeta I/O DCS → controlador PID → actuador).
- **Datos de entrada propuestos:**
  - `loop`: `"LIC-101"`
  - `zones`: `[field, junction_box, marshalling, dcs]`
  - `devices`, `terminals` (bornes `+`/`-`/shield, pares trenzados 4–20 mA, alimentación 24 VDC), `wires`.
- **Diferencia con `instrumentation`:** `instrumentation` dibuja topología de proceso (P&ID); `loop_diagram` dibuja cableado eléctrico/neumático y borneras por columna de ubicación.

### 5.3 `single_line`: Diagrama Unifilar Eléctrico Simplificado
- **Uso:** Alimentación de motores de compresores (`C-051A/B`), bombas (`P-101A/B`, `P-CW-001`), UPS de respaldo ESD y barras de media/baja tensión.
- **Elementos mínimos:** `bus`, `transformer`, `breaker`, `motor`, `ups`, `generator`, `relay`.

### 5.4 `pfd_balance` o mejora de `streamTable` en `process`
- **Uso:** Balances de masa y energía con composición molar (`C1`, `C2`, `C3`, `H2O`, `CO2`), entalpía y densidad.
- **Brecha actual:** `streamTable` en `process` funciona bien para 5–9 corrientes con 5–7 columnas, pero cuando las corrientes superan 10 o hay composición por componente no soporta orientación transpuesta (corrientes como columnas, propiedades como filas — el estándar industrial en PFDs).
- **Propuesta:** Agregar `layout: rows | columns` en `streamTable`.

---

## 6. Mejoras en `validar.py` y `esquema.json`

Al correr `validar.py --estricto` sobre los 14 bloques de `synth-plant`, el validador reportó `0 errores, 0 avisos` incluso cuando había detalles sutiles que sólo se detectaron al revisar el código Rust y los SVG. Brechas concretas en `validar.py`:

1. **No valida campos anidados:** Sólo chequea claves de primer nivel contra `esquema.json`. Si un agente escribe `equipment: [{id: V1, kind: vessel, colour: red}]` o `page: {titleBlock: {autor: dibu}}` (campo inexistente en lugar de `drawnBy`), `validar.py --estricto` no emite ningún aviso y `dibu` lo ignora en silencio.
2. **No valida nombres de puertos (`from`/`to`):** Un puerto mal escrito como `E-101.inlet` (en un `heat_exchanger` que espera `tube_in`/`shell_in`) o un `id` inexistente en `areas[].members` no se marca como error/aviso antes de renderizar.
3. **No valida `titleBlock` incompleto ni longitud de `title`/`subtitle`:** No advierte si `title` superará el ancho del cajetín de la hoja elegida.
4. **No detecta incompatibilidades de `kind` con atributos específicos:** Por ejemplo, `trays` en un `tank` o `level` en un `compressor`.

---

## 7. Priorización Sugerida (Hoja de Ruta)

| Prioridad | Ítem | Esfuerzo estimado | Impacto en planos industriales |
| :--- | :--- | :--- | :--- |
| **P0** | Mostrar número de lazo en `location: interlock` y escalar fuente de `num` largo en burbujas (`proceso.rs`) | Bajo | Elimina ambigüedad crítica de tags en P&IDs |
| **P0** | Validar campos anidados (`equipment[]`, `instruments[]`, `lines[]`, `page.titleBlock`) y puertos en `validar.py` | Medio | Cumple la promesa de detectar campos ignorados en silencio |
| **P1** | Agregar `actuator` y `normal` (`NC`/`NO`/`LO`/`LC`) a válvulas + `three_way_valve`, `cooling_tower`, `flare`, `separator_3phase` | Medio | Evita sustituir equipos reales por símbolos impropios |
| **P1** | Mejorar separación de `areas` en layout automático y evitar colisión rombo `stream` vs `offpage` | Medio | Hace usable el layout automático en plantas multi-área |
| **P1** | Soportar `layout: columns` (transpuesta) en `streamTable` y aviso/wrap de títulos largos en `titleBlock` | Bajo | Alinea PFDs con práctica estándar de ingeniería |
| **P2** | Nuevo tipo `cause_effect` (Matriz Causa-Efecto ESD) | Medio | Cubre documentación de seguridad funcional IEC 61511 |
| **P2** | Nuevo tipo `loop_diagram` (ISA-5.4) | Alto | Cubre lazos de instrumentación detallados de campo a DCS |
| **P3** | Nuevo tipo `single_line` (unifilar eléctrico) | Alto | Completa cobertura de servicios eléctricos y UPS |
