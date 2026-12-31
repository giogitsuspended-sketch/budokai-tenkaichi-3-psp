#!/usr/bin/env python3
"""Dice qué falta o mide otra cosa en una carpeta de datos del combate, contra la lista assets_combate.txt.

    python3 comprobar_assets.py <carpeta assets>

Sale con 0 si está todo.
"""
import os
import sys


def main():
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    lista = os.path.join(os.path.dirname(os.path.abspath(__file__)), "assets_combate.txt")
    pide = dict(l.split() for l in open(lista, encoding="utf-8") if not l.startswith("#"))
    hay = {f: os.path.getsize(os.path.join(sys.argv[1], f)) for f in os.listdir(sys.argv[1])}
    faltan = sorted(f for f in pide if f not in hay)
    otros = sorted(f for f in pide if f in hay and hay[f] != int(pide[f]))
    for f in faltan:
        print("FALTA  ", f)
    for f in otros:
        print("DISTINTO", f, hay[f], "en vez de", pide[f])
    print("%d archivos: %d bien, %d faltan, %d con otro tamaño" % (len(pide), len(pide) - len(faltan) - len(otros), len(faltan), len(otros)))
    return 1 if faltan or otros else 0


if __name__ == "__main__":
    sys.exit(main())
