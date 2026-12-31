#!/usr/bin/env python3
"""Qué funciones del código (acciones del luchador) levantan cada bandera que lee la cámara.
    python3 mapa_flags_camara.py <Source/repo/src/battle> <salida.json>"""
import collections, glob, json, os, re, sys

FLAGS = {0xB8: "camara fija (con 0xDC)", 0xC9: "libre: el stick x gira el yaw de la camara",
         0xCA: "libre: el yaw sigue el rumbo del luchador", 0xCC: "congelar la pose de la camara",
         0xCD: "sin suavizado este fotograma (salto de camara)", 0xCE: "sin suavizado el siguiente fotograma",
         0xCF: "seguimiento 0.3", 0xD0: "seguimiento 0.25", 0xD1: "seguimiento 0.2",
         0xD2: "no tocar el lado (side) de la camara", 0xD3: "esta camara ocupa toda la pantalla",
         0xD5: "lado fijo (side al limite)", 0xD6: "lock-on: inclinacion hasta 0.99*pi",
         0xD7: "animacion de camara 0 (CMAn 36)", 0xD8: "animacion de camara 1 (CMAn 37)",
         0xD9: "animacion de camara 2 (CMAn 38)", 0xDA: "parar la animacion de camara", 0xDC: "camara fija"}
src, out = sys.argv[1], sys.argv[2]
fun_re = re.compile(r"^(?:static\s+)?(?:s32|void|f32|u32)\s+(\w+)\s*\(")
set_re = re.compile(r"BtlChar_Set(?:Held)?Flag\w*\((?:chr\w*|\w+),\s*(0x[0-9A-Fa-f]+)\)")
uso = collections.defaultdict(set)
for fn in sorted(glob.glob(os.path.join(src, "*.c"))):
    if "cam" in os.path.basename(fn):
        continue
    actual = None
    for line in open(fn, encoding="utf-8", errors="replace"):
        m = fun_re.match(line)
        if m:
            actual = m.group(1)
        for mm in set_re.finditer(line):
            v = int(mm.group(1), 16)
            if v in FLAGS:
                uso[v].add("%s:%s" % (os.path.basename(fn), actual))
res = {"0x%X" % k: dict(significado=FLAGS[k], quien=sorted(uso.get(k, []))) for k in sorted(FLAGS)}
json.dump(res, open(out, "w", encoding="utf-8"), indent=1, ensure_ascii=False)
for k, v in res.items():
    print(k, v["significado"], "->", len(v["quien"]), ", ".join(q.split(":")[1] for q in v["quien"][:8]))
