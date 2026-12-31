#!/usr/bin/env python3
"""Exporta los rayos del cuerpo (los relámpagos del Super Saiyan 2 y otras formas) para el programa de PSP
(Logic/src/efectos/rayos_cuerpo.rs).

    python3 export_psp_rayos_cuerpo.py <PZS3US1.AFS original> <salida rayos_cuerpo.bin>

Origen: archivo común 3 (EftBoltMgr_Init, battle/eft_o.c): entrada 5 = textura del rayo, 6 = hoja 2 x 2 de los destellos,
4 = tabla EftBoltPair (8 pares de nodos: s32 nodo A, s32 nodo B, f32 largo, f32 avance, f32 su variación).

Salida: "BT3C" (export_psp_efectos.py) con las entradas 1 = rayo y 2 = destellos (BT3T) y 3 = tabla de pares, tal cual.
"""
import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from export_psp_efectos import bt3c, entrada  # noqa: E402
from export_psp_interfaz import paquete  # noqa: E402


def main():
    if len(sys.argv) != 3:
        print(__doc__)
        sys.exit(2)
    c3 = read_id(sys.argv[1], 3)
    pares = entrada(c3, 4)
    if len(pares) < 160:
        raise SystemExit("tabla de pares de %d bytes" % len(pares))
    b = bt3c([(b"", 0), (paquete(entrada(c3, 5)), 1), (paquete(entrada(c3, 6)), 1), (pares[:160], 0)])
    os.makedirs(os.path.dirname(os.path.abspath(sys.argv[2])), exist_ok=True)
    with open(sys.argv[2], "wb") as f:
        f.write(b)
    print("%s: %d bytes" % (sys.argv[2], len(b)))


if __name__ == "__main__":
    main()
