#!/usr/bin/env python3
"""Junta los efectos ligeros de cada personaje en un archivo, para que el juego abra uno y no siete al transformarse: en la PSP, abrir uno de una carpeta
con mil cuesta unas centésimas.

    python3 empaquetar_ligeros.py <carpeta Rendimiento con todo suelto> <carpeta Rendimiento de salida>

La salida es la que va a `mods/` de la consola: `packs/cN.bin` (el formato de Scripts/pack_data.py; los lee Logic/src/datos/paquetes.rs) y lo que no es de
un personaje, suelto. La de entrada no se toca. Escrito por Claude, a petición del usuario.
"""
import os, pathlib, re, shutil, sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent))
from pack_data import hacer, leer


def main(de, a):
    if os.path.realpath(de) == os.path.realpath(a):
        sys.exit("la salida no puede ser la carpeta de entrada")
    grupos, sueltos = {}, []
    for n in sorted(os.listdir(de)):
        m = re.match(r"(c[0-9]+)_", n)
        (grupos.setdefault(m[1], []) if m else sueltos).append(os.path.join(de, n))
    os.makedirs(a, exist_ok=True)
    for c, fs in grupos.items():
        p = os.path.join(a, "packs", c + ".bin")
        hacer(fs, p)
        with open(p, "rb") as f:
            for n, d, t in leer(p):
                f.seek(d)
                if f.read(t) != open(os.path.join(de, n), "rb").read():
                    sys.exit("el paquete salió mal: " + p)
    for f in sueltos:
        shutil.copyfile(f, os.path.join(a, os.path.basename(f)))
    print("%d paquetes con %d archivos, y %d sueltos" % (len(grupos), sum(map(len, grupos.values())), len(sueltos)))


if __name__ == "__main__":
    main(*sys.argv[1:3]) if len(sys.argv) == 3 else sys.exit(__doc__)
