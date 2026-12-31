#!/usr/bin/env python3
"""Exporta las escenas en 3D del menú: los tres dragones de los deseos (ShenScene, src/battle/view_b_d.c) y el visor de personajes
de la enciclopedia (ChrView, src/battle/view_a_d.c).

    python3 exportar_escenas3d.py <PZS3US1.AFS original> <carpeta de datos> [--extraccion RemakePSPAlpha/Scripts/extraccion]

La carpeta de datos es la que tiene characters/ y menu/. Escribe en menu/escenas3d/:
- fondo0.bin, fondo1.bin, fondo2.bin (escenarios 0x194 + dragón) y fondo3.bin (0x197, el del visor): "BT3F".
- dragon0.bin..dragon2.bin (modelos 0xD3C, 0xD3D, 0xD45), bolas0.bin (0xD46, los dragones 0 y 1) y bolas1.bin (0xD47, el 2): BT3M,
  de export_psp_model.py. Con <nombre>_sombra.bin al lado: BT3S, la rampa del cel shading (export_psp_sombra.py).
- dragon<n>_mov.bin y bolas<n>_mov.bin: "BT3P" con las animaciones del modelo 0 y 1 (miembros 0x1C y 0x1D del archivo) y, en los
  dragones, sus dos cámaras (miembros 0x24 y 0x25).
- pose<personaje>.bin: la animación 7 del modelo, que es con la que ChrView enseña a cada uno.

"BT3F" (little endian): "BT3F", u32 versión 1, u32 texturas, u32 lotes; textura, 16 bytes: u16 ancho, u16 alto, u8 bits (4, 8), u8 en bloques
(swizzle), u16 colores, u32 píxeles, u32 paleta; lote, 20 bytes: u8 capa, u8 textura, u16 0, u32 vértices, u32 desplazamiento, f32 du, f32 dv (lo
que se mueve la textura en cada actualización de 30 Hz: las nubes).
Los vértices son los de export_psp_cielo.py y export_psp_mapa.py (u, v, color, x, y, z), en listas de triángulos. Capas, en el orden en
que se dibujan: 0 cúpula, 1 nubes, 2 lo lejano, 3 franja del cielo, 4 escenario, 5 a 7 mezcladas.
"BT3P": "BT3P", u32 cuántos, y por cada uno u32 desplazamiento, u32 bytes.

Los datos salen del disco del usuario: no se comparten.
"""
import argparse, math, os, struct, subprocess, sys, tempfile

DRAGONES = [0xD3C, 0xD3D, 0xD45]
BOLAS = [0xD46, 0xD47]
FONDOS = [0x194, 0x195, 0x196, 0x197]
a16 = lambda b: b + b"\0" * (-len(b) % 16)


def en_bloques(px, fila, alto):
    s = bytearray(len(px)); o = 0
    for by in range(0, alto, 8):
        for bx in range(0, fila, 16):
            for y in range(8):
                p = (by + y) * fila + bx
                s[o:o + 16] = px[p:p + 16]; o += 16
    return bytes(s)


def partir(v):
    """El GE tira entero el triángulo que se sale de su banda de guarda o cruza el plano cercano: los de cerca del centro, por donde van las
    cámaras, en trozos. Como export_psp_mapa.py: por el punto medio del lado que más se pasa, y el límite de cada lado depende solo de él, así
    que los vecinos lo parten igual y no quedan grietas."""
    def pasa(a, b):
        m = [(a[k] + b[k]) / 2 for k in (3, 5)]
        return math.dist(a[3:], b[3:]) / max(2.0, math.hypot(*m) / 4)

    def medio(a, b):
        c = 0
        for s in (0, 8, 16, 24):
            c |= ((a[2] >> s & 255) + (b[2] >> s & 255) + 1) // 2 << s
        return ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, c, *((a[k] + b[k]) / 2 for k in (3, 4, 5)))

    pts = list(struct.iter_unpack("<2fI3f", v)); out = []
    pila = [pts[i:i + 3] for i in range(0, len(pts), 3)][::-1]
    while pila:
        t = pila.pop(); p, i = max((pasa(t[i], t[(i + 1) % 3]), i) for i in range(3))
        if p <= 1.0 or math.dist(t[i][3:], t[(i + 1) % 3][3:]) < 0.5:
            out += t
            continue
        a, b, c = t[i], t[(i + 1) % 3], t[(i + 2) % 3]; m = medio(a, b)
        pila += [[m, b, c], [a, m, c]]
    return b"".join(struct.pack("<2fI3f", *p) for p in out)


