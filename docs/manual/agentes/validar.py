#!/usr/bin/env python3
"""Wrapper fino de validación sobre `dibu validate --json`.

Uso:
    python3 validar.py ARCHIVO...      # archivos .yaml/.yml/.json con bloques
    python3 validar.py -               # un bloque o lista YAML/JSON por stdin
    python3 validar.py --json ARCHIVO  # salida JSON estructurada
"""

from __future__ import annotations

import json
import os
import shutil
import subprocess
import sys


def _dibu_bin() -> str:
    return os.environ.get("DIBU_BIN") or shutil.which("dibu") or "dibu"


def validar_bloque(bloque: dict, _esquema: dict | None = None) -> list[tuple[str, str]]:
    """Valida un bloque dict delegando en `dibu validate --json -` (usado por generar.py)."""
    proc = subprocess.run(
        [_dibu_bin(), "validate", "--json", "-"],
        input=json.dumps(bloque, ensure_ascii=False),
        text=True,
        capture_output=True,
        check=False,
    )
    try:
        datos = json.loads(proc.stdout)
    except json.JSONDecodeError:
        msg = (proc.stderr or proc.stdout).strip() or f"dibu validate falló (exit {proc.returncode})"
        return [("error", msg)]

    hallazgos: list[tuple[str, str]] = []
    if datos.get("error"):
        hallazgos.append(("error", str(datos["error"])))
    for b in datos.get("blocks", []):
        for w in b.get("warnings", []):
            nivel = "error" if w.get("level") == "error" else "aviso"
            hallazgos.append((nivel, str(w.get("message", ""))))
    for w in datos.get("crossWarnings", []):
        nivel = "error" if w.get("level") == "error" else "aviso"
        hallazgos.append((nivel, str(w.get("message", ""))))
    return hallazgos


def main(argv: list[str] | None = None) -> int:
    args = list(sys.argv[1:] if argv is None else argv)
    como_json = "--json" in args
    check_cov = "--check-coverage" in args
    rutas = [a for a in args if not a.startswith("-") or a == "-"]
    if not rutas:
        print("Uso: validar.py [--json] [--check-coverage] <archivo|->", file=sys.stderr)
        return 2

    binario = _dibu_bin()
    rc = 0
    for ruta in rutas:
        cmd = [binario, "validate"]
        if como_json:
            cmd.append("--json")
        if check_cov:
            cmd.append("--check-coverage")
        cmd.append(ruta)
        proc = subprocess.run(cmd, check=False)
        if proc.returncode != 0:
            rc = proc.returncode
    return rc


if __name__ == "__main__":
    raise SystemExit(main())
