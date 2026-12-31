#!/usr/bin/env python3
"""Exporta las pantallas del menú original con las texturas ya en formato PSP.

    python3 Scripts/exportar_menu.py [--hojas] [--afs RUTA] [--afs2 RUTA] [--salida CARPETA] [id ...]

Sin ids exporta todos los de PANTALLAS y el sonido. Salida, en BT3Assets/psp/assets/menu/ (little endian):

a<id>.bin de un archivo con secciones comprimidas (id en 4 cifras hexadecimales)
    La tabla de desplazamientos del archivo original: u32 número de secciones y, en la palabra n, el desplazamiento
    en bytes de la sección n; la palabra siguiente a la última es el tamaño del archivo. Los desplazamientos apuntan
    a los descriptores, que sustituyen a las secciones comprimidas:
        +0x0 "SEC0"   +0x4 u16 id   +0x6 u16 sección   +0x8 u32 tamaño descomprimido   +0xC u32 0

a<id>_s<sección en 2 cifras decimales>.bin
    La sección descomprimida, del mismo tamaño y con todo en su sitio. Solo cambian los datos de las texturas de
    PANTALLAS y su marca.

a<id>.bin de un archivo sin comprimir (el 4 y el 5): el archivo original, con los mismos cambios en el sitio.

Además de las texturas cambian, a propósito, los mensajes de guardado (MENSAJES, textos_psp.py) y cuatro botones de la pantalla
de controles (ICONOS, iconos_psp.py) y el dibujo del mando por el de una consola portátil (MANDO, consola_psp.py).

icono_partida.png   144 x 80, para la partida en el menú de la PSP: el logotipo del título sobre sus nubes

Textura convertida (TexEntry, include/sys/gfxm_b_b.h):
    +0x28   0x50535031 ("PSP1"), en un campo que en el original vale 0
    píxeles en pixOfs * 4 + 0x60 desde la base del archivo de texturas, pixSize - 0x80 bytes, siempre con el
            swizzle de la PSP (bloques de 16 bytes x 8 filas) y filas de ancho * bits / 8 bytes:
            formato 0x13 de tex0 = T8, un byte por píxel; 0x14 = T4, el píxel izquierdo en los 4 bits bajos
    paleta  en clutOfs * 4 + 0x60, RGBA 8888 en el orden del índice, alfa 0..255; 256 colores (T8) o 16 (T4)
    Los tamaños y desplazamientos no cambian. Los 0x60 bytes de delante eran las etiquetas de la subida al GS: en las
    paletas quedan como estaban, y en los píxeles llevan ahora qué partes de la textura se ven (Ocupacion,
    Logic/psp/trozos.h):
        +0x0 "OCU1"   +0x5 u8, +0x6 u8 log2 del ancho y del alto de la celda
        +0x8 u16 por cada fila de celdas (32 como mucho): el bit n es la columna n (16 como mucho), 1 si se ve algo
    Una celda cuenta como vista si algún texel suyo o de los que la tocan tiene alfa con alguna de las paletas que la
    entrada puede usar: así vale también para el filtro bilineal, salvo en la unión de una textura que se repite.
    Los 0x20 de detrás (TEXFLUSH) quedan como estaban. Los datos están alineados a 16 desde el principio de la sección.
    Una entrada con pixSize 0 usa los píxeles, el formato y las medidas de la entrada 0.

Fuentes (FontData y FontTex, include/battle/col_c.h; subsecciones 1 y 2 del archivo 5)
    FontData + 0x0C da la posición de su única FontTex, en bytes desde la FontData. FontTex tiene la forma de TexEntry,
    pero sus desplazamientos `pixels` y `clut` van en BYTES desde la FontData. Los datos empiezan también en +0x60 y
    lleva la misma marca en +0x28. Son T4.
    El original sube la paleta como una imagen de 16 x 16 y elige una de cuatro subpaletas sumando 0..3 al bloque
    de la paleta (Font_MakeTex0); la subpaleta k son las dos primeras filas del bloque de 8 x 8 número k. Aquí quedan
    seguidas: la subpaleta k está en datos + k * 0x40, 16 colores de 8888, con
    k = ((glyph->v >> 15) << 1) + (glyph->u >> 15). Los 0x300 bytes restantes valen 0.

Sonido: copias exactas de los archivos del disco, comprobadas; los decodifica Logic/psp/sonido.c.
    a<id>.bin   banco de efectos (SndBankFile, include/sys/snd.h)
    a<id>.adx   música (CRI ADX)
    voces.bin   todas las voces juntas: en la consola, abrir un archivo para cada una costaba varios milisegundos
        +0x0 "VOZ1"   +0x4 u32 cuántas   +0x8: una ficha de 0x50 bytes por voz, de menor a mayor id:
            u32 id, u32 dónde empieza su ADX en este archivo, u32 su tamaño, u32 0, y los 0x40 primeros bytes del ADX
        y después los ADX, puestos de modo que sus muestras empiecen en un sector (512 bytes)
"""
import argparse
import functools
import io
import multiprocessing
import operator
import os
import struct
import sys

import numpy as np

from consola_psp import consola
from iconos_psp import poner_iconos, tecla_de_texto
from textos_psp import cambiar_textos

RAIZ = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
AFS = os.path.join(os.path.dirname(RAIZ), "Source", "respaldos", "PZS3US1.AFS.original")
SALIDA = os.path.join(RAIZ, "BT3Assets", "psp", "assets", "menu")
AFS2 = os.path.join(os.path.dirname(RAIZ), "PSP_prueba", "BT3PSP", "disc", "DATA", "PZS3US2.AFS")
AFS2_PRIMERO = 0xD48    # id de su primera entrada; los menores están en el otro AFS (docs/systems/files_and_assets.md)
HOJAS = os.path.join(RAIZ, "BT3Assets", "hojas")

MARCA = 0x50535031
PSMT8, PSMT4 = 0x13, 0x14
CABECERA = 0x60  # etiquetas de la subida, delante de los datos
COLA = 0x20      # TEXFLUSH, detrás

