#!/usr/bin/env python3
"""Deja PZS3US1.AFS y PZS3US2.AFS de un disco modificado (mismo SLUS-21678) como los del original, para que los exportadores los lean igual.
Con el disco original no hay nada que cambiar. Hecho con «DBZ BT3 VL Final», que cambia 1155 y 17260 archivos.

    python3 normalizar_disco.py <PZS3US1.AFS o PZS3US2.AFS> <salida> [--ffmpeg ruta]
        escribe la salida solo si hace falta (código 0); si ya está como el original no la escribe (código 3)

Audio (PZS3US2.AFS), CRI ADX:
- La cabecera de versión 3 (la que escribe ffmpeg) pasa a la 4, la única que lee el menú (MenuPSP/Logic/psp/sonido.c). Con bucle, sus seis palabras van
  de +0x14 a +0x20. Las muestras no se tocan.
- Las voces en estéreo pasan a un canal y a 24 000 Hz, como las del original: en la PSP cuestan la mitad de tarjeta y de CPU. La música sigue en estéreo.
- Si la cabecera promete más muestras de las que hay, se corrige la cuenta.

Modelos (PZS3US1.AFS, 0x590 + personaje * 10 + traje). El juego (MdlTex_RebaseChain, 0x114860) resta a cada TEX0 de la malla el menor TBP y el menor
CBP del modelo, por separado, y conserva su ancho y su alto. En el original eso es siempre «la entrada CBP, entera», y así lo leen los exportadores.
Los trajes nuevos no lo cumplen: usan un trozo de una textura, los píxeles de una con la paleta de otra, o un alto de 8 para pintar de liso.
- Cada combinación rara se lee como la leería la PS2, montando su memoria de vídeo con las texturas del modelo, y se añade como una entrada más del
  archivo de texturas. El byte +0x28 de la entrada dice de cuál sale (`extract_model.origen`), para su casilla y su brillo.
- Lo que cae fuera de lo que el modelo sube no se puede saber: se toma del mismo nodo en otro traje del personaje.
- Un lote (textura, nodo) con dos paletas de sombra se parte en dos, y una paleta de sombra que no existe se cambia por la de su nodo.
  Si anuncia más paletas de sombra de las que trae, se queda con las que hay.
- Una cara que anuncia más texturas de las que trae, se queda con las que hay.
Datos del juego: la salida no se comparte ni se sube. Escrito por Claude."""
import collections, os, shutil, struct, subprocess, sys, tempfile, threading
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor
import multiprocessing

HERE = os.path.dirname(os.path.abspath(__file__))
if HERE not in sys.path:
    sys.path.insert(0, HERE)

u32 = lambda d, o: struct.unpack_from("<I", d, o)[0]
u64 = lambda d, o: struct.unpack_from("<Q", d, o)[0]
MODELOS, PERSONAJES, TRAJES = 0x590, 161, 8
PRIMERO2 = 0xD48                # id de la primera entrada de PZS3US2.AFS
MUSICA = 0x10B16                # de aquí en adelante, música y efectos largos, menos los locutores
LOCUTORES = range(0x10B34, 0x10BA4)
HZ = 24000
MARCA = b"\xB3"                 # +0x28 de una entrada añadida; en +0x29, de cuál sale
MAX_TEX = 32                    # texturas de un traje que admiten brillos.bin y casillas.bin


# ---- AFS ----

def indice(f):
    f.seek(0)
    magia, n = struct.unpack("<4sI", f.read(8))
    if magia != b"AFS\0":
        raise ValueError("no es un archivo AFS")
    return [tuple(x) for x in struct.iter_unpack("<II", f.read(8 * n))]


