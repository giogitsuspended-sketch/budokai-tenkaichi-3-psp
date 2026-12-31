# Recursos de sonido sintéticos para probar el mezclador en PPSSPP (sin datos del juego).
import math, struct, subprocess, sys
sys.path.insert(0, '/tmp/herr')
out = sys.argv[1]
# ---- música: chirrido estéreo 3 s a 44100 Hz, ADX de ffmpeg con cabecera v3 con bucle (1.0 s .. 2.5 s)
sr = 44100; n = 3 * sr
pcm = bytearray(); ph = 0.0
for i in range(n):
    t = i / sr
    f = 200 + 1000 * t / 3
    ph += 2 * math.pi * f / sr
    l = 0.8 * math.sin(ph); r = 0.8 * math.sin(ph * 1.5)
    pcm += struct.pack('<hh', int(l * 32000), int(r * 32000))
open('/tmp/sint/bgm.raw', 'wb').write(pcm)
subprocess.run(['ffmpeg', '-v', 'error', '-y', '-f', 's16le', '-ar', str(sr), '-ac', '2', '-i', '/tmp/sint/bgm.raw',
                '-c:a', 'adpcm_adx', '-f', 'adx', '/tmp/sint/bgm_ff.adx'], check=True)
ff = open('/tmp/sint/bgm_ff.adx', 'rb').read()
cuerpo = ff[0x24:]
datos = 0x200
h = bytearray(datos)
h[0:4] = bytes([0x80, 0, (datos - 4) >> 8, (datos - 4) & 0xFF])
h[4:0x14] = ff[4:0x14]
h[0x12] = 3; h[0x13] = 0
ini, fin = sr, int(2.5 * sr)
def blk(s): return datos + (s // 32) * 36
struct.pack_into('>IIIII', h, 0x18, 1, ini, blk(ini), fin, blk(fin))
h[datos - 6:datos] = b'(c)CRI'
open(out + '/bgm_000.adx', 'wb').write(bytes(h) + cuerpo)
# ---- banco: tres pitidos PS-ADPCM a 22050 Hz (mover / aceptar / volver)
F = [(0, 0), (60, 0), (115, -52), (98, -55), (122, -60)]
def dec(s1, s2, f, sh, d):
    return ((d * 4096) >> sh) + int((s1 * F[f][0] + s2 * F[f][1]) / 64)
def enc_frame(x, s1, s2, flags):
    best = None
    for f in range(5):
        for sh in range(13):
            a1, a2, err, nib = s1, s2, 0, []
            for v in x:
                pred = int((a1 * F[f][0] + a2 * F[f][1]) / 64)
                d = max(-8, min(7, round((v - pred) * (1 << sh) / 4096)))
                m = dec(a1, a2, f, sh, d)
                err += (m - v) ** 2; a2, a1 = a1, m; nib.append(d & 0xF)
            if best is None or err < best[0]:
                best = (err, f, sh, nib, a1, a2)
    _, f, sh, nib, a1, a2 = best
    return bytes([(f << 4) | sh, flags]) + bytes(nib[2*i] | (nib[2*i+1] << 4) for i in range(14)), a1, a2
def vag(freq, dur, sr2=22050):
    m = [int(24000 * math.sin(2 * math.pi * freq * i / sr2)) for i in range(int(dur * sr2))]
    m += [0] * ((-len(m)) % 28)
    b = bytearray(16); s1 = s2 = 0; nf = len(m) // 28
    for k in range(nf):
        e, s1, s2 = enc_frame(m[28*k:28*k+28], s1, s2, 1 if k == nf - 1 else 0)
        b += e
    return bytes(b)
muestras = [vag(1000, 0.1), vag(1500, 0.15), vag(500, 0.1)]
cuerpo = b''; ofs = []
for s in muestras:
    ofs.append(len(cuerpo)); cuerpo += s
body_ofs = 0x40
hd = bytearray(0x40)
hd[0:8] = b'IECSsreV'; hd[0x10:0x18] = b'IECSdaeH'
vagi_ofs = 0x40
struct.pack_into('<I', hd, 0x30, vagi_ofs)
n = len(muestras)
vagi = bytearray(b'IECSigaV') + struct.pack('<II', 0x10 + 4 * n + 8 * n, n - 1)
for i in range(n):
    vagi += struct.pack('<I', 0x10 + 4 * n + 8 * i)
for i in range(n):
    vagi += struct.pack('<IHBB', ofs[i], 22050, 0, 0xFF)
hd += vagi
hd_ofs = body_ofs + len(cuerpo)
seq_ofs = hd_ofs + len(hd)
end_ofs = seq_ofs + 16
f = bytearray(struct.pack('<IIIII', 0, body_ofs, hd_ofs, seq_ofs, end_ofs)).ljust(body_ofs, b'\0')
f += cuerpo + hd + bytes(16)
open(out + '/snd_14b.bin', 'wb').write(f)
print('bgm', len(cuerpo), 'banco', len(f))
