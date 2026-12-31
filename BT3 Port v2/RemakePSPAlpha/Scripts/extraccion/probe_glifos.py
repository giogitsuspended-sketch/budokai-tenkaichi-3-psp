#!/usr/bin/env python3
"""Inventario de símbolos y etiquetas de las listas de comandos de todos los personajes.
    python3 probe_glifos.py <AFS>"""
import collections, re, struct, sys
from afs_list import toc
from extract_model import members

afs = sys.argv[1]
ents, _ = toc(afs)
pads = collections.Counter()
glifos = collections.Counter()
prefijos = collections.Counter()
condic = collections.Counter()
costes = collections.Counter()
idiomas = {}
n = 0
with open(afs, "rb") as f:
    for c in range(170):
        fid = 0x590 + c * 10
        if fid - 1 >= len(ents):
            break
        off, size = ents[fid - 1]
        if size < 4096:
            continue
        f.seek(off)
        d = f.read(size)
        if struct.unpack_from("<I", d, 0)[0] != 252:
            continue
        m = members(d)
        n += 1
        if c == 1:
            for mi in range(43, 52):
                idiomas[mi] = m[mi][2:200].decode("utf-16-le", "replace").split("\n")[0][:30]
        t = m[44][2:].decode("utf-16-le", "replace")
        for line in t.split("\n"):
            mm = re.match(r"!([0-9A-Z])((?:&\d+)?)([#$*%])", line)
            if mm:
                prefijos[(mm.group(1), mm.group(3))] += 1
                if mm.group(2):
                    condic[mm.group(2)] += 1
            mc = re.match(r"!F(?:&\d+)?\*(\d{3})", line)
            if mc:
                costes[mc.group(1)] += 1
            for p in re.findall(r"<PAD=([^>]*)>", line):
                if line.startswith(("!D", "!1")):
                    pads[p] += 1
                    for ch in p:
                        glifos[ch] += 1
print("personajes con modelo:", n)
print("idiomas (miembro: primera linea):", idiomas)
print("prefijos:", dict(prefijos))
print("condiciones &:", dict(condic))
print("costes *:", dict(costes))
print("glifos PS2:", " ".join("%s(%d)" % (k, v) for k, v in sorted(glifos.items())))
