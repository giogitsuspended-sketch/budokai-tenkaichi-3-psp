#!/usr/bin/env python3
"""Laboratorio PS2: hace savestates de BT3 (PCSX2) con entradas guionizadas y registro por actualizacion.
lab.py prep PRUEBAS.py   -> escribe en los huecos 2..9 (nunca el 1);  lab.py leer N [N..] [-pPASO]  -> traza por pantalla
lab.py csv CARPETA N [N..] -> trazas para comparar.py. Variables: SSTATES (carpeta de savestates), BASE_P2S (combate de
partida). Los savestates llevan datos del juego: no se comparten. Ver LEEME.md"""
import zipfile, struct, sys, subprocess, os, math, runpy, io
# carpeta de savestates de PCSX2 (variable SSTATES)
D = os.path.join(os.environ.get('SSTATES', os.path.expanduser('~/mnt/PCSX2/sstates')), 'SLUS-21678 (428113C2).%s.p2s')
AQ = os.path.dirname(os.path.abspath(__file__))
LOG, SCR, COD = 0x1C00000, 0x9A000, 0x98000
REG = 0x208
# botones de cara con BTLB_ANY_FACE (0x100000, btl_input.h:62), que el mando real pone con cualquiera de los cuatro
# y lee el machaque (BtlInput_IsPressed(chr, 0x100000)); sin él las pruebas de machacar no machacaban
BOT = dict(O=0x08100001, X=0x10100002, T=0x20100004, S=0x40100008, L2=0x200, R1=0x800, R2=0x1000, L1=0x4000,
           R1x2=0x200800, R2x2=0x401000, R3=0x2000)
DIR = dict(up=(0, -1.0), dn=(0, 1.0), lf=(-1.0, 0), rt=(1.0, 0))
def entradas(p):
    """bytes de cada fichero del zip (los del .p2s van en zstd, tipo 93)"""
    zf = zipfile.ZipFile(p); out = []
    for i in zf.infolist():
        f = zf.fp; f.seek(i.header_offset); h = f.read(30)
        nl, el = struct.unpack('<HH', h[26:30]); f.seek(i.header_offset + 30 + nl + el); d = f.read(i.compress_size)
        if i.compress_type == 93:
            try:   # Python 3.14+ trae zstd; si no, el programa zstd
                from compression import zstd; d = zstd.decompress(d)
            except ImportError:
                d = subprocess.run(['zstd', '-d', '-c'], input=d, capture_output=True).stdout
        elif i.compress_type == 8:
            import zlib; d = zlib.decompress(d, -15)
        assert len(d) == i.file_size, i.filename
        out.append((i.filename, d))
    return out
def ram(p): return dict(entradas(p))['eeMemory.bin']
U = lambda m, a: struct.unpack_from('<I', m, a & 0x1FFFFFF)[0]
S = lambda m, a: struct.unpack_from('<i', m, a & 0x1FFFFFF)[0]
F = lambda m, a: struct.unpack_from('<f', m, a & 0x1FFFFFF)[0]
def base_chr(m): return U(m, U(m, 0x2FEB14) + 4)
def compilar(g):
    r = b''; e = []
    for de, a, t in g:
        b = 0; x = y = 0.0
        for k in t.split('+') if t else []:
            if k in BOT: b |= BOT[k]
            else: x += DIR[k][0]; y += DIR[k][1]
        e.append(struct.pack('<HHIff', de, a, b, x, y))
    assert len(e) <= 64
    return e
