[Manual](../../README.md) › [Control de procesos](../README.md) › [Instrumentación, automatización y seguridad](README.md)

# Matriz Causa-Efecto (`cause_effect`)

Dibuja una matriz Causa-Efecto (ESD / F&G) con columnas dinámicas de causas (`tag`,
`description`, `voting`, `sil`), encabezados de efectos rotados a 45° y marcas normalizadas
(`X`, `T`, `A`) en cada intersección.

## Campos

| Campo | Tipo | Valores y valor por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `type` | texto | `cause_effect` | Obligatorio. |
| `causes` | lista |  | Lista de causas `{id, tag, description, voting, sil}`. |
| `effects` | lista |  | Lista de efectos `{id, tag, action, time}`. |
| `matrix` | lista |  | Lista de intersecciones `[cause, effect]` o `{cause, effect, mark, blank}`. |
| `blank` | sí/no |  | Modo ejercicio: reemplaza las marcas activas por casillas punteadas. |
| `legend` | sí/no |  | Muestra la leyenda de marcas al pie. |

Además, los campos comunes a todos los tipos: `title`, `subtitle`, `id`, `inkSaver` y `theme` (ver [Campos comunes](../../campos-comunes.md)).

## Modo ejercicio

Campos que dejan casilleros para completar: `blank`.

## Ejemplos

### Matriz Causa-Efecto ESD Nivel 1

```yaml
type: cause_effect
title: Matriz Causa-Efecto ESD Nivel 1
causes:
  - { id: C1, tag: PSHH-051, description: Alta presión descarga, voting: 2oo3, sil: SIL 2 }
  - { id: C2, tag: LSHH-201, description: Alto nivel separador, voting: 1oo2, sil: SIL 1 }
effects:
  - { id: E1, tag: SDV-050, action: Cierre entrada, time: 2s }
  - { id: E2, tag: BDV-050, action: Despresurización, time: 5s }
  - { id: E3, tag: UA-050, action: Alarma sala }
matrix:
  - { cause: C1, effect: E1, mark: X }
  - { cause: C1, effect: E2, mark: T }
  - { cause: C2, effect: E1, mark: X }
  - { cause: C2, effect: E3, mark: A }
```

[![Matriz Causa-Efecto ESD Nivel 1](img/ks_ind_causa_efecto.svg)](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY2F1c2VfZWZmZWN0CnRpdGxlOiBNYXRyaXogQ2F1c2EtRWZlY3RvIEVTRCBOaXZlbCAxCmNhdXNlczoKICAtIHsgaWQ6IEMxLCB0YWc6IFBTSEgtMDUxLCBkZXNjcmlwdGlvbjogQWx0YSBwcmVzacOzbiBkZXNjYXJnYSwgdm90aW5nOiAyb28zLCBzaWw6IFNJTCAyIH0KICAtIHsgaWQ6IEMyLCB0YWc6IExTSEgtMjAxLCBkZXNjcmlwdGlvbjogQWx0byBuaXZlbCBzZXBhcmFkb3IsIHZvdGluZzogMW9vMiwgc2lsOiBTSUwgMSB9CmVmZmVjdHM6CiAgLSB7IGlkOiBFMSwgdGFnOiBTRFYtMDUwLCBhY3Rpb246IENpZXJyZSBlbnRyYWRhLCB0aW1lOiAycyB9CiAgLSB7IGlkOiBFMiwgdGFnOiBCRFYtMDUwLCBhY3Rpb246IERlc3ByZXN1cml6YWNpw7NuLCB0aW1lOiA1cyB9CiAgLSB7IGlkOiBFMywgdGFnOiBVQS0wNTAsIGFjdGlvbjogQWxhcm1hIHNhbGEgfQptYXRyaXg6CiAgLSB7IGNhdXNlOiBDMSwgZWZmZWN0OiBFMSwgbWFyazogWCB9CiAgLSB7IGNhdXNlOiBDMSwgZWZmZWN0OiBFMiwgbWFyazogVCB9CiAgLSB7IGNhdXNlOiBDMiwgZWZmZWN0OiBFMSwgbWFyazogWCB9CiAgLSB7IGNhdXNlOiBDMiwgZWZmZWN0OiBFMywgbWFyazogQSB9Cg)

[Abrir en el editor](https://ingcom-unrn.github.io/dibu-web/#t=dHlwZTogY2F1c2VfZWZmZWN0CnRpdGxlOiBNYXRyaXogQ2F1c2EtRWZlY3RvIEVTRCBOaXZlbCAxCmNhdXNlczoKICAtIHsgaWQ6IEMxLCB0YWc6IFBTSEgtMDUxLCBkZXNjcmlwdGlvbjogQWx0YSBwcmVzacOzbiBkZXNjYXJnYSwgdm90aW5nOiAyb28zLCBzaWw6IFNJTCAyIH0KICAtIHsgaWQ6IEMyLCB0YWc6IExTSEgtMjAxLCBkZXNjcmlwdGlvbjogQWx0byBuaXZlbCBzZXBhcmFkb3IsIHZvdGluZzogMW9vMiwgc2lsOiBTSUwgMSB9CmVmZmVjdHM6CiAgLSB7IGlkOiBFMSwgdGFnOiBTRFYtMDUwLCBhY3Rpb246IENpZXJyZSBlbnRyYWRhLCB0aW1lOiAycyB9CiAgLSB7IGlkOiBFMiwgdGFnOiBCRFYtMDUwLCBhY3Rpb246IERlc3ByZXN1cml6YWNpw7NuLCB0aW1lOiA1cyB9CiAgLSB7IGlkOiBFMywgdGFnOiBVQS0wNTAsIGFjdGlvbjogQWxhcm1hIHNhbGEgfQptYXRyaXg6CiAgLSB7IGNhdXNlOiBDMSwgZWZmZWN0OiBFMSwgbWFyazogWCB9CiAgLSB7IGNhdXNlOiBDMSwgZWZmZWN0OiBFMiwgbWFyazogVCB9CiAgLSB7IGNhdXNlOiBDMiwgZWZmZWN0OiBFMSwgbWFyazogWCB9CiAgLSB7IGNhdXNlOiBDMiwgZWZmZWN0OiBFMywgbWFyazogQSB9Cg) para explorarlo y modificarlo.

## Ver también

[`instrumentation`](instrumentation.md), [`ladder`](ladder.md), [`grafcet`](grafcet.md), [`loop_diagram`](loop_diagram.md), [`single_line`](single_line.md), [`fault_tree`](fault_tree.md), [`attack_tree`](attack_tree.md), [`ics_zone`](ics_zone.md)
