#!/usr/bin/env python3
"""Exporta las columnas de humo, los géiseres y la tormenta de los escenarios (la capa 0 de efectos del juego).

    python3 export_psp_humo.py <PZS3US1.AFS original> <carpeta assets>

Origen, en el paquete del escenario (archivo 0x171 + e): la entrada 19 ("MEF0": tres listas de registros de 0x30 bytes) y las banderas del bloque de parámetros
(StgDataA +0x74) que las encienden: 1, los géiseres (EftGeyser, src/battle/eft_b.c), y 2, el humo (EftSmoke, eft_g.c), con las texturas de la entrada 18 (la 1 es del géiser y la 2, del humo). La
tercera lista, la del vapor (4, EftSteam), no la enciende ningún escenario, así que en el juego no sale: tampoco aquí. La tormenta (EftStorm, eft_g.c), si hay
entrada 14, que son sus texturas: solo el 15.

Salida e<NN>_humo.bin: "HUMO", u32 géiseres, u32 humos, u32 tormenta, u32 dónde está el paquete BT3T de texturas, f32 luz x y z (del juego); géiser, 48 B: f32
x y z, ancho, alto, paso de la textura, aguante, subida, espera, y RGBA en bytes, 8 B 0; humo, 48 B: f32 x y z, rozamiento, tamaño, velocidad, vida, cada cuántos,
RGBA de fondo y RGBA de la luz en bytes, 8 B 0. Lo lee efectos/humo.rs. Escrito por Claude para mofazz.
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from export_psp_interfaz import entrada_comun, paquete  # noqa: E402

u32 = lambda d, o: struct.unpack_from("<I", d, o)[0]


def solo(t, n):
    """Las `n` primeras texturas de un paquete BT3T."""
    k = u32(t, 8)
    fin = min([len(t)] + [x for i in range(n, k) for x in struct.unpack_from("<2I", t, 24 + i * 16) if x])
    b = bytearray(t[:16 + n * 16] + t[16 + k * 16:fin])
    struct.pack_into("<I", b, 8, n)
    for i in range(n):
        for o in (24 + i * 16, 28 + i * 16):
            if u32(b, o):
                struct.pack_into("<I", b, o, u32(b, o) - (k - n) * 16)
    return bytes(b)


def humo(d):
    p, m = entrada_comun(d, 2), entrada_comun(d, 19)
    banderas = u32(p, u32(p, 0x74))
    # el archivo trae y y z cambiadas de signo (BtlStage_BindData y la carga de "MEF0")
    luz = struct.unpack_from("<3f", p, u32(p, 0x1C) + 16)
    g = h = b""
    ng = nh = 0
    if m[:4] == b"MEF0":
        # u32 magia, u32 0, y tres veces (cuántos, dónde)
        (na, oa), (nb, ob) = struct.unpack_from("<2I", m, 8), struct.unpack_from("<2I", m, 16)
        if banderas & 1:
            for i in range(na):
                r = struct.unpack_from("<6f3H4B", m, oa + i * 48)
                g += struct.pack("<9f4B8x", r[0], -r[1], -r[2], *r[3:9], *r[9:])
            ng = na
        if banderas & 2:
            for i in range(nb):
                r = struct.unpack_from("<6f2H8B", m, ob + i * 48)
                h += struct.pack("<8f8B8x", r[0], -r[1], -r[2], *r[3:8], *r[8:])
            nh = nb
    t = entrada_comun(d, 14)
    tormenta = len(t) >= 16
    if not (ng or nh or tormenta):
        return None
    tex = paquete(t) if tormenta else solo(paquete(entrada_comun(d, 18)), 3)
    cab = struct.pack("<4s4I3f", b"HUMO", ng, nh, tormenta, 32 + len(g) + len(h), luz[0], -luz[1], -luz[2])
    return cab + g + h + tex


def main():
    afs, sal = sys.argv[1:3]
    for e in range(35):
        b = humo(read_id(afs, 0x171 + e))
        if b is not None:
            with open(os.path.join(sal, "e%02d_humo.bin" % e), "wb") as f:
                f.write(b)
            print("e%02d_humo.bin: %d bytes, %d géiseres, %d humos%s" % (e, len(b), u32(b, 4), u32(b, 8), ", tormenta" if u32(b, 12) else ""))


if __name__ == "__main__":
    main()
