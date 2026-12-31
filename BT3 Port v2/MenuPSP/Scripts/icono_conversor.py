#!/usr/bin/env python3
"""El icono del conversor de Windows, sin el fondo blanco y con el dibujo hasta los bordes. Escrito por Claude.

    python3 icono_conversor.py <icono o imagen con fondo blanco> <salida.ico>

Lo blanco que toca el borde pasa a transparente (con el borde negro suavizado, sin cerco claro). En 64 y 48 puntos va solo el rótulo y de
32 para abajo solo el tres, que lo demás no se lee; en los grandes, el nombre de la consola va debajo en blanco con borde negro, para que se vea sobre cualquier fondo."""
import sys
import numpy as np
from PIL import Image, ImageFilter


def quitar_blanco(im):
    a = np.asarray(im.convert("RGB")).astype(np.float32)
    claro = a.min(axis=2)
    fuera = np.zeros(claro.shape, bool)
    fuera[0], fuera[-1], fuera[:, 0], fuera[:, -1] = True, True, True, True
    fuera &= claro > 200
    while True:                 # crece por lo blanco
        g = fuera.copy()
        g[1:] |= fuera[:-1]
        g[:-1] |= fuera[1:]
        g[:, 1:] |= fuera[:, :-1]
        g[:, :-1] |= fuera[:, 1:]
        g &= claro > 200
        if (g == fuera).all():
            break
        fuera = g
    cerca = np.asarray(Image.fromarray(fuera).convert("L").filter(ImageFilter.MaxFilter(5))) > 0
    alfa = np.where(fuera, 0.0, 255.0)
    gris = (a.max(axis=2) - claro) < 40
    borde = cerca & ~fuera & gris           # del negro del borde al blanco de fuera
    alfa[fuera | borde] = (255 - claro)[fuera | borde]
    alfa[alfa < 12] = 0
    a[fuera | borde] = 0
    return Image.fromarray(np.dstack([a, alfa]).astype(np.uint8), "RGBA")


def solo_el_tres(rotulo):
    """The 3 of the logo with a black border all around. It touches the black of the letters above, and cropping it there left its top cut flat."""
    w, h = rotulo.size
    g = 4
    caja = (round(w * 0.27), round(h * 0.60), round(w * 0.74), h)
    tres = rotulo.crop(caja)
    a = np.asarray(tres).astype(int)
    rojo = (a[:, :, 0] > 130) & (a[:, :, 1] < 110) & (a[:, :, 2] < 110)
    visto = np.zeros(rojo.shape, bool)                      # only what is joined to the middle of the 3
    y, x = max(zip(*np.nonzero(rojo)), key=lambda p: p[0])
    visto[y, x] = True
    while True:
        m = visto.copy()
        m[1:] |= visto[:-1]
        m[:-1] |= visto[1:]
        m[:, 1:] |= visto[:, :-1]
        m[:, :-1] |= visto[:, 1:]
        m &= rojo
        if (m == visto).all():
            break
        visto = m
    dentro = Image.fromarray(visto).convert("L").filter(ImageFilter.MaxFilter(3))       # and its thin white line
    margen = 8
    lleno = Image.new("L", (tres.width + 2 * margen, tres.height + 2 * margen))
    lleno.paste(dentro, (margen, margen))
    tam = (lleno.width * g, lleno.height * g)
    suave = lleno.resize(tam, Image.BICUBIC).filter(ImageFilter.GaussianBlur(g * 0.5)).point(lambda v: 255 if v > 127 else 0)
    borde = suave
    for _ in range(5):                                      # five times one point: rounder than a single square of ten
        borde = borde.filter(ImageFilter.MaxFilter(2 * g + 1)).filter(ImageFilter.GaussianBlur(g * 0.6)).point(lambda v: 255 if v > 127 else 0)
    color = Image.new("RGB", (lleno.width, lleno.height))
    color.paste(tres.convert("RGB"), (margen, margen))
    sal = Image.new("RGBA", tam)
    sal.paste((0, 0, 0, 255), (0, 0), borde)
    sal.paste(color.resize(tam, Image.BICUBIC).convert("RGBA"), (0, 0), suave)
    return sal.crop(sal.getbbox())


def main():
    im = Image.open(sys.argv[1])
    if im.format == "ICO":
        im = im.ico.getimage(max(im.ico.sizes()))
    im = quitar_blanco(im)
    filas = np.asarray(im)[:, :, 3].max(axis=1) > 0
    # el rótulo acaba en la primera fila vacía por debajo de la mitad; lo que sigue es el nombre de la consola
    corte = next(y for y in range(len(filas) // 2, len(filas)) if not filas[y])
    rotulo, abajo = im.crop((0, 0, im.width, corte)), im.crop((0, corte, im.width, im.height))
    rotulo, abajo = rotulo.crop(rotulo.getbbox()), abajo.crop(abajo.getbbox())
    sal = []
    for t in (256, 128, 64, 48, 32, 24, 16):
        g = 4                   # se monta en grande y se reduce al final
        lienzo = Image.new("RGBA", (t * g, t * g))
        alto = round(rotulo.height * t * g / rotulo.width)
        r = rotulo.resize((t * g, alto), Image.LANCZOS)
        if t <= 32:             # el tres solo: ahí no se lee nada más
            tres = solo_el_tres(rotulo)
            alto = round(tres.height * t * g / tres.width)
            r = tres.resize((t * g, alto), Image.LANCZOS)
        if t >= 128:
            sitio = t * g - alto
            letras = abajo.crop((0, 0, abajo.width, round(abajo.height * 0.58)))      # «PSP», sin la línea pequeña
            letras = letras.crop(letras.getbbox())
            al = round(sitio * 0.62)
            an = min(round(letras.width * al / letras.height), round(t * g * 0.86))
            al = round(letras.height * an / letras.width)
            m = Image.new("L", lienzo.size)
            m.paste(letras.getchannel("A").resize((an, al), Image.LANCZOS), ((t * g - an) // 2, t * g - al - round(sitio * 0.14)))
            m = m.filter(ImageFilter.MaxFilter(5))
            gordo = m.filter(ImageFilter.MaxFilter(2 * (t * g // 90) + 1))
            lienzo.paste((0, 0, 0, 255), (0, 0), gordo)
            lienzo.paste((255, 255, 255, 255), (0, 0), m)
            lienzo.alpha_composite(r, (0, 0))
        else:
            lienzo.alpha_composite(r, (0, (t * g - alto) // 2))
        f = lienzo.resize((t, t), Image.LANCZOS)
        if t < 64:
            c = f.filter(ImageFilter.UnsharpMask(0.6, 90, 0))
            c.putalpha(f.getchannel("A"))
            f = c
        sal.append(f)
    sal[0].save(sys.argv[2], sizes=[f.size for f in sal], append_images=sal[1:])


if __name__ == "__main__":
    main()
