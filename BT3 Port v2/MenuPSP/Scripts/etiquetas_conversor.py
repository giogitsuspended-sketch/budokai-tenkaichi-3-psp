#!/usr/bin/env python3
"""Dibuja los textos de las opciones del conversor (Logic/conversor) con DejaVu Sans Condensed Bold, que es libre: malva con el borde morado, y los de la
opción elegida, de amarillo a naranja con el borde oscuro.

    python3 etiquetas_conversor.py <etiquetas.bin> <dibujo del título> [hoja.png | --solo-titulo]

La ventana de Windows dibuja sus propios textos, en cualquier idioma (Logic/conversor/rotulos.c): a ella le basta el título. Los demás son para
prueba_escena.c, que no tiene ventana.

El título es el dibujo que dio el dueño del proyecto (Logic/conversor/titulo.png): aquí solo se le quita el fondo, si es blanco.

Escrito por Claude."""
import struct, sys

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

LETRA = "/usr/share/fonts/truetype/dejavu/DejaVuSansCondensed-Bold.ttf"
E = 3       # escala: el botón del juego es de 512 x 32
TEXTOS = {0: "Work Folder", 1: "PS2 Disc Image", 2: "Find PSP", 3: "Convert", 5: "Open Result", 100: "Cancel", 101: "Select Your ISO"}
# (tamaño, colores de arriba abajo, borde, grosor)
NORMAL = (19, ((232, 214, 240), (196, 166, 214)), (112, 44, 122), 2.0)
ENCENDIDA = (22, ((255, 240, 170), (240, 150, 70)), (74, 30, 28), 2.4)


def etiqueta(texto, tam, colores, borde, grosor):
    w, h = 512 * E, 32 * E
    f = ImageFont.truetype(LETRA, tam * E)
    m = Image.new("L", (w, h))
    asc, desc = f.getmetrics()
    y = (h - (asc + desc)) // 2
    ImageDraw.Draw(m).text((7 * E, y), texto, font=f, fill=255)
    g = Image.new("L", (w, h))
    ImageDraw.Draw(g).text((7 * E, y), texto, font=f, fill=255, stroke_width=round(grosor * E))
    sombra = np.roll(np.asarray(g.filter(ImageFilter.GaussianBlur(1.2 * E)), float), (E, E), (0, 1)) / 255 * 0.8
    sombra[:E] = 0
    a, b = np.asarray(m, float) / 255, np.asarray(g, float) / 255
    t = np.clip((np.arange(h) - y - 0.2 * asc) / (0.85 * asc), 0, 1)[:, None, None]
    relleno = np.array(colores[0]) * (1 - t) + np.array(colores[1]) * t
    alfa = b + sombra * (1 - b)
    color = np.where(b[..., None] > 0, relleno * a[..., None] + np.array(borde) * (1 - a[..., None]), np.array(borde) * 0.8)
    return Image.fromarray(np.dstack([color, alfa * 255]).round().clip(0, 255).astype(np.uint8), "RGBA")


def titulo(ruta):
    """El dibujo sin su fondo: es transparente el blanco que toca el borde, y los bordes, según lo claros que sean."""
    im = Image.open(ruta)
    if im.format == "ICO":
        im.size = max(im.info["sizes"])
    ya = im.convert("RGBA")
    if ya.getchannel("A").getextrema()[0] == 0:         # ya viene recortado
        return ya.crop(ya.getchannel("A").getbbox())
    a = np.asarray(im.convert("RGB"), float)
    claro = a.min(-1)
    fuera, frente = np.zeros(claro.shape, bool), np.zeros(claro.shape, bool)
    frente[0], frente[-1], frente[:, 0], frente[:, -1] = True, True, True, True
    frente &= claro > 235
    while frente.any():
        fuera |= frente
        v = np.zeros_like(fuera)
        v[1:] |= frente[:-1]
        v[:-1] |= frente[1:]
        v[:, 1:] |= frente[:, :-1]
        v[:, :-1] |= frente[:, 1:]
        frente = v & ~fuera & (claro > 235)
    # el borde: hasta tres píxeles hacia dentro, gris sobre blanco
    cerca = np.asarray(Image.fromarray(fuera.astype(np.uint8) * 255).filter(ImageFilter.MaxFilter(7))) > 0
    gris = np.ptp(a, axis=-1) < 40
    alfa = np.where(fuera, 0.0, np.where(cerca & gris, 1 - claro / 255, 1.0))
    # lo de abajo («PSP») es negro liso
    filas = np.nonzero((~fuera).any(1))[0]
    huecos = [f for f in range(filas[0], filas[-1]) if fuera[f].all()]
    if huecos:
        alfa[huecos[0]:] = np.where(gris[huecos[0]:], 1 - claro[huecos[0]:] / 255, alfa[huecos[0]:])
    color = np.where((alfa > 0)[..., None], (a - 255 * (1 - alfa[..., None])) / np.maximum(alfa, 1e-3)[..., None], 0).clip(0, 255)
    sal = Image.fromarray(np.dstack([color, alfa * 255]).round().astype(np.uint8), "RGBA")
    return sal.crop(Image.fromarray(((alfa > 0.05) * 255).astype(np.uint8)).getbbox())


def main():
    sale, hoja = [], []
    solo = "--solo-titulo" in sys.argv
    for opcion, texto in ({} if solo else TEXTOS).items():
        for n, como in enumerate((NORMAL, ENCENDIDA)):
            im = etiqueta(texto, *como)
            sale.append(struct.pack("<4H", opcion, n, *im.size) + im.tobytes())
            hoja.append(im)
    hecho = titulo(sys.argv[2])
    sale.append(struct.pack("<4H", 200, 0, *hecho.size) + hecho.tobytes())
    open(sys.argv[1], "wb").write(b"BT3E" + struct.pack("<I", len(sale)) + b"".join(sale))
    if len(sys.argv) > 3 and not solo:
        t = Image.new("RGB", (900, 32 * E * len(hoja)), (90, 170, 230))
        for i, im in enumerate(hoja):
            t.paste(im, (0, i * 32 * E), im)
        t.paste(hecho, (600, 20), hecho)
        t.save(sys.argv[3])


if __name__ == "__main__":
    main()
