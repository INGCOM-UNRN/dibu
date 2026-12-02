#!/usr/bin/env python3
"""Genera a0_stress.yaml: una planta de 16 unidades en una hoja A0 para el stress test del modo de
página completa y del tipo `process`.

Cada unidad tiene tanque de carga, bomba, válvula de control, intercambiador, reactor con camisa y
agitador, separador, bomba de producto y su instrumentación (nivel, caudal, temperatura y
presión). Los cabezales de vapor y de agua de enfriamiento cruzan toda la hoja y bajan a cada
reactor, y cada fila tiene un reciclo hacia la fila anterior: hay cientos de cruces con salto.

Uso: python3 generar_stress.py [columnas filas] > a0_stress.yaml
"""
import sys

COLS, FILAS = (int(sys.argv[1]), int(sys.argv[2])) if len(sys.argv) == 3 else (4, 4)
ANCHO, ALTO = 16.0, 11.0  # unidades de grilla por unidad de proceso


def q(s):
    return '"' + str(s).replace('"', '\\"') + '"'


def punto(x, y):
    return f"[{x:g}, {y:g}]"


equipos, instrumentos, lineas, areas, corrientes = [], [], [], [], []
corriente = 0


def nueva_corriente(desc, t, p, caudal):
    global corriente
    corriente += 1
    corrientes.append([corriente, desc, t, p, caudal])
    return corriente


# Cabezales de servicios: arriba de cada fila.
for f in range(FILAS):
    y0 = 2.0 + f * ALTO
    yv, ya = y0 - 1.2, y0 - 0.6
    equipos.append(f"  - {{id: VAP-{f}, kind: offpage, at: {punto(-1.5, yv)}, label: VAPOR}}")
    equipos.append(f"  - {{id: CW-{f}, kind: offpage, at: {punto(-1.5, ya)}, label: AGUA ENF.}}")
    for c in range(COLS):
        n = (f * COLS + c + 1) * 100
        x0 = c * ANCHO
        # Nodos del cabezal sobre cada reactor.
        equipos.append(f"  - {{id: NV-{n}, kind: node, at: {punto(x0 + 9.6, yv)}}}")
        equipos.append(f"  - {{id: NA-{n}, kind: node, at: {punto(x0 + 10.4, ya)}}}")
    prev_v, prev_a = f"VAP-{f}", f"CW-{f}"
    for c in range(COLS):
        n = (f * COLS + c + 1) * 100
        lineas.append(f"  - {{from: {prev_v}, to: NV-{n}, kind: utility, arrow: false}}")
        lineas.append(f"  - {{from: {prev_a}, to: NA-{n}, kind: utility, arrow: false}}")
        prev_v, prev_a = f"NV-{n}", f"NA-{n}"

