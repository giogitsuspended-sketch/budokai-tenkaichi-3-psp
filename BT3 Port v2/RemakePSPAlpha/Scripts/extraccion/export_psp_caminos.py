#!/usr/bin/env python3
"""Exporta los caminos de los escenarios para el choque de golpes seguidos (0xFC).

    python3 export_psp_caminos.py <PZS3US1.AFS original> <salida escenarios_caminos.bin>

Origen: la tabla "EVPp" del archivo del escenario (0x171 + e), en la palabra 24 de su cabecera (BtlStage_BindPaths,
src/battle/stg_a_b.c:561): caminos de {fin, puntos, primero} con puntos de 0x30 bytes. El punto 0 de cada camino es la
cámara (BtlClash_SetPathCut, btl_char_flag_clash.c:207: posición y, en +0x10, cabeceo y rumbo) y los demás, donde aparece
la pareja (BtlChar_PlaceOnPath). El camino 0 no se usa en los choques.

"CAMI" (little endian): u32 versión (1), u32 escenarios (36), u32 0; por escenario u32 desplazamiento (0, sin caminos) y u32
caminos; cada camino, u32 primero, u32 fin y `fin` puntos de {f32 x, y, z, cabeceo, rumbo}, tal cual del juego:
port = (x, -y, -z) x 0.1. Escrito por Claude para mofazz.
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402

ESCENARIOS = 36


def caminos(d):
    t = struct.unpack_from("<I", d, 0x60)[0] // 4 * 4
    if d[t:t + 4] != b"EVPp":
        return None
    n, lista = struct.unpack_from("<II", d, t + 8)
    sal = b""
    for i in range(n):
        fin, puntos, primero = struct.unpack_from("<III", d, t + lista + 16 * i)
        sal += struct.pack("<II", primero, fin)
        for k in range(fin):
            x, y, z, _, rx, ry = struct.unpack_from("<6f", d, t + puntos + 0x30 * k)
            sal += struct.pack("<5f", x, y, z, rx, ry)
    return n, sal


def main():
    afs, out = sys.argv[1:3]
    tabla, datos = b"", b""
    for e in range(ESCENARIOS):
        r = caminos(read_id(afs, 0x171 + e))
        if r is None:
            tabla += struct.pack("<II", 0, 0)
            print("escenario %d: sin caminos" % e)
            continue
        tabla += struct.pack("<II", 16 + 8 * ESCENARIOS + len(datos), r[0])
        datos += r[1]
    b = b"CAMI" + struct.pack("<III", 1, ESCENARIOS, 0) + tabla + datos
    with open(out, "wb") as f:
        f.write(b)
    print("%s: %d bytes, caminos por escenario %s" % (out, len(b), [struct.unpack_from("<I", tabla, 8 * i + 4)[0]
                                                                       for i in range(ESCENARIOS)]))


if __name__ == "__main__":
    main()
