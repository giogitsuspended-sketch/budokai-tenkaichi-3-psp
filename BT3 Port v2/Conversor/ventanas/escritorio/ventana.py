#!/usr/bin/env python3
"""El conversor con ventana, para Mac (y en Windows para probarlo): la interfaz de `interfaz/` dentro de pywebview.

    python ventana.py [--app <carpeta con Conversor>] [--ajustes <carpeta>]

Llama a convertir.py en otro proceso, igual que la ventana de Windows, y le pasa sus líneas a la interfaz. En <carpeta de trabajo> quedan «Finished game»,
«BT3 working files» (para seguir si se corta) y log.txt, como con lanzador.py."""
import argparse, json, locale, os, signal, subprocess, sys, threading

AQUI = os.path.dirname(os.path.abspath(__file__))
MAC, WINDOWS = sys.platform == "darwin", os.name == "nt"
NOMBRE = "BT3 PSP Converter"
IDIOMAS = ("en", "es", "pt", "de", "fr", "ru", "ja", "hi")
DISCOS = "ISO (*.iso;*.bin;*.img)"


def idioma_del_sistema():
    x = os.environ.get("LC_ALL") or os.environ.get("LANG") or ""
    if MAC:             # una aplicación abierta desde el Finder no tiene LANG
        try:
            s = subprocess.run(["defaults", "read", "-g", "AppleLanguages"], capture_output=True, text=True, timeout=5).stdout
            x = next((l.strip(' ",') for l in s.splitlines() if l.strip(' ",()')), x)
        except (OSError, subprocess.SubprocessError):
            pass
    elif WINDOWS:
        import ctypes
        x = locale.windows_locale.get(ctypes.windll.kernel32.GetUserDefaultUILanguage(), x)
    x = x[:2].lower()
    return x if x in IDIOMAS else "en"


class Conversor:
    """Lo que no depende de la ventana. `decir` recibe cada mensaje para la interfaz."""
    def __init__(self, app, ajustes, decir):
        self.app, self.decir, self.en = app, decir, os.path.join(ajustes, "settings.json")
        self.h, self.parado, self.ultima, self.cerrojo = None, False, "", threading.Lock()
        self.a = {"idioma": idioma_del_sistema(), "disco": "", "salida": os.path.join(os.path.expanduser("~"), "BT3 PSP"), "psp": "", "iso": False, "zip": False}
        try:
            with open(self.en, encoding="utf-8") as f:
                self.a.update({k: v for k, v in json.load(f).items() if k in self.a and isinstance(v, type(self.a[k]))})
        except (OSError, ValueError, AttributeError):
            pass
        if not os.path.exists(self.a["disco"]):
            self.a["disco"] = ""
        if not os.path.isdir(self.a["psp"]):
            self.a["psp"] = ""

    def poner(self, **k):
        self.a.update(k)
        try:
            os.makedirs(os.path.dirname(self.en), exist_ok=True)
            with open(self.en + ".nuevo", "w", encoding="utf-8") as f:
                json.dump(self.a, f, ensure_ascii=False)
            os.replace(self.en + ".nuevo", self.en)
        except OSError:
            pass

    def juego(self):
        return os.path.join(self.a["salida"], "Finished game")

    def estado(self):
        self.decir(dict(self.a, tipo="estado", so="mac" if MAC else "windows", trabajando=self.h is not None,
                        hay=os.path.isfile(os.path.join(self.juego(), "PSP", "GAME", "BudokaiTenkaichi 3", "EBOOT.PBP"))))
        if self.h is not None and self.ultima:
            self.decir({"tipo": "linea", "texto": self.ultima})

    def convertir(self, op):
        with self.cerrojo:
            if self.h is not None:
                return
            self.poner(iso=bool(op.get("iso")), zip=bool(op.get("zip")))
            a, base = self.a, self.a["salida"]
            python = os.environ.get("BT3_PYTHON") or sys.executable
            orden = [python, "-B", "-X", "utf8", os.path.join(self.app, "Conversor", "convertir.py"), "juego", "--disco", a["disco"],
                     "--salida", self.juego(), "--trabajo", os.path.join(base, "BT3 working files"), "--idioma", a["idioma"]]
            orden += (["--psp", a["psp"]] if a["psp"] else []) + [n for n, x in (("--iso", a["iso"]), ("--zip", a["zip"]), ("--de-cero", op.get("deCero"))) if x]
            if MAC:
                orden = ["/usr/bin/caffeinate", "-i"] + orden       # que no se duerma a medias
            # en un grupo propio: al parar se cierran también los exportadores
            suyo = {"creationflags": subprocess.CREATE_NO_WINDOW} if WINDOWS else {"start_new_session": True}
            try:
                os.makedirs(base, exist_ok=True)
                log = open(os.path.join(base, "log.txt"), "w", encoding="utf-8")
                self.parado, self.ultima = False, ""
                self.h = subprocess.Popen(orden, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, encoding="utf-8", errors="replace", **suyo)
            except OSError as e:
                return self.decir({"tipo": "fin", "como": "mal", "texto": str(e)})
        threading.Thread(target=self._seguir, args=(self.h, log), daemon=True).start()

    def _seguir(self, h, log):
        mal = fin = ""
        with log:
            for l in h.stdout:
                l = l.rstrip()
                print(l, file=log, flush=True)
                if l.startswith("@P "):
                    self.ultima = l
                    self.decir({"tipo": "linea", "texto": l})
                elif l.startswith("@ERROR "):
                    mal = l[7:]
                elif l.startswith("@FIN "):
                    fin = l[5:]
        bien = h.wait() == 0 and fin
        self.h = None
        self.decir({"tipo": "fin", "como": "bien" if bien else "parado" if self.parado else "mal", "texto": fin if bien else mal})

    def parar(self):
        h = self.h
        if h is None:
            return
        self.parado = True
        try:
            if WINDOWS:
                subprocess.run(["taskkill", "/T", "/F", "/PID", str(h.pid)], capture_output=True, creationflags=subprocess.CREATE_NO_WINDOW)
            else:
                os.killpg(h.pid, signal.SIGTERM)
        except OSError:
            pass


