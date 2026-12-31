#!/usr/bin/env python3
"""Exporta la vida, el ki inicial y los stocks de Blast de cada personaje para el programa de PSP.

    python3 export_psp_vida.py <PZS3US1.AFS original> <salida comun_vida.bin>

Origen: archivo 2 del AFS (común 2), tabla de la palabra 8 de su cabecera (gBtlChars->paramTbl, BtlChar_AllocAll en
btl_char_mgr.c), una entrada de 16 bytes por personaje (BtlMemberParam, include/battle/btl_char_member.h):
+0x0 vida máxima (10000 por barra), +0x4 ki al empezar el combate, +0x8 sin identificar (100000), +0xC stocks de Blast.
Salida: las 161 entradas tal cual (2576 bytes). La lee `batalla::leer_vida` (BtlMember_LoadParams).
"""
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from afs_list import read_id  # noqa: E402

N = 161


def tabla(c2):
    base = struct.unpack_from("<I", c2, 4 * 8)[0]
    t = c2[base:base + N * 16]
    assert len(t) == N * 16, "tabla cortada"
    for i in range(N):
        v, ki, _, st = struct.unpack_from("<4i", t, i * 16)
        assert 10000 <= v <= 100000 and v % 10000 == 0 and 0 <= ki <= 100000 and 0 <= st <= 10, (i, v, ki, st)
    return t


if __name__ == "__main__":
    b = tabla(read_id(sys.argv[1], 2))
    os.makedirs(os.path.dirname(os.path.abspath(sys.argv[2])), exist_ok=True)
    with open(sys.argv[2], "wb") as f:
        f.write(b)
    print("%s: %d bytes" % (sys.argv[2], len(b)))
