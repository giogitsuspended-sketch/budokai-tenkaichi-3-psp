#!/usr/bin/env python3
"""El APK del conversor, sin Gradle. En Windows, Linux o Mac, con Python 3.10 o posterior.

    python montar_apk.py --abi arm64-v8a [--sdk <SDK de Android>] [--java <JDK>] [--clave <almacén de depuración>] [--salida <carpeta>] [--obra <carpeta>]
                          [--actualizacion <BT3-PSP-Update.zip>]

Hacen falta el SDK (platforms;android-34, build-tools;35.0.0 y ndk;27.3.13750724, con sus licencias aceptadas) y un JDK 17. Baja Python, NumPy, Pillow y FreeType de
sus sitios oficiales y comprueba sus sumas. arm64-v8a es para los teléfonos; x86_64, para el emulador. La firma es de depuración: vale para instalarlo a mano, no
para una tienda. Con --sin-sdk hace todo lo que se puede sin el SDK y no sale ningún APK.

BT3-PSP-Update.zip es la versión que usa el actualizador de la aplicación cuando no puede mirar en GitHub: por defecto, el que haya al lado de paquete.zip; si no hay, el
APK no lo lleva. El de x86_64 es depurable, y solo él deja cambiar por intent la dirección donde busca versiones (también http, a un servidor del PC):
    adb shell am start -n psp.bt3.conversor/.Ventana --es api http://10.0.2.2:8000/releases.json"""
import argparse, glob, hashlib, json, os, re, shutil, subprocess, sys, tarfile, zipfile

AQUI = os.path.dirname(os.path.abspath(__file__))
RAIZ = os.path.dirname(AQUI)
sys.path.insert(0, RAIZ)
from bajar import bajar  # noqa: E402

PAQUETE, VERSION, CODIGO = "psp.bt3.conversor", "1.0", 1
MINIMO, OBJETIVO, PLATAFORMA = 26, 34, "android-34"
TRIPLE = {"arm64-v8a": "aarch64-linux-android", "x86_64": "x86_64-linux-android"}
RUEDA = {"arm64-v8a": "arm64_v8a", "x86_64": "x86_64"}
CHAQUOPY = "https://repo.maven.apache.org/maven2/com/chaquo/python/target/3.13.16-0/target-3.13.16-0-"
SUMAS = {
    "chaquopy_libjpeg-1.5.3-1-py3-none-android_21_arm64_v8a.whl": "5555be57a2633fb5a3c0c810e89c8b705c471e3dabd95aa596fc7fdd48322728",
    "chaquopy_libjpeg-1.5.3-1-py3-none-android_21_x86_64.whl": "0ae61fe258eb17a34e66fb6b1c233eb6c5e6a8854e0900a1806422e9f5625a86",
    "freetype-2.13.3.tar.xz": "0550350666d427c74daeb85d5ac7bb353acba5f76956395995311a9c6f063289",
    "numpy-2.6.0-cp313-cp313-android_24_arm64_v8a.whl": "5338a9683a3efcfaec6255298b47e6c10d4fa46206cd8550732416601634c4d3",
    "numpy-2.6.0-cp313-cp313-android_24_x86_64.whl": "be6cffae822d226b6f7b8c3fdd8dc106df3c1eb00e12bf0d0c194932ab66e075",
    "pillow-11.0.0-0-cp313-cp313-android_24_arm64_v8a.whl": "0d380685ae11d55ab6ac8152b1eb79999913c458f412fa50d7cc9157558bd174",
    "pillow-11.0.0-0-cp313-cp313-android_24_x86_64.whl": "5a9a22a405d55126efa6dad46d700e118ec2ff177d9a793050336d54fc0ed55b",
    "target-3.13.16-0-arm64-v8a.zip": "fae8cfd4d3910b6f978b22279fe820c0c6ba49d0ea20f7b106aa6130f1c8f355",
    "target-3.13.16-0-stdlib-pyc.zip": "170942687a810350589202a65b4ee3b4b4c6344c5ddd750cdef35ab6cb727066",
    "target-3.13.16-0-x86_64.zip": "77a6a3325aff0a171c36c11c8c3b2204a53783a3d42c29cff10a5ddecee5bfb6",
}
NUMPY = {  # el único NumPy oficial para Android, de pypi.org
    "arm64-v8a": "https://files.pythonhosted.org/packages/9a/a9/23a7d3d7db166f5aa556c91a8b9e0c524746be08421c1bb0f09b327714fc/numpy-2.6.0-cp313-cp313-android_24_arm64_v8a.whl",
    "x86_64": "https://files.pythonhosted.org/packages/01/b7/7c9dde557276008344dcb6ebf0cabda99fd65637bc58bc33211e7c4e26a9/numpy-2.6.0-cp313-cp313-android_24_x86_64.whl",
}
# de modules.cfg y docs/INSTALL.ANY de FreeType
FREETYPE = """base/ftsystem base/ftinit base/ftdebug base/ftbase base/ftbbox base/ftbdf base/ftbitmap base/ftcid base/ftfstype base/ftgasp base/ftglyph base/ftgxval
 base/ftmm base/ftotval base/ftpatent base/ftpfr base/ftstroke base/ftsynth base/fttype1 base/ftwinfnt bdf/bdf cff/cff cid/type1cid pcf/pcf pfr/pfr sfnt/sfnt truetype/truetype
 type1/type1 type42/type42 winfonts/winfnt smooth/smooth raster/raster sdf/sdf svg/svg autofit/autofit cache/ftcache gzip/ftgzip lzw/ftlzw bzip2/ftbzip2 gxvalid/gxvalid otvalid/otvalid
 psaux/psaux pshinter/pshinter psnames/psnames""".split()
