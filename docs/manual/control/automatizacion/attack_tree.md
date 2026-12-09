[Manual](../../README.md) › [Control de procesos](../README.md) › [Instrumentación, automatización y seguridad](README.md)

# Árbol de Ataque (`attack_tree`)

Dibuja un árbol de ataque con compuertas `AND`/`OR`, vectores hoja con costo (`cost`),
probabilidad (`prob`) y mitigación (`mitigated`), y calcula automáticamente la ruta crítica
de ataque (mínimo costo o máxima probabilidad).

## Qué calcula

- El costo mínimo y la probabilidad agregada en cada nodo del árbol.
- La ruta crítica de ataque hacia la raíz, resaltada en el diagrama.

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `attack_tree` | Obligatorio. |
| `root` | objeto |  | Objetivo raíz `{id, label, gate, children}` con hojas `{id, label, cost, prob, mitigated}`. |
| `goal` |  |  | Alias de `root`. |
| `optimize` | texto |  | Criterio de ruta crítica: `cost` o `prob`. |
| `blank` | sí/no |  | Modo ejercicio: oculta la ruta crítica y el valor en la raíz. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blank`.

## Ejemplos

### Árbol de Ataque — Alterar Lógica PLC

```yaml
type: attack_tree
title: Árbol de Ataque — Alterar Lógica PLC
optimize: cost
root:
  id: G0
  label: Modificar PLC
  gate: OR
  children:
    - id: G1
      label: Pivote IT a OT
      gate: AND
      children:
        - { id: A1, label: Phishing IT, cost: 500, prob: 0.4 }
        - { id: A2, label: Saltar DMZ, cost: 3500, prob: 0.15 }
    - { id: A3, label: USB ingeniería, cost: 1200, prob: 0.3 }
```

[![Árbol de Ataque — Alterar Lógica PLC](img/ks_ind_ataque.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogYXR0YWNrX3RyZWUKdGl0bGU6IMOBcmJvbCBkZSBBdGFxdWUg4oCUIEFsdGVyYXIgTMOzZ2ljYSBQTEMKb3B0aW1pemU6IGNvc3QKcm9vdDoKICBpZDogRzAKICBsYWJlbDogTW9kaWZpY2FyIFBMQwogIGdhdGU6IE9SCiAgY2hpbGRyZW46CiAgICAtIGlkOiBHMQogICAgICBsYWJlbDogUGl2b3RlIElUIGEgT1QKICAgICAgZ2F0ZTogQU5ECiAgICAgIGNoaWxkcmVuOgogICAgICAgIC0geyBpZDogQTEsIGxhYmVsOiBQaGlzaGluZyBJVCwgY29zdDogNTAwLCBwcm9iOiAwLjQgfQogICAgICAgIC0geyBpZDogQTIsIGxhYmVsOiBTYWx0YXIgRE1aLCBjb3N0OiAzNTAwLCBwcm9iOiAwLjE1IH0KICAgIC0geyBpZDogQTMsIGxhYmVsOiBVU0IgaW5nZW5pZXLDrWEsIGNvc3Q6IDEyMDAsIHByb2I6IDAuMyB9Cg)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogYXR0YWNrX3RyZWUKdGl0bGU6IMOBcmJvbCBkZSBBdGFxdWUg4oCUIEFsdGVyYXIgTMOzZ2ljYSBQTEMKb3B0aW1pemU6IGNvc3QKcm9vdDoKICBpZDogRzAKICBsYWJlbDogTW9kaWZpY2FyIFBMQwogIGdhdGU6IE9SCiAgY2hpbGRyZW46CiAgICAtIGlkOiBHMQogICAgICBsYWJlbDogUGl2b3RlIElUIGEgT1QKICAgICAgZ2F0ZTogQU5ECiAgICAgIGNoaWxkcmVuOgogICAgICAgIC0geyBpZDogQTEsIGxhYmVsOiBQaGlzaGluZyBJVCwgY29zdDogNTAwLCBwcm9iOiAwLjQgfQogICAgICAgIC0geyBpZDogQTIsIGxhYmVsOiBTYWx0YXIgRE1aLCBjb3N0OiAzNTAwLCBwcm9iOiAwLjE1IH0KICAgIC0geyBpZDogQTMsIGxhYmVsOiBVU0IgaW5nZW5pZXLDrWEsIGNvc3Q6IDEyMDAsIHByb2I6IDAuMyB9Cg) para explorarlo y modificarlo.

## Ver también

[`instrumentation`](instrumentation.md), [`ladder`](ladder.md), [`grafcet`](grafcet.md), [`cause_effect`](cause_effect.md), [`loop_diagram`](loop_diagram.md), [`single_line`](single_line.md), [`fault_tree`](fault_tree.md), [`ics_zone`](ics_zone.md)
