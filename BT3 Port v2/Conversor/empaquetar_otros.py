#!/usr/bin/env python3
"""Los paquetes de Windows, Mac y Android, a partir del conversor de Windows ya montado (empaquetar.sh), que solo se lee.

    python -B empaquetar_otros.py <carpeta del conversor de Windows> <Releases> [carpeta con EBOOT.PBP y COMBATE.PBP]

Deja en <Releases>/<Windows, Mac y Android>/ su zip y su LEEME.txt.
Si ya hay un zip, se para. Mac y Android no llevan ni el Python, ni el FFmpeg, ni el Blender de Windows.
Con una carpeta de programas, van esos en vez de los del conversor; a COMBATE.PBP se le quitan las imágenes de carga, como en empaquetar.sh.
Se para también si encuentra datos del juego o rutas con el nombre del usuario."""
import getpass, os, re, struct, sys, zipfile

AQUI = os.path.dirname(os.path.abspath(__file__))
RAIZ = os.path.dirname(AQUI)
sys.path.insert(0, AQUI)
from convertir import MARCA_CARGA  # noqa: E402

CARGA = os.path.join(RAIZ, "MenuPSP", "BT3Assets", "combate", "carga.bin")
NOMBRE = "BT3 PSP Converter"
PROGRAMAS = "app/Conversor/programas/"
LANZADOR = {"Windows": "Convertir por consola.bat", "Mac": "Convertir.command", "Android": "convertir.sh"}
# lo que se ha cambiado después de montar el conversor
ARREGLADOS = ("RemakePSPAlpha/Scripts/extraccion/rapido.py", "RemakePSPAlpha/Scripts/extraccion/tareas.py", "RemakePSPAlpha/Scripts/extraccion/exportar_todo.py")
DEL_JUEGO = re.compile(r"(\.(afs|pss|adx|vid|iso|bin\.parte)|/slus_216\.78|/carga\.bin)$|/(finished game|bt3 working files|bt3assets|resultado|disco)/", re.I)
DE_WINDOWS = ("app/python/", "app/blender/", "app/licencias/ffmpeg.txt", "app/etiquetas.bin", "app/DejaVuSansCondensed-Bold.ttf", "README.txt")     # y lo de la ventana
FECHA = (2027, 1, 1, 0, 0, 0)


def leer(p):
    with open(p, "rb") as f:
        return f.read()


def sin_carga(b):
    """COMBATE.PBP con el hueco que llena convertir.py, en vez de las imágenes de carga del juego. Lo mismo que empaquetar.sh."""
    im = leer(CARGA)
    if b.count(im) == 1:
        b = b.replace(im, (MARCA_CARGA + struct.pack("<I", len(im))).ljust(len(im), b"\0"))
    elif b.count(MARCA_CARGA) != 1:
        sys.exit("COMBATE.PBP no lleva dentro MenuPSP/BT3Assets/combate/carga.bin: vuelve a compilarlo (generar_todo.sh union)")
    k = b.find(MARCA_CARGA)
    n = struct.unpack_from("<I", b, k + len(MARCA_CARGA))[0]
    if im in b or n != len(im) or any(b[k + len(MARCA_CARGA) + 4:k + n]):
        sys.exit("el hueco de las imágenes de carga de COMBATE.PBP no está bien")
    return b


def comprobar(van):
    malos = [n for n in van if DEL_JUEGO.search("/" + n)]
    if malos:
        sys.exit("hay datos del juego: " + ", ".join(malos[:5]))
    u = re.escape(getpass.getuser().encode())
    suyas = re.compile(rb"(users|home)[\\/]+" + u + b"|" + rb"[\\/]\0" + re.escape(getpass.getuser().encode("utf-16-le")), re.I)
    malos = [n for n, d in van.items() if suyas.search(d)]
    if malos:
        sys.exit("llevan rutas de este usuario: " + ", ".join(malos[:5]))


def main():
    if len(sys.argv) not in (3, 4):
        sys.exit(__doc__)
    de, sal = map(os.path.abspath, sys.argv[1:3])
    todos = {}
    for r, ds, fs in os.walk(de):
        ds[:] = [d for d in ds if d != "__pycache__" and not (r == de and d != "app")]      # fuera el juego que haya hecho alguien ahí
        for f in fs:
            n = os.path.relpath(os.path.join(r, f), de).replace(os.sep, "/")
            if not f.endswith(".pyc") and ("/" in n or n.endswith(" Converter.exe")):
                todos[n] = leer(os.path.join(r, f))
    if len(sys.argv) == 4:
        for n in ("EBOOT.PBP", "COMBATE.PBP"):
            todos[PROGRAMAS + n] = leer(os.path.join(sys.argv[3], n))
    todos[PROGRAMAS + "COMBATE.PBP"] = sin_carga(todos[PROGRAMAS + "COMBATE.PBP"])
    todos["README.txt"] = leer(os.path.join(AQUI, "README.txt"))
    todos["app/Conversor/lanzador.py"] = leer(os.path.join(AQUI, "lanzador.py"))
    for n in ARREGLADOS:
        todos["app/" + n] = leer(os.path.join(RAIZ, *n.split("/")))
    comprobar(todos)
    fines = {so: os.path.join(sal, so, "%s - %s%s.zip" % (NOMBRE, so, "" if so == "Windows" else " (experimental)")) for so in LANZADOR}
    for fin in fines.values():
        if os.path.exists(fin):
            sys.exit("ya existe " + fin)
    for so, lanzador in LANZADOR.items():
        windows, suyo = so == "Windows", os.path.join(AQUI, "lanzadores", so)
        van = {n: d for n, d in todos.items() if windows or not (n.startswith(DE_WINDOWS) or n.endswith((".exe", ".dll", ".ps1", ".bat")))}
        for n in (lanzador, "LEEME.txt"):
            d = leer(os.path.join(suyo, n)).replace(b"\r\n", b"\n")
            van[n] = d.replace(b"\n", b"\r\n") if windows else d
        fin = fines[so]
        os.makedirs(os.path.dirname(fin), exist_ok=True)
        with zipfile.ZipFile(fin + ".parte", "w", zipfile.ZIP_DEFLATED) as z:
            for n in sorted(van):
                d = van[n]
                guion = n.endswith((".sh", ".command", ".py"))
                if guion and not windows:
                    d = d.replace(b"\r\n", b"\n")
                x = zipfile.ZipInfo(NOMBRE + "/" + n, FECHA)
                # los permisos de Unix: sin ellos, Mac no abre el lanzador
                x.create_system, x.external_attr, x.compress_type = 3, (0o100755 if guion else 0o100644) << 16, zipfile.ZIP_DEFLATED
                z.writestr(x, d)
        os.replace(fin + ".parte", fin)
        with open(os.path.join(sal, so, "LEEME.txt"), "wb") as f:
            f.write(van["LEEME.txt"])
        print("%s: %d archivos, %.0f MB" % (fin, len(van), os.path.getsize(fin) / 1e6))


if __name__ == "__main__":
    main()
