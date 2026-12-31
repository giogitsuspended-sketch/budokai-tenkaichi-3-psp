#!/usr/bin/env python3
"""Mira si a la carpeta del juego le falta algo de lo que lleva la versión completa: menú, combate, vídeos, música, voces, personajes, escenarios...

    python3 comprobar_juego.py <carpeta del juego>            compara con juego_completo.txt; acaba con error si falta algo
    python3 comprobar_juego.py <carpeta del juego> --anotar   rehace la lista, al añadir archivos nuevos al juego

La lista solo lleva nombres, ningún dato del juego. Los archivos que estén dentro de un paquete (data/packs, RemakePSPAlpha/Scripts/pack_data.py)
cuentan como si estuvieran sueltos.
"""
import collections
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "RemakePSPAlpha", "Scripts"))
import pack_data  # noqa: E402

LISTA = os.path.join(os.path.dirname(os.path.abspath(__file__)), "juego_completo.txt")


def archivos(carpeta):
    fijos = [f for f in ("EBOOT.PBP", "COMBATE.PBP") if os.path.isfile(os.path.join(carpeta, f))]
    for r, _, fs in os.walk(os.path.join(carpeta, "data")):
        fijos += [os.path.relpath(os.path.join(r, f), carpeta).replace(os.sep, "/") for f in fs if os.path.getsize(os.path.join(r, f))]
    return {f for f in fijos if not f.startswith("data/packs/")} | pack_data.nombres(carpeta)


def main():
    if len(sys.argv) < 2 or not os.path.isdir(sys.argv[1]):
        sys.exit(__doc__)
    hay = archivos(sys.argv[1])
    if "--anotar" in sys.argv:
        open(LISTA, "w", encoding="utf-8", newline="\n").write("\n".join(sorted(hay)) + "\n")
        print("anotados %d archivos" % len(hay))
        return
    lista = set(open(LISTA, encoding="utf-8").read().split("\n")) - {""}
    clase = lambda f: "/".join(f.split("/")[:2])  # noqa: E731
    total, no = collections.Counter(map(clase, lista)), collections.Counter(map(clase, lista - hay))
    for c in sorted(total):
        print("  %-18s %5d de %5d%s" % (c, total[c] - no[c], total[c], "   FALTAN %d" % no[c] if no[c] else ""))
    for f in sorted(lista - hay)[:20]:
        print("FALTA", f)
    if hay - lista:
        print("%d archivos que no están en la lista (%s...)" % (len(hay - lista), sorted(hay - lista)[0]))
    if lista - hay:
        sys.exit("El juego NO está completo: faltan %d archivos" % len(lista - hay))
    print("El juego está completo: %d archivos" % len(lista))


if __name__ == "__main__":
    main()
