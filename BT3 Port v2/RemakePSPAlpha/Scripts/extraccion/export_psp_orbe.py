#!/usr/bin/env python3
"""Estela del orbe de las técnicas de golpes (EftOrbTail, src/battle/eft_ab.c): `orbe_eft.bin`.

    python3 export_psp_orbe.py <PZS3US1.AFS original> <carpeta assets>

EftOrbTailMgr_Init (eft_aa.c) lee del archivo común 3: la entrada 0x259 (texturas de la estela: una imagen y una paleta
por grupo de color), la 0x25A (colores), la 0x25B (parámetros) y, para sus tres emisores de partículas, las texturas
0x25C y 0x25E (dos veces), las definiciones 0x25D, 0x25F y 0x260 y un bloque de colores por grupo, 0x261..0x267.
Salida: BT3C v1 con la numeración del archivo común 3, solo esas entradas, con las texturas en BT3T.
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from export_psp_efectos import bt3c, convertir, escribir  # noqa: E402

TEXTURAS = {0x259, 0x25C, 0x25E}


def main():
    afs, out = sys.argv[1], sys.argv[2]
    os.makedirs(out, exist_ok=True)
    escribir(os.path.join(out, "orbe_eft.bin"), bt3c(convertir(read_id(afs, 3), TEXTURAS, set(range(0x259, 0x268)))))


if __name__ == "__main__":
    main()
