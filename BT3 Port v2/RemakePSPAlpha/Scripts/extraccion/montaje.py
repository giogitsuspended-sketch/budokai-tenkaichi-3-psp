#!/usr/bin/env python3
"""Junta varias imágenes en una sola hoja (cuadrícula), cada una reducida a un ancho fijo y con su rótulo.

    python3 montaje.py <salida.png> [--ancho 240] [--columnas 4] [--recorte x0,y0,x1,y1] img1 [rotulo1=]img2 ...

Un argumento "rotulo=ruta" pone ese rótulo; si no, el nombre del archivo.
"""
import argparse, os
from PIL import Image, ImageDraw

ap = argparse.ArgumentParser()
ap.add_argument("salida")
ap.add_argument("--ancho", type=int, default=240)
ap.add_argument("--columnas", type=int, default=4)
ap.add_argument("--recorte", default="")
ap.add_argument("--marco", default="", help="izq,arriba,der,abajo: píxeles a quitar de cada borde (ventana de PPSSPP: 9,63,9,17)")
ap.add_argument("imagenes", nargs="+")
a = ap.parse_args()
import glob
args = []
for arg in a.imagenes:   # un patrón con * se expande (ordenado); rótulo = nombre sin "_verificacion.png"
    if "*" in arg:
        args += ["%s=%s" % (os.path.basename(p).replace("_verificacion.png", ""), p) for p in sorted(glob.glob(arg))]
    else:
        args.append(arg)
tiles = []
for arg in args:
    rot, ruta = (arg.split("=", 1) if "=" in arg and not os.path.exists(arg) else (os.path.basename(arg), arg))
    im = Image.open(ruta).convert("RGB")
    if a.marco:
        l, t_, r, b = (int(v) for v in a.marco.split(","))
        im = im.crop((l, t_, im.width - r, im.height - b))
    elif a.recorte:
        im = im.crop(tuple(int(v) for v in a.recorte.split(",")))
    h = int(im.height * a.ancho / im.width)
    im = im.resize((a.ancho, h), Image.LANCZOS)
    t = Image.new("RGB", (a.ancho, h + 12), (20, 20, 20))
    t.paste(im, (0, 12))
    ImageDraw.Draw(t).text((3, 0), rot[:40], fill=(255, 255, 0))
    tiles.append(t)
cols = min(a.columnas, len(tiles))
rows = (len(tiles) + cols - 1) // cols
alto = max(t.height for t in tiles)
hoja = Image.new("RGB", (cols * a.ancho, rows * alto), (0, 0, 0))
for i, t in enumerate(tiles):
    hoja.paste(t, ((i % cols) * a.ancho, (i // cols) * alto))
hoja.save(a.salida)
print("->", a.salida, hoja.size, len(tiles), "imagenes")
