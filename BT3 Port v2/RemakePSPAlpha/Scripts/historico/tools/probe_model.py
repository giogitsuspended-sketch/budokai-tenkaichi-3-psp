#!/usr/bin/env python3
"""Examina un archivo de modelo de personaje: miembros del contenedor y su tipo.
    python3 probe_model.py PZS3US1.AFS <id>"""
import struct, sys
from afs_list import read_id

u32 = lambda d, o: struct.unpack_from("<I", d, o)[0]
d = read_id(sys.argv[1], int(sys.argv[2], 0))
n = u32(d, 0)
offs = [u32(d, 4 + 4 * i) for i in range(n)]
nz = sorted(set(o for o in offs if o))
ends = dict(zip(nz, nz[1:] + [len(d)]))
print("size", len(d), "members", n, "non-zero", sum(1 for o in offs if o))
for i, o in enumerate(offs):
    if not o:
        continue
    m = d[o:ends[o]]
    print(f"{i:3d} @{o:#08x} len {len(m):7d}  {m[:32].hex()}")
