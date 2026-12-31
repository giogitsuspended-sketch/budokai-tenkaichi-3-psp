#!/usr/bin/env python3
"""Exporta lo que dicen los luchadores en las entradas y al final del combate, y las pistas de labios de todas sus frases.

    python3 export_psp_charlas.py <PZS3US1.AFS original> <salida charlas.bin>

Origen: archivo de modelo 0x590 + c*10 de cada personaje (el traje 0; en los demás son iguales).
- Miembro 0x16 (BtlObj_BindTables: objeto + 0x93C): la tabla de charlas, 4 bytes por personaje rival: frase de la entrada
  (0xFF: ninguna especial), 1 si habla el segundo, frase de la victoria (0xFF: ninguna) y otro que nadie lee.
- Miembros 0x35 + frase y 0x35 + 0x64 + frase: las pistas de labios en japonés y en inglés ("LIPS", como en
  export_psp_labios.py).

Salida (little endian): "BT3C", u32 versión = 1, u32 personajes, u32 claves de la pista más larga; personajes + 1 u32 con el
principio de cada uno; y por personaje: 161 x 4 bytes de la tabla (a 0xFF si no tiene) y, japonés y después inglés,
101 u16 con la primera clave de cada frase, y las claves: u16 fotograma | 0x8000 si habla. Alineado a 4.
Datos del juego: la salida no se comparte ni se sube (BT3Assets).
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import toc  # noqa: E402

N = 161


def entrada(d, n):
    """BObjFile_GetEntry: la entrada n, o vacía si empieza donde la siguiente."""
    if n > struct.unpack_from("<I", d, 0)[0]:
        return b""
    a, b = (struct.unpack_from("<I", d, 4 * k)[0] if 4 * k + 4 <= len(d) else len(d) for k in (n, n + 1))
    if n == struct.unpack_from("<I", d, 0)[0]:
        b = len(d)
    return d[a & ~3:b] if a != b else b""


def pista(x):
    n = struct.unpack_from("<I", x, 8)[0] if x[:4] == b"LIPS" else 0
    if not 1 < n <= (len(x) - 16) // 4:
        return []
    k = [struct.unpack_from("<HH", x, 16 + 4 * i) for i in range(n)]
    if any(f >= 0x8000 for f, _ in k):
        raise ValueError("fotograma demasiado grande")
    return [f | (0x8000 if h else 0) for f, h in k]


def main():
    if len(sys.argv) != 3:
        print(__doc__)
        sys.exit(2)
    ents = toc(sys.argv[1])[0]
    cuerpos, larga, con = [], 0, 0
    with open(sys.argv[1], "rb") as f:
        for c in range(N):
            off, tam = ents[0x590 + c * 10 - 1]
            f.seek(off)
            d = f.read(tam)
            t = entrada(d, 0x16)
            t = t[:N * 4] if len(t) >= N * 4 else b"\xff" * (N * 4)
            con += t != b"\xff" * (N * 4)
            b = t
            for idioma in (0, 0x64):
                p = [pista(entrada(d, 0x35 + idioma + k)) for k in range(100)]
                larga = max(larga, max(map(len, p)))
                pos = [0]
                for x in p:
                    pos.append(pos[-1] + len(x))
                b += struct.pack("<101H", *pos) + b"".join(struct.pack("<%dH" % len(x), *x) for x in p)
            cuerpos.append(b + b"\0" * (-len(b) % 4))
    pos = 16 + 4 * (N + 1)
    tabla = b""
    for b in cuerpos + [b""]:
        tabla += struct.pack("<I", pos)
        pos += len(b)
    sal = struct.pack("<4s3I", b"BT3C", 1, N, larga) + tabla + b"".join(cuerpos)
    open(sys.argv[2], "wb").write(sal)
    print("%s: %d bytes, %d personajes con tabla, pista más larga de %d claves" % (sys.argv[2], len(sal), con, larga))


if __name__ == "__main__":
    main()
