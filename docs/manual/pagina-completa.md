[Manual](README.md)

# Página completa

Con `page`, cualquier diagrama se dibuja en una hoja de la serie A con marco, zonas de
referencia y cajetín, como un plano: el SVG tiene el tamaño físico de la hoja (`width="420mm"`)
y se imprime en escala real.

**Sólo en la CLI.** El modo está en el crate `dibu-sheet`, que no se compila para la web: el
editor web y los plugins de MyST y Typst responden que no lo tienen. Lo mismo pasa con el tipo
[`process`](laminas/procesos/process.md), el diagrama de proceso pensado para la hoja entera.

```yaml
type: process
title: Tanque pulmón con control de nivel
page:
  size: A3                  # A0 a A6; por omisión A4
  orientation: landscape    # o portrait; por omisión apaisada
  titleBlock:
    company: UNRN — Ingeniería
    project: Planta piloto
    drawing: PID-001
    revision: B
    date: "2026-12-02"
    drawnBy: MRV
    sheet: 1/2
  revisions:
    - {rev: A, date: "2026-11-20", description: Emisión para revisión, by: MRV}
  notes:
    - Las cañerías sin indicación son de 2".
equipment: [...]
```

`page: A3` es lo mismo que `page: {size: A3}`, y `page: true` es una A4 apaisada.

## La hoja

| Campo | Descripción |
| :--- | :--- |
| `size` | `A0`, `A1`, `A2`, `A3`, `A4` (por omisión), `A5` o `A6`. |
| `orientation` | `landscape` (por omisión) o `portrait`. |
| `margin` | Un margen igual en los cuatro lados, en mm. Por omisión, 20 mm a la izquierda (para encuadernar) y 10 mm en el resto (7 y 12 mm en A5 y A6). |
| `frame` | El marco (por omisión, sí). |
| `zones` | Las zonas de referencia (números arriba y abajo, letras sin I ni O a los costados) y las marcas de centrado. Por omisión, sí, salvo en A5 y A6. |
| `titleBlock` | El cajetín: `true` (por omisión), `false` o los datos `company`, `project`, `drawing` (número de plano), `revision`, `date`, `drawnBy`, `checkedBy`, `approvedBy`, `scale` y `sheet`. El título y el subtítulo del bloque van al cajetín; el formato lo completa dibu. |
| `revisions` | La tabla de revisiones, sobre el cajetín: una lista de `{rev, date, description, by}`. |
| `notes` | Notas numeradas, a la izquierda del cajetín (o encima, si no hay lugar). |
| `scale` | `fit` (por omisión) o un número: la escala del diagrama en la hoja. Si no entra, es un error. |
| `maxScale` | Lo máximo que se agranda un diagrama chico para llenar la hoja (por omisión, 2). |

## Cómo se llena la hoja

El diagrama va centrado en el área de dibujo, que es lo que queda dentro del marco sobre el
cajetín. Un tipo común se escala para llenarla, hasta `maxScale`. El tipo `process` en cambio
elige su grilla para llenar el área: los equipos se separan y las letras, los instrumentos y los
trazos mantienen su tamaño, que es lo que se espera de un plano.

## Ejemplos

En `fixtures/laminas/` hay una lámina A4 (lazo de nivel), una A3 (columna de destilación con
banda de equipos y tabla de corrientes), una A4 vertical con un GRAFCET y dos stress tests en
A0: una planta de 16 unidades iguales en grilla (`generar_stress.py`) y un complejo químico con
un layout irregular (`generar_complejo.py`): siete áreas distintas (parque de tanques, horno,
reacción con compresor de reciclo, tren de tres columnas, sólidos, almacenaje y servicios), un
rack de servicios que cruza toda la hoja, reciclos entre áreas y alivios a antorcha.

```sh
dibu render fixtures/laminas/a3_destilacion.yaml -o planos/
```
