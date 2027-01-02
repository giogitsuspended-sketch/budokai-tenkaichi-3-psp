#!/usr/bin/env python3
"""El conversor sin ventana, para la consola de Windows, Mac y Android (Termux). Pregunta lo que hace falta y llama a convertir.py.

    python3 lanzador.py
    python3 lanzador.py --disco <ISO o carpeta> [--base <carpeta>] [--psp <unidad>] [--zip] [--iso] [--de-cero] [--idioma es]

Con --disco no pregunta nada. En <base> quedan «Finished game» (el juego), «BT3 working files» (para seguir si se corta) y log.txt."""
import argparse, locale, os, shlex, shutil, subprocess, sys

AQUI = os.path.dirname(os.path.abspath(__file__))
WINDOWS = os.name == "nt"
ANDROID = "com.termux" in os.environ.get("PREFIX", "") or hasattr(sys, "getandroidapilevel")
IDIOMAS = ("en", "es", "pt", "de", "fr", "ru", "ja", "hi")
JUEGO = "BudokaiTenkaichi 3"
GB_ANDROID = 11         # sin enlaces entre archivos, el juego ocupa dos veces mientras se hace, y luego la copia en Descargas

# lo que dice, además de en español e inglés: pt, de, fr, ru, ja, hi
OTROS = ("pt", "de", "fr", "ru", "ja", "hi")
TEXTOS = {
    'No access to Download: run termux-setup-storage. The game is in ': ("Sem acesso a Download: execute termux-setup-storage. O jogo está em ", "Kein Zugriff auf Download: Führe termux-setup-storage aus. Das Spiel ist in ", "Pas d'accès à Download : lance termux-setup-storage. Le jeu est dans ", "Нет доступа к Download: выполните termux-setup-storage. Игра находится в ", "Downloadにアクセスできません。termux-setup-storageを実行してください。ゲームの場所： ", "Download तक पहुँच नहीं है: termux-setup-storage चलाएँ। गेम यहाँ है: "),
    'Copying the game to ': ("Copiando o jogo para ", "Das Spiel wird kopiert nach ", "Copie du jeu dans ", "Копирование игры в ", "ゲームをコピー中： ", "गेम यहाँ कॉपी हो रहा है: "),
    "It couldn't all be copied: ": ("Não foi possível copiar tudo: ", "Nicht alles konnte kopiert werden: ", "Tout n'a pas pu être copié : ", "Не удалось скопировать всё: ", "すべてをコピーできませんでした： ", "सब कुछ कॉपी नहीं हो सका: "),
    'EXPERIMENTAL: it may fail.': ("EXPERIMENTAL: pode falhar.", "EXPERIMENTELL: Es kann fehlschlagen.", "EXPÉRIMENTAL : ça peut échouer.", "ЭКСПЕРИМЕНТАЛЬНО: возможны сбои.", "試験版：失敗することがあります。", "प्रायोगिक: यह विफल हो सकता है।"),
    'Your PS2 disc (USA, SLUS-21678): drag its ISO or folder here, or type its path.': ("Seu disco de PS2 (USA, SLUS-21678): arraste a ISO ou a pasta para cá, ou digite o caminho.", "Deine PS2-Disc (USA, SLUS-21678): Zieh die ISO oder ihren Ordner hierher oder gib den Pfad ein.", "Ton disque PS2 (USA, SLUS-21678) : glisse ici son ISO ou son dossier, ou écris son chemin.", "Ваш диск PS2 (США, SLUS-21678): перетащите сюда ISO или папку либо введите путь.", "PS2のディスク（USA版、SLUS-21678）：ISOかフォルダーをここにドラッグするか、パスを入力してください。", "आपकी PS2 डिस्क (USA, SLUS-21678): ISO या फ़ोल्डर यहाँ खींचें, या उसका पथ लिखें।"),
    'The PSP memory card, to copy the game to it (or Enter to keep it only here).': ("O cartão do PSP, para copiar o jogo (ou Enter para deixá-lo só aqui).", "Die Speicherkarte der PSP, um das Spiel darauf zu kopieren (oder Enter, um es nur hier zu lassen).", "La carte mémoire de la PSP, pour y copier le jeu (ou Entrée pour le garder seulement ici).", "Карта памяти PSP, чтобы скопировать на неё игру (или Enter, чтобы оставить только здесь).", "ゲームをコピーするPSPのメモリーカード（ここだけに残すならEnter）。", "PSP का मेमोरी कार्ड, गेम उसमें कॉपी करने के लिए (या केवल यहीं रखने के लिए Enter)।"),
    'The phone needs %d GB free.': ("O telefone precisa de %d GB livres.", "Das Telefon braucht %d GB freien Speicher.", "Il faut %d Go libres sur le téléphone.", "На телефоне нужно %d ГБ свободного места.", "スマホに%d GBの空きが必要です。", "फ़ोन में %d GB खाली जगह चाहिए।"),
    'Stopped. Run it again to carry on from there.': ("Parado. Execute de novo para continuar de onde parou.", "Angehalten. Starte es noch einmal, um dort weiterzumachen.", "Arrêté. Relance-le pour reprendre où il en était.", "Остановлено. Запустите снова, чтобы продолжить с этого места.", "停止しました。もう一度実行すると続きから始まります。", "रुक गया। वहीं से जारी रखने के लिए फिर से चलाएँ।"),
    'it closed before finishing': ("fechou antes de terminar", "es wurde vor dem Ende geschlossen", "il s'est fermé avant la fin", "программа закрылась до завершения", "終わる前に閉じました", "पूरा होने से पहले बंद हो गया"),
    'The details are in ': ("Os detalhes estão em ", "Die Details stehen in ", "Les détails sont dans ", "Подробности в ", "詳細： ", "विवरण यहाँ है: "),
    'Done: ': ("Pronto: ", "Fertig: ", "Terminé : ", "Готово: ", "完了： ", "हो गया: "),
    "It contains data from your disc: don't share it.": ("Contém dados do seu disco: não compartilhe.", "Es enthält Daten deiner Disc: Gib es nicht weiter.", "Il contient des données de ton disque : ne le partage pas.", "Содержит данные с вашего диска: не распространяйте.", "あなたのディスクのデータが入っています。共有しないでください。", "इसमें आपकी डिस्क का डेटा है: इसे साझा न करें।"),
}


