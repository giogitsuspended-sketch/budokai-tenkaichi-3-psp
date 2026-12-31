#!/usr/bin/env python3
"""Cabecera pmdl y lista de mallas.  python3 probe_pmdl.py PZS3US1.AFS <id>"""
import struct, sys
from afs_list import read_id

u32 = lambda d, o: struct.unpack_from("<I", d, o)[0]
d = read_id(sys.argv[1], int(sys.argv[2], 0))
o2, o3 = u32(d, 4 + 2 * 4), u32(d, 4 + 3 * 4)
m = d[o2:o3]
for r in range(0, 0x100, 16):
    w = struct.unpack_from("<4I", m, r)
    fl = struct.unpack_from("<4f", m, r)
    print(f"+{r:03x}: " + " ".join(f"{x:08x}" for x in w) + "   " + " ".join(f"{x:10.4g}" for x in fl))
mo = u32(m, 0x6C)
print("meshOfs", hex(mo), "len", len(m))
p, k = mo, 0
while p < len(m) and k < 200:
    nxt, unk4, last, en, node = struct.unpack_from("<iHHHH", m, p)
    f = struct.unpack_from("<12f", m, p + 0x10)
    print(f"mesh {k:3d} @{p:#07x} next {nxt:6d} u4 {unk4:5d} last {last} en {en} node {node:3d}  ofsA {f[0]:.3f},{f[1]:.3f},{f[2]:.3f},{f[3]:.3f} ofsB {f[4]:.3f},{f[5]:.3f},{f[6]:.3f},{f[7]:.3f}  {m[p+0x40:p+0x60].hex()}")
    k += 1
    if last or nxt <= 0:
        break
    p += nxt
