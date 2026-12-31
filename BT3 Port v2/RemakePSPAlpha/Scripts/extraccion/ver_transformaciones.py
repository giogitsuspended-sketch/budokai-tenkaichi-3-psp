#!/usr/bin/env python3
"""Transformaciones de un personaje desde BT3Assets/psp/assets/c<pers>_param.bin (parámetros +0x98..+0xAB):
destino, coste en stocks de blast y secuencia (0 -> acción 0xEC, 1 0xED, 2 0xEE, 3 0xEF, 4 0xF0;
BtlAct_QueueTransform, btl_act_j.c).

    python3 ver_transformaciones.py <c<pers>_param.bin> ...
"""
import sys

ACC = {0: "0xEC", 1: "0xED", 2: "0xEE", 3: "0xEF", 4: "0xF0"}
for ruta in sys.argv[1:]:
    b = open(ruta, "rb").read()
    print(ruta.rsplit("/", 1)[-1])
    for s in range(4):
        dest = b[0x98 + s]
        if dest == 0xFF:
            continue
        seq, kind, a8 = b[0xA0 + s], b[0xA4 + s], b[0xA8 + s]
        print("  ranura %d: destino %d, coste %d stocks, secuencia %d (accion %s), tipo %d, +0xA8 %d"
              % (s, dest, b[0x9C + s], seq, ACC.get(seq, "0xEC"), kind, a8))
