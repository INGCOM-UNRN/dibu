[Manual](../../README.md) › [Control de procesos](../README.md) › [Instrumentación, automatización y seguridad](README.md)

# Árbol de Fallas (FTA) y de Eventos (ETA) (`fault_tree`)

En modo FTA recibe un evento tope (`top`) con compuertas `AND`, `OR` y `k_of_n` / `2oo3` y
eventos básicos con tasa de falla `lambda` o probabilidad `p`; calcula los conjuntos mínimos
de corte (MCS) y la probabilidad del evento tope. En modo ETA (`initiating` + `barriers`)
despliega el árbol de barreras y calcula la frecuencia de cada consecuencia.

## Qué calcula

- Los conjuntos mínimos de corte (Minimal Cut Sets) por expansión booleana y absorción.
- La probabilidad del evento tope por inclusión-exclusión (y conversión `1 - exp(-lambda * t)`).
- Las frecuencias terminales de cada secuencia en modo ETA.

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `fault_tree` | Obligatorio. |
| `top` | objeto |  | Nodo raíz FTA `{id, label, gate, k, children}` o evento básico `{id, label, lambda, p}`. |
| `root` | objeto |  | Alias de `top`. |
| `missionTime` | número |  | Tiempo de misión `t` para convertir tasas `lambda`. |
| `t` |  |  | Alias de `missionTime`. |
| `mode` |  |  | Fuerza modo `fta` o `eta`. |
| `initiating` | objeto |  | Evento iniciador ETA `{label, freq}`. |
| `barriers` | lista |  | Barreras secuenciales ETA `{label, pFail}` (o `pSuccess`). |
| `consequences` | lista |  | Rótulos de consecuencia para cada rama terminal en modo ETA. |
| `blank` | sí/no |  | Modo ejercicio: oculta la probabilidad tope o las frecuencias finales. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blank`.

## Ejemplos

### Árbol de Fallas — Pérdida de Enfriamiento (FTA)

```yaml
type: fault_tree
title: Árbol de Fallas — Pérdida de Enfriamiento (FTA)
missionTime: 1000
top:
  id: TOP
  label: Pérdida de enfriamiento
  gate: OR
  children:
    - id: G1
      label: Falla ambas bombas
      gate: AND
      children:
        - { id: P1, label: Bomba CW-A, lambda: 1.0e-4 }
        - { id: P2, label: Bomba CW-B, lambda: 1.0e-4 }
    - id: G2
      label: Sensores 2oo3
      gate: 2oo3
      children:
        - { id: S1, label: Sensor T1, p: 0.02 }
        - { id: S2, label: Sensor T2, p: 0.02 }
        - { id: S3, label: Sensor T3, p: 0.02 }
    - { id: V1, label: Válvula bloqueo, p: 0.005 }
