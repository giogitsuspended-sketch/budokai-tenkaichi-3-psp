#!/usr/bin/env python3
"""Exporta una pelea de la historia (Dragon History) para el combate de PSP (Logic/src/combate/historia.rs).

    python3 export_psp_historia.py <PZS3US1.AFS original> <PZS3US2.AFS original> <carpeta assets> [pelea ...]

Sin peleas, la 0 («Common Enemy», Saiyan Saga). Origen (src/battle/btl_script_cmd.c):
  guion    archivo 0x1FF + pelea (BTL_FILE_SCRIPT), un GSCF
  textos   0x231 + historia, en inglés (la historia es la pelea: la orden 2 del guion). El otro idioma, 0x263 + historia, viene vacío en el
           disco de EE. UU.
  labios   0x2C7 + historia, los de las voces en inglés; en japonés, 0x295 + historia
  voces    0x47E0 + historia * 300 + línea (BtlScript_GetVoiceFile con el segundo idioma); en japonés, 0xD48

Salida: historia_<n>.bin: "BT3H", u32 versión = 2, u32 dónde están el guion, los textos, los labios y el final, u32 líneas, u32 objetos;
los tres, tal cual, y justo antes del final los objetos que nombra el guion (archivo 4, ItemTblEntry), 28 bytes cada uno: u16 objeto, u8 tipo
(2: de IA), u8 0, 4 x s16 niveles y 4 x u32 habilidades.
voces_h<n>.bin: "SNDP", como voces_c<N>.bin (export_psp_sonido.py), con las líneas que nombra el guion.
historiaj_<n>.bin y vocesj_h<n>.bin: lo mismo con los labios y las voces en japonés.
Datos del juego: la salida no se comparte ni se sube (BT3Assets). Escrito por Claude.
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from export_psp_sonido import Archivos, adx_valido, paquete  # noqa: E402


def lineas(g):
    """Las que suenan: las de las órdenes 1602 y 1603 y las de los disparadores (7 -v)."""
    def u(o):
        return struct.unpack_from("<I", g, o)[0]
    sigue = lambda o: o + 32 + u(o + 8)  # noqa: E731
    cod = sigue(16)
    dat = sigue(cod) + 16
    v = lambda w: struct.unpack_from("<i", g, dat + (w >> 8) * 4)[0]  # noqa: E731
    r, o = set(), cod + 16
    while g[o:o + 4] == b"GSAC":
        p, orden = o + 16, 0
        while u(p) & 15:
            w = u(p)
            if w & 15 == 1:
                orden = w >> 16
                if orden in (1602, 1603):
                    r.add(v(u(p + (4 if orden == 1602 else 8))))
            elif w & 15 == 8 and orden == 7 and w >> 8 & 255 == ord("v"):
                r.add(v(u(p + 8)))
            p += 4
        o = sigue(o)
    return r


def objetos(g):
    """Los de las órdenes 12 (el quinto y del séptimo al último de sus números, tras quién y personaje) y 13 / 14 (-0 a -6 y -a)."""
    def u(o):
        return struct.unpack_from("<I", g, o)[0]
    sigue = lambda o: o + 32 + u(o + 8)  # noqa: E731
    cod = sigue(16)
    dat = sigue(cod) + 16
    v = lambda w: struct.unpack_from("<i", g, dat + (w >> 8) * 4)[0]  # noqa: E731
    r, o = set(), cod + 16
    while g[o:o + 4] == b"GSAC":
        p, orden = o + 16, 0
        while u(p) & 15:
            w = u(p)
            if w & 15 == 1:
                orden = w >> 16
                if orden == 12:
                    r |= {v(u(p + 4 + 4 * k)) for k in (5, 7, 8, 9, 10, 11, 12, 13)}
            elif w & 15 == 8 and orden in (13, 14) and chr(w >> 8 & 255) in "0123456a":
                r.add(v(u(p + 4)))
            p += 4
        o = sigue(o)
    return sorted(x for x in r if x >= 0)


def main():
    if len(sys.argv) < 4:
        print(__doc__)
        return 2
    a, out = Archivos(sys.argv[1], sys.argv[2]), sys.argv[3]
    os.makedirs(out, exist_ok=True)
    for n in [int(x) for x in sys.argv[4:]] or [0]:
        for letra, labios, voces in ("", 0x2C7, 0x47E0), ("j", 0x295, 0xD48):
            una(a, out, n, letra, labios, voces)
    return 0


def una(a, out, n, letra, labios, voces):
    g, t, l = a.leer(0x1FF + n), a.leer(0x231 + n), a.leer(labios + n)
    if g[:4] != b"GSCF":
        raise SystemExit("la pelea %d no tiene guion" % n)
    di = lineas(g)
    partes, donde, b = [g, t, l], [], bytearray(32)
    for x in partes:
        donde.append(len(b))
        b += x + b"\0" * (-len(x) % 16)
    tabla = a.leer(4)
    ini = struct.unpack_from("<I", tabla, 8)[0] & ~3
    ob = objetos(g)
    for x in ob:
        e = tabla[ini + x * 0x28:ini + x * 0x28 + 0x28]
        b += struct.pack("<HBB", x, e[0], 0) + e[0x0C:0x14] + e[0x18:0x28]
    struct.pack_into("<4s7I", b, 0, b"BT3H", 2, *donde, len(b), max(di) + 1, len(ob))
    open(os.path.join(out, "historia%s_%d.bin" % (letra, n)), "wb").write(b)
    base = voces + n * 300
    adx = [a.leer(base + k) if k in di else b"" for k in range(max(di) + 1)]
    adx = [x if adx_valido(x) else b"" for x in adx]
    v = paquete(adx)
    open(os.path.join(out, "voces%s_h%d.bin" % (letra, n)), "wb").write(v)
    print("historia%s %d: %d bytes, %d líneas con voz de %d (hasta la %d), %.1f MB" % (letra, n, len(b), sum(map(bool, adx)), len(di), max(di), len(v) / 1048576))


if __name__ == "__main__":
    sys.exit(main())