# Qué subsecciones son texturas, según el código que las lee. {id: {sección: (texturas, fuentes)}}; sección None = el
# archivo entero, sin comprimir. Cada ruta baja por las tablas de desplazamientos: (12, 1) es la parte 1 de la
# subsección 12.
PANTALLAS = {
    0x1C2: {
        1: ([(1,), (2,), (3,), (14,), (5,), (6,), (7,), (8,), (9,), (10,),  # TT_RES(n), Title_Init, menu/menu_a_c.c
             (12, 1), (12, 4), (12, 2), (12, 3)],                           # Dialog_Init, sys/dialog.c
            []),
        2: ([(1,), (2,), (3,), (4,), (5,), (6,), (7,), (8,), (9,), (10,), (11,), (12,), (13,), (26,), (15,), (14,),
             (24,), (25,), (16,), (17,), (18,), (19,), (23,),               # MM_RES(n), MainMenu_Init, menu/menu_a.c
             (22, 1),                                                       # IconWin_Init, battle/view_a_c.c
             (21, 1)],                                                      # MsgWin_Init, battle/view_a_b.c
            []),
    },
    0x1C6: {
        1: ([(30,), (5,), (4,), (6,), (1,), (2,), (3,), (10,), (12,), (11,), (9,), (13,), (21,), (22,), (23,), (34,),
             (17,), (16,), (15,), (14,), (19,), (25,), (24,), (26,), (20,), (27,), (28,), (29,), (18,),
                                                                            # OPT_RES(n), Option_Init, menu/menu_x_c.c
             (35, 1), (35, 4), (35, 2), (35, 3),                            # Dialog_Init
             (32, 1),                                                       # IconWin_Init
             (31, 1)],                                                      # MsgWin_Init
            []),
    },
    0x1DA: {
        1: ([(1,)], []),                                                    # la que no usa ninguna pantalla portada
        2: ([(1, 1), (1, 4), (1, 2), (1, 3)], []),                          # Dialog_Init en BootCard_Init, menu/menu_i_b.c
        3: ([(6,), (7,), (8,), (3,), (4,), (5,)], []),                      # Logo_ShowAll, menu/menu_i_c.c
    },
    4: {
        None: ([], []),                                                     # tablas de personajes y objetos, sin texturas
    },
    5: {
        None: ([(8,)],                                                      # FontIcon_Init, battle/col_c_b.c
               [(1,), (2,)]),                                               # Font_InitEx, battle/col_c.c
    },
}

# Las demás pantallas: sus texturas las encuentra buscar_texturas. Un archivo que es una sola sección comprimida, sin tabla, se exporta
# como un descriptor (sección 1) y su a<id>_s01.bin.
AUTOMATICOS = (0x1C1, *range(0x1C3, 0x1C6), *range(0x1C7, 0x1CF), *range(0x1D0, 0x1DA), *range(0x1DB, 0x1DE),    # las pantallas
               *range(0x2F9, 0x590))        # retratos (0x2F9 + personaje), escenarios (0x39D + escenario) y las demás ilustraciones

# Bloques de textos con los mensajes de guardado: la parte 6 del paquete de Dialog. {(id, sección): ruta}
MENSAJES = {(0x1C2, 1): (12, 6), (0x1C6, 1): (35, 6), (0x1DA, 2): (1, 6)}

# Botones de la pantalla de controles. {(id, sección): (ruta, entradas, celdas)}: el normal y el resaltado. El reparto es el de
# RemakePSPAlpha/Docs/controles_psp.md: L2 -> L, L1 -> R, R1 -> cruceta arriba, R2 -> cruceta abajo.
ICONOS = {(0x1C6, 1): ((21,), (2, 3), {(0, 0): "L", (0, 40): "R", (48, 40): "arriba", (48, 0): "abajo"})}

# Las teclas que van dentro de los textos (archivo 5, parte 8; Logic/juego/src/battle/iconos_texto.c). {entrada: (de cuál sale la letra, flecha)}.
# L1 es R, L2 es L, y R1 y R2 son la cruceta. L3 y R3 no llevan dibujo propio: la tabla de iconos_texto.c las manda a L y a SELECT.
TECLAS_TEXTO = {14: (17, None), 15: (15, None), 17: (None, "arriba"), 18: (None, "abajo")}

# El dibujo del mando en esa misma pantalla, que se cambia por una consola portátil (consola_psp.py). {(id, sección): (ruta, entrada)}
MANDO = {(0x1C6, 1): ((21,), 0)}

# Sonido de estas pantallas.
SONIDO_BANCOS = (0x14B,     # el común, máscara 1: mover, confirmar, cancelar y las ventanas (Common_LoadBoot, sys/common.c)
                 0x14C)     # el de los menús, máscara 2: los dos del título (Progress_Main, menu/menu_a_b.c)
SONIDO_MUSICA = [0x10B16 + n for n in range(25)]                # la lista de «BGM Test»; la primera, MENU_BGM_TITLE
SONIDO_LARGOS = [*range(0x10BC7, 0x10BCB), *range(0x10BDB, 0x10BE2)]        # StreamSe_*: fanfarrias y ambiente de los menús
# Las frases de los guías de todos los menús, en los dos idiomas (VOICE_LANG2_OFFSET = 0x55C), y las dos primeras de cada personaje,
# que son las que dice en la enciclopedia (CharRef_*; include/sys/adx.h: VOICE_CHARA_*)
_PERSONAJES = 161
SONIDO_VOCES = [*range(0x8278, 0x8D4E)] + [b + c * 100 + n for b in (0x8D4E, 0xCC32) for c in range(_PERSONAJES) for n in range(2)]

# Orden de los bloques y de las palabras en la memoria del GS. Tablas y direcciones de
# RemakePSPAlpha/Scripts/extraccion/bt3tex.py.
BLOQUE_32 = ((0, 1, 4, 5, 16, 17, 20, 21), (2, 3, 6, 7, 18, 19, 22, 23),
             (8, 9, 12, 13, 24, 25, 28, 29), (10, 11, 14, 15, 26, 27, 30, 31))
COLUMNA_32 = ((0, 1, 4, 5, 8, 9, 12, 13), (2, 3, 6, 7, 10, 11, 14, 15))
COLUMNA_8 = ((0, 4, 16, 20, 32, 36, 48, 52, 2, 6, 18, 22, 34, 38, 50, 54),
             (8, 12, 24, 28, 40, 44, 56, 60, 10, 14, 26, 30, 42, 46, 58, 62),
             (33, 37, 49, 53, 1, 5, 17, 21, 35, 39, 51, 55, 3, 7, 19, 23),
             (41, 45, 57, 61, 9, 13, 25, 29, 43, 47, 59, 63, 11, 15, 27, 31))
BLOQUE_4 = ((0, 2, 8, 10), (1, 3, 9, 11), (4, 6, 12, 14), (5, 7, 13, 15),
            (16, 18, 24, 26), (17, 19, 25, 27), (20, 22, 28, 30), (21, 23, 29, 31))
COLUMNA_4 = ((0, 8, 32, 40, 64, 72, 96, 104, 2, 10, 34, 42, 66, 74, 98, 106,
              4, 12, 36, 44, 68, 76, 100, 108, 6, 14, 38, 46, 70, 78, 102, 110),
             (16, 24, 48, 56, 80, 88, 112, 120, 18, 26, 50, 58, 82, 90, 114, 122,
              20, 28, 52, 60, 84, 92, 116, 124, 22, 30, 54, 62, 86, 94, 118, 126),
             (65, 73, 97, 105, 1, 9, 33, 41, 67, 75, 99, 107, 3, 11, 35, 43,
              69, 77, 101, 109, 5, 13, 37, 45, 71, 79, 103, 111, 7, 15, 39, 47),
             (81, 89, 113, 121, 17, 25, 49, 57, 83, 91, 115, 123, 19, 27, 51, 59,
              85, 93, 117, 125, 21, 29, 53, 61, 87, 95, 119, 127, 23, 31, 55, 63))


