#!/usr/bin/env python3
"""Letreros de la página «PSP Settings» (Logic/psp/ajustes.c), con el estilo de las letras de las opciones.

    python3 Scripts/generar_letras_ajustes.py <carpeta con labelart.py> [salida.h]
    python3 Scripts/generar_letras_ajustes.py <carpeta con labelart.py> --video [salida.h]     los de la página «Video»
    python3 Scripts/generar_letras_ajustes.py <carpeta con labelart.py> --versus [salida.h]    los de «1P VS 2P»

Los dibuja labelart.py, del port de Vita (port/vita/tools, AGPL-3.0), con la fuente DejaVu Sans Bold. De BT3Assets solo salen los
colores: los de cada fila de «Vibration» y la paleta de su textura. El resultado son índices de esa paleta: no lleva dibujos del disco.
Hace falta numpy, scipy y Pillow. Claude para mofazz.
"""
import os, struct, sys
import numpy as np

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
MENU = os.path.join(RAIZ, "BT3Assets/psp/assets/menu")
SECCION, TEXTURAS, ESTILO = 16, (1, 3), 128
# en qué fila (de 32) va cada letrero: el primero, en la del juego (la de «Vibration», la 4 de la textura de 512 x 256); los demás, en
# unas texturas propias del mismo tamaño y con la misma paleta (ajustes.c). En la del juego, además de esa, solo hay tres libres.
LETREROS = [("PSP Settings", 4), ("Menus", 0), ("Clashes", 0), ("Unlock All", 0), ("Mods", 0), ("16:9", 1), ("4:3", 1), ("Stick", 1),
            ("Square", 1), ("ON", 1), ("OFF", 1), ("Back", 2), ("CPU Level", 2), ("Normal", 2), ("Hard", 2), ("Extreme", 3), ("Filter", 3),
            ("CRT", 3), ("PS2", 3), ("Clock", 3), ("222 MHz", 4), ("333 MHz", 4), ("443 MHz", 4), ("Debug Info", 5), ("64 MB Mode", 5), ("Username", 6), ("Frame Rate", 6), ("Auto", 2),
            ("30 FPS", 7), ("Auto Save", 7), ("Blur", 7)]
# los de la página «Video», en otra textura propia, de 512 x 128: cada uno, en la primera fila donde quepa
VIDEO = [(t, None) for t in ("Video", "Preset", "Framerate", "Intro", "Fidelity", "Performance", "60 FPS", "Custom", "Outline", "Shadows", "Aura", "Glare",
                             "Effects", "Quality", "High", "Low")]
# los de «1P VS 2P» en Versus Menu (Logic/psp/versus.c): uno por fila de una textura de 512 x 256, con los colores de «Single Battle»
VERSUS = [("Local", 0), ("Online", 1), ("Create Room", 2), ("Join Room", 3), ("Room", 4)]


