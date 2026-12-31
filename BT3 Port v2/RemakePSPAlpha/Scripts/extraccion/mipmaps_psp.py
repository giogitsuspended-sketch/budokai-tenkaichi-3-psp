#!/usr/bin/env python3
"""Mipmaps de una textura de paleta para el GE de la PSP (no es del juego: el GS de la PS2 dibujaba el escenario sin
mipmaps; en la PSP, sin ellos, el terreno lejano hace fallar la caché de texturas del GE en cada píxel:
Docs/escenarios/MAPA.md, diagnóstico). Lo usa export_psp_mapa.py; BT3Extractor.cs (MipmapsPsp) hace lo mismo y debe
dar los mismos bytes.

Regla (Docs/escenarios/LOD_PLAN.md, tarea 6):
- Nivel k+1 = mitad de ancho y alto del nivel k. Cada texel = el índice de la paleta más cercano (suma de las
  diferencias al cuadrado de R, G, B y A, en enteros; empate -> el menor índice) al promedio entero (suma + 2) >> 2 de
  los RGBA de sus 4 texels del nivel anterior. La paleta es la misma en todos los niveles (la del GE es una sola).
- Se hacen niveles mientras ancho y alto >= 8 y el nivel se pueda reordenar para el GE como el nivel 0 (fila múltiplo
  de 16 bytes, alto múltiplo de 8, fila <= 512 bytes: texpack::swizzlear), hasta 7. Si el nivel 0 no se puede
  reordenar, ninguno (el modo reordenado del GE vale para todos los niveles a la vez).
"""
import numpy as np

import rapido

MAX_MIPS = 7


def _reordenable(w, h, bits):
    fila = w * bits // 8
    return w >= 8 and h >= 8 and fila % 16 == 0 and h % 8 == 0 and fila <= 512


def niveles_posibles(w, h, bits):
    """Cuántos niveles además del 0 se hacen para una imagen w x h de `bits` bits."""
    if not _reordenable(w, h, bits):
        return 0
    n = 0
    while n < MAX_MIPS and _reordenable(w >> (n + 1), h >> (n + 1), bits):
        n += 1
    return n


def mipmaps(idx, bits, pal):
    """idx: índices (alto x ancho, numpy); pal: bytes RGBA de la paleta. Devuelve la lista de niveles 1..n."""
    h, w = idx.shape
    n = niveles_posibles(w, h, bits)
    colores = np.frombuffer(pal, dtype=np.uint8).reshape(-1, 4).astype(np.int64)
    out = []
    act = np.asarray(idx, dtype=np.int64)
    for _ in range(n):
        rgba = colores[act]  # alto x ancho x 4
        suma = rgba[0::2, 0::2] + rgba[0::2, 1::2] + rgba[1::2, 0::2] + rgba[1::2, 1::2]
        prom = (suma + 2) >> 2
        # a igualdad, el menor índice. Cada color distinto se busca una vez
        clave = prom @ np.array([1 << 24, 1 << 16, 1 << 8, 1])
        _, donde, cual = np.unique(clave.ravel(), return_index=True, return_inverse=True)
        sig = rapido.color_cercano(prom.reshape(-1, 4)[donde], colores)[cual].reshape(prom.shape[:2])
        out.append(sig.astype(np.uint8))
        act = sig
    return out
