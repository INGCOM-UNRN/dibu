[Manual](../../README.md) › [Control de procesos](../README.md) › [Instrumentación, automatización y seguridad](README.md)

# P&ID (`instrumentation`)

Dibuja un diagrama de cañerías e instrumentos: equipos (tanques, bombas, válvulas,
intercambiadores), instrumentos con su tag y su ubicación (campo, panel, DCS, PLC) y las
líneas de proceso, eléctricas, neumáticas o de datos que los unen, sobre una grilla.

El `at` es opcional: lo que no lo tiene se ubica solo (por capas en la dirección de las
líneas de proceso, con los instrumentos al lado de lo que miden y los controladores
encima), como en el diagrama de proceso (`process`). `dibu layout --write` escribe esas
posiciones en el archivo para retocarlas.

## Qué calcula

- La posición de los equipos e instrumentos sin `at` (disposición automática).

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `instrumentation` | Obligatorio. |
| `equipment` | lista |  | Los equipos: `id`, `kind` (`tank`, `vessel`, `reactor`, `column`, `pump`, `control_valve`, `valve`, `heat_exchanger`), `at: [x, y]` en la grilla (sin `at`, se ubica solo), `label`, `size`, `level`, `orientation: v`. |
| `instruments` | lista |  | Los instrumentos: `id`, `tag` (`"LIC 101"`), `at` (opcional, como en los equipos), `location` (`field`, `panel`, `panel_back`, `dcs`, `plc`) y `blank`. |
| `lines` | lista |  | Las líneas: `from` y `to` (un id o `[x, y]`), `kind` (`process`, `electric`, `pneumatic`, `data`, `capillary`), `via`, `route` (`hv` o `vh`), `label`, `arrow`. |
| `grid` | número |  | Píxeles por unidad de la grilla. |
| `legend` | sí/no |  | Agrega la leyenda de los tipos de línea. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Ejemplos

### Control de nivel TK-101 (ISA-5.1)

```yaml
type: instrumentation
title: Control de nivel TK-101 (ISA-5.1)
equipment:
  - {id: TK, kind: tank, at: [3, 3], label: "TK-101", level: 0.6}
  - {id: P1, kind: pump, at: [6, 5.2], label: "P-101"}
  - {id: LV, kind: control_valve, at: [8.5, 4.8], label: "LV-101"}
instruments:
  - {id: LT, tag: "LT 101", at: [5, 2]}
  - {id: LIC, tag: "LIC 101", at: [7, 1], location: dcs}
lines:
  - {from: [0.5, 1.4], to: TK, label: "entrada", via: [[3, 1.4]]}
  - {from: TK, to: P1, via: [[3, 5.2]]}
  - {from: P1, to: LV, via: [[7, 4.8]]}
  - {from: LV, to: [11, 4.8], label: "salida"}
  - {from: TK, to: LT, kind: capillary, via: [[4, 2]]}
  - {from: LT, to: LIC, kind: electric, via: [[5, 1]]}
  - {from: LIC, to: LV, kind: electric, via: [[8.5, 1]]}
inkSaver: false
```