def texturas(d):
    """Las entradas de un BT3T: (ancho, alto, bits, píxeles en filas de 16 bytes o más, paleta)."""
    out, pal = [], b""
    for i in range(struct.unpack_from("<I", d, 8)[0]):
        w, h, bits, _m, nc, px, pa = struct.unpack_from("<HHBBHII", d, 16 + i * 16)
        if pa:
            pal = d[pa:pa + nc * 4]
        out.append((w, h, bits, d[px:px + max(16, w * bits // 8) * h] if px else b"", pal))
    return out


def fondo(cielo, cielo_tex, mapa, mapa_tex):
    tex, lotes, paso = [], {}, (0.0, 0.0)
    if cielo:
        tex += texturas(cielo_tex)
        for i in range(struct.unpack_from("<I", cielo, 8)[0]):
            g, t, _, n, o = struct.unpack_from("<BBHII", cielo, 16 + i * 16)
            v = cielo[o:o + n * 24]
            if g == 3:                          # EftStageScroll: UV x tamaño, y se mueve (graficos/cielo.rs, Nubes)
                tam, _, vel, ang = struct.unpack_from("<4i", cielo, struct.unpack_from("<I", cielo, 12)[0])
                ang = math.radians(max(ang, 0)); paso = (vel * 1e-5 * tam * math.cos(ang), vel * 1e-5 * tam * math.sin(ang))
                v = b"".join(struct.pack("<2f", *(c * tam for c in struct.unpack_from("<2f", v, k))) + v[k + 8:k + 24] for k in range(0, len(v), 24))
            lotes.setdefault(({0: 0, 3: 1, 1: 2, 2: 3}[g], t), []).append(v)
    base = len(tex); tex += texturas(mapa_tex)
    nt, nl = struct.unpack_from("<II", mapa, 8)
    for i in range(nl):
        g, t, _, nv, ov, ni, oi = struct.unpack_from("<BBHIIII", mapa, 32 + nt * 48 + i * 40)
        idx = struct.unpack_from("<%dH" % ni, mapa, oi)
        lotes.setdefault((g + 2, base + t), []).append(b"".join(mapa[ov + k * 24:ov + k * 24 + 24] for k in idx))
    usadas = sorted({t for _, t in lotes})
    cab = struct.pack("<4sIII", b"BT3F", 1, len(usadas), len(lotes)); datos = bytearray()
    ini = 16 + 16 * len(usadas) + 20 * len(lotes); ini += -ini % 16
    for t in usadas:
        w, h, bits, px, pal = tex[t]; fila = max(16, w * bits // 8)
        blo = h % 8 == 0 and fila * h == len(px)
        if blo:
            px = en_bloques(px, fila, h)
        op = ini + len(datos); datos += a16(px); oc = ini + len(datos); datos += a16(pal)
        cab += struct.pack("<HHBBHII", w, h, bits, blo, len(pal) // 4, op, oc)
    for (g, t), trozos in sorted(lotes.items()):
        v = b"".join(trozos)
        if g >= 4:
            v = partir(v)
        cab += struct.pack("<BBHII2f", g, usadas.index(t), 0, len(v) // 24, ini + len(datos), *(paso if g == 1 else (0.0, 0.0))); datos += a16(v)
    return cab.ljust(ini, b"\0") + bytes(datos)


def paquete(partes):
    o = 8 + 8 * len(partes); o += -o % 16; ini = o; cab = struct.pack("<4sI", b"BT3P", len(partes)); datos = b""
    for p in partes:
        cab += struct.pack("<II", o + len(datos) if p else 0, len(p)); datos += a16(p)
    return cab.ljust(ini, b"\0") + datos


def main():
    ap = argparse.ArgumentParser(); ap.add_argument("afs"); ap.add_argument("datos")
    ap.add_argument("--extraccion", default=os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../RemakePSPAlpha/Scripts/extraccion"))
    a = ap.parse_args(); x = os.path.abspath(a.extraccion); sys.path.insert(0, x)
    from afs_list import read_id, toc
    from extract_model import members
    out = os.path.join(a.datos, "menu", "escenas3d"); os.makedirs(out, exist_ok=True)
    corre = lambda *c: subprocess.run([sys.executable] + list(c), check=True, stdout=subprocess.DEVNULL)
    guarda = lambda n, b: (open(os.path.join(out, n), "wb").write(b), print("%-18s %8d" % (n, len(b))))
    with tempfile.TemporaryDirectory() as tmp:
        for k, f in enumerate(FONDOS):
            e = f - 0x171
            for s in ("cielo", "mapa"):
                corre(x + "/export_psp_%s.py" % s, a.afs, tmp, str(e))
            lee = lambda s: open("%s/e%02d_%s.bin" % (tmp, e, s), "rb").read()
            guarda("fondo%d.bin" % k, fondo(lee("cielo"), lee("cielo_tex"), lee("mapa"), lee("mapa_tex")))
        for nombre, fs in (("dragon", DRAGONES), ("bolas", BOLAS)):
            for k, f in enumerate(fs):
                corre(x + "/export_psp_model.py", a.afs, "0", tmp + "/m.bin", "--archivo", str(f), "--sin-nodos", "")
                guarda("%s%d.bin" % (nombre, k), open(tmp + "/m.bin", "rb").read())
                corre(x + "/export_psp_sombra.py", a.afs, "0", tmp + "/s.bin", "--archivo", str(f), "--sin-nodos", "")
                guarda("%s%d_sombra.bin" % (nombre, k), open(tmp + "/s.bin", "rb").read())
                m = members(read_id(a.afs, f))
                guarda("%s%d_mov.bin" % (nombre, k), paquete([m[0x1C], m[0x1D]] + ([m[0x24], m[0x25]] if nombre == "dragon" else [])))
    total = 0
    with open(a.afs, "rb") as arch:
        ents, _ = toc(a.afs)
        for c in range(0xA1):
            o, n = ents[0x590 + c * 10 - 1]
            if n < 0x400:
                continue
            arch.seek(o); d = arch.read(n); m = members(d)
            if len(m) > 0x23 and len(m[0x23]) >= 0x94:
                open("%s/pose%d.bin" % (out, c), "wb").write(m[0x23]); total += 1
    print("poses del visor: %d personajes" % total)


if __name__ == "__main__":
    main()
