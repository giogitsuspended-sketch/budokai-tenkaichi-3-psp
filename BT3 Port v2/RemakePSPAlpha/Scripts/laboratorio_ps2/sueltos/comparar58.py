#!/usr/bin/env python3
"""comparar.py PRUEBAS.py CARPETA_PS2 [ranuras...]: pasa los guiones del laboratorio al port (PPSSPP) y compara trazas."""
import sys, os, runpy, subprocess, shutil, math, concurrent.futures as cf
B = dict(X=1, O=2, T=4, S=8, L2=0x10, R1=0x20, R2=0x40, L1=0x80, R3=0x100, R1x2=0x30, R2x2=0x50)
D = dict(up=(0, -100), dn=(0, 100), lf=(-100, 0), rt=(100, 0))
AQUI = os.path.dirname(os.path.abspath(__file__)); REPO = os.path.dirname(os.path.dirname(AQUI))
ASSETS = os.environ.get('MADRE', '/tmp/pp58') + '/assets'
EBOOT = os.environ.get('PORT_EBOOT', REPO + '/Logic/target/mipsel-sony-psp/release/EBOOT.PBP')
PPSSPP = '/root/src/ppsspp/build-h/PPSSPPHeadless'
SALIDA = os.environ.get('LAB_SALIDA', '/tmp/lab/port')
CAM = (140, -40)   # rumbo de la camara de cada lado en el savestate base
def ps2(f):
    r = {}
    for l in open(f):
        if l[0] == '#': continue
        w = l.split(); t, i = int(w[0]), int(w[1])
        r[t, i] = dict(act=int(w[2], 16), anim=int(w[3], 16), fr=float(w[4]), lar=float(w[5]), pos=[float(x) for x in w[6:9]],
            yaw=float(w[9]), pitch=float(w[10]), v=float(w[11]), vy=float(w[12]), hp=int(w[16]), ki=int(w[17]), nom='',
            e='e' in w[21].split(',') if len(w) > 21 else None, fijado='5' in w[21].split(',') if len(w) > 21 else True)
    return r
def port(f):
    r = {}
    for l in open(f, encoding='utf-8', errors='replace'):
        if l[0] == '#': continue
        w = l.split()
        if len(w) < 14: continue
        t, i = int(w[0]), int(w[1]); y = 180 - int(w[9]) / 10
        r[t, i] = dict(act=int(w[2]), anim=int(w[3]), fr=int(w[4]) / 10, lar=int(w[5]), pos=[int(w[6]) / 100, -int(w[7]) / 100, -int(w[8]) / 100],
            yaw=(y + 180) % 360 - 180, pitch=0, v=int(w[10]) / 100, vy=-int(w[11]) / 100, hp=int(w[12]), ki=int(w[13]), nom=' '.join(w[14:]))
    return r
def variantes(ref, i):
    """La variante con la que empieza cada tambaleo en la PS2 (el juego no las reinicia entre combates)."""
    v = [None] * 3
    for t in sorted(k[0] for k in ref if k[1] == i):
        a = ref[t, i]['anim']
        for g, de, n in ((0, 0x9E, 4), (0, 0xA2, 4), (1, 0xA6, 4), (1, 0xAA, 4), (2, 0xB5, 2)):
            if v[g] is None and de <= a < de + n: v[g] = a - de
    return [x or 0 for x in v]
def cuadro_inicial(f):
    """El contador de cuadros del juego al empezar (`# f`), si la grabación lo trae."""
    for l in open(f):
        if l.startswith('# f '): return int(l.split()[2])
        if l[0] != '#': return None
def esperas(ref):
    """Lo que dura cada bucle 0x178 / 0x190 del lado 0 (en la PS2, lo que tarda el disco en traer la forma)."""
    e = []; ant = 0
    for t in sorted(k[0] for k in ref if k[1] == 0):
        a = ref[t, 0]['anim']
        if a in (0x178, 0x190):
            if a == ant: e[-1] += 1
            else: e.append(1)
        ant = a
    return (e + [0, 0])[:2]
