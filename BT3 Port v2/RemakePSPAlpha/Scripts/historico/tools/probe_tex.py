#!/usr/bin/env python3
"""TEX0 de los archivos de texturas de un modelo y los TEX0 que usan sus mallas.
    python3 probe_tex.py PZS3US1.AFS <id> <outdir>"""
import os, struct, sys
import numpy as np
from PIL import Image
from afs_list import read_id
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "Source", "repo", "port", "vita", "tools"))
import bt3tex

u32 = lambda d, o: struct.unpack_from("<I", d, o)[0]
d = read_id(sys.argv[1], int(sys.argv[2], 0))
out = sys.argv[3]
os.makedirs(out, exist_ok=True)
n = u32(d, 0)
offs = [u32(d, 4 + 4 * i) for i in range(n)]
nz = sorted(set(offs))
ends = dict(zip(nz, nz[1:] + [len(d)]))


def tex0s(t):
    tb = u32(t, 4) * 4
    return [(i, struct.unpack_from("<Q", t, tb + i * 64 + 48)[0]) for i in range(u32(t, 0))]


def f(t0):
    return "tbp %4d tbw %d psm %2d %dx%d cbp %4d csa %d" % (t0 & 0x3FFF, (t0 >> 14) & 63, (t0 >> 20) & 63,
                                                      1 << ((t0 >> 26) & 15), 1 << ((t0 >> 30) & 15), (t0 >> 37) & 0x3FFF, (t0 >> 56) & 31)


for mi in [int(x) for x in (sys.argv[4] if len(sys.argv) > 4 else "0,9,12,13").split(",")]:
    t = d[offs[mi]:ends[offs[mi]]]
    try:
        lst = tex0s(t)
    except Exception as e:
        print("member", mi, "no texfile", e); continue
    if not (0 < len(lst) < 64):
        print("member", mi, "count", len(lst), "no"); continue
    for i, t0 in lst:
        r = None
        try:
            r = bt3tex.texture(t, i)
        except Exception as e:
            pass
        print(f"m{mi:02d} t{i:02d} {f(t0)}  {'ok' if r else 'NO'}")
        if r:
            Image.fromarray(r["rgba"].astype(np.uint8), "RGBA").save(os.path.join(out, f"m{mi:02d}_t{i:02d}.png"))
m = d[offs[2]:ends[offs[2]]]
seen = {}
for p in range(0, len(m) - 48, 4):
    if u32(m, p) == 0x6C058000:
        a = struct.unpack_from("<Q", m, p + 20)[0]
        b = struct.unpack_from("<Q", m, p + 36)[0]
        seen[(a, b)] = seen.get((a, b), 0) + 1
for (a, b), c in sorted(seen.items()):
    print("mesh TEX0A", f(a), "| TEX0B", f(b), "x", c)
