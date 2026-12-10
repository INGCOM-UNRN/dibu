#!/usr/bin/env python3
"""Valida bloques de dibu contra el esquema de la guía para agentes y, si encuentra dibu, los dibuja.

dibu es permisivo: un campo mal escrito o un valor fuera de la lista se ignoran sin avisar y el
diagrama se dibuja igual, distinto de lo pedido. Este script avisa de esos casos antes de
entregar el contenido.

Uso:
    python3 validar.py ARCHIVO...      # archivos .yaml/.yml/.json con bloques, o documentos
                                       # (.md, .typ, .gift, .txt…) con bloques ```estructura,
                                       # ```statics, ```dibu y directivas {dibu}. En los .gift,
                                       # normaliza los caracteres de ancho completo como alucarD.
    python3 validar.py -               # un bloque (o una lista) YAML/JSON por la entrada estándar

Opciones:
    --esquema RUTA   esquema.json (por omisión, el que está al lado de este script)
    --dibu RUTA      binario de dibu (por omisión DIBU_BIN o `dibu` del PATH)
    --sin-dibu       no dibuja: sólo contrasta con el esquema
    --estricto       los avisos también hacen fallar
    --json           salida en JSON: [{archivo, linea, nivel, mensaje}]

Salida: `archivo:línea: error|aviso: mensaje`. Termina con 0 si no hay errores, 1 si los hay y 2
ante un problema de uso. Requiere Python 3.9 y PyYAML.
"""

from __future__ import annotations

import argparse
import difflib
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

import yaml

LENGUAJES = ("estructura", "statics", "dibu")

# ---------------------------------------------------------------------------
# YAML como lo lee dibu (YAML 1.2): sólo true/false son booleanos; `yes`, `no`, `on` y `off`
# son textos, y las fechas no se convierten.
# ---------------------------------------------------------------------------


class Cargador(yaml.SafeLoader):
    pass


_QUITAR = {"tag:yaml.org,2002:bool", "tag:yaml.org,2002:int", "tag:yaml.org,2002:float", "tag:yaml.org,2002:timestamp"}
Cargador.yaml_implicit_resolvers = {
    k: [(t, r) for t, r in v if t not in _QUITAR] for k, v in yaml.SafeLoader.yaml_implicit_resolvers.items()
}
Cargador.add_implicit_resolver("tag:yaml.org,2002:bool", re.compile(r"^(?:true|True|TRUE|false|False|FALSE)$"), list("tTfF"))
Cargador.add_implicit_resolver(
    "tag:yaml.org,2002:int", re.compile(r"^(?:[-+]?[0-9]+|0o[0-7]+|0x[0-9a-fA-F]+)$"), list("-+0123456789")
)
Cargador.add_implicit_resolver(
    "tag:yaml.org,2002:float",
    re.compile(r"^(?:[-+]?(?:\.[0-9]+|[0-9]+(?:\.[0-9]*)?)(?:[eE][-+]?[0-9]+)?|[-+]?\.(?:inf|Inf|INF)|\.(?:nan|NaN|NAN))$"),
    list("-+0123456789."),
)


def cargar(texto: str) -> tuple[object, list[int]]:
    """El documento y la línea (desde 1, relativa al texto) de cada bloque de primer nivel."""
    cargador = Cargador(texto)
    try:
        nodo = cargador.get_single_node()
        if nodo is None:
            return None, []
        valor = cargador.construct_document(nodo)
    finally:
        cargador.dispose()
    lineas = [nodo.start_mark.line + 1]
    if isinstance(nodo, yaml.SequenceNode):
        lineas = [n.start_mark.line + 1 for n in nodo.value]
    elif isinstance(nodo, yaml.MappingNode):
        for k, v in nodo.value:
            if k.value == "blocks" and isinstance(v, yaml.SequenceNode):
                lineas = [n.start_mark.line + 1 for n in v.value]
    return valor, lineas


