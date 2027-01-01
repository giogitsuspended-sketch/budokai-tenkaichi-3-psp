#!/usr/bin/env python3
"""La ISO de PSP y los envoltorios de los programas. Lo usa convertir.py, y también vale suelto, con un juego ya hecho:

    python3 hacer_iso.py <carpeta del juego> <salida.iso> [carpeta con ICON0.PNG, ICON1.PMF, PIC0.PNG, PIC1.PNG y SND0.AT3]

En la ISO, el menú es PSP_GAME/SYSDIR/EBOOT.BIN y todo lo demás está en PSP_GAME/USRDIR, con las mismas carpetas que en la tarjeta. COMBATE.PBP va
entero, porque de él sale la comprobación de que dos consolas llevan el mismo programa, y además como COMBATE.BIN, sin su envoltorio, que es lo que
abre el salto (MenuPSP/Logic/psp/salto_psp.c). Un disco no se puede escribir: los ajustes van a ms0:/BT3PSP (MenuPSP/Logic/psp/rutas.h).
La ISO lleva los datos del juego: no se comparte. Escrito por Claude."""
import os, struct, sys, time

SECTOR = 2048
TOPE = 0xFFFFFFFF               # lo que cabe en un archivo de FAT32, que es como están las tarjetas de la PSP
PARTES = ("PARAM.SFO", "ICON0.PNG", "ICON1.PMF", "PIC0.PNG", "PIC1.PNG", "SND0.AT3", "DATA.PSP", "DATA.PSAR")
ARTE = PARTES[1:6]
TITULO = "Dragon Ball Z: Budokai Tenkaichi 3 Definitive"
DISCO = "BTTK00003"             # inventado: no es el de ningún juego


def leer_pbp(b):
    if b[:4] != b"\0PBP":
        raise ValueError("no es un PBP")
    p = list(struct.unpack_from("<8I", b, 8)) + [len(b)]
    return {n: b[p[i]:p[i + 1]] for i, n in enumerate(PARTES)}


def hacer_pbp(partes):
    cab, pos = b"\0PBP" + struct.pack("<I", 0x10000), 40
    for n in PARTES:
        cab += struct.pack("<I", pos)
        pos += len(partes.get(n, b""))
    return cab + b"".join(partes.get(n, b"") for n in PARTES)


def con_arte(pbp, arte):
    """El mismo programa con otras imágenes, música y vídeo en el menú de la consola. Lo que no esté en `arte` se queda sin nada."""
    partes = leer_pbp(pbp)
    partes.update({n: arte.get(n, b"") for n in ARTE})
    return hacer_pbp(partes)


def sfo(titulo=TITULO):
    filas = {"BOOTABLE": 1, "CATEGORY": "UG", "DISC_ID": DISCO, "DISC_NUMBER": 1, "DISC_TOTAL": 1, "DISC_VERSION": "1.00", "PARENTAL_LEVEL": 1,
             "PSP_SYSTEM_VER": "6.60", "REGION": 0x8000, "TITLE": titulo}
    indice, claves, datos = b"", b"", b""
    for k in sorted(filas):
        v = filas[k]
        if isinstance(v, int):
            forma, b, cabe = 0x0404, struct.pack("<I", v), 4
        else:
            b = v.encode("utf-8") + b"\0"
            forma, cabe = 0x0204, 128 if k == "TITLE" else (len(b) + 3) // 4 * 4
        indice += struct.pack("<HHIII", len(claves), forma, len(b), cabe, len(datos))
        claves += k.encode() + b"\0"
        datos += b.ljust(cabe, b"\0")
    claves += bytes(-len(claves) % 4)
    c = 20 + len(indice)
    return struct.pack("<4s4I", b"\0PSF", 0x101, c, c + len(claves), len(filas)) + indice + claves + datos


def _dos(v, n):
    return v.to_bytes(n, "little") + v.to_bytes(n, "big")


