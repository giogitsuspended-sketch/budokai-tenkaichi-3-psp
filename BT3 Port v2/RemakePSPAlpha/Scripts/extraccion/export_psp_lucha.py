#!/usr/bin/env python3
"""Chispa del choque de rayos (EftClashSpark, src/battle/eft_r.c): `lucha_eft.bin`.

    python3 export_psp_lucha.py <PZS3US1.AFS original> <carpeta assets>

EftClashSparkMgr_Init carga un solo conjunto de emisores, el de la cabecera 0x268 del archivo común 3
(EftEmit_LoadSet con common = 1), y EftStruggle (el choque de dos técnicas de frente) lo pone en el punto donde se
tocan los dos rayos. Salida: BT3C v1 con la numeración del archivo común 3, solo ese conjunto y sus recursos (como
`tr_eft.bin`, export_psp_efectos.exportar_transformacion); lo lee combate/lucha.rs. Escrito por Claude a petición
del usuario (Docs/port/CAMBIOS.md).
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from export_psp_efectos import bt3c, convertir, escribir, recorrer  # noqa: E402

CABECERA = 0x268


def exportar_lucha(afs):
    c3 = read_id(afs, 3)
    grupos, res, ultima = recorrer(c3, CABECERA)
    print("conjunto 0x%X: grupos (tipo, emisores, recursos) %s" % (CABECERA, grupos))
    return bt3c(convertir(c3, res, set(range(CABECERA, ultima + 1))))


def main():
    afs, out = sys.argv[1], sys.argv[2]
    os.makedirs(out, exist_ok=True)
    escribir(os.path.join(out, "lucha_eft.bin"), exportar_lucha(afs))


if __name__ == "__main__":
    main()
