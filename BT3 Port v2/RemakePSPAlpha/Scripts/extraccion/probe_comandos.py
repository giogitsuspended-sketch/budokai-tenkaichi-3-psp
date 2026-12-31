#!/usr/bin/env python3
"""Vuelca el texto de comandos (miembros 43..51 del modelo) de un personaje.
    python3 probe_comandos.py <AFS> <indice> [miembro]"""
import struct, sys
from afs_list import read_id
from extract_model import members

d = read_id(sys.argv[1], 0x590 + int(sys.argv[2], 0) * 10)
m = members(d)
mi = int(sys.argv[3]) if len(sys.argv) > 3 else 44
t = m[mi]
print("miembro", mi, "bytes", len(t))
print(t[2:].decode("utf-16-le", "replace").replace("\0", "\\0"))
