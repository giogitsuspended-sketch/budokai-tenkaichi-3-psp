#!/usr/bin/env python3
"""Lo que piden en memoria las animaciones y los efectos de cada personaje, para que el programa de PSP aparte lo justo
(Logic/src/datos/a_medida.rs).

    python3 export_psp_tamanos.py <carpeta con los c<N>_*.bin> [salida, por defecto tamanos.bin en esa carpeta]

La carpeta se recorre entera (vale `assets/` y también `data/` sin paquetes). Salida (little endian): "BT3K", u32 versión (2), u32 personajes
(161), u32 0 y por personaje {u32 animaciones, u32 efectos}. Animaciones: lo de c<N>_anim.bin que está siempre más el mayor de los grupos que se
leen al usarlos (animacion/reparto.rs). Efectos (efectos/arena.rs): c<N>_carga, _r0, _r1, _kb y _abs, las tablas de _r2.._r4 y el mayor de los
tres, cada cosa a 64. Escrito por Claude, a petición del usuario.
"""
import glob, os, struct, sys

PERSONAJES = 161
FIJOS, ESPECIALES = ("carga", "r0", "r1", "kb", "abs"), ("r2", "r3", "r4")
# los mismos que GRUPOS de animacion/reparto.rs
GRUPOS = ((0x107, 0x127), (0x129, 0x149), (0x14B, 0x16B), (0x180, 0x185))


def a64(n):
    return (n + 63) // 64 * 64


def animaciones(ruta):
    """`Reparto::bytes`; el archivo entero si no se puede repartir."""
    b = open(ruta, "rb").read()
    n = struct.unpack_from("<I", b)[0]
    o = struct.unpack_from("<%dI" % n, b, 4)
    if [x for x in o if x] != sorted(x for x in o if x):
        return len(b)
    def punto(i):
        return next((x for x in o[i:] if x), len(b))
    g = [punto(z) - punto(a) for a, z in GRUPOS]
    return a64(len(b) - sum(g)) + max(g)


def tablas(ruta):
    """`Archivo::tablas` de efectos/emisor.rs: el BT3C sin sus hojas (tipo 1)."""
    b = open(ruta, "rb").read()
    n = struct.unpack_from("<I", b, 8)[0]
    e = [struct.unpack_from("<3I", b, 16 + i * 16) for i in range(1, n)]
    return 16 + n * 16 + sum((t + 15) // 16 * 16 for _, t, tipo in e if tipo != 1)


def hacer(carpeta, salida):
    r = {os.path.basename(f): f for f in glob.glob(os.path.join(carpeta, "**", "c*.bin"), recursive=True)}
    b = struct.pack("<4s3I", b"BT3K", 2, PERSONAJES, 0)
    for c in range(PERSONAJES):
        t = {s: r["c%d_%s.bin" % (c, s)] for s in FIJOS + ESPECIALES if "c%d_%s.bin" % (c, s) in r}
        mide = lambda s: a64(os.path.getsize(t[s])) if s in t else 0
        anim = r.get("c%d_anim.bin" % c)
        efectos = sum(map(mide, FIJOS)) + max(map(mide, ESPECIALES)) + sum(a64(tablas(t[s])) for s in ESPECIALES if s in t)
        b += struct.pack("<2I", animaciones(anim) if anim else 0, efectos)
    if not os.path.exists(salida) or open(salida, "rb").read() != b:     # si sale igual, conserva su fecha
        with open(salida, "wb") as f:
            f.write(b)
    v = struct.unpack_from("<%dI" % (PERSONAJES * 2), b, 16)
    print("%s: animaciones %d KB como mucho, efectos %d KB" % (salida, max(v[::2]) // 1024, max(v[1::2]) // 1024))


def main():
    if len(sys.argv) not in (2, 3):
        sys.exit(__doc__)
    hacer(sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else os.path.join(sys.argv[1], "tamanos.bin"))


if __name__ == "__main__":
    main()
