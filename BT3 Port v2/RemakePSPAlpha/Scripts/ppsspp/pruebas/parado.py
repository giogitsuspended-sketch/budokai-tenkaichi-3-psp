"""parado.py ps2|port TRAZA [LADO]: reparto del tiempo del rival (lado 1) por acciones y rachas de reposo sin cargar.
PS2: csv de lab.py (accion y anim en hex). Port: traza.txt (en decimal). Una actualizacion = 1/30 s."""
import sys

def leer(tipo, f, lado):
    r = []
    for l in open(f, encoding='utf-8', errors='replace'):
        if l[0] == '#': continue
        w = l.split()
        if len(w) < 14 or int(w[1]) != lado: continue
        b = 16 if tipo == 'ps2' else 10
        pos = tuple(float(x) / (1 if tipo == 'ps2' else 100) for x in w[6:9])   # unidades del juego (el port, x100)
        r.append((int(w[0]), int(w[2], b), int(w[3], b), pos))
    r.sort()
    return r

def rango(*p):
    s = set()
    for x in p:
        if isinstance(x, tuple): s |= set(range(x[0], x[1] + 1))
        else: s.add(x)
    return s

# Por animacion (el port apunta la accion del rival siempre como 0xB): carga 0x34..0x36 (la 0x37 es el primer golpe
# del combo: 0x37..0x3B al empezar, en las dos maquinas), reposo 0 / 1 / 0x26.
CLASES = [
    ('carga', rango((0x34, 0x36))),
    ('reposo', rango(0, 1, 0x26)),
    ('dash', rango((0xC, 0xE), 0x15, (0x18, 0x1A), (0x23, 0x25), 0x2D)),
    ('golpes', rango((0x37, 0x70), (0x93, 0x95), 0x19B, 0xDE, 0xF7, 0xF8, (0x173, 0x176))),
    ('kiblast', rango((0x71, 0x92))),
    ('guardia', rango((0xEC, 0xFD))),
    ('recibe', rango((0x9E, 0xEB))),
    ('moverse', rango((2, 0xB), (0x1B, 0x22), (0x27, 0x33))),
]

def clase(act, anim):
    for n, s in CLASES:
        if anim in s: return n
    return 'otros'

def analizar(tipo, f, lado=1, n=1800):
    r = [x for x in leer(tipo, f, lado) if x[0] < n]
    c = {}
    rachas = []; ini = None; ot = {}
    fijo = []; fi = None; ant = None
    for t, act, anim, pos in r:
        k = clase(act, anim)
        quieto_sitio = ant is not None and max(abs(pos[i] - ant[i]) for i in range(3)) < 0.05 and k != 'carga'
        if quieto_sitio and fi is None: fi = (t - 1, anim)
        if not quieto_sitio and fi is not None: fijo.append((fi[0], t - fi[0], fi[1])); fi = None
        ant = pos
        c[k] = c.get(k, 0) + 1
        if k == 'otros': ot[anim] = ot.get(anim, 0) + 1
        quieto = k == 'reposo'
        if quieto and ini is None: ini = t
        if not quieto and ini is not None: rachas.append((ini, t - ini)); ini = None
    if ini is not None: rachas.append((ini, r[-1][0] + 1 - ini))
    if fi is not None: fijo.append((fi[0], r[-1][0] + 1 - fi[0], fi[1]))
    fijo = [x for x in fijo if x[1] > 60]
    tot = max(len(r), 1)
    pc = {k: 100.0 * v / tot for k, v in c.items()}
    largas = [x for x in rachas if x[1] > 60]
    return dict(n=len(r), pc=pc, max_racha=max([x[1] for x in rachas] or [0]), largas=largas, fijo=fijo, otros=sorted(ot.items(), key=lambda x: -x[1])[:3])

ORDEN = ['carga', 'reposo', 'dash', 'golpes', 'kiblast', 'guardia', 'moverse', 'recibe', 'otros']

def linea(nom, a):
    return '%-34s n%5d ' % (nom, a['n']) + ' '.join('%s %4.1f' % (k, a['pc'].get(k, 0)) for k in ORDEN) + \
        ' | racha max %.1f s, >2 s: %d %s' % (a['max_racha'] / 30, len(a['largas']),
                                            ' '.join('t%d+%d' % x for x in a['largas'][:6])) + ' | sin moverse >2 s sin cargar: %d %s' % (len(a['fijo']), ' '.join('t%d+%d(anim %#x)' % x for x in a['fijo'][:4])) + '  otros: ' + ' '.join('%#x:%d' % x for x in a['otros'])

if __name__ == '__main__':
    a = analizar(sys.argv[1], sys.argv[2], int(sys.argv[3]) if len(sys.argv) > 3 else 1)
    print(linea(sys.argv[2], a))
