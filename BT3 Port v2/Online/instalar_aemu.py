#!/usr/bin/env python3
"""Pone aemu, para jugar en Online desde una PSP (créditos y licencia en aemu/CREDITOS.md). Lo usa generar_todo.sh.

    python3 instalar_aemu.py preparar <carpeta>              deja en <carpeta>/aemu_para_la_tarjeta lo que va en la raíz de la tarjeta
    python3 instalar_aemu.py tarjeta <raíz de la tarjeta>    lo instala en la tarjeta de una PSP

Con WIFI=<nombre del wifi> y SERVIDOR=<servidor ad hoc> se eligen los dos. Sin WIFI se queda el que ya hubiera en la tarjeta. Sin SERVIDOR, también, y
en una instalación nueva, el de servidor.txt: los dos jugadores tienen que usar el mismo.

En la tarjeta no se pierde nada: la línea de aemu se añade a la lista de plugins que haya, y la primera vez se guarda una copia de cada archivo cambiado,
con .antes_de_aemu al final. Con ARK se apagan además las dos cachés que aemu pide apagar. Claude para mofazz."""
import os, re, shutil, sys

AQUI = os.path.dirname(os.path.abspath(__file__))
AEMU = os.path.join(AQUI, "aemu")
PUERTOS = "10000"           # el de PPSSPP: tiene que ser el mismo en los dos


def buscar(carpeta, *partes):
    """La ruta dentro de `carpeta`, con las mayúsculas que tenga lo que ya exista (la tarjeta no las distingue, Linux sí)."""
    r = carpeta
    for p in partes:
        hay = [n for n in os.listdir(r) if n.lower() == p.lower()] if os.path.isdir(r) else []
        r = os.path.join(r, hay[0] if hay else p)
    return r


def leer(ruta):
    if not os.path.exists(ruta):
        return ""
    with open(ruta, encoding="latin-1", newline="") as f:
        return f.read()


def escribir(ruta, texto):
    """Guarda la copia la primera vez. Devuelve si ha cambiado."""
    if leer(ruta) == texto and os.path.exists(ruta):
        return False
    if os.path.exists(ruta) and os.path.getsize(ruta) and not os.path.exists(ruta + ".antes_de_aemu"):
        shutil.copy2(ruta, ruta + ".antes_de_aemu")
    with open(ruta, "w", encoding="latin-1", newline="") as f:
        f.write(texto)
    return True


def copiar(raiz):
    for c in ("kd", "seplugins"):
        d = buscar(raiz, c)
        os.makedirs(d, exist_ok=True)
        for n in sorted(os.listdir(os.path.join(AEMU, c))):
            shutil.copyfile(os.path.join(AEMU, c, n), buscar(d, n))
    # la licencia y los créditos van con los programas
    d = buscar(raiz, "seplugins", "aemu")
    os.makedirs(d, exist_ok=True)
    for n in ("CREDITOS.md", "LICENSE"):
        shutil.copyfile(os.path.join(AEMU, n), buscar(d, n))


def configurar(raiz):
    s = buscar(raiz, "seplugins")
    de_serie = leer(os.path.join(AQUI, "servidor.txt")).split()[0]
    servidor = os.environ.get("SERVIDOR") or leer(buscar(s, "server.txt")).strip() or de_serie
    wifi = os.environ.get("WIFI") or leer(buscar(s, "hotspot.txt")).strip("\r\n")
    escribir(buscar(s, "server.txt"), servidor + "\n")
    escribir(buscar(s, "hotspot.txt"), wifi + "\n" if wifi else "")
    escribir(buscar(s, "port_offset.txt"), PUERTOS + "\n")
    return servidor, wifi


def con_linea(texto, linea):
    """`texto` con aemu encendido: su línea, si ya está, o una más al final."""
    fin = "\r\n" if "\r\n" in texto else "\n"
    filas = [f for f in texto.replace("\r\n", "\n").split("\n")]
    while filas and not filas[-1].strip():
        filas.pop()
    es = [i for i, f in enumerate(filas) if "atpro.prx" in f.lower() and not f.lstrip().startswith("#")]
    if es:
        filas[es[0]] = linea
        filas = [f for i, f in enumerate(filas) if i not in es[1:]]
    else:
        filas.append(linea)
    return fin.join(filas) + fin


