#!/usr/bin/env python3
"""Extracción completa de un personaje y de sus transformaciones.

    python3 extraer_completo.py <PZS3US1.AFS original> <SLUS_216.78> <salida> <indice> <nombre> [--psp <AFS PSP>]
        [--sin-transformaciones]

Para el personaje (y, recursivamente, para cada transformación de su `transTarget`, con nombre <nombre>_t<indice>):
  1. extraer_personaje.sh: traje 1 (modelo, texturas, render), datos de combate, animaciones, poses, verificación.
  2. trajes 2..4 y variantes dañadas 1..4 que existan (inventario_personaje.py): modelo + render de cada uno en
     modelos/<nombre>/<traje>/.
  3. archivo de técnicas (+9): tecnicas/<nombre>/ (extract_tecnicas.py).
  4. hoja de verificación: verificacion/<nombre>_trajes.png (todos los renders juntos, montaje.py).
Al final: verificacion/resumen_extraccion.md.
"""
import argparse, os, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import toc  # noqa: E402
from inventario_personaje import inventario  # noqa: E402


def run(*args):
    r = subprocess.run(list(args), capture_output=True, text=True)
    if r.returncode != 0:
        print(r.stdout[-2000:], r.stderr[-2000:])
        raise SystemExit("fallo: %s" % " ".join(args))
    return r.stdout


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("afs"); ap.add_argument("slus"); ap.add_argument("salida")
    ap.add_argument("indice", type=lambda s: int(s, 0)); ap.add_argument("nombre")
    ap.add_argument("--psp", default="-")
    ap.add_argument("--sin-transformaciones", action="store_true")
    a = ap.parse_args()
    ents, _ = toc(a.afs)
    hechos, pendientes, resumen = set(), [(a.indice, a.nombre)], []
    while pendientes:
        ch, nombre = pendientes.pop(0)
        if ch in hechos:
            continue
        hechos.add(ch)
        inv, trans, costes = inventario(a.afs, ch, ents)
        out = run("sh", os.path.join(HERE, "extraer_personaje.sh"), a.afs, a.slus, a.salida, str(ch), nombre, a.psp)
        verif = [l for l in out.splitlines() if l.startswith("correctas")]
        renders = ["traje1=" + os.path.join(a.salida, "modelos", nombre, nombre + "_verificacion.png")]
        trajes = []
        for it in inv[1:8]:
            if not it["existe"]:
                continue
            d = os.path.join(a.salida, "modelos", nombre, it["nombre"])
            linea = run(sys.executable, os.path.join(HERE, "extract_model.py"), a.afs, hex(it["id"]), d,
                        "%s_%s" % (nombre, it["nombre"])).strip()
            run(sys.executable, os.path.join(HERE, "render_check.py"), d, "%s_%s" % (nombre, it["nombre"]))
            renders.append("%s=%s" % (it["nombre"], os.path.join(d, "%s_%s_verificacion.png" % (nombre, it["nombre"]))))
            trajes.append("%s (%#x): %s" % (it["nombre"], it["id"], linea.split(" ", 1)[1]))
        tec = run(sys.executable, os.path.join(HERE, "extract_tecnicas.py"), a.afs, str(ch),
                  os.path.join(a.salida, "tecnicas", nombre), nombre).strip()
        os.makedirs(os.path.join(a.salida, "verificacion"), exist_ok=True)
        hoja = os.path.join(a.salida, "verificacion", nombre + "_trajes.png")
        run(sys.executable, os.path.join(HERE, "montaje.py"), hoja, "--ancho", "256", "--columnas", "4",
            "--recorte", "0,0,512,512", *renders)
        faltan = [it["nombre"] for it in inv[:8] if not it["existe"]]
        resumen += ["## %s (personaje %d)" % (nombre, ch), "",
                    "- Verificación del traje 1: %s" % (verif[0] if verif else "?"),
                    "- Trajes/variantes extraídos: %d de 8%s" % (1 + len(trajes), (" (no existen en el disco: %s)" % ", ".join(faltan)) if faltan else ""),
                    *["  - " + t for t in trajes],
                    "- Técnicas: " + tec,
                    "- Transforma a: %s (coste en stocks %s)" % (trans or "ninguna", costes[:len(trans)]),
                    "- Hoja de renders: `verificacion/%s_trajes.png`" % nombre, ""]
        print(nombre, "listo:", verif[0] if verif else "", "| trajes", 1 + len(trajes), "| transforma a", trans)
        if not a.sin_transformaciones:
            for t in trans:
                pendientes.append((t, "%s_t%d" % (a.nombre, t)))
    with open(os.path.join(a.salida, "verificacion", "resumen_extraccion.md"), "w", encoding="utf-8") as f:
        f.write("# Resumen de la extracción completa\n\n" + "\n".join(resumen) + "\n")


if __name__ == "__main__":
    main()
