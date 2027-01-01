#!/usr/bin/env python3
"""Convierte la intro y el final (MPEG-2 de la PS2) a cuadros JPEG, que la PSP decodifica con sceJpeg. Necesita ffmpeg.

    python3 Scripts/exportar_videos.py [--disco CARPETA] [--salida CARPETA] [--formato 4:3|16:9]

Salida, en BT3Assets/psp/assets/menu/:
    intro.vid, final.vid    a 30 cuadros por segundo y sin sonido. Con --formato 4:3 (lo normal), la imagen completa y, a los lados, su luz
                            desenfocada, que se apaga hacia los bordes. Con --formato 16:9 llena la pantalla sin deformarse: de los 360
                            puntos de alto se ven los 272 del centro (44 menos por arriba y por abajo). El logotipo cabe entero.
    af001.adx, af002.adx    su música, copia exacta de la del disco (la original); la toca Logic/psp/sonido.c

Un .vid (little endian):
    +0x00 "VID1"   +0x04 u32 cuadros   +0x08 u16 ancho, u16 alto   +0x0C u32 lo que ocupa el mayor, redondeado
    +0x10 u32 por cuadro: su tamaño en bytes
    Cada cuadro mide 496 x 272: 16 columnas grises y la pantalla de la PSP. Las grises no se ven: en la consola, el decodificador deja a
    veces una raya negra de 16 x 1 al principio de una fila (video_psp.c).
    y los JPEG seguidos, cada uno desde un múltiplo de 512 (un sector de la tarjeta), el primero tras la tabla

Son JPEG de una pasada, 4:2:0 y con las tablas de Huffman normales, como los de la cámara de la PSP. Se probó H.264, que ocupa la mitad,
pero la consola no aceptaba el flujo (Docs/ESTADO.md); a esta calidad, además, el JPEG se parece más al original.
"""
import argparse
import os
import struct
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

RAIZ = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.append(os.path.join(os.path.dirname(RAIZ), "RemakePSPAlpha", "Scripts", "extraccion"))
from normalizar_disco import adx_normal  # noqa: E402

DISCO = os.path.join(os.path.dirname(RAIZ), "PSP_prueba", "BT3PSP", "disc", "DATA")
SALIDA = os.path.join(RAIZ, "BT3Assets", "psp", "assets", "menu")
VIDEOS = (("ZS3USOP", "intro", 0xF001), ("ZS3USED", "final", 0xF002))

SECTOR = 512
MARGEN = 16                 # las columnas grises
PANTALLA, ALTO = 480, 272
ANCHO = MARGEN + PANTALLA   # múltiplos de 16
IMAGEN = 364                # 4:3 con toda la altura de la PSP
LUZ_DENTRO, LUZ_FUERA = 0.75, 0.28      # la de los lados, junto a la imagen y en el borde de la pantalla
MAYOR = 128 * 1024          # lo que cabe en cada búfer de Logic/psp/video_psp.c


def mascara():
    """Cuánta luz lleva cada columna de la pantalla, de 0 a 255, como una imagen PGM."""
    lado = (PANTALLA - IMAGEN) // 2
    fila = bytearray()
    for x in range(PANTALLA):
        fuera = max(lado - 1 - x, x - (PANTALLA - lado), 0) / (lado - 1)       # 0 junto a la imagen, 1 en el borde
        suave = fuera * fuera * (3 - 2 * fuera)
        fila.append(round(255 * (LUZ_DENTRO + (LUZ_FUERA - LUZ_DENTRO) * suave)))
    return b"P5 %d %d 255\n" % (PANTALLA, ALTO) + bytes(fila) * ALTO