FECHA = (2027, 1, 1, 0, 0, 0)


def corre(*orden, **k):
    print("  " + " ".join(os.path.basename(str(x)) if i == 0 else str(x) for i, x in enumerate(orden))[:200], flush=True)
    r = subprocess.run([str(x) for x in orden], **k)
    if r.returncode:
        sys.exit("ha fallado: " + str(orden[0]))
    return r


def meter(z, nombre, datos, comprimir=True):
    x = zipfile.ZipInfo(nombre, FECHA)
    x.external_attr, x.compress_type = 0o100644 << 16, zipfile.ZIP_DEFLATED if comprimir else zipfile.ZIP_STORED
    z.writestr(x, datos)


def paginas(nombre, b):
    """Las bibliotecas tienen que servir también en los teléfonos con páginas de memoria de 16 KB."""
    import struct
    ph, n = struct.unpack_from("<Q", b, 32)[0], struct.unpack_from("<H", b, 56)[0]
    for i in range(n):
        tipo, _f, _o, _v, _p, _fs, _ms, al = struct.unpack_from("<IIQQQQQQ", b, ph + 56 * i)
        if tipo == 1 and al % 0x4000:
            sys.exit("%s no está alineada a 16 KB (0x%x)" % (nombre, al))


def ultima(patron, que):
    x = sorted(glob.glob(patron), key=lambda r: [int(n) for n in re.findall(r"\d+", os.path.basename(r))])
    if not x:
        sys.exit("falta %s: %s" % (que, patron))
    return x[-1]


