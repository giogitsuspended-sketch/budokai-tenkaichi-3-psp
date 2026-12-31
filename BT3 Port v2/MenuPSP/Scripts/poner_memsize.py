#!/usr/bin/env python3
"""Añade MEMSIZE = 0 al PARAM.SFO de un PBP, para que el menú pueda encenderlo (Logic/psp/memoria64.c). cargo-psp no sabe ponerlo.

    python3 Scripts/poner_memsize.py <programa.PBP>

Con 0 el programa tiene la memoria de siempre. Repetirlo no cambia nada. Claude para mofazz.
"""
import struct
import sys


def con_memsize(sfo):
    magia, version, claves, datos, n = struct.unpack_from("<4s4I", sfo)
    assert magia == b"\0PSF"
    filas = []
    for i in range(n):
        k, formato, usado, maximo, d = struct.unpack_from("<2H3I", sfo, 20 + i * 16)
        nombre = sfo[claves + k:sfo.index(b"\0", claves + k)]
        filas.append((nombre, formato, usado, sfo[datos + d:datos + d + maximo]))
    if any(f[0] == b"MEMSIZE" for f in filas):
        return None
    filas = sorted(filas + [(b"MEMSIZE", 0x0404, 4, bytes(4))])
    tabla, nombres, valores = b"", b"", b""
    for nombre, formato, usado, valor in filas:
        tabla += struct.pack("<2H3I", len(nombres), formato, usado, len(valor), len(valores))
        nombres += nombre + b"\0"
        valores += valor
    nombres += bytes(-len(nombres) % 4)
    c = 20 + len(tabla)
    return struct.pack("<4s4I", magia, version, c, c + len(nombres), len(filas)) + tabla + nombres + valores


def main():
    b = open(sys.argv[1], "rb").read()
    assert b[:4] == b"\0PBP"
    d = list(struct.unpack_from("<8I", b, 8))
    sfo = con_memsize(b[d[0]:d[1]])
    if sfo is None:
        print("ya lo tiene")
        return
    sfo += bytes(-len(sfo) % 16)
    mas = len(sfo) - (d[1] - d[0])
    b = b[:8] + struct.pack("<8I", d[0], *[x + mas for x in d[1:]]) + b[40:d[0]] + sfo + b[d[1]:]
    open(sys.argv[1], "wb").write(b)
    print("MEMSIZE puesto")


if __name__ == "__main__":
    main()
