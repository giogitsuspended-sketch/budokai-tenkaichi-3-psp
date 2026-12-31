#!/usr/bin/env python3
"""Exporta la clase de partes del modelo de cada personaje para el programa de PSP. Escrito por Claude (_45 + armas).

    python3 export_psp_clase_modelo.py <PZS3US1.AFS original> <salida clases_modelo.bin>

Origen: la palabra +0x0C (flags) de la cabecera "pmdl" del modelo (miembro 2 del archivo 0x590 + chara * 10, traje 0;
es la misma en todos los trajes). De ella solo los bits BOBJ_MODEL_PARTS_A / B / C (0x10000 / 0x20000 / 0x40000,
include/battle/bobj_b.h), con los que BtlObj_IsNodeShown (src/battle/bobj_a.c:2683) decide qué nodos del modelo se
ven según las partes encendidas del objeto (arma en la mano, manos cambiadas...). Sin ninguno de los tres, el juego usa
la regla general (nodos 0x40..0x43, 0x6F, 0x76), que no necesita datos.

Formato (little endian): 'CLMD', u32 versión 1, u32 personajes (170), u32 0; después un u32 por personaje (chara 0..169)
con flags & 0x70000 (0 si el personaje no tiene modelo).
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from extract_model import members  # noqa: E402

PERSONAJES = 170
PARTES = 0x70000


def clases(afs):
    out = []
    for c in range(PERSONAJES):
        d = read_id(afs, 0x590 + c * 10)
        f = 0
        if len(d) > 64:
            ms = members(d)
            if len(ms) > 2 and len(ms[2]) >= 16 and ms[2][:4] == b"pmdl":
                f = struct.unpack_from("<I", ms[2], 0x0C)[0] & PARTES
        out.append(f)
    return out


def paquete(cl):
    return struct.pack("<4sIII", b"CLMD", 1, len(cl), 0) + struct.pack("<%dI" % len(cl), *cl)


if __name__ == "__main__":
    afs, out = sys.argv[1], sys.argv[2]
    cl = clases(afs)
    blob = paquete(cl)
    os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
    open(out, "wb").write(blob)
    print("%s: %d bytes, %d personajes con clase de partes" % (out, len(blob), sum(1 for x in cl if x)))