def escribir_afs(f, ents, cambios, destino, va=lambda x: None):
    """Copia el AFS de `f` con `cambios` ({índice: bytes, o (ruta, dónde, cuánto)}) en lugar de sus entradas."""
    n, redondo = len(ents), lambda x: x + 2047 & ~2047
    f.seek(8 + 8 * n)
    nombres = struct.unpack("<II", f.read(8))       # la tabla de nombres, si la hay
    primera = min((o for o, t in ents if t), default=redondo(16 + 8 * n))
    tabla, total = [], max(1, sum(t for _o, t in ents))
    with open(destino + ".parte", "wb") as g:
        g.write(b"\0" * primera)
        hecho = 0
        for i, (o, t) in enumerate(ents):
            pos = g.tell()
            if i in cambios:
                x = cambios[i]
                if isinstance(x, tuple):
                    with open(x[0], "rb") as h:
                        h.seek(x[1])
                        x = h.read(x[2])
                g.write(x)
                tam = len(x)
            else:
                f.seek(o)
                quedan = tam = t
                while quedan:
                    b = f.read(min(8 << 20, quedan))
                    if not b:
                        raise EOFError("el disco acaba antes de tiempo")
                    g.write(b)
                    quedan -= len(b)
            g.write(b"\0" * (redondo(g.tell()) - g.tell()))
            tabla.append((pos, tam))
            hecho += t
            if i % 64 == 0:
                va(hecho / total)
        no, nl = nombres
        if no and nl >= n * 0x30:
            f.seek(no)
            b, no = f.read(nl), g.tell()
            g.write(b + b"\0" * (-len(b) % 2048))
        g.seek(0)
        g.write(struct.pack("<4sI", b"AFS\0", n) + b"".join(struct.pack("<II", *x) for x in tabla) + struct.pack("<II", no, nl))
    os.replace(destino + ".parte", destino)
    va(1)


# ---- Audio ----

def es_adx(b):
    return len(b) >= 0x20 and b[0] == 0x80 and b[1] == 0 and b[4:7] == b"\x03\x12\x04" and b[7] in (1, 2)


def adx_normal(b):
    """El mismo ADX con la cabecera de versión 4 y la cuenta de muestras que de verdad hay. Otra cosa sale tal cual."""
    if not es_adx(b) or b[0x12] not in (3, 4):
        return b
    copia, canales = struct.unpack_from(">H", b, 2)[0], b[7]
    datos, muestras = copia + 4, u32(b[0xC:0x10][::-1], 0)
    if b[copia - 2:datos] != b"(c)CRI":
        return b
    hay = (len(b) - datos) // (18 * canales) * 32
    if b[0x12] == 4 and muestras <= hay:
        return b
    cab, cuerpo = bytearray(b[:datos]), b[datos:]
    struct.pack_into(">I", cab, 0xC, min(muestras, hay))
    if b[0x12] == 3:
        cab[0x12] = 4
        if copia >= 0x2E and u32(b, 0x18):         # con bucle: en la versión 4 va 12 bytes más allá, detrás del historial
            bucle = bytes(cab[0x14:0x2C])
            if datos < 0x40:                       # sin sitio en la cabecera: se alarga
                cab = cab[:0x14] + bytes(0x800 - 0x14)
                cab[-6:] = b"(c)CRI"
                bucle = bucle[:12] + struct.pack(">I", 0x800) + bucle[16:]
            cab[0x14:0x38] = bytes(12) + bucle
        elif datos < 0x28:
            cab = cab[:0x14] + bytes(14) + b"(c)CRI"
        struct.pack_into(">H", cab, 2, len(cab) - 4)
    return bytes(cab) + cuerpo


def a_mono(b, ident):
    """Si es una voz en estéreo hecha fuera del juego."""
    return es_adx(b) and b[0x12] == 3 and (ident < MUSICA or ident in LOCUTORES) and (b[7] == 2 or struct.unpack_from(">I", b, 8)[0] != HZ)


def cabecera(canales, hz, muestras):
    """La de los ADX sin bucle del original."""
    return struct.pack(">HHBBBBIIHBB", 0x8000, 0x24, 3, 18, 4, canales, hz, muestras, 500, 4, 0) + bytes(14) + b"(c)CRI"


FINAL = b"\x80\x01\0\x0e" + bytes(14)          # el bloque que cierra un ADX
SILENCIO = 16                                   # bloques entre dos voces de una tira: el predictor vuelve a cero
CORTE = b"\x01\xf4\x03\0"                      # corte de 500 Hz, versión 3 y sin cifrar: lo que escribe ffmpeg


