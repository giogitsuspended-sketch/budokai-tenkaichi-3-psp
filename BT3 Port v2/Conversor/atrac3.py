#!/usr/bin/env python3
"""Codificador de ATRAC3 a 132 kb/s, estéreo y 44 100 Hz: el formato de SND0.AT3, la música del menú de la consola. FFmpeg solo sabe leerlo.

    python3 atrac3.py <entrada: s16le estéreo a 44 100 Hz> <salida.at3>

Lo justo para que suene bien y lo lea la consola: cuatro bandas (QMF), MDCT de 256, y cada tramo del espectro con los niveles que quepan, sin control de
ganancia ni componentes tonales. Los cuadros se calculan todos a la vez con numpy. Las tablas son las del formato (las de cualquier descodificador).
Escrito por Claude."""
import struct, sys

import numpy as np

CUADRO, CANAL = 1024, 192                       # muestras, y bytes por canal
TRAMOS = [0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160, 176, 192, 224, 256, 288, 320, 352, 384, 416, 448, 480, 512, 576, 640, 704, 768, 896, 1024]
MITAD = np.array([-0.00001461907, -0.00009205479, -0.000056157569, 0.00030117269, 0.0002422519, -0.00085293897, -0.0005205574, 0.0020340169,
                  0.00078333891, -0.0042153862, -0.00075614988, 0.0078402944, -0.000061169922, -0.01344162, 0.0024626821, 0.021736089, -0.007801671,
                  -0.034090221, 0.01880949, 0.054326009, -0.043596379, -0.099384367, 0.13207909, 0.46424159])
QMF = np.concatenate([MITAD, MITAD[::-1]])
NIVEL = [0, 1, 2, 3, 4, 7, 15, 31]              # el mayor valor de cada precisión
FONDO = np.array([1e9, 1.5, 2.5, 3.5, 4.5, 7.5, 15.5, 31.5])
FIJOS = [0, 2, 3, 3, 4, 4, 5, 6]                # bits por valor con longitud fija (la 1 va por parejas, de 4 bits)
ESCALA = 2.0 ** ((np.arange(64) - 15) / 3.0)
# los códigos variables, por valor: 0, 1, -1, 2, -2...; el primero, por parejas (a, b)
PAREJAS = {(0, 0): (0, 1), (0, 1): (4, 3), (0, -1): (5, 3), (1, 0): (12, 4), (-1, 0): (13, 4), (1, 1): (28, 5), (1, -1): (29, 5), (-1, 1): (30, 5), (-1, -1): (31, 5)}
VARIABLES = {2: ([0, 4, 5, 6, 7], [1, 3, 3, 3, 3]), 3: ([0, 4, 5, 12, 13, 14, 15], [1, 3, 3, 4, 4, 4, 4]),
             4: ([0, 4, 5, 12, 13, 28, 29, 30, 31], [1, 3, 3, 4, 4, 5, 5, 5, 5]),
             5: ([0, 2, 3, 8, 9, 10, 11, 28, 29, 60, 61, 62, 63, 12, 13], [2, 3, 3, 4, 4, 4, 4, 5, 5, 6, 6, 6, 6, 4, 4])}
BITS = CANAL * 8 - (6 + 2 + 4 * 3 + 5 + 5 + 1) - 32 * 3         # lo que queda para las escalas y el espectro


