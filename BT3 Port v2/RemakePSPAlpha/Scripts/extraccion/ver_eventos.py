#!/usr/bin/env python3
"""Eventos de las animaciones de un personaje (BobjAnimEvent, 0x10 bytes desde +0x94 de cada movimiento).

    python3 ver_eventos.py <PZS3US1.AFS original> <indice> <anim> [<anim> ...]

Por evento: fotograma, atributo (64 bits; 0x200 START, 0x400 FIRE, 0x800 END de técnica, 4 disparo de ki blast,
1 golpe...), argumento (máscara de nodo, BtlObjAnim_MaskToNode) y nodo.
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
import bt3tex  # noqa: E402
from extract_anims import members  # noqa: E402

NODOS = [(1, 3), (2, 4), (4, 10), (8, 11), (0x40, 0x13), (0x80, 0x14), (0x100, 0x15), (0x10, 0xE), (0x20, 0xF),
         (0x200, 0x21), (0x400, 0x22), (0x800, 0x23), (0x1000, 0x2E), (0x2000, 0x40), (0x4000, 0x41),
         (0x8000, 0), (0x10000, 0x1F), (0x20000, 0x2D), (0x40000, 0x36)]


def nodo(mask):
    for b, n in NODOS:
        if mask & b:
            return n
    return 0


afs, chara = sys.argv[1], int(sys.argv[2], 0)
anims = members(read_id(afs, 0x590 + chara * 10 + 8))
for s in sys.argv[3:]:
    i = int(s, 0)
    blob = anims[i] if i < len(anims) else b""
    if len(blob) < 8 or struct.unpack_from("<I", blob, 0)[0] == 0:
        print("0x%03X: no existe" % i)
        continue
    a = bt3tex.unpack(blob)
    n, largo = a[1], struct.unpack_from("<H", a, 2)[0]
    print("0x%03X: largo %d, %d eventos" % (i, largo, n))
    for k in range(n):
        lo, hi, fr, shape, arg = struct.unpack_from("<IIHHI", a, 0x94 + k * 0x10)
        print("   f%-4d attr 0x%08X%08X  arg 0x%X -> nodo 0x%X" % (fr, hi, lo, arg, nodo(arg)))
