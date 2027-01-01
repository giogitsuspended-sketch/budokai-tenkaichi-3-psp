#!/usr/bin/env python3
"""Exporta lo que el combate necesita de cada modelo y no está en sus otros archivos, para el programa de PSP
(Logic/src/graficos/modelo.rs): la altura del cuerpo y la pista de labios de la voz de la transformación.

    python3 export_psp_formas.py <PZS3US1.AFS original> <salida formas.bin>

Origen: archivo de modelo 0x590 + c*10 + traje de cada personaje.
- Altura: cabecera del modelo (miembro 2) +0x18, que BtlObjBody_Init copia en BtlObj + 0xFF4 y devuelve
  BtlCharApi_GetHeight. No es la del vértice más alto (la que lleva el BT3M).
- Pista de labios: la línea de la voz de tipo 0x22 (BtlAct_TransformA / B; tabla de voces del archivo 2, palabra 6),
  entrada 0x35 + línea, o 0x35 + 0x64 + línea en el segundo idioma (BtlObj_BindTables), como export_psp_labios.py; si
  un personaje no tiene la del segundo, la del primero.

Salida (little endian): 'BT3H', u32 versión = 1, u32 personajes, u32 bytes por personaje = 160; y por personaje:
  0x00 8 x f32 altura de cada traje, unidades del juego (0 = no existe)
  0x20 u32 claves de la pista (0 = sin pista) y las claves {u16 fotograma, u16 1 = habla}, ceros hasta 160
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id, toc  # noqa: E402
from extract_model import members  # noqa: E402

PERSONAJES, TAM, VOZ, SEGUNDO = 161, 160, 0x22, 0x64


def pista(mems, linea):
    for k in (0x35 + SEGUNDO + linea, 0x35 + linea):
        x = mems[k - 1] if k <= len(mems) else b""
        n = struct.unpack_from("<I", x, 8)[0] if x[:4] == b"LIPS" else 0
        if 1 < n <= (len(x) - 16) // 4:
            return bytes(x[0x10:0x10 + n * 4])
    return b""


def main():
    if len(sys.argv) != 3:
        print(__doc__)
        sys.exit(2)
    afs = sys.argv[1]
    c2 = read_id(afs, 2)
    linea = struct.unpack_from("<h", c2, struct.unpack_from("<I", c2, 4 * 6)[0] + VOZ * 8)[0]
    ents = toc(afs)[0]
    sal, con = bytearray(struct.pack("<4s3I", b"BT3H", 1, PERSONAJES, TAM)), 0
    with open(afs, "rb") as f:
        for c in range(PERSONAJES):
            alt, p = [0.0] * 8, None
            for t in range(8):
                off, tam = ents[0x590 + c * 10 + t - 1]
                if tam <= 64:
                    continue
                f.seek(off)
                m = members(f.read(tam))
                alt[t] = struct.unpack_from("<f", m[2], 0x18)[0]
                if not 1.0 < alt[t] < 200.0:
                    raise SystemExit("personaje %d, traje %d: altura %g" % (c, t, alt[t]))
                q = pista(m, linea)
                if p is not None and p != q:        # disco modificado: vale la del primero, como en export_psp_labios.py
                    print("aviso: personaje %d: la pista del traje %d es distinta" % (c, t))
                p = q if p is None else p
            p = p or b""
            reg = struct.pack("<8fI", *alt, len(p) // 4) + p
            if len(reg) > TAM:
                raise SystemExit("personaje %d: %d bytes, no caben en %d" % (c, len(reg), TAM))
            con += bool(p)
            sal += reg + b"\0" * (TAM - len(reg))
    os.makedirs(os.path.dirname(os.path.abspath(sys.argv[2])), exist_ok=True)
    with open(sys.argv[2], "wb") as s:
        s.write(sal)
    print("%s: %d bytes, linea 0x%X, %d personajes con pista" % (sys.argv[2], len(sal), linea, con))


if __name__ == "__main__":
    main()
