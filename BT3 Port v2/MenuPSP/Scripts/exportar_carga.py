#!/usr/bin/env python3
"""Las imágenes de las tres pantallas de carga del juego (sys/loading.c: Goku come, Vegeta entrena, Gohan saca espadas), para el combate.

    python3 Scripts/exportar_carga.py [--afs PZS3US1.AFS]

Lee los archivos 0x3C1..0x3C3 y deja BT3Assets/combate/carga.bin, que Scripts/construir_combate.sh mete dentro de COMBATE.PBP. Cada
imagen va ya al tamaño con que se ve: el alto, de 448 a 272, y el ancho, para que nadie quede ensanchado (la tele era de 4:3).

Formato: "BT3L", u32 versión, u32 imágenes; por imagen, u16 ancho, u16 alto, u32 paleta (0..2) y u32 dónde empieza; tres paletas de
256 colores RGBA; y los índices, un byte por punto.
"""
import argparse
import os
import struct
import sys

from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import exportar_menu as menu  # noqa: E402

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
AFS = os.path.join(RAIZ, "..", "Source", "respaldos", "PZS3US1.AFS.original")
SALIDA = os.path.join(RAIZ, "BT3Assets", "combate", "carga.bin")
PRIMERO = 0x3C1                                     # LOAD_FILE_FIRST
ESCALA_Y = 272 / 448
ESCALA_X = ESCALA_Y * (4 / 3) * 448 / 512           # 512 x 448 se veía a 4:3

# (hoja, textura, u0, v0, u1, v1, ancho y alto en la pantalla original), en el orden que espera Logic/combate/pantalla_carga.rs
IMAGENES = (
    [(0, 1, 64 * k, 0, 64 * k + 64, 128, 64, 128) for k in (0, 1)]              # 0, 1: Goku
    + [(0, 0, 0, 21, 128, 128, 128, 107)]                                       # 2: la mesa
    + [(0, 0, 0, 0, 23, 17, 23, 17), (0, 0, 32, 0, 55, 9, 23, 9)]               # 3, 4: el primer tazón y los de encima
    + [(1, k, 0, 0, 128, 128, 128, 128) for k in (0, 1)]                        # 5, 6: Vegeta
    + [(1, 2, 0, 64, 67, 127, 67 + 2 * k, 63 + 2 * k) for k in range(6)]        # 7..12: el globo, que late
    + [(1, 2, (d & 7) * 16, (d >> 3) * 28, (d & 7) * 16 + 16, (d >> 3) * 28 + 28, 14, 28) for d in range(11)]   # 13..23: cifras y punto
    + [(2, 0, 64 * k, 0, 64 * k + 64, 128, 64, 128) for k in (0, 1)]            # 24, 25: Gohan tira
    + [(2, 1, 0, 0, 64, 128, 64, 128)]                                          # 26: Gohan con la espada
    + [(2, 1, 64, 64, 128, 128, 64, 64), (2, 1, 64, 0, 128, 64, 64, 64)]        # 27, 28: su sombra y una espada
)


def textura(sec, k):
    """La textura k de una hoja, en RGBA."""
    e = menu.u32(sec, 4) * 4 + k * 0x40
    psm, ancho, alto = menu._medidas(sec, e)
    if psm != menu.PSMT4:
        raise ValueError("se esperaban texturas de 16 colores")
    pix, clut, tam_pix, tam_clut = struct.unpack_from("<4I", sec, e)
    ini, fin = menu._tramo(sec, pix * 4, tam_pix, ancho // 2, alto // 4)
    dobles = menu.desentrelazar_t4(sec[ini:fin], ancho, alto)
    ini, fin = menu._tramo(sec, clut * 4, tam_clut, 8, 2)
    pal = menu.paleta_psp(sec[ini:fin], 16)
    return Image.frombytes("RGBA", (ancho, alto), b"".join(pal[4 * v:4 * v + 4] for b in dobles for v in (b & 15, b >> 4)))


def reducir(im, ancho, alto):
    """Con el alfa premultiplicado: el color de lo transparente no mancha los bordes."""
    return im.convert("RGBa").resize((ancho, alto), Image.LANCZOS).convert("RGBA")


def empaquetar(hojas):
    imagenes = []
    for hoja, tex, u0, v0, u1, v1, w, h in IMAGENES:
        im = textura(hojas[hoja], tex).crop((u0, v0, u1, v1))
        imagenes.append((hoja, reducir(im, max(1, round(w * ESCALA_X)), max(1, round(h * ESCALA_Y)))))
    paletas, indices = [], [None] * len(imagenes)
    for hoja in range(3):
        suyas = [(i, im) for i, (h, im) in enumerate(imagenes) if h == hoja]
        todas = Image.new("RGBA", (max(im.width for _, im in suyas), sum(im.height for _, im in suyas)))
        y = 0
        for _, im in suyas:
            todas.paste(im, (0, y))
            y += im.height
        q = todas.quantize(256, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE)
        paletas.append(bytes(q.getpalette("RGBA")).ljust(1024, b"\0"))
        y = 0
        for i, im in suyas:
            indices[i] = q.crop((0, y, im.width, y + im.height)).tobytes()
            y += im.height
    cabecera = 12 + 12 * len(imagenes)
    pos = cabecera + 3 * 1024
    sal = struct.pack("<4sII", b"BT3L", 1, len(imagenes))
    for (hoja, im), datos in zip(imagenes, indices):
        sal += struct.pack("<HHII", im.width, im.height, hoja, pos)
        pos += len(datos)
    return sal + b"".join(paletas) + b"".join(indices)


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--afs", default=AFS)
    p.add_argument("--salida", default=SALIDA)
    args = p.parse_args()
    afs, salida = args.afs, args.salida
    archivos = menu.leer_afs(afs, range(PRIMERO, PRIMERO + 3))
    datos = empaquetar([bytearray(menu.descomprimir_bpe(archivos[PRIMERO + k])) for k in range(3)])
    os.makedirs(os.path.dirname(os.path.abspath(salida)), exist_ok=True)
    with open(salida, "wb") as f:
        f.write(datos)
    print("%s: %d imágenes, %d bytes" % (salida, len(IMAGENES), len(datos)))


if __name__ == "__main__":
    main()
