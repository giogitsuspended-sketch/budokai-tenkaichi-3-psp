#!/usr/bin/env python3
"""Letreros nuevos de «PSP Settings» hechos con las letras de los que ya hay en Logic/psp/ajustes_letras.h, sin labelart.py ni el disco.

    python3 Scripts/letrero_de_letras.py <ajustes_letras.h> [muestra.png]

Cada letrero nuevo se compone cortando por los huecos entre letras. Se añade al final de cada textura (1, sin marcar; 3, marcada), así que en
ajustes.c van detrás de los demás. Se puede repetir: los que ya están no se añaden otra vez. Claude para mofazz.
"""
import re, sys
import numpy as np

# texto, fila y columna en la textura propia, y de dónde sale cada letra: letrero y columnas
NUEVOS = [("Movies", 7, 352, [("Mods", 0, 46), ("CPU Level", 104, 121), ("Filter", 21, 30), ("Menus", 29, 46), ("Menus", 82, 112)]),
          ("Full", 5, 368, [("Filter", 0, 20), ("Menus", 64, 82), ("Filter", 30, 38), ("CPU Level", 138, 160)]),
          ("Subtitles", 6, 336, [("Stick", 0, 21), ("Menus", 64, 82), ("Debug Info", 41, 60), ("Filter", 38, 51), ("Filter", 21, 30), ("Filter", 38, 51),
                                 ("Filter", 30, 38), ("CPU Level", 120, 137), ("Menus", 82, 112)]),
          ("Big", 5, 448, [("Back", 0, 22), ("Filter", 21, 30), ("Debug Info", 78, 104)])]
# los que cambian de sitio, para hacer hueco: fila y columna
MOVIDOS = {"Auto": (2, 432)}

ruta = sys.argv[1]
s = open(ruta, encoding="utf8").read()
filas = [list(map(int, m[:6])) + [m[6]] for m in
         (re.match(r"\s*\{ (\d+), (\d+), (\d+), (\d+), (\d+), (\d+) \}, /\* (.*) \*/", l).groups() for l in s.split("\n") if l.startswith("    { "))]
datos = np.array([int(x) for x in re.findall(r"\d+", s[s.index("LETRAS[] = {") + 12:])], np.uint8)


for f in filas:
    if f[6] in MOVIDOS:
        f[2], f[3] = MOVIDOS[f[6]][1], MOVIDOS[f[6]][0] * 32


def dibujo(f):
    return datos[f[5]:f[5] + f[4] * 32].reshape(32, f[4])


for tex in (1, 3):
    de = {f[6]: f for f in filas if f[0] == tex}
    fin = max(i for i, f in enumerate(filas) if f[0] == tex) + 1
    for texto, fila, x, piezas in NUEVOS:
        if texto in de:
            continue
        g = np.concatenate([dibujo(de[p])[:, a:b] for p, a, b in piezas], 1)
        ancho = (g.shape[1] + 15) // 16 * 16
        vacio = dibujo(de["Mods"])[0, 0]
        q = np.full((32, ancho), vacio, np.uint8)
        q[:, :g.shape[1]] = g
        assert x + ancho <= 512, (texto, ancho)
        filas.insert(fin, [tex, int(vacio), x, fila * 32, ancho, len(datos), texto])
        fin += 1
        datos = np.concatenate([datos, q.reshape(-1)])
        print(tex, texto, ancho)
with open(ruta, "w", encoding="utf8", newline="\n") as f:
    f.write("/* Lo escribe Scripts/generar_letras_ajustes.py, y detrás Scripts/letrero_de_letras.py. Índices de la paleta de la textura, filas de `ancho`, 32 de alto. */\n")
    f.write("static const struct { u8 textura, vacio; s16 x, y, ancho; s32 datos; } LETREROS[] = {\n")
    for a in filas:
        f.write("    { %d, %d, %d, %d, %d, %d }, /* %s */\n" % tuple(a))
    f.write("};\nstatic const u8 LETRAS[] = {\n")
    for i in range(0, len(datos), 32):
        f.write("    " + ",".join(map(str, datos[i:i + 32])) + ",\n")
    f.write("};\n")
if len(sys.argv) > 2:
    from PIL import Image
    t = [np.hstack([dibujo(f), np.zeros((32, 220 - f[4]), np.uint8)]) for f in filas if f[6] in ("Mods", "CPU Level", "Filter", "Menus", "Movies", "Full", "Subtitles", "Big", "Back")]
    Image.fromarray(np.vstack(t)).resize((660, 96 * len(t))).save(sys.argv[2])
