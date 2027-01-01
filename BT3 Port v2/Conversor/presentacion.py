#!/usr/bin/env python3
"""Lo que enseña la consola en su menú al ponerse sobre el juego: icono, imagen de presentación, fondo, música y vídeo. Cada cosa sale del disco (la
pantalla del título, su música y la intro) o de un archivo del usuario, de casi cualquier formato. Lo usa convertir.py. Escrito por Claude.

    icono    ICON0.PNG   144 x 80
    splash   PIC0.PNG    310 x 180, con transparencia, encima del fondo
    fondo    PIC1.PNG    480 x 272
    musica   SND0.AT3    ATRAC3 a 132 kb/s (atrac3.py), hasta SEGUNDOS_MUSICA, y se repite
    video    ICON1.PMF   144 x 80 a 29,97, H.264 sin sonido, en el lugar del icono, hasta SEGUNDOS_VIDEO"""
import hashlib, io, os, re, struct, subprocess

NOMBRES = {"icono": "ICON0.PNG", "splash": "PIC0.PNG", "fondo": "PIC1.PNG", "musica": "SND0.AT3", "video": "ICON1.PMF"}
TOPE = 500 * 1024               # lo que admite la consola en la música y en el vídeo
SEGUNDOS_MUSICA, SEGUNDOS_VIDEO = 29, 12
INTRO = 34                      # por dónde empieza el trozo de la intro que hace de vídeo
VERSION = 1                     # al cambiar cómo se hace algo: lo guardado de antes ya no vale


class NoVale(Exception):
    """El archivo que ha elegido el usuario no se puede leer. Lleva su ruta."""


def _png(im):
    b = io.BytesIO()
    im.save(b, "PNG", optimize=True)
    return b.getvalue()


def _llenar(im, ancho, alto):
    """Todo el hueco, sin deformar: se corta lo que sobra."""
    from PIL import ImageOps
    return ImageOps.fit(im, (ancho, alto), 1)


