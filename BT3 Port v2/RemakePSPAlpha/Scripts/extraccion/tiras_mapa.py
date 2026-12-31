#!/usr/bin/env python3
"""Tiras de triángulos para los lotes del terreno (no es del juego: el GS dibuja lo que le manda VU1).

El GE de la PSP transforma un vértice por cada índice que lee: una lista indexada cuesta 3 vértices por triángulo y
una tira, 1 (más los de unión). Cada lote del terreno pasa a ser una sola tira; las tiras sueltas se unen repitiendo
índices (triángulos degenerados, de área 0, que el GE descarta).

Tira s: el triángulo k (k >= 2) es (s[k-2], s[k-1], s[k]) si k es par y (s[k-1], s[k-2], s[k]) si es impar (así el GE
mantiene el sentido de giro); los que repiten un índice no se dibujan. Cada tira suelta empieza en una posición par.

Voraz y determinista (el exportador de C# hace lo mismo, byte a byte):
- se empieza por el primer triángulo sin usar (en el orden de la lista) y se prueban sus tres giros; se queda el que
  da la tira más larga (a igualdad, el primero);
- se sigue por el triángulo sin usar, el de menor número, que tenga la arista dirigida que toca (k par: s[k-2] ->
  s[k-1] en su sentido; k impar: s[k-1] -> s[k-2]).
"""


def _giros(t):
    a, b, c = t
    return ((a, b, c), (b, c, a), (c, a, b))


def _tira_desde(inicio, usados, aristas, tris):
    """Tira suelta empezando por (a, b, c) = inicio, sin tocar `usados`. -> (índices, triángulos usados)"""
    s = list(inicio[0])
    propios = {inicio[1]}
    while True:
        k = len(s)
        clave = (s[k - 2], s[k - 1]) if k % 2 == 0 else (s[k - 1], s[k - 2])
        sig = None
        for j in aristas.get(clave, ()):
            if not usados[j] and j not in propios:
                sig = j
                break
        if sig is None:
            return s, propios
        a, b, c = tris[sig]
        p, q = clave
        if (a, b) == (p, q):
            w = c
        elif (b, c) == (p, q):
            w = a
        else:
            w = b
        s.append(w)
        propios.add(sig)


def tiras(idx):
    """Lista indexada (múltiplo de 3) -> una tira con uniones degeneradas que dibuja los mismos triángulos, con el
    mismo sentido de giro. Los triángulos degenerados de la lista se quitan."""
    tris = []
    for i in range(0, len(idx), 3):
        t = (idx[i], idx[i + 1], idx[i + 2])
        if t[0] != t[1] and t[1] != t[2] and t[0] != t[2]:
            tris.append(t)
    aristas = {}
    for j, t in enumerate(tris):
        for a, b, _ in _giros(t):
            aristas.setdefault((a, b), []).append(j)
    usados = [False] * len(tris)
    out = []
    for j in range(len(tris)):
        if usados[j]:
            continue
        mejor = None
        for g in _giros(tris[j]):
            s, propios = _tira_desde((g, j), usados, aristas, tris)
            if mejor is None or len(s) > len(mejor[0]):
                mejor = (s, propios)
        s, propios = mejor
        for k in propios:
            usados[k] = True
        if out:
            out += [out[-1], s[0]]
            if len(out) % 2 == 1:
                out.append(s[0])  # la tira nueva empieza en posición par
        out += s
    return out


def triangulos(s):
    """Los triángulos que dibuja una tira (sin los degenerados), en orden, con su sentido de giro."""
    out = []
    for k in range(2, len(s)):
        t = (s[k - 2], s[k - 1], s[k]) if k % 2 == 0 else (s[k - 1], s[k - 2], s[k])
        if t[0] != t[1] and t[1] != t[2] and t[0] != t[2]:
            out.append(t)
    return out
