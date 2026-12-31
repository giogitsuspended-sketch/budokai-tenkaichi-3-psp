#!/usr/bin/env python3
"""Análisis: qué bit del parámetro del personaje predice cada mecánica de la lista de comandos, y qué nombres
corresponden a cada código de remate de la tabla +0x84.

    python3 analisis_combos.py <PZS3US1.AFS> <salida.md>

Mecánica = (categoría, comando de PS2, condición): el nombre cambia por personaje, la mecánica no.
"""
import collections, json, struct, sys
from afs_list import toc
from extract_model import members
from extract_comandos import parsear, leer_texto

afs, salida = sys.argv[1], sys.argv[2]
ents, _ = toc(afs)
datos = []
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
        movs = parsear(leer_texto(m, 44))
        datos.append(dict(c=c, flags=struct.unpack_from("<III", p, 0x10), fin=list(p[0x84:0x89]), a8=list(p[0x8A:0x8F]),
                          movs=movs))

N = len(datos)
claves = collections.defaultdict(set)
nombres = collections.defaultdict(collections.Counter)
for i, d in enumerate(datos):
    for mv in d["movs"]:
        if mv["categoria_n"] == 0 or mv["categoria"].startswith(("Transformation",)):
            continue
        cmd = mv["comandos"].get("1") or mv["comandos"].get("D") or ""
        k = (mv["categoria_n"], cmd, "; ".join(mv["condiciones"]), mv["coste_codigo"][0])
        claves[k].add(i)
        nombres[k][mv["nombre"]] += 1

lineas = ["# Análisis de combos y técnicas de rush (%d personajes)" % N, "",
          "Por mecánica (categoría, comando PS2, condición, MAX): cuántos personajes la tienen y el bit del parámetro que "
          "mejor predice su presencia (palabra 0 = flags +0x10, 1 = flags2 +0x14, 2 = flags3 +0x18).", "",
          "| cat | comando | condición | MAX | personajes | mejor bit | aciertos | nombres |", "|---|---|---|---|---|---|---|---|"]
resultado = []
for k, quien in sorted(claves.items(), key=lambda kv: (kv[0][0], -len(kv[1]))):
    mejor = None
    for w in range(3):
        for b in range(32):
            tiene = {i for i, d in enumerate(datos) if d["flags"][w] >> b & 1}
            acierto = N - len(tiene ^ quien)
            if mejor is None or acierto > mejor[0]:
                mejor = (acierto, w, b)
    noms = ", ".join("%s (%d)" % kv for kv in nombres[k].most_common(4))
    todos = len(quien) == N
    bit = "todos" if todos else "w%d bit %d (0x%X)" % (mejor[1], mejor[2], 1 << mejor[2])
    resultado.append(dict(cat=k[0], cmd=k[1], cond=k[2], max=k[3] == "1", n=len(quien), bit=None if todos else [mejor[1], mejor[2]],
                          aciertos=N if todos else mejor[0], nombres=nombres[k].most_common(6)))
    lineas.append("| %d | %s | %s | %s | %d | %s | %d/%d | %s |" % (k[0], k[1], k[2], "MAX" if k[3] == "1" else "", len(quien), bit,
                                                                 N if todos else mejor[0], N, noms))

# remates del combo: comando □×n△ (categoría 1), código = byte +0x84 + (n % 5)
lineas += ["", "## Remates del combo (□ × n, △) contra la tabla +0x84 del parámetro", ""]
codigo_nombres = collections.defaultdict(collections.Counter)
for d in datos:
    for mv in d["movs"]:
        cmd = mv["comandos"].get("1") or mv["comandos"].get("D") or ""
        base = cmd.rstrip("♂")
        if mv["categoria_n"] == 1 and base.endswith("△") and set(base[:-1]) == {"□"}:
            n = len(base) - 1
            codigo_nombres[(n, d["fin"][n % 5])][mv["nombre"]] += 1
            codigo_nombres[("todos", d["fin"][n % 5])][mv["nombre"]] += 1
lineas += ["| código | nombres (veces) |", "|---|---|"]
for (n, cod), cnt in sorted(((k, v) for k, v in codigo_nombres.items() if k[0] == "todos"), key=lambda kv: kv[0][1]):
    lineas.append("| %d | %s |" % (cod, ", ".join("%s (%d)" % kv for kv in cnt.most_common(8))))
open(salida, "w", encoding="utf-8").write("\n".join(lineas) + "\n")
json.dump(dict(mecanicas=resultado, remates={str(k[1]): dict(v) for k, v in codigo_nombres.items() if k[0] == "todos"}),
          open(salida.replace(".md", ".json"), "w", encoding="utf-8"), ensure_ascii=False, indent=1)
print("mecanicas", len(resultado), "perfectas", sum(1 for r in resultado if r["aciertos"] == N))
