#!/usr/bin/env python3
"""Exporta las pistas de labios del segundo idioma de voces, para el programa de PSP (Logic/src/graficos/modelo.rs).

    python3 export_psp_labios.py <PZS3US1.AFS original> <salida labios.bin>

Origen: archivo de modelo 0x590 + c*10 de cada personaje. BtlObj_BindTables (src/battle/bobj_a.c:2337) liga la pista de
la línea n con la entrada 0x35 + n, o con la 0x35 + 0x64 + n si gSaveData->flags & 1 (segundo idioma de voces, el de la
partida con la que se compara el port). Las del primero van en c<N>_n<T>_boca.bin (export_psp_boca.py); aquí, las del
segundo. Solo las frases de las técnicas, 0x53..0x5C. En el disco original son iguales en todos los trajes; en uno modificado
pueden no serlo, y como la voz es una por personaje, valen las del primer traje que hay.

Salida (little endian): 'BT3L', u32 versión = 1, u32 personajes, u32 bytes por personaje = 384; y por personaje:
  0x00 10 x u8 claves de cada frase (0 = sin pista), 6 bytes a 0
  0x10 las claves seguidas, {u16 fotograma, u16 1 = habla}, y ceros hasta 384
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import toc  # noqa: E402
from export_psp_charlas import entrada  # noqa: E402

PERSONAJES, TAM, SEGUNDO = 161, 384, 0x64


def pistas(d):
    r = []
    for frase in range(0x53, 0x5D):
        x = entrada(d, 0x35 + SEGUNDO + frase)
        n = struct.unpack_from("<I", x, 8)[0] if x[:4] == b"LIPS" else 0
        r.append(bytes(x[0x10:0x10 + n * 4]) if 1 < n <= (len(x) - 16) // 4 else b"")
    return r


def main():
    if len(sys.argv) != 3:
        print(__doc__)
        sys.exit(2)
    ents = toc(sys.argv[1])[0]
    sal, con = bytearray(struct.pack("<4s3I", b"BT3L", 1, PERSONAJES, TAM)), 0
    with open(sys.argv[1], "rb") as f:
        for c in range(PERSONAJES):
            p = None
            for t in range(8):
                off, tam = ents[0x590 + c * 10 + t - 1]
                if tam <= 64:
                    continue
                f.seek(off)
                q = pistas(f.read(tam))
                if p is not None and p != q:
                    print("aviso: personaje %d: las pistas del traje %d son distintas" % (c, t))
                p = q if p is None else p
            p = p or [b""] * 10
            reg = bytes(len(x) // 4 for x in p) + b"\0" * 6 + b"".join(p)
            if len(reg) > TAM:
                raise SystemExit("personaje %d: %d bytes, no caben en %d" % (c, len(reg), TAM))
            con += any(p)
            sal += reg + b"\0" * (TAM - len(reg))
    os.makedirs(os.path.dirname(os.path.abspath(sys.argv[2])), exist_ok=True)
    with open(sys.argv[2], "wb") as s:
        s.write(sal)
    print("%s: %d bytes, %d personajes con pistas" % (sys.argv[2], len(sal), con))


if __name__ == "__main__":
    main()