def preparar(donde):
    d = os.path.join(donde, "aemu_para_la_tarjeta")
    if os.path.isdir(d):
        shutil.rmtree(d)
    os.makedirs(d)
    copiar(d)
    servidor, wifi = configurar(d)
    shutil.copytree(os.path.join(AEMU, "fuentes"), os.path.join(d, "seplugins", "aemu", "fuentes"))
    with open(os.path.join(d, "LEEME.txt"), "w", encoding="utf-8", newline="\r\n") as f:
        f.write("""Para jugar en Online desde una PSP. Creditos y licencia: seplugins/aemu/

Lo mas facil, con la PSP conectada: sh generar_todo.sh aemu <letra de la tarjeta>:
A mano:
1. Copia kd y seplugins a la raiz de la tarjeta. No sustituyas tu plugins.txt o game.txt.
2. Anade una linea. Con ARK, en seplugins/plugins.txt:   game, ms0:/seplugins/atpro.prx, on
   Con PRO, en seplugins/game.txt:                       ms0:/seplugins/atpro.prx 1
3. Escribe el nombre de tu wifi en seplugins/hotspot.txt. La PSP necesita una conexion de Modo Infraestructura a ese wifi.
4. Los dos jugadores tienen que usar el mismo servidor (seplugins/server.txt; en PPSSPP, Ajustes > Red). Ahora: %s
""" % servidor)
    print("aemu, listo para la tarjeta en %s (servidor %s)" % (d, servidor))


class NoEsPsp(Exception):
    pass


def instalar(raiz):
    """Lo mismo que «tarjeta», sin decir nada: lo usa también el conversor de Windows (Conversor/convertir.py)."""
    if not os.path.isdir(buscar(raiz, "PSP")):
        raise NoEsPsp(raiz)
    ark = buscar(raiz, "PSP", "SAVEDATA", "ARK_01234")
    con_ark = os.path.isdir(ark)
    copiar(raiz)
    servidor, wifi = configurar(raiz)
    s = buscar(raiz, "seplugins")
    lista = buscar(s, "plugins.txt" if con_ark else "game.txt")
    escribir(lista, con_linea(leer(lista), "game, ms0:/seplugins/atpro.prx, on" if con_ark else "ms0:/seplugins/atpro.prx 1"))
    if con_ark:
        for r in (buscar(s, "settings.txt"), buscar(ark, "settings.txt")):
            t = leer(r)
            nuevo = re.sub(r"(?im)^(\s*always\s*,\s*(?:mscache|infernocache)[^,\r\n]*,\s*)on\b", r"\1off", t)
            if nuevo != t:
                escribir(r, nuevo)
    otro = buscar(raiz, "kd", "pspnet_miniupnc.prx")
    if os.path.exists(otro):        # de versiones antiguas; aemu pide quitarlo
        os.replace(otro, otro + ".antes_de_aemu")
    return {"ark": con_ark, "servidor": servidor, "wifi": wifi, "lista": lista, "hotspot": buscar(s, "hotspot.txt")}


def tarjeta(raiz):
    try:
        x = instalar(raiz)
    except NoEsPsp:
        sys.exit("en %s no está la carpeta PSP: no parece la tarjeta de una PSP" % raiz)
    con_ark = x["ark"]
    print("aemu, instalado en %s para %s. Servidor: %s. Wifi: %s" % (raiz, "ARK" if con_ark else "PRO (o el CFW que lea game.txt)", x["servidor"], x["wifi"] or "SIN PONER"))
    if not x["wifi"]:
        print("FALTA el wifi: repítelo con WIFI=<nombre>, o escríbelo en seplugins/hotspot.txt")
    if not con_ark:
        print("Apaga en el Recovery Menu del CFW el Memory Stick Speedup y la caché de los ISO.")
    print("Con aemu encendido, el ad hoc de todos los juegos va por internet, también «Local». Para apagarlo, off (o 0) en " + os.path.basename(x["lista"]))


if __name__ == "__main__":
    if len(sys.argv) != 3 or sys.argv[1] not in ("preparar", "tarjeta"):
        sys.exit(__doc__)
    {"preparar": preparar, "tarjeta": tarjeta}[sys.argv[1]](sys.argv[2])
