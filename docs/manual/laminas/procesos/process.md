[Manual](../../README.md) › [Láminas de página completa](../README.md) › [Procesos industriales](README.md)

# Diagrama de proceso (`process`)

Dibuja un diagrama de proceso industrial: equipos con los símbolos de ISO 10628, instrumentos
de ISA-5.1, cañerías y señales que se conectan a puertos con nombre (`P-101.discharge`,
`C-100.reflux`, `T-101.e@0.3`), con ruteo ortogonal y un salto donde se cruzan dos cañerías.
Las líneas llevan su número (`label`) y el de corriente (`stream`, en un rombo). Arriba puede
ir la banda de equipos de un PFD (`banner`) y abajo, la tabla de corrientes y la leyenda.
Con `page`, la grilla se elige para que el diagrama llene el área de dibujo de la hoja; las
letras y los trazos conservan su tamaño. Sin `page`, es un diagrama común.

El `at` de equipos e instrumentos es opcional: lo que no lo tiene se ubica solo, para tener
una primera disposición y después retocarla. Los equipos van por capas en la dirección del
flujo de las cañerías de proceso, a la altura que deja rectas sus cañerías; un equipo que
sólo se conecta por servicios o señales (un conector de vapor) va al lado del puerto al que
se conecta; los instrumentos, al lado de lo que miden, y los controladores, encima de sus
transmisores. Las posiciones que se dan se respetan y lo demás se acomoda alrededor.
`dibu layout --write archivo.yaml` escribe las posiciones elegidas en el archivo, para
retocarlas a mano.

## Qué calcula

- La grilla que llena el área de dibujo de la hoja (con `page`).
- El recorrido ortogonal de cada línea desde y hacia los puertos, y los saltos en los cruces.
- La ubicación de los ítems de la banda de equipos, sin superponerse.
- La posición de los equipos e instrumentos sin `at` (disposición automática).

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `process` | Obligatorio. |
| `equipment` | lista |  | Los equipos: `id`, `kind`, `at: [x, y]` (el centro, en unidades de la grilla; sin `at`, se ubica solo), `tag` (por omisión el id), `name` y `specs` (texto o lista), `size: [ancho, alto]`, `orientation` (`h` o `v`), `labelAt` (`below`, `above`, `left`, `right`) y `blank`. Según el tipo: `level` (0 a 1) en `tank`, `vessel` y `silo`; `open` en `tank`; `jacket` y `agitator` en `reactor`; `trays` y `packed` en `column`; `fail` (`open`, `closed`, `last`) en `control_valve`; `label` y `direction: left` en `offpage`. |
| `equipment[].kind` |  |  | `tank`, `vessel`, `reactor`, `column`, `pump`, `compressor`, `blower`, `heat_exchanger` (de tubos y coraza), `exchanger`, `air_cooler`, `furnace`, `filter`, `cyclone`, `mixer`, `silo`, `conveyor`, `motor`, válvulas (`valve`, `globe_valve`, `ball_valve`, `butterfly_valve`, `check_valve`, `control_valve`, `safety_valve`), `orifice`, `offpage` (conector a otra hoja) y `node` (una unión). |
| `instruments` | lista |  | Los instrumentos: `tag` (`"LIC 101"`; también es el id, salvo que se dé `id`), `at` (opcional, como en los equipos), `location` (`field`, `panel`, `panel_back`, `dcs`, `plc`, `computer`, `interlock`) y `blank`. |
| `lines` | lista |  | Las líneas: `from` y `to` (un id, `id.puerto` o `[x, y]`), `kind` (`process`, `minor`, `utility`, `electric`, `pneumatic`, `data`, `software`, `capillary`, `signal`), `via` (puntos intermedios), `route` (`hv`, `vh` o `auto`: el ruteo de las piezas ubicadas solas, con rodeo y Z), `label` (número de línea), `stream` (número de corriente) y `arrow`. |
| `lines[].puertos` |  |  | Cualquier equipo tiene `n`, `s`, `e` y `w`, y `n@0.25` a una fracción del lado. Además: `pump` `suction` y `discharge`; `compressor` y `blower` `suction` y `discharge`; `heat_exchanger` `tube_in`, `tube_out`, `shell_in` y `shell_out`; `column` `overhead`, `bottoms`, `feed`, `reflux`, `reboil` y `side_draw`; `tank` y `silo` `inlet` y `outlet`; `vessel` y `reactor` `inlet`, `outlet` y `vent` (y `jacket_in`, `jacket_out` en el reactor); `furnace` `inlet`, `outlet`, `fuel` y `stack`; `cyclone` `inlet`, `gas_out` y `solids_out`; las válvulas `in` y `out` (y `actuator` en `control_valve`). Un instrumento tiene `n`, `s`, `e` y `w`. |
| `areas` | lista |  | Áreas o límites de batería: `label` y `from: [x, y]` y `to: [x, y]`, o `members` (los ids de los equipos e instrumentos del área: el rectángulo los envuelve, y la disposición automática acomoda cada área como un bloque propio, sin mezclarse con las otras). |
| `banner` | sí/no |  | La banda de equipos de un PFD arriba del diagrama, con el tag, el nombre y los datos de cada equipo; junto al símbolo queda sólo el tag. |
| `streamTable` | objeto |  | La tabla de corrientes abajo: `title`, `columns` y `rows` (una lista por corriente). |
| `legend` | sí/no |  | La leyenda de los tipos de línea que aparecen (por omisión, sí, si hay más de uno). |
| `hops` | sí/no |  | Los saltos donde una cañería cruza otra (por omisión, sí). |
| `grid` | número |  | Píxeles por unidad de la grilla (de 4 a 400). Por omisión, 40; con `page`, la que llena la hoja. |
| `extent` | lista |  | El tamaño de la grilla `[ancho, alto]`, si tiene que ser mayor que lo que ocupan los equipos. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Ejemplos

