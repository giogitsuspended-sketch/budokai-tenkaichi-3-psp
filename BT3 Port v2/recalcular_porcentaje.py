#!/usr/bin/env python3
"""Rehace el resumen de «Porcentaje de elementos portados.md» con lo que dice la columna «Estado» de sus tablas.

    python3 recalcular_porcentaje.py
"""
import os
import re
import sys

RUTA = os.path.join(os.path.dirname(os.path.abspath(__file__)), "Porcentaje de elementos portados.md")
VALOR = {"Sí": 1.0, "Parte": 0.5, "No": 0.0, "No aplica": None}


def main():
    texto = open(RUTA, encoding="utf-8").read()
    filas, suma, pesos, cuenta = [], 0.0, 0, dict.fromkeys(VALOR, 0)
    for nombre, peso, cuerpo in re.findall(r"^## ([^\n]+)\n\nPeso: (\d+)\n(.*?)(?=^## )", texto, re.M | re.S):
        n = dict.fromkeys(VALOR, 0)
        for fila in re.findall(r"^\| (.+) \|$", cuerpo, re.M):
            celdas = [c.strip() for c in fila.split(" | ")]
            if celdas[0] == "Elemento":
                continue
            if len(celdas) < 3 or celdas[2] not in VALOR:
                sys.exit("Estado desconocido en «%s»: %s" % (nombre, fila))
            n[celdas[2]] += 1
        hay = n["Sí"] + n["Parte"] + n["No"]
        pc = 100 * (n["Sí"] + n["Parte"] / 2) / hay
        filas.append("| %s | **%.0f %%** | %d | %d | %d | %d |" % (nombre, pc, n["Sí"], n["Parte"], n["No"], int(peso)))
        suma, pesos = suma + pc * int(peso), pesos + int(peso)
        for k in n:
            cuenta[k] += n[k]
    if not filas:
        sys.exit("No hay ninguna tabla")
    total = suma / pesos
    resumen = "**Portado: %.0f %%** (%d elementos hechos, %d a medias y %d sin hacer)\n\n" % (total, cuenta["Sí"], cuenta["Parte"], cuenta["No"])
    resumen += "| Apartado | Portado | Sí | Parte | No | Peso |\n|---|---|---|---|---|---|\n" + "\n".join(filas) + "\n"
    nuevo = re.sub(r"(<!-- resumen -->\n).*?(<!-- /resumen -->)", lambda m: m[1] + "\n" + resumen + "\n" + m[2], texto, flags=re.S)
    open(RUTA, "w", encoding="utf-8", newline="\n").write(nuevo)
    print(resumen)


if __name__ == "__main__":
    main()