def idioma():
    x = os.environ.get("LC_ALL") or os.environ.get("LANG") or ""
    if WINDOWS or not x or x.startswith("C"):
        try:
            x = locale.getlocale()[0] or x
        except ValueError:
            pass
    x = {"spanish": "es", "portuguese": "pt", "german": "de", "french": "fr", "russian": "ru", "japanese": "ja", "hindi": "hi"}.get(
        x.split("_")[0].lower(), x[:2].lower())
    return x if x in IDIOMAS else "en"


def ruta(texto):
    """Una ruta escrita, o arrastrada a la ventana: entre comillas, o con barras delante de los espacios."""
    texto = texto.strip()
    if not WINDOWS and not os.path.exists(os.path.expanduser(texto)):
        try:
            texto = " ".join(shlex.split(texto))
        except ValueError:
            pass
    return os.path.expanduser(texto.strip("\"'"))


def pregunta(texto, vale, opcional=False):
    while True:
        r = input(texto + "\n> ")
        if opcional and not r.strip():
            return None
        r = ruta(r)
        if r and vale(r):
            return os.path.abspath(r)
        print("?? " + r)


def copiar_a_android(juego, t):
    """De la carpeta de Termux, que no ven las demás aplicaciones, a Descargas."""
    fuera = os.path.expanduser("~/storage/shared/Download")
    if not os.path.isdir(fuera):
        print(t("No hay permiso para Descargas: ejecuta termux-setup-storage. El juego está en ", "No access to Download: run termux-setup-storage. The game is in ") + juego)
        return False
    d = os.path.join(fuera, "BT3 PSP", "PSP", "GAME", JUEGO)
    print(t("Copiando el juego a ", "Copying the game to ") + d)
    try:
        for r, _x, fs in os.walk(juego):
            c = os.path.normpath(os.path.join(d, os.path.relpath(r, juego)))
            os.makedirs(c, exist_ok=True)
            for f in fs:
                a = os.path.join(c, f)
                shutil.copyfile(os.path.join(r, f), a + ".parte")      # solo el contenido: esa memoria no deja poner fechas
                os.replace(a + ".parte", a)
    except OSError as e:
        print(t("No se ha podido copiar entero: ", "It couldn't all be copied: ") + str(e))
        return False
    return True


