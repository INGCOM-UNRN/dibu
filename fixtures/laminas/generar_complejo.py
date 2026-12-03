#!/usr/bin/env python3
"""Genera a0_complejo.yaml: un complejo químico entero en una hoja A0, con un layout irregular,
para el stress test del tipo `process`.

A diferencia de a0_stress.yaml (16 unidades iguales en grilla), acá cada área es distinta y las
líneas largas atraviesan la hoja:

- 100 Parque de tanques: cuatro tanques con colector de entrada y de salida, bombas A/B.
- 200 Precalentamiento: tren de intercambiadores carga-efluente y horno con gas combustible.
- 300 Reacción: dos reactores en serie, enfriador intermedio, aeroenfriador, separador de alta y
  compresor de reciclo que vuelve al horno.
- 400 Destilación: tren de tres columnas con condensador, acumulador, reflujo y rehervidor.
- 500 Sólidos: cristalizador, filtro, ciclón con soplador, silo y cinta.
- 600 Almacenaje de producto: tres tanques con bomba, placa orificio y despacho.
- 700 Servicios: antorcha con tambor separador, bombas de agua de enfriamiento y aire.

En el medio, un rack de siete cabezales (gas combustible, vapor de alta y de baja, agua de
enfriamiento, nitrógeno y antorcha) que cruza toda la hoja: cada consumidor baja o sube del rack
cruzando los otros cabezales. Las válvulas de seguridad descargan al cabezal de antorcha.

Uso: python3 generar_complejo.py > a0_complejo.yaml
"""

equipos, instrumentos, lineas, areas, corrientes = [], [], [], [], []


def q(s):
    return '"' + str(s).replace('"', '\\"') + '"'


def val(v):
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, (int, float)):
        return f"{v:g}"
    if isinstance(v, (list, tuple)):
        return "[" + ", ".join(val(x) for x in v) + "]"
    return q(v)


def mapa(d):
    return "{" + ", ".join(f"{k}: {val(v)}" for k, v in d.items()) + "}"


def eq(id, kind, x, y, **kw):
    equipos.append(mapa({"id": id, "kind": kind, "at": [x, y], **kw}))
    return id


def ins(tag, x, y, loc="field"):
    instrumentos.append(mapa({"tag": tag, "at": [x, y], "location": loc}))
    return tag


def ln(frm, to, **kw):
    d = {"from": frm, "to": to, **kw}
    lineas.append(mapa(d))


def area(label, x0, y0, x1, y1):
    areas.append(mapa({"label": label, "from": [x0, y0], "to": [x1, y1]}))


def corriente(desc, t, p, caudal):
    corrientes.append([len(corrientes) + 1, desc, t, p, caudal])
    return len(corrientes)


# --------------------------------------------------------------------------- rack de cañerías

RACK_X0, RACK_X1 = -1.0, 99.0
CABEZALES = {
    "FG": (26.0, "GAS COMB.", "utility"),
    "HPS": (26.5, "VAPOR AP", "utility"),
    "LPS": (27.0, "VAPOR BP", "utility"),
    "CWS": (27.5, "AGUA ENF.", "utility"),
    "CWR": (28.0, "RET. AGUA", "utility"),
    "N2": (28.5, "NITRÓGENO", "utility"),
    "FL": (29.0, "ANTORCHA", "minor"),
}
tomas = {k: [] for k in CABEZALES}


def toma(cab, x):
    """Un nodo sobre el cabezal `cab` a la altura x; los cabezales se arman al final."""
    nid = f"{cab}-{len(tomas[cab]) + 1}"
    tomas[cab].append((x, nid))
    eq(nid, "node", x, CABEZALES[cab][0])
    return nid


def armar_rack():
    for cab, (y, nombre, tipo) in CABEZALES.items():
        if not tomas[cab]:
            continue
        orden = sorted(tomas[cab])
        if cab in ("CWR", "FL"):
            # Los retornos salen de la hoja por la derecha.
            eq(f"{cab}-SAL", "offpage", RACK_X1, y, label=nombre)
            for (_, a), (_, b) in zip(orden, orden[1:]):
                ln(a, b, kind=tipo, arrow=False)
            ln(orden[-1][1], f"{cab}-SAL", kind=tipo)
        else:
            eq(f"{cab}-ENT", "offpage", RACK_X0 - 1.5, y, label=nombre)
            ant = f"{cab}-ENT"
            for _, nid in orden:
                ln(ant, nid, kind=tipo, arrow=False)
                ant = nid


def psv(id, x, y, desde, x_bajada=None):
    """Una válvula de seguridad sobre `desde` que descarga al cabezal de antorcha."""
    eq(id, "safety_valve", x, y)
    ln(desde, f"{id}.in", kind="minor", arrow=False)
    ln(f"{id}.out", toma("FL", x + 0.9 if x_bajada is None else x_bajada), kind="minor")


# --------------------------------------------------------------------------- 100 parque de tanques

