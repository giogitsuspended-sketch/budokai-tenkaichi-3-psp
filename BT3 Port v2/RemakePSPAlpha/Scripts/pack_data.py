#!/usr/bin/env python3
"""Puts the small files of the game together, so that there are a few big ones on the memory card: each file costs the card (and the PSP, to open it) far
more than what is in it.

    python3 pack_data.py <game folder>              (the one with COMBATE.PBP and data/): makes data/packs and takes away the loose files that are in it
    python3 pack_data.py <game folder> --unpack     the loose files again
    python3 pack_data.py <game folder> --list       what is in each pack

What goes in: everything of a character (data/characters/cN and data/shaders/cN) in data/packs/cN.bin, and the menu's pictures of data/menu/a02 to a05 in
data/packs/m_a02.bin to m_a05.bin. The game looks in mods/ first, then in the packs, then for the loose file, so an unpacked game works just the same.

A pack: 'BTPK', u32 version = 1, u32 files, u32 where the data starts; for each file, sorted by name, its name in 32 bytes, u32 where it is and u32 how
big it is; and the files, each at a multiple of 512. Read by Logic/src/datos/paquetes.rs and MenuPSP/Logic/psp/paquete.c.

Written by Claude at the user's request."""
import os, re, struct, sys

SECTOR = 512
DENTRO = 64             # files of a character that the game can read in a pack (paquetes.rs, paquete.c): with more, it reads none of them
MENU = ("a02", "a03", "a04", "a05")
# the common files that a change of form reads (COMUNES of Logic/src/datos/lector.rs): also in data/packs/comunes.bin, so that it's one file to open and
# not eight. The loose ones stay
COMUNES = ("comun_ataques.bin", "comun_vida.bin", "escenarios_lugar.bin", "cadenas.bin", "labios.bin", "formas.bin", "brillos.bin", "casillas.bin")


def donde(rel):
    """The pack (its name without .bin) of a file of data/ (`characters/c0/c0_n0.bin`), or None."""
    m = re.fullmatch(r"(?:characters|shaders)/(c[0-9]+)/\1_[^/]+", rel)
    if m:
        return m[1]
    m = re.fullmatch(r"menu/(a[0-9a-f]{2})/a[0-9a-f]{4}(?:_s[0-9]{2})?\.bin", rel)
    return "m_" + m[1] if m and m[1] in MENU else None


def carpeta(pack, n):
    """The other way round: where a file of a pack goes in data/."""
    if pack.startswith("m_"):
        return "menu/%s/%s" % (pack[2:], n)
    return "%s/%s/%s" % ("shaders" if n.endswith("_sombra.bin") else "characters", pack, n)


def redondo(n):
    return (n + SECTOR - 1) // SECTOR * SECTOR


def hacer(archivos, destino):
    """`archivos`: the paths. Leaves the pack in `destino`; if it's the same as what was there, the file isn't touched (nor its date). True if it was new."""
    por = sorted((os.path.basename(p), p) for p in archivos)
    if len({n.lower() for n, _ in por}) != len(por) or any(len(n.encode("ascii")) > 31 for n, _ in por):
        raise ValueError("two files with the same name, or a name that is too long, for " + destino)
    if len(por) > DENTRO and not os.path.basename(destino).startswith("m_"):
        raise ValueError("%d files in %s: the game reads %d at most" % (len(por), destino, DENTRO))
    cabeza = redondo(16 + 40 * len(por))
    datos, indice, k = [], [], cabeza
    for n, p in por:
        with open(p, "rb") as f:
            b = f.read()
        indice.append(struct.pack("<32sII", n.encode("ascii"), k, len(b)))
        datos.append(b + bytes(redondo(len(b)) - len(b)))
        k += len(datos[-1])
    todo = (struct.pack("<4s3I", b"BTPK", 1, len(por), cabeza) + b"".join(indice)).ljust(cabeza, b"\0") + b"".join(datos)
    try:
        if os.path.getsize(destino) == len(todo):
            with open(destino, "rb") as f:
                if f.read() == todo:
                    return False
    except OSError:
        pass
    os.makedirs(os.path.dirname(destino), exist_ok=True)
    with open(destino + ".new", "wb") as f:
        f.write(todo)
    os.replace(destino + ".new", destino)
    return True