def textura(b, i, seccion=SECCION, alto=256):
    base = struct.unpack_from("<I", b, seccion * 4)[0] & ~3
    e = base + 0x20 + i * 0x40
    pix, clut = struct.unpack_from("<2I", b, e)
    t0, = struct.unpack_from("<Q", b, e + 0x30)
    w, h = 1 << (t0 >> 26 & 15), 1 << (t0 >> 30 & 15)
    assert (w, h, t0 >> 20 & 63) == (512, alto, 0x13)
    p = np.frombuffer(b, np.uint8, w * h, base + pix * 4 + 0x60)
    p = p.reshape(h // 8, w // 16, 8, 16).transpose(0, 2, 1, 3).reshape(h, w)
    return p, np.frombuffer(b, np.uint8, 1024, base + clut * 4 + 0x60).reshape(256, 4).copy()


def suavizar(filas):
    return {k: np.mean([filas[j] for j in (k - 1, k, k + 1) if j in filas], axis=0) for k in filas}


def dibujar(la, lista, propia, hueco=1.0, filas=4):
    """(textura, x, y, ancho, vacío, datos, texto) de cada letrero, y sus índices."""
    b = open(os.path.join(MENU, "%s_s01.bin" % ("a01c1" if propia == "versus" else "a01c6")), "rb").read()
    estilo = 0 if propia == "versus" else ESTILO
    fichas, datos = [], bytearray()
    for t in TEXTURAS:
        pix, pal = textura(b, 2 + t // 2, 8, 128) if propia == "versus" else textura(b, t)
        pal[:, 3] = (pal[:, 3].astype(int) + 1) // 2      # la escala de la PS2, con la que trabaja labelart
        rgba = pal[pix]
        relleno, borde = la.row_stats(rgba, estilo, estilo + 32)
        relleno = suavizar({k - estilo: v for k, v in relleno.items()})
        borde = suavizar({k - estilo: v for k, v in borde.items()})
        z = rgba[estilo:estilo + 32].astype(float)
        m = (z[..., 3] > 0) & (z[..., 3] <= 60)
        sombra = tuple(z[m][:, :3].mean(0)) if m.any() else (0, 0, 0)
        vacio = int(np.argmin(pal[:, 3].astype(int) * 1000 + pal[:, :3].astype(int).sum(1)))
        libre = [0] * 8
        for n, (texto, fila) in enumerate(lista):
            if n == 1 and not propia:
                libre = [0] * 8         # desde aquí, en la propia
            g = la.render(texto, 18, 4, 22, 256, 32, relleno, borde, sombra, tracking=0.5, xscale=hueco)
            q = la.quantize(g, pal)
            q[g[..., 3] < 1.0] = vacio
            if hueco != 1.0:        # labelart estrecha hacia el centro del texto: de vuelta a la izquierda
                q = np.roll(q, 1 - int(np.nonzero((q != vacio).any(0))[0].min()), 1)
            ancho = (int(np.nonzero((q != vacio).any(0))[0].max()) // 16 + 1) * 16
            if fila is None:
                fila = next(f for f in range(filas) if libre[f] + ancho <= 512)
            fichas.append((t, libre[fila], fila * 32, ancho, vacio, len(datos), texto))
            libre[fila] += ancho
            assert libre[fila] <= 512, texto
            # filas repetidas en cero no compensan: van tal cual, solo hasta el ancho del letrero
            datos += q[:, :ancho].astype(np.uint8).tobytes()
    return fichas, datos


def main():
    sys.path.insert(0, sys.argv[1])
    import labelart as la
    video, versus = "--video" in sys.argv, "--versus" in sys.argv
    resto = [a for a in sys.argv[2:] if a not in ("--video", "--versus")]
    propia = "video" if video else "versus" if versus else ""
    lista = VIDEO if video else VERSUS if versus else LETREROS
    salida = resto[0] if resto else os.path.join(RAIZ, "Logic/psp/ajustes_letras%s.h" % (propia and "_" + propia))
    fichas, datos = dibujar(la, lista, propia)
    with open(salida, "w", encoding="utf8", newline="\n") as f:
        f.write("/* Lo escribe Scripts/generar_letras_ajustes.py" + (" --" + propia if propia else "") + ". Índices de la paleta de la textura, filas de `ancho`, 32 de alto. */\n")
        f.write("static const Letrero LETREROS%s[] = {\n" % (propia and "_" + propia.upper()))
        for t, x, y, a, v, d, texto in fichas:
            f.write("    { %d, %d, %d, %d, %d, %d },%s/* %s */\n" % (t, v, x, y, a, d, " ", texto))
        f.write("};\nstatic const u8 LETRAS%s[] = {\n" % (propia and "_" + propia.upper()))
        for i in range(0, len(datos), 32):
            f.write("    " + ",".join(map(str, datos[i:i + 32])) + ",\n")
        f.write("};\n")
    print(salida, len(fichas), "letreros,", len(datos), "bytes")


if __name__ == "__main__":
    main()