def u32(d, pos):
    return struct.unpack_from("<I", d, pos)[0]


def u64(d, pos):
    return struct.unpack_from("<Q", d, pos)[0]


def leer_afs(ruta, ids, primero=1):
    """{id: bytes}. El archivo con id N es la entrada N - primero del AFS."""
    sal = {}
    with open(ruta, "rb") as f:
        magia, n = struct.unpack("<4sI", f.read(8))
        if magia != b"AFS\0":
            raise ValueError("%s no es un AFS" % ruta)
        tabla = f.read(8 * n)
        for ident in ids:
            if not primero <= ident < primero + n:
                raise ValueError("el AFS no tiene el archivo 0x%x" % ident)
            pos, tam = struct.unpack_from("<II", tabla, 8 * (ident - primero))
            f.seek(pos)
            sal[ident] = f.read(tam)
            if len(sal[ident]) != tam:
                raise ValueError("archivo 0x%x truncado en el AFS" % ident)
    return sal


def descomprimir_bpe(datos):
    """Bpe_Decode (sys/bpe.c): u32 tamaño, u32 tamaño comprimido y bloques de pares de bytes."""
    try:
        tam, comprimido = struct.unpack_from("<II", datos, 0)
        fin = 8 + comprimido
        if fin > len(datos):
            raise ValueError("BPE truncado: faltan %d bytes" % (fin - len(datos)))
        pos = 8
        sal = bytearray()
        while pos < fin:
            izq, der = list(range(256)), [0] * 256
            c = 0
            while True:
                cuenta = datos[pos]
                pos += 1
                if cuenta > 127:
                    c += cuenta - 127
                    cuenta = 0
                if c == 256:
                    break
                for _ in range(cuenta + 1):
                    izq[c] = datos[pos]
                    pos += 1
                    if izq[c] != c:
                        der[c] = datos[pos]
                        pos += 1
                    c += 1
                if c == 256:
                    break
            bloque = datos[pos] << 8 | datos[pos + 1]
            pos += 2
            hecho = {}

            def expandir(v):
                if v not in hecho:
                    hecho[v] = bytes((v,)) if izq[v] == v else expandir(izq[v]) + expandir(der[v])
                return hecho[v]

            sal += b"".join([expandir(v) for v in datos[pos:pos + bloque]])
            pos += bloque
    except (IndexError, struct.error, RecursionError) as e:
        raise ValueError("BPE dañado: %s" % e) from e
    if pos != fin or len(sal) != tam:
        raise ValueError("BPE dañado: salen %d bytes de %d" % (len(sal), tam))
    return bytes(sal)


