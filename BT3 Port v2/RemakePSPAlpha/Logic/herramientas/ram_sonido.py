#!/usr/bin/env python3
"""Suma la memoria del sonido y falla si pasa del tope del proyecto: 1 MB, el margen máximo que dejan los demás equipos.

    python3 ram_sonido.py <ELF de Logic/target/mipsel-sony-psp/release/test1-mapa> <carpeta assets>

Escrito por Claude (sesión de combate y sonido). Cuenta el peor caso: lo fijo del programa (variables del mezclador y de
los sonidos del combate, `llvm-nm`), la pila del hilo de audio y los bancos que se cargan enteros a la vez (el común de
menús, el común del combate y el mayor de los escenarios). Los bancos de voz, las frases, los efectos largos, la música y
el fondo se leen del Memory Stick: su memoria es fija y ya está en las variables. Ver Docs/port/SONIDO_MEMORIA.md.
"""
import glob, os, re, subprocess, sys

TOPE = 1 << 20
PILA = 0x4000
MODULOS = ("mezclador", "sonidos", "ambiente", "posicional", "cabezas", "banco", "vag", "adx")


def main():
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    elf, assets = sys.argv[1:]
    sal = subprocess.run(["llvm-nm", "-S", "-C", elf], capture_output=True, text=True, check=True).stdout
    fijo = {}
    for l in sal.splitlines():
        m = re.match(r"[0-9a-f]+ ([0-9a-f]+) ([bBdD]) (.*)", l)
        if not m:
            continue
        nombre = m[3].split("::")
        if len(nombre) > 1 and (nombre[1] in MODULOS or nombre[-1] in ("SONIDOS", "SON_CARGA")):
            fijo[m[3]] = int(m[1], 16)
    tam = lambda f: (os.path.getsize(f) + 255) & ~255  # noqa: E731
    esc = max(glob.glob(os.path.join(assets, "snd_e*.bin")), key=tam)
    filas = sorted(((v, k) for k, v in fijo.items()), reverse=True)
    filas += [(PILA, "pila del hilo de audio")]
    filas += [(tam(os.path.join(assets, n)), n) for n in ("snd_14a.bin", "snd_14b.bin")]
    filas += [(tam(esc), os.path.basename(esc) + " (el mayor de los escenarios)")]
    total = sum(v for v, _ in filas)
    for v, k in sorted(filas, reverse=True):
        if v >= 1024:
            print("%8d  %s" % (v, k))
    print("%8d  total (%.0f KB de %d KB; quedan %.0f KB)" % (total, total / 1024, TOPE // 1024, (TOPE - total) / 1024))
    if total > TOPE:
        print("PASA DEL TOPE")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