def bloques_de(valor) -> list:
    """Un bloque, una lista de bloques o el formato de documento {blocks: [...]}."""
    if isinstance(valor, list):
        return valor
    if isinstance(valor, dict) and "type" not in valor and isinstance(valor.get("blocks"), list):
        return valor["blocks"]
    return [valor]


# ---------------------------------------------------------------------------
# Contraste con el esquema
# ---------------------------------------------------------------------------


def parecidos(palabra: str, opciones) -> str:
    cerca = difflib.get_close_matches(palabra, list(opciones), n=3, cutoff=0.6)
    return f" (¿{', '.join(repr(c) for c in cerca)}?)" if cerca else ""


def validar_bloque(bloque, esquema: dict) -> list[tuple[str, str]]:
    """[(nivel, mensaje)] de un bloque: errores (no se dibuja) y avisos (se dibuja distinto)."""
    if not isinstance(bloque, dict):
        return [("error", "el bloque no es un objeto (clave: valor)")]
    tipo = bloque.get("type")
    if tipo is None:
        return [("error", "falta el campo 'type'")]
    tipos = esquema["tipos"]
    if tipo not in tipos:
        return [("error", f"no existe el tipo '{tipo}'{parecidos(str(tipo), tipos)}")]
    t = tipos[tipo]
    campos = t["campos"]
    validos = set(campos) | set(esquema["comunes"]) | set(t.get("aceptados", [])) | {"type"}
    hallazgos = []
    for clave, valor in bloque.items():
        if clave not in validos:
            hallazgos.append(("aviso", f"{tipo}: dibu ignora el campo '{clave}'{parecidos(str(clave), validos)}"))
            continue
        c = campos.get(clave)
        if not c:
            continue
        if c["valores"] and isinstance(valor, str) and valor not in c["valores"]:
            opciones = ", ".join(c["valores"])
            hallazgos.append(("aviso", f"{tipo}: '{clave}: {valor}' no es un valor admitido ({opciones})"))
        # Un texto en un campo sí/no (`yes`, `"true"`, `sí`): dibu no lo toma como verdadero.
        # Otras formas (una lista en `blank`, un objeto) las admiten algunos tipos.
        if c["tipo"].startswith("sí/no") and isinstance(valor, str):
            hallazgos.append(("aviso", f"{tipo}: '{clave}' espera true o false, no el texto {json.dumps(valor, ensure_ascii=False)}"))
    hallazgos.extend(validar_anidados(bloque, tipo))
    return hallazgos


# ---------------------------------------------------------------------------
# Validación de campos anidados, puertos, titleBlock e incompatibilidades
# ---------------------------------------------------------------------------

_CLAVES_PAGE = {"size", "orientation", "margin", "frame", "zones", "titleBlock", "revisions", "notes", "scale", "maxScale"}
_CLAVES_TITLEBLOCK = {"company", "project", "drawing", "revision", "date", "drawnBy", "checkedBy", "approvedBy", "scale", "sheet", "profile", "lang", "customFields"}
_FORMATOS_PAGE = {"A0", "A1", "A2", "A3", "A4", "A5", "A6"}

