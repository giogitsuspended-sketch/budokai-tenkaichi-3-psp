#!/usr/bin/env python3
"""Exporta la tabla de voces de combate para el programa de PSP (Logic/src/animacion/cara.rs: espera entre dos quejas).

    python3 export_psp_voces.py <PZS3US1.AFS original> <salida voces.bin>

Origen: archivo 2 del AFS (común 2), tabla de la palabra 6 de su cabecera (gBtlChars->voiceTbl, la que lee
BtlChar_GetVoiceEntry, src/battle/btl_char_get.c): 57 entradas {s16 primera línea, s16 líneas, f32 espera en segundos},
una por tipo de voz. Salida: 'BT3V', u32 versión = 1 y las 57 entradas tal cual.
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402

N = 57

if __name__ == "__main__":
    if len(sys.argv) != 3:
        print(__doc__)
        sys.exit(2)
    c2 = read_id(sys.argv[1], 2)
    base = struct.unpack_from("<I", c2, 4 * 6)[0]
    b = c2[base:base + N * 8]
    for i in range(N):
        _primera, lineas, espera = struct.unpack_from("<hhf", b, i * 8)
        if not (1 <= lineas <= 16 and 0.0 <= espera <= 60.0):
            raise SystemExit("la entrada %d no parece de la tabla de voces" % i)
    os.makedirs(os.path.dirname(os.path.abspath(sys.argv[2])), exist_ok=True)
    with open(sys.argv[2], "wb") as f:
        f.write(b"BT3V" + struct.pack("<I", 1) + b)
    print("%s: %d bytes" % (sys.argv[2], 8 + len(b)))