@functools.lru_cache(None)
def _origen_ct32(ancho, alto):
    """{palabra del GS: palabra del rectángulo ancho x alto subido como PSMCT32}."""
    paginas = max(1, ancho // 64)
    return {((y // 32 * paginas + x // 64) * 32 + BLOQUE_32[y // 8 % 4][x // 8 % 8]) * 64
            + y % 8 // 2 * 16 + COLUMNA_32[y % 2][x % 8]: y * ancho + x
            for y in range(alto) for x in range(ancho)}


@functools.lru_cache(None)
def _permutacion_t8(ancho, alto):
    """Para cada texel, su byte dentro de los datos subidos."""
    subida = _origen_ct32(ancho // 2, alto // 2)
    paginas = max(1, ancho // 128)
    perm = []
    for y in range(alto):
        col = y % 16 // 4
        cruce = 4 * (col & 1)
        for x in range(ancho):
            byte = ((y // 64 * paginas + x // 128) * 32 + BLOQUE_32[y // 16 % 4][x // 16 % 8]) * 256 \
                + col * 64 + COLUMNA_8[y % 4][(x ^ cruce) % 16]
            perm.append(subida[byte >> 2] * 4 + (byte & 3))
    return np.array(perm, np.intp)


@functools.lru_cache(None)
def _permutacion_t4(ancho, alto):
    """Para cada texel, su grupo de 4 bits dentro de los datos subidos (el bajo de cada byte, primero)."""
    subida = _origen_ct32(ancho // 2, alto // 4)
    paginas = max(1, ancho // 128)
    perm = []
    for y in range(alto):
        col = y % 16 // 4
        cruce = 4 * (col & 1)
        for x in range(ancho):
            nib = ((y // 128 * paginas + x // 128) * 32 + BLOQUE_4[y // 16 % 8][x // 32 % 4]) * 512 \
                + col * 128 + COLUMNA_4[y % 4][(x ^ cruce) % 32]
            if nib >> 3 not in subida:  # los bloques de la textura no caben en el rectángulo subido
                raise ValueError("medidas T4 no admitidas: %d x %d" % (ancho, alto))
            perm.append(subida[nib >> 3] * 8 + (nib & 7))
    return np.array(perm, np.intp)


def desentrelazar_t8(pix, ancho, alto):
    """Datos subidos como PSMCT32 (ancho / 2 x alto / 2) -> índices PSMT8 por filas."""
    if len(pix) != ancho * alto:
        raise ValueError("%d bytes de píxeles para %d x %d a 8 bits" % (len(pix), ancho, alto))
    return np.frombuffer(bytes(pix), np.uint8)[_permutacion_t8(ancho, alto)].tobytes()


def desentrelazar_t4(pix, ancho, alto):
    """Datos subidos como PSMCT32 (ancho / 2 x alto / 4) -> índices PSMT4 por filas, el izquierdo en los 4 bits bajos."""
    if len(pix) * 2 != ancho * alto:
        raise ValueError("%d bytes de píxeles para %d x %d a 4 bits" % (len(pix), ancho, alto))
    sal = _de_cuatro(pix)[_permutacion_t4(ancho, alto)]
    return (sal[0::2] | sal[1::2] << 4).tobytes()


def _de_cuatro(pix):
    """Two texels per byte, the low one first -> one per byte."""
    b = np.frombuffer(bytes(pix), np.uint8)
    return np.stack((b & 15, b >> 4), 1).ravel()


def paleta_psp(clut, n):
    """n colores de la PS2 -> 8888 de la PSP en el orden del índice (CSM1 deshecho) y alfa 0x80 -> 255."""
    sal = bytearray()
    for i in range(n):
        j = (i & 0xE7) | (i & 8) << 1 | (i & 16) >> 1 if n == 256 else i
        r, g, b, a = clut[j * 4:j * 4 + 4]
        sal += bytes((r, g, b, min(255, a * 255 // 128)))
    return bytes(sal)


def paleta_fuente(clut):
    """Paleta de 16 x 16 de una fuente -> sus cuatro subpaletas seguidas y ceros hasta 0x400 bytes."""
    sal = b""
    for k in range(4):
        ini = (k >> 1) * 8 * 16 + (k & 1) * 8
        dos_filas = b"".join(clut[(ini + fila * 16) * 4:(ini + fila * 16 + 8) * 4] for fila in range(2))
        sal += paleta_psp(dos_filas, 16)
    return sal.ljust(0x400, b"\0")


def swizzle_psp(pix, bytes_fila, alto):
    """Filas seguidas -> bloques de 16 bytes x 8 filas."""
    if bytes_fila < 16 or bytes_fila % 16 or alto < 8 or alto % 8:
        raise ValueError("no se puede hacer el swizzle: filas de %d bytes y %d filas" % (bytes_fila, alto))
    if len(pix) != bytes_fila * alto:
        raise ValueError("%d bytes para %d filas de %d" % (len(pix), alto, bytes_fila))
    return np.frombuffer(bytes(pix), np.uint8).reshape(alto // 8, 8, bytes_fila // 16, 16).transpose(0, 2, 1, 3).tobytes()


def _medidas(sec, e):
    """(formato, ancho, alto) de tex0. Falla si no es una textura de las conocidas."""
    tex0 = u64(sec, e + 0x30)
    psm = tex0 >> 20 & 0x3F
    if psm not in (PSMT8, PSMT4):
        raise ValueError("formato de textura desconocido: 0x%x" % psm)
    if tex0 >> 51 & 0x3FF:  # cpsm, csm y csa: paleta de 32 bits en orden CSM1 desde el principio
        raise ValueError("paleta con una disposición desconocida: tex0 0x%x" % tex0)
    ancho, alto = 1 << (tex0 >> 26 & 15), 1 << (tex0 >> 30 & 15)
    if (tex0 >> 14 & 0x3F) != ancho // 128 * 2:
        raise ValueError("ancho de búfer inesperado: %d para %d píxeles" % (tex0 >> 14 & 0x3F, ancho))
    return psm, ancho, alto


def _tramo(sec, pos, tam, ancho, alto):
    """(principio, fin) de los datos de un paquete de subida de ancho x alto en 32 bits, comprobando sus etiquetas."""
    ini, fin = pos + CABECERA, pos + tam - COLA
    if pos + tam > len(sec) or fin - ini != ancho * alto * 4:
        raise ValueError("paquete de 0x%x bytes en 0x%x para una subida de %d x %d" % (tam, pos, ancho, alto))
    if ini % 16:
        raise ValueError("datos en 0x%x, sin alinear a 16" % ini)
    etiqueta = u64(sec, pos + 0x50)
    if etiqueta >> 58 & 3 != 2 or (etiqueta & 0x7FFF) * 16 != fin - ini:
        raise ValueError("el paquete de 0x%x no anuncia sus datos en +0x50" % pos)
    if u64(sec, pos + 0x30) != ancho | alto << 32:
        raise ValueError("el paquete de 0x%x no sube %d x %d" % (pos, ancho, alto))
    return ini, fin


def _convertir_pixeles(sec, e, pos, tam, medidas):
    psm, ancho, alto = medidas
    ancho_subida, alto_subida = ancho // 2, alto // (2 if psm == PSMT8 else 4)
    if u32(sec, e + 0x18) != ancho_subida // 64:  # DBW y, encima, DPSM = 0 (PSMCT32)
        raise ValueError("subida con un formato desconocido: 0x%x" % u32(sec, e + 0x18))
    ini, fin = _tramo(sec, pos, tam, ancho_subida, alto_subida)
    if psm == PSMT8:
        sec[ini:fin] = swizzle_psp(desentrelazar_t8(sec[ini:fin], ancho, alto), ancho, alto)
    else:
        sec[ini:fin] = swizzle_psp(desentrelazar_t4(sec[ini:fin], ancho, alto), ancho // 2, alto)


def _marcar(sec, e):
    if u64(sec, e + 0x28):
        raise ValueError("el campo de la marca no vale 0 (¿ya convertida?)")
    struct.pack_into("<I", sec, e + 0x28, MARCA)


def convertir_textura(sec, base, entrada):
    """Convierte en el sitio una TexEntry del archivo de texturas que empieza en `base`. Las entradas se convierten en
    orden: las que comparten píxeles o paleta con una anterior ya marcada no los vuelven a convertir."""
    tabla = base + u32(sec, base + 4) * 4
    e = tabla + entrada * 0x40
    pix, clut, tam_pix, tam_clut = struct.unpack_from("<4I", sec, e)
    propia = tam_pix != 0
    if not propia and entrada == 0:
        raise ValueError("la entrada 0 no tiene píxeles")
    medidas = _medidas(sec, e if propia else tabla)
    hechas = [tabla + i * 0x40 for i in range(entrada) if u32(sec, tabla + i * 0x40 + 0x28) == MARCA]
    _marcar(sec, e)

    if propia:
        iguales = [h for h in hechas if u32(sec, h + 8) and u32(sec, h) == pix]
        if not iguales:
            _convertir_pixeles(sec, e, base + pix * 4, tam_pix, medidas)
        elif _medidas(sec, iguales[0]) != medidas:
            raise ValueError("comparte píxeles con otra entrada de distinto formato")

    iguales = [h for h in hechas if u32(sec, h + 4) == clut]
    if not iguales:
        n = 256 if medidas[0] == PSMT8 else 16
        ini, fin = _tramo(sec, base + clut * 4, tam_clut, 16 if n == 256 else 8, n // 16 if n == 256 else 2)
        sec[ini:fin] = paleta_psp(sec[ini:fin], n)
    elif u32(sec, iguales[0] + 12) != tam_clut:
        raise ValueError("comparte paleta con otra entrada de distinto tamaño")


def quitar_swizzle(pix, bytes_fila, alto):
    """Lo contrario de swizzle_psp."""
    if bytes_fila % 16 == 0 and alto % 8 == 0 and len(pix) == bytes_fila * alto:
        return np.frombuffer(bytes(pix), np.uint8).reshape(alto // 8, bytes_fila // 16, 8, 16).transpose(0, 2, 1, 3).tobytes()
    return b"".join(pix[y // 8 * 8 * bytes_fila + x * 8 + y % 8 * 16:][:16]
                    for y in range(alto) for x in range(0, bytes_fila, 16))


def ocupacion(indices, ancho, alto, paletas):
    """La cabecera de ocupación de una textura: `indices`, un byte por texel y por filas; `paletas`, las RGBA de la PSP con
    las que se puede dibujar."""
    alfas = [[p[4 * i + 3] for i in range(len(p) // 4)] for p in paletas]
    colores = min(map(len, alfas))
    se_ve = bytes(49 if i < colores and any(a[i] for a in alfas) else 48 for i in range(256))     # "1" y "0"
    lc, lf = max(3, ancho.bit_length() - 5), max(3, alto.bit_length() - 6)
    # cada fila de texeles, un entero con el bit x por el texel x, y ensanchado a sus vecinos
    filas = []
    for y in range(alto):
        f = int(indices[y * ancho:(y + 1) * ancho].translate(se_ve)[::-1], 2)
        filas.append(f | f << 1 & (1 << ancho) - 1 | f >> 1)
    tabla = []
    for cf in range(max(1, alto >> lf)):
        junta = functools.reduce(operator.or_, filas[max(0, (cf << lf) - 1):(cf + 1 << lf) + 1])
        celda = (1 << (1 << lc)) - 1
        tabla.append(sum(1 << c for c in range(max(1, ancho >> lc)) if junta >> (c << lc) & celda))
    return struct.pack("<4s4B32H", b"OCU1", 0, lc, lf, 0, *tabla, *[0] * (32 - len(tabla))).ljust(CABECERA, b"\0")


def anotar_ocupacion(sec, base):
    """Con todas las entradas de un archivo de texturas ya convertidas, pone la ocupación delante de sus píxeles."""
    tabla = base + u32(sec, base + 4) * 4
    usos = {}       # píxeles: (medidas, posiciones de las paletas)
    for i in range(u32(sec, base)):
        e = tabla + i * 0x40
        duena = e if u32(sec, e + 8) else tabla
        usos.setdefault(u32(sec, duena), (_medidas(sec, duena), set()))[1].add(base + u32(sec, e + 4) * 4 + CABECERA)
    for pix, ((psm, ancho, alto), paletas) in usos.items():
        ini = base + pix * 4 + CABECERA
        fila = ancho if psm == PSMT8 else ancho // 2
        indices = quitar_swizzle(sec[ini:ini + fila * alto], fila, alto)
        if psm == PSMT4:
            indices = _de_cuatro(indices).tobytes()
        colores = 256 if psm == PSMT8 else 16
        sec[ini - CABECERA:ini] = ocupacion(indices, ancho, alto, [bytes(sec[p:p + 4 * colores]) for p in paletas])


def convertir_fuente(sec, base):
    """Convierte en el sitio la textura de la FontData que empieza en `base`."""
    e = base + u32(sec, base + 0xC)
    pix, clut, tam_pix, tam_clut = struct.unpack_from("<4I", sec, e)
    medidas = _medidas(sec, e)
    if medidas[0] != PSMT4:
        raise ValueError("la fuente no es de 4 bits")
    _marcar(sec, e)
    _convertir_pixeles(sec, e, base + pix, tam_pix, medidas)
    ini, fin = _tramo(sec, base + clut, tam_clut, 16, 16)
    sec[ini:fin] = paleta_fuente(sec[ini:fin])


def _base(sec, ruta):
    base = 0
    for n in ruta:
        if not 1 <= n <= u32(sec, base):
            raise ValueError("no existe")
        base += u32(sec, base + 4 * n) & ~3  # MPACK_AT
    return base


def _nombre(ruta):
    return ".".join(map(str, ruta))


def _es_archivo_de_texturas(sec, base, fin):
    """Si en base hay un archivo de texturas y todas sus entradas cumplen lo que exige convertir_textura."""
    try:
        n, tabla = u32(sec, base), base + u32(sec, base + 4) * 4
        if not 1 <= n <= 600 or tabla + n * 0x40 > fin or not u32(sec, tabla + 8):
            return False
        for e in range(tabla, tabla + n * 0x40, 0x40):
            pix, clut, tam_pix, tam_clut = struct.unpack_from("<4I", sec, e)
            psm, ancho, alto = _medidas(sec, e if tam_pix else tabla)
            if tam_pix:
                _tramo(sec, base + pix * 4, tam_pix, ancho // 2, alto // (2 if psm == PSMT8 else 4))
            _tramo(sec, base + clut * 4, tam_clut, *((16, 16) if psm == PSMT8 else (8, 2)))
    except (ValueError, struct.error):
        return False
    return True


def partes(sec, base, fin):
    """Los principios de las partes de un paquete, y su final; None si en base no hay una tabla de desplazamientos."""
    if base + 8 > fin:
        return None
    n = u32(sec, base)
    if not 1 <= n <= 300 or base + (n + 2) * 4 > fin:
        return None
    pos = [u32(sec, base + 4 * i) & ~3 for i in range(1, n + 2)]
    if not (n + 1) * 4 <= pos[0] <= (n + 2) * 4 + 127 or pos[:n] != sorted(pos[:n]) or base + pos[n - 1] > fin:
        return None
    return [base + p for p in pos[:n]] + [base + pos[n] if pos[n - 1] <= pos[n] <= fin - base else fin]


def buscar_texturas(sec, base=0, fin=None, ruta=()):
    """Las rutas de todos los archivos de texturas de una sección."""
    fin = len(sec) if fin is None else fin
    if _es_archivo_de_texturas(sec, base, fin):
        return [ruta]
    pos = partes(sec, base, fin) if len(ruta) < 4 else None
    return [r for i in range(len(pos) - 1) if pos[i] < pos[i + 1]
            for r in buscar_texturas(sec, pos[i], pos[i + 1], ruta + (i + 1,))] if pos else []


def convertir_seccion(sec, ident, seccion):
    """Convierte en el sitio todas las texturas de PANTALLAS[ident][seccion]. Devuelve {formato: cuántas}."""
    texturas, fuentes = PANTALLAS[ident][seccion] if ident in PANTALLAS else (buscar_texturas(sec), [])
    formatos = {}
    for ruta, es_fuente in [(r, False) for r in texturas] + [(r, True) for r in fuentes]:
        i = 0
        try:
            base = _base(sec, ruta)
            cuantas = 1 if es_fuente else u32(sec, base)
            if cuantas == 0:
                raise ValueError("no tiene texturas")
            tabla = base + (u32(sec, base + 0xC) if es_fuente else u32(sec, base + 4) * 4)
            for i in range(cuantas):
                if es_fuente:
                    convertir_fuente(sec, base)
                else:
                    convertir_textura(sec, base, i)
                e = tabla + i * 0x40
                if u32(sec, e + 8) == 0:  # sin píxeles propios: los de la entrada 0
                    e = tabla
                clave = "0x%x" % _medidas(sec, e)[0]
                formatos[clave] = formatos.get(clave, 0) + 1
            if not es_fuente:
                anotar_ocupacion(sec, base)
        except (ValueError, struct.error) as err:
            raise ValueError("archivo 0x%x, sección %s, subsección %s, entrada %d: %s"
                             % (ident, seccion, _nombre(ruta), i, err)) from err
    return formatos


def cambiar_mensajes(sec, ident, seccion):
    """Los mensajes de guardado, si esta sección los lleva. El bloque es la última parte de su subsección."""
    if ident not in PANTALLAS:
        pos = partes(sec, 0, len(sec)) or []
        for i in range(len(pos) - 1):       # la ventana de avisos: un paquete de seis partes con los textos en la última
            dentro = partes(sec, pos[i], pos[i + 1])
            if dentro and len(dentro) == 7 and "memory card".encode("utf-16-le") in sec[dentro[5]:pos[i + 1]]:
                _cambiar_bloque(sec, ident, (i + 1, 6))
        return
    ruta = MENSAJES.get((ident, seccion))
    if ruta is not None:
        _cambiar_bloque(sec, ident, ruta)


def _cambiar_bloque(sec, ident, ruta):
    padre = _base(sec, ruta[:-1])
    if ruta[-1] != u32(sec, padre):
        raise ValueError("los mensajes de 0x%x no son la última parte" % ident)
    ini = _base(sec, ruta)
    # Sin el final del último texto en ninguna tabla: se toma el hueco que lo contiene, redondeado a 64.
    ultimo = ini + u32(sec, ini + 4 * u32(sec, ini))
    fin = ultimo + 2
    while sec[fin:fin + 2] != b"\0\0":
        fin += 2
    fin = ini + (fin + 2 - ini + 63 & ~63)
    bloque = bytearray(sec[ini:fin])
    if not cambiar_textos(bloque):
        raise ValueError("ningún mensaje de 0x%x nombra la tarjeta" % ident)
    sec[ini:fin] = bloque


def cambiar_iconos(sec, ident, seccion):
    """Los botones de la PSP, si esta sección los lleva. Con las texturas ya convertidas."""
    if (ident, seccion) not in ICONOS:
        return
    ruta, entradas, celdas = ICONOS[ident, seccion]
    base = _base(sec, ruta)
    for i in entradas:
        e = base + u32(sec, base + 4) * 4 + i * 0x40
        psm, ancho, alto = _medidas(sec, e)
        if psm != PSMT8 or u32(sec, e + 0x28) != MARCA or not u32(sec, e + 8):
            raise ValueError("los botones no son una textura propia de 8 bits ya convertida")
        ini, pal = base + u32(sec, e) * 4 + CABECERA, base + u32(sec, e + 4) * 4 + CABECERA
        pix = bytearray(quitar_swizzle(sec[ini:ini + ancho * alto], ancho, alto))
        poner_iconos(pix, bytes(sec[pal:pal + 0x400]), ancho, alto, celdas)
        sec[ini:ini + ancho * alto] = swizzle_psp(bytes(pix), ancho, alto)


def cambiar_teclas_de_texto(sec):
    """Las teclas de la PSP en los textos (Ultimate Training). Con las texturas del archivo 5 ya convertidas."""
    base = _base(sec, (8,))
    antes = {}
    for i in TECLAS_TEXTO:
        e = base + u32(sec, base + 4) * 4 + i * 0x40
        psm, ancho, alto = _medidas(sec, e)
        if (psm, ancho, alto) != (PSMT4, 32, 32) or u32(sec, e + 0x28) != MARCA:
            raise ValueError("la tecla %d de los textos no es una textura de 32 x 32 y 4 bits ya convertida" % i)
        ini, pal = base + u32(sec, e) * 4 + CABECERA, base + u32(sec, e + 4) * 4 + CABECERA
        b = quitar_swizzle(bytes(sec[ini:ini + 512]), 16, 32)
        antes[i] = ini, bytes(x for v in b for x in (v & 15, v >> 4)), bytes(sec[pal:pal + 64])
    for i, (letra, flecha) in TECLAS_TEXTO.items():
        ini, pix, pal = antes[i]
        p = tecla_de_texto(pix, pal, antes[letra][1] if letra is not None else None, flecha)
        sec[ini:ini + 512] = swizzle_psp(bytes(p[k] | p[k + 1] << 4 for k in range(0, 1024, 2)), 16, 32)


def cambiar_mando(sec, ident, seccion):
    """La consola en lugar del mando de la PS2: píxeles y paleta, que son solo suyos. Con las texturas ya convertidas."""
    if (ident, seccion) not in MANDO:
        return
    ruta, i = MANDO[ident, seccion]
    base = _base(sec, ruta)
    tabla = base + u32(sec, base + 4) * 4
    e = tabla + i * 0x40
    psm, ancho, alto = _medidas(sec, e)
    if psm != PSMT8 or u32(sec, e + 0x28) != MARCA or not u32(sec, e + 8):
        raise ValueError("el mando no es una textura propia de 8 bits ya convertida")
    if any(u32(sec, tabla + k * 0x40 + 4) == u32(sec, e + 4) for k in range(u32(sec, base)) if k != i):
        raise ValueError("el mando comparte paleta con otra textura")
    ini, pal = base + u32(sec, e) * 4 + CABECERA, base + u32(sec, e + 4) * 4 + CABECERA
    nueva = consola(ancho, alto)
    if nueva is None:
        return
    pix, paleta = nueva
    sec[ini:ini + ancho * alto] = swizzle_psp(pix, ancho, alto)
    sec[pal:pal + 0x400] = paleta


def icono_partida(titulo):
    """PNG de 144 x 80 con el logotipo del título, desde la sección 1 de 0x1C2 ya convertida."""
    from PIL import Image

    def textura(sub, i):
        base = _base(titulo, (sub,))
        e = base + u32(titulo, base + 4) * 4 + i * 0x40
        return _imagen(titulo, e, base + u32(titulo, e) * 4 + CABECERA, base + u32(titulo, e + 4) * 4 + CABECERA)

    sal = Image.new("RGBA", (144, 80), (96, 160, 224, 255))
    nubes = textura(10, 1).crop((0, 0, 512, 256)).resize((144, 82), Image.LANCZOS)
    sal.alpha_composite(nubes.crop((0, 0, 144, 80)))
    logo = textura(5, 0)
    logo = logo.crop(logo.getbbox())
    alto = 74
    logo = logo.resize((round(logo.width * alto / logo.height * 7 / 6), alto), Image.LANCZOS)   # píxeles 4:3 de 512 x 448
    sal.alpha_composite(logo, ((144 - logo.width) // 2, 3))
    fichero = io.BytesIO()
    sal.convert("RGB").save(fichero, "PNG")
    return fichero.getvalue()


def exportar_archivo(datos, ident):
    """({nombre: bytes}, {formato: cuántas}) de un archivo del AFS."""
    if ident not in PANTALLAS and ident not in AUTOMATICOS:
        raise ValueError("el archivo 0x%x no está en PANTALLAS" % ident)
    nombre = "a%04x" % ident
    if ident in AUTOMATICOS and u32(datos, 0) >= 0x1000:        # sin tabla: el tamaño descomprimido
        sec = bytearray(descomprimir_bpe(datos))
        formatos = convertir_seccion(sec, ident, 1)
        cambiar_mensajes(sec, ident, 1)
        return {nombre + "_s01.bin": bytes(sec), nombre + ".bin": struct.pack("<4sHHII", b"SEC0", ident, 1, len(sec), 0)}, formatos
    pantallas = PANTALLAS.get(ident, range(1, u32(datos, 0) + 1))
    if None in pantallas:
        sec = bytearray(datos)
        formatos = convertir_seccion(sec, ident, None)
        if ident == 5:
            cambiar_teclas_de_texto(sec)
        return {nombre + ".bin": bytes(sec)}, formatos

    n = u32(datos, 0)
    if sorted(pantallas) != list(range(1, n + 1)):
        raise ValueError("el archivo 0x%x tiene %d secciones y PANTALLAS describe %s" % (ident, n, sorted(pantallas)))
    ficheros, formatos = {}, {}
    # Tabla y descriptores: palabras 0..n + 1, redondeadas a 16 bytes.
    ini = ((n + 2) * 4 + 15) & ~15
    tabla = struct.pack("<I", n) + b"".join(struct.pack("<I", ini + 16 * k) for k in range(n + 1))
    tabla = tabla.ljust(ini, b"\0")
    for s in range(1, n + 1):
        sec = bytearray(descomprimir_bpe(datos[u32(datos, 4 * s) & ~3:]))
        for clave, cuantas in convertir_seccion(sec, ident, s).items():
            formatos[clave] = formatos.get(clave, 0) + cuantas
        cambiar_iconos(sec, ident, s)
        cambiar_mando(sec, ident, s)
        cambiar_mensajes(sec, ident, s)
        ficheros["%s_s%02d.bin" % (nombre, s)] = bytes(sec)
        if (ident, s) == (0x1C2, 1):
            ficheros["icono_partida.png"] = icono_partida(sec)
        tabla += struct.pack("<4sHHII", b"SEC0", ident, s, len(sec), 0)
    ficheros[nombre + ".bin"] = tabla
    return ficheros, formatos


def exportar(afs, salida, ids):
    """Escribe los archivos `ids` en `salida`. Informe: {"archivos": {nombre: tamaño}, "formatos": {...}, "avisos": [...]}."""
    informe = {"archivos": {}, "formatos": {}, "avisos": []}
    for ident in ids:
        if ident not in PANTALLAS and ident not in AUTOMATICOS:
            raise ValueError("el archivo 0x%x no está en PANTALLAS" % ident)
    todos = {}
    lista = [(datos, ident) for ident, datos in leer_afs(afs, ids).items()]
    if len(lista) > 8:
        with multiprocessing.Pool(min(8, os.cpu_count() or 1)) as pool:
            hechos = pool.starmap(exportar_archivo, lista, chunksize=1)
    else:
        hechos = [exportar_archivo(*uno) for uno in lista]
    for ficheros, formatos in hechos:
        todos.update(ficheros)
        for clave, cuantas in formatos.items():
            informe["formatos"][clave] = informe["formatos"].get(clave, 0) + cuantas
    os.makedirs(salida, exist_ok=True)
    for nombre, b in todos.items():
        with open(os.path.join(salida, nombre), "wb") as f:
            f.write(b)
        informe["archivos"][nombre] = len(b)
    for nombre in sorted(os.listdir(salida)):
        if nombre not in todos and nombre[:5] in {"a%04x" % i for i in ids}:
            informe["avisos"].append("%s sobra de una exportación anterior" % nombre)
    return informe


# --- Sonido -------------------------------------------------------------------------------------------------------------

def comprobar_adx(d, ident):
    """Falla si no es un ADX de los que lee Logic/psp/sonido.c, o si no están todas sus muestras."""
    def exigir(cierto, que):
        if not cierto:
            raise ValueError("archivo 0x%x: %s" % (ident, que))
    exigir(len(d) >= 0x20, "vacío o truncado")
    magia, copia, tipo, bloque, bits, canales, hz, muestras, _, version, cifra = struct.unpack_from(">HHBBBBIIHBB", d, 0)
    datos = copia + 4
    exigir(magia == 0x8000 and d[copia - 2:datos] == b"(c)CRI", "no es un ADX")
    exigir((tipo, bloque, bits, version) == (3, 18, 4, 4) and cifra == 0, "ADX de una clase desconocida o cifrado")
    exigir(canales in (1, 2) and 0 < hz <= 48000 and muestras > 0, "%d canales, %d Hz, %d muestras" % (canales, hz, muestras))
    exigir(datos + (muestras + 31) // 32 * 18 * canales <= len(d), "faltan muestras")
    if datos >= 0x38 and struct.unpack_from(">I", d, 0x24)[0]:
        ini, _, fin = struct.unpack_from(">3I", d, 0x28)
        exigir(ini < fin <= muestras, "bucle de %d a %d" % (ini, fin))


def exigir_cabecera(d, ident):
    if len(d) < 0x40:
        raise ValueError("archivo 0x%x: demasiado corto para una voz" % ident)


def comprobar_banco(d, ident):
    """Falla si no es un banco de efectos entero. Devuelve cuántas muestras tiene."""
    try:
        _, cuerpo, hd, seq, fin = struct.unpack_from("<5I", d, 0)
        if not 0x14 <= cuerpo < hd < seq < fin <= len(d):
            raise ValueError("las secciones no caben")
        vagi = hd + u32(d, hd + 0x30)       # SndHd_GetVagInfo
        n = u32(d, vagi + 0xC) + 1
        if d[vagi:vagi + 8] != b"IECSigaV" or n > 0x80 or vagi + 0x10 + n * 12 > seq:
            raise ValueError("tabla de muestras desconocida")
        for i in range(n):
            if u32(d, vagi + u32(d, vagi + 0x10 + 4 * i)) + 16 > hd - cuerpo:
                raise ValueError("la muestra %d no cabe" % i)
    except (ValueError, struct.error) as e:
        raise ValueError("archivo 0x%x: no es un banco de sonido: %s" % (ident, e)) from e
    return n


def empaquetar_voces(voces):
    """voces.bin, con {id: bytes de su ADX}."""
    fichas, datos = b"", bytearray()
    ini = 8 + 0x50 * len(voces)
    for ident in sorted(voces):
        d = voces[ident]
        muestras = struct.unpack_from(">H", d, 2)[0] + 4
        datos += bytes(-(ini + len(datos) + muestras) % 512)
        fichas += struct.pack("<4I", ident, ini + len(datos), len(d), 0) + d[:0x40]
        datos += d
    return struct.pack("<4sI", b"VOZ1", len(voces)) + fichas + bytes(datos)


def exportar_sonido(afs, afs2, salida):
    """Copia en `salida` los bancos, la música y las voces. No escribe nada si alguno falta o está mal."""
    todos, voces = {}, {}
    for ident, d in leer_afs(afs, SONIDO_BANCOS).items():
        comprobar_banco(d, ident)
        todos["a%04x.bin" % ident] = d
    for ident, d in leer_afs(afs2, SONIDO_MUSICA + SONIDO_LARGOS + SONIDO_VOCES, AFS2_PRIMERO).items():
        comprobar_adx(d, ident)
        if ident in SONIDO_MUSICA or ident in SONIDO_LARGOS:
            todos["a%04x.adx" % ident] = d
        else:
            exigir_cabecera(d, ident)
            voces[ident] = d
    todos["voces.bin"] = empaquetar_voces(voces)
    os.makedirs(salida, exist_ok=True)
    for nombre, d in todos.items():
        with open(os.path.join(salida, nombre), "wb") as f:
            f.write(d)
    avisos = ["%s sobra de una exportación anterior" % n for n in sorted(os.listdir(salida))
              if n.endswith(".adx") and n not in todos]
    return {"archivos": {nombre: len(d) for nombre, d in todos.items()}, "avisos": avisos}


# --- Hojas de comprobación ---------------------------------------------------------------------------------------------

def _imagen(sec, e, pix, paleta):
    """Lee una textura convertida como lo haría el GE: calcula la dirección de cada píxel. No usa swizzle_psp."""
    from PIL import Image
    if u32(sec, e + 0x28) != MARCA:
        raise ValueError("textura sin marca en 0x%x" % e)
    tex0 = u64(sec, e + 0x30)
    bits = 8 if tex0 >> 20 & 0x3F == PSMT8 else 4
    ancho, alto = 1 << (tex0 >> 26 & 15), 1 << (tex0 >> 30 & 15)
    fila = ancho * bits // 8
    colores = [bytes(sec[paleta + 4 * i:paleta + 4 * i + 4]) for i in range(1 << bits)]
    sal = []
    for y in range(alto):
        for x in range(ancho):
            bx = x * bits // 8
            v = sec[pix + (y >> 3) * fila * 8 + (bx >> 4) * 128 + (y & 7) * 16 + (bx & 15)]
            if bits == 4:
                v = v >> 4 if x & 1 else v & 15
            sal.append(colores[v])
    return Image.frombytes("RGBA", (ancho, alto), b"".join(sal))


def hojas(salida, carpeta, ids):
    """PNG de las texturas ya exportadas en `salida`, varias por hoja, sobre un fondo de cuadros."""
    from PIL import Image, ImageDraw
    os.makedirs(carpeta, exist_ok=True)
    hechas = []
    for ident in ids:
        for seccion, (texturas, fuentes) in PANTALLAS[ident].items():
            nombre = "a%04x" % ident + ("" if seccion is None else "_s%02d" % seccion)
            with open(os.path.join(salida, nombre + ".bin"), "rb") as f:
                sec = f.read()
            imagenes = []
            for ruta in texturas:
                base = _base(sec, ruta)
                tabla = base + u32(sec, base + 4) * 4
                for i in range(u32(sec, base)):
                    e = tabla + i * 0x40
                    p = e if u32(sec, e + 8) else tabla
                    imagenes.append(("%s:%d" % (_nombre(ruta), i), _imagen(
                        sec, p, base + u32(sec, p) * 4 + CABECERA, base + u32(sec, e + 4) * 4 + CABECERA)))
            for ruta in fuentes:
                base = _base(sec, ruta)
                e = base + u32(sec, base + 0xC)
                for k in range(4):
                    imagenes.append(("fuente %s pal %d" % (_nombre(ruta), k), _imagen(
                        sec, e, base + u32(sec, e) + CABECERA, base + u32(sec, e + 4) + CABECERA + k * 0x40)))

            if not imagenes:
                continue
            paginas, x, y, alto_fila = [[]], 0, 0, 0
            for titulo, im in imagenes:
                w, h = max(im.width, 90) + 4, im.height + 14
                if x + w > 1050:
                    x, y, alto_fila = 0, y + alto_fila, 0
                if y + h > 1100:
                    paginas.append([])
                    x = y = alto_fila = 0
                paginas[-1].append((titulo, im, x, y))
                x, alto_fila = x + w, max(alto_fila, h)
            for num, pagina in enumerate(paginas, 1):
                ancho = max(px + max(im.width, 90) for _, im, px, _ in pagina)
                alto = max(py + 14 + im.height for _, im, _, py in pagina)
                hoja = Image.new("RGB", (ancho, alto), (0, 0, 0))
                lapiz = ImageDraw.Draw(hoja)
                for titulo, im, px, py in pagina:
                    fondo = Image.new("RGB", im.size, (70, 70, 90))
                    cuadros = ImageDraw.Draw(fondo)
                    for cy in range(0, im.height, 16):
                        for cx in range(cy // 16 % 2 * 16, im.width, 32):
                            cuadros.rectangle((cx, cy, cx + 15, cy + 15), fill=(100, 100, 120))
                    fondo.paste(im, (0, 0), im)
                    lapiz.text((px, py), titulo, fill=(255, 255, 0))
                    hoja.paste(fondo, (px, py + 13))
                ruta_png = os.path.join(carpeta, "%s_%02d.png" % (nombre, num))
                hoja.save(ruta_png)
                hechas.append(ruta_png)
    return hechas


def main():
    ap = argparse.ArgumentParser(description="Exporta las pantallas del menú con las texturas en formato PSP.")
    ap.add_argument("ids", nargs="*", type=lambda s: int(s, 0), help="ids de pantalla (por defecto, todos, y el sonido)")
    ap.add_argument("--afs", default=AFS, help="PZS3US1.AFS")
    ap.add_argument("--afs2", default=AFS2, help="PZS3US2.AFS: la música y las voces")
    ap.add_argument("--salida", default=SALIDA)
    ap.add_argument("--hojas", action="store_true", help="guarda además las texturas como PNG en BT3Assets/hojas/")
    args = ap.parse_args()
    ids = args.ids or sorted({*PANTALLAS, *AUTOMATICOS})
    try:
        informe = exportar(args.afs, args.salida, ids)
        sonido = {"archivos": {}, "avisos": []} if args.ids else exportar_sonido(args.afs, args.afs2, args.salida)
    except (OSError, ValueError) as e:
        sys.exit("ERROR: %s" % e)
    for nombre, tam in informe["archivos"].items():
        print("%s: %d bytes" % (nombre, tam))
    print("texturas por formato: %s" % informe["formatos"])
    if sonido["archivos"]:
        print("sonido: %d archivos, %d bytes" % (len(sonido["archivos"]), sum(sonido["archivos"].values())))
    for aviso in informe["avisos"] + sonido["avisos"]:
        print("AVISO: %s" % aviso)
    if args.hojas:
        for ruta in hojas(args.salida, HOJAS, [i for i in ids if i in PANTALLAS]):
            print(ruta)


if __name__ == "__main__":
    main()
