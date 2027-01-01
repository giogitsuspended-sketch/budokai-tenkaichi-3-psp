#!/usr/bin/env python3
"""Los letreros dibujados de las pantallas, en otro idioma: otras letras en las mismas texturas de menu/a01xx_sNN.bin.

    python3 Scripts/dibujos_idioma.py es [--muestra carpeta] [archivo ...]       de Idiomas/es/dibujos.txt a BT3Assets/idiomas/es/menu/

El color de cada punto sale del propio dibujo del disco: el que tienen los puntos a la misma altura y a la misma distancia de una letra (y hacia el mismo
lado, por la sombra). La forma de las letras, de DejaVu Sans. Hace falta numpy, scipy y Pillow. Las salidas son datos del juego: no se comparten.
Salida: a01xx_sNN.dib, solo lo que cambia (Idioma_Dibujos, Logic/psp/idioma.c): "DIB1", u32 bytes del archivo, u32 trozos, u32 0; por trozo, u32 dónde y
u32 bytes; y los trozos, seguidos.
Escrito por Claude.
"""
import hashlib, os, re, struct, sys
from multiprocessing import Pool
import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy import ndimage

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from exportar_menu import ocupacion  # noqa: E402
import letras_idioma  # noqa: E402

RAIZ = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
MENU, PELEA, FUENTES = letras_idioma.MENU, letras_idioma.PELEA, letras_idioma.DEJAVU
SS, LEJOS = 4, 16
IDIOMA = ""


