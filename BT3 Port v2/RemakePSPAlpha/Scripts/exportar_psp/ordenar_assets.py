#!/usr/bin/env python3
"""Copia assets/ repartido en carpetas, como lo busca el juego (Logic/src/datos/orden.rs; el mismo reparto está en
Logic/herramientas/ordenar_assets.bat). Uso: ordenar_assets.py <origen> <destino>. El destino no puede existir: en la Memory Stick
una carpeta que ha tenido miles de archivos sigue siendo lenta aunque se le saquen, así que siempre se parte de una nueva.
Hace enlaces si puede, para no ocupar el doble."""
import os
import re
import shutil
import sys

REGLAS = [
    (re.compile(r"(?:c(\d+)_.*|(?:voces|snd_voz)_c(\d+)\..*)"), "p"),
    (re.compile(r"(?:e(\d+)_.*|snd_e(\d+)\..*)"), "e"),
    (re.compile(r"bgm_\d+\..*"), "m"),
    (re.compile(r"[op]\d+[_.].*"), "o"),
]


def sitio(nombre):
    for regla, carpeta in REGLAS:
        m = regla.fullmatch(nombre)
        if m:
            numero = next((g for g in m.groups() if g), None)
            return "/".join(x for x in (carpeta, numero, nombre) if x)
    return nombre


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    origen, destino = sys.argv[1:]
    if os.path.exists(destino):
        sys.exit(f"ERROR: {destino} ya existe")
    os.makedirs(destino)
    for carpeta in "pemo":  # las primeras de la lista: se encuentran antes
        os.mkdir(os.path.join(destino, carpeta))
    n = 0
    for raiz, _, archivos in os.walk(origen):
        for nombre in sorted(archivos):
            rel = os.path.relpath(os.path.join(raiz, nombre), origen)
            a = os.path.join(destino, sitio(nombre) if raiz == origen else rel)
            os.makedirs(os.path.dirname(a), exist_ok=True)
            try:
                os.link(os.path.join(raiz, nombre), a)
            except OSError:
                shutil.copy2(os.path.join(raiz, nombre), a)
            n += 1
    print(f"{n} archivos repartidos en {destino}")


if __name__ == "__main__":
    main()
