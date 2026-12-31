#!/usr/bin/env python3
"""Cadenas ASCII de los modelos de cada personaje (para identificar el indice de personaje).
    python3 chara_strings.py PZS3US1.AFS 0 12"""
import re, sys
from afs_list import toc

p, lo, hi = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
ents, _ = toc(p)
with open(p, "rb") as f:
    for c in range(lo, hi):
        fid = 0x590 + c * 10
        off, size = ents[fid - 1]
        f.seek(off)
        d = f.read(size)
        s = [m.group().decode() for m in re.finditer(rb"[A-Za-z0-9_\-. ]{5,}", d)][:12]
        print(c, hex(fid), size, s)
