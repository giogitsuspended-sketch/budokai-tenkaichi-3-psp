#!/usr/bin/env python3
"""El letrero «Map» de «Map Quality» (PSP Settings > Video): «Quality» ya está en ajustes_letras_video.h. Se dibuja con DejaVu Sans Bold y los
colores de cada fila de los letreros que hay, porque ninguno tiene una «p» que copiar.

    python3 Scripts/letrero_mapa.py <DejaVuSans-Bold.ttf> [muestra.png]          (desde MenuPSP; necesita numpy, Pillow y BT3Assets)

Escribe Logic/psp/ajustes_letras_mapa.h: índices de la paleta de las opciones, 32 de alto. Claude para mofazz."""
import os, re, struct, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
AMPLIA = 8
b = open(os.path.join(RAIZ, "BT3Assets/psp/assets/menu/a01c6_s01.bin"), "rb").read()
base = struct.unpack_from("<I", b, 16 * 4)[0] & ~3


def paleta(t):
    c = struct.unpack_from("<2I", b, base + 0x20 + t * 0x40)[1]
    return np.frombuffer(b, np.uint8, 1024, base + c * 4 + 0x60).reshape(256, 4).astype(float)


def letreros():
    s = open(os.path.join(RAIZ, "Logic/psp/ajustes_letras.h"), encoding="utf8").read()
    d = np.array([int(x) for x in re.findall(r"\d+", s[s.index("LETRAS[] = {") + 12:])], np.uint8)
    return {(int(m[0]), m[6]): d[int(m[5]):int(m[5]) + int(m[4]) * 32].reshape(32, int(m[4]))
            for m in re.findall(r"\{ (\d+), (\d+), (\d+), (\d+), (\d+), (\d+) \}, /\* (.*?) \*/", s)}


def forma(texto, ancho, fuente):
    im = Image.new("L", (ancho * AMPLIA, 32 * AMPLIA))
    ImageDraw.Draw(im).text((5.5 * AMPLIA, 22.7 * AMPLIA), texto, 255, ImageFont.truetype(fuente, 25 * AMPLIA), anchor="ls")
    borde = im.filter(ImageFilter.MaxFilter(2 * (5 * AMPLIA // 2) // 2 * 2 + 1)).filter(ImageFilter.GaussianBlur(AMPLIA * .5))
    menos = lambda x: np.array(x.resize((ancho, 32), Image.BOX)).astype(float) / 255
    return menos(im), menos(borde)


def dibujar(texto, t, hay, fuente):
    p = paleta(t)
    muestra = np.concatenate([p[hay[(t, n)]] for n in ("Mods", "Debug Info", "Auto Save", "Frame Rate")], 1)
    luz = muestra[..., :3].sum(2)
    relleno, borde = np.zeros((32, 3)), np.zeros((32, 3))
    for y in range(32):
        firme = muestra[y, :, 3] >= muestra[..., 3].max() * .95
        l, c = luz[y][firme], muestra[y][firme][:, :3]
        if len(l):
            relleno[y], borde[y] = c[l >= l.max() - 12].mean(0), c[l <= l.min() + 12].mean(0)
    lleno = [y for y in range(32) if relleno[y].sum() - borde[y].sum() > 200]
    for y in range(32):
        k = min(lleno, key=lambda q: abs(q - y))
        relleno[y] = relleno[k]
        borde[y] = borde[k]
    ancho = 80
    f, g = forma(texto, ancho, fuente)
    g = np.clip(g * 1.6, 0, 1)
    sombra = np.roll(np.array(Image.fromarray((g * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(1))) / 255., (1, 1), (0, 1)) * .4
    sombra[0], sombra[:, 0] = 0, 0
    alfa = np.maximum(g, sombra)
    color = relleno[:, None] * f[..., None] + borde[:, None] * (1 - f[..., None])
    color = np.where((g < .5)[..., None] & (f < .02)[..., None], color * (g / np.maximum(alfa, 1e-3))[..., None], color)
    quiero = np.concatenate([color, alfa[..., None] * p[:, 3].max()], 2)
    vacio = hay[(t, "Mods")][0, 0]
    q = (((quiero[:, :, None] - p[None, None]) * [1, 1, 1, 2.0]) ** 2).sum(3).argmin(2).astype(np.uint8)
    q[alfa < .03] = vacio
    return q


def main():
    hay = letreros()
    qs = [dibujar("Map", t, hay, sys.argv[1]) for t in (1, 3)]
    with open(os.path.join(RAIZ, "Logic/psp/ajustes_letras_mapa.h"), "w", encoding="utf8", newline="\n") as f:
        f.write("/* Lo escribe Scripts/letrero_mapa.py: «Map», sin marcar y marcado, de 80 x 32. */\nstatic const u8 LETRAS_MAPA[2][80 * 32] = {\n")
        for q in qs:
            f.write("    {\n")
            for fila in q:
                f.write("    " + ",".join(map(str, fila)) + ",\n")
            f.write("    },\n")
        f.write("};\n")
    if len(sys.argv) > 2:
        im = Image.new("RGBA", (200, 128), (90, 110, 190, 255))
        for k, t in enumerate((1, 3)):
            pal = np.minimum(paleta(t), 255).astype(np.uint8)
            for y, q in ((0, qs[k]), (32, hay[(t, "Mods")])):
                z = Image.fromarray(pal[q], "RGBA")
                im.paste(z, (0, k * 64 + y), z)
        im.convert("RGB").resize((800, 512), 0).save(sys.argv[2])


main()
