#!/usr/bin/env python3
"""Las letras que las fuentes del juego no tienen, para los textos de un idioma (idiomas_textos.py). Escrito por Claude.

Las dos fuentes del juego (la de los menús y la del combate) son de 512 de ancho, 20 de alto por línea y cuatro niveles de alfa: en cada índice de 4 bits caben
dos letras, una en los dos bits bajos (paleta 0) y otra en los altos (paleta 1). Aquí se hacen hojas iguales con lo que falta: se dibujan con una fuente del ordenador (FUENTES), la que haya. El resultado no se comparte, como todo BT3Assets. El cirílico de la fuente de los menús, muy
separado (cada letra ocupa lo que una japonesa), se hace también aquí.
En hindi lo que se dibuja junto (una sílaba) va como una sola letra, con un código de la zona privada (U+E000 en adelante): el juego pone las letras una detrás de
otra y no sabe componerlas. Hace falta numpy y Pillow con libraqm.
"""
import os, re, struct
import numpy as np
from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
# en el conversor de Windows (Conversor/convertir.py) los datos y las fuentes están en otro sitio: lo dice con estas variables
PELEA = os.environ.get("BT3_IDIOMAS_DATOS") or os.path.join(RAIZ, "../RemakePSPAlpha/BT3Assets/psp/assets")
MENU = os.path.join(os.environ["BT3_IDIOMAS_DATOS"], "menu") if os.environ.get("BT3_IDIOMAS_DATOS") else os.path.join(RAIZ, "BT3Assets/psp/assets/menu")
TRABAJO = os.environ.get("BT3_IDIOMAS_SALIDA") or os.path.join(RAIZ, "BT3Assets/idiomas")
DEJAVU = os.path.join(os.environ.get("BT3_DEJAVU") or "/usr/share/fonts/truetype/dejavu", "")
WINDOWS = os.path.join(os.environ.get("WINDIR") or "C:/Windows", "Fonts", "") if os.name == "nt" else "/mnt/c/Windows/Fonts/"
# archivo e índice; y lo que ocupa: tamaño, alto de la celda y cuánto se baja la línea de base
FUENTES = {"ja": ((WINDOWS + "YuGothB.ttc", 0), ("/usr/share/fonts/opentype/noto/NotoSansCJK-Bold.ttc", 0)),
           "hi": ((WINDOWS + "Nirmala.ttc", 1), ("/usr/share/fonts/truetype/noto/NotoSansDevanagari-Bold.ttf", 0)),
           "": ((WINDOWS + "seguisb.ttf", 0), (DEJAVU + "DejaVuSans.ttf", 0))}
MEDIDAS = {"ja": (19, 20, 1), "hi": (18, 24, 1), "": (18, 20, 0)}
ALTO, BASE = 20, 17             # de una línea del juego, y dónde acaba una mayúscula

_C = "[\u0915-\u0939\u0958-\u095F]\u093C?"
SILABA = re.compile("(?:%s\u094D\u200D?)*(?:%s|[\u0904-\u0914\u0950])\u093C?[\u093E-\u094C\u0962\u0963]*\u094D?[\u0900-\u0903\u093D]*" % (_C, _C))


def silabas(texto):
    """`texto` en lo que se dibuja de una vez: las sílabas del devanagari, y las demás letras de una en una."""
    r, i = [], 0
    while i < len(texto):
        m = SILABA.match(texto, i)
        r.append(m[0] if m and m[0] else texto[i])
        i += len(r[-1])
    return r


def fuente(idioma):
    """(archivo, índice) de la primera que esté."""
    for f in FUENTES.get(idioma, FUENTES[""]):
        if os.path.exists(f[0]):
            return f
    raise SystemExit("ninguna fuente para «%s»: %s" % (idioma, FUENTES[idioma]))


class Sustituta:
    """Para los scripts que piden siempre DejaVu con ImageFont.truetype(ruta, tamaño): la del idioma."""

    def __init__(self, idioma):
        self.f = fuente(idioma)

    def truetype(self, ruta, tam):
        return ImageFont.truetype(self.f[0], tam, index=self.f[1])


# los que DejaVu no tiene; sus letras son más altas que una mayúscula: en los letreros dibujados, la mayúscula mide esta parte de la del disco
SIN_DEJAVU = {"ja": 0.84, "hi": 0.86}


def niveles(im):
    """Alfa de 0 a 255 -> los cuatro niveles de las fuentes del juego (0, 0x7D, 0xC1 y 0xF9)."""
    a = np.array(im).astype(int)
    return np.abs(a[..., None] - np.array([0, 128, 197, 255])).argmin(-1).astype(np.uint8)


