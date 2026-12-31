"""Pruebas de Scripts/exportar_menu.py. Las que usan datos del juego fallan (no se saltan) si falta el AFS.

    python3 -m unittest discover -s Scripts/pruebas -v
"""
import functools
import os
import struct
import sys
import tempfile
import unittest

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(AQUI))
import exportar_menu as em  # noqa: E402
from exportar_menu import (convertir_fuente, convertir_seccion, convertir_textura,  # noqa: E402
                           descomprimir_bpe,
                           desentrelazar_t4, desentrelazar_t8, exportar, exportar_archivo, paleta_fuente, paleta_psp,
                           swizzle_psp)

AFS = os.path.join(AQUI, "..", "..", "..", "Source", "respaldos", "PZS3US1.AFS.original")
AFS2 = os.path.join(AQUI, "..", "..", "..", "PSP_prueba", "BT3PSP", "disc", "DATA", "PZS3US2.AFS")

# Escritas aquí otra vez, a mano, para que un cambio accidental de PANTALLAS se note.
TEXTURAS = {
    (0x1C2, 1): [(1,), (2,), (3,), (14,), (5,), (6,), (7,), (8,), (9,), (10,), (12, 1), (12, 2), (12, 3), (12, 4)],
    (0x1C2, 2): [(n,) for n in range(1, 20)] + [(23,), (24,), (25,), (26,), (21, 1), (22, 1)],
    (0x1C6, 1): [(n,) for n in (*range(1, 7), *range(9, 31), 34)] + [(35, 1), (35, 2), (35, 3), (35, 4), (31, 1), (32, 1)],
    (0x1DA, 1): [(1,)],
    (0x1DA, 2): [(1, 1), (1, 2), (1, 3), (1, 4)],
    (0x1DA, 3): [(n,) for n in range(3, 9)],
    (5, None): [(8,)],
}
# Los mensajes que cambia textos_psp.py: dónde está el bloque y cuánto mide.
MENSAJES = {(0x1C2, 1): (12, 6), (0x1C6, 1): (35, 6), (0x1DA, 2): (1, 6)}
FUENTES = {(5, None): [(1,), (2,)]}


def u32(d, pos):
    return struct.unpack_from("<I", d, pos)[0]


@functools.lru_cache(None)
def archivos():
    """{id: bytes} de los archivos usados; el AFS se lee una sola vez por proceso."""
    return em.leer_afs(AFS, [0x1C2, 0x1C6, 0x1DA, 4, 5])


@functools.lru_cache(None)
def seccion_comprimida(n, ident=0x1C2):
    d = archivos()[ident]
    return d[u32(d, 4 * n):u32(d, 4 * (n + 1))]


@functools.lru_cache(None)
def original(ident, sec):
    return archivos()[5] if sec is None else descomprimir_bpe(seccion_comprimida(sec, ident))


@functools.lru_cache(None)
def exportado(ident):
    return exportar_archivo(archivos()[ident], ident)


def convertido(ident, sec):
    return exportado(ident)[0]["a%04x.bin" % ident if sec is None else "a%04x_s%02d.bin" % (ident, sec)]


def base_de(d, ruta):
    base = 0
    for n in ruta:
        base += u32(d, base + 4 * n) & ~3
    return base


def entradas(ident, sec):
    """(ruta, entrada, posición de la TexEntry, píxeles, tamaño, paleta, tamaño) según la sección original."""
    d = original(ident, sec)
    for ruta in TEXTURAS[ident, sec]:
        b = base_de(d, ruta)
        for i in range(u32(d, b)):
            e = b + u32(d, b + 4) * 4 + i * 0x40
            po, co, ps, cs = struct.unpack_from("<4I", d, e)
            yield ruta, i, e, b + po * 4, ps, b + co * 4, cs
    for ruta in FUENTES.get((ident, sec), []):
        b = base_de(d, ruta)
        e = b + u32(d, b + 0xC)
        po, co, ps, cs = struct.unpack_from("<4I", d, e)
        yield ruta, 0, e, b + po, ps, b + co, cs