area("Área 100 — Parque de tanques", -0.6, 0.0, 16.4, 24.6)
eq("MP", "offpage", -1.6, 1.4, label="MATERIA PRIMA")
ant = "MP"
for k, x in enumerate([1.6, 5.4, 9.2, 13.0]):
    t = f"TK-10{k + 1}"
    eq(t, "tank", x, 6.0, size=[2.6, 3.4], name=f"Tanque {k + 1}", specs="500 m³", level=0.35 + 0.15 * k)
    n = eq(f"NE-10{k + 1}", "node", x - 0.52, 1.4)
    ln(ant, n, arrow=False)
    eq(f"XV-10{k + 1}", "ball_valve", x - 0.52, 2.8, orientation="v")
    ln(n, f"XV-10{k + 1}.in", arrow=False)
    ln(f"XV-10{k + 1}.out", f"{t}.inlet", route="vh")
    ant = n
    # La medición de nivel baja por el costado izquierdo, sin pisar el tag del tanque.
    lt = ins(f"LT 10{k + 1}", x - 0.7, 11.0)
    ins(f"LI 10{k + 1}", x - 0.7, 12.6, "dcs")
    ln(f"{t}.w@0.92", f"{lt}.w", kind="capillary", arrow=False, via=[[x - 1.62, 7.4], [x - 1.62, 11.0]])
    ln(lt, f"LI 10{k + 1}", kind="electric")
    # Colector de salida.
    eq(f"NS-10{k + 1}", "node", x + 1.6, 14.0)
    ln(f"{t}.outlet", f"NS-10{k + 1}", arrow=False)
for k in range(3):
    ln(f"NS-10{k + 1}", f"NS-10{k + 2}", arrow=False)
psv("PSV-104", 14.6, 2.6, "TK-104.n@0.8")

eq("NB-1", "node", 14.6, 14.0)
ln("NS-104", "NB-1", arrow=False, stream=corriente("Salida del parque", 25, 1.1, 18_000))
eq("NB-2", "node", 14.6, 17.0)
ln("NB-1", "NB-2", arrow=False)
for s, y in [("A", 17.0), ("B", 20.5)]:
    eq(f"P-101{s}", "pump", 3.0, y, name=f"Bomba de carga {s}", specs="20 m³/h")
    eq(f"HV-101{s}", "ball_valve", 1.2, y)
    eq(f"CV-101{s}", "check_valve", 5.2, y - 0.45)
    eq(f"NP-101{s}", "node", 7.0, y - 0.45)
    ln(f"HV-101{s}.out", f"P-101{s}.suction")
    ln(f"P-101{s}.discharge", f"CV-101{s}.in")
    ln(f"CV-101{s}.out", f"NP-101{s}", arrow=False)
ln("NB-2", "HV-101A.in", via=[[14.6, 15.6], [0.2, 15.6], [0.2, 17.0]])
ln("NB-2", "HV-101B.in", via=[[14.6, 15.6], [0.2, 15.6], [0.2, 20.5]])
ln("NP-101B", "NP-101A", arrow=False)
eq("FE-101", "orifice", 8.6, 16.55)
eq("FV-101", "control_valve", 11.0, 16.55, fail="closed")
ln("NP-101A", "FE-101.in")
ln("FE-101.out", "FV-101.in")
ins("FT 101", 8.6, 18.6)
ins("FIC 101", 11.0, 19.8, "dcs")
ln("FE-101.s", "FT 101", kind="capillary", arrow=False)
ln("FT 101", "FIC 101", kind="electric")
ln("FIC 101.n", "FV-101.actuator", kind="pneumatic", via=[[12.4, 19.8], [12.4, 15.2], [11.0, 15.2]])
ins("PI 101", 6.0, 22.6)
ln("P-101B.s", "PI 101.w", kind="capillary", arrow=False, via=[[3.0, 22.6]])

# --------------------------------------------------------------------------- 200 precalentamiento