_EQUIPOS_PROCESS = {
    "tank", "vessel", "separator_3phase", "reactor", "column", "cooling_tower", "dryer", "adsorber",
    "flare", "pump", "compressor", "blower", "heat_exchanger", "reboiler", "exchanger", "air_cooler",
    "furnace", "filter", "cyclone", "mixer", "silo", "conveyor", "motor",
    "valve", "globe_valve", "ball_valve", "butterfly_valve", "check_valve", "control_valve",
    "motor_valve", "solenoid_valve", "three_way_valve", "safety_valve",
    "orifice", "flow_meter", "analyzer", "steam_trap", "rupture_disk", "reducer", "spectacle_blind",
    "offpage", "offpage_in", "offpage_out", "node",
}
_VALVULAS = {
    "valve", "globe_valve", "ball_valve", "butterfly_valve", "check_valve", "control_valve",
    "motor_valve", "solenoid_valve", "three_way_valve", "safety_valve",
}
_CLAVES_EQUIPO_PROCESS = {
    "id", "kind", "at", "tag", "name", "specs", "size", "orientation", "labelAt", "blank",
    "open", "level", "jacket", "agitator", "packed", "trays", "boot", "subtype", "style",
    "tubeSide", "direction", "actuator", "fail", "normal", "closed", "label", "role", "note",
}
_CLAVES_INSTR_PROCESS = {"id", "tag", "at", "location", "blank", "sil", "voting"}
_UBICACIONES_PROCESS = {"field", "panel", "panel_back", "dcs", "plc", "computer", "interlock"}
_CLAVES_LINEA_PROCESS = {
    "from", "to", "kind", "label", "stream", "via", "route", "arrow",
    "size", "service", "number", "spec", "insulation", "labelAt", "labelOffset", "note",
}
_TIPOS_LINEA_PROCESS = {"process", "minor", "utility", "electric", "pneumatic", "data", "software", "capillary", "signal"}
_CLAVES_AREA_PROCESS = {"label", "from", "to", "members"}
_CLAVES_TABLA_PROCESS = {"title", "columns", "rows", "layout"}

_PUERTOS_POR_KIND = {
    "pump": {"suction", "discharge"},
    "compressor": {"suction", "discharge"},
    "blower": {"suction", "discharge"},
    "heat_exchanger": {"tube_in", "tube_out", "shell_in", "shell_out"},
    "reboiler": {"inlet", "vapor_out", "bottoms", "utility_in", "utility_out"},
    "column": {"overhead", "bottoms", "feed", "reflux", "reboil", "side_draw"},
    "cooling_tower": {"inlet", "outlet", "makeup", "blowdown"},
    "flare": {"inlet"},
    "dryer": {"inlet", "outlet", "regen_in", "regen_out"},
    "adsorber": {"inlet", "outlet", "regen_in", "regen_out"},
    "separator_3phase": {"inlet", "gas_out", "oil_out", "water_out"},
    "tank": {"inlet", "outlet"},
    "silo": {"inlet", "outlet"},
    "vessel": {"inlet", "outlet", "vent", "gas_out", "oil_out", "water_out"},
    "reactor": {"inlet", "outlet", "vent", "jacket_in", "jacket_out"},
    "furnace": {"inlet", "outlet", "fuel", "stack"},
    "cyclone": {"inlet", "gas_out", "solids_out"},
    "air_cooler": {"in", "out"},
    "mixer": {"in", "out"},
    "filter": {"in", "out"},
    "conveyor": {"in", "out"},
    "orifice": {"in", "out"},
    "steam_trap": {"in", "out"},
    "rupture_disk": {"in", "out"},
    "reducer": {"in", "out"},
    "spectacle_blind": {"in", "out"},
    "flow_meter": {"in", "out", "sample"},
    "analyzer": {"in", "out", "sample"},
    "safety_valve": {"in", "out"},
    "three_way_valve": {"in", "out1", "out2", "actuator"},
    "offpage": {"in", "out"},
    "offpage_in": {"in", "out"},
    "offpage_out": {"in", "out"},
}
for _v in _VALVULAS - {"safety_valve", "three_way_valve"}:
    _PUERTOS_POR_KIND[_v] = {"in", "out", "actuator"}

_ATRIB_EXCLUSIVOS = {
    "trays": {"column"},
    "packed": {"column"},
    "jacket": {"reactor"},
    "agitator": {"reactor"},
    "open": {"tank"},
    "level": {"tank", "vessel", "silo", "separator_3phase"},
    "boot": {"vessel"},
    "tubeSide": {"heat_exchanger"},
    "subtype": {"compressor"},
    "closed": {"spectacle_blind"},
    "fail": _VALVULAS,
    "actuator": _VALVULAS,
    "normal": _VALVULAS,
}

