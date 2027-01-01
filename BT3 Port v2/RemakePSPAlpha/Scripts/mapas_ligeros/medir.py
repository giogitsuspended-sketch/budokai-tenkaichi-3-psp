#!/usr/bin/env python3
"""Lo que ocupa en la memoria de la PSP lo que se dibuja de cada escenario (escenario.rs, `tamanos`).

    python3 medir.py <carpeta stages> [<carpeta ligera>]

Las texturas, lo que mide el archivo. De las mallas se guarda un vértice por índice (terreno_seguido.rs, `tam_lote`), así que un triángulo son 72 bytes
o más, y no los 30 y pico del archivo. Claude para mofazz."""
import os, struct, sys


def a16(n):
    return (n + 15) & ~15


def malla(ruta):
    """(bytes en memoria, triángulos)"""
    if not os.path.exists(ruta):
        return 0, 0
    b = open(ruta, "rb").read()
    marca, _, n, nl = struct.unpack_from("<4s3I", b)
    ob = {b"BT3M": 48, b"BT3A": 48}[marca]
    con = [marca != b"BT3M"] * nl
    if marca == b"BT3M":
        for i in range(n):
            t = struct.unpack_from("<5fIHHIHHffI", b, 32 + 48 * i)
            if t[6] or t[11]:
                con[t[8]:t[8] + t[7]] = [True] * t[7]
    dest, tris = a16(32 + n * ob + nl * 40), 0
    for i in range(nl):
        nv, _, ni = struct.unpack_from("<3I", b, 32 + n * ob + 40 * i + 4)
        dest += a16(ni * 24) + (a16(ni * 2) + a16(nv * 2) if con[i] else 0)
        tris += ni // 3
    return dest, tris


def tam(ruta):
    return os.path.getsize(ruta) + 16 if os.path.exists(ruta) else 0


def escenario(stages, e, ligera=None):
    def r(n):
        x = "%s/e%02d/e%02d_%s.bin"
        return x % (ligera, e, e, n) if ligera and os.path.exists(x % (ligera, e, e, n)) else x % (stages, e, e, n)
    m, tm = malla(r("mapa"))
    a, _ = malla(r("arboles"))
    tex = tam(r("mapa_tex")) + (tam(r("mapa_tex2")) if os.path.exists(r("mapa_tex2")) else 0)
    return tex, m, a, tam(r("obj")), tm


def main():
    st, li = sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else None
    for e in range(35):
        x = escenario(st, e)
        s = "e%02d texturas %5d  malla %5d (%6d triángulos)  árboles %4d  objetos(archivo) %4d  suma %5d KB" % ((e,) + tuple(v // 1024 for v in x[:2]) + (x[4], x[2] // 1024, x[3] // 1024, sum(x[:4]) // 1024))
        if li:
            y = escenario(st, e, li)
            s += "  ->  texturas %5d  malla %5d (%6d)  suma %5d KB  ahorra %5d" % (y[0] // 1024, y[1] // 1024, y[4], sum(y[:4]) // 1024, (sum(x[:4]) - sum(y[:4])) // 1024)
        print(s)


if __name__ == "__main__":
    main()
