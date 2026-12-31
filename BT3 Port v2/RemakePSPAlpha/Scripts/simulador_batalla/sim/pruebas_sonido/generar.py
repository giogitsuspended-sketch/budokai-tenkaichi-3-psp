# Genera los vectores de prueba sintéticos (tonos, sin datos del juego) para las pruebas de Logic/src/sonido.
import math, struct, subprocess, sys, os
out = sys.argv[1]
os.makedirs(out, exist_ok=True)
# --- ADX: tono estéreo 0.25 s a 44100 Hz (barrido + ruido determinista), codificado y decodificado por ffmpeg
sr = 44100; n = sr // 4
pcm = bytearray()
x = 12345
for i in range(n):
    t = i / sr
    x = (x * 1103515245 + 12345) & 0x7fffffff
    l = 0.6 * math.sin(2 * math.pi * (220 + 880 * t) * t) + 0.05 * ((x >> 8) / (1 << 23) - 0.5)
    r = 0.5 * math.sin(2 * math.pi * 330 * t) * math.cos(2 * math.pi * 3 * t)
    pcm += struct.pack('<hh', int(max(-1, min(1, l)) * 32000), int(max(-1, min(1, r)) * 32000))
open('/tmp/tono.raw', 'wb').write(pcm)
subprocess.run(['ffmpeg', '-v', 'error', '-y', '-f', 's16le', '-ar', str(sr), '-ac', '2', '-i', '/tmp/tono.raw',
                '-c:a', 'adpcm_adx', os.path.join(out, 'tono.adx')], check=True)
subprocess.run(['ffmpeg', '-v', 'error', '-y', '-i', os.path.join(out, 'tono.adx'), '-f', 's16le',
                os.path.join(out, 'tono_adx.raw')], check=True)
# --- VAG: codificador PS-ADPCM sencillo (busca filtro y desplazamiento por marco), mono 0.5 s a 22050 Hz
F = [(0, 0), (60, 0), (115, -52), (98, -55), (122, -60)]
def dec(s1, s2, f, sh, d):
    m = ((d * 4096) >> sh) + int((s1 * F[f][0] + s2 * F[f][1]) / 64)  # división de C (hacia cero)
    return m
def enc_frame(x, s1, s2, flags):
    best = None
    for f in range(5):
        for sh in range(13):
            a1, a2, err, nib = s1, s2, 0, []
            for v in x:
                pred = int((a1 * F[f][0] + a2 * F[f][1]) / 64)
                d = round((v - pred) * (1 << sh) / 4096)
                d = max(-8, min(7, d))
                m = dec(a1, a2, f, sh, d)
                err += (m - v) ** 2
                a2, a1 = a1, m
                nib.append(d & 0xF)
            if best is None or err < best[0]:
                best = (err, f, sh, nib, a1, a2)
    _, f, sh, nib, a1, a2 = best
    b = bytes([(f << 4) | sh, flags]) + bytes(nib[2 * i] | (nib[2 * i + 1] << 4) for i in range(14))
    return b, a1, a2
sr2 = 22050; n2 = sr2 // 2
mono = [int(30000 * math.sin(2 * math.pi * 440 * i / sr2) * math.exp(-3 * i / sr2)) for i in range(n2)]
mono += [0] * ((-len(mono)) % 28)
body = bytearray(bytes(16))  # marco inicial vacío, como las VAG del juego
s1 = s2 = 0
nf = len(mono) // 28
for k in range(nf):
    flags = 1 if k == nf - 1 else (4 if k == 0 else 0)
    b, s1, s2 = enc_frame(mono[28 * k:28 * k + 28], s1, s2, flags)
    body += b
open(os.path.join(out, 'tono.vagbody'), 'wb').write(body)
hdr = b'VAGp' + struct.pack('>IIII', 0x20, 0, len(body), sr2) + bytes(12) + b'tono'.ljust(16, b'\0')
open('/tmp/tono.vag', 'wb').write(hdr + body)
subprocess.run(['ffmpeg', '-v', 'error', '-y', '-i', '/tmp/tono.vag', '-f', 's16le',
                os.path.join(out, 'tono_vag.raw')], check=True)
print('ok', len(body), os.path.getsize(os.path.join(out, 'tono_vag.raw')))
