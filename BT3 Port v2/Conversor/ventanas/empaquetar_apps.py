#!/usr/bin/env python3
"""Lo que se reparte para montar las aplicaciones con ventana de Mac y Android (montar_mac.py y montar_apk.py).

    python -B empaquetar_apps.py <Releases/Mac/BT3 PSP Converter - Mac (experimental).zip> <carpeta de salida> <FFmpeg de Android> [Mac|Android ...]
                                     [--actualizacion <BT3-PSP-Update.zip>]

El zip de Mac solo se lee: de él salen los programas de la PSP y los guiones; convertir.py, del proyecto. <FFmpeg de Android> tiene aarch64/ffmpeg y x86_64/ffmpeg,
hechos con android/ffmpeg/compilar.sh. Con --actualizacion, en el de Android va también BT3-PSP-Update.zip (Actualizador/hacer_paquete.py), que montar_apk.py mete en el
APK para poder actualizar sin conexión. Se para si ya hay un zip o si encuentra datos del juego, rutas del usuario o claves."""
import io, os, sys, zipfile

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(AQUI))
from convertir import MARCA_CARGA  # noqa: E402
from empaquetar_otros import FECHA, NOMBRE, comprobar, leer  # noqa: E402

LETRA = "DejaVuSansCondensed-BoldOblique.ttf"
# a dónde va cada archivo; «*» es la carpeta entera
COMUN = {"apps/bajar.py": "bajar.py", "apps/interfaz/": "interfaz/*"}
SUYO = {
    "Mac": {"LEEME.txt": "lanzadores/LEEME-Mac.txt", ".github/workflows/app-mac.yml": "github/app-mac.yml", "apps/mac/": "mac/*", "apps/escritorio/": "escritorio/*"},
    "Android": {"LEEME.txt": "lanzadores/LEEME-Android.txt", ".github/workflows/app-android.yml": "github/app-android.yml", "apps/android/": "android/*",
                "Montar en Windows.bat": "lanzadores/Montar en Windows.bat", "apps/montar_en_windows.ps1": "lanzadores/montar_en_windows.ps1"},
}


def hacer(f, van, raiz=""):
    with zipfile.ZipFile(f, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for n in sorted(van):
            d = van[n]
            if n.endswith((".py", ".sh", ".yml", ".c", ".java", ".js", ".css", ".html", ".xml")):
                d = d.replace(b"\r\n", b"\n")
            elif n.endswith((".bat", ".ps1", "LEEME.txt")):
                d = d.replace(b"\r\n", b"\n").replace(b"\n", b"\r\n")
            x = zipfile.ZipInfo(raiz + n, FECHA)
            x.create_system, x.external_attr = 3, (0o100755 if n.endswith((".py", ".sh", "ffmpeg")) else 0o100644) << 16
            x.compress_type = zipfile.ZIP_STORED if n.endswith(".zip") else zipfile.ZIP_DEFLATED
            z.writestr(x, d)


def comprobar_carga(b):
    """Las imágenes de carga son del disco: en el COMBATE.PBP que se reparte, su hueco tiene que estar vacío."""
    k = b.find(MARCA_CARGA)
    if b.count(MARCA_CARGA) != 1 or any(b[k + len(MARCA_CARGA) + 4:k + int.from_bytes(b[k + len(MARCA_CARGA):k + len(MARCA_CARGA) + 4], "little")]):
        sys.exit("COMBATE.PBP de la actualización no tiene vacío el hueco de las imágenes de carga")


def main():
    a, nueva = sys.argv[1:], None
    if "--actualizacion" in a:
        k = a.index("--actualizacion")
        nueva = a[k + 1] if k + 1 < len(a) else sys.exit(__doc__)
        del a[k:k + 2]
    if len(a) < 3 or set(a[3:]) - set(SUYO):
        sys.exit(__doc__)
    de, sal, ff = a[:3]
    with zipfile.ZipFile(de) as z:
        todo = {n.split("/", 1)[1]: z.read(n) for n in z.namelist() if not n.endswith("/")}
    app = {n: d for n, d in todo.items() if n.startswith("app/") and not n.endswith("lanzador.py")}
    app["app/Conversor/convertir.py"] = leer(os.path.join(os.path.dirname(AQUI), "convertir.py"))
    comprobar(app)
    paquete = io.BytesIO()
    hacer(paquete, app)
    for so in a[3:] or SUYO:
        van = {"apps/paquete.zip": paquete.getvalue(), "apps/interfaz/letra.ttf": app["app/letra/" + LETRA]}
        for va, de_ in {**COMUN, **SUYO[so]}.items():
            if not de_.endswith("/*"):
                van[va] = leer(os.path.join(AQUI, de_))
                continue
            base = os.path.join(AQUI, de_[:-2])
            for r, ds, fs in os.walk(base):
                ds[:] = [d for d in ds if d != "__pycache__"]
                van.update({va + os.path.relpath(os.path.join(r, f), base).replace(os.sep, "/"): leer(os.path.join(r, f)) for f in fs})
        if so == "Android" and nueva:
            with zipfile.ZipFile(nueva) as z:
                x = {n: z.read(n) for n in z.namelist()}
            comprobar(x)
            comprobar_carga(x["COMBATE.PBP"])
            van["apps/BT3-PSP-Update.zip"] = leer(nueva)
        if so == "Android":
            for abi, arq in (("arm64-v8a", "aarch64"), ("x86_64", "x86_64")):
                b = io.BytesIO()
                x = {"ffmpeg": leer(os.path.join(ff, arq, "ffmpeg"))}
                comprobar(x)
                hacer(b, x)
                van["apps/android/ffmpeg/ffmpeg-%s.zip" % abi] = b.getvalue()
        comprobar(van)
        if any(n.endswith((".keystore", ".jks", ".apk", ".p12")) for n in van):
            sys.exit("hay una clave o un APK donde no debe")
        fin = os.path.join(sal, so, "%s - %s app (para montar, experimental).zip" % (NOMBRE, so))
        if os.path.exists(fin):
            sys.exit("ya existe " + fin)
        os.makedirs(os.path.dirname(fin), exist_ok=True)
        hacer(fin + ".parte", van)
        os.replace(fin + ".parte", fin)
        print("%s: %d archivos, %.1f MB" % (fin, len(van), os.path.getsize(fin) / 1e6))


if __name__ == "__main__":
    main()