_CARDINALES = {"n", "s", "e", "w", "o", "top", "bottom", "left", "right"}


def _es_puerto_cardinal(p: str) -> bool:
    base = p.split("@", 1)[0]
    if base not in _CARDINALES:
        return False
    if "@" in p:
        try:
            f = float(p.split("@", 1)[1])
            return 0.0 <= f <= 1.0
        except ValueError:
            return False
    return True


def validar_anidados(bloque: dict, tipo: str) -> list[tuple[str, str]]:
    hallazgos: list[tuple[str, str]] = []

    # 1. Validación de `page` y `page.titleBlock` + longitud de title/subtitle.
    page = bloque.get("page")
    fmt = None
    if isinstance(page, str):
        fmt = page.strip().upper()
        if fmt not in _FORMATOS_PAGE:
            hallazgos.append(("aviso", f"page: formato {page!r} desconocido ({', '.join(sorted(_FORMATOS_PAGE))})"))
    elif isinstance(page, dict):
        fmt = str(page.get("size", "A4")).strip().upper()
        if fmt not in _FORMATOS_PAGE:
            hallazgos.append(("aviso", f"page.size: formato {fmt!r} desconocido"))
        for k in page:
            if k not in _CLAVES_PAGE:
                hallazgos.append(("aviso", f"page: campo desconocido '{k}'{parecidos(k, _CLAVES_PAGE)}"))
        tb = page.get("titleBlock")
        if isinstance(tb, dict):
            for k in tb:
                if k not in _CLAVES_TITLEBLOCK:
                    hallazgos.append(("aviso", f"page.titleBlock: campo desconocido '{k}'{parecidos(k, _CLAVES_TITLEBLOCK)}"))
    if fmt in _FORMATOS_PAGE:
        chico = fmt in ("A5", "A6")
        max_title = 42 if chico else 76
        max_sub = 30 if chico else 64
        title = bloque.get("title")
        if isinstance(title, str) and len(title) > max_title:
            hallazgos.append(("aviso", f"page ({fmt}): title ({len(title)} chars) podría truncarse en el cajetín (límite estimado ~{max_title})"))
        sub = bloque.get("subtitle")
        if isinstance(sub, str) and len(sub) > max_sub:
            hallazgos.append(("aviso", f"page ({fmt}): subtitle ({len(sub)} chars) podría truncarse en el cajetín (límite estimado ~{max_sub})"))

    # 2. Validación detallada para `process`.
    if tipo == "process":
        equipos_por_id: dict[str, str] = {}
        instr_ids: set[str] = set()

        eqs = bloque.get("equipment")
        if isinstance(eqs, list):
            for i, e in enumerate(eqs):
                if not isinstance(e, dict):
                    continue
                for k in e:
                    if k not in _CLAVES_EQUIPO_PROCESS:
                        hallazgos.append(("aviso", f"process.equipment[{i}]: campo desconocido '{k}'{parecidos(k, _CLAVES_EQUIPO_PROCESS)}"))
                kind = e.get("kind")
                eid = e.get("id")
                if isinstance(eid, str):
                    equipos_por_id[eid] = str(kind or "")
                if isinstance(kind, str) and kind not in _EQUIPOS_PROCESS:
                    hallazgos.append(("aviso", f"process.equipment[{i}].kind: {kind!r} desconocido{parecidos(kind, _EQUIPOS_PROCESS)}"))
                elif isinstance(kind, str):
                    for attr, permitidos in _ATRIB_EXCLUSIVOS.items():
                        if attr in e and e[attr] is not None and kind not in permitidos:
                            hallazgos.append(("aviso", f"process.equipment[{i}] ({eid or kind}): '{attr}' no aplica a kind '{kind}'"))

        ins = bloque.get("instruments")
        if isinstance(ins, list):
            for i, item in enumerate(ins):
                if not isinstance(item, dict):
                    continue
                for k in item:
                    if k not in _CLAVES_INSTR_PROCESS:
                        hallazgos.append(("aviso", f"process.instruments[{i}]: campo desconocido '{k}'{parecidos(k, _CLAVES_INSTR_PROCESS)}"))
                loc = item.get("location")
                if isinstance(loc, str) and loc not in _UBICACIONES_PROCESS:
                    hallazgos.append(("aviso", f"process.instruments[{i}].location: {loc!r} desconocido{parecidos(loc, _UBICACIONES_PROCESS)}"))
                iid = item.get("id") or item.get("tag")
                if isinstance(iid, str):
                    instr_ids.add(iid)

        todos_ids = set(equipos_por_id) | instr_ids

        lines = bloque.get("lines")
        if isinstance(lines, list):
            for i, l in enumerate(lines):
                if not isinstance(l, dict):
                    continue
                for k in l:
                    if k not in _CLAVES_LINEA_PROCESS:
                        hallazgos.append(("aviso", f"process.lines[{i}]: campo desconocido '{k}'{parecidos(k, _CLAVES_LINEA_PROCESS)}"))
                lk = l.get("kind")
                if isinstance(lk, str) and lk not in _TIPOS_LINEA_PROCESS:
                    hallazgos.append(("aviso", f"process.lines[{i}].kind: {lk!r} desconocido"))
                for extremo in ("from", "to"):
                    ref = l.get(extremo)
                    if isinstance(ref, str):
                        if "." in ref:
                            ref_id, puerto = ref.split(".", 1)
                        else:
                            ref_id, puerto = ref, None
                        if todos_ids and ref_id not in todos_ids:
                            hallazgos.append(("aviso", f"process.lines[{i}].{extremo}: id desconocido {ref_id!r}{parecidos(ref_id, todos_ids)}"))
                        elif puerto and ref_id in equipos_por_id:
                            kind = equipos_por_id[ref_id]
                            validos_p = _PUERTOS_POR_KIND.get(kind, set())
                            if puerto not in validos_p and not _es_puerto_cardinal(puerto):
                                hallazgos.append(("aviso", f"process.lines[{i}].{extremo}: puerto {puerto!r} inválido para {ref_id} ({kind}){parecidos(puerto, validos_p)}"))

        areas = bloque.get("areas")
        if isinstance(areas, list):
            for i, a in enumerate(areas):
                if not isinstance(a, dict):
                    continue
                for k in a:
                    if k not in _CLAVES_AREA_PROCESS:
                        hallazgos.append(("aviso", f"process.areas[{i}]: campo desconocido '{k}'{parecidos(k, _CLAVES_AREA_PROCESS)}"))
                mems = a.get("members")
                if isinstance(mems, list) and todos_ids:
                    for mid in mems:
                        if isinstance(mid, str) and mid not in todos_ids:
                            hallazgos.append(("aviso", f"process.areas[{i}].members: id desconocido {mid!r}{parecidos(mid, todos_ids)}"))

        st = bloque.get("streamTable")
        if isinstance(st, dict):
            for k in st:
                if k not in _CLAVES_TABLA_PROCESS:
                    hallazgos.append(("aviso", f"process.streamTable: campo desconocido '{k}'{parecidos(k, _CLAVES_TABLA_PROCESS)}"))
            lay = st.get("layout")
            if isinstance(lay, str) and lay not in ("rows", "columns"):
                hallazgos.append(("aviso", f"process.streamTable.layout: {lay!r} (valen rows, columns)"))

    return hallazgos