def bloques(b):
    """(dónde empiezan las muestras, cuántas, bloques de 32) de un ADX, sin contar las que faltan."""
    datos, n = struct.unpack_from(">H", b, 2)[0] + 4, struct.unpack_from(">I", b, 0xC)[0]
    n = min(n, (len(b) - datos) // (18 * b[7]) * 32)
    return datos, n, (n + 31) // 32


def a_un_canal(ffmpeg, voces, carpeta, nombre):
    """[(índice, ADX)], todas de los mismos canales y Hz, a un canal y 24 000 Hz: {índice: ADX}. A 24 000 Hz van seguidas en una sola tira, porque cada
    bloque de 32 muestras sale en su sitio; abrir un ffmpeg por voz tardaba más de cinco minutos."""
    canales, hz = voces[0][1][7], struct.unpack_from(">I", voces[0][1], 8)[0]
    e, s = (os.path.join(carpeta, nombre + x) for x in (".e", ".s"))
    calla, sitio, total = bytes(18 * canales * SILENCIO), [], SILENCIO
    with open(e, "wb") as g:
        g.write(bytes(0x28) + calla)
        for i, b in voces:
            datos, n, k = bloques(b)
            g.write(b[datos:datos + k * 18 * canales] + calla)
            sitio.append((i, total, n, k))
            total += k + SILENCIO
        g.write(FINAL)
        g.seek(0)
        g.write(cabecera(canales, hz, total * 32))
    subprocess.run([ffmpeg, "-v", "error", "-nostdin", "-y", "-f", "adx", "-i", e, "-ac", "1", "-ar", str(HZ), "-c:a", "adpcm_adx", "-f", "adx", s],
                   stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, check=True)
    with open(s, "rb") as g:
        x = g.read()
    os.remove(e)
    os.remove(s)
    datos, n, hay = bloques(x)
    if hay < total * HZ // hz - 64:
        raise ValueError("ffmpeg ha dejado la tira a medias: %d bloques de %d" % (hay, total * HZ // hz))
    if hz != HZ:            # una sola voz por tira: sus muestras cambian de sitio
        (i, ini, n, k), = sitio
        ini, n = ini * HZ // hz, n * HZ // hz
        sitio = [(i, ini, n, (n + 31) // 32)]
    return {i: cabecera(1, HZ, n) + x[datos + 18 * ini:datos + 18 * (ini + k)] + FINAL for i, ini, n, k in sitio}


def audio(f, destino, ffmpeg="ffmpeg", va=lambda x: None):
    """PZS3US2.AFS. False si ya está como el original (y no escribe nada)."""
    ents, tiras, cambios = indice(f), {}, {}
    for i, (o, t) in enumerate(ents):
        if t < 0x20:
            continue
        f.seek(o)
        b = f.read(0x40)
        if not es_adx(b):
            continue
        hz = struct.unpack_from(">I", b, 8)[0]
        if a_mono(b, i + PRIMERO2) and b[0x10:0x14] == CORTE:
            # tiras de unos 32 MB; las de otra frecuencia, cada una en la suya
            clave = b[7], hz, i if hz != HZ else 0
            por = tiras.setdefault(clave, [[0, []]])
            if por[-1][0] > 32 << 20:
                por.append([0, []])
            por[-1][0] += t
            por[-1][1].append(i)
        elif b[0x12] == 3 or bloques(b)[0] + (struct.unpack_from(">I", b, 0xC)[0] + 31) // 32 * 18 * b[7] > t:
            cambios[i] = None
    tiras = [ids for por in tiras.values() for _t, ids in por]
    if not tiras and not cambios:
        return False
    if tiras and not shutil.which(ffmpeg):
        raise FileNotFoundError("no está ffmpeg")
    voces, hechas, cerrojo = sum(map(len, tiras)), 0, threading.Lock()
    with tempfile.TemporaryDirectory(dir=os.path.dirname(os.path.abspath(destino)), prefix="voces_") as tmp:
        def tira(k):
            nonlocal hechas
            v = []
            for i in tiras[k]:
                with cerrojo:
                    f.seek(ents[i][0])
                    v.append((i, f.read(ents[i][1])))
            r, sitio = a_un_canal(ffmpeg, v, tmp, str(k)), {}
            # al disco: todas juntas serían unos 700 MB de memoria
            with open(os.path.join(tmp, "%d.v" % k), "wb") as g:
                for i, x in r.items():
                    sitio[i] = g.name, g.tell(), len(x)
                    g.write(x)
            with cerrojo:
                cambios.update(sitio)
                hechas += len(r)
                va(0.7 * hechas / voces)
        with ThreadPoolExecutor(max(1, min(8, os.cpu_count() or 1))) as ex:
            list(ex.map(tira, range(len(tiras))))
        for i in [i for i, x in cambios.items() if x is None]:
            f.seek(ents[i][0])
            cambios[i] = adx_normal(f.read(ents[i][1]))
        print("audio: %d voces a un canal, %d archivos con la cabecera al día" % (voces, len(cambios) - voces), flush=True)
        escribir_afs(f, ents, cambios, destino, lambda x: va(0.7 + 0.3 * x))
    return True


# ---- Modelos ----

UNPACK = 0x6C058000             # la cabecera de cada lote: UNPACK V4-32 de cinco palabras. El TEX0 está en +0x14 y el de la sombra en +0x24
RET = 0x70000000


def campos(t):
    from extract_model import tex0_info
    return tex0_info(t)


def cambiar_tex0(t, tbp, cbp, tbw, w, h):
    quita = 0x3FFF | 63 << 14 | 15 << 26 | 15 << 30 | 0x3FFF << 37
    return t & ~quita | tbp | tbw << 14 | (w.bit_length() - 1) << 26 | (h.bit_length() - 1) << 30 | cbp << 37


def tabla(tf):
    """[(tbp, cbp, ancho, alto, formato)] de cada entrada, o None si no es un archivo de texturas."""
    if len(tf) < 16:
        return None
    n, tb = u32(tf, 0), u32(tf, 4) * 4
    if not (0 < n < 256 and tb + n * 64 <= len(tf)):
        return None
    r = []
    for k in range(n):
        i = campos(u64(tf, tb + k * 64 + 48))
        r.append(struct.unpack_from("<2i", tf, tb + k * 64 + 0x20) + (i["w"], i["h"], i["psm"]))
    return r


def lotes_de(m, recs):
    """[(registro, dónde está su TEX0 en `m`)] de lo que se dibuja: lo que ve extract_model.parse_chain."""
    sale = []
    for k, r in enumerate(recs):
        n = len(r.get("batches", []))
        p = r["offset"] + 0x60
        while n:
            v = u32(m, p)
            if v == RET:
                raise ValueError("lotes sin cabecera")
            if v == UNPACK:
                sale.append((k, p + 0x14))
                n -= 1
            p += 4
    return sale


class Memoria:
    """La memoria de vídeo de la PS2 con las texturas de un archivo subidas donde dice su tabla."""
    def __init__(self, tf, t):
        import numpy as np
        import bt3tex as b
        self.np, self.b, self.tf = np, b, tf
        self.gs = np.full(1 << 20, -1, np.int64)        # por palabra: de qué byte de `tf` sale
        for k, (tbp, _c, _w, _h, psm) in enumerate(t):
            e = b.entry(tf, k)
            px = e["pix"] * 4 + 96
            if psm not in (19, 20) or not e["pix"] or px > len(tf):
                continue
            reg, dbw = b.u64(tf, px - 48), e["blt"] & 63
            uw, uh = reg & 4095, reg >> 32 & 4095
            if not uw or not uh or px + uw * uh * 4 > len(tf):
                continue
            y, x = np.arange(uh)[:, None], np.arange(uw)[None]
            a = ((((y & ~31) * dbw + ((x >> 1) & ~31) + np.array(b.kBlock32)[(y >> 3) & 3, (x >> 3) & 7]) << 6) + np.array(b.kCol32)[y & 7, x & 7]) + tbp * 64
            self.gs[a.ravel() & (1 << 20) - 1] = (px + (y * uw + x) * 4).ravel()

    def leer(self, tbp, tbw, w, h):
        """Los índices de una textura de 4 bits, y qué parte de ella está subida."""
        np, b = self.np, self.b
        y, x = np.arange(h)[:, None], np.arange(w)[None]
        col = (y & 15) >> 2
        sx = x ^ np.where(col & 1, 4, 0)
        a = ((((y >> 2) & ~31) * (tbw >> 1) + ((x >> 2) & ~31) + np.array(b.kMlBlock4)[(y >> 4) & 7, (x >> 5) & 3]) << 9) + np.array(b.kMlCol4)[y & 3, sx & 31] + col * 128 + tbp * 512
        g = self.gs[(a >> 3) & (1 << 20) - 1]
        hay = g >= 0
        v = np.frombuffer(self.tf, np.uint8)[np.where(hay, g + (a >> 1 & 3), 0)] >> ((a & 1) * 4) & 15
        if hay.any() and not hay.all():
            v = np.where(hay, v, np.bincount(v[hay], minlength=16).argmax())
        return v.astype(np.uint8), float(hay.mean())


# ancho y alto -> cómo se sube a la PS2: TBW, y la subida de 32 bits (ancho, alto, DBW). Son las de las texturas del original
SUBIDAS = {(32, 32): (0, 16, 8, 0), (64, 64): (0, 32, 16, 0), (128, 128): (2, 64, 32, 1), (128, 256): (2, 64, 64, 1),
           (256, 128): (4, 128, 32, 2), (256, 256): (4, 128, 64, 2)}


def codificar(idx):
    """Los índices (alto x ancho) como los sube la PS2, estirados a una medida de SUBIDAS: (ancho, alto, TBW, subida, bytes)."""
    import numpy as np
    import bt3tex as b
    h, w = idx.shape
    W, H = min((s for s in SUBIDAS if s[0] >= w and s[1] >= h), key=lambda s: s[0] * s[1])
    idx = np.repeat(np.repeat(idx, H // h, 0), W // w, 1)
    tbw, uw, uh, dbw = SUBIDAS[W, H]
    g, giro = b._mapa(uw, uh, dbw, W, H, 20, tbw)
    if (g < 0).any():
        raise ValueError("subida de %d x %d" % (W, H))
    sal = np.zeros(uw * uh * 4, np.uint8)
    np.bitwise_or.at(sal, g.ravel(), (idx.astype(np.uint8) << giro.astype(np.uint8)).ravel())
    return W, H, tbw, (uw, uh, dbw), sal.tobytes()


class Modelo:
    def __init__(self, d):
        from extract_model import members, parse_pmdl
        self.d, self.mems = d, members(d)
        self.m = self.mems[2]
        _, self.recs = parse_pmdl(self.m, vertices=False)
        self.lotes = lotes_de(self.m, self.recs)
        self.tex = [campos(u64(self.m, p)) for _k, p in self.lotes]
        self.sombra = [campos(u64(self.m, p + 0x10))["cbp"] for _k, p in self.lotes]
        # el archivo de texturas: el primero donde más lotes encuentran su entrada
        mejor = None
        for i, x in enumerate(self.mems):
            t = tabla(x) if i != 2 else None
            if t:
                bien = sum(self.entera(t, c) for c in self.tex)
                if mejor is None or bien > mejor[0]:
                    mejor = bien, i, t
        if mejor is None:
            raise ValueError("sin archivo de texturas")
        self.bien, self.cual, self.t = mejor
        self.tf = self.mems[self.cual]

    @staticmethod
    def entera(t, c):
        return c["cbp"] < len(t) and t[c["cbp"]][0] == c["tbp"] and t[c["cbp"]][2:4] == (c["w"], c["h"])

    def paletas_sombra(self):
        n, m = len(self.t), self.m
        return {self.t[i][0] for i in range(m[0x50], min(n, m[0x50] + m[0x51]))}

    def normal(self):
        """Si los exportadores lo leen tal cual."""
        if self.bien != len(self.tex) or min(c["cbp"] for c in self.tex) or self.m[0x50] + self.m[0x51] > len(self.t):
            return False
        por, buenas = {}, self.paletas_sombra()
        return all(s in buenas and por.setdefault((c["cbp"], k), s) == s for (k, _p), c, s in zip(self.lotes, self.tex, self.sombra))


def donante(otros, nodo, c):
    """(índices, paleta) de la textura de ese nodo en otro traje; mejor, una de la misma medida."""
    import bt3tex as b
    mejor = None
    for o in otros:
        for (k, _p), x in zip(o.lotes, o.tex):
            if o.recs[k]["node"] == nodo and o.entera(o.t, x):
                nota = (x["w"], x["h"]) == (c["w"], c["h"])
                if mejor is None or nota > mejor[0]:
                    mejor = nota, o, x["cbp"]
        if mejor and mejor[0]:
            break
    if mejor is None:
        return None
    _n, o, k = mejor
    r = b.texture(o.tf, k)
    return None if r is None or r["psm"] != 20 else (r["idx"], r["colors"].tobytes())


def caras(d):
    """Los miembros 0xD..0x11 (texturas de la cara) que anuncian más de las que traen: {dónde está la cuenta: cuántas hay}."""
    from extract_model import members
    r, mems = {}, members(d)
    for j in range(5):
        x, o = mems[0xC + j], u32(d, 4 + 4 * (0xC + j))
        if len(x) <= 256:
            continue
        n, tb = u32(x, 0), u32(x, 4) * 4
        if not (0 < n < 256 and tb + 64 * n <= len(x)):
            continue
        hay = 0
        while hay < n:
            px = u32(x, tb + 64 * hay) * 4 + 96
            if px > len(x) or px + (u64(x, px - 48) & 4095) * (u64(x, px - 48) >> 32 & 4095) * 4 > len(x):
                break
            hay += 1
        if 0 < hay < n:
            r[o] = hay
    return r


def modelo(d, otros=()):
    """El archivo del modelo como los del original, o None si ya lo está. `otros`: los demás trajes del personaje (Modelo)."""
    import bt3tex as b
    quitar = caras(d)
    if quitar:
        d = bytearray(d)
        for o, n in quitar.items():
            struct.pack_into("<I", d, o, n)
        d = bytes(d)
    x = Modelo(d)
    if x.normal():
        return d if quitar else None
    t, m = x.t, bytearray(x.m)
    m[0x51] = max(0, min(m[0x51], len(t) - m[0x50]))        # las paletas de sombra que de verdad hay
    nuevas, de = [], {}         # [(entrada de la que sale, medida, TBW, subida, píxeles, paleta o None)], y clave -> CBP en el archivo nuevo
    memoria = None
    clut = lambda k: u32(x.tf, u32(x.tf, 4) * 4 + 64 * k + 4)  # noqa: E731

    def anadir(clave, origen, idx, paleta):
        de[clave] = len(t) + len(nuevas)
        nuevas.append((origen, *codificar(idx), paleta))
        return de[clave]

    def resolver(c, nodo):
        """La entrada del archivo de texturas para ese TEX0."""
        nonlocal memoria
        if x.entera(t, c):
            return c["cbp"]
        k, igual = c["cbp"], c["cbp"] < len(t) and t[c["cbp"]][4] == 20
        clave = c["tbp"], c["tbw"], c["w"], c["h"], k
        if clave in de:
            return de[clave]
        if igual and (c["h"] > 256 or c["w"] > 256):    # un TH que la PS2 no tiene
            de[clave] = k
            return k
        if igual:
            memoria = memoria or Memoria(x.tf, t)
            idx, parte = memoria.leer(c["tbp"], c["tbw"], c["w"], c["h"])
            if parte >= 0.5:
                return anadir(clave, k, idx, None)
        # fuera de lo que sube el modelo
        clave = clave + (nodo,)
        if clave in de:
            return de[clave]
        r = donante(otros, nodo, c)
        if r:
            return anadir(clave, k if igual else 0, *r)
        de[clave] = k if igual else min(c["cbp"] for c in x.tex if x.entera(t, c))
        return de[clave]

    final = [resolver(c, x.recs[k]["node"]) for (k, _p), c in zip(x.lotes, x.tex)]
    # la entrada 0 tiene que usarse: los exportadores cuentan desde la menor
    menor = min(final)
    cero = None
    if menor:
        cero, final = menor, [0 if k == menor else k for k in final]
        de = {a: 0 if k == menor else k for a, k in de.items()}
    # sombras: una paleta por lote (textura, registro), y que exista
    buenas, usa = x.paletas_sombra(), collections.defaultdict(collections.Counter)
    for (k, _p), s in zip(x.lotes, x.sombra):
        if s in buenas:
            usa[k][s] += 1
            usa[None][s] += 1
    sombra = [s if s in buenas or not usa[None] else (usa[k] or usa[None]).most_common(1)[0][0] for (k, _p), s in zip(x.lotes, x.sombra)]
    por, copias = {}, {}
    for i, ((k, _p), e, s) in enumerate(zip(x.lotes, final, sombra)):
        if por.setdefault((e, k), s) != s:
            if (e, s) not in copias:
                copias[e, s] = len(t) + len(nuevas)
                nuevas.append((e, None))
            final[i] = copias[e, s]
    if len(set(final)) > MAX_TEX:
        raise ValueError("%d texturas" % len(set(final)))

    # el archivo de texturas: lo que había, los píxeles y paletas nuevos, y la tabla entera al final
    tb, tf = u32(x.tf, 4) * 4, bytearray(x.tf)
    tf += bytes(-len(tf) % 16)
    entradas = [bytearray(x.tf[tb + 64 * k:tb + 64 * k + 64]) for k in range(len(t))]
    if cero is not None:
        entradas[0] = bytearray(entradas[cero])
        struct.pack_into("<2i", entradas[0], 0x20, 0, 0)
    tbp = max(e[0] for e in t) + 256
    for origen, *resto in nuevas:
        e = bytearray(entradas[origen])
        if resto[0] is not None:
            w, h, tbw, (uw, uh, dbw), px, paleta = resto
            cab = bytearray(x.tf[u32(e, 0) * 4:u32(e, 0) * 4 + 96])
            struct.pack_into("<Q", cab, 48, uw | uh << 32)
            struct.pack_into("<I", e, 0, len(tf) // 4)
            tf += cab + px
            if paleta:
                cab = x.tf[u32(e, 4) * 4:u32(e, 4) * 4 + 96]
                struct.pack_into("<I", e, 4, len(tf) // 4)
                tf += cab + paleta
                tf += bytes(-len(tf) % 16)
            struct.pack_into("<i", e, 8, len(px))
            struct.pack_into("<i", e, 0x10, len(px) // 256)
            struct.pack_into("<I", e, 0x18, u32(e, 0x18) & ~0x3F | dbw)
            struct.pack_into("<Q", e, 0x30, cambiar_tex0(u64(e, 0x30), 0, 0, tbw, w, h))
        k = len(entradas)
        struct.pack_into("<2i", e, 0x20, tbp, k)
        tbp += 256
        e[0x28:0x2A] = MARCA + bytes([origen if origen < len(t) else entradas[origen][0x29]])
        entradas.append(e)
    struct.pack_into("<II", tf, 0, len(entradas), len(tf) // 4)
    tf += b"".join(entradas)
    tn = tabla(tf)

    def poner(b_, p, k, s=None):
        struct.pack_into("<Q", b_, p, cambiar_tex0(u64(b_, p), tn[k][0], k, campos(u64(entradas[k], 0x30))["tbw"], tn[k][2], tn[k][3]))
        if s is not None:
            v = u64(b_, p + 0x10)
            struct.pack_into("<Q", b_, p + 0x10, v & ~(0x3FFF << 37) | s << 37)
    for (_k, p), k, s in zip(x.lotes, final, sombra):
        poner(m, p, k, s)
    n = u32(d, 0)
    ofs = [u32(d, 4 + 4 * i) for i in range(n)]
    nuevo = {ofs[2]: bytes(m), ofs[x.cual]: bytes(tf)}
    # las bocas (miembros 3 a 10) son cadenas sueltas con los mismos TEX0
    for i in range(3, 11):
        if not ofs[i] or ofs[i] in nuevo or len(x.mems[i]) < 64 or x.mems[i][3] >> 4 != 6:
            continue
        y, p = bytearray(x.mems[i]), 0
        while p + 0x2C <= len(y) and u32(y, p) != RET:
            if u32(y, p) == UNPACK:
                c = campos(u64(y, p + 0x14))
                k = de.get((c["tbp"], c["tbw"], c["w"], c["h"], c["cbp"]))
                if k is None and x.entera(t, c):
                    k = 0 if c["cbp"] == cero else c["cbp"]
                if k is not None:
                    poner(y, p + 0x14, k)
            p += 4
        nuevo[ofs[i]] = bytes(y)
    # y el archivo, con cada parte en su orden
    orden = sorted({o for o in ofs if o})
    fines = dict(zip(orden, orden[1:] + [len(d)]))
    sal, sitio = bytearray(d[:orden[0]]), {}
    for o in orden:
        sal += bytes(-(len(sal) - o) % 64)          # la misma alineación que tenía
        sitio[o] = len(sal)
        sal += nuevo.get(o, d[o:fines[o]])
    for i, o in enumerate(ofs):
        struct.pack_into("<I", sal, 4 + 4 * i, sitio.get(o, 0))
    sal = bytes(sal)
    if not Modelo(sal).normal():
        raise ValueError("no queda como los del original")
    return sal


def trajes(c, ds):
    """Los trajes de un personaje, {índice: bytes}: ({índice: bytes nuevos}, avisos)."""
    sale, avisos, leidos = {}, [], {}
    for i, d in ds.items():
        try:
            leidos[i] = Modelo(d)
        except Exception as e:
            avisos.append("personaje %d, traje %d: %s" % (c, i + 1 - MODELOS - 10 * c, e))
    for i, d in ds.items():
        if i not in leidos:
            continue
        try:
            x = modelo(d, [leidos[j] for j in sorted(leidos) if j != i])
            if x is not None:
                sale[i] = x
        except Exception as e:
            avisos.append("personaje %d, traje %d: %s: %s" % (c, i + 1 - MODELOS - 10 * c, type(e).__name__, e))
    return sale, avisos


def modelos(f, destino, va=lambda x: None):
    """PZS3US1.AFS. False si ya está como el original (y no escribe nada)."""
    ents, cambios, avisos = indice(f), {}, []
    with ProcessPoolExecutor(max(1, min(8, os.cpu_count() or 1)), mp_context=multiprocessing.get_context("spawn")) as ex:
        por = []
        for c in range(PERSONAJES):
            ids = [MODELOS + c * 10 + t - 1 for t in range(TRAJES)]
            ds = {}
            for i in ids:
                if i < len(ents) and ents[i][1] > 64:
                    f.seek(ents[i][0])
                    ds[i] = f.read(ents[i][1])
            por.append(ex.submit(trajes, c, ds))
            # no más de unos cuantos personajes a la vez en la memoria
            if len(por) >= 24:
                a, b = por[len(por) - 24].result()
            va(0.5 * c / PERSONAJES)
        for x in por:
            a, b = x.result()
            cambios.update(a)
            avisos += b
    for a in avisos:
        print("aviso: " + a, flush=True)
    if not cambios:
        return False
    print("modelos: %d trajes con las texturas puestas como en el original" % len(cambios), flush=True)
    escribir_afs(f, ents, cambios, destino, lambda x: va(0.5 + 0.5 * x))
    return True


def normalizar(f, nombre, destino, ffmpeg="ffmpeg", va=lambda x: None):
    """`f`: el AFS abierto (seek y read). True si ha escrito `destino`; False si no hacía falta."""
    if nombre.upper() == "PZS3US2.AFS":
        return audio(f, destino, ffmpeg, va)
    if nombre.upper() == "PZS3US1.AFS":
        return modelos(f, destino, va)
    raise ValueError(nombre)


def main():
    argv, ffmpeg = sys.argv[1:], "ffmpeg"
    if "--ffmpeg" in argv:
        k = argv.index("--ffmpeg")
        ffmpeg = argv[k + 1]
        del argv[k:k + 2]
    if len(argv) != 2:
        print(__doc__)
        return 2
    with open(argv[0], "rb") as f:
        hecho = normalizar(f, os.path.basename(argv[0]), argv[1], ffmpeg)
    if hecho:
        # la fecha del disco: lo ya exportado de él sigue valiendo
        t = os.stat(argv[0]).st_mtime_ns
        os.utime(argv[1], ns=(t, t))
    return 0 if hecho else 3


if __name__ == "__main__":
    sys.exit(main())
