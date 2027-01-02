#!/usr/bin/env python3
"""Monta «BT3 PSP Converter.app», con su Python, NumPy, SciPy, Pillow y FFmpeg dentro. Solo en un Mac, con las herramientas de Xcode y Python 3.10 o posterior.

    python3 montar_mac.py [--arq arm64|x86_64] [--salida <carpeta>] [--obra <carpeta>]

Cada Mac monta la de su procesador (arm64, Apple Silicon; x86_64, Intel). Baja todo de sus sitios oficiales y comprueba las sumas. La firma es «ad hoc»: sin una
cuenta de desarrollador de Apple no se puede notarizar. Con --prueba-en-otro-sistema coloca los archivos sin compilar ni firmar: lo que sale no es una aplicación."""
import argparse, os, platform, plistlib, shutil, stat, subprocess, sys, tarfile, zipfile

AQUI = os.path.dirname(os.path.abspath(__file__))
RAIZ = os.path.dirname(AQUI)
sys.path.insert(0, RAIZ)
from bajar import bajar  # noqa: E402

NOMBRE, IDENTIFICADOR, VERSION, MINIMO = "BT3 PSP Converter", "psp.bt3.conversor", "1.0", "12.0"
PYTHON = "https://github.com/astral-sh/python-build-standalone/releases/download/20261215/cpython-3.12.16%2B20261215-"
PYTHONS = {
    "arm64": (PYTHON + "aarch64-apple-darwin-install_only_stripped.tar.gz", "608715a9847420a9928bdf8d2fb8138b85fdd688880a5f957c25513160597255"),
    "x86_64": (PYTHON + "x86_64-apple-darwin-install_only_stripped.tar.gz", "c6383b7e07bfda82bde259e716b1a66b57e794601bc883c4a60a14d5685fa995"),
}
# NumPy, SciPy y Pillow: las mismas versiones que el conversor de Windows
RUEDAS = [
    ("https://files.pythonhosted.org/packages/82/5d/c00588b6cf18e1da539b45d3598d3557084990dcc4331960c15ee776ee41/numpy-2.2.6-cp312-cp312-macosx_10_13_x86_64.whl",
     "41c5a21f4a04fa86436124d388f6ed60a9343a6f767fced1a8a71c3fbca038ff"),
    ("https://files.pythonhosted.org/packages/66/ee/560deadcdde6c2f90200450d5938f63a34b37e27ebff162810f716f6a230/numpy-2.2.6-cp312-cp312-macosx_11_0_arm64.whl",
     "de749064336d37e340f640b05f24e9e3dd678c57318c7289d222a8a2f543e90c"),
    ("https://files.pythonhosted.org/packages/37/4b/683aa044c4162e10ed7a7ea30527f2cbd92e6999c10a8ed8edb253836e9c/scipy-1.15.3-cp312-cp312-macosx_10_13_x86_64.whl",
     "6ac6310fdbfb7aa6612408bd2f07295bcbd3fda00d2d702178434751fe48e019"),
    ("https://files.pythonhosted.org/packages/7b/7e/f30be3d03de07f25dc0ec926d1681fed5c732d759ac8f51079708c79e680/scipy-1.15.3-cp312-cp312-macosx_12_0_arm64.whl",
     "185cd3d6d05ca4b44a8f1595af87f9c372bb6acf9c808e99aa3e9aa03bd98cf6"),
    ("https://files.pythonhosted.org/packages/40/fe/1bc9b3ee13f68487a99ac9529968035cca2f0a51ec36892060edcc51d06a/pillow-11.3.0-cp312-cp312-macosx_10_13_x86_64.whl",
     "fdae223722da47b024b867c1ea0be64e0df702c5e0a60e27daad39bf960dd1e4"),
    ("https://files.pythonhosted.org/packages/2c/32/7e2ac19b5713657384cec55f89065fb306b06af008cfd87e572035b27119/pillow-11.3.0-cp312-cp312-macosx_11_0_arm64.whl",
     "921bd305b10e82b4d1f5e802b6850677f965d8394203d182f078873851dada69"),
    ("https://files.pythonhosted.org/packages/da/58/87ef68ac83f4c7690961bce288fd8e382bc5f1513860fc7f90a9c1c1c6bf/imageio_ffmpeg-0.6.0-py3-none-macosx_10_9_intel.macosx_10_9_x86_64.whl",
     "9d2baaf867088508d4a3458e61eeb30e945c4ad8016025545f66c4b5aaef0a61"),
    ("https://files.pythonhosted.org/packages/40/5c/f3d8a657d362cc93b81aab8feda487317da5b5d31c0e1fdfd5e986e55d17/imageio_ffmpeg-0.6.0-py3-none-macosx_11_0_arm64.whl",
     "b1ae3173414b5fc5f538a726c4e48ea97edc0d2cdc11f103afee655c463fa742"),
    ("https://files.pythonhosted.org/packages/3d/25/9491695c22c4842c5b3903b4dc172e0eecf67a27c0af34a71512c9b76a0a/pywebview-6.2.1-py3-none-any.whl",
     "9d07275f53894ab4d5e2e0e996227193e7187dec276d9b624dccbce029216b46"),
    ("https://files.pythonhosted.org/packages/f2/cf/77d3e19b7fabd03895caca7857ef51e4c409e0ca6b37ee6e9f7daa50b642/proxy_tools-0.1.0.tar.gz",
     "ccb3751f529c047e2d8a58440d86b205303cf0fe8146f784d1cbcd94f0a28010"),
    ("https://files.pythonhosted.org/packages/e2/6c/8c8b179c5056c278d83fa087cb1b0eec264ee3c9b8dfe374038ea75b79fb/bottle-0.13.5-py2.py3-none-any.whl",
     "34b4b21ca35a387d7870a5d05550620eb4eedc19210b8746040f809358f7ffa8"),
    ("https://files.pythonhosted.org/packages/49/d3/b8441a820a491ddfc024b0b0cf0393375b75ea13866d9c66727e54c2fc80/typing_extensions-4.16.0-py3-none-any.whl",
     "481caa481374e813c1b176ada14e97f1f67a4539ce9cfeb3f350d78d6370c2e8"),
    ("https://files.pythonhosted.org/packages/22/52/f8e991a89c6795045a608dcb04486efb1a0bb5b6ac7440b3d6be9414d746/pyobjc_core-13.1-cp312-cp312-macosx_10_13_universal2.whl",
     "0882594c79adee620a30dcb9ef370dcc2d40c43d5039aa44432b2d36b5af00ff"),
    ("https://files.pythonhosted.org/packages/4a/87/1d78863d3fbbaba5b3b04dc7316c598c95948eeced8c4acc3bb59e0bd9b0/pyobjc_framework_cocoa-13.1-cp312-cp312-macosx_10_13_universal2.whl",
     "97c0be3d7142597a7d895fe5e79721e9d2500a472136c017f0cbf27b18d3dda1"),
    ("https://files.pythonhosted.org/packages/a5/14/465bf0460f8f82d36d4dffe0abea6de9f95d0e2088fc6a6cc0345bae2336/pyobjc_framework_quartz-13.1-cp312-cp312-macosx_10_13_universal2.whl",
     "c7806ed9f79778b2668c79ce8dc1bc540bfc1de0f77a143eea289dcc078ffb77"),
    ("https://files.pythonhosted.org/packages/5a/1c/b63723f331800828bda26088e87d09c0400480c4ba98c6ebbffd02bcb956/pyobjc_framework_webkit-13.1-cp312-cp312-macosx_10_13_universal2.whl",
     "8e3b7ad228dfe609b8d608d7c26512f1fd06333b3ce4e93453fd1d4b9c038b7a"),
    ("https://files.pythonhosted.org/packages/27/23/a54e654f681248a0c9e68486af5bee6189f712d08227f51b16795bc0005c/pyobjc_framework_security-13.1-cp312-cp312-macosx_10_13_universal2.whl",
     "9040f43f0ebda725f120b9d9aa435d875a42069e619a831304807530827af1d9"),
    ("https://files.pythonhosted.org/packages/87/cc/22067a1a750e94a361019a2bb8f2c09a7b4ecc6bf50a72bedced060042f7/pyobjc_framework_uniformtypeidentifiers-13.1-py2.py3-none-any.whl",
     "ce86daab419e96faece6dc6a707f4173cc4823ccdd7649e17fc36d08b8e632c6"),
]


