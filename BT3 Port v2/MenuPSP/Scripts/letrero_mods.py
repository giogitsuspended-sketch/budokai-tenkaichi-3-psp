#!/usr/bin/env python3
"""El letrero «Mods» del menú principal (Logic/psp/menu_mods.c): el de PSP Settings (Logic/psp/ajustes_letras.h), con los colores de las opciones de esa pantalla.

    python3 Scripts/letrero_mods.py [muestra.png]        escribe Logic/psp/menu_mods_letras.h; la muestra, al lado de «Options»

De BT3Assets solo salen los colores: los de cada línea de «Options», sin marcar y marcada, y las dos paletas. El resultado son índices de esas paletas: no
lleva dibujos del disco. Escrito por Claude.
"""
import os, re, struct, sys
import numpy as np

RAIZ = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
MENU = os.path.join(RAIZ, "BT3Assets/psp/assets/menu")


def textura(archivo, seccion, i):
    b = open(os.path.join(MENU, archivo), "rb").read()
    base = struct.unpack_from("<I", b, seccion * 4)[0] & ~3
    e = base + 0x20 + i * 0x40
    pix, clut = struct.unpack_from("<2I", b, e)
    t0, = struct.unpack_from("<Q", b, e + 0x30)
    w, h = 1 << (t0 >> 26 & 15), 1 << (t0 >> 30 & 15)
    p = np.frombuffer(b, np.uint8, w * h, base + pix * 4 + 0x60).reshape(h // 8, w // 16, 8, 16).transpose(0, 2, 1, 3).reshape(h, w)
    return p, np.frombuffer(b, np.uint8, 1024, base + clut * 4 + 0x60).reshape(256, 4).astype(float)


def letrero(marcado):
    s = open(os.path.join(RAIZ, "Logic/psp/ajustes_letras.h"), encoding="utf8").read()
    ancho, datos = next((int(a), int(d)) for t, a, d in re.findall(r"\{ (\d), \d+, \d+, \d+, (\d+), (\d+) \}, /\* Mods \*/", s) if t == "13"[marcado])
    v = np.array(re.findall(r"\d+", s[s.index("LETRAS[] = {") + 12:])[datos:datos + 32 * ancho], np.uint8)
    return v.reshape(32, ancho)


def encoger(rgba, k, baja):
    """Las letras de PSP Settings son algo mayores: a la escala `k`, con la línea de base (la 22) `baja` más abajo y a la altura de «Options» por la izquierda."""
    from PIL import Image
    alto, ancho = rgba.shape[:2]
    p = rgba.copy()
    p[..., :3] *= p[..., 3:] / 255                  # el color, por su alfa: si no, los bordes se ensucian
    m = (1 / k, 0, -2 / k, 0, 1 / k, 22 - (22 + baja) / k)
    c = [np.asarray(Image.fromarray(p[..., i].astype(np.float32)).transform((ancho, alto), Image.AFFINE, m, Image.BICUBIC)) for i in range(4)]
    p = np.clip(np.stack(c, -1), 0, 255)
    p[..., :3] = np.clip(p[..., :3] * 255 / np.maximum(p[..., 3:], 1), 0, 255)
    return p


def con_colores(marcado):
    _, de = textura("a01c6_s01.bin", 16, 1 + 2 * marcado)
    pix, a = textura("a01c2_s02.bin", 5 + marcado, 1)
    destino = encoger(de[letrero(marcado)], (0.87, 0.92)[marcado], (0, 1.5)[marcado])
    sale = np.zeros(destino.shape[:2], np.uint8)
    for y in range(32):
        usados = np.unique(pix[:96])        # el más parecido de los que usan las opciones; el color pesa según lo que se ve
        c = a[usados]
        for x in range(sale.shape[1]):
            d = destino[y, x]
            sale[y, x] = usados[np.argmin(4 * (c[:, 3] - d[3]) ** 2 + ((c[:, :3] - d[:3]) ** 2).sum(1) * (d[3] / 255) ** 2)]
    return sale, np.hstack([a[pix[32:64, :128]], destino, a[sale]])


if __name__ == "__main__":
    letras = [con_colores(m) for m in (0, 1)]
    with open(os.path.join(RAIZ, "Logic/psp/menu_mods_letras.h"), "w", encoding="utf8", newline="\n") as f:
        f.write("/* Lo escribe Scripts/letrero_mods.py. «Mods», sin marcar y marcado: índices de la paleta de la textura, 32 de alto. */\n")
        f.write("#define MODS_ANCHO %d\nstatic const u8 LETRAS_MODS[2][32 * MODS_ANCHO] = {\n" % letras[0][0].shape[1])
        for v, _ in letras:
            v = v.reshape(-1)
            f.write("    {\n")
            for i in range(0, v.size, 32):
                f.write("        " + ",".join(map(str, v[i:i + 32])) + ",\n")
            f.write("    },\n")
        f.write("};\n")
    if len(sys.argv) > 1:
        from PIL import Image
        i = Image.fromarray(np.vstack([m for _, m in letras]).astype(np.uint8), "RGBA")
        fondo = Image.new("RGBA", i.size, (90, 60, 110, 255))
        fondo.alpha_composite(i)
        fondo.resize((i.width * 3, i.height * 3)).save(sys.argv[1])
