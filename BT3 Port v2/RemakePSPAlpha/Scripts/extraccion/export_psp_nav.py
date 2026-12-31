#!/usr/bin/env python3
"""Exporta el grafo de navegación de un escenario (los puntos de paso que usa la IA) para el programa de PSP.

    python3 export_psp_nav.py <PZS3US1.AFS original> <carpeta salida> [escenario (0 = Yermo, mediodía)]

Escrito por Claude (Opus 5.5) para mofazz. Fuente (Tenkaichi3Decomp, src/battle/eft_det_b_b.c StgNav_Bind y
include/battle/eft_det_b.h): el archivo del escenario (AFS id 0x171 + escenario) es un paquete cuya cabecera es una
tabla de desplazamientos en bytes; las palabras +0x40 / +0x44 son el principio y el fin del grafo (igual: sin grafo).
- StgNavData: s32 versión (1), s32 número de nodos, s32 desconocido, puntero (los nodos empiezan en +0x10).
- StgNavNode, 0x30 bytes: f32 x, y, z, w (unidades del juego, +Y abajo; StgNav_Bind no las cambia), s32 flags
  (1 = STGNAV_NODE_OFF: nunca se usa; 2 = STGNAV_NODE_OBJ, que la búsqueda no lee), s32 objeto rompible (-1
  ninguno), 2 x s32, s16 enlaces[8] (-1 libre).
Lo lee StgNav_FindPath (Logic/src/ia/camino.rs) cuando el escenario corta la línea entre los dos luchadores.

No es del juego: coordenadas del port como export_psp_colision.py (x 0.1; y, z cambiadas de signo 0.1, Y arriba).

Salida e<NN>_nav.bin ("BT3N", little endian):
    cabecera 16 bytes: "BT3N", u32 versión (1), u32 nodos, u32 0
    nodo     36 bytes: f32 x, y, z, u32 flags, s32 objeto, s16 enlaces[8]
Un escenario sin grafo no escribe archivo (el port entonces va en línea recta, como el juego sin grafo).
"""
import os, struct, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from afs_list import read_id  # noqa: E402

VERSION = 1


def f(x):
    """Redondeo a f32 (lo que leerá el port)."""
    return struct.unpack("<f", struct.pack("<f", x))[0]


def leer_juego(d):
    """Nodos del grafo del archivo del escenario d: lista de (x, y, z, flags, objeto, enlaces) del juego, o None."""
    ini, fin = struct.unpack_from("<II", d, 0x40)
    if fin == ini:
        return None
    ver, n = struct.unpack_from("<ii", d, ini)
    if ver != 1:
        return None  # StgNav_Bind: -3, versión equivocada
    nodos = []
    for i in range(n):
        p = ini + 0x10 + i * 0x30
        x, y, z = struct.unpack_from("<3f", d, p)
        fl, ob = struct.unpack_from("<Ii", d, p + 0x10)
        enl = struct.unpack_from("<8h", d, p + 0x20)
        nodos.append((x, y, z, fl, ob, enl))
    return nodos


def empaquetar(nodos):
    b = bytearray(b"BT3N" + struct.pack("<3I", VERSION, len(nodos), 0))
    for x, y, z, fl, ob, enl in nodos:
        for k in enl:
            if k != -1 and not 0 <= k < len(nodos):
                raise ValueError("enlace %d fuera del grafo (%d nodos)" % (k, len(nodos)))
        b += struct.pack("<3fIi8h", f(x * 0.1), f(-y * 0.1), f(-z * 0.1), fl, ob, *enl)
    return bytes(b)


def exportar(afs, esc):
    nodos = leer_juego(read_id(afs, 0x171 + esc))
    return None if nodos is None else empaquetar(nodos)


def main():
    afs, salida = sys.argv[1], sys.argv[2]
    esc = int(sys.argv[3], 0) if len(sys.argv) > 3 else 0
    b = exportar(afs, esc)
    if b is None:
        print("escenario %d: sin grafo de navegación" % esc)
        return
    os.makedirs(salida, exist_ok=True)
    ruta = os.path.join(salida, "e%02d_nav.bin" % esc)
    with open(ruta, "wb") as fo:
        fo.write(b)
    n = struct.unpack_from("<I", b, 8)[0]
    print("%s: %d bytes, %d nodos" % (ruta, len(b), n))


if __name__ == "__main__":
    main()
