"""Los botones de la PSP para la pantalla de controles, dibujados sobre las teclas L1, L2, R1 y R2 del original.

Se conserva la tecla con su borde y su brillo: se borra solo lo escrito, repitiendo la columna lisa de su izquierda, y encima
se dibuja la letra o la cruceta con los colores más parecidos de la misma paleta.
"""

ANCHO_CELDA, ALTO_CELDA = 48, 40
LISA = 15                               # columna de la tecla sin letras
BORRAR = (16, 34, 14, 27)               # x0, x1, y0, y1 de lo escrito, dentro de la celda
MUESTRAS = 6                            # por lado de cada píxel, para suavizar los bordes

_R = [(21.4, 25.2, 21.4, 16), (21.4, 16.2, 25.2, 16.2), (25.2, 16.2, 27.4, 17.6), (27.4, 17.6, 27.4, 19.6), (27.4, 19.6, 25.2, 21),
      (25.2, 21, 21.4, 21), (24.6, 21, 27.8, 25.2)]
_L = [(21.8, 16, 21.8, 25.2), (21.8, 25.2, 28, 25.2)]


def tecla_de_texto(pix, paleta, otra=None, flecha=None):
    """Una tecla de las que van dentro de los textos («L1», 32 x 32, un índice por texel), con solo la primera letra de `otra` (o de ella misma),
    centrada, o con una flecha de la cruceta: "arriba" o "abajo". Devuelve los índices."""
    claro = lambda c: min(paleta[c * 4:c * 4 + 3]) > 0x58 and paleta[c * 4 + 3] > 0xE0  # noqa: E731

    def letras(p):
        # columnas con algo claro, sin contar el borde de la tecla; la letra acaba en la primera sin nada
        x0 = next(x for x in range(6, 24) if any(claro(p[y * 32 + x]) for y in range(13, 19)))
        x1 = next(x for x in range(23, 6, -1) if any(claro(p[y * 32 + x]) for y in range(13, 19)))
        return x0, next(x for x in range(x0, x1) if not any(claro(p[y * 32 + x]) for y in range(12, 20))), x1

    filas, sale = range(11, 21), bytearray(pix)
    x0, _, x1 = letras(pix)
    for y in range(10, 23):                 # con el borde oscuro de las letras
        sale[y * 32 + x0 - 1:y * 32 + x1 + 3] = bytes([pix[y * 32 + x0 - 2]]) * (x1 + 4 - x0)
    if flecha:
        blanco = max(range(16), key=lambda c: (paleta[c * 4 + 3] > 0xE0) * sum(paleta[c * 4:c * 4 + 3]))
        centro = (x0 + x1 + 1) // 2
        for k in range(6):
            y = 13 + k if flecha == "arriba" else 18 - k
            sale[y * 32 + centro - 1 - k:y * 32 + centro + 1 + k] = bytes([blanco]) * (2 * k + 2)
        return bytes(sale)
    de = pix if otra is None else otra
    a, b, _ = letras(de)
    ini = (x0 + x1 + 1 - (b - a)) // 2
    for y in filas:
        for x in range(a, b):
            if de[y * 32 + x] != de[y * 32 + a - 1]:
                sale[y * 32 + ini + x - a] = de[y * 32 + x]
    return bytes(sale)


def _segmentos(trazos, medio):
    def dentro(x, y):
        for x0, y0, x1, y1 in trazos:
            dx, dy = x1 - x0, y1 - y0
            t = max(0, min(1, ((x - x0) * dx + (y - y0) * dy) / (dx * dx + dy * dy)))
            if (x - x0 - t * dx) ** 2 + (y - y0 - t * dy) ** 2 <= medio * medio:
                return True
        return False
    return dentro


def _brazo(cual, encendido):
    """Un brazo de la cruceta, desde el centro (24.5, 20.5). Los píxeles son algo más anchos que altos. El encendido es más ancho y acaba
    en punta de flecha: en la pantalla de la PSP la tecla entera mide 26 x 13 píxeles, y con los cuatro iguales no se distingue."""
    cx, cy = 24.5, 20.5

    def dentro(x, y):
        x, y = (x - cx) * 1.167, y - cy
        if cual in ("izquierda", "derecha"):
            x, y = y, x
        if cual in ("arriba", "izquierda"):
            y = -y
        if encendido:
            return 0.2 <= y <= 6.6 and abs(x) <= (6.6 - y) * 0.95
        return 0.9 <= y <= 5.6 and abs(x) <= min(1.9, y - 0.2)
    return dentro


def _capas(icono):
    """[(forma, gris)]: dónde se pinta y con qué gris."""
    if icono == "L":
        return [(_segmentos(_L, 0.8), 255)]
    if icono == "R":
        return [(_segmentos(_R, 0.8), 255)]
    if icono in ("arriba", "abajo"):
        return [(_brazo(b, b == icono), 255 if b == icono else 125) for b in ("arriba", "abajo", "izquierda", "derecha")]
    raise ValueError("icono desconocido: %s" % icono)


def poner_iconos(pix, paleta, ancho, alto, celdas):
    """Cambia en el sitio los índices `pix` (uno por texel, por filas). celdas: {(x, y de la celda): icono}."""
    opacos = [i for i in range(256) if paleta[4 * i + 3] >= 0xF0]

    def parecido(gris):
        return min(opacos, key=lambda i: sum((c - gris) ** 2 for c in paleta[4 * i:4 * i + 3]))

    for (cx, cy), icono in celdas.items():
        capas = _capas(icono)
        if cx + ANCHO_CELDA > ancho or cy + ALTO_CELDA > alto:
            raise ValueError("la celda (%d, %d) se sale de la textura" % (cx, cy))
        x0, x1, y0, y1 = BORRAR
        for y in range(y0, y1):
            fila = (cy + y) * ancho + cx
            liso = pix[fila + LISA]
            fondo = paleta[4 * liso]
            for x in range(x0, x1):
                cubre = [sum(f(x + (i + .5) / MUESTRAS, y + (j + .5) / MUESTRAS)
                             for i in range(MUESTRAS) for j in range(MUESTRAS)) / MUESTRAS ** 2 for f, _ in capas]
                if any(cubre):
                    gris = fondo * (1 - min(1, sum(cubre))) + sum(c * g for c, (_, g) in zip(cubre, capas))
                    pix[fila + x] = parecido(gris)
                else:
                    pix[fila + x] = liso
