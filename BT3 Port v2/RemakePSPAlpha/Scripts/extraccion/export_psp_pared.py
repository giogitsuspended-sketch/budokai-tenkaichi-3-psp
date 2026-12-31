#!/usr/bin/env python3
"""Exporta la pared de mosaico del límite del escenario (EftBound, src/battle/eft_g.c) para el programa de PSP.

    python3 export_psp_pared.py <PZS3US1.AFS original> <carpeta salida> [escenario ...]   (por omisión: 0)

El juego la carga en EftBoundMgr_Init (eft_g.c:1430) del paquete del escenario (BtlScene_GetStageData =
archivo 0x171 + escenario, battle_load.c:246; BtlScene_GetPackEntry: entrada k = palabra k de la cabecera redondeada
a 4, hasta la palabra k + 1):
- entrada 21: paquete de texturas (EftTexSet_Load32); se usa la imagen 0.
- entrada 22: color, 4 x f32 (0..255; 128 = 1 en el GS).
- entrada 23: EftBoundParam (include/battle/eft_g.h:215), 14 x f32 + s32 otZ.
Los escenarios 4 y 27 no tienen estas entradas (no se escribe archivo).

Salida e<NN>_pared.bin (little endian):
  +0   "PARD", u32 versión (1), u32 0, u32 0
  +16  EftBoundParam tal cual (60 bytes): range, height, unk8, radiusAdd, unk10, alpha, fadeDist, arc, texArc,
       texHeight, unk28, scrollS, scrollT, phaseRate, otZ (unidades del juego: 10 = 1 m)
  +76  4 bytes a cero
  +80  color tal cual (16 bytes)
  +96  la entrada 21 como paquete BT3T (export_psp_interfaz.paquete; formato en ese archivo)
El extractor de Windows (BT3Extractor.cs, ExportarPared) escribe los mismos bytes.
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from export_psp_interfaz import paquete, entrada_comun  # noqa: E402

u32 = lambda d, o: struct.unpack_from("<I", d, o)[0]


def pared(d):
    """Bytes de e<NN>_pared.bin del paquete del escenario `d`, o None si no tiene pared."""
    if len(d) < 4 * 24:
        return None
    tex, color, prm = entrada_comun(d, 21), entrada_comun(d, 22), entrada_comun(d, 23)
    if len(tex) < 16 or len(color) < 16 or len(prm) < 60 or u32(tex, 0) == 0:
        return None
    return b"PARD" + struct.pack("<III", 1, 0, 0) + prm[:60] + b"\0" * 4 + color[:16] + paquete(tex)


def main():
    afs, salida = sys.argv[1], sys.argv[2]
    escenarios = [int(x) for x in sys.argv[3:]] or [0]
    os.makedirs(salida, exist_ok=True)
    for esc in escenarios:
        b = pared(read_id(afs, 0x171 + esc))
        if b is None:
            print("e%02d: sin pared" % esc)
            continue
        with open(os.path.join(salida, "e%02d_pared.bin" % esc), "wb") as f:
            f.write(b)
        print("e%02d_pared.bin: %d bytes" % (esc, len(b)))


if __name__ == "__main__":
    main()
