#!/usr/bin/env python3
"""Busca cómo la tabla de remates del parámetro (+0x84..) decide el remate de "□ × n, △".
Prueba base de tabla, desplazamiento y transformación del valor; puntúa la coherencia código -> nombre.
    python3 analisis_remates.py <AFS>"""
import collections, struct, sys
from afs_list import toc
from extract_model import members
from extract_comandos import parsear, leer_texto

afs = sys.argv[1]
ents, _ = toc(afs)
casos = []  # (bytes del parámetro, n, nombre)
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
        p = m[0x11]
        for mv in parsear(leer_texto(m, 44)):
            cmd = (mv["comandos"].get("1") or mv["comandos"].get("D") or "").rstrip("♂")
            if mv["categoria_n"] == 1 and cmd.endswith("△") and cmd[:-1] and set(cmd[:-1]) == {"□"}:
                casos.append((p, len(cmd) - 1, mv["nombre"], c))
print("casos", len(casos))
res = []
for base in range(0x80, 0x98):
    for o in range(5):
        for div in (1, 2):
            cod = collections.defaultdict(collections.Counter)
            for p, n, nom, c in casos:
                cod[p[base + (n + o) % 5] // div][nom] += 1
            buenos = sum(cnt.most_common(1)[0][1] for cnt in cod.values())
            res.append((buenos, base, o, div, {k: dict(v) for k, v in cod.items()}))
res.sort(key=lambda r: -r[0])
for r in res[:4]:
    print("coherentes %d/%d  base +0x%X  indice (n + %d) %% 5  valor // %d" % (r[0], len(casos), r[1], r[2], r[3]))
    for k, v in sorted(r[4].items()):
        print("   codigo", k, v)
