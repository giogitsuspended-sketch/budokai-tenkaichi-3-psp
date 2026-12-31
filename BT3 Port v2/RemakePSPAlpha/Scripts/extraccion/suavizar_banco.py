#!/usr/bin/env python3
"""El suavizado de la SPU2, puesto ya en las muestras de los bancos de sonido, para no gastar CPU en la PSP.

    python3 suavizar_banco.py <banco.bin> <salida.bin>

La PS2 pasa de la frecuencia de la muestra a la de salida con una curva gaussiana de cuatro puntos, que redondea los agudos. El mezclador
del port (Logic/src/sonido/mezclador.rs) usa una recta entre dos puntos, más barata y más áspera. Aquí cada muestra pasa por un filtro
corto: lo que le falta a la recta para parecerse a la gaussiana en las frecuencias de la muestra. Lo que queda por encima de ellas no cambia.

La curva es una aproximación: un seno partido por su ángulo con ventana de Blackman, ajustado al valor central de la tabla del chip (0x59B3).
No lee la tabla de la consola.

El banco sale del mismo tamaño y con las mismas cabeceras, flags y bucles. Las muestras se vuelven a codificar (suavizar_vag.c, con gcc).
Solo vale para los bancos (PS-ADPCM); la música, las frases y los efectos largos (ADX) no se tocan.
"""
import ctypes
import os
import struct
import sys
import threading

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import rapido  # noqa: E402

CENTRO = 0x59B3 / 0x8000
PUNTOS = 9
_lib = None
_cerrojo = threading.Lock()


def _curva(a, t):
    w = 0.42 + 0.5 * np.cos(np.pi * t / 2) + 0.08 * np.cos(np.pi * t)
    return np.where(np.abs(t) < 2, a * np.sinc(a * t) * w, 0.0)


def filtro():
    """Los coeficientes: respuesta de la gaussiana entre la de la recta, por mínimos cuadrados."""
    lo, hi = 0.05, 1.5
    for _ in range(60):
        a = (lo + hi) / 2
        c, l = _curva(a, np.array([0.0, 1.0]))
        lo, hi = (a, hi) if c / (c + 2 * l) < CENTRO else (lo, a)
    t = np.linspace(-2, 2, 4001)
    g = _curva(a, t)
    f = np.linspace(0, 0.5, 200)
    gauss = np.array([(g * np.cos(2 * np.pi * x * t)).sum() for x in f]) / g.sum()
    quiere = gauss / np.sinc(f) ** 2
    k = np.arange(PUNTOS // 2 + 1)
    m = np.where(k == 0, 1.0, 2.0) * np.cos(2 * np.pi * f[:, None] * k)
    # el volumen de los graves, exacto
    peso = np.where(f == 0, 100.0, 1.0)[:, None]
    h = np.linalg.lstsq(m * peso, quiere * peso[:, 0], rcond=None)[0]
    h = np.concatenate([h[:0:-1], h])
    return (h / h.sum()).astype(np.float32)


def _cargar():
    global _lib
    if _lib is None:
        _lib = rapido.biblioteca("suavizar_vag")
        _lib.h = filtro()
    return _lib


def suavizar(b):
    """(banco suavizado, relación señal/ruido en dB de la nueva codificación)."""
    with _cerrojo:
        lib = _cargar()
    _, cuerpo, hd, _, _ = struct.unpack_from("<5I", b, 0)
    vagi = hd + struct.unpack_from("<I", b, hd + 0x30)[0]
    n = struct.unpack_from("<I", b, vagi + 0xC)[0] + 1
    inicios = sorted({struct.unpack_from("<I", b, vagi + 0x10 + n * 4 + i * 8)[0] for i in range(n)})
    inicios = [i for i in inicios if i < hd - cuerpo] + [hd - cuerpo]
    buf = (ctypes.c_uint8 * len(b)).from_buffer_copy(b)
    ruido, senal = ctypes.c_double(0), ctypes.c_double(0)
    h = lib.h.ctypes.data_as(ctypes.POINTER(ctypes.c_float))
    for ini, fin in zip(inicios, inicios[1:]):
        lib.suavizar(ctypes.byref(buf, cuerpo + ini), fin - ini, h, PUNTOS, ctypes.byref(ruido), ctypes.byref(senal))
    return bytes(buf), 10 * np.log10(senal.value / ruido.value) if ruido.value else 99.0


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    with open(sys.argv[1], "rb") as f:
        sal, db = suavizar(f.read())
    with open(sys.argv[2], "wb") as f:
        f.write(sal)
    print("%s: %d bytes, señal/ruido %.1f dB" % (sys.argv[2], len(sal), db))