def correr(t, ref, nom, n):
    d = SALIDA + '/' + os.path.basename(sys.argv[2]) + '/' + nom; shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
    os.symlink(ASSETS, d + '/assets'); shutil.copy(EBOOT, d + '/EBOOT.PBP')
    p1, p2 = t.get('port', ('0', '1'))
    open(d + '/pruebas.txt', 'w').write('[a]\np1 = %s\np2 = %s\nmodo = %s\nready = no\ndebug = no\nmapa = %s\nauto = si\n' % (p1, p2, t.get('modo', 'agresivo' if t.get('p1') else 'pasivo'), t.get('mapa', 0)) + t.get('extra', ''))
    # objetos Z puestos con obj66.py (BtlMember +0x0C niveles y +0x28 habilidades, contados desde el medidor +0x40)
    ob = {0: [], 1: []}
    for i, off, v in t.get('gauge', []):
        if -0x18 <= off < -8: ob[i] += ['%x' % (n + 32 * ((off + 0x18) // 4)) for n in range(32) if (v & 0xFFFFFFFF) >> n & 1]
        elif -0x34 <= off < -0x18: ob[i].append('n%d=%d' % ((off + 0x34) // 4, v))
    with open(d + '/pruebas.txt', 'a') as f:
        for i in (0, 1):
            if ob[i]: f.write('\nobjetos%d = %s\n' % (i + 1, ','.join(ob[i]) + ','))
    L = []
    for i in (0, 1):
        # la primera línea lleva la distancia pedida y la segunda el sitio de verdad (separados, y en el suelo)
        q = ref[0, i]; q1 = ref.get((1, i), q); y = 180 - q['yaw']
        if q['act'] == q1['act'] == 0xB and q1['v'] == 0: q = dict(q, pos=q1['pos'])
        L.append('P %d %d %d %d %d' % (i, q['pos'][0] * 100, -q['pos'][1] * 100, -q['pos'][2] * 100, y * 10))
        if q['e'] is not None: L.append('E %d %d' % (i, q['e']))
        if not q['fijado']: L.append('F %d 0' % i)
        L.append('S %d %d %d %d' % (i, *variantes(ref, i)))
        # el lado de la cámara: en base_lejos la del lado 0 empieza en el negativo del port (capturas t63v/02)
        lc = t.get('lado_cam', (-1, 0) if t.get('base', 'base_lejos.p2s') == 'base_lejos.p2s' else (1, 0) if 'vegeta_frieza' in t.get('base', '') else (0, 0))
        L.append('C %d %d %d' % (i, (180 - t.get('cam', CAM)[i]) * 10, lc[i]))
    for i, off, v in t.get('gauge', []):
        if off == 0x1C and v >= 30000: L.append('M %d' % i)
        if off == 0: L.append('V %d %d' % (i, v))
        if off == 0xC: L.append('G %d %d' % (i, v))
        if off == 0x14: L.append('B %d %d' % (i, v))
    for i, a, v in t.get('param', []): L.append('Q %d %d %d' % (i, (a - 0x10) // 4 + 1, v))
    for c, lado in (('J', 'p0'), ('K', 'p1')):
        for de, a, k in t.get(lado) or []:
            b = x = y = 0
            for w in k.split('+'):
                if w in B: b |= B[w]
                elif w: x += D[w][0]; y += D[w][1]
            L.append('%s %d %d %d %d %d' % (c, de, a, b, x, y))
    if os.environ.get('SEMILLA'): L.append('A ' + os.environ['SEMILLA'])
    c = cuadro_inicial(sys.argv[2] + '/' + nom + '.txt')
    if c is not None: L.append('T %d' % c)
    if any(esperas(ref)): L.append('W %d %d' % tuple(esperas(ref)))
    L.append('N %d' % n)
    open(d + '/guion.txt', 'w').write('\n'.join(L) + '\n')
    subprocess.run([PPSSPP, *t.get('fotos', []), d + '/EBOOT.PBP', '--timeout-emulated=%d' % (13 + n // 30 + t.get('seg', 0))],
        cwd=d, stdout=open(d + '/run.log', 'w'), stderr=subprocess.STDOUT, timeout=900)
    return port(d + '/traza.txt')
def eventos(r, i, n):
    e = []; ant = None
    for t in range(n):
        q = r.get((t, i))
        if q is None: break
        k = q['anim']
        if k != ant: e.append((t, q)); ant = k
        elif t and q['hp'] != r[t - 1, i]['hp']: e.append((t, q))
    return e
def mostrar(nom, a, b, n):
    print('=' * 10, nom)
    for i in (0, 1):
        ea, eb = eventos(a, i, n), eventos(b, i, n)
        print('  --', 'jugador' if i == 0 else 'rival')
        for k in range(max(len(ea), len(eb))):
            def L(e, k, o):
                if k >= len(e): return '-'
                t, q = e[k]
                return 't%3d %#5x/%#5x L%-3d (%7.1f,%7.1f,%7.1f) y%6.1f v%5.2f vy%6.2f hp%d' % (t, q['act'], q['anim'], q['lar'], *q['pos'], q['yaw'], q['v'], q['vy'], q['hp'])
            print('   PS2 %-84s | PSP %-84s %s' % (L(ea, k, 0), L(eb, k, 1), eb[k][1]['nom'][:16] if k < len(eb) else ''))
if __name__ == '__main__':
    pr = runpy.run_path(sys.argv[1])['PRUEBAS']; car = sys.argv[2]; sel = sys.argv[3:]
    n = int(os.environ.get("NC", "400"))
    todo = [(k, t) for k, t in enumerate(pr) if not sel or '%02d' % (k + 2) in sel]
    refs = {k: ps2('%s/%02d.txt' % (car, k + 2)) for k, _ in todo}
    with cf.ThreadPoolExecutor(2) as ex:
        fut = {k: ex.submit(correr, t, refs[k], '%02d' % (k + 2), t.get('cmp', n)) for k, t in todo}
        for k, t in todo: mostrar('%02d %s' % (k + 2, t['n']), refs[k], fut[k].result(), t.get('cmp', n))