# La luz: el cuadro reducido a unas pocas manchas, promediado con los anteriores para que no parpadee, y ampliado otra vez.
FILTRO = ("[0:v]scale=in_range=tv:out_range=pc,format=gbrp,split[a][b];"
          "[a]scale=%d:%d:flags=lanczos[imagen];"
          "[b]scale=20:12:flags=area,tmix=frames=8,scale=%d:%d:flags=bicubic,gblur=sigma=14[manchas];"
          "[1:v]format=gbrp[mascara];[manchas][mascara]blend=all_mode=multiply:eof_action=repeat[luz];"
          "[luz][imagen]overlay=%d:0:format=gbrp,pad=%d:%d:%d:0:color=gray,setsar=1,scale=out_range=pc:out_color_matrix=bt601,format=yuvj420p"
          % (IMAGEN, ALTO, PANTALLA, ALTO, (PANTALLA - IMAGEN) // 2, ANCHO, ALTO, MARGEN))


# La imagen a todo el ancho; lo que sobra de alto se corta por igual.
FILTRO_LLENO = ("[0:v]scale=in_range=tv:out_range=pc,format=gbrp,scale=%d:%d:flags=lanczos,crop=%d:%d,"
                "pad=%d:%d:%d:0:color=gray,setsar=1,scale=out_range=pc:out_color_matrix=bt601,format=yuvj420p"
                % (PANTALLA, PANTALLA * 3 // 4, PANTALLA, ALTO, ANCHO, ALTO, MARGEN))


FILTROS = {"4:3": FILTRO, "16:9": FILTRO_LLENO}


def codificar(pss, formato):
    """Los cuadros, uno detrás de otro, con la mejor calidad del codificador."""
    return subprocess.run(["ffmpeg", "-v", "error", "-i", pss, "-f", "image2pipe", "-c:v", "pgm", "-i", "-",
                           "-an", "-filter_complex", FILTROS[formato], "-c:v", "mjpeg", "-huffman", "default", "-qmin", "1", "-q:v", "1",
                           "-f", "mjpeg", "-"], input=mascara(), check=True, stdout=subprocess.PIPE).stdout


def cuadros(datos):
    """Parte el flujo por el principio de cada JPEG. Dentro de uno, FF D8 no puede aparecer: tras un FF de los datos va siempre 00."""
    pos, p = [], datos.find(b"\xFF\xD8\xFF")
    while p >= 0:
        pos.append(p)
        p = datos.find(b"\xFF\xD8\xFF", p + 3)
    if not pos or pos[0] != 0:
        raise ValueError("no empieza por un JPEG")
    return [datos[a:b] for a, b in zip(pos, pos[1:] + [len(datos)])]


def comprobar(jpeg):
    """Falla si no es de los que lee sceJpeg: de una pasada, 4:2:0, del tamaño justo y entero."""
    if jpeg[-2:] != b"\xFF\xD9":
        raise ValueError("un JPEG sin final")
    p = 2
    while p + 4 <= len(jpeg) and jpeg[p] == 0xFF and jpeg[p + 1] != 0xDA:
        if 0xC0 <= jpeg[p + 1] <= 0xCF and jpeg[p + 1] not in (0xC4, 0xC8):
            alto, ancho, partes = struct.unpack_from(">HHB", jpeg, p + 5)
            if (jpeg[p + 1], ancho, alto, partes, jpeg[p + 11], jpeg[p + 14], jpeg[p + 17]) != (0xC0, ANCHO, ALTO, 3, 0x22, 0x11, 0x11):
                raise ValueError("un JPEG de una clase que la PSP no lee")
            return
        p += 2 + struct.unpack_from(">H", jpeg, p + 2)[0]
    raise ValueError("un JPEG sin cabecera de imagen")


def empaquetar(lista):
    redondo = lambda n: n + SECTOR - 1 & ~(SECTOR - 1)
    for j in lista:
        comprobar(j)
    mayor = redondo(max(map(len, lista)))
    if mayor > MAYOR:
        raise ValueError("un cuadro de %d bytes" % mayor)
    cab = struct.pack("<4sIHHI", b"VID1", len(lista), ANCHO, ALTO, mayor) + struct.pack("<%dI" % len(lista), *map(len, lista))
    return b"".join(t.ljust(redondo(len(t)), b"\0") for t in [cab, *lista])


def convertir(disco, salida, formato, origen, nombre, ident):
    lista = cuadros(codificar(os.path.join(disco, origen + ".PSS"), formato))
    video = empaquetar(lista)
    with open(os.path.join(disco, origen + ".ADX"), "rb") as f:
        adx = f.read()
    if adx[:2] != b"\x80\0" or adx[7] != 2:
        raise ValueError("%s.ADX: no es un ADX estéreo" % origen)
    adx = adx_normal(adx)       # la cabecera de un disco modificado puede ser de la versión 3, que Logic/psp/sonido.c no lee
    for fichero, datos in ((nombre + ".vid", video), ("a%04x.adx" % ident, adx)):
        with open(os.path.join(salida, fichero), "wb") as f:
            f.write(datos)
    return "%s: %d cuadros, el mayor de %d bytes, %.1f MB" % (nombre, len(lista), max(map(len, lista)), len(video) / 1e6)


def main():
    ap = argparse.ArgumentParser(description="Convierte los vídeos del juego para la PSP.")
    ap.add_argument("--disco", default=DISCO)
    ap.add_argument("--salida", default=SALIDA)
    ap.add_argument("--formato", choices=list(FILTROS), default="4:3",
                    help="4:3, la imagen completa con luz a los lados (lo normal); 16:9, a pantalla completa y cortada por arriba y por abajo")
    args = ap.parse_args()
    os.makedirs(args.salida, exist_ok=True)
    try:
        with ThreadPoolExecutor() as ex:
            for linea in ex.map(lambda v: convertir(args.disco, args.salida, args.formato, *v), VIDEOS):
                print(linea)
    except (OSError, ValueError, subprocess.CalledProcessError) as e:
        sys.exit("ERROR: %s" % e)


if __name__ == "__main__":
    main()
