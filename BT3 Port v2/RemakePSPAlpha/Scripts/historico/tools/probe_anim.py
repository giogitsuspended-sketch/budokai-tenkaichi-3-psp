#!/usr/bin/env python3
"""Mira el archivo de animaciones de un personaje.  python3 probe_anim.py PZS3US1.AFS <id>"""
import struct, sys, os
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "Source", "repo", "port", "vita", "tools"))
from afs_list import read_id
import bt3tex
u32 = lambda d, o: struct.unpack_from("<I", d, o)[0]
d = read_id(sys.argv[1], int(sys.argv[2], 0))
n = u32(d, 0)
offs = [u32(d, 4 + 4 * i) for i in range(n)]
print("count", n, "size", len(d), "nonzero", sum(1 for o in offs if o))
for i in list(range(0, 6)) + list(range(0x19C, n)):
    o = offs[i]
    if not o:
        print(i, "-"); continue
    h = d[o:o + 16]
    print(i, hex(o), h.hex(), "raw", u32(d, o), "packed", u32(d, o + 4))
o = offs[1]
a = bt3tex.unpack(d[o:])
print("decoded", len(a), a[:8].hex(), "events", a[1], "len", struct.unpack_from("<H", a, 2)[0])
