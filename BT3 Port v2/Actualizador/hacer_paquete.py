#!/usr/bin/env python3
"""Hace BT3-PSP-Update.zip, el archivo que se sube a una release de GitHub y que lee el actualizador (actualizador.cs).

    python -B hacer_paquete.py <app del conversor> <salida.zip> --version 2027.01.01 --es "qué cambia" --en "what changes" [--datos iguales|nuevos]
    python -B hacer_paquete.py <app del conversor> --apuntar --version "1.0"        solo apunta una versión que ya se publicó

<app del conversor>: la carpeta `app` de un conversor montado, o su zip. De ahí salen los dos programas (sin imágenes del disco) y la huella de todo lo
que hace los datos. Si esa huella es la de la versión anterior, basta con cambiar los programas. Si no lo es, el guion enseña qué archivos han cambiado y
hay que decir --datos: «iguales» si lo que sale del disco es lo mismo, «nuevos» si hay que convertir otra vez.

Las notas en otro idioma, con --nota pt="...", las veces que haga falta. Sin ella se enseña la inglesa.

versiones.json guarda las versiones publicadas: hay que conservarlo, porque con él reconoce el actualizador la copia de cada uno."""
import argparse, hashlib, io, json, os, re, struct, sys, zipfile

AQUI = os.path.dirname(os.path.abspath(__file__))
VERSIONES = os.path.join(AQUI, "versiones.json")
MARCA = b"BT3-AQUI-VAN-LAS-IMAGENES-DE-CARGA;"
PROG = "Conversor/programas/"
# lo que decide qué datos salen del disco; los idiomas de la ventana, las pruebas y la documentación no cuentan
DATOS = re.compile(r"^(Conversor/[^/]+\.py|MenuPSP/(Scripts|Idiomas)/.+|RemakePSPAlpha/Scripts/.+|letra/.+|juego_completo\.txt)$")
NO = re.compile(r"(^Conversor/(lanzador|presentacion|hacer_iso|reducir_blender|empaquetar_otros)\.py|/pruebas/.+|\.md|\.pyc)$")
FECHA = (2027, 1, 1, 0, 0, 0)


def sha(b):
    return hashlib.sha256(b).hexdigest()


def leer_app(de):
    if os.path.isdir(de):
        r = {}
        for d, _, fs in os.walk(de):
            for f in fs:
                n = os.path.relpath(os.path.join(d, f), de).replace(os.sep, "/")
                if n.startswith(PROG) or DATOS.match(n):
                    with open(os.path.join(d, f), "rb") as h:
                        r[n] = h.read()
        return r
    with zipfile.ZipFile(de) as z:
        return {n.split("/app/", 1)[1]: z.read(n) for n in z.namelist()
                if "/app/" in n and not n.endswith("/") and (n.split("/app/", 1)[1].startswith(PROG) or DATOS.match(n.split("/app/", 1)[1]))}


def partes(b):
    if b[:4] != b"\0PBP":
        sys.exit("no es un PBP")
    return list(struct.unpack_from("<8I", b, 8)) + [len(b)]


def huellas(eboot, combate):
    """Cómo se reconoce una versión: solo el código, sin la presentación ni las imágenes de carga, que son del disco de cada uno."""
    e, c, k = partes(eboot), partes(combate), combate.find(MARCA)
    if k < 0 or combate.count(MARCA) != 1:
        sys.exit("COMBATE.PBP no tiene el hueco de las imágenes de carga: usa el del conversor ya empaquetado")
    n = struct.unpack_from("<I", combate, k + len(MARCA))[0]
    if any(combate[k + len(MARCA) + 4:k + n]):
        sys.exit("el hueco de COMBATE.PBP no está vacío: puede llevar datos del juego")
    if any(e[i + 1] != e[i] for i in range(1, 6)):
        sys.exit("EBOOT.PBP lleva ya imágenes o música: pueden ser del disco")
    return {"eboot": sha(eboot[e[6]:e[7]]), "combate": sha(combate[c[6]:k] + bytes(n) + combate[k + n:]), "hueco": k, "carga": n}


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("app"), a.add_argument("salida", nargs="?"), a.add_argument("--version", required=True)
    a.add_argument("--es", default=""), a.add_argument("--en", default=""), a.add_argument("--nota", action="append", default=[]), a.add_argument("--datos", choices=("iguales", "nuevos")), a.add_argument("--apuntar", action="store_true")
    a = a.parse_args()
    app = leer_app(a.app)
    eboot, combate = app[PROG + "EBOOT.PBP"], app[PROG + "COMBATE.PBP"]
    fuentes = {n: sha(b.replace(b"\r\n", b"\n"))[:16] for n, b in sorted(app.items()) if DATOS.match(n) and not NO.search(n)}
    if os.path.exists(VERSIONES):
        with open(VERSIONES, encoding="utf-8") as f:
            todo = json.load(f)
    else:
        todo = {"versiones": [], "fuentes": {}}
    h = huellas(eboot, combate)
    ya = [v for v in todo["versiones"] if v["version"] == a.version]
    if ya and any(ya[0][k] != h[k] for k in h):
        sys.exit("la versión %s ya está apuntada con otros programas: usa otro nombre" % a.version)
    if not ya:
        antes = todo["versiones"][-1] if todo["versiones"] else None
        if antes and all(antes[k] == h[k] for k in h) and fuentes == todo["fuentes"]:
            sys.exit("nada ha cambiado desde la versión " + antes["version"])
        cambian = sorted(n for n in set(fuentes) | set(todo["fuentes"]) if fuentes.get(n) != todo["fuentes"].get(n)) if antes else []
        if cambian and not a.datos:
            sys.exit("Ha cambiado lo que hace los datos:\n  " + "\n  ".join(cambian) + "\nDi --datos iguales (sale lo mismo del disco) o --datos nuevos (hay que convertir otra vez).")
        datos = 1 if not antes else antes["datos"] + (a.datos == "nuevos")
        ya = [dict(version=a.version, numero=1 if not antes else antes["numero"] + 1, datos=datos, **h)]
        todo["versiones"] += ya
        todo["fuentes"] = fuentes
    esta = ya[0]
    if not a.apuntar:
        if not a.salida:
            sys.exit("falta la salida")
        if esta is not todo["versiones"][-1]:
            sys.exit("la versión %s no es la última" % a.version)
        m = {"formato": 1, "version": esta["version"], "numero": esta["numero"], "datos": esta["datos"], "notas": dict({"es": a.es, "en": a.en}, **dict(x.split("=", 1) for x in a.nota)),
             "sumas": {"EBOOT.PBP": sha(eboot), "COMBATE.PBP": sha(combate), "juego_completo.txt": sha(app["juego_completo.txt"])}, "versiones": todo["versiones"]}
        with zipfile.ZipFile(a.salida, "w") as z:
            for n, b in (("actualizacion.json", json.dumps(m, ensure_ascii=False, indent=1).encode()), ("EBOOT.PBP", eboot), ("COMBATE.PBP", combate), ("juego_completo.txt", app["juego_completo.txt"])):
                i = zipfile.ZipInfo(n, FECHA)
                i.compress_type = zipfile.ZIP_DEFLATED
                z.writestr(i, b)
        print("%s: versión %s (número %d, datos %d), %.1f MB" % (a.salida, esta["version"], esta["numero"], esta["datos"], os.path.getsize(a.salida) / 1e6))
    with open(VERSIONES, "w", encoding="utf-8", newline="\n") as f:
        json.dump(todo, f, ensure_ascii=False, indent=1)


if __name__ == "__main__":
    main()