def prep(fich):
    pr = runpy.run_path(fich)['PRUEBAS']
    stub = open(AQ + '/stub.bin', 'rb').read()
    cache = {}
    for n, t in enumerate(pr):
        slot = '%02d' % (2 + n)
        b = t.get('base', os.environ.get('BASE_P2S', AQ + '/base_lejos.p2s'))
        if b not in cache: cache[b] = entradas(b if '/' in b else AQ + '/' + b)
        ent = cache[b]; m = bytearray(dict(ent)['eeMemory.bin'])
        sitio = struct.pack('<I', 0x0C000000 | (0x1C2A28 >> 2))
        k = 0; ns = 0
        while True:
            k = m.find(sitio, k)
            if k < 0: break
            if k % 4 == 0: m[k:k + 4] = struct.pack('<I', 0x0C000000 | (COD >> 2)); ns += 1
            k += 4
        assert ns == 1, ns
        m[COD:COD + len(stub)] = stub
        g0, g1 = t.get('p0'), t.get('p1', [])
        e0, e1 = compilar(g0 or []), compilar(g1 or [])
        cab = struct.pack('<8i', g0 is not None, g1 is not None, len(e0), len(e1), t.get('max', 400), 0, 0, 0)
        m[SCR:SCR + 0x1000] = bytes(0x1000)
        m[SCR:SCR + 32] = cab
        for i, e in enumerate((e0, e1)):
            m[SCR + 32 + i * 64 * 16:SCR + 32 + i * 64 * 16 + 16 * len(e)] = b''.join(e)
        m[LOG:LOG + 16] = bytes(16)
        nom = t['n'].encode()[:60]; m[SCR + 0x900:SCR + 0x900 + 64] = nom.ljust(64, b'\0')
        c = base_chr(m)
        if 'dist' in t:
            p0 = [F(m, c + 0x10 + 4 * i) for i in range(3)]; p1 = [F(m, c + 0x1610 + 4 * i) for i in range(3)]
            d = [p0[i] - p1[i] for i in range(3)]
            if 'rumbo' in t: r = math.radians(t['rumbo']); d = [-math.sin(r), d[1], -math.cos(r)]
            l = math.hypot(d[0], d[2]); s = t['dist'] / l
            q = [p1[0] + d[0] * s, p0[1] if t['dist'] > 30 else p1[1], p1[2] + d[2] * s]
            if 'alto' in t: q[1] -= t['alto']
            viejo = bytes(m[(c + 0x10) & 0x1FFFFFF:((c + 0x10) & 0x1FFFFFF) + 12]); k = 0; nc = 0
            while True:
                k = m.find(viejo, k)
                if k < 0: break
                m[k:k + 12] = struct.pack('<3f', *q); nc += 1; k += 12
            print('  copias de la pos', nc)
        params = []
        for i, a, v in t.get('param', []):   # BtlParam del personaje: se busca por sus flags (+0x10..+0x1B)
            pat = bytes.fromhex(('00002400fff85f0c11731840', '00010400fff9711811131840')[i])
            q = m.find(pat); assert q >= 0 and m.find(pat, q + 1) < 0, 'parametro'
            params.append((q - 0x10 + a, v))
        for q, v in params: struct.pack_into('<I', m, q, v)
        for i, a, fmt, v in t.get('poke', []):
            struct.pack_into('<' + fmt, m, (c + i * 0x1600 + a) & 0x1FFFFFF, v)
        for i, a, v in t.get('gauge', []):   # a = desplazamiento en BtlMemberGauge
            cc = c + i * 0x1600; struct.pack_into('<i', m, (cc + 0x9A4 + S(m, cc + 0x994) * 0xA4 + 0x40 + a) & 0x1FFFFFF, v)
        tmp = D % slot + '.tmp'
        with zipfile.ZipFile(tmp, 'w', zipfile.ZIP_DEFLATED, compresslevel=1) as z:
            for nn, dd in ent: z.writestr(nn, bytes(m) if nn == 'eeMemory.bin' else dd)
        os.replace(tmp, D % slot)
        print(slot, t['n'], os.path.getsize(D % slot))
def sonidos(m, t):
    """Los sonidos pedidos en la actualizacion t (los apunta el stub en la siguiente) y el contador de cuadros del juego:
    ([(dueno, clase, id)...], cuadro)"""
    mx = S(m, SCR + 16); o = LOG + 16 + mx * 2 * REG + (t + 1) * 64
    n = min(max(S(m, o), 0), 4); r = []
    for k in range(n):
        d, c = struct.unpack_from('<bB', m, o + 4 + k * 8); r.append((d, c, S(m, o + 8 + k * 8)))
    return r, U(m, LOG + 16 + mx * 2 * REG + t * 64 + 36)