def _sectores(n):
    return (n + SECTOR - 1) // SECTOR


def _registro(nombre, sector, tam, carpeta, fecha):
    r = b"\0" + _dos(sector, 4) + _dos(tam, 4) + fecha + bytes([2 if carpeta else 0, 0, 0]) + _dos(1, 2) + bytes([len(nombre)]) + nombre
    r += bytes(len(r) + 1 & 1)
    return bytes([len(r) + 1]) + r


def escribir(archivos, salida, va=None):
    """archivos: {ruta en el disco: bytes, o la ruta de un archivo del PC}. va(hecho, total), en bytes. ISO 9660 con los nombres tal cual, como los UMD."""
    ahora = time.localtime()
    fecha = bytes([ahora.tm_year - 1900, ahora.tm_mon, ahora.tm_mday, ahora.tm_hour, ahora.tm_min, ahora.tm_sec, 0])
    tam = {r: len(x) if isinstance(x, bytes) else os.path.getsize(x) for r, x in archivos.items()}
    hijos = {"": {}}                    # carpeta -> {nombre: True si es una carpeta}
    for r in archivos:
        partes = r.split("/")
        if len(partes) > 8 or any(len(p.encode("ascii")) > 31 for p in partes):
            raise ValueError("esta ruta no cabe en una ISO: " + r)
        for k in range(len(partes)):
            c = "/".join(partes[:k])
            hijos.setdefault(c, {})[partes[k]] = k < len(partes) - 1
    # las carpetas, por niveles y, dentro, por su madre y su nombre: el orden de la tabla de rutas
    orden = [""]
    for c in orden:
        orden += [(c + "/" if c else "") + n for n in sorted(hijos[c]) if hijos[c][n]]
    orden.sort(key=lambda c: c.count("/") + bool(c))
    numero = {c: k + 1 for k, c in enumerate(orden)}
    madre = lambda c: c.rpartition("/")[0]  # noqa: E731

    def tabla(sitio, grande):
        t = b""
        for c in orden:
            n = c.rpartition("/")[2].encode() or b"\0"
            t += struct.pack(">BBIH" if grande else "<BBIH", len(n), 0, sitio[c], numero[madre(c)]) + n + bytes(len(n) & 1)
        return t

    def carpeta(c, sitio, medida):
        b = _registro(b"\0", sitio[c], medida[c], True, fecha) + _registro(b"\1", sitio[madre(c)], medida[madre(c)], True, fecha)
        for n in sorted(hijos[c]):
            r = (c + "/" if c else "") + n
            x = _registro(n.encode(), sitio[r], medida[r] if hijos[c][n] else tam[r], hijos[c][n], fecha)
            if len(b) % SECTOR + len(x) > SECTOR:       # un registro no se parte entre dos sectores
                b += bytes(-len(b) % SECTOR)
            b += x
        return b.ljust(_sectores(len(b)) * SECTOR, b"\0")

    nada = dict.fromkeys(list(orden) + list(archivos), 0)
    medida = {c: len(carpeta(c, nada, nada)) for c in orden}
    largo = len(tabla(nada, False))
    sitio, pos = {}, 18 + 2 * _sectores(largo)
    for c in orden:
        sitio[c] = pos
        pos += medida[c] // SECTOR
    # los programas y lo del menú de la consola, delante; los datos, por carpetas
    fila = sorted(archivos, key=lambda r: (r.startswith("PSP_GAME/USRDIR"), r))
    for r in fila:
        sitio[r] = pos
        pos += max(1, _sectores(tam[r]))
    if pos * SECTOR > TOPE:
        raise ValueError("la ISO no cabe en la tarjeta: %d bytes" % (pos * SECTOR))
    texto = lambda s, n: s.encode().ljust(n)  # noqa: E731
    cuando = time.strftime("%Y%m%d%H%M%S00", ahora).encode() + b"\0"
    pvd = b"\1CD001\1\0" + texto("PSP GAME", 32) + texto("BT3", 32) + bytes(8) + _dos(pos, 4) + bytes(32) + _dos(1, 2) + _dos(1, 2) + _dos(SECTOR, 2) + _dos(largo, 4)
    pvd += struct.pack("<II", 18, 0) + struct.pack(">II", 18 + _sectores(largo), 0) + _registro(b"\0", sitio[""], medida[""], True, fecha)
    pvd += texto("", 128) * 3 + texto("PSP GAME", 128) + texto("", 37) * 3 + cuando * 2 + b"0" * 16 + b"\0" + b"0" * 16 + b"\0" + b"\1\0"
    parte, hecho, total = salida + ".parte", 0, max(1, sum(tam.values()))
    with open(parte, "wb") as g:
        g.write(bytes(16 * SECTOR) + pvd.ljust(SECTOR, b"\0") + b"\xffCD001\1".ljust(SECTOR, b"\0"))
        for grande in (False, True):
            g.write(tabla(sitio, grande).ljust(_sectores(largo) * SECTOR, b"\0"))
        for c in orden:
            g.write(carpeta(c, sitio, medida))
        for r in fila:
            if g.tell() != sitio[r] * SECTOR:
                raise ValueError("un archivo ha cambiado mientras se hacía la ISO, antes de " + r)
            if isinstance(archivos[r], bytes):
                g.write(archivos[r])
            else:
                with open(archivos[r], "rb") as f:
                    while b := f.read(4 << 20):
                        g.write(b)
            hecho += tam[r]
            g.write(bytes(max(1, _sectores(tam[r])) * SECTOR - tam[r]))
            if va:
                va(hecho, total)
        if g.tell() != pos * SECTOR:
            raise ValueError("la ISO no mide lo que debe")
    os.replace(parte, salida)
    return pos * SECTOR


