#!/usr/bin/env python3
"""Exporta el resplandor del movimiento rápido (la estela que envuelve al luchador en el dash dragón) para el programa de
PSP (Logic/src/efectos/resplandor.rs).

    python3 export_psp_resplandor.py <PZS3US1.AFS original> <salida resplandor.bin>

Origen: archivo común 3 (EftGlowMgr_Init, battle/eft_q.c): entrada 9 = llamas (como las del aura: imagen 0 con las paletas 0..7
e imagen 8 con 8..13), 8 = textura de los cuadros pareja, 7 = configuración (EftPGlowCfg, include/battle/eft_p.h).

Salida: "BT3C" (export_psp_efectos.py) con las entradas 1 = llamas y 2 = pareja (BT3T) y 3 = configuración, tal cual.
"""
import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from export_psp_efectos import bt3c, entrada  # noqa: E402
from export_psp_interfaz import paquete  # noqa: E402

CFG = 0xA30  # hasta el final de colorTex


def main():
    if len(sys.argv) != 3:
        print(__doc__)
        sys.exit(2)
    c3 = read_id(sys.argv[1], 3)
    cfg = entrada(c3, 7)
    if len(cfg) < CFG:
        raise SystemExit("configuración de %d bytes" % len(cfg))
    b = bt3c([(b"", 0), (paquete(entrada(c3, 9)), 1), (paquete(entrada(c3, 8)), 1), (cfg[:CFG], 0)])
    os.makedirs(os.path.dirname(os.path.abspath(sys.argv[2])), exist_ok=True)
    with open(sys.argv[2], "wb") as f:
        f.write(b)
    print("%s: %d bytes" % (sys.argv[2], len(b)))


if __name__ == "__main__":
    main()
