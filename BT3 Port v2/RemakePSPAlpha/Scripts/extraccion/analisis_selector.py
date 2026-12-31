#!/usr/bin/env python3
"""Busca el byte (valor -> etiqueta) o el bit del parámetro que decide la variante de una mecánica.
    python3 analisis_selector.py <AFS>"""
import collections, re, struct, sys
from afs_list import toc
from extract_model import members
from extract_comandos import parsear, leer_texto

afs = sys.argv[1]
ents, _ = toc(afs)
pers = []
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
        pers.append((c, m[0x11], parsear(leer_texto(m, 44))))


def cmd(mv):
    return mv["comandos"].get("1") or mv["comandos"].get("D") or ""


PREGUNTAS = {
    "Remate tras Step-In (×△)": lambda mv: cmd(mv) in ("×△♂", "×△") and re.sub(r"^(Step-In|Sway) ", "", mv["nombre"]),
    "Step-In o Sway (prefijo de ×↑＋△)": lambda mv: cmd(mv) == "×↑＋△♂" and mv["nombre"].split()[0],
    "Contra automática (○ during rush)": lambda mv: cmd(mv) == "○" and mv["condiciones"] == ["During Rush"] and mv["nombre"],
    "Contra de ×○": lambda mv: cmd(mv) == "×○" and mv["nombre"],
    "Blast Combo 1: qué desvanecimiento": lambda mv: mv["nombre"] == "Blast Combo 1" and (mv["condiciones"] or [""])[0],
}
for titulo, f_ in PREGUNTAS.items():
    casos = []
    for c, p, movs in pers:
        for mv in movs:
            et = f_(mv)
            if et:
                casos.append((p, et))
    mejor = []
    for o in range(0x80, 0xC8):
        tab = collections.defaultdict(collections.Counter)
        for p, et in casos:
            tab[p[o]][et] += 1
        buenos = sum(cnt.most_common(1)[0][1] for cnt in tab.values())
        mejor.append((buenos, "byte +0x%X" % o, {k: dict(v) for k, v in tab.items()}))
    for w in range(3):
        for b in range(32):
            tab = collections.defaultdict(collections.Counter)
            for p, et in casos:
                tab[struct.unpack_from("<I", p, 0x10 + 4 * w)[0] >> b & 1][et] += 1
            buenos = sum(cnt.most_common(1)[0][1] for cnt in tab.values())
            mejor.append((buenos, "palabra +0x%X bit %d" % (0x10 + 4 * w, b), {k: dict(v) for k, v in tab.items()}))
    mejor.sort(key=lambda r: -r[0])
    print("== %s: %d casos; mejor %s con %d coherentes" % (titulo, len(casos), mejor[0][1], mejor[0][0]))
    for k, v in sorted(mejor[0][2].items()):
        print("     valor", k, v)
