#!/usr/bin/env python3
"""Primeras lineas del texto en ingles (miembro 44) del modelo de cada personaje.
    python3 chara_names.py PZS3US1.AFS 0 40 [member]"""
import struct, sys
from afs_list import toc

u32 = lambda d, o: struct.unpack_from("<I", d, o)[0]
p, lo, hi = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
mem = int(sys.argv[4]) if len(sys.argv) > 4 else 44
ents, _ = toc(p)
with open(p, "rb") as f:
    for c in range(lo, hi):
        off, size = ents[0x590 + c * 10 - 1]
        f.seek(off)
        d = f.read(size)
        if size < 4096 or u32(d, 0) != 252:
            print(c, "(sin modelo)")
            continue
        o, e = u32(d, 4 + mem * 4), u32(d, 8 + mem * 4)
        t = d[o + 2:e].decode("utf-16-le", "replace").replace("\0", "")
        print(c, repr(t[:160]))