### Lazo de nivel de un tanque

```yaml
type: process
title: Lazo de nivel de un tanque
equipment:
  - {id: T-101, kind: tank, at: [2, 2], name: Tanque pulmón, level: 0.6}
  - {id: P-101, kind: pump, at: [6, 4], name: Bomba}
  - {id: LV-101, kind: control_valve, at: [9, 3.55], fail: closed}
  - {id: SAL, kind: offpage, at: [12.5, 3.55], label: A PLANTA}
instruments:
  - {tag: LT 101, at: [4.5, 0.6]}
  - {tag: LIC 101, at: [9, 0.6], location: dcs}
lines:
  - {from: T-101.outlet, to: P-101.suction, label: 3"-P-101, stream: 1}
  - {from: P-101.discharge, to: LV-101.in}
  - {from: LV-101.out, to: SAL, stream: 2}
  - {from: T-101.n@0.8, to: LT 101.w, kind: capillary, arrow: false}
  - {from: LT 101, to: LIC 101, kind: electric}
  - {from: LIC 101, to: LV-101.actuator, kind: pneumatic}
```

[![Lazo de nivel de un tanque](img/ks_sheet_process_lazo.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogcHJvY2Vzcwp0aXRsZTogTGF6byBkZSBuaXZlbCBkZSB1biB0YW5xdWUKZXF1aXBtZW50OgogIC0ge2lkOiBULTEwMSwga2luZDogdGFuaywgYXQ6IFsyLCAyXSwgbmFtZTogVGFucXVlIHB1bG3Ds24sIGxldmVsOiAwLjZ9CiAgLSB7aWQ6IFAtMTAxLCBraW5kOiBwdW1wLCBhdDogWzYsIDRdLCBuYW1lOiBCb21iYX0KICAtIHtpZDogTFYtMTAxLCBraW5kOiBjb250cm9sX3ZhbHZlLCBhdDogWzksIDMuNTVdLCBmYWlsOiBjbG9zZWR9CiAgLSB7aWQ6IFNBTCwga2luZDogb2ZmcGFnZSwgYXQ6IFsxMi41LCAzLjU1XSwgbGFiZWw6IEEgUExBTlRBfQppbnN0cnVtZW50czoKICAtIHt0YWc6IExUIDEwMSwgYXQ6IFs0LjUsIDAuNl19CiAgLSB7dGFnOiBMSUMgMTAxLCBhdDogWzksIDAuNl0sIGxvY2F0aW9uOiBkY3N9CmxpbmVzOgogIC0ge2Zyb206IFQtMTAxLm91dGxldCwgdG86IFAtMTAxLnN1Y3Rpb24sIGxhYmVsOiAzIi1QLTEwMSwgc3RyZWFtOiAxfQogIC0ge2Zyb206IFAtMTAxLmRpc2NoYXJnZSwgdG86IExWLTEwMS5pbn0KICAtIHtmcm9tOiBMVi0xMDEub3V0LCB0bzogU0FMLCBzdHJlYW06IDJ9CiAgLSB7ZnJvbTogVC0xMDEubkAwLjgsIHRvOiBMVCAxMDEudywga2luZDogY2FwaWxsYXJ5LCBhcnJvdzogZmFsc2V9CiAgLSB7ZnJvbTogTFQgMTAxLCB0bzogTElDIDEwMSwga2luZDogZWxlY3RyaWN9CiAgLSB7ZnJvbTogTElDIDEwMSwgdG86IExWLTEwMS5hY3R1YXRvciwga2luZDogcG5ldW1hdGljfQo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogcHJvY2Vzcwp0aXRsZTogTGF6byBkZSBuaXZlbCBkZSB1biB0YW5xdWUKZXF1aXBtZW50OgogIC0ge2lkOiBULTEwMSwga2luZDogdGFuaywgYXQ6IFsyLCAyXSwgbmFtZTogVGFucXVlIHB1bG3Ds24sIGxldmVsOiAwLjZ9CiAgLSB7aWQ6IFAtMTAxLCBraW5kOiBwdW1wLCBhdDogWzYsIDRdLCBuYW1lOiBCb21iYX0KICAtIHtpZDogTFYtMTAxLCBraW5kOiBjb250cm9sX3ZhbHZlLCBhdDogWzksIDMuNTVdLCBmYWlsOiBjbG9zZWR9CiAgLSB7aWQ6IFNBTCwga2luZDogb2ZmcGFnZSwgYXQ6IFsxMi41LCAzLjU1XSwgbGFiZWw6IEEgUExBTlRBfQppbnN0cnVtZW50czoKICAtIHt0YWc6IExUIDEwMSwgYXQ6IFs0LjUsIDAuNl19CiAgLSB7dGFnOiBMSUMgMTAxLCBhdDogWzksIDAuNl0sIGxvY2F0aW9uOiBkY3N9CmxpbmVzOgogIC0ge2Zyb206IFQtMTAxLm91dGxldCwgdG86IFAtMTAxLnN1Y3Rpb24sIGxhYmVsOiAzIi1QLTEwMSwgc3RyZWFtOiAxfQogIC0ge2Zyb206IFAtMTAxLmRpc2NoYXJnZSwgdG86IExWLTEwMS5pbn0KICAtIHtmcm9tOiBMVi0xMDEub3V0LCB0bzogU0FMLCBzdHJlYW06IDJ9CiAgLSB7ZnJvbTogVC0xMDEubkAwLjgsIHRvOiBMVCAxMDEudywga2luZDogY2FwaWxsYXJ5LCBhcnJvdzogZmFsc2V9CiAgLSB7ZnJvbTogTFQgMTAxLCB0bzogTElDIDEwMSwga2luZDogZWxlY3RyaWN9CiAgLSB7ZnJvbTogTElDIDEwMSwgdG86IExWLTEwMS5hY3R1YXRvciwga2luZDogcG5ldW1hdGljfQo) para explorarlo y modificarlo.

### Sin posiciones (disposición automática)

```yaml
type: process
title: Sin posiciones (disposición automática)
equipment:
  - {id: ENT, kind: offpage, label: DE CARGA}
  - {id: T-101, kind: tank, name: Tanque pulmón, level: 0.6}
  - {id: P-101, kind: pump, name: Bomba}
  - {id: E-101, kind: exchanger, name: Calentador}
  - {id: TV-101, kind: control_valve, fail: closed}
  - {id: VAPOR, kind: offpage, label: VAPOR}
  - {id: SAL, kind: offpage, label: A PLANTA}
instruments:
  - {tag: LT 101}
  - {tag: TT 101}
  - {tag: TIC 101, location: dcs}
lines:
  - {from: ENT, to: T-101.inlet, stream: 1}
  - {from: T-101.outlet, to: P-101.suction, stream: 2}
  - {from: P-101.discharge, to: E-101.w}
  - {from: E-101.e, to: SAL, stream: 3}
  - {from: VAPOR, to: TV-101.in, kind: utility}
  - {from: TV-101.out, to: E-101.n, kind: utility}
  - {from: T-101.e@0.3, to: LT 101, kind: capillary, arrow: false}
  - {from: E-101.e, to: TT 101, kind: capillary, arrow: false}
  - {from: TT 101, to: TIC 101, kind: electric}
  - {from: TIC 101, to: TV-101.actuator, kind: pneumatic}
```

[![Sin posiciones (disposición automática)](img/ks_sheet_process_auto.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogcHJvY2Vzcwp0aXRsZTogU2luIHBvc2ljaW9uZXMgKGRpc3Bvc2ljacOzbiBhdXRvbcOhdGljYSkKZXF1aXBtZW50OgogIC0ge2lkOiBFTlQsIGtpbmQ6IG9mZnBhZ2UsIGxhYmVsOiBERSBDQVJHQX0KICAtIHtpZDogVC0xMDEsIGtpbmQ6IHRhbmssIG5hbWU6IFRhbnF1ZSBwdWxtw7NuLCBsZXZlbDogMC42fQogIC0ge2lkOiBQLTEwMSwga2luZDogcHVtcCwgbmFtZTogQm9tYmF9CiAgLSB7aWQ6IEUtMTAxLCBraW5kOiBleGNoYW5nZXIsIG5hbWU6IENhbGVudGFkb3J9CiAgLSB7aWQ6IFRWLTEwMSwga2luZDogY29udHJvbF92YWx2ZSwgZmFpbDogY2xvc2VkfQogIC0ge2lkOiBWQVBPUiwga2luZDogb2ZmcGFnZSwgbGFiZWw6IFZBUE9SfQogIC0ge2lkOiBTQUwsIGtpbmQ6IG9mZnBhZ2UsIGxhYmVsOiBBIFBMQU5UQX0KaW5zdHJ1bWVudHM6CiAgLSB7dGFnOiBMVCAxMDF9CiAgLSB7dGFnOiBUVCAxMDF9CiAgLSB7dGFnOiBUSUMgMTAxLCBsb2NhdGlvbjogZGNzfQpsaW5lczoKICAtIHtmcm9tOiBFTlQsIHRvOiBULTEwMS5pbmxldCwgc3RyZWFtOiAxfQogIC0ge2Zyb206IFQtMTAxLm91dGxldCwgdG86IFAtMTAxLnN1Y3Rpb24sIHN0cmVhbTogMn0KICAtIHtmcm9tOiBQLTEwMS5kaXNjaGFyZ2UsIHRvOiBFLTEwMS53fQogIC0ge2Zyb206IEUtMTAxLmUsIHRvOiBTQUwsIHN0cmVhbTogM30KICAtIHtmcm9tOiBWQVBPUiwgdG86IFRWLTEwMS5pbiwga2luZDogdXRpbGl0eX0KICAtIHtmcm9tOiBUVi0xMDEub3V0LCB0bzogRS0xMDEubiwga2luZDogdXRpbGl0eX0KICAtIHtmcm9tOiBULTEwMS5lQDAuMywgdG86IExUIDEwMSwga2luZDogY2FwaWxsYXJ5LCBhcnJvdzogZmFsc2V9CiAgLSB7ZnJvbTogRS0xMDEuZSwgdG86IFRUIDEwMSwga2luZDogY2FwaWxsYXJ5LCBhcnJvdzogZmFsc2V9CiAgLSB7ZnJvbTogVFQgMTAxLCB0bzogVElDIDEwMSwga2luZDogZWxlY3RyaWN9CiAgLSB7ZnJvbTogVElDIDEwMSwgdG86IFRWLTEwMS5hY3R1YXRvciwga2luZDogcG5ldW1hdGljfQo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogcHJvY2Vzcwp0aXRsZTogU2luIHBvc2ljaW9uZXMgKGRpc3Bvc2ljacOzbiBhdXRvbcOhdGljYSkKZXF1aXBtZW50OgogIC0ge2lkOiBFTlQsIGtpbmQ6IG9mZnBhZ2UsIGxhYmVsOiBERSBDQVJHQX0KICAtIHtpZDogVC0xMDEsIGtpbmQ6IHRhbmssIG5hbWU6IFRhbnF1ZSBwdWxtw7NuLCBsZXZlbDogMC42fQogIC0ge2lkOiBQLTEwMSwga2luZDogcHVtcCwgbmFtZTogQm9tYmF9CiAgLSB7aWQ6IEUtMTAxLCBraW5kOiBleGNoYW5nZXIsIG5hbWU6IENhbGVudGFkb3J9CiAgLSB7aWQ6IFRWLTEwMSwga2luZDogY29udHJvbF92YWx2ZSwgZmFpbDogY2xvc2VkfQogIC0ge2lkOiBWQVBPUiwga2luZDogb2ZmcGFnZSwgbGFiZWw6IFZBUE9SfQogIC0ge2lkOiBTQUwsIGtpbmQ6IG9mZnBhZ2UsIGxhYmVsOiBBIFBMQU5UQX0KaW5zdHJ1bWVudHM6CiAgLSB7dGFnOiBMVCAxMDF9CiAgLSB7dGFnOiBUVCAxMDF9CiAgLSB7dGFnOiBUSUMgMTAxLCBsb2NhdGlvbjogZGNzfQpsaW5lczoKICAtIHtmcm9tOiBFTlQsIHRvOiBULTEwMS5pbmxldCwgc3RyZWFtOiAxfQogIC0ge2Zyb206IFQtMTAxLm91dGxldCwgdG86IFAtMTAxLnN1Y3Rpb24sIHN0cmVhbTogMn0KICAtIHtmcm9tOiBQLTEwMS5kaXNjaGFyZ2UsIHRvOiBFLTEwMS53fQogIC0ge2Zyb206IEUtMTAxLmUsIHRvOiBTQUwsIHN0cmVhbTogM30KICAtIHtmcm9tOiBWQVBPUiwgdG86IFRWLTEwMS5pbiwga2luZDogdXRpbGl0eX0KICAtIHtmcm9tOiBUVi0xMDEub3V0LCB0bzogRS0xMDEubiwga2luZDogdXRpbGl0eX0KICAtIHtmcm9tOiBULTEwMS5lQDAuMywgdG86IExUIDEwMSwga2luZDogY2FwaWxsYXJ5LCBhcnJvdzogZmFsc2V9CiAgLSB7ZnJvbTogRS0xMDEuZSwgdG86IFRUIDEwMSwga2luZDogY2FwaWxsYXJ5LCBhcnJvdzogZmFsc2V9CiAgLSB7ZnJvbTogVFQgMTAxLCB0bzogVElDIDEwMSwga2luZDogZWxlY3RyaWN9CiAgLSB7ZnJvbTogVElDIDEwMSwgdG86IFRWLTEwMS5hY3R1YXRvciwga2luZDogcG5ldW1hdGljfQo) para explorarlo y modificarlo.

### Áreas por miembros

```yaml
type: process
title: Áreas por miembros
equipment:
  - {id: TK-101, kind: tank, name: Carga}
  - {id: P-101, kind: pump}
  - {id: E-201, kind: exchanger, name: Calentador}
  - {id: R-201, kind: reactor, name: Reactor}
  - {id: P-201, kind: pump}
  - {id: SAL, kind: offpage, label: A PLANTA}
instruments:
  - {tag: LT 101}
  - {tag: TT 201}
lines:
  - {from: TK-101.outlet, to: P-101.suction}
  - {from: P-101.discharge, to: E-201.w}
  - {from: E-201.e, to: R-201.inlet}
  - {from: R-201.outlet, to: P-201.suction}
  - {from: P-201.discharge, to: SAL}
  - {from: TK-101.e@0.3, to: LT 101, kind: capillary, arrow: false}
  - {from: R-201.e@0.4, to: TT 201, kind: capillary, arrow: false}
areas:
  - {label: Área 100 — Carga, members: [TK-101, P-101, LT 101]}
  - {label: Área 200 — Reacción, members: [E-201, R-201, P-201, TT 201]}
```

[![Áreas por miembros](img/ks_sheet_process_areas.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogcHJvY2Vzcwp0aXRsZTogw4FyZWFzIHBvciBtaWVtYnJvcwplcXVpcG1lbnQ6CiAgLSB7aWQ6IFRLLTEwMSwga2luZDogdGFuaywgbmFtZTogQ2FyZ2F9CiAgLSB7aWQ6IFAtMTAxLCBraW5kOiBwdW1wfQogIC0ge2lkOiBFLTIwMSwga2luZDogZXhjaGFuZ2VyLCBuYW1lOiBDYWxlbnRhZG9yfQogIC0ge2lkOiBSLTIwMSwga2luZDogcmVhY3RvciwgbmFtZTogUmVhY3Rvcn0KICAtIHtpZDogUC0yMDEsIGtpbmQ6IHB1bXB9CiAgLSB7aWQ6IFNBTCwga2luZDogb2ZmcGFnZSwgbGFiZWw6IEEgUExBTlRBfQppbnN0cnVtZW50czoKICAtIHt0YWc6IExUIDEwMX0KICAtIHt0YWc6IFRUIDIwMX0KbGluZXM6CiAgLSB7ZnJvbTogVEstMTAxLm91dGxldCwgdG86IFAtMTAxLnN1Y3Rpb259CiAgLSB7ZnJvbTogUC0xMDEuZGlzY2hhcmdlLCB0bzogRS0yMDEud30KICAtIHtmcm9tOiBFLTIwMS5lLCB0bzogUi0yMDEuaW5sZXR9CiAgLSB7ZnJvbTogUi0yMDEub3V0bGV0LCB0bzogUC0yMDEuc3VjdGlvbn0KICAtIHtmcm9tOiBQLTIwMS5kaXNjaGFyZ2UsIHRvOiBTQUx9CiAgLSB7ZnJvbTogVEstMTAxLmVAMC4zLCB0bzogTFQgMTAxLCBraW5kOiBjYXBpbGxhcnksIGFycm93OiBmYWxzZX0KICAtIHtmcm9tOiBSLTIwMS5lQDAuNCwgdG86IFRUIDIwMSwga2luZDogY2FwaWxsYXJ5LCBhcnJvdzogZmFsc2V9CmFyZWFzOgogIC0ge2xhYmVsOiDDgXJlYSAxMDAg4oCUIENhcmdhLCBtZW1iZXJzOiBbVEstMTAxLCBQLTEwMSwgTFQgMTAxXX0KICAtIHtsYWJlbDogw4FyZWEgMjAwIOKAlCBSZWFjY2nDs24sIG1lbWJlcnM6IFtFLTIwMSwgUi0yMDEsIFAtMjAxLCBUVCAyMDFdfQo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogcHJvY2Vzcwp0aXRsZTogw4FyZWFzIHBvciBtaWVtYnJvcwplcXVpcG1lbnQ6CiAgLSB7aWQ6IFRLLTEwMSwga2luZDogdGFuaywgbmFtZTogQ2FyZ2F9CiAgLSB7aWQ6IFAtMTAxLCBraW5kOiBwdW1wfQogIC0ge2lkOiBFLTIwMSwga2luZDogZXhjaGFuZ2VyLCBuYW1lOiBDYWxlbnRhZG9yfQogIC0ge2lkOiBSLTIwMSwga2luZDogcmVhY3RvciwgbmFtZTogUmVhY3Rvcn0KICAtIHtpZDogUC0yMDEsIGtpbmQ6IHB1bXB9CiAgLSB7aWQ6IFNBTCwga2luZDogb2ZmcGFnZSwgbGFiZWw6IEEgUExBTlRBfQppbnN0cnVtZW50czoKICAtIHt0YWc6IExUIDEwMX0KICAtIHt0YWc6IFRUIDIwMX0KbGluZXM6CiAgLSB7ZnJvbTogVEstMTAxLm91dGxldCwgdG86IFAtMTAxLnN1Y3Rpb259CiAgLSB7ZnJvbTogUC0xMDEuZGlzY2hhcmdlLCB0bzogRS0yMDEud30KICAtIHtmcm9tOiBFLTIwMS5lLCB0bzogUi0yMDEuaW5sZXR9CiAgLSB7ZnJvbTogUi0yMDEub3V0bGV0LCB0bzogUC0yMDEuc3VjdGlvbn0KICAtIHtmcm9tOiBQLTIwMS5kaXNjaGFyZ2UsIHRvOiBTQUx9CiAgLSB7ZnJvbTogVEstMTAxLmVAMC4zLCB0bzogTFQgMTAxLCBraW5kOiBjYXBpbGxhcnksIGFycm93OiBmYWxzZX0KICAtIHtmcm9tOiBSLTIwMS5lQDAuNCwgdG86IFRUIDIwMSwga2luZDogY2FwaWxsYXJ5LCBhcnJvdzogZmFsc2V9CmFyZWFzOgogIC0ge2xhYmVsOiDDgXJlYSAxMDAg4oCUIENhcmdhLCBtZW1iZXJzOiBbVEstMTAxLCBQLTEwMSwgTFQgMTAxXX0KICAtIHtsYWJlbDogw4FyZWEgMjAwIOKAlCBSZWFjY2nDs24sIG1lbWJlcnM6IFtFLTIwMSwgUi0yMDEsIFAtMjAxLCBUVCAyMDFdfQo) para explorarlo y modificarlo.

### Reactor con precalentamiento (PFD)

```yaml
type: process
title: Reactor con precalentamiento (PFD)
banner: true
hops: true
grid: 36
extent: [16, 7]
equipment:
  - {id: P-201, kind: pump, at: [1.5, 5], name: Bomba de carga, specs: "4 m³/h"}
  - {id: E-201, kind: heat_exchanger, at: [5, 4.55], name: Precalentador, specs: "60 kW"}
  - {id: R-201, kind: reactor, at: [9.5, 3.6], jacket: true, name: Reactor, specs: "2 m³"}
  - {id: C-201, kind: column, at: [13.5, 3.2], size: [0.9, 4.4], packed: true, name: Lavador}
  - {id: VAP, kind: offpage, at: [5.6, 1.2], label: VAPOR}
lines:
  - {from: P-201.discharge, to: E-201.tube_in, stream: 1}
  - {from: E-201.tube_out, to: R-201.inlet, via: [[3.4, 5.6], [7.2, 5.6], [7.2, 1.6], [9.06, 1.6]], stream: 2}
  - {from: R-201.outlet, to: C-201.feed, stream: 3}
  - {from: VAP, to: E-201.shell_in, kind: utility}
  - {from: VAP.out, to: R-201.jacket_in, kind: utility, via: [[11.2, 1.2], [11.2, 4.68]]}
areas:
  - {label: Unidad 200, from: [0.4, 0.4], to: [15, 6.6]}
streamTable:
  title: Corrientes
  columns: [N.º, "T (°C)", "Caudal (kg/h)"]
  rows:
    - [1, 25, 4000]
    - [2, 90, 4000]
    - [3, 120, 3900]
legend: true
```

[![Reactor con precalentamiento (PFD)](img/ks_sheet_process_pfd.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogcHJvY2Vzcwp0aXRsZTogUmVhY3RvciBjb24gcHJlY2FsZW50YW1pZW50byAoUEZEKQpiYW5uZXI6IHRydWUKaG9wczogdHJ1ZQpncmlkOiAzNgpleHRlbnQ6IFsxNiwgN10KZXF1aXBtZW50OgogIC0ge2lkOiBQLTIwMSwga2luZDogcHVtcCwgYXQ6IFsxLjUsIDVdLCBuYW1lOiBCb21iYSBkZSBjYXJnYSwgc3BlY3M6ICI0IG3Csy9oIn0KICAtIHtpZDogRS0yMDEsIGtpbmQ6IGhlYXRfZXhjaGFuZ2VyLCBhdDogWzUsIDQuNTVdLCBuYW1lOiBQcmVjYWxlbnRhZG9yLCBzcGVjczogIjYwIGtXIn0KICAtIHtpZDogUi0yMDEsIGtpbmQ6IHJlYWN0b3IsIGF0OiBbOS41LCAzLjZdLCBqYWNrZXQ6IHRydWUsIG5hbWU6IFJlYWN0b3IsIHNwZWNzOiAiMiBtwrMifQogIC0ge2lkOiBDLTIwMSwga2luZDogY29sdW1uLCBhdDogWzEzLjUsIDMuMl0sIHNpemU6IFswLjksIDQuNF0sIHBhY2tlZDogdHJ1ZSwgbmFtZTogTGF2YWRvcn0KICAtIHtpZDogVkFQLCBraW5kOiBvZmZwYWdlLCBhdDogWzUuNiwgMS4yXSwgbGFiZWw6IFZBUE9SfQpsaW5lczoKICAtIHtmcm9tOiBQLTIwMS5kaXNjaGFyZ2UsIHRvOiBFLTIwMS50dWJlX2luLCBzdHJlYW06IDF9CiAgLSB7ZnJvbTogRS0yMDEudHViZV9vdXQsIHRvOiBSLTIwMS5pbmxldCwgdmlhOiBbWzMuNCwgNS42XSwgWzcuMiwgNS42XSwgWzcuMiwgMS42XSwgWzkuMDYsIDEuNl1dLCBzdHJlYW06IDJ9CiAgLSB7ZnJvbTogUi0yMDEub3V0bGV0LCB0bzogQy0yMDEuZmVlZCwgc3RyZWFtOiAzfQogIC0ge2Zyb206IFZBUCwgdG86IEUtMjAxLnNoZWxsX2luLCBraW5kOiB1dGlsaXR5fQogIC0ge2Zyb206IFZBUC5vdXQsIHRvOiBSLTIwMS5qYWNrZXRfaW4sIGtpbmQ6IHV0aWxpdHksIHZpYTogW1sxMS4yLCAxLjJdLCBbMTEuMiwgNC42OF1dfQphcmVhczoKICAtIHtsYWJlbDogVW5pZGFkIDIwMCwgZnJvbTogWzAuNCwgMC40XSwgdG86IFsxNSwgNi42XX0Kc3RyZWFtVGFibGU6CiAgdGl0bGU6IENvcnJpZW50ZXMKICBjb2x1bW5zOiBbTi7CuiwgIlQgKMKwQykiLCAiQ2F1ZGFsIChrZy9oKSJdCiAgcm93czoKICAgIC0gWzEsIDI1LCA0MDAwXQogICAgLSBbMiwgOTAsIDQwMDBdCiAgICAtIFszLCAxMjAsIDM5MDBdCmxlZ2VuZDogdHJ1ZQo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogcHJvY2Vzcwp0aXRsZTogUmVhY3RvciBjb24gcHJlY2FsZW50YW1pZW50byAoUEZEKQpiYW5uZXI6IHRydWUKaG9wczogdHJ1ZQpncmlkOiAzNgpleHRlbnQ6IFsxNiwgN10KZXF1aXBtZW50OgogIC0ge2lkOiBQLTIwMSwga2luZDogcHVtcCwgYXQ6IFsxLjUsIDVdLCBuYW1lOiBCb21iYSBkZSBjYXJnYSwgc3BlY3M6ICI0IG3Csy9oIn0KICAtIHtpZDogRS0yMDEsIGtpbmQ6IGhlYXRfZXhjaGFuZ2VyLCBhdDogWzUsIDQuNTVdLCBuYW1lOiBQcmVjYWxlbnRhZG9yLCBzcGVjczogIjYwIGtXIn0KICAtIHtpZDogUi0yMDEsIGtpbmQ6IHJlYWN0b3IsIGF0OiBbOS41LCAzLjZdLCBqYWNrZXQ6IHRydWUsIG5hbWU6IFJlYWN0b3IsIHNwZWNzOiAiMiBtwrMifQogIC0ge2lkOiBDLTIwMSwga2luZDogY29sdW1uLCBhdDogWzEzLjUsIDMuMl0sIHNpemU6IFswLjksIDQuNF0sIHBhY2tlZDogdHJ1ZSwgbmFtZTogTGF2YWRvcn0KICAtIHtpZDogVkFQLCBraW5kOiBvZmZwYWdlLCBhdDogWzUuNiwgMS4yXSwgbGFiZWw6IFZBUE9SfQpsaW5lczoKICAtIHtmcm9tOiBQLTIwMS5kaXNjaGFyZ2UsIHRvOiBFLTIwMS50dWJlX2luLCBzdHJlYW06IDF9CiAgLSB7ZnJvbTogRS0yMDEudHViZV9vdXQsIHRvOiBSLTIwMS5pbmxldCwgdmlhOiBbWzMuNCwgNS42XSwgWzcuMiwgNS42XSwgWzcuMiwgMS42XSwgWzkuMDYsIDEuNl1dLCBzdHJlYW06IDJ9CiAgLSB7ZnJvbTogUi0yMDEub3V0bGV0LCB0bzogQy0yMDEuZmVlZCwgc3RyZWFtOiAzfQogIC0ge2Zyb206IFZBUCwgdG86IEUtMjAxLnNoZWxsX2luLCBraW5kOiB1dGlsaXR5fQogIC0ge2Zyb206IFZBUC5vdXQsIHRvOiBSLTIwMS5qYWNrZXRfaW4sIGtpbmQ6IHV0aWxpdHksIHZpYTogW1sxMS4yLCAxLjJdLCBbMTEuMiwgNC42OF1dfQphcmVhczoKICAtIHtsYWJlbDogVW5pZGFkIDIwMCwgZnJvbTogWzAuNCwgMC40XSwgdG86IFsxNSwgNi42XX0Kc3RyZWFtVGFibGU6CiAgdGl0bGU6IENvcnJpZW50ZXMKICBjb2x1bW5zOiBbTi7CuiwgIlQgKMKwQykiLCAiQ2F1ZGFsIChrZy9oKSJdCiAgcm93czoKICAgIC0gWzEsIDI1LCA0MDAwXQogICAgLSBbMiwgOTAsIDQwMDBdCiAgICAtIFszLCAxMjAsIDM5MDBdCmxlZ2VuZDogdHJ1ZQo) para explorarlo y modificarlo.

### Separador flash

```yaml
type: process
title: Separador flash
page:
  size: A5
  titleBlock: {drawing: PID-300, date: "2026-12-02", drawnBy: dibu, sheet: 1/1}
equipment:
  - {id: V-301, kind: vessel, at: [5, 3], name: Separador, level: 0.4}
  - {id: CV-301, kind: control_valve, at: [1.5, 2.55]}
  - {id: PSV-301, kind: safety_valve, at: [7.5, 0.4]}
  - {id: F-301, kind: filter, at: [9, 5.2]}
instruments:
  - {tag: PIC 301, at: [3, 0.4], location: plc}
  - {tag: LAH 301, at: [8, 2.5], location: interlock}
lines:
  - {from: [0, 2.55], to: CV-301.in}
  - {from: CV-301.out, to: V-301.w@0.27}
  - {from: V-301.vent, to: PSV-301.in, kind: minor}
  - {from: V-301.outlet, to: F-301.in, route: vh}
  - {from: PIC 301, to: CV-301.actuator, kind: software}
  - {from: V-301.e@0.6, to: LAH 301, kind: signal}
```

[![Separador flash](img/ks_sheet_process_hoja.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogcHJvY2Vzcwp0aXRsZTogU2VwYXJhZG9yIGZsYXNoCnBhZ2U6CiAgc2l6ZTogQTUKICB0aXRsZUJsb2NrOiB7ZHJhd2luZzogUElELTMwMCwgZGF0ZTogIjIwMjYtMTItMDIiLCBkcmF3bkJ5OiBkaWJ1LCBzaGVldDogMS8xfQplcXVpcG1lbnQ6CiAgLSB7aWQ6IFYtMzAxLCBraW5kOiB2ZXNzZWwsIGF0OiBbNSwgM10sIG5hbWU6IFNlcGFyYWRvciwgbGV2ZWw6IDAuNH0KICAtIHtpZDogQ1YtMzAxLCBraW5kOiBjb250cm9sX3ZhbHZlLCBhdDogWzEuNSwgMi41NV19CiAgLSB7aWQ6IFBTVi0zMDEsIGtpbmQ6IHNhZmV0eV92YWx2ZSwgYXQ6IFs3LjUsIDAuNF19CiAgLSB7aWQ6IEYtMzAxLCBraW5kOiBmaWx0ZXIsIGF0OiBbOSwgNS4yXX0KaW5zdHJ1bWVudHM6CiAgLSB7dGFnOiBQSUMgMzAxLCBhdDogWzMsIDAuNF0sIGxvY2F0aW9uOiBwbGN9CiAgLSB7dGFnOiBMQUggMzAxLCBhdDogWzgsIDIuNV0sIGxvY2F0aW9uOiBpbnRlcmxvY2t9CmxpbmVzOgogIC0ge2Zyb206IFswLCAyLjU1XSwgdG86IENWLTMwMS5pbn0KICAtIHtmcm9tOiBDVi0zMDEub3V0LCB0bzogVi0zMDEud0AwLjI3fQogIC0ge2Zyb206IFYtMzAxLnZlbnQsIHRvOiBQU1YtMzAxLmluLCBraW5kOiBtaW5vcn0KICAtIHtmcm9tOiBWLTMwMS5vdXRsZXQsIHRvOiBGLTMwMS5pbiwgcm91dGU6IHZofQogIC0ge2Zyb206IFBJQyAzMDEsIHRvOiBDVi0zMDEuYWN0dWF0b3IsIGtpbmQ6IHNvZnR3YXJlfQogIC0ge2Zyb206IFYtMzAxLmVAMC42LCB0bzogTEFIIDMwMSwga2luZDogc2lnbmFsfQo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogcHJvY2Vzcwp0aXRsZTogU2VwYXJhZG9yIGZsYXNoCnBhZ2U6CiAgc2l6ZTogQTUKICB0aXRsZUJsb2NrOiB7ZHJhd2luZzogUElELTMwMCwgZGF0ZTogIjIwMjYtMTItMDIiLCBkcmF3bkJ5OiBkaWJ1LCBzaGVldDogMS8xfQplcXVpcG1lbnQ6CiAgLSB7aWQ6IFYtMzAxLCBraW5kOiB2ZXNzZWwsIGF0OiBbNSwgM10sIG5hbWU6IFNlcGFyYWRvciwgbGV2ZWw6IDAuNH0KICAtIHtpZDogQ1YtMzAxLCBraW5kOiBjb250cm9sX3ZhbHZlLCBhdDogWzEuNSwgMi41NV19CiAgLSB7aWQ6IFBTVi0zMDEsIGtpbmQ6IHNhZmV0eV92YWx2ZSwgYXQ6IFs3LjUsIDAuNF19CiAgLSB7aWQ6IEYtMzAxLCBraW5kOiBmaWx0ZXIsIGF0OiBbOSwgNS4yXX0KaW5zdHJ1bWVudHM6CiAgLSB7dGFnOiBQSUMgMzAxLCBhdDogWzMsIDAuNF0sIGxvY2F0aW9uOiBwbGN9CiAgLSB7dGFnOiBMQUggMzAxLCBhdDogWzgsIDIuNV0sIGxvY2F0aW9uOiBpbnRlcmxvY2t9CmxpbmVzOgogIC0ge2Zyb206IFswLCAyLjU1XSwgdG86IENWLTMwMS5pbn0KICAtIHtmcm9tOiBDVi0zMDEub3V0LCB0bzogVi0zMDEud0AwLjI3fQogIC0ge2Zyb206IFYtMzAxLnZlbnQsIHRvOiBQU1YtMzAxLmluLCBraW5kOiBtaW5vcn0KICAtIHtmcm9tOiBWLTMwMS5vdXRsZXQsIHRvOiBGLTMwMS5pbiwgcm91dGU6IHZofQogIC0ge2Zyb206IFBJQyAzMDEsIHRvOiBDVi0zMDEuYWN0dWF0b3IsIGtpbmQ6IHNvZnR3YXJlfQogIC0ge2Zyb206IFYtMzAxLmVAMC42LCB0bzogTEFIIDMwMSwga2luZDogc2lnbmFsfQo) para explorarlo y modificarlo.

## Notas

- Las cañerías (`process`, `minor`, `utility`) llevan flecha al llegar y saltan al cruzar otra cañería; las señales se cruzan sin salto.
- Un extremo sin puerto (`from: T-101`) se apoya en el borde del equipo, hacia el tramo vecino.
- Con la disposición automática, los extremos `[x, y]` de las líneas son puntos fijos: lo que sólo se conecta con uno se ubica a su lado. Para las entradas y salidas de la planta conviene `offpage`, que se ubica solo. Las `areas` con `from`/`to` son fijas; con `members` siguen a sus equipos. En plantas grandes (como la A0 de `generar_complejo.py`) da un punto de partida, no un dibujo terminado.
- Entre piezas ubicadas solas, el ruteo es un poco más cuidadoso: una línea cuyo puerto mira al revés (como la salida de tubos de un `heat_exchanger`, del mismo lado que la entrada) rodea la pieza por debajo de su rótulo en lugar de atravesarla, y dos puertos enfrentados se unen con una Z quebrada a mitad de camino. Con `at`, el recorrido es el de siempre (y se ajusta con `via` y `route`); `route: auto` pide el de las piezas ubicadas solas, y `dibu layout` lo escribe en las líneas que lo usan, para que el dibujo no cambie al escribir los `at`.
- El tipo y el modo de página completa están en el crate `dibu-sheet`, que entra en la CLI y no en `dibu-wasm`.
- Para una planta entera en A0, ver `fixtures/laminas/` y sus generadores `generar_stress.py` (unidades iguales en grilla) y `generar_complejo.py` (siete áreas distintas con rack de servicios).