def entrelazar_t8(pix, ancho, alto):
    """Índices lineales -> bytes en el orden en que se suben como PSMCT32 (rectángulo de ancho/2 x alto/2).

    Definición de los bloques del GS: un bloque PSMT8 de 16 x 16 ocupa el mismo sitio que uno PSMCT32 de 8 x 8.
    Cada columna (16 x 4 texeles) son 2 filas de 8 palabras. Las filas y, y + 2 de una columna comparten fila de
    palabras; la mitad izquierda (x < 8) va en los bytes 0 y 1 y la derecha en los bytes 2 y 3. La pareja de
    palabras se cruza (4 posiciones) en las filas 2-3 de las columnas pares y en las 0-1 de las impares.
    """
    paso = ancho * 2
    sal = bytearray(len(pix))
    for y in range(alto):
        cruce = 4 if ((y + 2) >> 2) & 1 else 0
        fila_ct32 = (y // 16) * 8 + ((y % 16) // 4) * 2 + (y & 1)
        for x in range(ancho):
            palabra = (x // 16) * 8 + ((x + cruce) & 7)
            byte = ((y >> 1) & 1) + (2 if x & 8 else 0)
            sal[fila_ct32 * paso + palabra * 4 + byte] = pix[y * ancho + x]
    return bytes(sal)


def entrelazar_t4(pix, ancho, alto):
    """Índices lineales (el izquierdo en los 4 bits bajos) -> bytes en el orden en que se suben como PSMCT32
    (rectángulo de ancho/2 x alto/4).

    Definición de los bloques del GS, sin las tablas del exportador: una página PSMT4 de 128 x 128 ocupa el mismo sitio
    que una PSMCT32 de 64 x 32, y un bloque de 32 x 16 el de uno de 8 x 8. El número de bloque intercala los bits de
    fila y columna, empezando por la fila en PSMT4 y por la columna en PSMCT32: el bloque (columna, fila) de una página
    PSMT4 es el (fila, columna) de la PSMCT32. Dentro de la columna de 32 x 4 todo es como en PSMT8 (ver entrelazar_t8),
    con cuatro grupos de 8 texeles por palabra en vez de dos y 4 bits en vez de 8.
    """
    paso = ancho * 2
    sal = bytearray(len(pix))
    for y in range(alto):
        cruce = 4 if ((y + 2) >> 2) & 1 else 0
        for x in range(ancho):
            bloque_x, bloque_y = x % 128 // 32, y % 128 // 16
            ct32_x = x // 128 * 64 + bloque_y * 8 + ((x + cruce) & 7)
            ct32_y = y // 128 * 32 + bloque_x * 8 + y % 16 // 4 * 2 + (y & 1)
            nibble = (x % 32 // 8) * 2 + ((y >> 1) & 1)
            valor = pix[(y * ancho + x) >> 1] >> (4 * (x & 1)) & 15
            sal[ct32_y * paso + ct32_x * 4 + nibble // 2] |= valor << (4 * (nibble & 1))
    return bytes(sal)


def quitar_swizzle(pix, fila, alto):
    """Bloques de 16 bytes x 8 filas -> filas seguidas, calculando la dirección de cada trozo de 16 bytes."""
    return b"".join(pix[y // 8 * 8 * fila + x * 8 + y % 8 * 16:][:16] for y in range(alto) for x in range(0, fila, 16))


def patron(n):
    return bytes((i * 7 + (i >> 8) * 13 + (i >> 5)) & 0xFF for i in range(n))


def paquete(datos, ancho, alto):
    """Paquete de subida de la PS2: 0x60 bytes de etiquetas, los datos y 0x20 de TEXFLUSH."""
    cab = struct.pack("<4I2Q", 0, 0, 0, 0, 0, 0)
    cab += struct.pack("<4Q", 0, 0x51, ancho | (alto << 32), 0x52)
    cab = cab.ljust(0x50, b"\0") + struct.pack("<2Q", (2 << 58) | (1 << 15) | (len(datos) // 16), 0)
    return cab + datos + b"\xEE" * 0x20


def archivo_textura(entr):
    """Archivo de texturas mínimo. entr: lista de (pix o índice compartido o None, clut, psm, log2 ancho, log2 alto)."""
    n = len(entr)
    tabla, cuerpo, pos = b"", b"", []
    ini = 0x20 + n * 0x40
    for pix, clut, psm, lw, lh in entr:
        w, h = 1 << lw, 1 << lh
        if isinstance(pix, int):
            po, ps = pos[pix]
        elif pix is None:
            po = ps = 0
        else:
            po = ini + len(cuerpo)
            p = paquete(pix, w // 2, h // 2 if psm != 0x14 else h // 4)
            ps = len(p)
            cuerpo += p
        pos.append((po, ps))
        co = ini + len(cuerpo)
        c = paquete(clut, 16 if len(clut) == 0x400 else 8, 16 if len(clut) == 0x400 else 2)
        cuerpo += c
        tex0 = ((w // 128 * 2) << 14) | (psm << 20) | (lw << 26) | (lh << 30)
        tabla += struct.pack("<4I4i2I2iQ2I", po // 4, co // 4, ps, len(c), 0, 0, w // 128, 0, 0, 0, 0, 0, tex0, 0, 0)
    return struct.pack("<8I", n, 8, 0, 0, 0, 0, 0, 0) + tabla + cuerpo


class Bpe(unittest.TestCase):
    def test_bpe_tamano_exacto(self):
        self.assertEqual(len(descomprimir_bpe(seccion_comprimida(1))), 1709376)
        self.assertEqual(len(original(0x1C2, 2)), 2714752)

    def test_archivo_correcto(self):
        for sec, sub in ((1, 11), (2, 20)):
            d = original(0x1C2, sec)
            b = base_de(d, (sub,))
            self.assertEqual(d[b:b + 3], b"FOD")

    def test_bpe_truncado_falla(self):
        with self.assertRaises(ValueError):
            descomprimir_bpe(seccion_comprimida(1)[:5000])


class Entrelazado(unittest.TestCase):
    def test_desentrelazar_t8_es_permutacion(self):
        n = 128 * 64
        bajo = desentrelazar_t8(bytes(i & 0xFF for i in range(n)), 128, 64)
        alto = desentrelazar_t8(bytes(i >> 8 for i in range(n)), 128, 64)
        self.assertEqual(sorted(a | (b << 8) for a, b in zip(bajo, alto)), list(range(n)))

    def test_t8_entrelazar_y_volver(self):
        for w, h in ((128, 64), (32, 32), (64, 64), (512, 32), (128, 256), (256, 512), (512, 256)):
            x = patron(w * h)
            self.assertEqual(desentrelazar_t8(entrelazar_t8(x, w, h), w, h), x, (w, h))

    def test_desentrelazar_t4_es_permutacion(self):
        for w, h in ((32, 32), (64, 64), (128, 256), (512, 128)):
            n = w * h
            valores = [0] * n
            for desp in range(0, 20, 4):
                nib = [(i >> desp) & 15 for i in range(n)]
                sal = desentrelazar_t4(bytes(nib[k] | (nib[k + 1] << 4) for k in range(0, n, 2)), w, h)
                for i in range(n):
                    valores[i] |= ((sal[i >> 1] >> (4 * (i & 1))) & 15) << desp
            self.assertEqual(sorted(valores), list(range(n)), (w, h))

    def test_t4_entrelazar_y_volver(self):
        for w, h in ((32, 32), (64, 64), (128, 128), (128, 256), (512, 128), (512, 256)):
            x = patron(w * h // 2)
            self.assertEqual(desentrelazar_t4(entrelazar_t4(x, w, h), w, h), x, (w, h))

    def test_t4_medidas_no_admitidas(self):
        # Los bloques de 128 x 64 a 4 bits no llenan un rectángulo de 64 x 16 en 32 bits.
        with self.assertRaisesRegex(ValueError, "medidas T4 no admitidas: 128 x 64"):
            desentrelazar_t4(bytes(128 * 64 // 2), 128, 64)

    def test_swizzle_bloques_16x8(self):
        lineal = bytes(y * 16 + x // 16 for y in range(16) for x in range(32))  # 32 bytes por fila, 16 filas
        sal = swizzle_psp(lineal, 32, 16)
        self.assertEqual(sal[0:16], lineal[0:16])
        self.assertEqual(sal[16:32], lineal[32:48])        # segunda fila del primer bloque
        self.assertEqual(sal[128:144], lineal[16:32])      # segundo bloque
        self.assertEqual(sal[256:272], lineal[8 * 32:8 * 32 + 16])

    def test_swizzle_pequeno_falla(self):
        for fila, alto in ((8, 16), (32, 4), (24, 8), (16, 12)):
            with self.assertRaises(ValueError):
                swizzle_psp(bytes(fila * alto), fila, alto)


class Paletas(unittest.TestCase):
    def test_paleta_alfa(self):
        clut = bytes((1, 2, 3, 0x80, 4, 5, 6, 0x40, 7, 8, 9, 0, 1, 1, 1, 0xFF)) + bytes(48)
        self.assertEqual(paleta_psp(clut, 16)[:16], bytes((1, 2, 3, 255, 4, 5, 6, 127, 7, 8, 9, 0, 1, 1, 1, 255)))

    def test_paleta_256_orden_csm1(self):
        sal = paleta_psp(b"".join(bytes((i, 0, 0, 0)) for i in range(256)), 256)[::4]
        for g in range(0, 256, 32):
            orden = list(range(g, g + 8)) + list(range(g + 16, g + 24)) + list(range(g + 8, g + 16)) \
                + list(range(g + 24, g + 32))
            self.assertEqual(list(sal[g:g + 32]), orden)

    def test_paleta_16_sin_reordenar(self):
        self.assertEqual(list(paleta_psp(b"".join(bytes((i, 0, 0, 0)) for i in range(16)), 16)[::4]), list(range(16)))

    def test_paleta_fuente_cuatro_subpaletas(self):
        # Subida de 16 x 16; la subpaleta k son las 2 primeras filas del bloque 8 x 8 número k.
        sal = paleta_fuente(b"".join(bytes((i, 0, 0, 0x80)) for i in range(256)))
        self.assertEqual(len(sal), 0x400)
        self.assertEqual(sal[0x100:], bytes(0x300))
        for k, ini in enumerate((0, 8, 128, 136)):
            sub = sal[k * 0x40:(k + 1) * 0x40]
            self.assertEqual(list(sub[::4]), list(range(ini, ini + 8)) + list(range(ini + 16, ini + 24)))
            self.assertEqual(set(sub[3::4]), {255})

    def test_paleta_fuente_real(self):
        d, s = original(5, None), convertido(5, None)
        for ruta, _, _, _, _, clut, _ in entradas(5, None):
            if ruta in FUENTES[5, None]:
                self.assertEqual(s[clut + 0x60:clut + 0x460], paleta_fuente(d[clut + 0x60:clut + 0x460]))


class Conversion(unittest.TestCase):
    def test_formato_desconocido_falla(self):
        d = bytearray(original(0x1C2, 1))
        e = [x for x in entradas(0x1C2, 1) if x[0] == (2,)][3][2]
        tex0 = struct.unpack_from("<Q", d, e + 0x30)[0]
        struct.pack_into("<Q", d, e + 0x30, tex0 & ~(0x3F << 20))
        with self.assertRaises(ValueError) as c:
            convertir_seccion(d, 0x1C2, 1)
        for trozo in ("0x1c2", "sección 1", "subsección 2", "entrada 3"):
            self.assertIn(trozo, str(c.exception))

    def test_marca_ocupada_falla(self):
        d = bytearray(original(0x1C2, 1))
        e = next(entradas(0x1C2, 1))[2]
        d[e + 0x2F] = 1
        with self.assertRaises(ValueError):
            convertir_seccion(d, 0x1C2, 1)

    def test_convertir_dos_veces_falla(self):
        with self.assertRaises(ValueError):
            convertir_seccion(bytearray(convertido(0x1C2, 1)), 0x1C2, 1)

    def test_t8_completa(self):
        x = patron(64 * 32)
        clut = patron(0x400)
        d = bytearray(archivo_textura([(entrelazar_t8(x, 64, 32), clut, 0x13, 6, 5)]))
        convertir_textura(d, 0, 0)
        po, co = u32(d, 0x20) * 4, u32(d, 0x24) * 4
        self.assertEqual(d[po + 0x60:po + 0x60 + 64 * 32], swizzle_psp(x, 64, 32))
        self.assertEqual(d[co + 0x60:co + 0x460], paleta_psp(clut, 256))
        self.assertEqual(d[po + 0x60 + 64 * 32:po + 0x80 + 64 * 32], b"\xEE" * 0x20)

    def test_t4_completa(self):
        x, clut = patron(64 * 64 // 2), patron(0x40)
        d = bytearray(archivo_textura([(entrelazar_t4(x, 64, 64), clut, 0x14, 6, 6)]))
        convertir_textura(d, 0, 0)
        po, co = u32(d, 0x20) * 4, u32(d, 0x24) * 4
        self.assertEqual(d[po + 0x60:po + 0x60 + 64 * 32], swizzle_psp(x, 32, 64))
        self.assertEqual(d[co + 0x60:co + 0xA0], paleta_psp(clut, 16))
        self.assertEqual(d[po + 0x60 + 64 * 32:po + 0x80 + 64 * 32], b"\xEE" * 0x20)

    def test_fuente_completa(self):
        x, clut = patron(128 * 128 // 2), patron(0x400)
        pix, pal = paquete(entrelazar_t4(x, 128, 128), 64, 32), paquete(clut, 16, 16)
        tex0 = (2 << 14) | (0x14 << 20) | (7 << 26) | (7 << 30)
        d = bytearray(struct.pack("<16I", 0, 0, 0, 0x40, *[0] * 12))
        d += struct.pack("<4I4i2I2iQ2I", 0x80, 0x80 + len(pix), len(pix), len(pal), 0, 0, 1, 0, 0, 0, 0, 0, tex0, 0, 0)
        d += pix + pal
        convertir_fuente(d, 0)
        self.assertEqual(d[0xE0:0xE0 + len(x)], swizzle_psp(x, 64, 128))
        co = 0x80 + len(pix) + 0x60
        self.assertEqual(d[co:co + 0x400], paleta_fuente(clut))

    def test_t4_no_admitida_dice_donde(self):
        d = bytearray(original(5, None))
        _, _, e, p, _, _, _ = next(x for x in entradas(5, None) if x[0] == (8,) and x[4] == 0x880)
        # Una textura de 64 x 64 pasa a 128 x 32, con la subida que le tocaría (64 x 8).
        tex0 = struct.unpack_from("<Q", d, e + 0x30)[0] & ~((0x3F << 14) | (0xFF << 26))
        struct.pack_into("<Q", d, e + 0x30, tex0 | (2 << 14) | (7 << 26) | (5 << 30))
        struct.pack_into("<I", d, e + 0x18, 1)
        struct.pack_into("<Q", d, p + 0x30, 64 | (8 << 32))
        with self.assertRaisesRegex(ValueError, "archivo 0x5, .*subsección 8, entrada 20: medidas T4 no admitidas"):
            convertir_seccion(d, 5, None)

    def test_sin_pixeles_usa_la_entrada_0(self):
        pal = [patron(0x400), bytes(reversed(patron(0x400)))]
        d = bytearray(archivo_textura([(patron(64 * 32), pal[0], 0x13, 6, 5), (None, pal[1], 0, 0, 0)]))
        una = bytearray(archivo_textura([(patron(64 * 32), pal[0], 0x13, 6, 5)]))
        convertir_textura(una, 0, 0)
        convertir_textura(d, 0, 0)
        convertir_textura(d, 0, 1)
        p, q = u32(d, 0x20) * 4, u32(una, 0x20) * 4
        self.assertEqual(d[p:p + 0x80 + 64 * 32], una[q:q + 0x80 + 64 * 32])
        c = u32(d, 0x64) * 4
        self.assertEqual(d[c + 0x60:c + 0x460], paleta_psp(pal[1], 256))

    def test_dato_compartido_una_vez(self):
        x, pal = patron(64 * 32), patron(0x400)
        d = bytearray(archivo_textura([(entrelazar_t8(x, 64, 32), pal, 0x13, 6, 5), (0, pal, 0x13, 6, 5)]))
        convertir_textura(d, 0, 0)
        convertir_textura(d, 0, 1)
        p = u32(d, 0x20) * 4
        self.assertEqual(d[p + 0x60:p + 0x60 + 64 * 32], swizzle_psp(x, 64, 32))

    def test_datos_sin_alinear_fallan(self):
        d = bytearray(4) + bytearray(archivo_textura([(patron(64 * 32), patron(0x400), 0x13, 6, 5)]))
        with self.assertRaises(ValueError):
            convertir_textura(d, 4, 0)


class Ocupacion(unittest.TestCase):
    @staticmethod
    def leer(cab):
        marca, _, lc, lf, _ = struct.unpack_from("<4s4B", cab)
        return marca, lc, lf, struct.unpack_from("<32H", cab, 8)

    def test_celdas_y_vecinas(self):
        nada, algo = bytes(4), b"\x01\x02\x03\x10"
        pal = nada + algo * 255
        x = bytearray(64 * 32)
        x[10 * 64 + 20] = 5             # en medio de la celda (2, 1): 8 x 8
        cab = em.ocupacion(bytes(x), 64, 32, [pal])
        self.assertEqual(len(cab), 0x60)
        marca, lc, lf, filas = self.leer(cab)
        self.assertEqual((marca, lc, lf), (b"OCU1", 3, 3))
        self.assertEqual(filas, (0, 1 << 2) + (0,) * 30)
        x = bytearray(64 * 32)
        x[0] = 5                        # en la esquina: no toca las celdas del otro lado
        filas = self.leer(em.ocupacion(bytes(x), 64, 32, [pal]))[3]
        self.assertEqual(filas[:4], (1, 0, 0, 0))
        x = bytearray(64 * 32)
        x[15 * 64 + 16] = 5             # borde de cuatro celdas
        self.assertEqual(self.leer(em.ocupacion(bytes(x), 64, 32, [pal]))[3][:4], (0, 6, 6, 0))

    def test_vale_para_todas_las_paletas(self):
        una, otra = bytes(4) * 16, bytes(12) + b"\0\0\0\1" + bytes(48)
        x = bytes([3]) * (32 * 32)
        self.assertEqual(set(self.leer(em.ocupacion(x, 32, 32, [una]))[3]), {0})
        self.assertEqual(self.leer(em.ocupacion(x, 32, 32, [una, otra]))[3][:4], (15,) * 4)

    def test_medidas_grandes(self):
        for w, h, lc, lf in ((512, 512, 5, 4), (512, 32, 5, 3), (128, 256, 3, 3), (256, 512, 4, 4)):
            m = self.leer(em.ocupacion(bytes([1]) * (w * h), w, h, [b"\0\0\0\xff" * 256]))
            self.assertEqual(m[:3], (b"OCU1", lc, lf))
            self.assertEqual(m[3], ((1 << (w >> lc)) - 1,) * (h >> lf) + (0,) * (32 - (h >> lf)))

    def test_datos_reales(self):
        """Cada texel con alfa cae en una celda marcada, y las celdas sin marcar no tienen ninguno."""
        s, vacias = convertido(0x1C2, 2), 0
        for ruta, _, e, p, ps, c, _ in entradas(0x1C2, 2):
            if not ps or ruta not in ((4,), (12,), (16,)):
                continue
            tex0 = struct.unpack_from("<Q", s, e + 0x30)[0]
            w, h = 1 << (tex0 >> 26 & 15), 1 << (tex0 >> 30 & 15)
            self.assertEqual(tex0 >> 20 & 0x3F, 0x13)
            marca, lc, lf, filas = self.leer(s[p:p + 0x60])
            self.assertEqual(marca, b"OCU1")
            lineal = quitar_swizzle(s[p + 0x60:p + ps - 0x20], w, h)
            alfa = lineal.translate(s[c + 0x63:c + 0x460:4])
            for y in range(h):
                for col in range(w >> lc):
                    if not filas[y >> lf] >> col & 1:
                        self.assertFalse(any(alfa[y * w + (col << lc):y * w + (col + 1 << lc)]))
                        vacias += 1
        self.assertGreater(vacias, 1000)


class Exportacion(unittest.TestCase):
    def test_solo_cambian_las_texturas_listadas(self):
        for ident, sec in TEXTURAS:
            d, s = original(ident, sec), convertido(ident, sec)
            pos = 0
            tramos = []
            for ruta, _, e, p, ps, c, cs in entradas(ident, sec):
                cab = 0 if ps and ruta not in FUENTES.get((ident, sec), []) else 0x60     # la ocupación
                tramos += [(e + 0x28, e + 0x2C), (p + cab, p + ps - 0x20), (c + 0x60, c + cs - 0x20)]
            if (ident, sec) in MENSAJES:
                b = base_de(d, MENSAJES[ident, sec])
                tramos.append((b + 4 * 67, b + 0x23C0))         # los textos; la tabla de delante no cambia
            for ini, fin in sorted(tramos):
                self.assertGreaterEqual(ini, pos)
                self.assertEqual(d[pos:ini], s[pos:ini], (hex(ident), sec, hex(pos)))
                pos = fin
            self.assertEqual(d[pos:], s[pos:])

    def test_pixeles_t4_reales(self):
        """Los píxeles T4 exportados, sin swizzle y vueltos a entrelazar, son los del disco."""
        cuantas = 0
        for ident, sec in TEXTURAS:
            d, s = original(ident, sec), convertido(ident, sec)
            for ruta, i, e, p, ps, _, _ in entradas(ident, sec):
                tex0 = struct.unpack_from("<Q", d, e + 0x30)[0]
                if tex0 >> 20 & 0x3F != 0x14:
                    continue
                if not ps:
                    continue
                w, h = 1 << (tex0 >> 26 & 15), 1 << (tex0 >> 30 & 15)
                lineal = quitar_swizzle(s[p + 0x60:p + ps - 0x20], w // 2, h)
                self.assertEqual(entrelazar_t4(lineal, w, h), d[p + 0x60:p + ps - 0x20], (hex(ident), sec, ruta, i))
                cuantas += 1
        self.assertEqual(cuantas, 85)

    def test_todas_las_listadas_llevan_marca(self):
        total = 0
        for ident, sec in TEXTURAS:
            s = convertido(ident, sec)
            for ruta, i, e, _, _, _, _ in entradas(ident, sec):
                self.assertEqual(s[e + 0x28:e + 0x30], struct.pack("<II", 0x50535031, 0), (hex(ident), sec, ruta, i))
                total += 1
        self.assertEqual(total, 40 + 7 + 71 + 5 + 28 + 2 + 155)

    def test_datos_alineados_a_16(self):
        for ident, sec in TEXTURAS:
            for _, _, _, p, _, c, _ in entradas(ident, sec):
                self.assertEqual(((p + 0x60) % 16, (c + 0x60) % 16), (0, 0))

    def test_tamano_de_seccion_no_cambia(self):
        for ident, sec in TEXTURAS:
            self.assertEqual(len(convertido(ident, sec)), len(original(ident, sec)))

    def test_opciones_seccion(self):
        self.assertEqual(len(descomprimir_bpe(seccion_comprimida(1, 0x1C6))), 5221056)
        self.assertEqual(len(original(0x1DA, 3)), 1217024)

    def test_tablas_de_personajes_y_objetos(self):
        """El archivo 4 se copia tal cual."""
        self.assertEqual(exportado(4)[0], {"a0004.bin": archivos()[4]})
        self.assertEqual(len(archivos()[4]), 23744)

    def test_icono_de_la_partida(self):
        import io
        from PIL import Image
        im = Image.open(io.BytesIO(em.icono_partida(convertido(0x1C2, 1))))
        self.assertEqual((im.size, im.format), ((144, 80), "PNG"))
        self.assertGreater(len(im.convert("RGB").getcolors(144 * 80)), 200)     # no es un color liso

    def test_tabla_y_descriptores(self):
        t = exportado(0x1C2)[0]["a01c2.bin"]
        self.assertEqual(u32(t, 0), 2)
        for sec, tam in ((1, 1709376), (2, 2714752)):
            p = u32(t, 4 * sec)
            self.assertEqual(p % 16, 0)
            self.assertEqual(struct.unpack_from("<4sHHII", t, p), (b"SEC0", 0x1C2, sec, tam, 0))
        self.assertEqual(u32(t, 12), len(t))

    def test_exportar_escribe_los_archivos(self):
        boot = archivos()[5]
        with tempfile.TemporaryDirectory() as tmp:
            afs = os.path.join(tmp, "mini.afs")
            with open(afs, "wb") as f:
                f.write(b"AFS\0" + struct.pack("<I", 5) + struct.pack("<II", 0x800, 4) * 4
                        + struct.pack("<II", 0x800, len(boot)))
                f.write(bytes(0x800 - f.tell()) + boot)
            sal = os.path.join(tmp, "x", "menu")
            inf = exportar(afs, sal, [5])
            self.assertEqual(os.listdir(sal), ["a0005.bin"])
            with open(os.path.join(sal, "a0005.bin"), "rb") as f:
                self.assertEqual(f.read(), convertido(5, None))
            self.assertEqual(inf["archivos"], {"a0005.bin": len(boot)})
            self.assertEqual(inf["formatos"], {"0x14": 30})
            with self.assertRaises(ValueError):
                exportar(afs, sal, [3])


def adx(canales=1, muestras=64, hz=24000, bucle=None):
    """ADX mínimo: cabecera de la versión 4 con su firma y bloques a cero."""
    ini = 0x40
    cab = struct.pack(">HHBBBBIIHBB", 0x8000, ini - 4, 3, 18, 4, canales, hz, muestras, 500, 4, 0).ljust(0x24, b"\0")
    cab += struct.pack(">5I", 1, bucle[0], ini, bucle[1], 0) if bucle else bytes(20)
    return cab.ljust(ini - 6, b"\0") + b"(c)CRI" + bytes((muestras + 31) // 32 * 18 * canales)


def afs_vacio(ruta, n):
    """AFS de n entradas vacías."""
    with open(ruta, "wb") as f:
        f.write(b"AFS\0" + struct.pack("<I", n) + bytes(8 * n))


# Las líneas del guía en Option_Input (menu_x_c.c sin PORT_VITA), leídas a mano: el saludo, las filas de la primera
# página (1 a 5), las de la pantalla (7 a 10), y las que pone cada caso con su número.
OPCIONES = {0, 1, 2, 3, 4, 5, 7, 8, 9, 10, 11, 13, 17, 18, 23, 24, 30, 31, 39, 40}


class Automaticos(unittest.TestCase):
    def test_encuentra_las_de_la_lista(self):
        """En las pantallas descritas a mano, buscar_texturas da al menos lo mismo, y todo lo que da se puede convertir."""
        for ident, s in ((0x1C2, 2), (0x1C6, 1), (0x1DA, 1), (0x1DA, 2), (0x1DA, 3)):
            halladas = em.buscar_texturas(original(ident, s))
            self.assertLessEqual(set(em.PANTALLAS[ident][s][0]), set(halladas))
            self.assertEqual(len(halladas), len(set(halladas)))

    def test_archivo_sin_tabla(self):
        ficheros, formatos = em.exportar_archivo(em.leer_afs(AFS, [0x2F9])[0x2F9], 0x2F9)
        self.assertEqual(sorted(ficheros), ["a02f9.bin", "a02f9_s01.bin"])
        self.assertEqual(struct.unpack("<4sHHII", ficheros["a02f9.bin"]), (b"SEC0", 0x2F9, 1, len(ficheros["a02f9_s01.bin"]), 0))
        self.assertEqual(sum(formatos.values()), 1)


class Sonido(unittest.TestCase):
    def test_todas_las_canciones(self):
        """Las 25 de la lista de la prueba de música (subsección 37 de las opciones, desde +0x10)."""
        d = original(0x1C6, 1)
        b = base_de(d, (37,))
        lista = struct.unpack_from("<25i", d, b + 0x10)
        self.assertEqual(sorted(lista), list(range(25)))
        self.assertEqual(em.SONIDO_MUSICA, [0x10B16 + n for n in range(25)])
        for ident, d in em.leer_afs(AFS2, em.SONIDO_MUSICA, 0xD48).items():
            em.comprobar_adx(d, ident)

    def test_voces_de_opciones(self):
        """Cada línea que nombra menu_x_c.c, en los dos idiomas."""
        import re
        ruta = os.path.join(AQUI, "..", "..", "..", "BT3_2026-11-30", "repo", "src", "menu", "menu_x_c.c")
        with open(ruta, encoding="latin1") as f:
            fuente = re.sub(r"#ifdef PORT_VITA\n(?:(?!#ifdef|#endif).)*?(?:#else\n|#endif)", "", f.read(), flags=re.S)
        numeros = {int(n) for n in re.findall(r"voiceLine = (\d+);|OPT_VOICE\((\d+)\)", fuente) for n in n if n}
        self.assertLessEqual(numeros, OPCIONES)
        for ident, d in em.leer_afs(AFS2, sorted(0x873A + n + i for n in OPCIONES for i in (0, 0x55C)), 0xD48).items():
            self.assertIn(ident, em.SONIDO_VOCES)
            em.comprobar_adx(d, ident)

    def test_ids(self):
        """Escritos otra vez a mano: las líneas de Title_Input, MainMenu_Input, MainMenu_Update y MainMenu_Run."""
        lineas = set(range(0, 12)) | {0x40}                                             # título
        lineas |= set(range(0xC, 0x10)) | set(range(0x3C, 0x40))                        # saludos
        lineas |= set(range(0x10, 0x20)) | set(range(0x24, 0x3C))                       # opciones 0-3 y 5-10
        voces = {0x86F9 + n for n in lineas} | {0x873A + n for n in OPCIONES}
        self.assertEqual(len(voces), 61 + 20)
        self.assertLessEqual(voces | {v + 0x55C for v in voces}, set(em.SONIDO_VOCES))
        self.assertEqual(len(em.SONIDO_VOCES), len(set(em.SONIDO_VOCES)))
        self.assertEqual(tuple(em.SONIDO_BANCOS), (0x14B, 0x14C))

    def test_exporta_copias_exactas(self):
        with tempfile.TemporaryDirectory() as tmp:
            inf = em.exportar_sonido(AFS, AFS2, tmp)
            self.assertEqual(sorted(inf["archivos"]), sorted(os.listdir(tmp)))
            self.assertEqual(sorted(inf["archivos"]), ["a014b.bin", "a014c.bin"] + ["a%04x.adx" % n for n in (*range(0x10B16, 0x10B2F), *em.SONIDO_LARGOS)] + ["voces.bin"])
            with open(AFS2, "rb") as f:                       # la música, leída aquí sin leer_afs: índice id - 0xD48
                f.seek(8 + 8 * (0x10B16 - 0xD48))
                pos, tam = struct.unpack("<II", f.read(8))
                f.seek(pos)
                musica = f.read(tam)
            with open(os.path.join(tmp, "a10b16.adx"), "rb") as f:
                self.assertEqual(f.read(), musica)
            self.assertEqual(len(musica), 3641344)
            self.assertEqual(os.path.getsize(os.path.join(tmp, "a014b.bin")), 36480)
            self.assertEqual(os.path.getsize(os.path.join(tmp, "a014c.bin")), 679360)

    def test_voces(self):
        ids = em.SONIDO_VOCES
        voces = em.leer_afs(AFS2, ids, 0xD48)
        d = em.empaquetar_voces(voces)
        self.assertEqual(struct.unpack_from("<4sI", d), (b"VOZ1", len(ids)))
        fichas = [struct.unpack_from("<4I", d, 8 + 0x50 * i) for i in range(len(ids))]
        self.assertEqual([f[0] for f in fichas], sorted(ids))
        fin = 8 + 0x50 * len(ids)
        for i, (ident, pos, tam, cero) in enumerate(fichas):
            self.assertGreaterEqual(pos, fin)
            fin = pos + tam
            self.assertEqual(d[pos:fin], voces[ident])
            self.assertEqual(d[8 + 0x50 * i + 16:8 + 0x50 * (i + 1)], voces[ident][:0x40])
            self.assertEqual((pos + struct.unpack_from(">H", d, pos + 2)[0] + 4) % 512, 0)
        self.assertEqual(fin, len(d))

    def test_falta_un_archivo(self):
        """Uno que no existe o está vacío para la exportación, sin escribir ninguno."""
        with tempfile.TemporaryDirectory() as tmp:
            afs2, salida = os.path.join(tmp, "2.afs"), os.path.join(tmp, "s")
            for n, motivo in ((100, "no tiene el archivo 0x10b16"), (0x10BE1 - 0xD48 + 1, "0x10b16: vacío")):
                afs_vacio(afs2, n)
                with self.assertRaisesRegex(ValueError, motivo):
                    em.exportar_sonido(AFS, afs2, salida)
                self.assertFalse(os.path.exists(salida))

    def test_adx_no_valido(self):
        em.comprobar_adx(adx(), 1)
        em.comprobar_adx(adx(2, 100, bucle=(0, 100)), 1)
        malos = {
            "vacío": b"", "sin firma": adx().replace(b"(c)CRI", b"(c)XXX"), "truncado": adx()[:-1],
            "cifrado": adx()[:0x13] + b"\x08" + adx()[0x14:], "tres canales": adx(3), "sin muestras": adx(muestras=0),
            "96 kHz": adx(hz=96000), "bucle al revés": adx(bucle=(64, 32)), "bucle que se sale": adx(bucle=(0, 65)),
        }
        for nombre, d in malos.items():
            with self.assertRaises(ValueError, msg=nombre):
                em.comprobar_adx(d, 0x1234)

    def test_banco_no_valido(self):
        banco = em.leer_afs(AFS, [0x14B])[0x14B]
        self.assertEqual(em.comprobar_banco(banco, 0x14B), 9)
        for malo in (b"", banco[:0x100], banco[:-1], bytes(len(banco)), banco.replace(b"IECSigaV", b"IECSxxxx")):
            with self.assertRaises(ValueError):
                em.comprobar_banco(malo, 0x14B)


if __name__ == "__main__":
    unittest.main()
