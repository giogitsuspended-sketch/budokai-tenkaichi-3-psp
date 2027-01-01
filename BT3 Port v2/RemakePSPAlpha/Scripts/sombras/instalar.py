#!/usr/bin/env python3
"""Añade al juego las sombras ligeras hechas con Blender (sombras.sh): las de los personajes, a su paquete de data/packs (o sueltas, si el juego no está
empaquetado); las de los objetos, a data/objects. Lo demás de cada paquete queda igual, y se comprueba.

    python3 instalar.py <assets con los _suelo.bin> <carpeta del juego>

Escrito por Claude a petición del usuario."""
import os, re, shutil, sys, tempfile

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import organizar_datos  # noqa: E402
import pack_data  # noqa: E402


def contenido(pack):
    with open(pack, "rb") as f:
        b = f.read()
    return {n: b[d:d + t] for n, d, t in pack_data.leer(pack)}


def main():
    assets, juego = sys.argv[1:3]
    datos = os.path.join(juego, "data")
    por, sueltos, cambiados = {}, 0, 0
    for n in sorted(os.listdir(assets)):
        if not n.endswith("_suelo.bin"):
            continue
        m = re.match(r"(c[0-9]+)_", n)
        if m and os.path.exists(os.path.join(datos, "packs", m[1] + ".bin")):
            por.setdefault(m[1], []).append(n)
        else:
            d = os.path.join(datos, *organizar_datos.carpeta(n).split("/"))
            os.makedirs(d, exist_ok=True)
            shutil.copyfile(os.path.join(assets, n), os.path.join(d, n))
            sueltos += 1
    for c, ns in por.items():
        p = os.path.join(datos, "packs", c + ".bin")
        antes = contenido(p)
        with tempfile.TemporaryDirectory() as t:
            for n, b in antes.items():
                with open(os.path.join(t, n), "wb") as f:
                    f.write(b)
            for n in ns:
                shutil.copyfile(os.path.join(assets, n), os.path.join(t, n))
            quiere = {n: open(os.path.join(t, n), "rb").read() for n in os.listdir(t)}
            nuevo = os.path.join(t, "p", c + ".bin")
            pack_data.hacer([os.path.join(t, n) for n in quiere], nuevo)
            if contenido(nuevo) != quiere or any(quiere[n] != b for n, b in antes.items() if n not in ns):
                sys.exit("el paquete ha salido mal: " + p)
            if quiere != antes:
                shutil.copyfile(nuevo, p + ".new")
                os.replace(p + ".new", p)
                cambiados += 1
    print("%d sombras en %d paquetes (%d cambiados) y %d sueltas" % (sum(map(len, por.values())), len(por), cambiados, sueltos))


if __name__ == "__main__":
    main()