class Api:
    """Lo que puede pedir la interfaz. pywebview enseña a la página todo lo que no empiece por guion bajo."""
    def __init__(self):
        self._v = self._c = None

    def pedir(self, accion, dato=""):
        import webview
        dato, c, v = json.loads(dato) if dato else None, self._c, self._v
        carpeta = lambda d: (v.create_file_dialog(webview.FileDialog.FOLDER, directory=d if os.path.isdir(d) else "") or [""])[0]  # noqa: E731
        if accion == "disco":
            r = v.create_file_dialog(webview.FileDialog.OPEN, file_types=(DISCOS, "* (*.*)"))
            if r:
                c.poner(disco=r[0])
        elif accion == "salida":
            r = carpeta(c.a["salida"])
            if r:
                c.poner(salida=r)
        elif accion == "psp":           # cancelar la quita
            c.poner(psp=carpeta("/Volumes" if MAC else ""))
        elif accion == "idioma" and dato in IDIOMAS:
            c.poner(idioma=dato)
        elif accion == "convertir":
            return c.convertir(dato or {})
        elif accion == "parar":
            return c.parar()
        elif accion == "abrir":
            d = os.path.join(c.juego(), "PSP", "GAME")
            return os.startfile(d) if WINDOWS else subprocess.Popen(["open", d]) and None
        c.estado()


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--app", default=os.path.join(AQUI, "app"))
    p.add_argument("--interfaz", default=os.path.join(AQUI, "interfaz"))
    p.add_argument("--ajustes", default=os.path.join(os.path.expanduser("~"), "Library", "Application Support", NOMBRE) if MAC else os.path.join(AQUI, "ajustes"))
    p.add_argument("--comprobar", metavar="ARCHIVO", help="abre la ventana, apunta en ARCHIVO lo que enseña y se cierra (la prueba de GitHub Actions)")
    a = p.parse_args()
    import webview
    api = Api()
    v = api._v = webview.create_window(NOMBRE + " (experimental)", os.path.join(a.interfaz, "index.html"), js_api=api, width=960, height=680, min_size=(420, 560), background_color="#2f86d8")
    # ensure_ascii: U+2028 no vale dentro de un texto de JavaScript
    api._c = Conversor(a.app, a.ajustes, lambda m: v.evaluate_js("desdeApp(%s)" % json.dumps(m)))

    def cerrar():
        api._c.decir = lambda m: None        # ya no hay página a la que decírselo
        api._c.parar()
    v.events.closing += cerrar

    def comprobar():
        import time
        x = {}
        for _ in range(60):
            time.sleep(0.5)
            x = v.evaluate_js("({filas: [...document.querySelectorAll('.fila')].filter(b => !b.hidden).map(b => b.innerText), texto: document.getElementById('texto').innerText, idioma: document.documentElement.lang})") or {}
            if x.get("texto"):
                break
        with open(a.comprobar, "w", encoding="utf-8") as f:
            json.dump(x, f, ensure_ascii=False, indent=1)
        time.sleep(float(os.environ.get("BT3_ESPERA", "0")))
        v.destroy()
    webview.start(*([comprobar] if a.comprobar else []))


if __name__ == "__main__":
    main()
