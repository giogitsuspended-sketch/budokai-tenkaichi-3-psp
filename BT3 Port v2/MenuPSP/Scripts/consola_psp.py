"""La consola de la pantalla de controles, en lugar del mando de la PS2: la foto de MenuPSP/consola.png, un PNG con el fondo transparente.
Para poner otra basta con cambiar ese archivo; si no está, se queda el mando original.

La textura mide 128 x 128 y el menú la dibuja en 128 x 128 píxeles de la PSP (consola(), Logic/psp/bordes.c): un téxel por píxel, lo más
nítido que puede verse. Una foto más grande no se verá mejor en la consola.
"""
import os

FOTO = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "consola.png")
CAJA = (1, 20, 127, 110)                # x0, y0, x1, y1: hasta dónde llega la foto dentro de la textura
GAMMA, REALCE = 0.80, 90                # cuánto se aclara (1 = nada) y cuánto se realza, en %


def _aclarar(im):
    """A 126 píxeles de ancho una consola negra es una mancha: se suben los tonos oscuros y se realzan los bordes, sin tocar el blanco."""
    from PIL import Image, ImageFilter
    r, g, b, alfa = im.split()
    rgb = Image.merge("RGB", (r, g, b)).point([round(255 * (i / 255) ** GAMMA) for i in range(256)] * 3)
    rgb = rgb.filter(ImageFilter.UnsharpMask(radius=1.0, percent=REALCE, threshold=0))
    return Image.merge("RGBA", (*rgb.split(), alfa))


def _imagen():
    """RGBA del tamaño de la textura, con la consola centrada en CAJA y sin deformar cuando se vea en la PSP."""
    from PIL import Image
    im = Image.open(FOTO).convert("RGBA")
    alfa = im.split()[3]
    caja = alfa.point(lambda v: 255 if v > 8 else 0).getbbox()
    if caja is None or alfa.getextrema()[0] == 255:
        raise ValueError("consola.png tiene que ser un PNG con el fondo transparente")
    im = im.crop(caja)
    x0, y0, x1, y1 = CAJA
    k = min((x1 - x0) / im.width, (y1 - y0) / im.height)
    w = min(x1 - x0, max(1, round(im.width * k)))
    h = min(y1 - y0, max(1, round(im.height * k)))
    # con el alfa ya multiplicado, para que el color del fondo transparente no manche los bordes
    im = im.convert("RGBa").resize((w, h), Image.LANCZOS).convert("RGBA")
    im = _aclarar(im)
    sal = Image.new("RGBA", (128, 128), (0, 0, 0, 0))
    sal.paste(im, ((x0 + x1 - w) // 2, (y0 + y1 - h) // 2))
    return sal


def _a_256(im):
    """(índices, paleta de 0x400 bytes): k-medias sobre los colores con su alfa. El índice 0 es el transparente."""
    import numpy as np
    px = np.asarray(im, dtype=np.float64).reshape(-1, 4)
    visible = px[:, 3] >= 4
    uno, cual = np.unique(px[visible], axis=0, return_inverse=True)
    cual = cual.reshape(-1)
    peso = np.bincount(cual).astype(np.float64)
    v = np.concatenate([uno[:, :3] * uno[:, 3:] / 255, uno[:, 3:]], axis=1)
    if len(v) <= 255:
        centros = v.copy()
    else:                                                       # de cada vez, el color que peor se representa
        centros = v[[int(np.argmax(peso))]]
        lejos = ((v - centros[0]) ** 2).sum(1)
        while len(centros) < 255:
            centros = np.vstack([centros, v[int(np.argmax(lejos * np.sqrt(peso)))]])
            lejos = np.minimum(lejos, ((v - centros[-1]) ** 2).sum(1))
        for _ in range(12):
            de = ((v[:, None] - centros[None]) ** 2).sum(2).argmin(1)
            for i in range(len(centros)):
                m = de == i
                if m.any():
                    centros[i] = np.average(v[m], axis=0, weights=peso[m])
    de = ((v[:, None] - centros[None]) ** 2).sum(2).argmin(1)
    pix = np.zeros(len(px), dtype=np.uint8)
    pix[visible] = de[cual] + 1
    alfa = centros[:, 3:]
    color = np.concatenate([centros[:, :3] * 255 / np.maximum(alfa, 1), alfa], axis=1)
    paleta = bytes(4) + np.clip(np.rint(color), 0, 255).astype(np.uint8).tobytes()
    return pix.tobytes(), paleta.ljust(0x400, b"\0")


def consola(ancho, alto):
    """(índices por filas, paleta de 256 colores 8888) de la textura, o None si no hay foto."""
    if not os.path.exists(FOTO):
        return None
    if (ancho, alto) != (128, 128):
        raise ValueError("el mando no mide 128 x 128, sino %d x %d" % (ancho, alto))
    return _a_256(_imagen())