```

[![Árbol de Fallas — Pérdida de Enfriamiento (FTA)](img/ks_ind_fta.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZmF1bHRfdHJlZQp0aXRsZTogw4FyYm9sIGRlIEZhbGxhcyDigJQgUMOpcmRpZGEgZGUgRW5mcmlhbWllbnRvIChGVEEpCm1pc3Npb25UaW1lOiAxMDAwCnRvcDoKICBpZDogVE9QCiAgbGFiZWw6IFDDqXJkaWRhIGRlIGVuZnJpYW1pZW50bwogIGdhdGU6IE9SCiAgY2hpbGRyZW46CiAgICAtIGlkOiBHMQogICAgICBsYWJlbDogRmFsbGEgYW1iYXMgYm9tYmFzCiAgICAgIGdhdGU6IEFORAogICAgICBjaGlsZHJlbjoKICAgICAgICAtIHsgaWQ6IFAxLCBsYWJlbDogQm9tYmEgQ1ctQSwgbGFtYmRhOiAxLjBlLTQgfQogICAgICAgIC0geyBpZDogUDIsIGxhYmVsOiBCb21iYSBDVy1CLCBsYW1iZGE6IDEuMGUtNCB9CiAgICAtIGlkOiBHMgogICAgICBsYWJlbDogU2Vuc29yZXMgMm9vMwogICAgICBnYXRlOiAyb28zCiAgICAgIGNoaWxkcmVuOgogICAgICAgIC0geyBpZDogUzEsIGxhYmVsOiBTZW5zb3IgVDEsIHA6IDAuMDIgfQogICAgICAgIC0geyBpZDogUzIsIGxhYmVsOiBTZW5zb3IgVDIsIHA6IDAuMDIgfQogICAgICAgIC0geyBpZDogUzMsIGxhYmVsOiBTZW5zb3IgVDMsIHA6IDAuMDIgfQogICAgLSB7IGlkOiBWMSwgbGFiZWw6IFbDoWx2dWxhIGJsb3F1ZW8sIHA6IDAuMDA1IH0K)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZmF1bHRfdHJlZQp0aXRsZTogw4FyYm9sIGRlIEZhbGxhcyDigJQgUMOpcmRpZGEgZGUgRW5mcmlhbWllbnRvIChGVEEpCm1pc3Npb25UaW1lOiAxMDAwCnRvcDoKICBpZDogVE9QCiAgbGFiZWw6IFDDqXJkaWRhIGRlIGVuZnJpYW1pZW50bwogIGdhdGU6IE9SCiAgY2hpbGRyZW46CiAgICAtIGlkOiBHMQogICAgICBsYWJlbDogRmFsbGEgYW1iYXMgYm9tYmFzCiAgICAgIGdhdGU6IEFORAogICAgICBjaGlsZHJlbjoKICAgICAgICAtIHsgaWQ6IFAxLCBsYWJlbDogQm9tYmEgQ1ctQSwgbGFtYmRhOiAxLjBlLTQgfQogICAgICAgIC0geyBpZDogUDIsIGxhYmVsOiBCb21iYSBDVy1CLCBsYW1iZGE6IDEuMGUtNCB9CiAgICAtIGlkOiBHMgogICAgICBsYWJlbDogU2Vuc29yZXMgMm9vMwogICAgICBnYXRlOiAyb28zCiAgICAgIGNoaWxkcmVuOgogICAgICAgIC0geyBpZDogUzEsIGxhYmVsOiBTZW5zb3IgVDEsIHA6IDAuMDIgfQogICAgICAgIC0geyBpZDogUzIsIGxhYmVsOiBTZW5zb3IgVDIsIHA6IDAuMDIgfQogICAgICAgIC0geyBpZDogUzMsIGxhYmVsOiBTZW5zb3IgVDMsIHA6IDAuMDIgfQogICAgLSB7IGlkOiBWMSwgbGFiZWw6IFbDoWx2dWxhIGJsb3F1ZW8sIHA6IDAuMDA1IH0K) para explorarlo y modificarlo.

### Árbol de Eventos — Fuga de Gas (ETA)

```yaml
type: fault_tree
title: Árbol de Eventos — Fuga de Gas (ETA)
initiating: { label: Fuga brida, freq: 0.01 }
barriers:
  - { label: Detección F&G, pFail: 0.05 }
  - { label: Cierre ESD, pFail: 0.02 }
consequences: [Fuga controlada, Fuga menor, Fuga mayor, Incendio]
```

[![Árbol de Eventos — Fuga de Gas (ETA)](img/ks_ind_eta.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZmF1bHRfdHJlZQp0aXRsZTogw4FyYm9sIGRlIEV2ZW50b3Mg4oCUIEZ1Z2EgZGUgR2FzIChFVEEpCmluaXRpYXRpbmc6IHsgbGFiZWw6IEZ1Z2EgYnJpZGEsIGZyZXE6IDAuMDEgfQpiYXJyaWVyczoKICAtIHsgbGFiZWw6IERldGVjY2nDs24gRiZHLCBwRmFpbDogMC4wNSB9CiAgLSB7IGxhYmVsOiBDaWVycmUgRVNELCBwRmFpbDogMC4wMiB9CmNvbnNlcXVlbmNlczogW0Z1Z2EgY29udHJvbGFkYSwgRnVnYSBtZW5vciwgRnVnYSBtYXlvciwgSW5jZW5kaW9dCg)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogZmF1bHRfdHJlZQp0aXRsZTogw4FyYm9sIGRlIEV2ZW50b3Mg4oCUIEZ1Z2EgZGUgR2FzIChFVEEpCmluaXRpYXRpbmc6IHsgbGFiZWw6IEZ1Z2EgYnJpZGEsIGZyZXE6IDAuMDEgfQpiYXJyaWVyczoKICAtIHsgbGFiZWw6IERldGVjY2nDs24gRiZHLCBwRmFpbDogMC4wNSB9CiAgLSB7IGxhYmVsOiBDaWVycmUgRVNELCBwRmFpbDogMC4wMiB9CmNvbnNlcXVlbmNlczogW0Z1Z2EgY29udHJvbGFkYSwgRnVnYSBtZW5vciwgRnVnYSBtYXlvciwgSW5jZW5kaW9dCg) para explorarlo y modificarlo.

## Ver también

[`instrumentation`](instrumentation.md), [`ladder`](ladder.md), [`grafcet`](grafcet.md), [`cause_effect`](cause_effect.md), [`loop_diagram`](loop_diagram.md), [`single_line`](single_line.md), [`attack_tree`](attack_tree.md), [`ics_zone`](ics_zone.md)