def cuadro(m, t, i):
    o = LOG + 16 + (t * 2 + i) * REG; r = m[o:o + REG]
    f = lambda a: struct.unpack_from('<f', r, a)[0]; s = lambda a: struct.unpack_from('<i', r, a)[0]
    c10 = lambda a: a - 0x10
    fl = r[0x100:0x158]
    held = fl[1:41]; pul = fl[41:81]
    fs = {k for k in range(0x140) if (held[k >> 3] | pul[k >> 3]) >> (k & 7) & 1}
    g = 0x158 + 0x40
    return dict(pos=[f(0), f(4), f(8)], pitch=math.degrees(f(0x90)), yaw=math.degrees(f(0x94)), v=f(0x98), vy=f(0x9C),
                imp=[f(0x70), f(0x74), f(0x78)], act=s(0xC0 + 8), anim=s(0xC0 + 0x34), fl=fs, hp=s(g), ki=s(g + 12),
                blast=s(g + 0x14), mp=s(g + 0x1C), fr=f(0x1FC), largo=f(0x200), bot=s(0x204) & 0xFFFFFFFF)
def leer(slot, paso=0):
    m = ram(D % slot); n = S(m, LOG); mx = S(m, SCR + 16)
    print('==', slot, m[SCR + 0x900:SCR + 0x940].rstrip(b'\0').decode(), 'actualizaciones', n)
    ant = None
    for t in range(min(n, mx)):
        a, b = cuadro(m, t, 0), cuadro(m, t, 1)
        cl = (a['act'], a['anim'], b['act'], b['anim'], a['hp'], b['hp'])
        if cl != ant or (paso and t % paso == 0):
            d = [b['pos'][k] - a['pos'][k] for k in range(3)]
            L = lambda q: '%#5x/%#5x f%5.1f/%-4.0f (%7.1f,%7.1f,%7.1f) y%6.1f p%5.1f v%5.2f vy%6.2f hp%d ki%d' % (
                q['act'], q['anim'], q['fr'], q['largo'], *q['pos'], q['yaw'], q['pitch'], q['v'], q['vy'], q['hp'], q['ki'])
            print('t%3d A %s | B %s | d%6.1f %s' % (t, L(a), L(b), math.sqrt(sum(x * x for x in d)), 'C' if 0x13 in a['fl'] else ''))
        ant = cl
def csv(slot, dst):
    m = ram(D % slot); n = min(S(m, LOG), S(m, SCR + 16)); nom = m[SCR + 0x900:SCR + 0x940].rstrip(b'\0').decode()
    with open(dst, 'w') as f:
        f.write('# ' + nom + '\n# f %d\n' % sonidos(m, 0)[1])
        for t in range(n):
            for i in (0, 1):
                q = cuadro(m, t, i)
                f.write('%d %d %x %x %.1f %.0f %.2f %.2f %.2f %.1f %.1f %.2f %.2f %.2f %.2f %.2f %d %d %d %d %x %s\n' % (
                    t, i, q['act'], q['anim'], q['fr'], q['largo'], *q['pos'], q['yaw'], q['pitch'], q['v'], q['vy'],
                    *q['imp'], q['hp'], q['ki'], q['blast'], q['mp'], q['bot'], ','.join('%x' % k for k in sorted(q['fl']))))
            if t < n - 1:
                s = sonidos(m, t)[0]
                if s: f.write('# s %d %s\n' % (t, ' '.join('%d %d %d' % x for x in s)))
if __name__ == '__main__':
    if sys.argv[1] == 'csv':
        for a in sys.argv[3:]: csv(a, os.path.join(sys.argv[2], a + '.txt'))
        sys.exit()
    if sys.argv[1] == 'prep': prep(sys.argv[2])
    else:
        p = 0
        for a in sys.argv[2:]:
            if a.startswith('-p'): p = int(a[2:])
        for a in sys.argv[2:]:
            if not a.startswith('-'): leer(a, p)
