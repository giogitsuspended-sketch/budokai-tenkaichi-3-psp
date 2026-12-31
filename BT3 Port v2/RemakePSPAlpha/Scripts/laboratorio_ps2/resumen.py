#!/usr/bin/env python3
"""resumen.py tN CARPETA_PS2 [ranuras...]: cambios de animación (aXX, hex) y de vida (hpN) de cada lado, PS2 y port en
paralelo, con el número de actualización (30 Hz). Antes: comparar.py tN.py CARPETA_PS2, que deja las trazas del port."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import comparar as c


def eventos(R, i, n):
    r, vida, anim = [], None, None
    for t in range(n):
        q = R.get((t, i))
        if not q:
            break
        if vida is not None and q['hp'] != vida:
            r.append('%d hp%d' % (t, q['hp']))
        if q['anim'] != anim:
            r.append('%d a%x' % (t, q['anim']))
        vida, anim = q['hp'], q['anim']
    return ' | '.join(r[:26])


T, car = sys.argv[1], sys.argv[2]
base = c.SALIDA + '/' + os.path.basename(car)
for k in sorted(sys.argv[3:] or os.listdir(base)):
    A, B = c.ps2('%s/%s.txt' % (car, k)), c.port('%s/%s/traza.txt' % (base, k))
    n = max(t for t, _ in A)
    print('==', k)
    for i in (0, 1):
        print('JR'[i], 'PS2 ', eventos(A, i, n))
        print('  port', eventos(B, i, n))