area("Área 200 — Precalentamiento", 17.0, 0.0, 34.4, 24.6)
eq("E-201", "heat_exchanger", 20.5, 5.0, size=[2.6, 0.9], name="Carga-efluente 1", specs="1,2 MW")
eq("E-202", "heat_exchanger", 20.5, 10.0, size=[2.6, 0.9], name="Carga-efluente 2", specs="0,9 MW")
eq("H-201", "furnace", 29.0, 13.0, size=[2.8, 4.0], name="Horno de carga", specs="4,5 MW")
s_carga = corriente("Carga fresca", 25, 18.0, 18_000)
ln("FV-101.out", "E-202.tube_in", via=[[16.0, 16.55], [16.0, 9.775]], stream=s_carga, label='4"-P-101')
ln("E-202.tube_out", "E-201.tube_in", via=[[18.6, 10.225], [18.6, 7.0], [17.8, 7.0], [17.8, 4.775]])
eq("NM-201", "node", 24.6, 5.225)
ln("E-201.tube_out", "NM-201", via=[[18.2, 5.225], [18.2, 6.4], [24.6, 6.4]], arrow=False)
ln("NM-201", "H-201.inlet", via=[[24.6, 14.0]], label='4"-P-102', stream=corriente("Carga precalentada", 260, 17.5, 18_000))
eq("PV-201", "control_valve", 29.0, 19.6, orientation="v", fail="closed")
ln(toma("FG", 29.0), "PV-201.in", kind="utility")
ln("PV-201.out", "H-201.fuel", kind="utility")
eq("CH-201", "offpage", 29.0, 0.6, label="CHIMENEA")
ln("H-201.stack", "CH-201", kind="minor")
# Temperatura de salida del horno en cascada sobre el caudal de gas combustible, que además
# sigue al caudal de carga (FIC 101).
ins("TT 201", 31.8, 11.2)
ins("TSHH 201", 31.8, 9.0, "interlock")
ins("TIC 201", 33.0, 17.4, "dcs")
ins("FT 202", 27.4, 17.6)
ins("FFC 202", 27.4, 21.4, "dcs")
ln("TT 201.s", [31.8, 14.0], kind="capillary", arrow=False)
ln("TT 201.n", "TSHH 201.s", kind="software")
ln("TT 201.e", "TIC 201.n", kind="electric", via=[[33.0, 11.2]])
ln("TIC 201.s", "FFC 202.e", kind="data", via=[[33.0, 21.4]])
ln("FT 202.e", [29.0, 17.6], kind="capillary", arrow=False)
ln("FT 202.s", "FFC 202.n", kind="electric")
ln("FFC 202.s", "PV-201.actuator", kind="pneumatic", via=[[27.4, 22.4], [30.4, 22.4], [30.4, 19.6]])
ln("FIC 101.s", "FFC 202.w", kind="data", via=[[11.0, 23.6], [25.6, 23.6], [25.6, 21.4]])

# --------------------------------------------------------------------------- 300 reacción

area("Área 300 — Reacción", 35.0, 0.0, 56.4, 24.6)
eq("R-301", "reactor", 38.6, 8.0, size=[2.2, 3.2], jacket=True, name="Reactor 1", specs="25 m³")
eq("E-301", "heat_exchanger", 43.4, 3.4, size=[2.4, 0.9], name="Enfriador intermedio", specs="600 kW")
eq("R-302", "reactor", 48.6, 8.0, size=[2.2, 3.2], agitator=False, name="Reactor 2 (lecho fijo)", specs="18 m³")
eq("A-301", "air_cooler", 46.6, 15.6, size=[2.6, 0.8], name="Aeroenfriador", specs="1,8 MW")
eq("V-301", "vessel", 52.6, 18.6, size=[3.0, 1.2], name="Separador de alta", level=0.45)
eq("K-301", "compressor", 44.0, 21.6, size=[1.3, 1.3], name="Compresor de reciclo", specs="350 kW")
eq("M-301", "motor", 44.0, 19.6)
eq("LV-301", "control_valve", 54.2, 22.4, fail="closed")
eq("H-201-SAL", "node", 33.8, 14.0)
ln("H-201.outlet", "H-201-SAL", arrow=False)
ln("H-201-SAL", "R-301.inlet", via=[[33.8, 3.4], [37.94, 3.4]], label='4"-P-103', stream=corriente("Salida del horno", 420, 17.0, 18_000))
ln("R-301.outlet", "E-301.tube_in", via=[[38.6, 11.4], [41.2, 11.4], [41.2, 3.175]])
ln("E-301.tube_out", "R-302.inlet", via=[[41.6, 3.625], [41.6, 5.2], [47.94, 5.2]])
ln(toma("CWS", 44.0), "E-301.shell_in", kind="utility", via=[[44.0, 2.2], [44.3, 2.2]])
ln("E-301.shell_out", toma("CWR", 42.6), kind="utility")
eq("TV-301", "control_valve", 41.0, 13.8, orientation="v", fail="open")
ln(toma("CWS", 41.0), "TV-301.in", kind="utility")
ln("TV-301.out", "R-301.jacket_in", kind="utility", via=[[41.0, 8.96]])
ln("R-301.jacket_out", toma("CWR", 36.4), kind="utility", via=[[36.4, 7.8]])
# El efluente vuelve al área 200 a precalentar la carga (cruza el horno y sus lazos).
s_efl = corriente("Efluente del reactor", 450, 16.0, 18_000)
ln("R-302.outlet", "E-201.shell_in", via=[[48.6, 12.4], [35.6, 12.4], [35.6, 1.2], [21.475, 1.2]], stream=s_efl, label='6"-P-104')
ln("E-201.shell_out", "E-202.shell_in", via=[[19.91, 7.6], [21.475, 7.6]])
ln("E-202.shell_out", "A-301.in", via=[[19.91, 12.0], [22.6, 12.0], [22.6, 16.2], [36.0, 16.2], [36.0, 15.6]])
ln("A-301.out", "V-301.inlet", via=[[51.7, 15.6]])
eq("NG-301", "node", 53.7, 16.8)
ln("V-301.vent", "NG-301", arrow=False)
ln("NG-301", "K-301.suction", via=[[40.8, 16.8], [40.8, 21.6]], label='6"-G-301')
ln("M-301", "K-301", kind="electric", arrow=False)
# El gas de reciclo vuelve a la entrada del horno.
ln("K-301.discharge", "NM-201", via=[[45.8, 21.6], [45.8, 23.0], [24.6, 23.0]], stream=corriente("Gas de reciclo", 60, 18.5, 2_400), label='4"-G-302')
ln("V-301.outlet", "LV-301.in", via=[[52.6, 22.4]])
psv("PSV-301", 50.8, 2.0, "R-302.n@0.9")
psv("PSV-302", 55.2, 14.6, "V-301.n@0.9")
ins("TT 301", 36.0, 5.4)
ins("TIC 301", 36.0, 9.8, "dcs")
ln("TT 301.e", "R-301.w@0.15", kind="capillary", arrow=False)
ln("TT 301", "TIC 301", kind="electric")
ln("TIC 301.s", "TV-301.actuator", kind="pneumatic", via=[[36.0, 12.8], [42.6, 12.8], [42.6, 13.8]])
ins("TT 302", 51.4, 8.0)
ins("TI 302", 53.4, 8.0, "dcs")
ln("R-302.e", "TT 302.w", kind="capillary", arrow=False)
ln("TT 302", "TI 302", kind="electric")
ins("LT 301", 55.6, 18.6)
ins("LIC 301", 55.6, 20.6, "dcs")
ln("V-301.e", "LT 301.w", kind="capillary", arrow=False)
ln("LT 301", "LIC 301", kind="electric")
ln("LIC 301.s", "LV-301.actuator", kind="pneumatic", via=[[55.6, 21.6], [54.2, 21.6]])
ins("PT 301", 49.0, 18.4)
ins("PIC 301", 49.0, 20.6, "dcs")
ins("SC 301", 42.2, 19.6, "dcs")
ln("PT 301.n", [49.0, 16.8], kind="capillary", arrow=False)
ln("PT 301", "PIC 301", kind="electric")
ln("PIC 301.w", "SC 301.s", kind="data", via=[[42.2, 20.6]])
ln("SC 301.e", "M-301.w", kind="electric")
ins("AT 301", 47.0, 11.0)
ins("AI 301", 45.0, 11.0, "computer")
ln("AT 301.e", [48.6, 11.0], kind="capillary", arrow=False)
ln("AT 301.w", "AI 301.e", kind="software")

