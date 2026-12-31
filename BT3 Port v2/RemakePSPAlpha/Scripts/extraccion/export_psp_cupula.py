#!/usr/bin/env python3
"""Hornea las cúpulas de cielo más pesadas en menos texturas, con los formatos BT3C / BT3T de siempre (no es del juego: ahorra RAM).

    python3 export_psp_cupula.py <carpeta con e<NN>_cielo*.bin> <carpeta salida> [escenario = 5]

Va detrás de export_psp_cielo.py (lo llama exportar_todo.py) y lee sus archivos; si ya están horneados, no hace nada. El port no cambia.
La cámara no está en el centro de la cúpula, así que la malla conserva la forma de la del juego: con un cubo de caras planas el
horizonte se doblaba en las esquinas. Lo que está cerca (soles, lunas) y las nubes que se mueven (grupo 3) siguen aparte.
- 5 (Kami's Lookout): cielo, mar y anillo de nubes, en dos franjas de 180 grados para el horizonte, una vista desde arriba para el
  mar y otra para lo alto del cielo, sobre decágonos con el mismo perfil.
- CAPAS: a la cúpula (sus dos primeras texturas, media vuelta cada una) se le pintan encima las capas de nubes fijas; la malla no cambia.
- MENORES: solo se reduce la textura.
Todas las texturas de la cúpula quedan en 256 x 256 (elegido por el usuario el 25-12-2026).
"""
import os, struct, sys
import numpy as np

import rapido
from PIL import Image

MUESTRAS = 2    # por eje y texel
LADOS = 10
SOL = 3         # entrada de su textura
# escenario: (piezas que trae el original, entradas que se pintan en la cúpula, {entrada que se reduce: tamaño})
# 7: la capa de nubes quietas. 24: las nubes que rodean la luna, y la luna, que en pantalla mide unos 40 px
# escenario: tamaño de la entrada 0. 16 (Outer Space): un fondo azul muy difuso
MENORES = {16: (256, 256)}
CAPAS = {7: (6, (2,), {}), 24: (6, (3,), {2: (128, 128)})}
# perfil (radio de la esquina, altura): del fondo del mar al cenit. Son puntos de la malla del juego; entre el mar y el borde sigue
# al anillo de nubes, que tapa el mar y es lo que se ve moverse junto al horizonte
MAR = [(0, -598.7), (349, -495.7), (698, -392.6)]
FRANJA = [(698, -392.6), (821, -159.7), (1042, -91.1), (925, 15.2), (710, 129.8), (385, 211.5)]
ALTO = [(385, 211.5), (190, 230.9), (0, 250.3)]
FILAS = (92, 64, 24, 30, 44)    # texeles (de 254) de cada tramo de la franja: más donde está el anillo de nubes
TAM_FRANJA, TAM_MAR, TAM_ALTO = (256, 256), (256, 256), (128, 128)


