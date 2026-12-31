#!/usr/bin/env python3
"""Exporta lo que flota en algunos escenarios: el tiempo (EftWeather_Init, src/battle/eft_c.c) y las burbujas (EftBubble_Init, eft_b.c).

    python3 export_psp_aire.py <PZS3US1.AFS original> <carpeta assets>

Origen: el paquete del escenario (archivo 0x171 + e). El tiempo: la entrada 2 es el bloque de parámetros (StgDataA), con la cuenta y el
desplazamiento del registro StgWeatherRec (24 bytes, bit 0 de +0x10: encendido) en +0x60 y +0x64; sus texturas, la entrada 0xB. Las
burbujas: las texturas 5 a 8 de la entrada 0x12 (las cinco primeras son de los efectos del agua, export_psp_agua_fx.py); sin al menos
seis el juego no las pone, así que solo salen en el 22.

Salida e<NN>_aire.bin: "AIRE", u32 tipo (1 tiempo, 2 burbujas), u32 texturas, u32 0, el registro del tiempo tal cual (24 bytes), ceros
hasta 48 y las texturas como paquete BT3T (export_psp_interfaz.paquete). Lo lee efectos/aire.rs. Escrito por Claude para mofazz.
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from export_psp_interfaz import entrada_comun, paquete  # noqa: E402

u32 = lambda d, o: struct.unpack_from("<I", d, o)[0]


def recortar(d, n):
    """El paquete de texturas `d` sin las `n` primeras: cuenta y tabla (en palabras, 64 bytes por textura)."""
    return struct.pack("<II", u32(d, 0) - n, u32(d, 4) + 16 * n) + d[8:]


def aire(d):
    prm = entrada_comun(d, 2)
    if len(prm) >= 0x68 and u32(prm, 0x60) > 0:
        reg = prm[u32(prm, 0x64):u32(prm, 0x64) + 24]
        tex = entrada_comun(d, 0xB)
        if reg[16] & 1 and len(tex) >= 16:
            return b"AIRE" + struct.pack("<III", 1, u32(tex, 0), 0) + reg + b"\0" * 8 + paquete(tex)
    tex = entrada_comun(d, 0x12)
    if len(tex) >= 16 and u32(tex, 0) >= 6:
        return b"AIRE" + struct.pack("<III", 2, u32(tex, 0) - 5, 0) + b"\0" * 32 + paquete(recortar(tex, 5))
    return None


def main():
    afs, sal = sys.argv[1:3]
    for e in range(35):
        b = aire(read_id(afs, 0x171 + e))
        if b is not None:
            with open(os.path.join(sal, "e%02d_aire.bin" % e), "wb") as f:
                f.write(b)
            print("e%02d_aire.bin: %d bytes, tipo %d, %d texturas" % (e, len(b), b[4], b[8]))


if __name__ == "__main__":
    main()
