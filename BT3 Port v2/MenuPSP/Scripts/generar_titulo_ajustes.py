#!/usr/bin/env python3
"""El título «PSP Settings» de la página de ajustes (Logic/psp/ajustes.c), con el aspecto de los títulos de las opciones.

    python3 Scripts/generar_titulo_ajustes.py [salida.h] [vista.png]

Se dibuja entero aquí, con la fuente DejaVu Sans Bold ensanchada: no lleva nada del disco. Índices de 8 bits de una paleta propia de 256
colores, en la escala de alfa de la PS2 (128 es opaco). Hace falta numpy, scipy y Pillow. Claude para mofazz.
"""
import os
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy.ndimage import binary_dilation, binary_erosion

FUENTE = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
ANCHO, ALTO, SS = 512, 64, 8
CREMA, MARRON, OSCURO, BRILLO = (253, 236, 216), (118, 34, 20), (62, 15, 8), (196, 132, 112)


def disco(r):
    y, x = np.mgrid[-r:r + 1, -r:r + 1]
    return x * x + y * y <= r * r + r * 0.5


def dibujar(titulo):
    """La paleta (256 x 4) y los índices del título."""
    f = ImageFont.truetype(FUENTE, 27 * SS)
    lienzo = Image.new("L", (ANCHO * SS, ALTO * SS), 0)
    x = 0.0
    for c in titulo:
        g = Image.new("L", (60 * SS, ALTO * SS), 0)
        ImageDraw.Draw(g).text((4 * SS, 28 * SS), c, font=f, fill=255, anchor="ls")
        g = g.resize((int(60 * SS * 1.17), ALTO * SS))
        lienzo.paste(255, (int(x + 2 * SS), 0), g)
        x += (f.getlength(c) - 0.2 * SS) * 1.17 if c != " " else 8 * SS
    letra = binary_dilation(np.array(lienzo) > 127, disco(int(0.7 * SS)))
    borde = binary_dilation(letra, disco(int(1.5 * SS)))
    crema = binary_dilation(borde, disco(int(2.4 * SS)))
    dentro = binary_erosion(letra, disco(int(0.7 * SS)))
    # el bisel: claro donde la letra empieza por arriba y oscuro donde acaba por abajo
    arriba = borde & ~np.roll(borde, int(1.3 * SS), 0)
    abajo = borde & ~letra & np.roll(letra, int(1.5 * SS), 0)

    col = np.zeros((ALTO * SS, ANCHO * SS, 4), np.float32)
    col[crema] = (*CREMA, 128)
    col[borde] = (*MARRON, 128)
    col[abajo] = (*OSCURO, 128)
    col[arriba] = (*BRILLO, 128)
    k = np.clip((np.arange(ALTO * SS) / SS - 6) / 22, 0, 1)[:, None]
    verde = np.interp(k, (0, 0.45, 0.8, 1), (196, 112, 50, 34))
    azul = np.interp(k, (0, 0.5, 1), (52, 41, 34))
    fila = np.concatenate([np.full_like(k, 252), verde, azul, np.full_like(k, 128)], 1)
    relleno = np.broadcast_to(fila[:, None, :], col.shape)
    col[letra] = relleno[letra] * (0.82, 0.8, 0.8, 1)
    col[dentro] = relleno[dentro]

    a = col[..., 3:4]
    bloques = lambda m: m.reshape(ALTO, SS, ANCHO, SS, -1).mean((1, 3))
    alfa = bloques(a)
    rgb = bloques(col[..., :3] * a) / np.maximum(alfa, 1e-3)
    img = np.concatenate([rgb, alfa], 2).round().clip(0, 255).astype(np.uint8)

    transparente = img[..., 3] == 0
    img[transparente] = 0
    q = Image.fromarray(img, "RGBA").quantize(255, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE)
    pal = np.zeros((256, 4), np.uint8)
    p = np.array(q.getpalette("RGBA"), np.uint8).reshape(-1, 4)
    pal[1:1 + len(p)] = p
    idx = np.array(q).astype(int) + 1
    idx[transparente] = 0
    ancho = (int(np.nonzero(idx.any(0))[0].max()) // 16 + 1) * 16
    alto = (int(np.nonzero(idx.any(1))[0].max()) // 8 + 1) * 8
    return pal, idx[:alto, :ancho]


def main():
    salida = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(os.path.abspath(__file__)), "../Logic/psp/ajustes_titulo.h")
    pal, datos = dibujar("PSP Settings")
    alto, ancho = datos.shape
    with open(salida, "w", encoding="utf8", newline="\n") as h:
        h.write("/* Lo escribe Scripts/generar_titulo_ajustes.py. Índices de TITULO_PALETA (RGBA, alfa de 0 a 128); el 0 es transparente. */\n")
        h.write("#define TITULO_ANCHO %d\n#define TITULO_ALTO %d\n" % (ancho, alto))
        for nombre, d in (("TITULO_PALETA", pal.ravel()), ("TITULO", datos.ravel())):
            h.write("static const u8 %s[] = {\n" % nombre)
            for i in range(0, len(d), 32):
                h.write("    " + ",".join(map(str, d[i:i + 32])) + ",\n")
            h.write("};\n")
    if len(sys.argv) > 2:
        v = np.zeros((ALTO, ANCHO, 4), np.uint8)
        v[:alto, :ancho] = pal[datos]
        v[..., 3] = np.minimum(v[..., 3].astype(int) * 2, 255)
        fondo = Image.new("RGBA", (ANCHO, ALTO), (40, 90, 160, 255))
        fondo.alpha_composite(Image.fromarray(v, "RGBA"))
        fondo.convert("RGB").save(sys.argv[2])
    print(salida, ancho, alto)


if __name__ == "__main__":
    main()