def contenido(juego, arte):
    """Lo que lleva la ISO de un juego ya hecho en una carpeta."""
    sal = {}
    for r, _x, fs in os.walk(os.path.join(juego, "data")):
        for f in fs:
            p = os.path.join(r, f)
            sal["PSP_GAME/USRDIR/" + os.path.relpath(p, juego).replace(os.sep, "/")] = p
    with open(os.path.join(juego, "EBOOT.PBP"), "rb") as f:
        menu = leer_pbp(f.read())
    combate = os.path.join(juego, "COMBATE.PBP")
    with open(combate, "rb") as f:
        sal["PSP_GAME/USRDIR/COMBATE.BIN"] = leer_pbp(f.read())["DATA.PSP"]
    sal["PSP_GAME/USRDIR/COMBATE.PBP"] = combate
    sal["PSP_GAME/SYSDIR/EBOOT.BIN"] = sal["PSP_GAME/SYSDIR/BOOT.BIN"] = menu["DATA.PSP"]
    sal["PSP_GAME/PARAM.SFO"] = sfo()
    sal.update({"PSP_GAME/" + n: b for n, b in arte.items() if b})
    sal["UMD_DATA.BIN"] = ("%s-%s|%016X|0001|G" % (DISCO[:4], DISCO[4:], 0)).encode().ljust(48, b"\0")
    return sal


def main():
    if len(sys.argv) not in (3, 4):
        sys.exit(__doc__)
    arte = {}
    if len(sys.argv) == 4:
        for n in ARTE:
            if os.path.exists(os.path.join(sys.argv[3], n)):
                with open(os.path.join(sys.argv[3], n), "rb") as f:
                    arte[n] = f.read()
    else:
        with open(os.path.join(sys.argv[1], "EBOOT.PBP"), "rb") as f:
            arte = {n: b for n, b in leer_pbp(f.read()).items() if n in ARTE}
    print("%s: %d bytes" % (sys.argv[2], escribir(contenido(sys.argv[1], arte), sys.argv[2])))


if __name__ == "__main__":
    main()