# ---------------------------------------------------------------------------
# Documentos: bloques de código y directivas
# ---------------------------------------------------------------------------

RE_VALLA = re.compile(r"^(\s*)(`{3,}|~{3,})[ \t]*(" + "|".join(LENGUAJES) + r")[ \t]*$")
RE_DIRECTIVA = re.compile(r"^(\s*)(`{3,}|~{3,}|:{3,})[ \t]*\{(dibu|estructura)\}[ \t]*(.*?)\s*$")


# Los bancos GIFT de alucarD escriben el YAML con caracteres de ancho completo (`：`, `［ ］`,
# `｛ ｝`, `＃`) y marcan los fines de renglón con `↵`, para no chocar con la sintaxis de GIFT.
# alucarD los normaliza antes de dibujar (NFKC, salvo superíndices, subíndices y fracciones).
_SIN_NORMALIZAR = ("<super>", "<sub>", "<fraction>")


def normalizar_gift(texto: str) -> str:
    import unicodedata

    intactos = {c for c in set(texto) if unicodedata.decomposition(c).startswith(_SIN_NORMALIZAR)}
    if intactos:
        trozos = re.split("([" + re.escape("".join(sorted(intactos))) + "])", texto)
        texto = "".join(t if i % 2 else unicodedata.normalize("NFKC", t) for i, t in enumerate(trozos))
    else:
        texto = unicodedata.normalize("NFKC", texto)
    return re.sub(r"↵\r?\n?", "\n", texto)