# --------------------------------------------------------------------------- 400 destilación

area("Área 400 — Destilación", 57.0, 0.0, 99.4, 24.6)


def columna(n, x, nombre, alimento, lazo_alim=None, via_alim=None):
    """Una columna con condensador, acumulador, reflujo y rehervidor; devuelve las salidas.

    Ocupa de x - 2 a x + 11: a la derecha van el reflujo, el destilado y los montantes de
    agua de enfriamiento y de alivio; a la izquierda, el nivel del fondo.
    """
    c, ec, d, pr, er, pf = (f"C-{n}", f"E-{n}A", f"D-{n}", f"P-{n}A", f"E-{n}B", f"P-{n}B")
    eq(c, "column", x, 10.0, size=[1.3, 12.0], trays=24, name=nombre, specs=["24 platos"])
    eq(ec, "heat_exchanger", x + 4.4, 1.6, size=[2.4, 0.8], name=f"Condensador {n}")
    eq(d, "vessel", x + 6.6, 5.2, size=[2.6, 1.0], name=f"Acumulador {n}", level=0.5)
    eq(pr, "pump", x + 6.0, 8.2, name=f"Bomba de reflujo {n}")
    eq(f"N-{n}R", "node", x + 8.0, 7.75)
    eq(f"FV-{n}R", "control_valve", x + 3.0, 9.0, fail="open")
    eq(f"LV-{n}D", "control_valve", x + 9.0, 7.75, fail="closed")
    eq(er, "heat_exchanger", x + 4.2, 17.6, size=[2.4, 0.8], name=f"Rehervidor {n}")
    eq(f"TV-{n}", "control_valve", x + 5.6, 21.4, orientation="v", fail="closed")
    eq(pf, "pump", x + 2.0, 21.6, name=f"Bomba de fondo {n}")
    eq(f"LV-{n}F", "control_valve", x + 4.0, 23.4, fail="closed")
    ln(alimento, f"{c}.feed", label=f'3"-P-{n}', stream=lazo_alim, **({"via": via_alim} if via_alim else {}))
    ln(f"{c}.overhead", f"{ec}.shell_in", via=[[x, 0.4], [x + 5.0, 0.4]])
    ln(f"{ec}.shell_out", f"{d}.inlet")
    ln(f"{d}.outlet", f"{pr}.suction", via=[[x + 6.6, 6.4], [x + 5.0, 6.4], [x + 5.0, 8.2]])
    ln(f"{pr}.discharge", f"N-{n}R", arrow=False)
    ln(f"N-{n}R", f"FV-{n}R.e", via=[[x + 8.0, 9.0]])
    ln(f"FV-{n}R.w", f"{c}.reflux")
    ln(f"N-{n}R", f"LV-{n}D.in")
    # Rehervidor de termosifón: sale del fondo y vuelve abajo del último plato.
    ln(f"{c}.reboil", f"{er}.tube_in", via=[[x + 1.4, 14.32], [x + 1.4, 17.4]])
    ln(f"{er}.tube_out", f"{c}.e@0.95", via=[[x + 2.2, 17.8], [x + 2.2, 15.4]])
    ln(f"{c}.bottoms", f"{pf}.suction", via=[[x, 21.6]])
    ln(f"{pf}.discharge", f"LV-{n}F.in", via=[[x + 3.0, 21.15], [x + 3.0, 23.4]])
    ln(toma("LPS", x + 5.6), f"TV-{n}.in", kind="utility")
    ln(f"TV-{n}.out", f"{er}.s@0.75", kind="utility")
    ln(toma("CWS", x + 10.4), f"{ec}.e@0.3", kind="utility", via=[[x + 10.4, 1.48]])
    ln(f"{ec}.e@0.7", toma("CWR", x + 10.8), kind="utility", via=[[x + 10.8, 1.72]])
    # Instrumentos.
    ins(f"PT {n}", x + 2.2, 2.0)
    ins(f"PI {n}", x + 2.2, 3.6, "dcs")
    ln(f"PT {n}.n", [x + 2.2, 0.4], kind="capillary", arrow=False)
    ln(f"PT {n}", f"PI {n}", kind="electric")
    ins(f"LT {n}1", x + 9.2, 5.2)
    ins(f"LIC {n}1", x + 9.9, 6.4, "dcs")
    ln(f"{d}.e", f"LT {n}1.w", kind="capillary", arrow=False)
    ln(f"LT {n}1.e", f"LIC {n}1.n", kind="electric", via=[[x + 9.9, 5.2]])
    ln(f"LIC {n}1.w", f"LV-{n}D.actuator", kind="pneumatic", via=[[x + 9.0, 6.4]])
    ins(f"FT {n}", x + 5.0, 10.4)
    ins(f"FIC {n}", x + 1.8, 11.6, "dcs")
    ln(f"FT {n}.n", [x + 5.0, 9.0], kind="capillary", arrow=False)
    ln(f"FT {n}.s", f"FIC {n}.e", kind="electric", via=[[x + 5.0, 11.6]])
    ln(f"FIC {n}.n", f"FV-{n}R.actuator", kind="pneumatic", via=[[x + 1.8, 7.9], [x + 3.0, 7.9]])
    ins(f"TT {n}", x + 2.0, 12.8)
    ins(f"TIC {n}", x + 7.6, 19.4, "dcs")
    ln(f"{c}.e@0.73", f"TT {n}.w", kind="capillary", arrow=False)
    ln(f"TT {n}.e", f"TIC {n}.n", kind="electric", via=[[x + 7.6, 12.8]])
    ln(f"TIC {n}.s", f"TV-{n}.actuator", kind="pneumatic", via=[[x + 7.6, 21.4]])
    ins(f"LT {n}2", x - 1.4, 17.4)
    ins(f"LIC {n}2", x - 1.4, 21.0, "dcs")
    ln(f"{c}.w@0.93", f"LT {n}2.n", kind="capillary", arrow=False, via=[[x - 1.4, 15.16]])
    ln(f"LT {n}2", f"LIC {n}2", kind="electric")
    ln(f"LIC {n}2.s", f"LV-{n}F.actuator", kind="pneumatic", via=[[x - 1.4, 22.3], [x + 4.0, 22.3]])
    psv(f"PSV-{n}", x + 7.9, 3.4, f"{d}.n@0.9", x + 8.6)
    return f"LV-{n}D.out", f"LV-{n}F.out"