def _caber(im, ancho, alto):
    """Entera, en medio y con lo demás transparente."""
    from PIL import Image, ImageOps
    sal = Image.new("RGBA", (ancho, alto))
    im = ImageOps.contain(im.convert("RGBA"), (ancho, alto), 1)
    sal.paste(im, ((ancho - im.width) // 2, (alto - im.height) // 2))
    return sal


def imagen(que, ruta):
    from PIL import Image, ImageOps
    try:
        with Image.open(ruta) as im:
            im = ImageOps.exif_transpose(im).convert("RGBA")
    except Exception as e:
        raise NoVale(ruta) from e
    if que == "splash":
        return _png(_caber(im, 310, 180))
    negro = Image.new("RGBA", im.size, (0, 0, 0, 255))
    negro.alpha_composite(im)
    return _png(_llenar(negro.convert("RGB"), *((144, 80) if que == "icono" else (480, 272))))


def imagen_del_juego(que, dmenu):
    """De la pantalla del título, ya convertida por exportar_menu.py en `dmenu`."""
    from PIL import Image
    import exportar_menu as m
    if que == "icono":
        with open(os.path.join(dmenu, "icono_partida.png"), "rb") as f:
            return f.read()
    with open(os.path.join(dmenu, "a01c2_s01.bin"), "rb") as f:
        titulo = f.read()

    def textura(sub, i):
        base = m._base(titulo, (sub,))
        e = base + m.u32(titulo, base + 4) * 4 + i * 0x40
        return m._imagen(titulo, e, base + m.u32(titulo, e) * 4 + m.CABECERA, base + m.u32(titulo, e + 4) * 4 + m.CABECERA)
    if que == "fondo":
        sal = Image.new("RGBA", (480, 272), (96, 160, 224, 255))
        sal.alpha_composite(textura(10, 1).crop((0, 0, 512, 256)).resize((480, 272), Image.LANCZOS))
        return _png(sal.convert("RGB"))
    logo = textura(5, 0)
    logo = logo.crop(logo.getbbox())
    return _png(_caber(logo.resize((round(logo.width * 7 / 6 * 2), logo.height * 2), Image.LANCZOS), 310, 180))     # píxeles 4:3 de 512 x 448


def _ffmpeg(*orden, entra=None):
    return subprocess.run(["ffmpeg", "-v", "error", "-nostdin"] + [str(x) for x in orden], stdin=subprocess.DEVNULL if entra is None else None, input=entra,
                          stdout=subprocess.PIPE, stderr=subprocess.PIPE)


def musica(ruta):
    import numpy as np
    import atrac3
    r = _ffmpeg("-i", ruta, "-vn", "-t", SEGUNDOS_MUSICA, "-f", "s16le", "-ac", 2, "-ar", 44100, "-")
    x = np.frombuffer(r.stdout[:len(r.stdout) // 4 * 4], "<i2").reshape(-1, 2).astype(np.float64)
    if r.returncode != 0 or len(x) < 44100:
        raise NoVale(ruta)
    # al repetirse no da un golpe
    n = min(len(x) // 4, 44100)
    x = x[:len(x) // atrac3.CUADRO * atrac3.CUADRO].copy()
    x[-n:] *= np.linspace(1, 0, n)[:, None]
    x[:441] *= np.linspace(0, 1, 441)[:, None]
    return atrac3.codificar(x)


def _tiempos(ps):
    """El primer y el último tiempo de presentación del vídeo, en 1/90000 de segundo."""
    t = []
    for k in re.finditer(b"\0\0\1\xe0", ps):
        p = k.start()
        if ps[p + 6] & 0xC0 == 0x80 and ps[p + 7] & 0x80:
            b = ps[p + 9:p + 14]
            t.append((b[0] >> 1 & 7) << 30 | b[1] << 22 | b[2] >> 1 << 15 | b[3] << 7 | b[4] >> 1)
    return min(t), max(t) + 3003


def video(ruta, desde=0):
    for kbps in (260, 180, 110):
        r = _ffmpeg("-ss", desde, "-i", ruta, "-map", "0:v:0", "-t", SEGUNDOS_VIDEO, "-vf",
                    "fps=30000/1001,scale=144:80:force_original_aspect_ratio=increase:flags=lanczos,crop=144:80,setsar=1,format=yuv420p", "-c:v", "libx264", "-profile:v", "main",
                    "-level", "2.1", "-preset", "slow", "-b:v", "%dk" % kbps, "-maxrate", "%dk" % (kbps * 2), "-bufsize", "%dk" % kbps, "-g", 15, "-bf", 0, "-refs", 1,
                    "-x264-params", "aud=1:scenecut=0:open-gop=0:slices=1", "-an", "-muxpreload", 1, "-muxdelay", 0.7, "-packetsize", 2048,
                    "-muxrate", "10000k", "-f", "vob", "-")
        ps = r.stdout
        if r.returncode != 0 or b"\0\0\1\xe2" not in ps:
            raise NoVale(ruta)
        # FFmpeg numera el H.264 desde 0xE2, y la consola lo espera en 0xE0. Dentro del vídeo no puede salir: sería una unidad prohibida
        ps = bytearray(ps.replace(b"\0\0\1\xe2", b"\0\0\1\xe0"))
        for k in re.finditer(b"\0\0\1\xbb", bytes(ps)):       # y en la lista de pistas de cada cabecera
            p, fin = k.start() + 12, k.start() + 6 + int.from_bytes(ps[k.start() + 4:k.start() + 6], "big")
            for q in range(p, fin, 3):
                if ps[q] == 0xE2:
                    ps[q] = 0xE0
        ps += bytes(-len(ps) % 2048)
        if len(ps) + 2048 <= TOPE:
            break
    else:
        raise NoVale(ruta)
    # la cabecera de los vídeos de la PSP, con una sola pista
    tiempos = b"".join(x.to_bytes(6, "big") for x in _tiempos(ps))
    pista = b"\xe0\0\x21\xef" + bytes(8) + bytes([144 // 16, 80 // 16, 0, 0])
    grupo = struct.pack(">HI", 1, 2 + len(pista)) + struct.pack(">H", 1) + pista
    resto = struct.pack(">II", 25000, 90000) + b"\2\1" + struct.pack(">I", len(tiempos) + len(grupo)) + tiempos + grupo
    cab = b"PSMF0014" + struct.pack(">II", 2048, len(ps)) + bytes(64) + struct.pack(">I", len(tiempos) + len(resto)) + tiempos + resto
    return cab.ljust(2048, b"\0") + bytes(ps)


def hacer(elegido, dmenu, guarda, del_juego):
    """{nombre del archivo de la consola: bytes}. elegido: {que: ruta, "no" (sin nada) o None (lo del juego)}. guarda: carpeta para no repetirlo.
    del_juego(que): la ruta de la música o del vídeo del disco."""
    os.makedirs(guarda, exist_ok=True)
    sal = {}
    for que, nombre in NOMBRES.items():
        x = elegido.get(que)
        if x == "no":
            continue
        if x:
            try:
                e = os.stat(x)
            except OSError as mal:
                raise NoVale(x) from mal
            clave = hashlib.sha1(repr((VERSION, os.path.abspath(x), e.st_size, e.st_mtime_ns)).encode()).hexdigest()[:12]
        else:
            clave = "juego%d" % VERSION
        en = os.path.join(guarda, "%s.%s" % (nombre, clave))
        if not os.path.exists(en):
            if que == "musica":
                b = musica(x or del_juego(que))
            elif que == "video":
                b = video(x) if x else video(del_juego(que), INTRO)
            else:
                b = imagen(que, x) if x else imagen_del_juego(que, dmenu)
            with open(en + ".parte", "wb") as f:
                f.write(b)
            os.replace(en + ".parte", en)
        with open(en, "rb") as f:
            sal[nombre] = f.read()
    return sal
