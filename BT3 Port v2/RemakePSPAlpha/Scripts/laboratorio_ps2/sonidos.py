#!/usr/bin/env python3
"""Compara los sonidos pedidos en la PS2 y en el port, prueba a prueba.

    python3 sonidos.py CARPETA_PS2 CARPETA_PORT [NN ...]

CARPETA_PS2 lleva NN.txt y CARPETA_PORT NN/traza.txt (o NN.txt), con los comentarios `# s t dueño clase id ...`.
Cada petición de la PS2 busca en el port la misma (dueño, clase, id) a dos actualizaciones como mucho. Lo que queda sin
pareja sale en la lista: `falta` (solo en la PS2) o `sobra` (solo en el port). Las voces (clases 2, 3, 5 y 6) tienen
variantes al azar: una voz del mismo dueño en la misma actualización con otro número cuenta aparte, como `variante`.

Escrito por Claude.
"""
import os
import sys

NOMBRE = {0: 'comun', 1: 'escenario', 2: 'voz0', 3: 'voz1', 4: 'cinta', 5: 'frase0', 6: 'frase1'}


def leer(ruta):
    lista = []
    for linea in open(ruta, errors='replace'):
        if linea.startswith('# s '):
            v = [int(x) for x in linea.split()[2:]]
            lista += [(v[0], tuple(v[i:i + 3])) for i in range(1, len(v), 3)]
    return lista


def emparejar(ps2, port, margen, igual):
    pares, libres = [], list(port)
    resto = []
    for t, s in ps2:
        cerca = [x for x in libres if abs(x[0] - t) <= margen and igual(s, x[1])]
        if cerca:
            x = min(cerca, key=lambda x: abs(x[0] - t))
            libres.remove(x)
            pares.append(((t, s), x))
        else:
            resto.append((t, s))
    return pares, resto, libres


def texto(t, s):
    return '%s:%s %x@%d' % (s[0], NOMBRE.get(s[1], s[1]), s[2], t)


def comparar(ps2, port):
    exactos, falta, sobra = emparejar(ps2, port, 2, lambda a, b: a == b)
    voz = lambda a, b: a[:2] == b[:2] and a[1] in (2, 3, 5, 6)
    variantes, falta, sobra = emparejar(falta, sobra, 1, voz)
    return exactos, variantes, falta, sobra


def main():
    a, b = sys.argv[1:3]
    pruebas = sys.argv[3:] or sorted(f[:-4] for f in os.listdir(a) if f.endswith('.txt'))
    suma = [0, 0, 0, 0]
    for n in pruebas:
        ruta = next((r for r in ('%s/%s/traza.txt' % (b, n), '%s/%s.txt' % (b, n)) if os.path.exists(r)), None)
        if ruta is None:
            continue
        ps2 = leer('%s/%s.txt' % (a, n))
        # la traza del port sigue unas actualizaciones tras el final de la grabación
        fin = max([t for t, _ in ps2], default=0) + 2
        r = comparar(ps2, [x for x in leer(ruta) if x[0] <= fin])
        suma = [x + len(y) for x, y in zip(suma, r)]
        tarde = sum(1 for x, y in r[0] if x[0] != y[0])
        print('%s  iguales %d (%d a 1 o 2)  variante %d  falta %d  sobra %d' % (n, len(r[0]), tarde, *map(len, r[1:])))
        for nombre, l in (('variante', ['%s -> %x' % (texto(*x), y[1][2]) for x, y in r[1]]),
                          ('falta', [texto(*x) for x in r[2]]), ('sobra', [texto(*x) for x in r[3]])):
            if l:
                print('    %-8s %s' % (nombre, ', '.join(l)))
    print('TOTAL  iguales %d  variante %d  falta %d  sobra %d' % tuple(suma))


if __name__ == '__main__':
    main()
