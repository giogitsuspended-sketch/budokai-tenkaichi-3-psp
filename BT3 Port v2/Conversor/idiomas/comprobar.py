#!/usr/bin/env python3
"""Mira si a algún idioma del conversor le falta o le sobra un texto, o si ha cambiado sus datos (%s, %d...). Acaba con error si hay algo.

    python3 Conversor/idiomas/comprobar.py            comprueba
    python3 Conversor/idiomas/comprobar.py --claves   escribe los textos en inglés que hay en el código

Los textos en inglés están en MenuPSP/Logic/conversor/ventana.c (decir, T y TW) y en Conversor/convertir.py (`_`). Claude para mofazz."""
import os, re, sys

AQUI = os.path.dirname(os.path.abspath(__file__))
RAIZ = os.path.join(AQUI, "..", "..")
IDIOMAS = ("es", "pt", "ja", "de", "fr", "ru", "hi")
CADENA = r'"((?:[^"\\]|\\.)*)"'
DATO = r"%[-+ 0-9.]*(?:l|ls)?[a-zA-Z]"
IGUALES = {"Online"}        # se quedan en inglés: es el nombre de la opción del juego


def claves():
    sal = []
    with open(os.path.join(RAIZ, "MenuPSP", "Logic", "conversor", "ventana.c"), encoding="utf-8") as f:
        c = f.read()
    for m in re.finditer(r"(?:\bdecir|\bTW?)\(((?:\s*%s)+)" % CADENA.replace("(", "(?:", 1), c):
        sal.append("".join(re.findall(CADENA, m[1])).replace('\\"', '"'))
    for m in re.finditer(r"(?:TITULOS|NOMBRES)\[\] = \{(.*?)\};", c, re.S):
        sal += re.findall(CADENA, m[1])
    with open(os.path.join(RAIZ, "Conversor", "convertir.py"), encoding="utf-8") as f:
        p = f.read()
    sal += re.findall(r'(?<!\()\b_\(%s\)' % CADENA, re.sub(r'""".*?"""', "", p, flags=re.S)) + re.findall(r'\(_\(%s\)' % CADENA, p)
    sal += re.findall(r'\bsitio\([^\n]*, %s\)' % CADENA, p)
    return [k for k in dict.fromkeys(sal) if k not in ("%s", "inglés") and k not in IGUALES]


def leer(codigo):
    sal, en = {}, None
    with open(os.path.join(AQUI, codigo + ".txt"), encoding="utf-8") as f:
        for n, l in enumerate(f.read().split("\n"), 1):
            if l.startswith("> "):
                en = l[2:]
            elif l.startswith("< ") and en:
                sal[en], en = l[2:], None
            elif l and l[0] != "#":
                raise SystemExit("%s.txt, línea %d: no empieza por «> », «< » ni «#»" % (codigo, n))
    return sal


def main():
    ks, mal = claves(), 0
    if "--claves" in sys.argv:
        print("\n".join(ks))
        return 0
    for c in IDIOMAS:
        t = leer(c)
        for k in ks:
            if not t.get(k):
                mal += 1
                print("%s: falta  %s" % (c, k))
            elif re.findall(DATO, k) != re.findall(DATO, t[k]) or k.count("|") != t[k].count("|"):
                mal += 1
                print("%s: datos distintos  %s  /  %s" % (c, k, t[k]))
        for k in set(t) - set(ks):
            mal += 1
            print("%s: sobra  %s" % (c, k))
    print("%d textos, %d idiomas: %s" % (len(ks), len(IDIOMAS) + 1, "%d fallos" % mal if mal else "todo bien"))
    return 1 if mal else 0


if __name__ == "__main__":
    sys.exit(main())