s401 = corriente("Alimentación C-401", 55, 3.0, 15_600)
d1, f1 = columna(401, 60.0, "Columna despropanizadora", "LV-301.out", s401)
# El fondo de cada columna sube entre el rehervidor y su TIC a alimentar la siguiente.
d2, f2 = columna(402, 73.0, "Columna de producto", f1, corriente("Fondo de C-401", 140, 3.4, 9_800), [[66.8, 23.4], [66.8, 10.0]])
d3, f3 = columna(403, 86.0, "Columna de pesados", f2, corriente("Fondo de C-402", 175, 2.8, 4_100), [[79.8, 23.4], [79.8, 10.0]])
# La extracción lateral de C-402 vuelve al parque de tanques: cruza toda la mitad de arriba.
ln("C-402.side_draw", "TK-104.n@0.65", kind="minor", label='2"-P-402', via=[[74.3, 10.0], [74.3, -1.4], [13.09, -1.4]], stream=corriente("Extracción lateral (reciclo)", 120, 3.2, 900))

# --------------------------------------------------------------------------- 500 sólidos

area("Área 500 — Cristalización y sólidos", -0.6, 30.0, 30.4, 54.0)
eq("R-501", "reactor", 4.0, 36.6, size=[2.4, 3.0], jacket=True, name="Cristalizador", specs="12 m³")
eq("P-501", "pump", 5.6, 41.8, name="Bomba de suspensión")
eq("F-501", "filter", 10.6, 41.35, size=[1.1, 1.6], name="Filtro rotativo", specs="8 m²")
eq("H-501", "furnace", 15.0, 38.2, size=[2.4, 3.2], name="Secador", specs="900 kW")
eq("CY-501", "cyclone", 20.4, 36.2, size=[1.2, 2.4], name="Ciclón")
eq("B-501", "blower", 25.4, 33.0, name="Soplador", specs="6000 m³/h")
eq("SI-501", "silo", 20.4, 43.6, size=[2.0, 3.6], name="Silo de producto", specs="300 m³", level=0.6)
eq("CV-501", "conveyor", 22.6, 49.2, size=[4.4, 0.7], name="Cinta de despacho")
eq("M-501", "motor", 25.4, 50.6)
eq("EXP", "offpage", 29.0, 49.2, label="EXPEDICIÓN")
eq("MADRE", "offpage", 7.4, 45.2, label="AGUAS MADRE", direction="left")
eq("ATM", "offpage", 28.6, 31.0, label="A ATMÓSFERA")
ln(f3, "R-501.inlet", via=[[90.8, 23.4], [90.8, 25.6], [3.32, 25.6]], label='2"-P-501', stream=corriente("Fondo de C-403", 210, 2.2, 1_900))
ln("R-501.outlet", "P-501.suction", via=[[4.0, 41.8]])
ln("P-501.discharge", "F-501.in", stream=corriente("Suspensión", 30, 2.5, 2_600))
ln("F-501.s", "MADRE.e", via=[[10.6, 45.2]])
ln("F-501.out", "H-501.inlet", via=[[12.4, 41.35], [12.4, 39.0]])
ln("H-501.outlet", "CY-501.inlet", via=[[17.8, 39.0], [17.8, 35.488]])
ln("CY-501.gas_out", "B-501.suction", via=[[20.4, 33.0]])
ln("B-501.discharge", "ATM", via=[[27.2, 33.0], [27.2, 31.0]])
ln("CY-501.solids_out", "SI-501.inlet", stream=corriente("Producto sólido", 60, 1.0, 1_250))
ln("SI-501.outlet", "CV-501.w")
ln("CV-501.out", "EXP")
ln("M-501", "CV-501.s@0.85", kind="electric", arrow=False)
eq("TV-501", "control_valve", 15.0, 44.0, orientation="v", fail="closed")
ln(toma("FG", 13.0), "TV-501.in", kind="utility", via=[[13.0, 46.6], [15.0, 46.6]])
ln("TV-501.out", "H-501.fuel", kind="utility")
ln(toma("CWS", 1.0), "R-501.jacket_in", kind="utility", via=[[1.0, 30.6], [6.8, 30.6], [6.8, 37.5]])
ln("R-501.jacket_out", toma("CWR", 0.2), kind="utility")
eq("CH-501", "offpage", 15.0, 31.0, label="CHIMENEA")
ln("H-501.stack", "CH-501", kind="minor")
ins("TT 501", 1.0, 40.6)
ins("TIC 501", 1.0, 43.6, "dcs")
ln("R-501.w@0.7", "TT 501.n", kind="capillary", arrow=False, via=[[1.0, 37.65]])
ln("TT 501", "TIC 501", kind="electric")
ins("TT 502", 17.0, 40.6)
ins("TIC 502", 17.0, 46.0, "dcs")
ln("TT 502.n", [17.0, 39.0], kind="capillary", arrow=False)
ln("TT 502", "TIC 502", kind="electric")
ln("TIC 502.w", "TV-501.actuator", kind="pneumatic", via=[[16.2, 46.0], [16.2, 44.0]])
ins("LT 501", 23.2, 42.4)
ins("LAH 501", 23.2, 45.0, "plc")
ln("SI-501.e@0.3", "LT 501.w", kind="capillary", arrow=False)
ln("LT 501", "LAH 501", kind="electric")
ins("SC 501", 27.8, 52.4, "plc")
ln("SC 501.w", "M-501.s", kind="electric", via=[[25.4, 52.4]])
ins("PDT 501", 9.0, 38.6)
ins("PDI 501", 9.0, 34.8, "dcs")
ln("F-501.n", "PDT 501.s", kind="capillary", arrow=False)
ln("PDT 501", "PDI 501", kind="electric")

