[Manual](../../README.md) › [Control de procesos](../README.md) › [Instrumentación, automatización y seguridad](README.md)

# Diagrama Unifilar Eléctrico (`single_line`)

Dibuja un diagrama unifilar eléctrico simplificado con barras de media/baja tensión,
transformadores, interruptores (abiertos o cerrados), motores, generadores, relés y UPS.

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `single_line` | Obligatorio. |
| `elements` | lista |  | Elementos `{id, kind, label, specs, voltage, state, length, at}` (`bus`, `transformer`, `breaker`, `motor`, `ups`, `generator`, `relay`, `load`, `feeder`). |
| `connections` | lista |  | Conexiones `{from, to, label}`. |
| `grid` | número |  | Paso de grilla en píxeles (30 a 200). |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Ejemplos

### Unifilar Eléctrico 13.2 kV / 400 V

```yaml
type: single_line
title: Unifilar Eléctrico 13.2 kV / 400 V
elements:
  - { id: G1, kind: generator, label: RED 13.2 kV, at: [3, 0] }
  - { id: T1, kind: transformer, label: TR-01, specs: "1000 kVA", at: [3, 1.4] }
  - { id: B1, kind: bus, label: CCM-01, voltage: "400 V", length: 6, at: [3, 2.8] }
  - { id: CB1, kind: breaker, label: QF-01, at: [1, 4.0] }
  - { id: CB2, kind: breaker, label: QF-02, at: [3, 4.0] }
  - { id: CB3, kind: breaker, label: QF-03, state: open, at: [5, 4.0] }
  - { id: M1, kind: motor, label: C-051A, specs: "250 kW", at: [1, 5.2] }
  - { id: M2, kind: motor, label: P-101A, specs: "45 kW", at: [3, 5.2] }
  - { id: U1, kind: ups, label: UPS-ESD, specs: "20 kVA", at: [5, 5.2] }
connections:
  - { from: G1, to: T1 }
  - { from: T1, to: B1 }
  - { from: B1, to: CB1 }
  - { from: B1, to: CB2 }
  - { from: B1, to: CB3 }
  - { from: CB1, to: M1 }
  - { from: CB2, to: M2 }
  - { from: CB3, to: U1 }
```

