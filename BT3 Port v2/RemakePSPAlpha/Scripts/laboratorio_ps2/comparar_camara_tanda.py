#!/usr/bin/env python3
"""Compara la cámara de tandas enteras: el bloque chr + 0x400 de la PS2 (cam65/tN/NN.txt) contra las líneas `# c` de la traza del port.

    python3 comparar_camara_tanda.py <carpeta cam65> <carpeta de la salida del port> t4 t5 ...  [--detalle tN/NN]

Distancia entre el ojo de los dos respecto a su propio luchador (unidades del juego), así no cuenta lo que se haya separado la posición. La fila t
de los dos es el mismo momento: la cámara y la posición con las que empieza la actualización t (se ve en +0x460, el punto seguido). El ojo es el
dibujado (+0x430, cam->pos), que se acerca si choca con el escenario. Claude para mofazz."""
import collections, glob, math, os, statistics as st, sys


def ps2(ruta):
    r = {}
    for l in open(ruta):
        if l[0] == '#':
            continue
        q = [x.split() for x in l.split('|')]
        c = [float(x) for x in q[3]]
        r[int(q[0][0])] = (c[12:15], c[20:23], [float(x) for x in q[1][:3]], q[1][4], q[2][4])
    return r


def port(ruta):
    ojo, pos = {}, {}
    for l in open(ruta):
        v = l.split()
        if l.startswith('# c '):
            ojo[int(v[2])] = [int(v[3]) / 100, -int(v[4]) / 100, -int(v[5]) / 100] + [int(x) for x in v[6:]]
        elif v and v[0].lstrip('-').isdigit() and len(v) > 10 and v[1] == '0':
            pos[int(v[0])] = [int(v[6]) / 100, -int(v[7]) / 100, -int(v[8]) / 100], v[2]
    return ojo, pos


def main():
    a = sys.argv[1:]
    det = a.pop(a.index('--detalle') + 1) if '--detalle' in a else None
    a = [x for x in a if x != '--detalle']
    cam, sal, tandas = a[0], a[1], a[2:]
    por_accion = collections.defaultdict(list)
    for t in tandas:
        for f in sorted(glob.glob('%s/%s/*.txt' % (cam, t))):
            n = os.path.basename(f)[:-4]
            r = '%s/sonido_%s/%s/traza.txt' % (sal, t, n)
            if not os.path.exists(r):
                continue
            p, (ojo, pos) = ps2(f), port(r)
            d = []
            for k in sorted(p):
                if k < 1 or k not in ojo or k not in pos:
                    continue
                e, _, _, ac, _ = p[k]
                yo = p[k][2]
                q, m = ojo[k], pos[k][0]
                x = math.dist([e[i] - yo[i] for i in range(3)], [q[i] - m[i] for i in range(3)])
                d.append((x, k, ac))
                por_accion[ac].append(x)
                if det == '%s/%s' % (t, n) and k % 4 == 0:
                    print(k, 'PS2', ['%.1f' % (e[i] - yo[i]) for i in range(3)], 'port', ['%.1f' % (q[i] - m[i]) for i in range(3)], '%.1f' % x, ac, p[k][4])
            if d:
                v = sorted(x for x, _, _ in d)
                mal = [(k, ac) for x, k, ac in d if x > 5]
                print('%s/%s  mediana %5.2f  90%% %5.2f  max %6.2f  > 5: %3d %s' % (t, n, st.median(v), v[len(v) * 9 // 10], v[-1], len(mal), mal[:1]))
    print()
    for ac, v in sorted(por_accion.items(), key=lambda q: -sum(x for x in q[1] if x > 3))[:20]:
        print('accion %-4s n %5d  mediana %5.2f  > 3: %d' % (ac, len(v), st.median(v), sum(x > 3 for x in v)))


main()
