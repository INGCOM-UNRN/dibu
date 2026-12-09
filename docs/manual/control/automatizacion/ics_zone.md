[Manual](../../README.md) › [Control de procesos](../README.md) › [Instrumentación, automatización y seguridad](README.md)

# Segmentación Purdue / IEC 62443 (`ics_zone`)

Representa zonas de red industrial según el modelo Purdue / IEC 62443 (desde Nivel 5
Enterprise hasta Nivel 0 Proceso, incluyendo Nivel 3.5 DMZ), sus activos y nivel objetivo
`sl_t`, y audita automáticamente el aislamiento de los conductos.

## Qué calcula

- La auditoría de cumplimiento Purdue / IEC 62443 (cruces directos IT→OT sin DMZ, conductos sin firewall y saltos de nivel).

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `ics_zone` | Obligatorio. |
| `zones` | lista |  | Lista de zonas `{id, level, label, sl_t, assets}` (`level`: `0` a `5` o `DMZ`). |
| `conduits` | lista |  | Lista de conductos `{from, to, label, protocol, firewall}`. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Ejemplos

### Segmentación Purdue / IEC 62443

```yaml
type: ics_zone
title: Segmentación Purdue / IEC 62443
zones:
  - { id: ERP, level: 4, label: Red Planta IT, sl_t: SL-1, assets: [ERP] }
  - { id: DMZ, level: DMZ, label: IDMZ Industrial, sl_t: SL-2, assets: [Jump Host] }
  - { id: OPS, level: 3, label: Operaciones OT, sl_t: SL-2, assets: [Historiador] }
  - { id: SCADA, level: 2, label: SCADA / HMI, sl_t: SL-3, assets: [HMI-01] }
  - { id: PLC, level: 1, label: Control PLC/SIS, sl_t: SL-3, assets: [PLC-01, SIS-01] }
conduits:
  - { from: ERP, to: DMZ, protocol: HTTPS, firewall: true }
  - { from: DMZ, to: OPS, protocol: OPC-UA, firewall: true }
  - { from: OPS, to: SCADA, protocol: OPC-UA, firewall: true }
  - { from: SCADA, to: PLC, protocol: PROFINET, firewall: true }
```

[![Segmentación Purdue / IEC 62443](img/ks_ind_purdue.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogaWNzX3pvbmUKdGl0bGU6IFNlZ21lbnRhY2nDs24gUHVyZHVlIC8gSUVDIDYyNDQzCnpvbmVzOgogIC0geyBpZDogRVJQLCBsZXZlbDogNCwgbGFiZWw6IFJlZCBQbGFudGEgSVQsIHNsX3Q6IFNMLTEsIGFzc2V0czogW0VSUF0gfQogIC0geyBpZDogRE1aLCBsZXZlbDogRE1aLCBsYWJlbDogSURNWiBJbmR1c3RyaWFsLCBzbF90OiBTTC0yLCBhc3NldHM6IFtKdW1wIEhvc3RdIH0KICAtIHsgaWQ6IE9QUywgbGV2ZWw6IDMsIGxhYmVsOiBPcGVyYWNpb25lcyBPVCwgc2xfdDogU0wtMiwgYXNzZXRzOiBbSGlzdG9yaWFkb3JdIH0KICAtIHsgaWQ6IFNDQURBLCBsZXZlbDogMiwgbGFiZWw6IFNDQURBIC8gSE1JLCBzbF90OiBTTC0zLCBhc3NldHM6IFtITUktMDFdIH0KICAtIHsgaWQ6IFBMQywgbGV2ZWw6IDEsIGxhYmVsOiBDb250cm9sIFBMQy9TSVMsIHNsX3Q6IFNMLTMsIGFzc2V0czogW1BMQy0wMSwgU0lTLTAxXSB9CmNvbmR1aXRzOgogIC0geyBmcm9tOiBFUlAsIHRvOiBETVosIHByb3RvY29sOiBIVFRQUywgZmlyZXdhbGw6IHRydWUgfQogIC0geyBmcm9tOiBETVosIHRvOiBPUFMsIHByb3RvY29sOiBPUEMtVUEsIGZpcmV3YWxsOiB0cnVlIH0KICAtIHsgZnJvbTogT1BTLCB0bzogU0NBREEsIHByb3RvY29sOiBPUEMtVUEsIGZpcmV3YWxsOiB0cnVlIH0KICAtIHsgZnJvbTogU0NBREEsIHRvOiBQTEMsIHByb3RvY29sOiBQUk9GSU5FVCwgZmlyZXdhbGw6IHRydWUgfQo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogaWNzX3pvbmUKdGl0bGU6IFNlZ21lbnRhY2nDs24gUHVyZHVlIC8gSUVDIDYyNDQzCnpvbmVzOgogIC0geyBpZDogRVJQLCBsZXZlbDogNCwgbGFiZWw6IFJlZCBQbGFudGEgSVQsIHNsX3Q6IFNMLTEsIGFzc2V0czogW0VSUF0gfQogIC0geyBpZDogRE1aLCBsZXZlbDogRE1aLCBsYWJlbDogSURNWiBJbmR1c3RyaWFsLCBzbF90OiBTTC0yLCBhc3NldHM6IFtKdW1wIEhvc3RdIH0KICAtIHsgaWQ6IE9QUywgbGV2ZWw6IDMsIGxhYmVsOiBPcGVyYWNpb25lcyBPVCwgc2xfdDogU0wtMiwgYXNzZXRzOiBbSGlzdG9yaWFkb3JdIH0KICAtIHsgaWQ6IFNDQURBLCBsZXZlbDogMiwgbGFiZWw6IFNDQURBIC8gSE1JLCBzbF90OiBTTC0zLCBhc3NldHM6IFtITUktMDFdIH0KICAtIHsgaWQ6IFBMQywgbGV2ZWw6IDEsIGxhYmVsOiBDb250cm9sIFBMQy9TSVMsIHNsX3Q6IFNMLTMsIGFzc2V0czogW1BMQy0wMSwgU0lTLTAxXSB9CmNvbmR1aXRzOgogIC0geyBmcm9tOiBFUlAsIHRvOiBETVosIHByb3RvY29sOiBIVFRQUywgZmlyZXdhbGw6IHRydWUgfQogIC0geyBmcm9tOiBETVosIHRvOiBPUFMsIHByb3RvY29sOiBPUEMtVUEsIGZpcmV3YWxsOiB0cnVlIH0KICAtIHsgZnJvbTogT1BTLCB0bzogU0NBREEsIHByb3RvY29sOiBPUEMtVUEsIGZpcmV3YWxsOiB0cnVlIH0KICAtIHsgZnJvbTogU0NBREEsIHRvOiBQTEMsIHByb3RvY29sOiBQUk9GSU5FVCwgZmlyZXdhbGw6IHRydWUgfQo) para explorarlo y modificarlo.

## Ver también

[`instrumentation`](instrumentation.md), [`ladder`](ladder.md), [`grafcet`](grafcet.md), [`cause_effect`](cause_effect.md), [`loop_diagram`](loop_diagram.md), [`single_line`](single_line.md), [`fault_tree`](fault_tree.md), [`attack_tree`](attack_tree.md)