# --------------------------------------------------------------------------- 600 almacenaje

area("Área 600 — Almacenaje y despacho", 31.0, 30.0, 63.4, 54.0)
destinos = [(d1, "Propano"), (d2, "Producto"), (d3, "Livianos")]
for k, (desde, prod) in enumerate(destinos):
    x = 35.0 + k * 9.4
    t, p, fe, fv = (f"TK-60{k + 1}", f"P-60{k + 1}", f"FE-60{k + 1}", f"FV-60{k + 1}")
    eq(t, "tank", x, 38.0, size=[3.0, 3.8], name=f"Tanque de {prod.lower()}", specs="800 m³", level=0.3 + 0.2 * k)
    eq(p, "pump", x + 2.8, 42.6, name=f"Bomba de despacho {k + 1}")
    eq(fe, "orifice", x + 4.2, 42.15)
    eq(fv, "control_valve", x + 5.6, 42.15, fail="closed")
    s = corriente(f"{prod} a tanque", 35, 6.0, [5_700, 4_200, 3_300][k])
    xs = 60.0 + 13.0 * k + 9.6
    ln(desde, f"{t}.inlet", via=[[xs, 7.75], [xs, 30.4 + 0.5 * k], [x - 0.6, 30.4 + 0.5 * k]], stream=s)
    ln(f"{t}.outlet", f"{p}.suction")
    ln(f"{p}.discharge", f"{fe}.in")
    ln(f"{fe}.out", f"{fv}.in")
    ins(f"LSHH 60{k + 1}", x - 2.0, 34.6, "interlock")
    ins(f"LT 60{k + 1}", x - 2.0, 40.6)
    ins(f"LI 60{k + 1}", x - 2.0, 43.2, "dcs")
    ln(f"{t}.w@0.85", f"LT 60{k + 1}.n", kind="capillary", arrow=False, via=[[x - 2.0, 39.33]])
    ln(f"LT 60{k + 1}", f"LI 60{k + 1}", kind="electric")
    ln(f"LT 60{k + 1}.w", f"LSHH 60{k + 1}.w", kind="software", via=[[x - 2.8, 40.6], [x - 2.8, 34.6]])
    ins(f"FT 60{k + 1}", x + 4.2, 44.6)
    ins(f"FQIC 60{k + 1}", x + 5.6, 46.6, "dcs")
    ln(f"{fe}.s", f"FT 60{k + 1}", kind="capillary", arrow=False)
    ln(f"FT 60{k + 1}.s", f"FQIC 60{k + 1}.w", kind="electric", via=[[x + 4.2, 46.6]])
    ln(f"FQIC 60{k + 1}.e", f"{fv}.actuator", kind="pneumatic", via=[[x + 6.2, 46.6], [x + 6.2, 40.8], [x + 5.6, 40.8]])
    ln(toma("N2", x + 0.6), f"{t}.n@0.65", kind="utility")
    eq(f"N-60{k + 1}", "node", x + 6.8, 50.6)
    ln(f"{fv}.out", f"N-60{k + 1}", arrow=False, via=[[x + 6.8, 42.15]])
