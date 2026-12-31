#!/usr/bin/env python3
"""Arbol del archivo de tecnicas (+9) de un personaje.  python3 probe_tecnicas.py PZS3US1.AFS <indice>"""
import struct, sys
from afs_list import read_id
from extract_model import members

u32 = lambda d, o: struct.unpack_from("<I", d, o)[0]


def es_cont(d):
    if len(d) < 8:
        return False
    n = u32(d, 0)
    if not (1 <= n <= 4096) or 4 + 4 * n > len(d):
        return False
    offs = [u32(d, 4 + 4 * i) for i in range(n)]
    nz = [o for o in offs if o]
    return bool(nz) and min(nz) >= 4 + 4 * n and max(nz) < len(d) and all(o % 16 == 0 for o in nz) and nz == sorted(nz)


def walk(d, pre, depth):
    if depth < 3 and es_cont(d):
        ms = members(d)
        print(pre, "contenedor", len(ms), "len", len(d))
        for i, m in enumerate(ms[:40]):
            walk(m, pre + "  [%d]" % i, depth + 1)
    else:
        print(pre, "len", len(d), d[:16].hex())


walk(read_id(sys.argv[1], 0x590 + int(sys.argv[2], 0) * 10 + 9), "", 0)
