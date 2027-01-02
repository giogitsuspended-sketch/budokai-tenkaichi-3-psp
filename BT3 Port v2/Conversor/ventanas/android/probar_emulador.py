#!/usr/bin/env python3
"""Instala el APK x86_64 en un emulador, lo abre, comprueba que Python, NumPy, Pillow, FFmpeg y los procesos funcionan dentro, y guarda una foto.

    python probar_emulador.py <APK x86_64> [--sdk <SDK>] [--imagen "system-images;android-34;default;x86_64"] [--fotos <carpeta>]

Crea su propio emulador (bt3_prueba) y lo cierra al acabar. No convierte ningún disco."""
import argparse, os, re, subprocess, sys, time

p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
p.add_argument("apk")
p.add_argument("--sdk", default=os.environ.get("ANDROID_HOME"))
p.add_argument("--imagen", default="system-images;android-34;default;x86_64")
p.add_argument("--fotos", default=".")
a = p.parse_args()
win = os.name == "nt"
adb = [os.path.join(a.sdk, "platform-tools", "adb" + (".exe" if win else "")), "-s", "emulator-5584"]
avd = os.path.join(a.sdk, "cmdline-tools", "latest", "bin", "avdmanager" + (".bat" if win else ""))
PAQUETE = "psp.bt3.conversor"


def orden(*x, bien=True, **k):
    r = subprocess.run(adb + list(x), stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=600, **k)
    if bien and r.returncode:
        sys.exit("adb %s: %s" % (" ".join(x), r.stdout.decode(errors="replace")))
    return r.stdout


def foto(n):
    with open(os.path.join(a.fotos, n), "wb") as f:
        f.write(orden("exec-out", "screencap", "-p"))


os.makedirs(a.fotos, exist_ok=True)
crear = [avd, "create", "avd", "--force", "--name", "bt3_prueba", "--package", a.imagen, "--device", "pixel_6"]
# los .bat parten por el punto y coma lo que no va entre comillas
subprocess.run(" ".join('"%s"' % x for x in crear) if win else crear, input=b"no\n", check=True)
emulador = subprocess.Popen([os.path.join(a.sdk, "emulator", "emulator" + (".exe" if win else "")), "-avd", "bt3_prueba", "-port", "5584", "-no-window", "-no-audio", "-no-boot-anim",
                             "-no-snapshot", "-gpu", "swiftshader_indirect", "-memory", "4096"])
try:
    t = time.time()
    while orden("shell", "getprop", "sys.boot_completed", bien=False).strip() != b"1":
        if time.time() - t > 900 or emulador.poll() is not None:
            sys.exit("el emulador no arranca")
        time.sleep(5)
    orden("install", "-r", "-g", a.apk)
    orden("logcat", "-c")
    orden("shell", "am", "start", "-W", "-n", PAQUETE + "/.Ventana", "--ez", "comprobar", "true")
    fin, t = None, time.time()
    while not fin and time.time() - t < 900:
        time.sleep(5)
        log = orden("logcat", "-d", "-s", "BT3:V", "AndroidRuntime:E", "chromium:V").decode(errors="replace")
        fin = re.search(r"fin: (\{.*\})|FATAL EXCEPTION", log)
    foto("emulador.png")
    with open(os.path.join(a.fotos, "logcat.txt"), "w", encoding="utf-8") as f:
        f.write(log)
    print(log[-3000:])
    if not fin or '"como":"bien"' not in fin[0]:
        sys.exit("la comprobación dentro del emulador ha fallado")
    print("BIEN: el APK se instala, se abre y su Python funciona")
finally:
    orden("emu", "kill", bien=False)
    try:
        emulador.wait(60)
    except subprocess.TimeoutExpired:
        emulador.kill()
