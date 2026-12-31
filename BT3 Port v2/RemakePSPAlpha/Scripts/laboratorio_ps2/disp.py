#!/usr/bin/env python3
"""disp.py CARPETA_PS2 RANURA T0 T1: animación, avance, velocidad, altura y rumbo de los dos en cada actualización."""
import math, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import comparar as c

car, k, a0, a1 = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
A = c.ps2('%s/%s.txt' % (car, k))
B = c.port('%s/%s/%s/traza.txt' % (c.SALIDA, os.path.basename(car), k))


def l(p, q):
    return math.hypot(q[0] - p[0], q[2] - p[2])


for t in range(a0, a1):
    for n, R in (('PS2 ', A), ('port', B)):
        r = []
        for i in (0, 1):
            q = R[t, i]
            r.append('%3x/%3x f%4.1f d%6.2f v%5.2f y%7.1f rumbo%6.1f' % (q['act'], q['anim'], q['fr'],
                     l(q['pos'], R[t + 1, i]['pos']), q['v'], q['pos'][1], q['yaw']))
        print(t, n, '| J', r[0], '| R', r[1], '| dist %.2f' % l(R[t, 0]['pos'], R[t, 1]['pos']))
