#!/usr/bin/env python3
"""Exporta el menú de pausa y el del resultado, la letra del juego y la lista de técnicas de cada personaje.

    python3 export_psp_menu_batalla.py <PZS3US1.AFS original> <SLUS_216.78> <carpeta salida>

Salida (junto al EBOOT, en assets/):
- menu_batalla.bin: lo que usa el motor de menús del combate (BtlMenu_*, src/battle/hud_0_b.c) y el módulo de texto
  (src/battle/col_c.c, col_c_b.c). "MBAT", u32 versión (1), y seis u32: desplazamiento de cada parte y el final.
    0 texturas, un paquete BT3T (export_psp_interfaz.py): las entradas 0..46 son la hoja del menú (la entrada 7 del
      archivo 6), la 47 la letra (la fuente 1 del archivo 5) con sus otras tres paletas en 48..50, y desde la 51 los
      28 dibujos de botones (la entrada 8 del archivo 5). La última es el título del entrenamiento: el GE quiere
      potencias de dos, y los cinco títulos seguidos miden 160.
    1 glifos: u16 cuántos, u16 alto de línea, y por glifo u16 carácter, u16 u (x, ancho << 10, paleta << 15) y u16 v
      (y, alto << 10, paleta << 15), por orden de carácter: FontGlyph.
    2 botones: u16 cuántos, u16 0, y por botón tres u16 con sus caracteres (0: no hay más), u8 textura, u8 lado de la
      celda, u8 avance, u8 fotogramas, u8 cuentas del primero y u8 del segundo (gFontIconTables[0], el mando de PS2).
    3 menús: u16 cuántos, u16 0; por menú u16 primera opción, u16 opciones, s16 margen x, s16 margen y; y las opciones:
      s16 texto, u8 id, u8 submenú (0xFF: no), u8 tipo, u8 función (0 ninguna, 1 confirmar, 2 técnicas, 3 nivel de la
      CPU), u8 saltada, u8 0. Los nueve primeros son los de gPauseMenu* en el orden de MENUS.
    4 textos: u16 cuántos, u16 0, u16 desplazamiento de cada uno (desde aquí) y las cadenas en UTF-8 acabadas en 0.
- listas.bin: "LIST", u32 personajes, u32 desplazamiento de cada una más el final, y las listas de técnicas
  (miembro 0x2D del modelo, inglés de Estados Unidos; BtlText_*, src/battle/btl_seq.c) en UTF-8, solo con las líneas
  del mando de PS2 y sin su marca.

Los botones que la PSP no tiene van con el que hace lo mismo en el port (Docs/controles_psp.md): L2 es L, L1 es R y R3
es SELECT. L y R salen de las letras de los propios dibujos, y SELECT ya tenía el suyo.
Datos del juego: la salida no se comparte ni se sube (BT3Assets).
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id, toc  # noqa: E402
import bt3tex  # noqa: E402
from export_psp_interfaz import a16, entrada_comun, paquete, paleta  # noqa: E402

u32 = lambda d, o: struct.unpack_from("<I", d, o)[0]
MENUS = (("versus", 0x2C5280), ("resultado", 0x2C5408), ("historia", 0x2C5970), ("modo2", 0x2C5B00), ("modo3", 0x2C5BF8),
         ("modo4", 0x2C5D20), ("entrenamiento", 0x2C5E48), ("modo6", 0x2C5FD0), ("resultado_historia", 0x2C5A08))
FUNCIONES = {0: 0, 0x212BA0: 1, 0x212C08: 2}
ICONOS = 0x2C6B18
N_TEXTOS = 26
FILAS_TITULO = 128          # de la entrada 0: cuatro títulos de 32 (el quinto, aparte; debajo no hay nada)
PERSONAJES = 161
LINEAS_PAD = 1              # bit del mando de PS2 en la marca de cada línea (BtlText_CheckLineMask)


class Elf:
    def __init__(self, ruta):
        self.d = open(ruta, "rb").read()
        ph, n = u32(self.d, 28), struct.unpack_from("<H", self.d, 44)[0]
        self.s = [struct.unpack_from("<8I", self.d, ph + 32 * i) for i in range(n)]

    def en(self, a, fmt):
        for t, o, v, _, fs, _, _, _ in self.s:
            if t == 1 and v <= a < v + fs:
                return struct.unpack_from(fmt, self.d, o + a - v)
        raise ValueError("%x fuera del ejecutable" % a)


def separar(b):
    """BT3T -> [(w, h, bits, marca, colores, píxeles, paleta)]."""
    n = u32(b, 8)
    sal = []
    for i in range(n):
        w, h, bits, marca, col, px, pl = struct.unpack_from("<HHBBHII", b, 16 + 16 * i)
        paso = max(w * bits // 8, 16) if marca & 2 else w * bits // 8
        sal.append([w, h, bits, marca, col, b[px:px + paso * h] if px else b"", b[pl:pl + col * 4] if pl else b""])
    return sal


def juntar(entradas):
    base = 16 + 16 * len(entradas)
    datos, tabla = bytearray(), b""
    for w, h, bits, marca, col, px, pl in entradas:
        op = base + len(datos) if px else 0
        datos += a16(px)
        ol = base + len(datos) if pl else 0
        datos += a16(pl)
        tabla += struct.pack("<HHBBHII", w, h, bits, marca, col, op, ol)
    return b"BT3T" + struct.pack("<III", 1, len(entradas), 0) + tabla + bytes(datos)


def fuente(f, base):
    """La FontData en `base`: su textura con la primera subpaleta, las otras tres, y los glifos."""
    t = base + u32(f, base + 0xC)
    hoja = bytearray(0x60) + f[base + u32(f, t) - 0x60:]     # como un paquete de una textura (los píxeles tras 0x60)
    tex0 = struct.unpack_from("<Q", f, t + 0x30)[0]
    w, h = 1 << (tex0 >> 26 & 15), 1 << (tex0 >> 30 & 15)
    tam = u32(f, t + 8)
    cab = struct.pack("<IIII", 1, 4, 0, 0)
    ent = bytearray(f[t:t + 64])
    # bt3tex cuenta en palabras desde el principio del paquete: la tabla en 0x10 y los píxeles y la paleta detrás
    pix = f[base + u32(f, t) - 0:base + u32(f, t) + 0x60 + tam]
    clut_ini = base + u32(f, t + 4)
    clut = f[clut_ini:clut_ini + 0x60 + 0x400]
    struct.pack_into("<II", ent, 0, (16 + 64) // 4, (16 + 64 + len(pix)) // 4)
    r = bt3tex.texture(bytes(cab) + bytes(ent) + pix + clut, 0)
    if (r["w"], r["h"], r["psm"]) != (w, h, 20):
        raise ValueError("la letra no es la que se esperaba")
    fl = [int(v) & 15 for v in r["idx"].reshape(-1)]
    px = bytes(fl[k] | fl[k + 1] << 4 for k in range(0, len(fl), 2))
    crudo = clut[0x60:]
    subs = []
    for k in range(4):
        ini = (k >> 1) * 8 * 16 + (k & 1) * 8
        ocho = lambda fila: b"".join(crudo[(ini + fila * 16 + i) * 4:(ini + fila * 16 + i) * 4 + 4] for i in range(8))
        # el gris 0x80 de la letra es el neutro de la PS2: aquí, blanco
        subs.append(bytes(c if i & 3 == 3 else min(255, c * 2) for i, c in enumerate(paleta(ocho(0) + ocho(1), 0, 16))))
    g, n = base + u32(f, base + 0x14), u32(f, base + 0x18)
    glifos = [struct.unpack_from("<HHH", f, g + 6 * i) for i in range(n)]
    ents = [[w, h, 4, 0, 16, px, subs[0]]] + [[0, 0, 0, 0, 16, b"", s] for s in subs[1:]]
    return ents, sorted(set(glifos)), u32(f, base + 0x20)


def tecla(e):
    """Un dibujo de tecla de dos caracteres («L2») con solo el primero, centrado. 32 x 32, 4 bits."""
    w, h, bits, marca, col, px, pl = e
    p = [[px[y * 16 + x // 2] >> (x & 1) * 4 & 15 for x in range(w)] for y in range(h)]
    claro = lambda c: min(pl[c * 4:c * 4 + 3]) > 0x58 and pl[c * 4 + 3] > 0xE0
    filas = range(11, 21)
    # las columnas con letras: las que tienen algo claro sin contar el borde de la tecla
    x0 = next(x for x in range(6, 24) if any(claro(p[y][x]) for y in range(13, 19)))
    x1 = next(x for x in range(23, 6, -1) if any(claro(p[y][x]) for y in range(13, 19)))
    corte = next(x for x in range(x0, x1) if not any(claro(p[y][x]) for y in range(12, 20)))
    lisa = [p[y][x0 - 1] for y in range(h)]
    sello = {(x - x0, y): p[y][x] for y in filas for x in range(x0, corte) if p[y][x] != lisa[y]}
    for y in filas:
        for x in range(x0, x1 + 1):
            p[y][x] = lisa[y]
    ini = x0 + (x1 + 1 - x0 - (corte - x0)) // 2
    for (i, y), c in sello.items():
        p[y][ini + i] = c
    q = bytes(p[y][x] | p[y][x + 1] << 4 for y in range(h) for x in range(0, w, 2))
    return [w, h, bits, marca, col, q, pl]


def utf8(d, o):
    fin = o
    while d[fin:fin + 2] != b"\0\0" and fin < len(d):
        fin += 2
    return d[o:fin].decode("utf-16-le").lstrip("\ufeff")


def lista(d):
    """La lista de técnicas de un personaje: las líneas del mando de PS2, sin «!m»."""
    t = d.decode("utf-16").split("\0", 1)[0]
    sal = []
    for l in t.split("\n"):
        if not l or l == "!":           # una marca suelta al final: la dejan algunas listas de un disco modificado
            continue
        if l[0] != "!":
            raise ValueError("línea sin marca: %r" % l)
        if int(l[1], 16) & LINEAS_PAD:
            sal.append(l[2:])
    return ("\n".join(sal) + "\n").replace("ｙ", "y").encode("utf-8")


def main():
    afs, slus, out = sys.argv[1:4]
    os.makedirs(out, exist_ok=True)
    elf = Elf(slus)
    f5, f6 = read_id(afs, 5), read_id(afs, 6)

    hoja = separar(paquete(entrada_comun(f6, 7)))
    w, titulos = hoja[0][0], hoja[0][5]
    quinto = [w, 32] + hoja[0][2:5] + [titulos[128 * w:160 * w], hoja[0][6]]
    hoja[0][1], hoja[0][5] = FILAS_TITULO, titulos[:FILAS_TITULO * w]
    letra, glifos, alto = fuente(f5, u32(f5, 4) & ~3)
    fin = min(o for o in (u32(f5, 4 * k) for k in range(1, u32(f5, 0) + 1)) if o > u32(f5, 32))
    botones = separar(paquete(f5[u32(f5, 32) & ~3:fin]))
    botones[15] = tecla(botones[15])        # L2 -> L
    botones[14] = tecla(botones[17])        # L1 -> R (con la R de R1)
    texturas = juntar(hoja + letra + botones + [quinto])
    base_botones = len(hoja) + len(letra)

    g = struct.pack("<HH", len(glifos), alto) + b"".join(struct.pack("<HHH", *x) for x in glifos)

    ic, e = [], elf.en(ICONOS, "<I")[0]
    while True:
        nombre, defi, escala = elf.en(e, "<IIf")
        if nombre == 0:
            break
        ch = elf.en(nombre, "<4Hi")
        tex, celda, avance, _, n, t0, t1 = elf.en(defi, "<4BH2b")
        if escala != 1.0 or ch[4] > 3 or n > 2:
            raise ValueError("botón que no cabe en el formato")
        if ch[:2] == (0xFF32, 0xFF13):      # «Ｒ３» -> SELECT, el dibujo que ya trae para ese botón
            tex, avance = 8, 24
        letras = list(ch[:ch[4]]) + [0] * (3 - ch[4])
        ic.append(struct.pack("<3H6B", *letras, base_botones + tex, celda, avance, n, max(t0, 0), max(t1, 0)))
        e += 12
    b = struct.pack("<HH", len(ic), 0) + b"".join(ic)

    menus = [a for _, a in MENUS]
    ops = {}
    k = 0
    while k < len(menus):
        items, n, escala, px, py = elf.en(menus[k], "<IIfhh")
        if escala != 1.0:
            raise ValueError("menú con otra escala")
        ops[menus[k]] = (px, py, [])
        for i in range(n):
            t, _, ident, sub, fn, _, tipo, _, saltada = elf.en(items + 0x30 * i, "<hhiIIiiii")
            if sub and sub not in menus:
                menus.append(sub)
            ops[menus[k]][2].append((t, ident, sub, tipo, FUNCIONES.get(fn, 3), saltada))
        k += 1
    cab, cuerpo, primera = b"", b"", 0
    for a in menus:
        px, py, l = ops[a]
        cab += struct.pack("<HHhh", primera, len(l), px, py)
        primera += len(l)
        for t, ident, sub, tipo, fn, saltada in l:
            cuerpo += struct.pack("<h6B", t, ident, menus.index(sub) if sub else 0xFF, tipo, fn, saltada, 0)
    m = struct.pack("<HH", len(menus), 0) + cab + cuerpo

    cads = [utf8(f6, u32(f6, 4 * (8 + n)) & ~3).encode("utf-8") + b"\0" for n in range(N_TEXTOS)]
    pos, tab = 4 + 2 * N_TEXTOS, b""
    for c in cads:
        tab += struct.pack("<H", pos)
        pos += len(c)
    t = struct.pack("<HH", N_TEXTOS, 0) + tab + b"".join(cads)

    partes = [a16(x) for x in (texturas, g, b, m, t)]
    pos, tab = 32, b""
    for p in partes:
        tab += struct.pack("<I", pos)
        pos += len(p)
    sal = b"MBAT" + struct.pack("<I", 1) + tab + struct.pack("<I", pos) + b"".join(partes)
    open(os.path.join(out, "menu_batalla.bin"), "wb").write(sal)
    print("menu_batalla.bin: %d bytes, %d menús" % (len(sal), len(menus)))

    ents, _ = toc(afs)
    listas = []
    with open(afs, "rb") as f:
        for c in range(PERSONAJES):
            off, tam = ents[0x590 + c * 10 - 1]
            f.seek(off)
            w = struct.unpack("<64I", f.read(256))
            f.seek(off + w[0x2D])
            listas.append(lista(f.read(w[0x2E] - w[0x2D])))
    pos, tab = 8 + 4 * (PERSONAJES + 1), b""
    for l in listas + [b""]:
        tab += struct.pack("<I", pos)
        pos += len(l)
    sal = b"LIST" + struct.pack("<I", PERSONAJES) + tab + b"".join(listas)
    open(os.path.join(out, "listas.bin"), "wb").write(sal)
    print("listas.bin: %d bytes, la mayor de %d" % (len(sal), max(map(len, listas))))


if __name__ == "__main__":
    main()
