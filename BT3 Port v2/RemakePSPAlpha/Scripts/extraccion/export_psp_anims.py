#!/usr/bin/env python3
"""Copia el archivo de animaciones de un personaje (0x590 + chara*10 + 8) tal cual está en el disco, para el programa
de PSP (test_1 lo descomprime y lo reproduce con el mismo algoritmo que el juego).

    python3 export_psp_anims.py <PZS3US1.AFS original> <indice> <salida.bin>

Formato (sin cambios): contenedor u32 n, u32 offset[n]; miembro i = movimiento i, BPE {u32 tamaño, u32 empaquetado}.
Se comprueba que los 0x19E movimientos se descomprimen y tienen cabecera válida.
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
import bt3tex  # noqa: E402
from extract_model import members  # noqa: E402

afs, chara, out = sys.argv[1], int(sys.argv[2], 0), sys.argv[3]
d = read_id(afs, 0x590 + chara * 10 + 8)
ms = members(d)
ok = vacios = 0
for i in range(0x19E):
    m = ms[i]
    if len(m) < 8 or struct.unpack_from("<I", m, 0)[0] == 0:
        vacios += 1
        continue
    a = bt3tex.unpack(m)
    assert len(a) <= 0xC000, "movimiento %#x mayor que el bufer del juego" % i
    ok += 1
os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
open(out, "wb").write(d)
print("%s: %d bytes, %d movimientos, %d vacios" % (out, len(d), ok, vacios))
