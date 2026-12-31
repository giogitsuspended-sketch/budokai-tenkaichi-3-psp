#!/usr/bin/env python3
"""Trazos de las técnicas (EftStreak, src/battle/eft_t_b.c): `trazos_eft.bin`.

    python3 export_psp_trazos.py <PZS3US1.AFS original> <carpeta assets>

EftStreakMgr_Init lee del archivo común 3 (BtlScene_GetCommonEntry): la entrada 0x24D (juego de texturas,
EftTexSet_Load8), la 0x24E (un color RGBA en float por índice de color) y las 0x24F..0x258 (EftStreakDef de los 10
tipos de campo de trazos). Salida: BT3C v1 con la numeración del archivo común 3, solo esas entradas; la 0x24D
pasada a BT3T (como los recursos de comun_eft.bin, export_psp_efectos.convertir). Escrito por Claude a petición del
usuario (Docs/port/CAMBIOS.md, sección de los trazos y los anillos).
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from export_psp_efectos import bt3c, convertir, escribir  # noqa: E402

TEXTURAS = 0x24D
COLORES = 0x24E
TIPOS = range(0x24F, 0x259)


def exportar_trazos(afs):
    c3 = read_id(afs, 3)
    usar = {TEXTURAS, COLORES, *TIPOS}
    return bt3c(convertir(c3, {TEXTURAS}, usar))


def main():
    afs, out = sys.argv[1], sys.argv[2]
    os.makedirs(out, exist_ok=True)
    escribir(os.path.join(out, "trazos_eft.bin"), exportar_trazos(afs))


if __name__ == "__main__":
    main()
