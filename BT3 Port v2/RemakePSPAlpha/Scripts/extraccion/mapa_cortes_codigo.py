#!/usr/bin/env python3
"""Qué función del código pide cada corte de cámara (ChrCam_RequestCut / BtlSuper_RequestCut) y con qué índice.
    python3 mapa_cortes_codigo.py <Source/repo/src/battle> <salida.json>"""
import glob, json, os, re, sys

src, out = sys.argv[1], sys.argv[2]
res = []
fun_re = re.compile(r"^(?:static\s+)?(?:s32|void|f32|u32)\s+(\w+)\s*\(")
for fn in sorted(glob.glob(os.path.join(src, "*.c"))):
    actual = None
    comentario = []
    for n, line in enumerate(open(fn, encoding="utf-8", errors="replace"), 1):
        m = fun_re.match(line)
        if m:
            actual = m.group(1)
        if "RequestCut(chr" in line or "RequestCut(chr0" in line:
            if "extern" in line or "#define" in line or line.strip().startswith(("*", "/*")):
                continue
            mm = re.search(r"RequestCut\((?:chr0?),\s*([^,]+),\s*(.+)\);", line)
            if not mm:
                continue
            res.append(dict(fichero=os.path.basename(fn), linea=n, funcion=actual, tabla=mm.group(1).strip(),
                            indice=mm.group(2).strip(), llamada=line.strip()))
json.dump(res, open(out, "w", encoding="utf-8"), indent=1, ensure_ascii=False)
for r in res:
    print("%-16s %5d %-34s tabla %-4s indice %s" % (r["fichero"], r["linea"], r["funcion"], r["tabla"], r["indice"]))
