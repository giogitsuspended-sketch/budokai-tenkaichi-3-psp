#!/usr/bin/env python3
"""Muestra las técnicas (miembro 0x17, BtlSuperData) y skills (miembro 0x18, BtlSkillData) de un personaje.

    python3 ver_tecnicas.py <PZS3US1.AFS original> <indice>
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from extract_model import members  # noqa: E402

TIPOS = {0: "rayo", 7: "rayo", 9: "rayo+teletransporte", 1: "rayo 2 fases", 2: "cargable", 3: "repetidos",
         4: "rush", 5: "rush", 6: "rush", 10: "rush", 8: "agarre"}
afs, chara = sys.argv[1], int(sys.argv[2], 0)
m = members(read_id(afs, 0x590 + chara * 10))
s = m[0x17]
f = lambda o, i: struct.unpack_from("<f", s, o + 4 * i)[0]
w = lambda o, i: struct.unpack_from("<i", s, o + 4 * i)[0]
print("técnicas (%d bytes)" % len(s))
for i, ran in enumerate(("Blast2 a", "Blast2 b", "Ultimate")):
    t = struct.unpack_from("<b", s, 0x13E + i)[0]
    print("  %-8s id=0x%03X tipo=%d (%s) ki=%d daño=%d vel=%.0f giro=%.0f tiempo=%.2f enfr=%.2f carga=%.2f x%.2f flags=0x%X" % (
        ran, struct.unpack_from("<h", s, 0x18 + 2 * i)[0], t, TIPOS.get(t, "?"), w(0x19C, i), w(0x184, i),
        f(0x54, i), f(0x60, i), f(0x24, i), f(0x1C0, i), f(0x1CC, i), f(0x1D8, i), w(0x0C, i)))
k = m[0x18]
print("skills (%d bytes)" % len(k))
for i in range(2):
    print("  ranura %d id=0x%03X secuencia=%d stocks=%d tiempo=%.1f flags=0x%X" % (
        i, struct.unpack_from("<h", k, 0x10 + 2 * i)[0], struct.unpack_from("<b", k, 0x64 + i)[0],
        struct.unpack_from("<b", k, 0x94 + i)[0], struct.unpack_from("<f", k, 0xA0 + 4 * i)[0],
        struct.unpack_from("<I", k, 0x08 + 4 * i)[0]))
