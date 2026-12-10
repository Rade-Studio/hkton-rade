#!/usr/bin/env python3
"""Comprueba que `salidas/` coincide con lo que acaba de generar el motor.

Compara cada archivo versionado de `salidas/` (la versión del commit) con el que
está en disco. Los textos deben ser iguales; los números pueden diferir en el
último decimal, porque las funciones matemáticas del sistema no dan exactamente
el mismo resultado en todos los procesadores.

Uso: python3 scripts/ci/salidas_al_dia.py [carpeta]   (por defecto, salidas)
"""

import csv
import io
import json
import math
import subprocess
import sys

TOLERANCIA = 1e-9


def cerca(a: float, b: float) -> bool:
    return math.isclose(a, b, rel_tol=TOLERANCIA, abs_tol=TOLERANCIA)


def numero(texto: str):
    try:
        return float(texto)
    except ValueError:
        return None


def comparar_json(antes, ahora, ruta: str, fallos: list) -> None:
    if isinstance(antes, bool) or isinstance(ahora, bool):
        if antes is not ahora:
            fallos.append(f"{ruta}: {antes!r} -> {ahora!r}")
    elif isinstance(antes, (int, float)) and isinstance(ahora, (int, float)):
        if not cerca(antes, ahora):
            fallos.append(f"{ruta}: {antes!r} -> {ahora!r}")
    elif isinstance(antes, dict) and isinstance(ahora, dict):
        for clave in sorted(set(antes) | set(ahora)):
            if clave not in antes or clave not in ahora:
                fallos.append(f"{ruta}.{clave}: {'falta' if clave not in ahora else 'sobra'}")
            else:
                comparar_json(antes[clave], ahora[clave], f"{ruta}.{clave}", fallos)
    elif isinstance(antes, list) and isinstance(ahora, list):
        if len(antes) != len(ahora):
            fallos.append(f"{ruta}: {len(antes)} elementos -> {len(ahora)}")
        else:
            for i, (x, y) in enumerate(zip(antes, ahora)):
                comparar_json(x, y, f"{ruta}[{i}]", fallos)
    elif antes != ahora:
        fallos.append(f"{ruta}: {antes!r} -> {ahora!r}")


def comparar_csv(antes: str, ahora: str, ruta: str, fallos: list) -> None:
    a, b = list(csv.reader(io.StringIO(antes))), list(csv.reader(io.StringIO(ahora)))
    if len(a) != len(b):
        fallos.append(f"{ruta}: {len(a)} filas -> {len(b)}")
        return
    for i, (fa, fb) in enumerate(zip(a, b)):
        if len(fa) != len(fb):
            fallos.append(f"{ruta}:{i + 1}: {len(fa)} columnas -> {len(fb)}")
            continue
        for j, (x, y) in enumerate(zip(fa, fb)):
            nx, ny = numero(x), numero(y)
            iguales = cerca(nx, ny) if nx is not None and ny is not None else x == y
            if not iguales:
                fallos.append(f"{ruta}:{i + 1}:{j + 1}: {x!r} -> {y!r}")


def main() -> int:
    carpeta = sys.argv[1] if len(sys.argv) > 1 else "salidas"
    versionados = subprocess.run(
        ["git", "ls-files", "--", carpeta], check=True, capture_output=True, text=True
    ).stdout.split()
    sin_versionar = subprocess.run(
        ["git", "ls-files", "--others", "--exclude-standard", "--", carpeta],
        check=True, capture_output=True, text=True,
    ).stdout.split()
    fallos = [f"{f}: archivo nuevo sin versionar" for f in sin_versionar]
    for archivo in versionados:
        antes = subprocess.run(
            ["git", "show", f"HEAD:{archivo}"], check=True, capture_output=True, text=True
        ).stdout
        try:
            with open(archivo, encoding="utf-8") as f:
                ahora = f.read()
        except FileNotFoundError:
            fallos.append(f"{archivo}: el motor ya no lo genera")
            continue
        if antes == ahora:
            continue
        if archivo.endswith((".json", ".geojson")):
            comparar_json(json.loads(antes), json.loads(ahora), archivo, fallos)
        elif archivo.endswith(".csv"):
            comparar_csv(antes, ahora, archivo, fallos)
        else:
            fallos.append(f"{archivo}: cambió")
    if fallos:
        print(f"salidas/ no coincide con lo que genera el motor ({len(fallos)} diferencias):")
        for linea in fallos[:40]:
            print("  " + linea)
        return 1
    print(f"salidas/ al día: {len(versionados)} archivos, iguales salvo redondeo en el último decimal.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
