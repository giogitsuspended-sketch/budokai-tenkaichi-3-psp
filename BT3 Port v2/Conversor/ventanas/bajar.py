"""Bajar un archivo de su sitio oficial y comprobar que es el de siempre. Lo usan montar_apk.py y montar_mac.py."""
import hashlib, os, sys, urllib.request


def bajar(url, suma, carpeta):
    n = os.path.join(carpeta, url.split("/")[-1].replace("%2B", "+"))
    if not os.path.exists(n):
        os.makedirs(carpeta, exist_ok=True)
        print("bajando " + url, flush=True)
        with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "build-script"}), timeout=120) as f, open(n + ".parte", "wb") as g:
            while b := f.read(1 << 20):
                g.write(b)
        os.replace(n + ".parte", n)
    with open(n, "rb") as f:
        x = hashlib.sha256(f.read()).hexdigest()
    if x != suma:
        os.remove(n)
        sys.exit("la suma de %s no es la esperada: %s" % (n, x))
    return n