def actualizacion(f):
    """BT3-PSP-Update.zip, si está entero."""
    with open(f, "rb") as h:
        b = h.read()
    with zipfile.ZipFile(f) as z:
        m = json.loads(z.read("actualizacion.json"))
        if m["formato"] != 1 or any(hashlib.sha256(z.read(n)).hexdigest() != s for n, s in m["sumas"].items()):
            sys.exit("no es un paquete de hacer_paquete.py, o está dañado: " + f)
    print("dentro va la versión %s del juego, para actualizar sin conexión" % m["version"])
    return b


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--abi", choices=TRIPLE, default="arm64-v8a")
    p.add_argument("--sdk", default=os.environ.get("ANDROID_HOME") or os.environ.get("ANDROID_SDK_ROOT"))
    p.add_argument("--java", default=os.environ.get("JAVA_HOME"))
    p.add_argument("--clave")
    p.add_argument("--obra", default=os.path.join(RAIZ, "obra"))
    p.add_argument("--salida", default=os.path.join(RAIZ, "salida"))
    p.add_argument("--actualizacion", help="BT3-PSP-Update.zip")
    p.add_argument("--sin-sdk", metavar="COMPILADOR", help="para probar este guion: compila con esa orden, y no hace el APK")
    a = p.parse_args()
    exe = ".exe" if os.name == "nt" else ""
    obra, baja = os.path.join(os.path.abspath(a.obra), a.abi), os.path.join(os.path.abspath(a.obra), "descargas")
    shutil.rmtree(obra, ignore_errors=True)
    os.makedirs(obra)
    B = lambda url: bajar(url, SUMAS[url.split("/")[-1]], baja)  # noqa: E731
    if a.sin_sdk:
        cc = a.sin_sdk.split("|")
    else:
        if not a.sdk or not os.path.isdir(a.sdk):
            sys.exit("no encuentro el SDK de Android: dilo con --sdk o en ANDROID_HOME")
        ndk = ultima(os.path.join(a.sdk, "ndk", "27.*"), "el NDK 27")
        cc = [os.path.join(ultima(os.path.join(ndk, "toolchains", "llvm", "prebuilt", "*-x86_64"), "clang"), "bin", "clang" + exe), "--target=%s%d" % (TRIPLE[a.abi], MINIMO)]
    comun = cc + ["-O2", "-fPIC", "-Wl,-z,max-page-size=16384", "-Wl,--build-id=none", "-s"]

    print("== Bibliotecas", flush=True)
    jni = {}                # lo que va en lib/<abi>: bibliotecas y los dos programas, que solo ahí se pueden ejecutar
    with zipfile.ZipFile(B(CHAQUOPY + a.abi + ".zip")) as z:
        python = {n: z.read(n) for n in z.namelist() if not n.endswith("/")}
    for n in ("libpython3.13.so", "libcrypto_python.so", "libssl_python.so"):
        jni[n] = python["jniLibs/%s/%s" % (a.abi, n)]
    with open(os.path.join(obra, "libpython3.13.so"), "wb") as f:
        f.write(jni["libpython3.13.so"])
    corre(*comun, "-fPIE", "-pie", "-Wl,-rpath,$ORIGIN", "-o", os.path.join(obra, "libbt3python.so"), os.path.join(AQUI, "c", "python.c"), "-L" + obra, "-lpython3.13",
          *(["-Wl,--allow-shlib-undefined"] if a.sin_sdk else []))
    with tarfile.open(B("https://download.savannah.gnu.org/releases/freetype/freetype-2.13.3.tar.xz")) as t:
        t.extractall(obra, filter="data")
    ft = os.path.join(obra, "freetype-2.13.3")
    corre(*comun, "-shared", "-DFT2_BUILD_LIBRARY", "-I" + os.path.join(ft, "include"), "-Wl,-soname,libfreetype.so", "-o", os.path.join(obra, "libfreetype.so"),
          *(os.path.join(ft, "src", *x.split("/")) + ".c" for x in FREETYPE))
    for n in ("libbt3python.so", "libfreetype.so"):
        with open(os.path.join(obra, n), "rb") as f:
            jni[n] = f.read()
    with zipfile.ZipFile(B("https://chaquo.com/pypi-13.1/chaquopy-libjpeg/chaquopy_libjpeg-1.5.3-1-py3-none-android_21_%s.whl" % RUEDA[a.abi])) as z:
        jni["libjpeg_chaquopy.so"] = z.read("chaquopy/lib/libjpeg_chaquopy.so")
    with zipfile.ZipFile(os.path.join(AQUI, "ffmpeg", "ffmpeg-%s.zip" % a.abi)) as z:
        jni["libffmpeg.so"] = z.read("ffmpeg")

    print("== Python, NumPy, Pillow y el conversor", flush=True)
    motor, sitio = {}, "python/lib/python3.13/"
    with zipfile.ZipFile(B(CHAQUOPY + "stdlib-pyc.zip")) as z:
        motor.update({sitio + n: z.read(n) for n in z.namelist() if not n.endswith("/") and not n.startswith(("test/", "idlelib/", "tkinter/", "turtledemo/"))})
    dyn = "lib-dynload/%s/" % a.abi
    motor.update({sitio + "lib-dynload/" + n[len(dyn):]: d for n, d in python.items() if n.startswith(dyn) and "sqlite" not in n and "xx" not in n})
    for url in (NUMPY[a.abi], "https://chaquo.com/pypi-13.1/pillow/pillow-11.0.0-0-cp313-cp313-android_24_%s.whl" % RUEDA[a.abi]):
        with zipfile.ZipFile(B(url)) as z:
            motor.update({sitio + "site-packages/" + n: z.read(n) for n in z.namelist() if not n.endswith(("/", ".pyi", ".h", ".a"))})
    for r, ds, fs in os.walk(os.path.join(AQUI, "python")):
        ds[:] = [d for d in ds if d != "__pycache__"]
        for n in fs:
            with open(os.path.join(r, n), "rb") as f:
                motor[sitio + "site-packages/" + os.path.relpath(os.path.join(r, n), os.path.join(AQUI, "python")).replace(os.sep, "/")] = f.read()
    with zipfile.ZipFile(os.path.join(RAIZ, "paquete.zip")) as z:
        motor.update({n: z.read(n) for n in z.namelist() if not n.endswith("/")})
    extraccion = "app/RemakePSPAlpha/Scripts/extraccion/"
    for n, sale in (("rapido", extraccion), ("suavizar_vag", extraccion), ("distancias", sitio + "site-packages/scipy/")):
        c = os.path.join(AQUI, "c", "distancias.c")
        if n != "distancias":
            c = os.path.join(obra, n + ".c")
            with open(c, "wb") as f:
                f.write(motor[extraccion + n + ".c"])
        so = os.path.join(obra, n + ".so")
        corre(*comun, "-ffp-contract=off", "-shared", "-o", so, c, "-lm")
        with open(so, "rb") as f:
            motor[sale + ("" if n == "distancias" else "lib") + n + ".so"] = f.read()
    for n, d in list(jni.items()) + list(motor.items()):
        # solo las del teléfono (ELF de 64 bits para ARM): en el paquete van también los complementos de la PSP
        if d[:5] == b"\x7fELF\2" and d[18:20] == b"\xb7\0" and n != "libffmpeg.so" and a.abi == "arm64-v8a" and not a.sin_sdk:
            paginas(n, d)

    assets = os.path.join(obra, "assets")
    shutil.copytree(os.path.join(RAIZ, "interfaz"), os.path.join(assets, "interfaz"))
    with zipfile.ZipFile(os.path.join(assets, "motor.zip"), "w") as z:
        for n in sorted(motor):
            meter(z, n, motor[n])
    suya = a.actualizacion or os.path.join(RAIZ, "BT3-PSP-Update.zip")
    if a.actualizacion or os.path.exists(suya):
        with open(os.path.join(assets, "BT3-PSP-Update.zip"), "wb") as f:
            f.write(actualizacion(suya))
    else:
        print("AVISO: no hay BT3-PSP-Update.zip: sin conexión, la aplicación no podrá actualizar")
    print("motor.zip: %d archivos, %.0f MB" % (len(motor), os.path.getsize(os.path.join(assets, "motor.zip")) / 1e6))
    if a.sin_sdk:
        os.makedirs(os.path.join(obra, "lib"))
        for n, d in jni.items():
            with open(os.path.join(obra, "lib", n), "wb") as f:
                f.write(d)
        return print("Sin SDK: no hay APK. Está en " + obra)

    print("== El APK", flush=True)
    java = os.path.join(a.java, "bin") if a.java else os.path.dirname(shutil.which("javac") or "")
    javac, keytool, jvm = (os.path.join(java, x + exe) for x in ("javac", "keytool", "java"))
    bt, plataforma = ultima(os.path.join(a.sdk, "build-tools", "35.*"), "build-tools 35"), os.path.join(a.sdk, "platforms", PLATAFORMA, "android.jar")
    for x in (javac, plataforma):
        if not os.path.exists(x):
            sys.exit("falta " + x)
    apk, res, gen, clases = (os.path.join(obra, x) for x in ("base.apk", "res.zip", "gen", "clases"))
    os.makedirs(gen)
    os.makedirs(clases)
    corre(os.path.join(bt, "aapt2" + exe), "compile", "--dir", os.path.join(AQUI, "res"), "-o", res)
    depurable, manifiesto = a.abi == "x86_64", os.path.join(AQUI, "AndroidManifest.xml")
    if depurable:           # el servidor de prueba del PC va sin https
        with open(manifiesto, encoding="utf-8") as f:
            t = f.read()
        manifiesto = os.path.join(obra, "AndroidManifest.xml")
        with open(manifiesto, "w", encoding="utf-8") as f:
            f.write(t.replace("<application ", '<application android:usesCleartextTraffic="true" ', 1))
    corre(os.path.join(bt, "aapt2" + exe), "link", "-o", apk, "-I", plataforma, "--manifest", manifiesto, "--java", gen, "-A", assets, "-0", "zip", "-0", "ttf",
          "--min-sdk-version", MINIMO, "--target-sdk-version", OBJETIVO, "--version-code", CODIGO, "--version-name", VERSION, *(["--debug-mode"] if depurable else []), res)
    fuentes = glob.glob(os.path.join(AQUI, "java", "**", "*.java"), recursive=True) + glob.glob(os.path.join(gen, "**", "*.java"), recursive=True)
    corre(javac, "-nowarn", "-encoding", "UTF-8", "--release", "8", "-classpath", plataforma, "-d", clases, *fuentes)
    corre(jvm, "-cp", os.path.join(bt, "lib", "d8.jar"), "com.android.tools.r8.D8", "--release", "--min-api", MINIMO, "--lib", plataforma, "--output", obra,
          *glob.glob(os.path.join(clases, "**", "*.class"), recursive=True))
    with zipfile.ZipFile(apk, "a") as z, open(os.path.join(obra, "classes.dex"), "rb") as f:
        meter(z, "classes.dex", f.read())
        for n in sorted(jni):
            meter(z, "lib/%s/%s" % (a.abi, n), jni[n])
    os.makedirs(a.salida, exist_ok=True)
    clave = a.clave or os.path.join(os.path.abspath(a.obra), "depuracion.keystore")
    if not os.path.exists(clave):
        corre(keytool, "-genkeypair", "-keystore", clave, "-storepass", "android", "-keypass", "android", "-alias", "androiddebugkey", "-keyalg", "RSA", "-keysize", "2048",
              "-validity", "10000", "-dname", "CN=Android Debug,O=Android,C=US")
    fin, alineado = os.path.join(os.path.abspath(a.salida), "BT3 PSP Converter - %s.apk" % ("Android (experimental)" if a.abi == "arm64-v8a" else "emulador x86_64")), os.path.join(obra, "alineado.apk")
    corre(os.path.join(bt, "zipalign" + exe), "-f", "-p", "4", apk, alineado)
    firmar = [jvm, "-jar", os.path.join(bt, "lib", "apksigner.jar")]
    corre(*firmar, "sign", "--ks", clave, "--ks-pass", "pass:android", "--out", fin, alineado)
    if os.path.exists(fin + ".idsig"):
        os.remove(fin + ".idsig")
    corre(*firmar, "verify", "--print-certs", fin)
    corre(os.path.join(bt, "aapt2" + exe), "dump", "badging", fin, stdout=subprocess.DEVNULL)
    print("%s: %.0f MB" % (fin, os.path.getsize(fin) / 1e6))


if __name__ == "__main__":
    main()