def cuerpos_documento(texto: str, base: Path) -> list[tuple[int, str, str | None]]:
    """[(línea del primer renglón del cuerpo, cuerpo, error)] de los bloques de un documento."""
    lineas = texto.replace("\r", "").split("\n")
    salida = []
    i = 0
    while i < len(lineas):
        m = RE_VALLA.match(lineas[i]) or RE_DIRECTIVA.match(lineas[i])
        if not m:
            i += 1
            continue
        sangria, valla = m.group(1), m.group(2)
        directiva = m.re is RE_DIRECTIVA
        cierre = re.compile(r"^\s*" + re.escape(valla[0]) + "{" + str(len(valla)) + r",}\s*$")
        j = i + 1
        cuerpo = []
        while j < len(lineas) and not cierre.match(lineas[j]):
            cuerpo.append(lineas[j][len(sangria):] if lineas[j].startswith(sangria) else lineas[j].lstrip())
            j += 1
        inicio = i + 2
        if directiva:
            k = 0
            while k < len(cuerpo) and re.match(r"^\s*:[\w-]+:", cuerpo[k]):
                k += 1
            cuerpo, inicio = cuerpo[k:], inicio + k
            arg = m.group(4)
            if arg:
                ruta = base / arg
                try:
                    salida.append((i + 1, ruta.read_text(encoding="utf-8"), None))
                except OSError as e:
                    salida.append((i + 1, "", f"no se pudo leer {arg}: {e.strerror}"))
                i = j + 1
                continue
        salida.append((inicio, "\n".join(cuerpo), None))
        i = j + 1
    return salida


# ---------------------------------------------------------------------------
# dibu
# ---------------------------------------------------------------------------


def binario(explicito: str | None) -> str | None:
    for c in (explicito, os.environ.get("DIBU_BIN"), shutil.which("dibu")):
        if c and Path(c).is_file():
            return c
    return None


def dibujar(dibu: str, bloques: list[dict]) -> list[str | None]:
    """El error de dibu de cada bloque (None si se dibujó)."""
    entrada = "\n".join(json.dumps({"id": str(n), "block": b}, ensure_ascii=False) for n, b in enumerate(bloques))
    proc = subprocess.run([dibu, "batch"], input=entrada + "\n", capture_output=True, text=True, check=False)
    errores: list[str | None] = [None] * len(bloques)
    for linea in proc.stdout.splitlines():
        r = json.loads(linea)
        if r.get("error"):
            errores[int(r["id"])] = r["error"]
    return errores


