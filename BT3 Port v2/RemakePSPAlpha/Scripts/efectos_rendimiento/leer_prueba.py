#!/usr/bin/env python3
"""Resume el prueba_city.txt que deja la prueba de 30 segundos (prueba_city.py).

    python3 leer_prueba.py <prueba_city.txt> [todas]

Una línea por pasada y, de la última (o de todas), el reparto del GE, de la CPU y de la lógica. La CPU del juego no incluye la lógica: aquí
van sumadas. El sonido se da por segundo de juego: por cuadro cambia con los FPS. Claude para mofazz.
"""
import re
import sys


def partes(l):
    return {a.strip(): int(b) for a, b in re.findall(r"([a-z ]+?) (\d+)", l.split(":", 1)[1])}


def main():
    pasadas = []
    lineas = open(sys.argv[1], encoding="utf-8", errors="replace").read().splitlines()
    for i, l in enumerate(lineas):
        if l.startswith("=="):
            marca = re.match(r"== \[(.+?)\]", l)
            n = dict(zip(("fps", "peor", "ge", "cpu", "cuadros", "ms"), map(int, re.findall(r"(?:x10|segundo|GE|CPU|cuadros|ms) (\d+)", l))))
            pasadas.append(dict(n, marca=marca and marca[1], mods="con mods" in l, ge_p=[], cpu_p=[], log=[], peores=[], terr=[], son=None))
        elif not pasadas:
            continue
        elif l.startswith("FPS") and i + 2 < len(lineas):
            pasadas[-1]["ge_p"].append(partes(lineas[i + 1]))
            pasadas[-1]["cpu_p"].append(partes(lineas[i + 2]))
        elif l.startswith("LOGICA"):
            m = re.search(r"sonido por cuadro (\d+)", l)
            pasadas[-1]["son"] = m and int(m[1])
        elif l.startswith("  L "):
            m = re.match(r"  L (.+?): cuadro (\d+) paso (\d+) escenario (\d+)", l)
            pasadas[-1]["log"].append((int(m[2]), m[1], int(m[4])))
        elif l.startswith(("TERRENO", "EFECTOS")):
            pasadas[-1]["terr"].append(l)
        elif l.startswith("  PEOR"):
            pasadas[-1]["peores"].append(l.strip())
    for k, p in enumerate(pasadas):
        logica = sum(x[0] for x in p["log"])
        print("%d: %.1f FPS, peor segundo %d | GPU %.1f ms | CPU %.1f%s | sonido %s | %s" % (k + 1, p["fps"] / 10, p["peor"], p["ge"] / 1000, p["cpu"] / 1000,
              " + lógica %.1f = %.1f" % (logica / 1000, (p["cpu"] + logica) / 1000) if logica else " (sin la lógica)",
              "%d ms por segundo" % (p["son"] * p["cuadros"] / p["ms"]) if p["son"] else "sin medir", ("con mods" if p["mods"] else "SIN mods") + (" | " + p["marca"] if p["marca"] else "")))
    for k, p in list(enumerate(pasadas))[0 if "todas" in sys.argv else -1:]:
        print("\n== pasada %d, µs por cuadro" % (k + 1))
        for nombre, m in (("GPU", p["ge_p"]), ("CPU", p["cpu_p"])):
            if m:
                media = sorted(((sum(x.get(a, 0) for x in m) // len(m), a) for a in {a for x in m for a in x}), reverse=True)
                print(nombre + ":", ", ".join("%s %d" % (a, v) for v, a in media if v >= 50))
        if p["log"]:
            print("Lógica:", ", ".join("%s %d%s" % (a, v, " (escenario %d)" % e if e else "") for v, a, e in sorted(p["log"], reverse=True)))
        for l in p["terr"]:
            print(l)
        for l in p["peores"][:3]:
            print(l[:300])


if __name__ == "__main__":
    main()