class Letras:
    def __init__(self, idioma, anchos):
        """anchos: letra -> ancho, de las que ya hay. No se aprovechan el cirílico ni las japonesas; «㌧» sí: es el dibujo que el juego pone tras algunos nombres."""
        self.idioma, self.anchos = idioma, {c: a for c, a in anchos.items() if not "\u0400" <= c < "\u0530" and not (idioma == "ja" and "\u3000" <= c and not "\u3300" <= c < "\u3400")}
        self.codigos, self.nuevas, self.propios, self.f = {}, {}, 0, None

    def dibujar(self, s):
        """Los niveles de `s`, del ancho que avanza."""
        tam, alto, baja = MEDIDAS.get(self.idioma, MEDIDAS[""])
        if self.f is None:
            ruta, i = fuente(self.idioma)
            self.f = ImageFont.truetype(ruta, tam, index=i)
        ancho = max(1, round(self.f.getlength(s)))
        im = Image.new("L", (ancho, alto), 0)
        ImageDraw.Draw(im).text((0, BASE + baja), s, font=self.f, fill=255, anchor="ls")
        return niveles(im)

    def poner(self, c, dibujo):
        self.nuevas[c], self.anchos[c] = dibujo, dibujo.shape[1]

    def codificar(self, texto):
        """`texto` con las sílabas del hindi en códigos propios; y deja hechas las letras que falten. Lo que va entre «<>» no se toca."""
        r = []
        for parte in re.split("(<[^>]*>)", texto):
            if parte[:1] == "<" and parte[-1:] == ">":
                r.append(parte)
                continue
            for s in silabas(parte):
                if len(s) == 1 and (s in self.anchos or s == "\n"):
                    r.append(s)
                    continue
                if s not in self.codigos:
                    d, cs = self.dibujar(s), ""
                    k = -(-d.shape[1] // 31)        # el ancho de una letra lleva 5 bits
                    for z in np.array_split(d, k, 1):
                        c = s if len(s) == 1 and k == 1 else chr(0xE000 + self.propios)
                        self.propios += c != s
                        self.poner(c, z)
                        cs += c
                    self.codigos[s] = cs
                r.append(self.codigos[s])
        return "".join(r)

    def hoja(self, letras):
        """Una hoja con `letras` (las más usadas, primero): los glifos por orden de código, sus índices por filas y cuántas filas."""
        letras = [c for c in letras if c in self.nuevas]
        # una fila vacía entre dos: al suavizar se lee un punto más
        alto = max([self.nuevas[c].shape[0] for c in letras], default=ALTO) + 1
        total = sum(self.nuevas[c].shape[1] for c in letras)
        filas = 1
        while True:                 # las filas justas, la mitad de las letras en cada par de bits
            q, g, k, x = np.zeros((filas * alto, 512), np.uint8), [], 0, 0
            for c in letras:
                d = self.nuevas[c]
                if x + d.shape[1] > 512:
                    k, x = k + 1, 0
                if k >= 2 * filas:
                    break
                y, p = k % filas * alto, k // filas
                q[y:y + d.shape[0], x:x + d.shape[1]] |= d << 2 * p
                g.append((ord(c), x | d.shape[1] << 10 | p << 15, y | d.shape[0] << 10))
                x += d.shape[1]
            else:
                break
            filas += 1
        q = np.concatenate([q, np.zeros((-len(q) % 8, 512), np.uint8)])
        assert len(q) <= 512, "demasiadas letras para una hoja"
        return sorted(g), q


def a16(b):
    return b + bytes(-len(b) % 16)


def trenzar(q):
    """Los índices en bytes de 4 bits y en el orden del GE (bloques de 16 bytes x 8 filas)."""
    b = q[:, ::2] | q[:, 1::2] << 4
    return b.reshape(len(q) // 8, 8, 16, 16).transpose(0, 2, 1, 3).tobytes()


def para_menu(glifos, q, tabla):
    """fuente.bin (Idioma_Fuente, Logic/psp/idioma.c): "FNT1", u32 bytes, u32 glifos, u32 filas, u32 dónde los glifos, u32 dónde los píxeles, u32 alto de línea, u32 0;
    las letras de los bytes 0x80 a 0xFF de un texto de 8 bits; los glifos (FontGlyph); y los píxeles."""
    og = 32 + 256
    op = og + len(a16(bytes(6 * len(glifos))))
    px = trenzar(q) if glifos else b""
    return b"FNT1" + struct.pack("<7I", op + len(px), len(glifos), len(q) if glifos else 0, og, op, ALTO, 0) + struct.pack("<128H", *tabla) \
        + a16(b"".join(struct.pack("<3H", *g) for g in glifos)) + px


def para_combate(glifos, q, paletas):
    """letra_*.bin (letra_ge.rs, cargar_extra): "FNT1", u32 bytes, u32 glifos, u32 dónde; un paquete BT3T con la hoja y su otra paleta; y los glifos."""
    alto = 8
    while alto < len(q):
        alto *= 2
    q = np.concatenate([q, np.zeros((alto - len(q), 512), np.uint8)])
    px = trenzar(q)
    cab = 16 + 32
    pal = cab + len(px)
    paquete = b"BT3T" + struct.pack("<3I", 1, 2, 0) + struct.pack("<HHBBHII", 512, alto, 4, 1, 16, cab, pal) + struct.pack("<HHBBHII", 0, 0, 0, 0, 16, 0, pal + 64) \
        + px + paletas
    g = b"".join(struct.pack("<3H", *x) for x in glifos)
    return a16(b"FNT1" + struct.pack("<3I", 16 + len(paquete) + len(a16(g)), len(glifos), 16 + len(paquete)) + paquete + g)
