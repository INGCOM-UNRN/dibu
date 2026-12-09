[Manual](../../README.md) › [Control de procesos](../README.md) › [Instrumentación, automatización y seguridad](README.md)

# Diagrama de Lazo (`loop_diagram`)

Dibuja la conexión física de un lazo de instrumentación por zonas (campo, caja de empalme,
gabinete marshalling, DCS), con dispositivos, regletas de borneras y cables apantallados,
pares trenzados, alimentación o neumáticos.

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `loop_diagram` | Obligatorio. |
| `loop` | texto | por defecto `` | Identificador del lazo (por ejemplo `"LIC-101"`). |
| `zones` |  |  | Columnas de ubicación física (nombres o `{id, label}`). |
| `devices` | lista |  | Dispositivos `{id, tag, label, zone, terminals}`. |
| `terminals` | lista |  | Borneras `{id, label, zone, pins}`. |
| `wires` | lista |  | Cables `{from, to, label, kind}` (`signal`, `pair`, `shielded`, `power`, `pneumatic`). |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Ejemplos

### ks_ind_lazo_isa54

```yaml
type: loop_diagram
loop: LIC-101
devices:
  - { id: LT101, tag: LT-101, label: Transmisor Nivel, zone: field, terminals: ["+", "-"] }
  - { id: AI01, tag: AI-01, label: Tarjeta DCS, zone: dcs, terminals: ["+", "-"] }
terminals:
  - { id: JB1, label: JB-101, zone: junction_box, pins: ["1", "2"] }
  - { id: TB1, label: TB-M01, zone: marshalling, pins: ["1", "2"] }
wires:
  - { from: LT101.+, to: JB1.1, label: "4-20 mA", kind: shielded }
  - { from: LT101.-, to: JB1.2, kind: shielded }
  - { from: JB1.1, to: TB1.1, kind: pair }
  - { from: JB1.2, to: TB1.2, kind: pair }
  - { from: TB1.1, to: AI01.+, label: "24 VDC", kind: power }
  - { from: TB1.2, to: AI01.-, kind: power }
```

[![ks_ind_lazo_isa54](img/ks_ind_lazo_isa54.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogbG9vcF9kaWFncmFtCmxvb3A6IExJQy0xMDEKZGV2aWNlczoKICAtIHsgaWQ6IExUMTAxLCB0YWc6IExULTEwMSwgbGFiZWw6IFRyYW5zbWlzb3IgTml2ZWwsIHpvbmU6IGZpZWxkLCB0ZXJtaW5hbHM6IFsiKyIsICItIl0gfQogIC0geyBpZDogQUkwMSwgdGFnOiBBSS0wMSwgbGFiZWw6IFRhcmpldGEgRENTLCB6b25lOiBkY3MsIHRlcm1pbmFsczogWyIrIiwgIi0iXSB9CnRlcm1pbmFsczoKICAtIHsgaWQ6IEpCMSwgbGFiZWw6IEpCLTEwMSwgem9uZToganVuY3Rpb25fYm94LCBwaW5zOiBbIjEiLCAiMiJdIH0KICAtIHsgaWQ6IFRCMSwgbGFiZWw6IFRCLU0wMSwgem9uZTogbWFyc2hhbGxpbmcsIHBpbnM6IFsiMSIsICIyIl0gfQp3aXJlczoKICAtIHsgZnJvbTogTFQxMDEuKywgdG86IEpCMS4xLCBsYWJlbDogIjQtMjAgbUEiLCBraW5kOiBzaGllbGRlZCB9CiAgLSB7IGZyb206IExUMTAxLi0sIHRvOiBKQjEuMiwga2luZDogc2hpZWxkZWQgfQogIC0geyBmcm9tOiBKQjEuMSwgdG86IFRCMS4xLCBraW5kOiBwYWlyIH0KICAtIHsgZnJvbTogSkIxLjIsIHRvOiBUQjEuMiwga2luZDogcGFpciB9CiAgLSB7IGZyb206IFRCMS4xLCB0bzogQUkwMS4rLCBsYWJlbDogIjI0IFZEQyIsIGtpbmQ6IHBvd2VyIH0KICAtIHsgZnJvbTogVEIxLjIsIHRvOiBBSTAxLi0sIGtpbmQ6IHBvd2VyIH0K)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogbG9vcF9kaWFncmFtCmxvb3A6IExJQy0xMDEKZGV2aWNlczoKICAtIHsgaWQ6IExUMTAxLCB0YWc6IExULTEwMSwgbGFiZWw6IFRyYW5zbWlzb3IgTml2ZWwsIHpvbmU6IGZpZWxkLCB0ZXJtaW5hbHM6IFsiKyIsICItIl0gfQogIC0geyBpZDogQUkwMSwgdGFnOiBBSS0wMSwgbGFiZWw6IFRhcmpldGEgRENTLCB6b25lOiBkY3MsIHRlcm1pbmFsczogWyIrIiwgIi0iXSB9CnRlcm1pbmFsczoKICAtIHsgaWQ6IEpCMSwgbGFiZWw6IEpCLTEwMSwgem9uZToganVuY3Rpb25fYm94LCBwaW5zOiBbIjEiLCAiMiJdIH0KICAtIHsgaWQ6IFRCMSwgbGFiZWw6IFRCLU0wMSwgem9uZTogbWFyc2hhbGxpbmcsIHBpbnM6IFsiMSIsICIyIl0gfQp3aXJlczoKICAtIHsgZnJvbTogTFQxMDEuKywgdG86IEpCMS4xLCBsYWJlbDogIjQtMjAgbUEiLCBraW5kOiBzaGllbGRlZCB9CiAgLSB7IGZyb206IExUMTAxLi0sIHRvOiBKQjEuMiwga2luZDogc2hpZWxkZWQgfQogIC0geyBmcm9tOiBKQjEuMSwgdG86IFRCMS4xLCBraW5kOiBwYWlyIH0KICAtIHsgZnJvbTogSkIxLjIsIHRvOiBUQjEuMiwga2luZDogcGFpciB9CiAgLSB7IGZyb206IFRCMS4xLCB0bzogQUkwMS4rLCBsYWJlbDogIjI0IFZEQyIsIGtpbmQ6IHBvd2VyIH0KICAtIHsgZnJvbTogVEIxLjIsIHRvOiBBSTAxLi0sIGtpbmQ6IHBvd2VyIH0K) para explorarlo y modificarlo.

## Ver también

[`instrumentation`](instrumentation.md), [`ladder`](ladder.md), [`grafcet`](grafcet.md), [`cause_effect`](cause_effect.md), [`single_line`](single_line.md), [`fault_tree`](fault_tree.md), [`attack_tree`](attack_tree.md), [`ics_zone`](ics_zone.md)