[![Unifilar Eléctrico 13.2 kV / 400 V](img/ks_ind_unifilar.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogc2luZ2xlX2xpbmUKdGl0bGU6IFVuaWZpbGFyIEVsw6ljdHJpY28gMTMuMiBrViAvIDQwMCBWCmVsZW1lbnRzOgogIC0geyBpZDogRzEsIGtpbmQ6IGdlbmVyYXRvciwgbGFiZWw6IFJFRCAxMy4yIGtWLCBhdDogWzMsIDBdIH0KICAtIHsgaWQ6IFQxLCBraW5kOiB0cmFuc2Zvcm1lciwgbGFiZWw6IFRSLTAxLCBzcGVjczogIjEwMDAga1ZBIiwgYXQ6IFszLCAxLjRdIH0KICAtIHsgaWQ6IEIxLCBraW5kOiBidXMsIGxhYmVsOiBDQ00tMDEsIHZvbHRhZ2U6ICI0MDAgViIsIGxlbmd0aDogNiwgYXQ6IFszLCAyLjhdIH0KICAtIHsgaWQ6IENCMSwga2luZDogYnJlYWtlciwgbGFiZWw6IFFGLTAxLCBhdDogWzEsIDQuMF0gfQogIC0geyBpZDogQ0IyLCBraW5kOiBicmVha2VyLCBsYWJlbDogUUYtMDIsIGF0OiBbMywgNC4wXSB9CiAgLSB7IGlkOiBDQjMsIGtpbmQ6IGJyZWFrZXIsIGxhYmVsOiBRRi0wMywgc3RhdGU6IG9wZW4sIGF0OiBbNSwgNC4wXSB9CiAgLSB7IGlkOiBNMSwga2luZDogbW90b3IsIGxhYmVsOiBDLTA1MUEsIHNwZWNzOiAiMjUwIGtXIiwgYXQ6IFsxLCA1LjJdIH0KICAtIHsgaWQ6IE0yLCBraW5kOiBtb3RvciwgbGFiZWw6IFAtMTAxQSwgc3BlY3M6ICI0NSBrVyIsIGF0OiBbMywgNS4yXSB9CiAgLSB7IGlkOiBVMSwga2luZDogdXBzLCBsYWJlbDogVVBTLUVTRCwgc3BlY3M6ICIyMCBrVkEiLCBhdDogWzUsIDUuMl0gfQpjb25uZWN0aW9uczoKICAtIHsgZnJvbTogRzEsIHRvOiBUMSB9CiAgLSB7IGZyb206IFQxLCB0bzogQjEgfQogIC0geyBmcm9tOiBCMSwgdG86IENCMSB9CiAgLSB7IGZyb206IEIxLCB0bzogQ0IyIH0KICAtIHsgZnJvbTogQjEsIHRvOiBDQjMgfQogIC0geyBmcm9tOiBDQjEsIHRvOiBNMSB9CiAgLSB7IGZyb206IENCMiwgdG86IE0yIH0KICAtIHsgZnJvbTogQ0IzLCB0bzogVTEgfQo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogc2luZ2xlX2xpbmUKdGl0bGU6IFVuaWZpbGFyIEVsw6ljdHJpY28gMTMuMiBrViAvIDQwMCBWCmVsZW1lbnRzOgogIC0geyBpZDogRzEsIGtpbmQ6IGdlbmVyYXRvciwgbGFiZWw6IFJFRCAxMy4yIGtWLCBhdDogWzMsIDBdIH0KICAtIHsgaWQ6IFQxLCBraW5kOiB0cmFuc2Zvcm1lciwgbGFiZWw6IFRSLTAxLCBzcGVjczogIjEwMDAga1ZBIiwgYXQ6IFszLCAxLjRdIH0KICAtIHsgaWQ6IEIxLCBraW5kOiBidXMsIGxhYmVsOiBDQ00tMDEsIHZvbHRhZ2U6ICI0MDAgViIsIGxlbmd0aDogNiwgYXQ6IFszLCAyLjhdIH0KICAtIHsgaWQ6IENCMSwga2luZDogYnJlYWtlciwgbGFiZWw6IFFGLTAxLCBhdDogWzEsIDQuMF0gfQogIC0geyBpZDogQ0IyLCBraW5kOiBicmVha2VyLCBsYWJlbDogUUYtMDIsIGF0OiBbMywgNC4wXSB9CiAgLSB7IGlkOiBDQjMsIGtpbmQ6IGJyZWFrZXIsIGxhYmVsOiBRRi0wMywgc3RhdGU6IG9wZW4sIGF0OiBbNSwgNC4wXSB9CiAgLSB7IGlkOiBNMSwga2luZDogbW90b3IsIGxhYmVsOiBDLTA1MUEsIHNwZWNzOiAiMjUwIGtXIiwgYXQ6IFsxLCA1LjJdIH0KICAtIHsgaWQ6IE0yLCBraW5kOiBtb3RvciwgbGFiZWw6IFAtMTAxQSwgc3BlY3M6ICI0NSBrVyIsIGF0OiBbMywgNS4yXSB9CiAgLSB7IGlkOiBVMSwga2luZDogdXBzLCBsYWJlbDogVVBTLUVTRCwgc3BlY3M6ICIyMCBrVkEiLCBhdDogWzUsIDUuMl0gfQpjb25uZWN0aW9uczoKICAtIHsgZnJvbTogRzEsIHRvOiBUMSB9CiAgLSB7IGZyb206IFQxLCB0bzogQjEgfQogIC0geyBmcm9tOiBCMSwgdG86IENCMSB9CiAgLSB7IGZyb206IEIxLCB0bzogQ0IyIH0KICAtIHsgZnJvbTogQjEsIHRvOiBDQjMgfQogIC0geyBmcm9tOiBDQjEsIHRvOiBNMSB9CiAgLSB7IGZyb206IENCMiwgdG86IE0yIH0KICAtIHsgZnJvbTogQ0IzLCB0bzogVTEgfQo) para explorarlo y modificarlo.

## Ver también

[`instrumentation`](instrumentation.md), [`ladder`](ladder.md), [`grafcet`](grafcet.md), [`cause_effect`](cause_effect.md), [`loop_diagram`](loop_diagram.md), [`fault_tree`](fault_tree.md), [`attack_tree`](attack_tree.md), [`ics_zone`](ics_zone.md)
