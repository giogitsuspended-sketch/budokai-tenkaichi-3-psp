"""Los mensajes de guardado, con «Memory Stick» donde la PS2 decía «memory card (PS2)».

Un bloque de textos: u32 cuántos, un u32 por texto con su desplazamiento desde el principio del bloque, y los textos en
UTF-16LE con la marca FF FE delante y ceros detrás hasta el siguiente. No cambian ni el tamaño ni los desplazamientos.
"""
import re
import struct

MARCA = b"\xff\xfe"

# En orden. El original parte a veces la frase en dos líneas: el nombre nuevo va entero, en la línea que haga falta.
CAMBIOS = [(re.compile(p, re.I), n) for p, n in (
    (r"memory card slot 1 ?\nand memory card slot 2", "Memory Stick"),      # la PSP solo tiene una
    (r"memory card slot [12]", "Memory Stick"),
    (r"memory ?\ncard \(PS2\)", "\nMemory Stick"),
    (r"memory card ?\n\(PS2\)", "Memory Stick \n"),
    (r"memory card \(PS2\)", "Memory Stick"),
)]


def _hueco(bloque, n):
    cuantos = struct.unpack_from("<I", bloque, 0)[0]
    if not 0 <= n < cuantos:
        raise ValueError("no hay mensaje %d" % n)
    ini = struct.unpack_from("<I", bloque, 4 * n + 4)[0]
    fin = struct.unpack_from("<I", bloque, 4 * n + 8)[0] if n + 1 < cuantos else len(bloque)
    if not 4 * (cuantos + 1) <= ini < fin <= len(bloque) or bloque[ini:ini + 2] != MARCA:
        raise ValueError("mensaje %d: no es un texto UTF-16LE con su marca" % n)
    return ini, fin


def leer_texto(bloque, n):
    ini, fin = _hueco(bloque, n)
    return bytes(bloque[ini + 2:fin]).decode("utf-16-le", "replace").split("\0", 1)[0]


def poner_texto(bloque, n, texto):
    ini, fin = _hueco(bloque, n)
    datos = MARCA + texto.encode("utf-16-le")
    if len(datos) + 2 > fin - ini:
        raise ValueError("mensaje %d: %d bytes en un hueco de %d" % (n, len(datos) + 2, fin - ini))
    bloque[ini:fin] = datos.ljust(fin - ini, b"\0")


def cambiar_textos(bloque):
    """Cambia los mensajes de un bloque en el sitio. Devuelve cuántos cambió."""
    cambiados = 0
    for n in range(struct.unpack_from("<I", bloque, 0)[0]):
        viejo = nuevo = leer_texto(bloque, n)
        for patron, texto in CAMBIOS:
            nuevo = patron.sub(texto, nuevo)
        nuevo = nuevo.replace("\n ", "\n")      # el espacio que seguía a la palabra partida
        if nuevo != viejo:
            poner_texto(bloque, n, nuevo)
            cambiados += 1
    return cambiados