[![Control de nivel TK-101 (ISA-5.1)](img/ks_control_instrumentation_pid.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogaW5zdHJ1bWVudGF0aW9uCnRpdGxlOiBDb250cm9sIGRlIG5pdmVsIFRLLTEwMSAoSVNBLTUuMSkKZXF1aXBtZW50OgogIC0ge2lkOiBUSywga2luZDogdGFuaywgYXQ6IFszLCAzXSwgbGFiZWw6ICJUSy0xMDEiLCBsZXZlbDogMC42fQogIC0ge2lkOiBQMSwga2luZDogcHVtcCwgYXQ6IFs2LCA1LjJdLCBsYWJlbDogIlAtMTAxIn0KICAtIHtpZDogTFYsIGtpbmQ6IGNvbnRyb2xfdmFsdmUsIGF0OiBbOC41LCA0LjhdLCBsYWJlbDogIkxWLTEwMSJ9Cmluc3RydW1lbnRzOgogIC0ge2lkOiBMVCwgdGFnOiAiTFQgMTAxIiwgYXQ6IFs1LCAyXX0KICAtIHtpZDogTElDLCB0YWc6ICJMSUMgMTAxIiwgYXQ6IFs3LCAxXSwgbG9jYXRpb246IGRjc30KbGluZXM6CiAgLSB7ZnJvbTogWzAuNSwgMS40XSwgdG86IFRLLCBsYWJlbDogImVudHJhZGEiLCB2aWE6IFtbMywgMS40XV19CiAgLSB7ZnJvbTogVEssIHRvOiBQMSwgdmlhOiBbWzMsIDUuMl1dfQogIC0ge2Zyb206IFAxLCB0bzogTFYsIHZpYTogW1s3LCA0LjhdXX0KICAtIHtmcm9tOiBMViwgdG86IFsxMSwgNC44XSwgbGFiZWw6ICJzYWxpZGEifQogIC0ge2Zyb206IFRLLCB0bzogTFQsIGtpbmQ6IGNhcGlsbGFyeSwgdmlhOiBbWzQsIDJdXX0KICAtIHtmcm9tOiBMVCwgdG86IExJQywga2luZDogZWxlY3RyaWMsIHZpYTogW1s1LCAxXV19CiAgLSB7ZnJvbTogTElDLCB0bzogTFYsIGtpbmQ6IGVsZWN0cmljLCB2aWE6IFtbOC41LCAxXV19Cmlua1NhdmVyOiBmYWxzZQo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogaW5zdHJ1bWVudGF0aW9uCnRpdGxlOiBDb250cm9sIGRlIG5pdmVsIFRLLTEwMSAoSVNBLTUuMSkKZXF1aXBtZW50OgogIC0ge2lkOiBUSywga2luZDogdGFuaywgYXQ6IFszLCAzXSwgbGFiZWw6ICJUSy0xMDEiLCBsZXZlbDogMC42fQogIC0ge2lkOiBQMSwga2luZDogcHVtcCwgYXQ6IFs2LCA1LjJdLCBsYWJlbDogIlAtMTAxIn0KICAtIHtpZDogTFYsIGtpbmQ6IGNvbnRyb2xfdmFsdmUsIGF0OiBbOC41LCA0LjhdLCBsYWJlbDogIkxWLTEwMSJ9Cmluc3RydW1lbnRzOgogIC0ge2lkOiBMVCwgdGFnOiAiTFQgMTAxIiwgYXQ6IFs1LCAyXX0KICAtIHtpZDogTElDLCB0YWc6ICJMSUMgMTAxIiwgYXQ6IFs3LCAxXSwgbG9jYXRpb246IGRjc30KbGluZXM6CiAgLSB7ZnJvbTogWzAuNSwgMS40XSwgdG86IFRLLCBsYWJlbDogImVudHJhZGEiLCB2aWE6IFtbMywgMS40XV19CiAgLSB7ZnJvbTogVEssIHRvOiBQMSwgdmlhOiBbWzMsIDUuMl1dfQogIC0ge2Zyb206IFAxLCB0bzogTFYsIHZpYTogW1s3LCA0LjhdXX0KICAtIHtmcm9tOiBMViwgdG86IFsxMSwgNC44XSwgbGFiZWw6ICJzYWxpZGEifQogIC0ge2Zyb206IFRLLCB0bzogTFQsIGtpbmQ6IGNhcGlsbGFyeSwgdmlhOiBbWzQsIDJdXX0KICAtIHtmcm9tOiBMVCwgdG86IExJQywga2luZDogZWxlY3RyaWMsIHZpYTogW1s1LCAxXV19CiAgLSB7ZnJvbTogTElDLCB0bzogTFYsIGtpbmQ6IGVsZWN0cmljLCB2aWE6IFtbOC41LCAxXV19Cmlua1NhdmVyOiBmYWxzZQo) para explorarlo y modificarlo.

### Instrumento en blanco

```yaml
type: instrumentation
title: Instrumento en blanco
equipment:
  - {id: TK, kind: tank, at: [2, 2], label: "TK-1"}
instruments:
  - {id: LT, tag: "LT 1", at: [5, 1], blank: true}
lines:
  - {from: TK, to: LT, kind: capillary}
```

[![Instrumento en blanco](img/ks_control_instrumentation_blank.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogaW5zdHJ1bWVudGF0aW9uCnRpdGxlOiBJbnN0cnVtZW50byBlbiBibGFuY28KZXF1aXBtZW50OgogIC0ge2lkOiBUSywga2luZDogdGFuaywgYXQ6IFsyLCAyXSwgbGFiZWw6ICJUSy0xIn0KaW5zdHJ1bWVudHM6CiAgLSB7aWQ6IExULCB0YWc6ICJMVCAxIiwgYXQ6IFs1LCAxXSwgYmxhbms6IHRydWV9CmxpbmVzOgogIC0ge2Zyb206IFRLLCB0bzogTFQsIGtpbmQ6IGNhcGlsbGFyeX0K)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogaW5zdHJ1bWVudGF0aW9uCnRpdGxlOiBJbnN0cnVtZW50byBlbiBibGFuY28KZXF1aXBtZW50OgogIC0ge2lkOiBUSywga2luZDogdGFuaywgYXQ6IFsyLCAyXSwgbGFiZWw6ICJUSy0xIn0KaW5zdHJ1bWVudHM6CiAgLSB7aWQ6IExULCB0YWc6ICJMVCAxIiwgYXQ6IFs1LCAxXSwgYmxhbms6IHRydWV9CmxpbmVzOgogIC0ge2Zyb206IFRLLCB0bzogTFQsIGtpbmQ6IGNhcGlsbGFyeX0K) para explorarlo y modificarlo.

### Sin posiciones (disposición automática)

```yaml
type: instrumentation
title: Sin posiciones (disposición automática)
equipment:
  - {id: TK, kind: tank, label: "TK-101", level: 0.6}
  - {id: P1, kind: pump, label: "P-101"}
  - {id: LV, kind: control_valve, label: "LV-101"}
  - {id: HX, kind: heat_exchanger, label: "E-101"}
instruments:
  - {id: LT, tag: "LT 101"}
  - {id: LIC, tag: "LIC 101", location: dcs}
  - {id: TT, tag: "TT 101"}
lines:
  - {from: TK, to: P1}
  - {from: P1, to: LV}
  - {from: LV, to: HX}
  - {from: TK, to: LT, kind: capillary}
  - {from: LT, to: LIC, kind: electric}
  - {from: LIC, to: LV, kind: electric}
  - {from: HX, to: TT, kind: capillary}
```

[![Sin posiciones (disposición automática)](img/ks_control_instrumentation_auto.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogaW5zdHJ1bWVudGF0aW9uCnRpdGxlOiBTaW4gcG9zaWNpb25lcyAoZGlzcG9zaWNpw7NuIGF1dG9tw6F0aWNhKQplcXVpcG1lbnQ6CiAgLSB7aWQ6IFRLLCBraW5kOiB0YW5rLCBsYWJlbDogIlRLLTEwMSIsIGxldmVsOiAwLjZ9CiAgLSB7aWQ6IFAxLCBraW5kOiBwdW1wLCBsYWJlbDogIlAtMTAxIn0KICAtIHtpZDogTFYsIGtpbmQ6IGNvbnRyb2xfdmFsdmUsIGxhYmVsOiAiTFYtMTAxIn0KICAtIHtpZDogSFgsIGtpbmQ6IGhlYXRfZXhjaGFuZ2VyLCBsYWJlbDogIkUtMTAxIn0KaW5zdHJ1bWVudHM6CiAgLSB7aWQ6IExULCB0YWc6ICJMVCAxMDEifQogIC0ge2lkOiBMSUMsIHRhZzogIkxJQyAxMDEiLCBsb2NhdGlvbjogZGNzfQogIC0ge2lkOiBUVCwgdGFnOiAiVFQgMTAxIn0KbGluZXM6CiAgLSB7ZnJvbTogVEssIHRvOiBQMX0KICAtIHtmcm9tOiBQMSwgdG86IExWfQogIC0ge2Zyb206IExWLCB0bzogSFh9CiAgLSB7ZnJvbTogVEssIHRvOiBMVCwga2luZDogY2FwaWxsYXJ5fQogIC0ge2Zyb206IExULCB0bzogTElDLCBraW5kOiBlbGVjdHJpY30KICAtIHtmcm9tOiBMSUMsIHRvOiBMViwga2luZDogZWxlY3RyaWN9CiAgLSB7ZnJvbTogSFgsIHRvOiBUVCwga2luZDogY2FwaWxsYXJ5fQo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogaW5zdHJ1bWVudGF0aW9uCnRpdGxlOiBTaW4gcG9zaWNpb25lcyAoZGlzcG9zaWNpw7NuIGF1dG9tw6F0aWNhKQplcXVpcG1lbnQ6CiAgLSB7aWQ6IFRLLCBraW5kOiB0YW5rLCBsYWJlbDogIlRLLTEwMSIsIGxldmVsOiAwLjZ9CiAgLSB7aWQ6IFAxLCBraW5kOiBwdW1wLCBsYWJlbDogIlAtMTAxIn0KICAtIHtpZDogTFYsIGtpbmQ6IGNvbnRyb2xfdmFsdmUsIGxhYmVsOiAiTFYtMTAxIn0KICAtIHtpZDogSFgsIGtpbmQ6IGhlYXRfZXhjaGFuZ2VyLCBsYWJlbDogIkUtMTAxIn0KaW5zdHJ1bWVudHM6CiAgLSB7aWQ6IExULCB0YWc6ICJMVCAxMDEifQogIC0ge2lkOiBMSUMsIHRhZzogIkxJQyAxMDEiLCBsb2NhdGlvbjogZGNzfQogIC0ge2lkOiBUVCwgdGFnOiAiVFQgMTAxIn0KbGluZXM6CiAgLSB7ZnJvbTogVEssIHRvOiBQMX0KICAtIHtmcm9tOiBQMSwgdG86IExWfQogIC0ge2Zyb206IExWLCB0bzogSFh9CiAgLSB7ZnJvbTogVEssIHRvOiBMVCwga2luZDogY2FwaWxsYXJ5fQogIC0ge2Zyb206IExULCB0bzogTElDLCBraW5kOiBlbGVjdHJpY30KICAtIHtmcm9tOiBMSUMsIHRvOiBMViwga2luZDogZWxlY3RyaWN9CiAgLSB7ZnJvbTogSFgsIHRvOiBUVCwga2luZDogY2FwaWxsYXJ5fQo) para explorarlo y modificarlo.

## Notas

- Con la disposición automática conviene no usar `via`: son coordenadas fijas y no siguen a las piezas. Los extremos `[x, y]` de las líneas sí sirven: lo que sólo se conecta con uno se ubica a su lado.

## Ver también

[`ladder`](ladder.md), [`grafcet`](grafcet.md), [`cause_effect`](cause_effect.md), [`loop_diagram`](loop_diagram.md), [`single_line`](single_line.md), [`fault_tree`](fault_tree.md), [`attack_tree`](attack_tree.md), [`ics_zone`](ics_zone.md)