class Textura:
    """La `i` del paquete que empieza en `o` del archivo `b` (bytearray), en su sitio."""

    def __init__(self, b, o, i):
        pix, clut = struct.unpack_from("<2I", b, o + 0x20 + 0x40 * i)
        t0 = struct.unpack_from("<Q", b, o + 0x50 + 0x40 * i)[0]
        self.b, self.w, self.h, self.bits = b, 1 << (t0 >> 26 & 15), 1 << (t0 >> 30 & 15), {0x13: 8, 0x14: 4}[t0 >> 20 & 63]
        self.p, n = o + pix * 4 + 0x60, 1 << self.bits
        self.pal = np.frombuffer(bytes(b[o + clut * 4 + 0x60:][:4 * n]), np.uint8).reshape(n, 4)
        self.paso = self.w * self.bits // 8
        self.crudo = bytes(b[self.p:self.p + self.paso * self.h])
        q = np.frombuffer(bytes(b[self.p:self.p + self.paso * self.h]), np.uint8)
        q = q.reshape(self.h // 8, self.paso // 16, 8, 16).transpose(0, 2, 1, 3).reshape(self.h, self.paso)
        self.q = (np.stack([q & 15, q >> 4], -1).reshape(self.h, self.w) if self.bits == 4 else q).copy()

    def huella(self):
        return hashlib.md5(self.crudo + self.pal.tobytes()).digest()

    def rgba(self):
        return self.pal[self.q]

    def guardar(self):
        q = self.q if self.bits == 8 else self.q[:, ::2] | self.q[:, 1::2] << 4
        self.b[self.p:self.p + self.paso * self.h] = q.reshape(self.h // 8, 8, self.paso // 16, 16).transpose(0, 2, 1, 3).astype(np.uint8).tobytes()
        # delante va lo que se ve de ella (OCU1): el menú no pinta lo demás, y un letrero más largo que el del disco saldría cortado
        antes, ahora = self.b[self.p - 0x60:self.p], ocupacion(self.q.astype(np.uint8).tobytes(), self.w, self.h, [self.pal.tobytes()])
        if antes[:8] == ahora[:8]:
            self.b[self.p - 0x60:self.p] = bytes(x | y if k >= 8 else x for k, (x, y) in enumerate(zip(antes, ahora)))
        elif antes[:4] == b"OCU1":
            raise SystemExit("la cabecera OCU1 no es la de exportar_menu.py")


class Suelta(Textura):
    """La textura `i` del paquete BT3T de menu_batalla.bin (export_psp_menu_batalla.py) o de un hud_*.bin, por filas."""

    def __init__(self, b, i):
        o = struct.unpack_from("<I", b, 8)[0] if b[:4] == b"MBAT" else 0
        self.w, self.h, self.bits, marca, col, p, l = struct.unpack_from("<HHBBHII", b, o + 16 + 16 * i)
        self.b, self.p, self.paso = b, o + p, max(self.w * self.bits // 8, 16) if marca & 2 else self.w * self.bits // 8
        self.pal = np.frombuffer(bytes(b[o + l:o + l + 4 * col]), np.uint8).reshape(col, 4)
        q = np.frombuffer(bytes(b[self.p:self.p + self.paso * self.h]), np.uint8).reshape(self.h, self.paso)
        self.q = (np.stack([q & 15, q >> 4], -1).reshape(self.h, -1) if self.bits == 4 else q).copy()

    def guardar(self):
        q = self.q if self.bits == 8 else self.q[:, ::2] | self.q[:, 1::2] << 4
        self.b[self.p:self.p + self.paso * self.h] = q.astype(np.uint8).tobytes()


def cuerpo(a, estilo):
    """Los puntos que son letra, y no su borde."""
    c = a[..., :3].astype(int)
    opaco, luz, vivo = a[..., 3] > 200, c.sum(-1), c.max(-1) - c.min(-1)
    if estilo == "claro":
        m = opaco & (luz > 270)
    elif estilo == "titulo":
        m = opaco & (c[..., 0] > 200) & (vivo > 90)
    elif estilo == "azul":
        m = opaco & (vivo > 90)
    elif estilo in ("todo", "halo"):
        return a[..., 3] > 120
    elif estilo == "vivo":
        m = opaco & (vivo > 60)
    elif estilo == "brillo":
        m = opaco & (luz > 480)
    else:
        m = opaco & (vivo > 90) & (luz > 200)
    lab, n = ndimage.label(m)
    v = np.zeros(n + 1, bool)
    for k, s in enumerate(ndimage.find_objects(lab), 1):
        # el halo de alrededor rodea la palabra entera: es ancho y casi todo hueco
        alto, ancho = s[0].stop - s[0].start, s[1].stop - s[1].start
        lleno = (lab[s] == k).mean()
        v[k] = alto * ancho > 6 and not (ancho > 3.2 * alto and ancho > 40 and lleno < 0.45)
    return v[lab] & m


def claves(m, ss=1):
    """Por punto: distancia a la letra (dentro, negativa) y hacia dónde le queda. `m`, ss veces más grande."""
    fuera, ind = ndimage.distance_transform_edt(~m, return_indices=True)
    y, x = np.indices(m.shape)
    lado = np.where(m, 0, (x >= ind[1]).astype(int) + 2 * (y >= ind[0]).astype(int))
    # a medio punto del borde, 0
    d = np.where(m, 0.5 - ndimage.distance_transform_edt(m) / ss, fuera / ss - 0.5) + (0.0 if ss > 1 else 0.0)
    if ss > 1:
        h, w = m.shape[0] // ss, m.shape[1] // ss
        d = (d - np.where(m, 0.5, -0.5) * (1 - 1 / ss)).reshape(h, ss, w, ss).mean((1, 3))
        lado = lado[ss // 2::ss, ss // 2::ss]
    return np.clip(d, -3, LEJOS + 1) + 3, lado


def tabla(celdas, estilo):
    """(altura, distancia, lado) -> suma de colores y cuántos."""
    h, D = celdas[0].shape[0], LEJOS + 6
    s, n = np.zeros((h, D, 4, 4)), np.zeros((h, D, 4))
    for a in celdas:
        m = cuerpo(a, estilo)
        if not m.any():
            continue
        d, l = claves(m)
        d = np.floor(d + 0.5).astype(int)
        y = np.indices(m.shape)[0]
        f = a.astype(float)
        f[..., :3] *= f[..., 3:4] / 255
        for c in range(4):
            np.add.at(s[..., c], (y, d, l), f[..., c])
        np.add.at(n, (y, d, l), 1)
    return s, n


def pintar(m, t):
    """`m`, la palabra SS veces más grande."""
    s, n = t
    h, D = n.shape[:2]
    s1, n1 = s.sum(2), n.sum(2)
    color = np.zeros((h, D, 4, 4))
    for d in range(D - 2):
        k = np.nonzero(n1[:, d] >= 2)[0]
        if not len(k):
            color[:, d] = color[:, d - 1] if d else 0
            continue
        for y in range(h):
            z = k[np.abs(k - y).argmin()]
            for l in range(4):
                color[y, d, l] = s[y, d, l] / n[y, d, l] if n[y, d, l] >= 3 else s1[z, d] / n1[z, d]
    # más adentro que el trazo del disco: como lo más hondo que tenía
    primera = next((d for d in range(D - 2) if (n1[:, d] >= 2).any()), 0)
    color[:, :primera] = color[:, primera:primera + 1]
    d, l = claves(m, SS)
    y = np.indices(d.shape)[0]
    a = np.floor(d).astype(int)
    p = (d - a)[..., None]
    r = color[y, a, l] * (1 - p) + color[y, np.minimum(a + 1, D - 1), l] * p
    r[..., :3] = np.where(r[..., 3:4] > 0, r[..., :3] * 255 / np.maximum(r[..., 3:4], 1), 0)
    return r


def grueso(m):
    """Lo ancho del trazo."""
    d = ndimage.distance_transform_edt(m)
    c = d[(d >= ndimage.maximum_filter(d, 3)) & m]
    return float(np.median(c)) if len(c) else 0.0


def palabra(texto, alto, fuente, engorda, estrecha):
    """Máscara de `texto`, SS veces más grande, con las mayúsculas de `alto` puntos; y dónde queda la línea de base, en puntos."""
    propia = IDIOMA in letras_idioma.SIN_DEJAVU
    abrir = letras_idioma.Sustituta(IDIOMA).truetype if propia else ImageFont.truetype
    f = abrir(FUENTES + fuente, 100)
    c = f.getbbox("H")
    f = abrir(FUENTES + fuente, max(8, round(100 * alto * (letras_idioma.SIN_DEJAVU[IDIOMA] if propia else 1) * SS / (c[3] - c[1]))))
    c, w = f.getbbox("H"), int(f.getlength(texto)) + 16 * SS
    im = Image.new("L", (w, alto * SS * 2 + 16 * SS), 0)
    arriba = 8 * SS + alto * SS // 2 // SS * SS
    ImageDraw.Draw(im).text((8 * SS, arriba + alto * SS - c[3]), texto, font=f, fill=255)
    if estrecha != 1:
        im = im.resize((max(1, round(im.width * estrecha)), im.height), Image.BICUBIC)
    m = np.array(im) > 127
    if engorda > 0:
        m = ndimage.distance_transform_edt(~m) <= engorda * SS
    x = np.nonzero(m.any(0))[0]
    return m[:, x[0]:x[-1] + 1], arriba // SS + alto


def medir(celda, estilo):
    """De un letrero: alto de su primera letra (mayúscula), su base y el trazo."""
    m = cuerpo(celda, estilo)
    lab, n = ndimage.label(m)
    o = sorted((s for s in ndimage.find_objects(lab) if s[0].stop - s[0].start >= 6), key=lambda s: s[1].start)
    if not o:
        return None
    abajo = np.median([s[0].stop for s in o])
    alta = max((s for s in o if s[0].stop <= abajo + 2), key=lambda s: s[0].stop - s[0].start)
    una = o[0] if o[0][0].stop - o[0][0].start >= 0.8 * (alta[0].stop - alta[0].start) and o[0][0].stop <= abajo + 2 else alta
    return una[0].stop - una[0].start, una[0].stop, grueso(m)


def redibujar(t, alto, tope, lado, estilo, textos):
    cursiva, fino, estilo = estilo[-1] == "/", estilo == "fino", {"fino": "claro"}.get(estilo, estilo.rstrip("/"))
    a = t.rgba()
    celdas = [a[k * alto:(k + 1) * alto] for k in range(t.h // alto)]
    med = [medir(c, estilo) for c in celdas]
    buenas = [k for k, m in enumerate(med) if m]
    if not buenas:
        raise SystemExit("sin letras: %s %s" % (estilo, textos))
    may, base, trazo = (np.median([med[k][i] for k in buenas]) for i in range(3))
    dos = any("\\" in x for x in textos)
    tab = tabla([celdas[k] for k in buenas], estilo)
    caja = [np.nonzero((c[..., 3] > 40).any(0))[0] for c in celdas]
    izq, der = min(c[0] for c in caja if len(c)), max(c[-1] for c in caja if len(c))
    if tope > der - izq + 1:
        if lado == "c":
            izq = max(0, (izq + der + 1 - tope) // 2)
        der = min(t.w, izq + tope) - 1
    fuente = "DejaVuSansCondensed.ttf" if fino else "DejaVuSans.ttf" if estilo == "todo" else "DejaVuSansCondensed-BoldOblique.ttf" if cursiva else "DejaVuSans-Bold.ttf"
    vacio = int(np.argmin(t.pal[:, 3].astype(int) * 1000 + t.pal[:, :3].astype(int).sum(1)))
    avisos, gordo = [], 0.5 if IDIOMA in letras_idioma.SIN_DEJAVU else 3        # los trazos de un kanji se juntan
    for k, x in enumerate(textos):
        if not x:
            continue
        sangria = 0
        if x[0] == ":":         # empieza donde empezaba el suyo
            x, sangria = x[1:], int(caja[k][0]) - izq
        borde = max(2, min(12, int(np.nonzero(cuerpo(celdas[k], estilo).any(0))[0][0] - caja[k][0]))) if med[k] else 4
        hueco = (der - izq + 1 - 2 * borde - sangria) * SS
        lineas = x.split("\\")
        h1 = int(round(may)) if len(lineas) == 1 or not dos else int(round(min(may, 16)))
        m = np.zeros((alto * SS, t.w * SS), bool)
        for j, y in enumerate(lineas):
            engorda, estrecha = 0.0, 1.0
            p, b0 = palabra(y, h1, fuente, 0, 1)
            while grueso(p) / SS < trazo - 0.5 and engorda < gordo and estilo != "todo" and not fino:
                engorda += 0.25
                p, b0 = palabra(y, h1, fuente, engorda, 1)
            if p.shape[1] > hueco:
                estrecha = hueco / p.shape[1]
                p, b0 = palabra(y, h1, fuente, engorda, estrecha)
                p = p[:, :hueco]
            if estrecha < 0.78:
                avisos.append("%s al %d %%" % (y, 100 * estrecha))
            by = int(round(base)) if len(lineas) == 1 else (24, 53)[j]
            xx = (izq + borde + sangria) * SS if lado == "i" else (der + 1 - borde) * SS - p.shape[1] if lado == "d" else ((izq + der + 1) * SS - p.shape[1]) // 2
            y0 = (by - b0) * SS
            a, z = max(0, -y0), min(len(p), alto * SS - y0)
            v = m[y0 + a:y0 + z, xx:xx + p.shape[1]]
            v |= p[a:z, :v.shape[1]]
        r = pintar(m, tabla([celdas[k]], estilo) if estilo in ("color", "brillo") and med[k] else tab)
        c = t.pal.astype(float)
        v = r[..., 3] >= 4
        u = r[v]
        peso = u[:, 3:4] / 255
        d = ((u[:, None, :3] - c[None, :, :3]) ** 2 * (0.05 + peso[:, None])).sum(2) + ((u[:, None, 3] - c[None, :, 3]) * 1.5) ** 2
        q = np.full((alto, t.w), vacio)
        q[v] = d.argmin(1)
        t.q[k * alto:(k + 1) * alto] = q
    t.guardar()
    return avisos


def archivo(x):
    nombre, l, sale, muestra = x
    b, r, nuevas = bytearray(open(os.path.join(MENU, nombre), "rb").read()), [], {}
    for s, i, alto, tope, lado, estilo, textos in l:
        t = Textura(b, buscar(b, s), i)
        antes = t.rgba().copy()
        r += ["%s %s.%d: %s" % (nombre[:5], s, i, y) for y in redibujar(t, alto, tope, lado, estilo, textos)]
        nuevas[t.huella()] = bytes(b[t.p - 0x60:t.p + t.paso * t.h])
        if muestra:
            v = np.concatenate([antes, np.zeros((2, t.w, 4), np.uint8) + 255, t.rgba()])
            f = Image.new("RGBA", (t.w, len(v)), (70, 90, 70, 255))
            f.alpha_composite(Image.fromarray(v))
            f.convert("RGB").save(os.path.join(muestra, "%s%s_%s_%d.png" % (nombre[3:5], nombre[8], s.replace("/", "-").zfill(2), i)))
    return r, nuevas


def buscar(b, camino):
    """Dónde empieza una sección: «12», o «25/3» si es un paquete dentro de otro."""
    o = 0
    for s in str(camino).split("/"):
        o += struct.unpack_from("<I", b, o + 4 * int(s))[0] & ~3
    return o


def igual(x):
    """El mismo dibujo, en los demás archivos."""
    nombre, sale, nuevas = x
    b, n = bytearray(open(os.path.join(MENU, nombre), "rb").read()), 0
    a = bytes(b)
    for t in texturas(b):
        k = t.huella()
        if k in nuevas:
            t.b[t.p - 0x60:t.p + t.paso * t.h] = nuevas[k]
            n += 1
    if n:
        escribir(sale, nombre, a, b)
    return n


def escribir(sale, nombre, a, b):
    x, y = np.frombuffer(a, np.uint8), np.frombuffer(bytes(b), np.uint8)
    z = np.nonzero(x != y)[0] // 1024
    z = np.unique(z)
    trozos = [(int(g[0]) * 1024, min(len(a), int(g[-1] + 1) * 1024)) for g in np.split(z, np.nonzero(np.diff(z) > 1)[0] + 1)] if len(z) else []
    with open(os.path.join(sale, nombre[:-4] + ".dib"), "wb") as f:
        f.write(b"DIB1" + struct.pack("<3I", len(a), len(trozos), 0) + b"".join(struct.pack("<2I", o, p - o) for o, p in trozos))
        for o, p in trozos:
            f.write(b[o:p])


def texturas(b, base=0):
    for s in range(1, struct.unpack_from("<I", b, base)[0] + 1):
        o = base + (struct.unpack_from("<I", b, base + 4 * s)[0] & ~3)
        if o + 8 > len(b):
            continue
        k, q = struct.unpack_from("<2I", b, o)
        if not base and 0 < k < 60 and q == ((k + 2) * 4 + 63 & ~63):
            yield from texturas(b, o)
            continue
        for i in range(200):
            e = o + 0x20 + 0x40 * i
            if e + 0x40 > len(b):
                break
            pix, clut = struct.unpack_from("<2I", b, e)
            t0 = struct.unpack_from("<Q", b, e + 0x30)[0]
            w, h, m = 1 << (t0 >> 26 & 15), 1 << (t0 >> 30 & 15), t0 >> 20 & 63
            if m not in (0x13, 0x14) or not 64 <= w * (m == 0x13 or 0.5) <= 512 or not 32 <= h <= 512:
                if m not in (0x13, 0x14):
                    break
                continue
            if not pix or not clut or o + pix * 4 + 0x60 + w * h // (1 + (m == 0x14)) > len(b) or o + clut * 4 + 0x60 + (1024 if m == 0x13 else 64) > len(b):
                break
            yield Textura(b, o, i)


def poner_idioma(x):
    """También en cada proceso: no heredan lo que se cambia aquí."""
    global IDIOMA
    IDIOMA = x


def main():
    idioma, resto = sys.argv[1], sys.argv[2:]
    poner_idioma(idioma)
    muestra = resto[resto.index("--muestra") + 1] if "--muestra" in resto else None
    solo = [x for x in resto if re.fullmatch("[0-9a-f]{2}", x)]
    todo, pausa = {}, []
    for x in open(os.path.join(RAIZ, "Idiomas", idioma, "dibujos.txt"), encoding="utf8"):
        if x[0] in "#\n":
            continue
        a, ts, alto, lado, estilo, textos = x.rstrip("\n").split(" ", 5)
        if a in ("pausa", "rotulo"):
            pausa.append((a, int(ts), *map(int, (alto + "x0").split("x")[:2]), lado, estilo, textos.split("|")))
            continue
        for n in a.split(","):
            for t in ts.split(","):
                if not solo or n[:2] in solo:
                    todo.setdefault("a01%s_s0%s.bin" % (n[:2], n[3:] or 1), []).append((t.split(".")[0], int(t.split(".")[1]), *map(int, (alto + "x0").split("x")[:2]), lado, estilo, textos.split("|")))
    sale = os.path.join(letras_idioma.TRABAJO, idioma, "menu")
    for x in (sale, muestra):
        if x:
            os.makedirs(x, exist_ok=True)
    for que, nombre in (("pausa", "menu_batalla.bin"), ("rotulo", "hud_rotulo_tex.bin")) if not solo else ():
        ruta = os.path.join(sale, "..", nombre)
        # menu_batalla.bin, ya con los textos: idiomas_textos.py hacer
        b = bytearray(open(ruta if que == "pausa" else os.path.join(PELEA, nombre), "rb").read())
        for _, i, *resto_ in (x for x in pausa if x[0] == que):
            t = Suelta(b, i)
            redibujar(t, *resto_)
            if muestra:
                f = Image.new("RGBA", (t.w, t.h), (70, 90, 70, 255))
                f.alpha_composite(Image.fromarray(t.rgba()))
                f.convert("RGB").save(os.path.join(muestra, "%s_%d.png" % (que, i)))
        open(ruta, "wb").write(b)
    if not solo:
        for f in os.listdir(sale):
            os.remove(os.path.join(sale, f))
    nuevas = {}
    with Pool(8, poner_idioma, (idioma,)) as p:
        for r, n in p.imap_unordered(archivo, [(n, l, sale, muestra) for n, l in todo.items()], 1):
            nuevas.update(n)
            if r:
                print("\n".join(r))
        if not solo:
            otros = sorted(f for f in os.listdir(MENU) if re.fullmatch(r"a01[cd][0-9a-f]_s0\d\.bin", f))
            print("repetidas:", sum(p.map(igual, [(f, sale, nuevas) for f in otros], 1)))
    print(len(todo), "archivos,", sum(map(len, todo.values())), "texturas")


if __name__ == "__main__":
    main()
