#!/usr/bin/env python3
"""Coste de un movimiento en los 9 textos de idioma de un personaje.
    python3 probe_idiomas.py <AFS> <indice> <comando PS2>"""
import sys
from afs_list import read_id
from extract_model import members
from extract_comandos import parsear, leer_texto

m = members(read_id(sys.argv[1], 0x590 + int(sys.argv[2], 0) * 10))
for mi in range(43, 52):
    for mv in parsear(leer_texto(m, mi)):
        if (mv["comandos"].get("1") or mv["comandos"].get("D")) == sys.argv[3]:
            print(mi, mv["coste_codigo"], mv["nombre"])