def main():
    for f in (sys.stdout, sys.stderr):
        f.reconfigure(encoding="utf-8", errors="replace")
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    for n in ("--disco", "--base", "--psp"):
        p.add_argument(n)
    for n in ("--zip", "--iso", "--de-cero"):
        p.add_argument(n, action="store_true")
    p.add_argument("--idioma", choices=IDIOMAS, default=idioma())
    a = p.parse_args()
    t = lambda es, en: es if a.idioma == "es" else TEXTOS[en][OTROS.index(a.idioma)] if a.idioma in OTROS else en  # noqa: E731

    print("Budokai Tenkaichi 3 -> PSP")
    if not WINDOWS:
        print(t("EXPERIMENTAL: puede fallar.", "EXPERIMENTAL: it may fail."))
    if not a.disco:
        a.disco = pregunta(t("Tu disco de PS2 (USA, SLUS-21678): arrastra aquí la ISO o su carpeta, o escribe su ruta.",
                             "Your PS2 disc (USA, SLUS-21678): drag its ISO or folder here, or type its path."), os.path.exists)
        if not ANDROID:
            a.psp = a.psp or pregunta(t("La tarjeta de la PSP, para copiarle el juego (o Intro para dejarlo solo aquí).",
                                        "The PSP memory card, to copy the game to it (or Enter to keep it only here)."), os.path.isdir, True)
    base = os.path.abspath(os.path.expanduser(a.base or os.path.join("~", "BT3 PSP")))
    salida, trabajo = os.path.join(base, "Finished game"), os.path.join(base, "BT3 working files")
    os.makedirs(base, exist_ok=True)
    if ANDROID and not os.path.isdir(trabajo) and shutil.disk_usage(base).free / 1e9 < GB_ANDROID:
        print(t("Hacen falta %d GB libres en el teléfono.", "The phone needs %d GB free.") % GB_ANDROID)
        return 1

    orden = [sys.executable, "-B", "-X", "utf8", os.path.join(AQUI, "convertir.py"), "juego", "--disco", os.path.abspath(a.disco),
             "--salida", salida, "--trabajo", trabajo, "--idioma", a.idioma]
    orden += ["--psp", a.psp] if a.psp else []
    orden += [n for n, x in (("--zip", a.zip), ("--iso", a.iso), ("--de-cero", a.de_cero)) if x]
    entorno = dict(os.environ)
    if ANDROID:
        entorno.setdefault("BT3_HILOS", "2")        # Android cierra las aplicaciones que gastan mucha memoria o abren muchos procesos
    registro, mal, fin, tty, ancho = os.path.join(base, "log.txt"), None, None, sys.stdout.isatty(), 0
    with open(registro, "w", encoding="utf-8") as log:
        h = subprocess.Popen(orden, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, env=entorno, encoding="utf-8", errors="replace")
        try:
            for l in h.stdout:
                l = l.rstrip()
                print(l, file=log, flush=True)
                if l.startswith("@P "):
                    _x, n, texto = (l + "  ").split(" ", 2)
                    texto = "%5.1f %%  %s" % (int(n) / 10, texto.strip().replace("|", " "))
                    if tty:         # siempre en la misma línea, que en un teléfono es estrecha
                        texto = texto[:max(20, shutil.get_terminal_size().columns - 1)]
                        print("\r" + texto.ljust(ancho), end="", flush=True)
                        ancho = len(texto)
                    else:
                        print(texto, flush=True)
                elif l.startswith("@ERROR "):
                    mal = l[7:]
                elif l.startswith("@FIN "):
                    fin = l[5:]
            codigo = h.wait()
        except KeyboardInterrupt:
            h.terminate()
            h.wait()
            print("\n" + t("Parado. Al repetirlo sigue por donde iba.", "Stopped. Run it again to carry on from there."))
            return 130

    print()
    if codigo or not fin:
        print("ERROR: " + (mal or t("se ha cerrado antes de acabar", "it closed before finishing")))
        print(t("Los detalles están en ", "The details are in ") + registro)
        return 1
    if ANDROID and not copiar_a_android(os.path.join(salida, "PSP", "GAME", JUEGO), t):
        return 1
    print(t("Hecho: ", "Done: ") + (os.path.join("Download", "BT3 PSP", "PSP", "GAME", JUEGO) if ANDROID else fin))
    print(t("Lleva datos de tu disco: no lo compartas.", "It contains data from your disc: don't share it."))
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (KeyboardInterrupt, EOFError):
        sys.exit(130)