def _partir(x):
    """Una banda en dos, la grave y la aguda, a la mitad de muestras."""
    y = np.concatenate([np.zeros(46), x])
    v = np.lib.stride_tricks.sliding_window_view(np.concatenate([y, np.zeros(2)]), 48)[::2][:len(x) // 2]
    pares, nones = v[:, ::2] @ QMF[::2], v[:, 1::2] @ QMF[1::2]
    return pares + nones, nones - pares


def espectro(x):
    """(cuadros, 1024) de un canal, a la escala de 16 bits. Los cuadros solapan."""
    grave, aguda = _partir(x)
    a, b = _partir(grave)
    d, c = _partir(aguda)               # la mitad aguda sale del revés
    n = np.arange(512)
    i = np.arange(256)
    seno = np.sin(((i + 0.5) / 256 - 0.5) * np.pi) + 1
    ventana = np.concatenate([seno, seno[::-1]]) / 2
    coseno = np.cos(np.pi / 256 * np.outer(n + 0.5 + 128, i + 0.5))
    sal = []
    for k, banda in enumerate((a, b, c, d)):
        banda = np.concatenate([np.zeros(256), banda])
        v = np.lib.stride_tricks.sliding_window_view(banda, 512)[::256] * ventana
        s = v @ coseno
        sal.append(s[:, ::-1] if k & 1 else s)
    return np.concatenate(sal, axis=1) / -128


def _elegir(X, T, picos, meta, variable):
    """La precisión de cada tramo para un ruido T (uno por cuadro), los valores y los bits que gastan."""
    f = len(X)
    # la menos fina que deja el paso por debajo de lo que se pide; lo que quede entero por debajo, a cero
    pide = T[:, None] * meta
    sel = np.zeros((f, 32), int)
    ult = 5 if variable else 7
    for s in range(ult, 0, -1):
        sel = np.where(picos / FONDO[s] <= pide, s, sel)
    sel = np.where((sel == 0) & (picos > pide), ult, sel)
    sel = np.where(picos <= pide * 0.7, 0, sel)
    esc = np.clip(np.ceil(np.log2(np.maximum(picos, 1e-9)) * 3 + 15 - 1e-9), 0, 63).astype(int)
    paso = ESCALA[esc] / FONDO[sel]
    anchos = np.diff(TRAMOS)
    q = np.rint(X / np.repeat(paso, anchos, axis=1))
    tope = np.repeat(np.array(NIVEL)[sel], anchos, axis=1)
    q = np.clip(q, -tope, tope).astype(int)
    porlinea = np.repeat(sel, anchos, axis=1)
    if variable:
        bits = np.zeros(q.shape)
        for s, (_c, largos) in VARIABLES.items():
            t = np.zeros(64)
            for k, n in enumerate(largos):
                t[31 + ((k + 1) // 2 if k & 1 else -(k // 2))] = n
            bits = np.where(porlinea == s, t[np.clip(q, -31, 31) + 31], bits)
        par = np.abs(q[:, ::2]) * 2 + np.abs(q[:, 1::2])
        uno = np.array([1, 3, 4, 5])[np.clip(par, 0, 3)]
        gasto = bits.sum(1) + np.where(porlinea[:, ::2] == 1, uno, 0).sum(1)
    else:
        gasto = (np.array(FIJOS)[sel] * anchos).sum(1)
    return sel, esc, q, gasto + 6 * (sel > 0).sum(1)


def _repartir(X):
    anchos = np.diff(TRAMOS)
    ini = np.array(TRAMOS[:-1])
    picos = np.maximum.reduceat(np.abs(X), ini, axis=1)
    medio = np.sqrt(np.add.reduceat(X * X, ini, axis=1) / anchos) + 1e-3
    # lo fuerte tapa su propio ruido, y en lo muy agudo se oye menos
    centro = (ini + anchos / 2) / 1024 * 22050
    meta = medio ** 0.45 * (1 + (centro / 9000) ** 3)
    mejor = None
    for variable in (True, False):
        bajo, alto = np.full(len(X), -20.0), np.full(len(X), 24.0)
        for _ in range(16):
            m = (bajo + alto) / 2
            cabe = _elegir(X, 2.0 ** m, picos, meta, variable)[3] <= BITS
            alto, bajo = np.where(cabe, m, alto), np.where(cabe, bajo, m)
        r = _elegir(X, 2.0 ** alto, picos, meta, variable)
        paso = np.repeat(np.where(r[0] > 0, ESCALA[r[1]] / FONDO[r[0]], 0), anchos, axis=1)
        ruido = ((X - r[2] * paso) ** 2 / np.repeat(meta, anchos, axis=1) ** 2).sum(1)
        x = (np.full(len(X), variable),) + r[:3] + (ruido,)
        if mejor is None:
            mejor = x
        else:
            cambia = ruido < mejor[4]
            mejor = tuple(np.where(cambia.reshape((-1,) + (1,) * (b.ndim - 1)), b, a) for a, b in zip(mejor, x))
    return mejor


def _escribir(variable, sel, esc, q):
    v = n = 0

    def pon(x, k):
        nonlocal v, n
        v, n = v << k | (int(x) & (1 << k) - 1), n + k
    pon(0x28, 6)
    pon(3, 2)
    pon(0, 12)                  # sin control de ganancia
    pon(0, 5)                   # ni componentes tonales
    pon(31, 5)
    pon(0 if variable else 1, 1)
    for s in sel:
        pon(s, 3)
    for s, e in zip(sel, esc):
        if s:
            pon(e, 6)
    for k, s in enumerate(sel):
        t = q[TRAMOS[k]:TRAMOS[k + 1]].tolist() if s else []
        if s == 1:
            for a, b in zip(t[::2], t[1::2]):
                if variable:
                    pon(*PAREJAS[a, b])
                else:
                    pon((a & 3) << 2 | b & 3, 4)
        elif s and variable:
            cod, lar = VARIABLES[s]
            for x in t:
                i = 2 * x - 1 if x > 0 else -2 * x
                pon(cod[i], lar[i])
        elif s:
            for x in t:
                pon(x, FIJOS[s])
    if n > CANAL * 8:
        raise ValueError("un cuadro no cabe")
    return (v << CANAL * 8 - n).to_bytes(CANAL, "big")


def codificar(pcm):
    """pcm: (muestras, 2) en la escala de 16 bits. Devuelve el archivo .at3 entero, que se repite solo."""
    n = len(pcm) // CUADRO * CUADRO
    if n < CUADRO * 4:
        raise ValueError("demasiado corto")
    x = np.concatenate([pcm[:n], np.zeros((CUADRO * 2, 2))]).astype(np.float64)
    canales = [[_escribir(*(c[k] for c in r[:4])) for k in range(len(r[0]))] for r in (_repartir(espectro(x[:, c])) for c in (0, 1))]
    datos = b"".join(a + b for a, b in zip(*canales))
    fmt = struct.pack("<HHIIHHH", 0x270, 2, 44100, 44100 * 2 * CANAL // CUADRO, 2 * CANAL, 0, 14) + struct.pack("<HIHHHH", 1, 0x1000, 0, 0, 1, 0)
    trozos = [(b"fmt ", fmt), (b"fact", struct.pack("<II", n, CUADRO)),
              (b"smpl", struct.pack("<9I", 0, 0, 22676, 60, 0, 0, 0, 1, 24) + struct.pack("<6I", 0, 0, CUADRO, CUADRO + n - 1, 0, 0)), (b"data", datos)]
    b = b"".join(k + struct.pack("<I", len(d)) + d for k, d in trozos)
    return b"RIFF" + struct.pack("<I", len(b) + 4) + b"WAVE" + b


if __name__ == "__main__":
    with open(sys.argv[2], "wb") as f:
        f.write(codificar(np.fromfile(sys.argv[1], "<i2").reshape(-1, 2)))