# ---------------------------------------------------------------------------


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("archivos", nargs="+")
    ap.add_argument("--esquema", default=str(Path(__file__).with_name("esquema.json")))
    ap.add_argument("--dibu")
    ap.add_argument("--sin-dibu", action="store_true")
    ap.add_argument("--estricto", action="store_true")
    ap.add_argument("--json", action="store_true")
    args = ap.parse_args()
    try:
        esquema = json.loads(Path(args.esquema).read_text(encoding="utf-8"))
    except OSError as e:
        print(f"no se pudo leer el esquema {args.esquema}: {e.strerror}", file=sys.stderr)
        return 2

    hallazgos: list[dict] = []
    pendientes: list[tuple[str, int, dict]] = []  # (archivo, línea, bloque) para dibujar

    def anotar(archivo, linea, nivel, mensaje):
        hallazgos.append({"archivo": archivo, "linea": linea, "nivel": nivel, "mensaje": mensaje})

    def revisar(archivo: str, texto: str, desplazamiento: int) -> None:
        try:
            valor, lineas = cargar(texto)
        except yaml.YAMLError as e:
            marca = getattr(e, "problem_mark", None)
            linea = desplazamiento + (marca.line if marca else 0)
            pista = ""
            if re.search(r"^·", texto, re.M):
                pista = " (la sangría está escrita con '·', que alucarD no convierte en espacios dentro de un bloque)"
            anotar(archivo, linea, "error", f"YAML inválido: {getattr(e, 'problem', None) or e}{pista}")
            return
        if valor is None:
            anotar(archivo, desplazamiento, "error", "el bloque está vacío")
            return
        for n, bloque in enumerate(bloques_de(valor)):
            linea = desplazamiento + (lineas[n] if n < len(lineas) else 1) - 1
            for nivel, mensaje in validar_bloque(bloque, esquema):
                anotar(archivo, linea, nivel, mensaje)
            if isinstance(bloque, dict) and bloque.get("type") in esquema["tipos"]:
                pendientes.append((archivo, linea, bloque))

    for nombre in args.archivos:
        if nombre == "-":
            revisar("<stdin>", sys.stdin.read(), 1)
            continue
        ruta = Path(nombre)
        try:
            texto = ruta.read_text(encoding="utf-8")
        except OSError as e:
            anotar(nombre, 0, "error", f"no se pudo leer: {e.strerror}")
            continue
        if ruta.suffix.lower() in (".yaml", ".yml", ".json"):
            revisar(nombre, texto, 1)
        else:
            gift = ruta.suffix.lower() == ".gift"
            for linea, cuerpo, error in cuerpos_documento(texto, ruta.parent):
                if error:
                    anotar(nombre, linea, "error", error)
                else:
                    revisar(nombre, normalizar_gift(cuerpo) if gift else cuerpo, linea)

    dibu = None if args.sin_dibu else binario(args.dibu)
    if pendientes and dibu:
        for (archivo, linea, _), error in zip(pendientes, dibujar(dibu, [b for _, _, b in pendientes])):
            if error:
                anotar(archivo, linea, "error", f"dibu: {error}")
    elif pendientes and not args.sin_dibu:
        print("aviso: no se encontró dibu (DIBU_BIN o PATH); sólo se contrastó con el esquema", file=sys.stderr)

    hallazgos.sort(key=lambda h: (h["archivo"], h["linea"]))
    if args.json:
        print(json.dumps(hallazgos, ensure_ascii=False, indent=1))
    else:
        for h in hallazgos:
            print(f"{h['archivo']}:{h['linea']}: {h['nivel']}: {h['mensaje']}")
        errores = sum(h["nivel"] == "error" for h in hallazgos)
        avisos = len(hallazgos) - errores
        print(f"{len(pendientes)} bloques revisados: {errores} errores, {avisos} avisos", file=sys.stderr)
    falla = any(h["nivel"] == "error" or args.estricto for h in hallazgos)
    return 1 if falla else 0


if __name__ == "__main__":
    sys.exit(main())
