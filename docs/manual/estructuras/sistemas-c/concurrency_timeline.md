[Manual](../../README.md) › [Estructuras de datos y algoritmos](../README.md) › [Sistemas, memoria y concurrencia en C](README.md)

# Cronograma de concurrencia (`concurrency_timeline`)

Muestra la ejecución concurrente de varios hilos en el tiempo (`t0..tN`), distinguiendo
secciones críticas, esperas bloqueadas, condiciones de carrera (`race`), barreras y flechas de
señalización entre hilos (`target`).

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `concurrency_timeline` | Obligatorio. |
| `variant` | texto | `race`, `mutex`, `condvar`, `barrier`, `rwlock` · por defecto `mutex` | `race`, `mutex` (por omisión), `condvar`, `barrier` o `rwlock`. |
| `threads` | lista |  | Lista de nombres de hilos (hasta 6). |
| `events` | lista |  | Lista de eventos `{t, thread, op, state, target, note}` (`state`: `normal`, `critical`, `blocked`, `race`, `barrier`). |
| `blank` | sí/no |  | Oculta notas de los eventos. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blank`.

## Ejemplos

### Productor-Consumidor con mutex y condvar

```yaml
type: concurrency_timeline
title: "Productor-Consumidor con mutex y condvar"
variant: condvar
threads: ["Consumidor", "Productor"]
events:
  - { t: 0, thread: "Consumidor", op: "lock(m)" }
  - { t: 1, thread: "Consumidor", op: "cond_wait(cv, m)", state: blocked, note: "libera m" }
  - { t: 2, thread: "Productor", op: "lock(m)" }
  - { t: 3, thread: "Productor", op: "push(dato)" }
  - { t: 4, thread: "Productor", op: "cond_signal(cv)", target: "Consumidor" }
  - { t: 5, thread: "Productor", op: "unlock(m)" }
  - { t: 6, thread: "Consumidor", op: "read(dato)", state: critical, note: "readquiere m" }
```

[![Productor-Consumidor con mutex y condvar](img/ks_cs_concurrency_timeline_condvar.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY29uY3VycmVuY3lfdGltZWxpbmUKdGl0bGU6ICJQcm9kdWN0b3ItQ29uc3VtaWRvciBjb24gbXV0ZXggeSBjb25kdmFyIgp2YXJpYW50OiBjb25kdmFyCnRocmVhZHM6IFsiQ29uc3VtaWRvciIsICJQcm9kdWN0b3IiXQpldmVudHM6CiAgLSB7IHQ6IDAsIHRocmVhZDogIkNvbnN1bWlkb3IiLCBvcDogImxvY2sobSkiIH0KICAtIHsgdDogMSwgdGhyZWFkOiAiQ29uc3VtaWRvciIsIG9wOiAiY29uZF93YWl0KGN2LCBtKSIsIHN0YXRlOiBibG9ja2VkLCBub3RlOiAibGliZXJhIG0iIH0KICAtIHsgdDogMiwgdGhyZWFkOiAiUHJvZHVjdG9yIiwgb3A6ICJsb2NrKG0pIiB9CiAgLSB7IHQ6IDMsIHRocmVhZDogIlByb2R1Y3RvciIsIG9wOiAicHVzaChkYXRvKSIgfQogIC0geyB0OiA0LCB0aHJlYWQ6ICJQcm9kdWN0b3IiLCBvcDogImNvbmRfc2lnbmFsKGN2KSIsIHRhcmdldDogIkNvbnN1bWlkb3IiIH0KICAtIHsgdDogNSwgdGhyZWFkOiAiUHJvZHVjdG9yIiwgb3A6ICJ1bmxvY2sobSkiIH0KICAtIHsgdDogNiwgdGhyZWFkOiAiQ29uc3VtaWRvciIsIG9wOiAicmVhZChkYXRvKSIsIHN0YXRlOiBjcml0aWNhbCwgbm90ZTogInJlYWRxdWllcmUgbSIgfQo)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY29uY3VycmVuY3lfdGltZWxpbmUKdGl0bGU6ICJQcm9kdWN0b3ItQ29uc3VtaWRvciBjb24gbXV0ZXggeSBjb25kdmFyIgp2YXJpYW50OiBjb25kdmFyCnRocmVhZHM6IFsiQ29uc3VtaWRvciIsICJQcm9kdWN0b3IiXQpldmVudHM6CiAgLSB7IHQ6IDAsIHRocmVhZDogIkNvbnN1bWlkb3IiLCBvcDogImxvY2sobSkiIH0KICAtIHsgdDogMSwgdGhyZWFkOiAiQ29uc3VtaWRvciIsIG9wOiAiY29uZF93YWl0KGN2LCBtKSIsIHN0YXRlOiBibG9ja2VkLCBub3RlOiAibGliZXJhIG0iIH0KICAtIHsgdDogMiwgdGhyZWFkOiAiUHJvZHVjdG9yIiwgb3A6ICJsb2NrKG0pIiB9CiAgLSB7IHQ6IDMsIHRocmVhZDogIlByb2R1Y3RvciIsIG9wOiAicHVzaChkYXRvKSIgfQogIC0geyB0OiA0LCB0aHJlYWQ6ICJQcm9kdWN0b3IiLCBvcDogImNvbmRfc2lnbmFsKGN2KSIsIHRhcmdldDogIkNvbnN1bWlkb3IiIH0KICAtIHsgdDogNSwgdGhyZWFkOiAiUHJvZHVjdG9yIiwgb3A6ICJ1bmxvY2sobSkiIH0KICAtIHsgdDogNiwgdGhyZWFkOiAiQ29uc3VtaWRvciIsIG9wOiAicmVhZChkYXRvKSIsIHN0YXRlOiBjcml0aWNhbCwgbm90ZTogInJlYWRxdWllcmUgbSIgfQo) para explorarlo y modificarlo.

## Ver también

[`memory_map`](memory_map.md), [`heap_allocator`](heap_allocator.md), [`bitwise_op`](bitwise_op.md), [`stream_io`](stream_io.md), [`contract_box`](contract_box.md)