eq("CARGA", "offpage", 60.8, 52.4, label="CARGA CAMIONES")
ln("N-601", "N-602", arrow=False)
ln("N-602", "N-603", arrow=False)
ln("N-603", "CARGA.w", via=[[58.6, 50.6], [58.6, 52.4]])

# --------------------------------------------------------------------------- 700 servicios

area("Área 700 — Servicios", 64.0, 30.0, 99.4, 54.0)
eq("V-701", "vessel", 69.0, 36.0, size=[3.6, 1.4], name="Tambor de antorcha", level=0.2)
eq("P-701", "pump", 71.4, 40.4, name="Bomba de condensado de antorcha")
eq("FLARE", "offpage", 71.4, 33.6, label="A ANTORCHA")
eq("SLOP", "offpage", 74.8, 40.0, label="A SLOP")
ln("V-701.vent", "FLARE.w", via=[[69.42, 33.6]])
ln("V-701.outlet", "P-701.suction", via=[[69.0, 40.4]])
ln("P-701.discharge", "SLOP")
ins("LT 701", 72.6, 36.0)
ins("LSH 701", 74.2, 34.0, "plc")
ln("V-701.e", "LT 701.w", kind="capillary", arrow=False)
ln("LT 701", "LSH 701", kind="electric")
ins("HS 701", 74.2, 37.6, "panel")
ln("LSH 701.s", "HS 701.n", kind="data")
# Agua de enfriamiento: dos bombas desde la torre, al cabezal.
eq("TORRE", "offpage", 66.0, 46.0, label="DE TORRE ENF.")
eq("N-702", "node", 68.4, 46.0)
ln("TORRE", "N-702", kind="utility", arrow=False)
for s, y in [("A", 44.0), ("B", 48.6)]:
    eq(f"P-702{s}", "pump", 71.0, y, size=[1.1, 1.1], name=f"Bomba de agua {s}", specs="400 m³/h")
    eq(f"CV-702{s}", "check_valve", 73.4, y - 0.55)
    eq(f"NW-702{s}", "node", 75.0, y - 0.55)
    ln("N-702", f"P-702{s}.suction", kind="utility", via=[[68.4, y]])
    ln(f"P-702{s}.discharge", f"CV-702{s}.in", kind="utility")
    ln(f"CV-702{s}.out", f"NW-702{s}", kind="utility", arrow=False)
