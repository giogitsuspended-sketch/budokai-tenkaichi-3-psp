#!/usr/bin/env python3
"""Exporta el conjunto de emisores del aura de carga de un personaje para el programa de PSP.

    python3 export_psp_carga.py <PZS3US1.AFS original> <indice> <salida c<indice>_carga.bin>

Origen (EftChargeMgr_Init, src/battle/eft_r.c): el paquete de efectos del personaje es la entrada 6 (base 1) del
archivo de técnicas 0x590 + pers * 10 + 9 (BtlObj_BindTables: mdl->unk40 = BObjFile_GetEntry(file[2], 6), que
BtlScene_GetCharPackEntry lee como obj +0x58); su entrada 2 es un paquete cuyo índice 1 es la cabecera del conjunto
(EftSetHead + grupos + emisores) y las siguientes, en el orden de EftEmit_LoadSet (src/battle/eft_h.c), los
recursos de cada grupo (paquetes de texturas) y las definiciones de cada emisor (a, y b salvo en los tipos 2 y 14).

Formato "BT3C" (little endian): cabecera 16 bytes "BT3C", u32 versión (1), u32 entradas (las del paquete del juego,
misma numeración), u32 0; tabla de entradas de 16 bytes {u32 desplazamiento, u32 tamaño, u32 tipo, u32 0}, tipo 0 =
bytes del juego tal cual, 1 = paquete de texturas convertido a "BT3T" (export_psp_interfaz.paquete); datos alineados
a 16. La entrada 0 (la cuenta) va vacía.
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from extract_model import members  # noqa: E402
from export_psp_interfaz import paquete  # noqa: E402

u32 = lambda d, o: struct.unpack_from("<I", d, o)[0]


def entrada(b, i):
    return b[u32(b, 4 * i) >> 2 << 2:u32(b, 4 * (i + 1)) >> 2 << 2]


def recursos(sub):
    """Índices de las entradas que son paquetes de texturas (los recursos de los grupos de tipo != 0)."""
    h = entrada(sub, 1)
    res, nxt = set(), 2
    for g in range(h[4]):
        kind, nparts, nres = h[0x40 + g * 0x20], h[0x41 + g * 0x20], h[0x42 + g * 0x20]
        if kind == 0:
            continue
        res.update(range(nxt, nxt + nres))
        nxt += nres + nparts * (1 if kind in (2, 14) else 2)
    return res


def exportar(afs, chara):
    return conjunto(members(read_id(afs, 0x590 + chara * 10 + 9))[5], 2)


def conjunto(efectos, cual):
    """La entrada `cual` del paquete de efectos de un personaje, como BT3C."""
    sub = entrada(efectos, cual)
    n = u32(sub, 0)
    res = recursos(sub)
    tabla, datos = [], bytearray()
    base = 16 + n * 16
    for i in range(n):
        if i == 0:
            tabla.append((0, 0, 0))
            continue
        b, tipo = entrada(sub, i), 0
        if i in res:
            b, tipo = paquete(b), 1
        tabla.append((base + len(datos), len(b), tipo))
        datos += b + b"\0" * (-len(b) % 16)
    return (b"BT3C" + struct.pack("<III", 1, n, 0) + b"".join(struct.pack("<IIII", o, l, t, 0) for o, l, t in tabla)
            + bytes(datos))


def main():
    afs, chara, out = sys.argv[1], int(sys.argv[2], 0), sys.argv[3]
    b = exportar(afs, chara)
    os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
    with open(out, "wb") as f:
        f.write(b)
    print("%s: %d bytes" % (out, len(b)))


if __name__ == "__main__":
    main()
