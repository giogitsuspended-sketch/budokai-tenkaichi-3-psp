#!/usr/bin/env python3
"""Inventario de los 10 archivos de un personaje (0x590 + chara*10 + n) y de sus transformaciones.

    python3 inventario_personaje.py <PZS3US1.AFS> <indice> [<indice> ...]

n = 0..3 trajes, 4..7 variantes (dañadas) de cada traje, 8 animaciones, 9 tecnicas. Un archivo de 64 bytes es un
hueco (el traje no existe). Tambien lista las transformaciones del parametro transTarget (miembro 0x11, +0x98).
"""
import struct, sys
from afs_list import toc
from extract_model import members

NOMBRES = ["traje1", "traje2", "traje3", "traje4", "danado1", "danado2", "danado3", "danado4", "anim", "tecnicas"]


def inventario(afs, chara, ents):
    out = []
    with open(afs, "rb") as f:
        for n in range(10):
            fid = 0x590 + chara * 10 + n
            off, size = ents[fid - 1]
            f.seek(off)
            head = f.read(16)
            existe = size > 64 and (n >= 8 or head[:4] == b"\xfc\x00\x00\x00")
            out.append(dict(n=n, nombre=NOMBRES[n], id=fid, size=size, existe=existe))
        f.seek(ents[0x590 + chara * 10 - 1][0])
        d = f.read(ents[0x590 + chara * 10 - 1][1])
    trans = []
    try:
        p = members(d)[0x11]
        trans = [t for t in p[0x98:0x9C] if t != 0xFF]
        costes = list(p[0x9C:0xA0])
    except Exception:  # noqa: BLE001
        costes = []
    return out, trans, costes


if __name__ == "__main__":
    afs = sys.argv[1]
    ents, _ = toc(afs)
    for c in sys.argv[2:]:
        c = int(c, 0)
        inv, trans, costes = inventario(afs, c, ents)
        print("personaje %d: " % c + " ".join("%s=%s" % (i["nombre"], "si" if i["existe"] else "-") for i in inv),
              "| transforma a", trans, "costes", costes[:len(trans)])