def leer(pack):
    """[(name, where, size)] of a pack, checking that it's whole."""
    with open(pack, "rb") as f:
        c = f.read(16)
        if len(c) < 16 or c[:4] != b"BTPK":
            raise ValueError("not a pack: " + pack)
        _, n, cabeza = struct.unpack("<3I", c[4:])
        ind = f.read(40 * n)
    sal = [(x[0].split(b"\0")[0].decode("ascii"), x[1], x[2]) for x in struct.iter_unpack("<32sII", ind)] if len(ind) == 40 * n else []
    fin = max([cabeza] + [redondo(d + t) for _, d, t in sal])
    if len(sal) != n or fin != os.path.getsize(pack):
        raise ValueError("a damaged pack: " + pack)
    return sal


def packs(juego):
    c = os.path.join(juego, "data", "packs")
    return [os.path.join(c, n) for n in sorted(os.listdir(c)) if n.endswith(".bin") and n != "comunes.bin"] if os.path.isdir(c) else []


def comunes(datos):
    """data/packs/comunes.bin, a copy of the loose ones."""
    hay = {f: os.path.join(r, f) for r, _, fs in os.walk(datos) for f in fs if f in COMUNES}
    if len(hay) == len(COMUNES):
        hacer(list(hay.values()), os.path.join(datos, "packs", "comunes.bin"))
    return len(hay)


def nombres(juego):
    """The files that are in the packs, as if they were loose: `data/characters/c0/c0_n0.bin`."""
    return {"data/" + carpeta(os.path.basename(p)[:-4], n) for p in packs(juego) for n, _, t in leer(p) if t}


def main():
    if len(sys.argv) < 2 or not os.path.isdir(os.path.join(sys.argv[1], "data")):
        sys.exit(__doc__)
    juego = sys.argv[1]
    datos = os.path.join(juego, "data")
    if "--list" in sys.argv:
        for p in packs(juego):
            for n, d, t in leer(p):
                print("%-12s %-28s %9d" % (os.path.basename(p), n, t))
        return
    if "--unpack" in sys.argv:
        for p in packs(juego):
            for n, d, t in leer(p):
                a = os.path.join(datos, *carpeta(os.path.basename(p)[:-4], n).split("/"))
                os.makedirs(os.path.dirname(a), exist_ok=True)
                with open(p, "rb") as f, open(a, "wb") as g:
                    f.seek(d)
                    g.write(f.read(t))
            os.remove(p)
        if os.path.exists(os.path.join(datos, "packs", "comunes.bin")):
            os.remove(os.path.join(datos, "packs", "comunes.bin"))
        return
    grupos = {}
    for r, _, fs in os.walk(datos):
        for f in fs:
            rel = os.path.relpath(os.path.join(r, f), datos).replace(os.sep, "/")
            if donde(rel):
                grupos.setdefault(donde(rel), []).append(os.path.join(r, f))
    for k in sorted(grupos):
        p = os.path.join(datos, "packs", k + ".bin")
        if os.path.exists(p):       # what isn't loose any more stays as it was in the pack
            sueltos = {os.path.basename(x) for x in grupos[k]}
            if {n for n, _, _ in leer(p)} - sueltos:
                sys.exit("%s has files that aren't loose: --unpack first" % p)
        hacer(grupos[k], p)
        if len(leer(p)) != len(grupos[k]):
            sys.exit("the pack came out wrong: " + p)
        for x in grupos[k]:
            os.remove(x)
    comunes(datos)
    for r, _, _ in os.walk(datos, topdown=False):
        try:
            os.rmdir(r)
        except OSError:
            pass
    print("%d files in %d packs" % (sum(map(len, grupos.values())), len(grupos)))


if __name__ == "__main__":
    main()
