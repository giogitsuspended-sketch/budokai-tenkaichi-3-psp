#!/usr/bin/env python3
"""Extrae el archivo de técnicas (0x590 + chara*10 + 9) de un personaje.

    python3 extract_tecnicas.py <PZS3US1.AFS original> <indice> <carpeta salida> <nombre>

Estructura (src/battle/bobj_a.c BtlObj_BindTables, entradas base 1): el archivo es un contenedor de 6 miembros;
los miembros 0..4 son las ranuras de técnica (0, 1 = habilidades Blast 1; 2, 3 = Blast 2; 4 = Ultimate,
`mdl->unk84[0..4]`) y el miembro 5 un bloque común (`mdl->unk40`). Cada uno es a su vez un contenedor con texturas
de efectos, parámetros de efecto, cámaras y datos sin identificar todavía.
Salida: arbol recorrido hasta 3 niveles; cada archivo de texturas se decodifica (texturas de 4 y 8 bits a PNG); todo
lo demás se guarda en crudo (.bin). indice_tecnicas_<nombre>.md / .json describen cada hoja.
Usar el AFS original: en el del disco PSP este archivo tiene las texturas reducidas.
"""
import json, os, struct, sys

import numpy as np
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
import bt3tex  # noqa: E402
from extract_model import members  # noqa: E402

u32 = lambda d, o: struct.unpack_from("<I", d, o)[0]
RANURAS = ["habilidad_0 (Blast 1)", "habilidad_1 (Blast 1)", "tecnica_2 (Blast 2)", "tecnica_3 (Blast 2)",
           "ultimate_4", "comun_5"]


def es_contenedor(d):
    if len(d) < 8:
        return False
    n = u32(d, 0)
    if not (1 <= n <= 4096) or 4 + 4 * n > len(d):
        return False
    offs = [u32(d, 4 + 4 * i) for i in range(n)]
    nz = [o for o in offs if o]
    return bool(nz) and min(nz) >= 4 + 4 * n and max(nz) < len(d) and all(o % 16 == 0 for o in nz) and nz == sorted(nz)


def es_texfile(d):
    if len(d) < 16:
        return False
    cnt, tb = u32(d, 0), u32(d, 4) * 4
    if not (0 < cnt < 256 and 8 <= tb and tb + cnt * 64 <= len(d)):
        return False
    try:
        for i in range(cnt):
            if u32(d, tb + i * 64) * 4 >= len(d):
                return False
        return True
    except Exception:  # noqa: BLE001
        return False


def main():
    afs, chara, out, nombre = sys.argv[1], int(sys.argv[2], 0), sys.argv[3], sys.argv[4]
    fid = 0x590 + chara * 10 + 9
    d = read_id(afs, fid)
    os.makedirs(out, exist_ok=True)
    hojas = []
    stats = dict(texturas=0, texturas_no=0, crudos=0)

    def walk(blob, ruta, prof):
        if es_texfile(blob):
            n = u32(blob, 0)
            pngs = []
            for i in range(n):
                r = None
                try:
                    r = bt3tex.texture(blob, i)
                except Exception:  # noqa: BLE001
                    r = None
                if r is None:
                    stats["texturas_no"] += 1
                    continue
                fn = "%s_t%02d.png" % (ruta, i)
                Image.fromarray(r["rgba"].astype(np.uint8), "RGBA").save(os.path.join(out, fn))
                pngs.append(dict(png=fn, w=r["w"], h=r["h"], psm=r["psm"]))
                stats["texturas"] += 1
            with open(os.path.join(out, ruta + ".bin"), "wb") as f:
                f.write(blob)
            hojas.append(dict(ruta=ruta, tipo="texturas", bytes=len(blob), entradas=n, png=pngs))
            return
        if prof < 3 and es_contenedor(blob):
            for i, m in enumerate(members(blob)):
                if m:
                    walk(m, "%s_%02d" % (ruta, i), prof + 1)
            return
        with open(os.path.join(out, ruta + ".bin"), "wb") as f:
            f.write(blob)
        stats["crudos"] += 1
        tipo = "texto/etiqueta" if blob[:4].isalnum() else "datos (sin identificar)"
        hojas.append(dict(ruta=ruta, tipo=tipo, bytes=len(blob), inicio=blob[:16].hex()))

    ms = members(d)
    for i, m in enumerate(ms):
        walk(m, "r%d" % i, 1)
    idx = dict(archivo="0x%X" % fid, personaje=chara, nombre=nombre, ranuras=RANURAS[:len(ms)], hojas=hojas, totales=stats)
    with open(os.path.join(out, "indice_tecnicas_%s.json" % nombre), "w") as f:
        json.dump(idx, f, indent=1)
    md = ["# Tecnicas de %s (archivo 0x%X)" % (nombre, fid), "",
          "Ranuras: " + ", ".join("r%d = %s" % (i, r) for i, r in enumerate(RANURAS[:len(ms)])), "",
          "Texturas decodificadas: %d (no decodificables: %d, formato sin soporte); archivos en crudo: %d." % (
              stats["texturas"], stats["texturas_no"], stats["crudos"]), "",
          "| ruta | tipo | bytes | detalle |", "|---|---|---|---|"]
    for h in hojas:
        det = ("%d texturas: " % len(h["png"]) + ", ".join("%dx%d" % (p["w"], p["h"]) for p in h["png"])) if h["tipo"] == "texturas" else h["inicio"]
        md.append("| %s | %s | %d | %s |" % (h["ruta"], h["tipo"], h["bytes"], det))
    with open(os.path.join(out, "indice_tecnicas_%s.md" % nombre), "w", encoding="utf-8") as f:
        f.write("\n".join(md) + "\n")
    print(nombre, "tecnicas:", stats, "hojas", len(hojas))


if __name__ == "__main__":
    main()