def entrada(t, i):
    w, h, b, f, c, px, pl = struct.unpack_from("<2H2BH2I", t, 16 + i * 16)
    r = np.frombuffer(t, np.uint8, w * h * b // 8, px)
    if b == 4:
        r = np.stack([r & 15, r >> 4], 1).ravel()
    p = np.frombuffer(t, np.uint8, 1 << (b + 2), pl).reshape(-1, 4) if pl else entrada(t, 0)[1]
    return r.reshape(h, w), p


def muestra(img, u, v):
    """Bilineal con repetición, como el GE; antes de mezclar pasa los índices por la paleta."""
    ix, pal = img
    h, w = ix.shape
    x, y = u * w - 0.5, v * h - 0.5
    x0, y0 = np.floor(x).astype(int), np.floor(y).astype(int)
    fx, fy = (x - x0)[:, None], (y - y0)[:, None]
    c = lambda a, b: pal[ix[b % h, a % w]].astype(np.float32)
    return (c(x0, y0) * (1 - fx) + c(x0 + 1, y0) * fx) * (1 - fy) + (c(x0, y0 + 1) * (1 - fx) + c(x0 + 1, y0 + 1) * fx) * fy


def color(d, piezas):
    """El color de la cúpula del juego en las direcciones `d` desde el centro, y cuántas no dan en ninguna pieza."""
    c, sin = capas(d, piezas)
    return c[:, :3], sin


def capas(d, piezas):
    """Las `piezas` una sobre otra: color ya multiplicado por su alfa, y alfa (0..1)."""
    d = d / np.linalg.norm(d, axis=1, keepdims=True)
    out, visto = np.zeros((len(d), 4), np.float32), np.zeros(len(d), bool)
    for img, vs in piezas:
        hecho = np.zeros(len(d), bool)   # una pieza no se tapa a sí misma
        for tri in vs:
            p = tri["p"].astype(float)
            q = p / np.linalg.norm(p, axis=1, keepdims=True)
            c = q.sum(0)
            c /= np.linalg.norm(c)
            k = np.nonzero(d @ c >= min(q @ c) - 1e-4)[0]
            k = k[~hecho[k]]
            if not len(k) or abs(np.linalg.det(p)) < 1e-9:
                continue
            b = d[k] @ np.linalg.inv(p)        # d = b0 p0 + b1 p1 + b2 p2
            w = b.sum(1)
            ok = (b >= -1e-5 * np.abs(b).max(1, keepdims=True)).all(1) & (w > 0)
            k, b = k[ok], b[ok] / w[ok][:, None]
            if not len(k):
                continue
            uv = b @ tri["uv"].astype(float)
            col = muestra(img, uv[:, 0], uv[:, 1]) * (b @ tri["c"].astype(float)) / 255
            a = np.clip(col[:, 3:] / 255, 0, 1)
            out[k] = out[k] * (1 - a) + np.concatenate([col[:, :3] * a, a], 1)
            hecho[k] = True
        visto |= hecho
    return out, int((~visto).sum())


def anillo(radio, alto, fase):
    """2 x LADOS puntos del decágono: esquinas y mitades de lado."""
    a = fase + np.arange(LADOS) * 2 * np.pi / LADOS
    e = np.stack([np.sin(a) * radio, np.full(LADOS, alto), np.cos(a) * radio], 1)
    return np.stack([e, (e + np.roll(e, -1, 0)) / 2], 1).reshape(-1, 3)


def tapa(perfil, tam, fase):
    """Una tapa vista en vertical: triángulos (puntos, texeles)."""
    r = max(p[0] for p in perfil)
    n = 2 * LADOS
    t = lambda p: np.stack([p[..., 0], p[..., 2]], -1) / r * (tam[0] / 2 - 1) + tam[0] / 2
    an = [anillo(x, y, fase) for x, y in perfil]
    tri = []
    for a, b in zip(an, an[1:]):
        for i in range(n):
            j = (i + 1) % n
            tri += [c for c in ([a[i], b[i], b[j]], [a[i], b[j], a[j]]) if np.linalg.norm(np.cross(c[1] - c[0], c[2] - c[0])) > 1e-6]
    tri = np.array(tri)
    return tri, t(tri)


def franja(mitad, fase):
    an = [anillo(x, y, fase) for x, y in FRANJA]
    x = 1 + np.arange(LADOS + 1) / LADOS * (TAM_FRANJA[0] - 2)
    y = 1 + np.concatenate([[0], np.cumsum(FILAS)]) / 254 * (TAM_FRANJA[1] - 2)
    tri, tex = [], []
    for f in range(len(an) - 1):
        for i in range(LADOS):
            c, e = mitad * LADOS + i, (mitad * LADOS + i + 1) % (2 * LADOS)
            a, b, g, h = ((an[f][c], (x[i], y[f])), (an[f][e], (x[i + 1], y[f])), (an[f + 1][c], (x[i], y[f + 1])), (an[f + 1][e], (x[i + 1], y[f + 1])))
            for t in ((a, b, g), (g, b, h)):
                tri.append([p[0] for p in t])
                tex.append([p[1] for p in t])
    return np.array(tri), np.array(tex)


def hornear(tri, tex, tam, piezas):
    c, sin = hornear_capas(tri, tex, tam, piezas)
    return c[..., :3], sin


def texeles(tri, tex, tam):
    """El valor de `tri` (por vértice) en cada muestra de la textura."""
    """Cada texel, en el punto de la malla que lo enseña. Los de fuera (el borde) siguen el plano del triángulo más cercano."""
    w, h = tam
    X, Y = np.meshgrid((np.arange(w * MUESTRAS) + 0.5) / MUESTRAS, (np.arange(h * MUESTRAS) + 0.5) / MUESTRAS)
    q = np.stack([X.ravel(), Y.ravel(), np.ones(X.size)], 1)
    mejor, p = np.full(len(q), -np.inf), np.zeros((len(q), tri.shape[2]))
    for t, u in zip(tri, tex):
        if abs(np.linalg.det(np.concatenate([u, np.ones((3, 1))], 1))) < 1e-3:
            continue  # sin área en la textura: no enseña ningún texel
        b = q @ np.linalg.inv(np.concatenate([u, np.ones((3, 1))], 1))
        m = np.minimum(np.minimum(b[:, 0], b[:, 1]), b[:, 2])       # b.min(1), much faster
        k = m > mejor
        mejor[k], p[k] = m[k], b[k] @ t
    return p


def media(c, tam):
    return c.reshape(tam[1], MUESTRAS, tam[0], MUESTRAS, -1).mean((1, 3))


def hornear_capas(tri, tex, tam, piezas):
    c, sin = capas(texeles(tri, tex, tam), piezas)
    return media(c, tam), sin


TIPO = np.dtype([("uv", "<f4", 2), ("c", "u1", 4), ("p", "<f4", 3)])


def leer(ent, esc=5):
    d = open(os.path.join(ent, "e%02d_cielo.bin" % esc), "rb").read()
    t = open(os.path.join(ent, "e%02d_cielo_tex.bin" % esc), "rb").read()
    lotes = []
    for i in range(struct.unpack_from("<I", d, 8)[0]):
        g, e, _, n, off, _ = struct.unpack_from("<2BH3I", d, 16 + i * 16)
        lotes.append((g, e, np.frombuffer(d, TIPO, n, off)))
    return d, t, lotes, [(entrada(t, e), v.reshape(-1, 3)) for g, e, v in lotes if g == 0]


def paleta(rgb):
    """Imagen de 256 colores: índices y paleta."""
    q = Image.fromarray(np.clip(rgb + 0.5, 0, 255).astype(np.uint8)).quantize(256, Image.Quantize.MEDIANCUT, dither=Image.Dither.FLOYDSTEINBERG)
    pal = np.full((256, 4), 255, np.uint8)
    p = np.array(q.getpalette()[:768], np.uint8).reshape(-1, 3)
    pal[:len(p), :3] = p
    return np.array(q, np.uint8).tobytes(), pal.tobytes()


def paleta_fina(rgb):
    """Como `paleta`, sin perder los tonos escasos (una nube blanca en un cielo oscuro): cada color cuenta por la raíz de sus píxeles.
    Los 256 se afinan con k-medias y la imagen se trama."""
    im = np.clip(rgb, 0, 255)
    u, n = np.unique((im / 4 + 0.5).astype(np.int64) @ [65536, 256, 1], return_counts=True)
    c = np.stack([u >> 16, u >> 8 & 255, u & 255], 1) * 4.0
    w = np.sqrt(n)
    tira = np.repeat(np.clip(c, 0, 255).astype(np.uint8), np.maximum(w.astype(int), 1), 0)
    q = Image.fromarray(tira[None]).quantize(256, Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
    pal = np.array(q.getpalette()[:768], float).reshape(-1, 3)
    cerca = lambda x: ((x ** 2).sum(1)[:, None] - 2 * x @ pal.T + (pal ** 2).sum(1)).argmin(1)
    for _ in range(12):
        k = cerca(c)
        t = np.bincount(k, w, len(pal))
        for e in range(3):
            pal[:, e] = np.where(t > 0, np.bincount(k, w * c[:, e], len(pal)) / np.maximum(t, 1e-9), pal[:, e])
    pal = np.clip(pal + 0.5, 0, 255).astype(np.uint8)
    pal = np.concatenate([pal, np.repeat(pal[-1:], 256 - len(pal), 0)])
    # difusión de error (Floyd-Steinberg) con el color exacto y a medias: la de Pillow redondea los colores y deja grano
    pf, (h, w) = pal.astype(np.float32), im.shape[:2]
    ix, e = np.zeros((h, w), np.uint8), np.zeros((h + 1, w + 2, 3), np.float32)
    rap = rapido.lib()
    if rap and im.dtype == np.float64:
        fila = np.ascontiguousarray(im)
        rap.tramar(fila.ctypes.data, w, h, pf.ctypes.data, len(pf), e.ctypes.data, ix.ctypes.data)
        h = 0               # done
    for y in range(h):
        for x in range(w):
            c = im[y, x] + e[y, x + 1]
            d = pf - c
            k = int((d * d).sum(1).argmin())
            ix[y, x] = k
            q = d[k] * (-0.6 / 16)
            e[y, x + 2] += q * 7
            e[y + 1, x] += q * 3
            e[y + 1, x + 1] += q * 5
            e[y + 1, x + 2] += q
    print("  error medio de color: %.2f" % np.abs(pal[ix] - im).mean())
    return ix.tobytes(), np.concatenate([pal, np.full((256, 1), 255, np.uint8)], 1).tobytes()


def con_alfa(rgba):
    """Imagen de 256 colores con alfa (los colores, sin multiplicar): los 256 se eligen juntos."""
    im = Image.fromarray(np.clip(rgba + 0.5, 0, 255).astype(np.uint8), "RGBA").quantize(256, Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE)
    pal = np.zeros((256, 4), np.uint8)
    p = np.array(im.getpalette("RGBA"), np.uint8).reshape(-1, 4)
    pal[:len(p)] = p
    return np.array(im, np.uint8).tobytes(), pal.tobytes()


def kami(lotes, piezas):
    piezas = [x for x, (g, e, _) in zip(piezas, [l for l in lotes if l[0] == 0]) if e != SOL]
    borde = np.concatenate([v["p"].reshape(-1, 3) for _, v in piezas])
    borde = borde[np.hypot(borde[:, 0], borde[:, 2]) > 1035][0]
    fase = np.arctan2(borde[0], borde[2])
    texturas, nuevos = [], []
    for nombre, (tri, tex), tam in (("franja_0", franja(0, fase), TAM_FRANJA), ("franja_1", franja(1, fase), TAM_FRANJA),
                                    ("mar", tapa(MAR, TAM_MAR, fase), TAM_MAR), ("alto", tapa(ALTO, TAM_ALTO, fase), TAM_ALTO)):
        c, sin = hornear(tri, tex, tam, piezas)
        o = np.zeros(len(tri) * 3, TIPO)
        o["uv"] = tex.reshape(-1, 2) / tam
        o["c"] = 255
        o["p"] = tri.reshape(-1, 3)
        nuevos.append((0, len(texturas), o))
        texturas.append((*tam, 8, 256, *paleta_fina(c)))
        print(nombre, tam, len(tri), "triángulos; muestras sin cúpula:", sin)
    return texturas, nuevos, {0, 1, 2, 4}


def reducir(rgb, tam):
    h, w = rgb.shape[:2]
    return rgb.reshape(tam[1], h // tam[1], tam[0], w // tam[0], -1).mean((1, 3))


def solo_reducir(esc, t, lotes):
    ix, pal = entrada(t, 0)
    tam = MENORES[esc]
    return ([(*tam, 8, 256, *paleta_fina(reducir(pal[ix][..., :3].astype(np.float32), tam)))],
            [(0, 0, v) for g, e, v in lotes if g == 0 and e == 0], {0})


def pintar_capas(esc, t, lotes, piezas):
    _, fuera, menores = CAPAS[esc]
    encima = [x for x, (g, e, _) in zip(piezas, [l for l in lotes if l[0] == 0]) if e in fuera]
    texturas, nuevos = [], []
    for e in (0, 1):
        ix, pal = entrada(t, e)
        v = next(v for g, x, v in lotes if g == 0 and x == e).reshape(-1, 3)
        tam = ix.shape[::-1]
        x = texeles(np.concatenate([v["p"], v["c"]], 2).astype(float), v["uv"].astype(float) * tam, tam)
        c = media(capas(x[:, :3], encima)[0], tam)
        # la base, texel a texel (no se vuelve a muestrear), por su color de vértice, que pasa a la textura: si se quedara en la
        # malla teñiría también las nubes pintadas
        rgb = pal[ix][..., :3] * np.clip(media(x[:, 3:6], tam) / 255, 0, 1) * (1 - c[..., 3:]) + c[..., :3]
        v = v.copy()
        v["c"] = 255
        # medio texel hacia dentro: en el juego el filtro mezcla los dos extremos de la imagen y se ve una raya vertical
        rgb, tam = reducir(rgb, (256, 256)), (256, 256)
        v["uv"] = np.clip(v["uv"], 0.5 / np.array(tam), 1 - 0.5 / np.array(tam))
        nuevos.append((0, len(texturas), v.reshape(-1)))
        texturas.append((*tam, 8, 256, *paleta_fina(rgb)))
    for e, tam in menores.items():
        img = entrada(t, e)
        v = next(v for g, x, v in lotes if g == 0 and x == e).reshape(-1, 3)
        # las capas pintadas iban encima de esta pieza: sobre su color, y su alfa igual
        c, _ = hornear_capas(v["p"].astype(float), v["uv"].astype(float) * tam, tam, encima)
        n = img[0].shape[1] // tam[0]
        px = img[1][img[0]].astype(np.float32).reshape(tam[1], n, tam[0], n, 4)
        a = px[..., 3:].mean((1, 3))
        rgb = (px[..., :3] * px[..., 3:]).sum((1, 3)) / np.maximum(px[..., 3:].sum((1, 3)), 1)
        rgb = rgb * (1 - c[..., 3:]) + c[..., :3]
        nuevos.append((0, len(texturas), v.reshape(-1)))
        texturas.append((*tam, 8, 256, *con_alfa(np.concatenate([rgb, a], 2))))
    return texturas, nuevos, {0, 1, *fuera, *menores}


def main():
    ent, sal, esc = sys.argv[1], sys.argv[2], int(sys.argv[3]) if len(sys.argv) > 3 else 5
    d, t, lotes, piezas = leer(ent, esc)
    if esc in MENORES:
        hecha = entrada(t, 0)[0].shape[::-1] == MENORES[esc]
    else:
        hecha = struct.unpack_from("<I", t, 8)[0] != (7 if esc == 5 else CAPAS[esc][0]) or (esc == 5 and entrada(t, 0)[0].shape != (512, 512)) \
            or (esc in CAPAS and not any(e in CAPAS[esc][1] and g == 0 for g, e, _ in lotes))
    if hecha:
        print("e%02d: ya estaba horneada" % esc)
        return
    antes = [os.path.getsize(os.path.join(ent, f % esc)) for f in ("e%02d_cielo.bin", "e%02d_cielo_tex.bin")]
    texturas, nuevos, hechas = kami(lotes, piezas) if esc == 5 else solo_reducir(esc, t, lotes) if esc in MENORES \
        else pintar_capas(esc, t, lotes, piezas)
    # lo demás, tal cual, con sus texturas detrás
    lugar = {}
    for g, e, v in lotes:
        if g == 0 and e in hechas:
            continue
        if e not in lugar:
            w, h, b, f, c, px, pl = struct.unpack_from("<2H2BH2I", t, 16 + e * 16)
            lugar[e] = len(texturas)
            pl = pl or struct.unpack_from("<I", t, 28)[0]
            texturas.append((w, h, b, c or 1 << b, t[px:px + w * h * b // 8], t[pl:pl + (4 << b)]))
        nuevos.append((g, lugar[e], v))
    a16 = lambda b: b + b"\0" * (-len(b) % 16)
    cab, datos = b"", b""
    ini = 16 + 16 * len(texturas)
    for w, h, b, c, px, pl in texturas:
        cab += struct.pack("<2H2BH2I", w, h, b, 0, c, ini + len(datos), ini + len(datos) + len(a16(px)))
        datos += a16(px) + a16(pl)
    open(os.path.join(sal, "e%02d_cielo_tex.bin" % esc), "wb").write(b"BT3T" + struct.pack("<3I", 1, len(texturas), 0) + cab + datos)
    cab, datos = b"", b""
    ini = 16 + 16 * len(nuevos)
    for g, e, v in nuevos:
        cab += struct.pack("<2BH3I", g, e, 0, len(v), ini + len(datos), 0)
        datos += a16(v.tobytes())
    prm = struct.unpack_from("<I", d, 12)[0]
    fin = ini + len(datos) if prm else 0
    if prm:
        datos += d[prm:prm + 16]
    open(os.path.join(sal, "e%02d_cielo.bin" % esc), "wb").write(b"BT3C" + struct.pack("<3I", 3, len(nuevos), fin) + cab + datos)
    ahora = [os.path.getsize(os.path.join(sal, f % esc)) for f in ("e%02d_cielo.bin", "e%02d_cielo_tex.bin")]
    print("e%02d: %d -> %d bytes" % (esc, sum(antes), sum(ahora)))


if __name__ == "__main__":
    main()
