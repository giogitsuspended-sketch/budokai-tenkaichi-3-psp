#!/usr/bin/env python3
"""Recuento de confirmaciones por fuente (código / datos) en listas_comandos.
    python3 recuento_comandos.py <carpeta listas_comandos>"""
import collections, glob, json, os, sys

c = collections.Counter()
for fn in glob.glob(os.path.join(sys.argv[1], "c*.json")):
    for mv in json.load(open(fn, encoding="utf-8"))["movimientos"]:
        cf = mv.get("confirmacion")
        if not cf:
            c["sin regla"] += 1
        else:
            c[("OK " if cf["ok"] else "NO ") + cf.get("fuente", "codigo")] += 1
print(dict(c))
