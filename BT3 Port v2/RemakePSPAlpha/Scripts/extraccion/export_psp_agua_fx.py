#!/usr/bin/env python3
"""Exporta las texturas de los efectos del agua (EftWater_Init, src/battle/eft_e.c:893) de los escenarios que la tienen.

    python3 export_psp_agua_fx.py <PZS3US1.AFS original> <carpeta assets>

Origen: la entrada 0x12 del paquete del escenario (archivo 0x171 + e): cinco texturas (el paquete del 22 trae más, que son de otros
efectos). Salida e<NN>_agua.bin: esas cinco como paquete BT3T (export_psp_interfaz.paquete). Escrito por Claude para mofazz.
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from export_psp_interfaz import entrada_comun, paquete  # noqa: E402

# los de combate/agua.rs (StgEnv, flag 2)
CON_AGUA = (2, 10, 11, 12, 14, 22, 33)


def main():
    afs, sal = sys.argv[1:3]
    for e in CON_AGUA:
        d = bytearray(entrada_comun(read_id(afs, 0x171 + e), 0x12))
        if len(d) < 16 or struct.unpack_from("<I", d)[0] < 5:
            print("e%02d: sin texturas del agua" % e)
            continue
        struct.pack_into("<I", d, 0, 5)
        b = paquete(bytes(d))
        with open(os.path.join(sal, "e%02d_agua.bin" % e), "wb") as f:
            f.write(b)
        print("e%02d_agua.bin: %d bytes" % (e, len(b)))


if __name__ == "__main__":
    main()