def corre(*x):
    print("  " + " ".join(map(str, x))[:180], flush=True)
    subprocess.run([str(y) for y in x], check=True)


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--arq", choices=PYTHONS, default=platform.machine() if platform.machine() in PYTHONS else "arm64")
    p.add_argument("--obra", default=os.path.join(RAIZ, "obra"))
    p.add_argument("--salida", default=os.path.join(RAIZ, "salida"))
    p.add_argument("--prueba-en-otro-sistema", action="store_true")
    a = p.parse_args()
    mac = sys.platform == "darwin"
    if not mac and not a.prueba_en_otro_sistema:
        sys.exit("La aplicación de Mac solo se puede montar en un Mac. Sin Mac: GitHub Actions, con app-mac.yml (mira LEEME.txt).")
    if mac and platform.machine() != a.arq:
        sys.exit("este Mac es %s: la de %s se monta en uno de esos" % (platform.machine(), a.arq))
    baja = os.path.join(os.path.abspath(a.obra), "descargas")
    app = os.path.join(os.path.abspath(a.obra), a.arq, NOMBRE + (".app" if mac else " (incompleta)"))
    shutil.rmtree(app, ignore_errors=True)
    rec, prog = os.path.join(app, "Contents", "Resources"), os.path.join(app, "Contents", "MacOS", NOMBRE)
    os.makedirs(rec)
    os.makedirs(os.path.dirname(prog))

    print("== Python", flush=True)
    with tarfile.open(bajar(*PYTHONS[a.arq], baja)) as t:
        # lo que no hace falta: Tcl/Tk, cabeceras y las instrucciones
        quita = ("python/include/", "python/share/", "python/lib/itcl", "python/lib/tcl", "python/lib/tk", "python/lib/thread", "python/lib/libtcl", "python/lib/python3.12/test/",
                 "python/lib/python3.12/idlelib/", "python/lib/python3.12/tkinter/", "python/lib/python3.12/ensurepip/", "python/lib/python3.12/lib2to3/", "python/lib/python3.12/site-packages/pip", "python/bin/pip", "python/bin/idle", "python/bin/2to3", "python/bin/pydoc")
        t.extractall(rec, [m for m in t.getmembers() if not m.name.startswith(quita) and "_tkinter" not in m.name and (mac or not m.issym())], filter="data")
    sitio = os.path.join(rec, "python", "lib", "python3.12", "site-packages")
    os.makedirs(sitio, exist_ok=True)
    print("== NumPy, SciPy, Pillow, la ventana y FFmpeg", flush=True)
    for url, suma in RUEDAS:
        n = url.split("/")[-1]
        if n.endswith((".tar.gz",)):
            with tarfile.open(bajar(url, suma, baja)) as t:
                m = [x for x in t.getmembers() if x.name.startswith("proxy_tools-0.1.0/proxy_tools/")]
                for x in m:
                    x.name = x.name.split("/", 1)[1]
                t.extractall(sitio, m, filter="data")
            continue
        if "macosx" in n and "universal2" not in n and not n.endswith(a.arq + ".whl"):
            continue
        with zipfile.ZipFile(bajar(url, suma, baja)) as z:
            if n.startswith("imageio_ffmpeg"):
                ff = os.path.join(rec, "python", "bin", "ffmpeg")       # convertir.py lo busca junto a su python
                with open(ff, "wb") as f:
                    f.write(z.read(next(x for x in z.namelist() if "/binaries/ffmpeg-macos" in x)))
                os.chmod(ff, 0o755)
            else:
                z.extractall(sitio, [x for x in z.namelist() if "/tests/" not in x or n.startswith("numpy")])
    print("== El conversor", flush=True)
    with zipfile.ZipFile(os.path.join(RAIZ, "paquete.zip")) as z:
        z.extractall(rec)
    shutil.copytree(os.path.join(RAIZ, "interfaz"), os.path.join(rec, "interfaz"))
    shutil.copy(os.path.join(RAIZ, "escritorio", "ventana.py"), rec)
    shutil.copy(os.path.join(AQUI, "icono.icns"), rec)
    shutil.copytree(os.path.join(AQUI, "licencias"), os.path.join(rec, "licencias"))
    with open(os.path.join(app, "Contents", "Info.plist"), "wb") as f:
        plistlib.dump({"CFBundleName": NOMBRE, "CFBundleDisplayName": NOMBRE + " (experimental)", "CFBundleIdentifier": IDENTIFICADOR, "CFBundleExecutable": NOMBRE, "CFBundleIconFile": "icono",
                       "CFBundlePackageType": "APPL", "CFBundleInfoDictionaryVersion": "6.0", "CFBundleShortVersionString": VERSION, "CFBundleVersion": VERSION,
                       "CFBundleDevelopmentRegion": "en", "CFBundleLocalizations": ["en", "es", "pt", "de", "fr", "ru", "ja", "hi"], "LSMinimumSystemVersion": MINIMO,
                       "LSArchitecturePriority": [a.arq], "LSApplicationCategoryType": "public.app-category.utilities", "NSHighResolutionCapable": True,
                       "NSAppTransportSecurity": {"NSAllowsLocalNetworking": True},         # la página se la sirve la propia aplicación, en 127.0.0.1
                       "NSRemovableVolumesUsageDescription": "To copy the game to your PSP memory card."}, f)
    if not mac:
        return print("Archivos colocados, sin programa ni firma. No es una aplicación: " + app)

    extraccion = os.path.join(rec, "app", "RemakePSPAlpha", "Scripts", "extraccion")
    minimo = "-mmacosx-version-min=" + MINIMO
    for n in ("rapido", "suavizar_vag"):
        corre("cc", "-O2", "-ffp-contract=off", minimo, "-shared", "-fPIC", "-o", os.path.join(extraccion, "lib" + n + ".so"), os.path.join(extraccion, n + ".c"), "-lm")
    corre("cc", "-O2", "-Wall", minimo, "-o", prog, os.path.join(AQUI, "programa.c"))
    py = os.path.join(rec, "python", "bin", "python3.12")
    os.chmod(py, os.stat(py).st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
    # ya compilados, porque dentro de la aplicación no se puede escribir después de firmarla
    subprocess.run([py, "-m", "compileall", "-q", "-j", "0", "--invalidation-mode", "unchecked-hash", os.path.join(rec, "python", "lib", "python3.12")])
    corre(py, "-B", "-c", "import numpy, scipy.ndimage, PIL.ImageFont, webview.platforms.cocoa; print('python', numpy.__version__)")
    corre(os.path.join(rec, "python", "bin", "ffmpeg"), "-v", "error", "-version")
    print("== La firma", flush=True)
    corre("xattr", "-cr", app)
    for r, _ds, fs in os.walk(rec):
        for n in fs:
            x = os.path.join(r, n)
            with open(x, "rb") as f:
                macho = f.read(4) in (b"\xcf\xfa\xed\xfe", b"\xca\xfe\xba\xbe")
            if macho and not os.path.islink(x):
                subprocess.run(["codesign", "--force", "--sign", "-", x], check=True, stderr=subprocess.DEVNULL)
    corre("codesign", "--force", "--sign", "-", app)
    corre("codesign", "--verify", "--strict", "--verbose=1", app)
    os.makedirs(a.salida, exist_ok=True)
    fin = os.path.join(os.path.abspath(a.salida), "%s - Mac app (%s, experimental).zip" % (NOMBRE, "Apple Silicon" if a.arq == "arm64" else "Intel"))
    if os.path.exists(fin):
        os.remove(fin)
    corre("ditto", "-c", "-k", "--sequesterRsrc", "--keepParent", app, fin)
    print("%s\n%s: %.0f MB" % (app, fin, os.path.getsize(fin) / 1e6))


if __name__ == "__main__":
    main()