ln("NW-702B", "NW-702A", kind="utility", arrow=False)
ln("NW-702A", toma("CWS", 76.6), kind="utility", via=[[76.6, 43.45]])
ins("PT 702", 77.6, 45.6)
ins("PI 702", 79.4, 45.6, "dcs")
ln("NW-702A.e", "PT 702.n", kind="capillary", arrow=False, via=[[77.6, 43.45]])
ln("PT 702", "PI 702", kind="electric")
# Aire de instrumentos.
eq("FI-703", "filter", 82.4, 37.0, name="Filtro de aire")
eq("K-703", "compressor", 86.0, 37.0, size=[1.3, 1.3], name="Compresor de aire", specs="90 kW")
eq("M-703", "motor", 86.0, 39.4)
eq("A-703", "air_cooler", 90.4, 37.0, size=[2.2, 0.7], name="Postenfriador")
eq("V-703", "vessel", 95.0, 39.0, size=[1.4, 2.8], name="Pulmón de aire")
ln("FI-703.out", "K-703.suction")
ln("K-703.discharge", "A-703.in")
ln("A-703.out", "V-703.inlet", via=[[94.58, 37.0]])
ln("M-703", "K-703", kind="electric", arrow=False)
eq("IA", "offpage", 95.0, 44.8, label="AIRE INSTR.")
ln("V-703.outlet", "IA.w", via=[[95.0, 41.8], [92.6, 41.8], [92.6, 44.8]])
psv("PSV-703", 97.2, 35.8, "V-703.n@0.8")
ins("PT 703", 92.0, 34.4)
ins("PIC 703", 88.6, 34.4, "plc")
ln("V-703.w@0.3", "PT 703.s", kind="capillary", arrow=False, via=[[92.0, 38.24]])
ln("PT 703.w", "PIC 703.e", kind="electric")
ln("PIC 703.w", "M-703.w", kind="electric", via=[[84.4, 34.4], [84.4, 39.4]])
# Nitrógeno: el cabezal sale de un pulmón con su reductora.
eq("N2-PL", "offpage", 80.4, 50.6, label="NITRÓGENO DE PLANTA")
eq("PV-704", "control_valve", 86.0, 50.6, fail="closed")
eq("N2-NODO", "node", 88.4, 50.6)
ln("N2-PL", "PV-704.in", kind="utility")
ln("PV-704.out", "N2-NODO", kind="utility", arrow=False)
ln("N2-NODO", toma("N2", 88.4), kind="utility")
ins("PT 704", 90.4, 52.6)
ins("PIC 704", 86.0, 52.6, "dcs")
ln("N2-NODO.s", "PT 704.w", kind="capillary", arrow=False, via=[[88.4, 52.6]])
ln("PT 704", "PIC 704", kind="electric")
ln("PIC 704.n", "PV-704.actuator", kind="pneumatic")

armar_rack()
# El cabezal de antorcha llega al tambor V-701.
lineas[:] = [l for l in lineas if "FL-SAL" not in l]
equipos[:] = [e for e in equipos if "FL-SAL" not in e]
orden_fl = sorted(tomas["FL"])
ln(orden_fl[-1][1], "V-701.inlet", kind="minor", via=[[97.8, 29.0], [97.8, 32.6], [67.92, 32.6]], label='8"-FL-001')

print("# Generado por generar_complejo.py: no editar a mano.")
print("type: process")
print("title: Complejo químico (stress test)")
print("subtitle: P&ID en A0 — siete áreas y rack de servicios")
print("banner: false")
print("page:")
print("  size: A0")
print("  titleBlock: {company: UNRN — Ingeniería en Procesos, project: Stress test de dibu, drawing: PID-000, revision: B, date: '2026-12-03', drawnBy: dibu, checkedBy: '—', sheet: 1/1}")
print("  revisions:")
print("    - {rev: A, date: '2026-12-02', description: Emisión para revisión}")
print("    - {rev: B, date: '2026-12-03', description: Se agregan áreas 500 a 700 y el rack de servicios}")
print("  notes:")
print("    - Las válvulas de control fallan a la posición indicada (FO o FC).")
print("    - Todas las válvulas de seguridad descargan al cabezal de antorcha, que drena al tambor V-701.")
print("    - El rack de servicios cruza todas las áreas; los cruces entre cañerías llevan salto.")
print("    - La extracción lateral de C-402 recicla al tanque TK-104.")
print("equipment:")
print("\n".join("  - " + e for e in equipos))
print("instruments:")
print("\n".join("  - " + i for i in instrumentos))
print("lines:")
print("\n".join("  - " + l for l in lineas))
print("areas:")
print("\n".join("  - " + a for a in areas))
print("streamTable:")
print("  title: Balance de materia")
print('  columns: [Corriente, Descripción, "T (°C)", "P (bar)", "Caudal (kg/h)"]')
print("  rows:")
for r in corrientes:
    print("    - [" + ", ".join(q(x) if isinstance(x, str) else str(x) for x in r) + "]")
