#!/usr/bin/env python3
"""Los letreros de las páginas propias (PSP Settings, Video, 1P VS 2P) en otro idioma: letras.bin (Logic/psp/letreros.h). Escrito por Claude.

    python3 Scripts/letreros_idioma.py <carpeta con labelart.py> es [muestra.png]

Los textos, en Idiomas/<idioma>/letreros.txt: una línea «inglés<TAB>traducción». Sale en BT3Assets/idiomas/<idioma>/. Un letrero que no cabe se estrecha.
"""
import os, struct, sys
import numpy as np
from scipy import ndimage

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import generar_letras_ajustes as g
import generar_titulo_ajustes as t
import letras_idioma

# en el orden de los enum de ajustes.c; «Map Quality» va en el sitio de «Frame Rate», que ya no se usa
AJUSTES = [x for x, _ in g.LETREROS] + ["Text", "Full", "Subtitles", "Big"]
AJUSTES[AJUSTES.index("Frame Rate")] = "Map Quality"
VALORES = 190           # lo que cabe a la derecha de una fila, y a la izquierda
NOMBRES = 240


def cerca(m, d):
    """`binary_dilation` con un disco `d` de labelart (`disk`) o del título (`disco`), por distancias: sale lo mismo y tarda segundos, no minutos."""
    r = d.shape[0] // 2
    return ndimage.distance_transform_edt(~m) ** 2 <= r * r + r * 0.5 + 1e-6 if m.any() else m.copy()


def dentro(m, d):
    """Lo mismo con `binary_erosion`: fuera de la imagen no hay letra."""
    r = d.shape[0] // 2
    return (ndimage.distance_transform_edt(np.pad(m, 1)) ** 2 > r * r + r * 0.5 + 1e-6)[1:-1, 1:-1]


def main():
    la_dir, idioma = sys.argv[1:3]
    sys.path.insert(0, la_dir)
    import labelart as la
    raiz = g.RAIZ
    la.FONT = t.FUENTE = letras_idioma.DEJAVU + "DejaVuSans-Bold.ttf"
    g.MENU = letras_idioma.MENU
    la.dilate = lambda m, r: cerca(m, la.disk(r))
    t.binary_dilation, t.binary_erosion = cerca, dentro
    de_uno_en_uno = la.quantize

    def quantize(region, colores):          # cada color distinto, una sola vez
        u, cual = np.unique(region.reshape(-1, 4), axis=0, return_inverse=True)
        return de_uno_en_uno(u[None], colores)[0][cual.ravel()].reshape(region.shape[:2])
    la.quantize = quantize
    if idioma in letras_idioma.SIN_DEJAVU:
        la.ImageFont = t.ImageFont = letras_idioma.Sustituta(idioma)
        por_mayuscula, parte = la.font_for_cap, letras_idioma.SIN_DEJAVU[idioma]
        la.font_for_cap = lambda alto: por_mayuscula(alto * parte)
    tr = dict(l.rstrip("\n").split("\t") for l in open(os.path.join(raiz, "Idiomas", idioma, "letreros.txt"), encoding="utf8") if "\t" in l)
    # letra a letra; en hindi, sílaba a sílaba
    tr = {k: letras_idioma.silabas(x) for k, x in tr.items()}
    falta = [x for x in AJUSTES + [x for x, _ in g.VIDEO] + [x for x, _ in g.VERSUS] if x not in tr]
    if falta:
        sys.exit("sin traducir: " + ", ".join(falta))
    grupos, letras = [], bytearray()
    for propia, lista, filas in (("", [(tr[AJUSTES[0]], 4)] + [(tr[x], None) for x in AJUSTES[1:]], 8), ("video", [(tr[x], None) for x, _ in g.VIDEO], 4),
                                 ("versus", [(tr[x], f) for x, f in g.VERSUS], 8)):
        for estrecho in (1.0, 0.95, 0.9, 0.85, 0.8, 0.75, 0.7):
            try:
                fichas, datos = g.dibujar(la, lista, propia, estrecho, filas)
                break
            except (StopIteration, AssertionError):
                continue
        else:
            sys.exit("no caben los de " + (propia or "ajustes"))
        print(propia or "ajustes", "al %d %%" % (estrecho * 100), "el mayor", max(f[3] for f in fichas))
        grupos.append([(f[0], f[4], f[1], f[2], f[3], f[5] + len(letras)) for f in fichas])
        letras += datos
    pal, tit = t.dibujar(tr[AJUSTES[0]])
    salida = os.path.join(letras_idioma.TRABAJO, idioma)
    os.makedirs(salida, exist_ok=True)
    with open(os.path.join(salida, "letras.bin"), "wb") as f:
        f.write(b"LTR1" + struct.pack("<3I2HI", *map(len, grupos), tit.shape[1], tit.shape[0], len(letras)))
        for x in grupos:
            for q in x:
                f.write(struct.pack("<2B3hi", *q))
        f.write(letras + pal.astype(np.uint8).tobytes() + tit.astype(np.uint8).tobytes())
        print("letras.bin", f.tell(), "bytes")


if __name__ == "__main__":
    main()