for f in range(FILAS):
    for c in range(COLS):
        n = (f * COLS + c + 1) * 100
        x0, y0 = c * ANCHO, 2.0 + f * ALTO
        areas.append(f"  - {{label: {q(f'Unidad {n}')}, from: {punto(x0 - 0.8, y0 + 0.2)}, to: {punto(x0 + ANCHO - 1.4, y0 + ALTO - 0.7)}}}")
        T, P1, FV, E, R, D, P2, LV = (f"T-{n+1}", f"P-{n+1}", f"FV-{n+1}", f"E-{n+1}", f"R-{n+1}", f"D-{n+1}", f"P-{n+2}", f"LV-{n+2}")
        TV = f"TV-{n+1}"
        equipos += [
            f"  - {{id: {T}, kind: tank, at: {punto(x0 + 1.2, y0 + 3.6)}, size: [1.8, 2.4], name: Tanque de carga, level: 0.6}}",
            f"  - {{id: {P1}, kind: pump, at: {punto(x0 + 3.4, y0 + 5.6)}, name: Bomba de carga}}",
            f"  - {{id: {FV}, kind: control_valve, at: {punto(x0 + 5.4, y0 + 5.15)}, fail: closed}}",
            f"  - {{id: {E}, kind: heat_exchanger, at: {punto(x0 + 7.6, y0 + 5.15)}, size: [2, 0.8], name: Precalentador}}",
            f"  - {{id: {R}, kind: reactor, at: {punto(x0 + 10.6, y0 + 4.6)}, size: [1.8, 2.4], jacket: true, name: Reactor}}",
            f"  - {{id: {TV}, kind: control_valve, at: {punto(x0 + 9.6, y0 + 1.6)}, orientation: v, fail: closed}}",
            f"  - {{id: {D}, kind: vessel, at: {punto(x0 + 13.2, y0 + 6.6)}, size: [2.0, 0.9], name: Separador, level: 0.4}}",
            f"  - {{id: {P2}, kind: pump, at: {punto(x0 + 12.6, y0 + 8.4)}, name: Bomba de producto}}",
            f"  - {{id: {LV}, kind: control_valve, at: {punto(x0 + 14.4, y0 + 7.95)}, fail: closed}}",
        ]
        tags = [
            ("LT", 1, x0 + 2.8, y0 + 2.4, "field"), ("LIC", 1, x0 + 4.2, y0 + 2.4, "dcs"),
            ("FT", 1, x0 + 4.4, y0 + 4.0, "field"), ("FIC", 1, x0 + 5.4, y0 + 3.4, "dcs"),
            ("TT", 1, x0 + 12.4, y0 + 3.6, "field"), ("TIC", 1, x0 + 11.4, y0 + 1.6, "dcs"),
            ("PT", 1, x0 + 12.4, y0 + 2.4, "field"), ("PAH", 1, x0 + 13.6, y0 + 2.4, "plc"),
            ("LT", 2, x0 + 14.6, y0 + 5.6, "field"), ("LIC", 2, x0 + 14.6, y0 + 4.4, "dcs"),
        ]
        for letras, k, x, y, ub in tags:
            instrumentos.append(f"  - {{tag: {q(f'{letras} {n + k}')}, at: {punto(x, y)}, location: {ub}}}")
        s1 = nueva_corriente(f"Carga U{n}", 25, 1.2, 1000 + n)
        s2 = nueva_corriente(f"Producto U{n}", 80, 2.0, 950 + n)
        lineas += [
            f"  - {{from: {T}.outlet, to: {P1}.suction, stream: {s1}}}",
            f"  - {{from: {P1}.discharge, to: {FV}.in}}",
            f"  - {{from: {FV}.out, to: {E}.tube_in}}",
            f"  - {{from: {E}.tube_out, to: {R}.inlet, via: [[{x0 + 6.2:g}, {y0 + 6.6:g}], [{x0 + 9.0:g}, {y0 + 6.6:g}], [{x0 + 9.0:g}, {y0 + 2.9:g}], [{x0 + 10.06:g}, {y0 + 2.9:g}]], label: {q(f'2-P-{n+1}')}}}",
            f"  - {{from: {R}.outlet, to: {D}.inlet, via: [[{x0 + 10.6:g}, {y0 + 6.2:g}], [{x0 + 12.8:g}, {y0 + 6.2:g}]]}}",
            f"  - {{from: {D}.outlet, to: {P2}.suction, via: [[{x0 + 13.2:g}, {y0 + 7.75:g}], [{x0 + 11.9:g}, {y0 + 7.75:g}], [{x0 + 11.9:g}, {y0 + 8.4:g}]]}}",
            f"  - {{from: {P2}.discharge, to: {LV}.in, stream: {s2}}}",
            f"  - {{from: NV-{n}, to: {TV}.out, kind: utility}}",
            f"  - {{from: {TV}.in, to: {R}.jacket_out, kind: utility, via: [[{x0 + 9.6:g}, {y0 + 3.7:g}]]}}",
            f"  - {{from: NA-{n}, to: {E}.shell_in, kind: utility, via: [[{x0 + 10.4:g}, {y0 + 0.4:g}], [{x0 + 8.1:g}, {y0 + 0.4:g}]]}}",
            f"  - {{from: {T}.e@0.2, to: LT {n+1}.s, kind: capillary, arrow: false}}",
            f"  - {{from: LT {n+1}, to: LIC {n+1}, kind: electric}}",
            f"  - {{from: FT {n+1}.s, to: [{x0 + 4.4:g}, {y0 + 5.15:g}], kind: capillary, arrow: false}}",
            f"  - {{from: FT {n+1}, to: FIC {n+1}.s, kind: electric}}",
            f"  - {{from: LIC {n+1}.e, to: FIC {n+1}.n, kind: data}}",
            f"  - {{from: FIC {n+1}.e, to: {FV}.actuator, kind: pneumatic}}",
            f"  - {{from: {R}.e@0.5, to: TT {n+1}.s, kind: capillary, arrow: false}}",
            f"  - {{from: TT {n+1}.w, to: TIC {n+1}.s, kind: electric}}",
            f"  - {{from: TIC {n+1}.w, to: {TV}.actuator, kind: pneumatic}}",
            f"  - {{from: {R}.vent, to: PT {n+1}.w, kind: capillary, arrow: false}}",
            f"  - {{from: PT {n+1}, to: PAH {n+1}, kind: data}}",
            f"  - {{from: {D}.e, to: LT {n+2}.s, kind: capillary, arrow: false}}",
            f"  - {{from: LT {n+2}, to: LIC {n+2}, kind: electric}}",
            f"  - {{from: LIC {n+2}.e, to: {LV}.actuator, kind: pneumatic, via: [[{x0 + 15.4:g}, {y0 + 4.4:g}], [{x0 + 15.4:g}, {y0 + 6.8:g}], [{x0 + 14.4:g}, {y0 + 6.8:g}]]}}",
        ]
        # El producto va a la carga de la unidad siguiente (o sale de la hoja al final de la fila).
        if c + 1 < COLS:
            sig = (f * COLS + c + 2) * 100
            lineas.append(f"  - {{from: {LV}.out, to: T-{sig + 1}.inlet, via: [[{x0 + 15.8:g}, {y0 + 7.95:g}], [{x0 + 15.8:g}, {y0 + 0.9:g}], [{x0 + ANCHO + 0.66:g}, {y0 + 0.9:g}]]}}")
        else:
            equipos.append(f"  - {{id: SAL-{f}, kind: offpage, at: {punto(x0 + 18.0, y0 + 7.95)}, label: {q(f'PRODUCTO {f + 1}')}}}")
            lineas.append(f"  - {{from: {LV}.out, to: SAL-{f}}}")
    # Reciclo: del separador de la última unidad de la fila a la primera de la fila siguiente,
    # cruzando en diagonal todas las unidades.
    if f + 1 < FILAS:
        ult = (f * COLS + COLS) * 100
        prim = ((f + 1) * COLS + 1) * 100
        yr = 2.0 + f * ALTO + ALTO - 0.35
        lineas.append(f"  - {{from: D-{ult + 1}.s@0.8, to: T-{prim + 1}.w@0.3, kind: minor, label: RECICLO, via: [[{(COLS - 1) * ANCHO + 13.6:g}, {yr:g}], [-1.0, {yr:g}], [-1.0, {2.0 + (f + 1) * ALTO + 3.6 - 1.2 + 0.72:g}]]}}")

