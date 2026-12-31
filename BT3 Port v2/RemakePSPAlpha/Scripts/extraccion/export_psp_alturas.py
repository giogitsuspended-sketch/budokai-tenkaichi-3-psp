#!/usr/bin/env python3
"""Exporta el tamaño del cuerpo de cada modelo para el programa de PSP (assets/alturas.bin). Escrito por Claude.

    python3 export_psp_alturas.py <PZS3US1.AFS original> <salida alturas.bin>

Origen: los floats +0x18 de la cabecera "pmdl" (miembro 2 del archivo 0x590 + chara * 10 + modelo), que
BtlObjBody_Init copia a BtlObj + 0xFF4 (include/battle/btl_capi_a.h): es lo que devuelve BtlCharApi_GetHeight
(src/battle/btl_capi_a.c:87) y con lo que el juego mide la distancia de cerca (BtlChar_GetSpacing), el centro del
cuerpo, los agarres, etc. No es la altura de la malla (Goku Early: 20.653 contra 19.336 de sus vértices).

Formato (little endian): 'ALTU', u32 versión 1, u32 personajes (170), u32 modelos por personaje (8); después un f32
por personaje y modelo (unidades del juego; 0 si ese modelo no existe).
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from extract_model import members  # noqa: E402

PERSONAJES, MODELOS = 170, 8


def alturas(afs):
    out = []
    for c in range(PERSONAJES):
        for n in range(MODELOS):
            d = read_id(afs, 0x590 + c * 10 + n)
            h = 0.0
            if len(d) > 64:
                ms = members(d)
                if len(ms) > 2 and len(ms[2]) >= 0x28 and ms[2][:4] == b"pmdl":
                    h = struct.unpack_from("<f", ms[2], 0x18)[0]
            out.append(h if 0.0 < h < 1000.0 else 0.0)
    return out


if __name__ == "__main__":
    afs, out = sys.argv[1], sys.argv[2]
    al = alturas(afs)
    os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
    blob = struct.pack("<4sIII", b"ALTU", 1, PERSONAJES, MODELOS) + struct.pack("<%df" % len(al), *al)
    open(out, "wb").write(blob)
    print("%s: %d bytes, %d modelos con altura" % (out, len(blob), sum(1 for x in al if x)))