# Las cargas de la primera columna entran desde afuera de la hoja.
for f in range(FILAS):
    n = (f * COLS + 1) * 100
    equipos.append(f"  - {{id: ENT-{f}, kind: offpage, at: {punto(-1.5, 2.0 + f * ALTO + 0.9)}, label: {q(f'MATERIA PRIMA {f + 1}')}}}")
    lineas.append(f"  - {{from: ENT-{f}, to: T-{n + 1}.inlet}}")

print("# Generado por generar_stress.py: no editar a mano.")
print("type: process")
print(f"title: Planta de {FILAS * COLS} unidades (stress test)")
print("subtitle: P&ID completo en A0 — cabezales de servicios, reciclos y 16 lazos por unidad")
print("page:")
print("  size: A0")
print("  titleBlock: {company: UNRN — Ingeniería, project: Stress test de dibu, drawing: PID-900, revision: A, date: '2026-12-02', drawnBy: dibu, sheet: 1/1}")
print("  notes:")
print("    - Plano generado para probar el rendimiento y la legibilidad con cientos de elementos.")
print("    - Los cruces entre cañerías llevan salto; las señales se cruzan sin salto.")
print("equipment:")
print("\n".join(equipos))
print("instruments:")
print("\n".join(instrumentos))
print("lines:")
print("\n".join(lineas))
print("areas:")
print("\n".join(areas))
print("streamTable:")
print("  title: Balance de corrientes")
print('  columns: [Corriente, Descripción, "T (°C)", "P (bar)", "Caudal (kg/h)"]')
print("  rows:")
for r in corrientes:
    print("    - [" + ", ".join(q(x) if isinstance(x, str) else str(x) for x in r) + "]")
