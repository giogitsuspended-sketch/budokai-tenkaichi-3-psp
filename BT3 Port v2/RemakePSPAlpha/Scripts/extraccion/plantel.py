#!/usr/bin/env python3
"""Plantel del juego tal como lo muestra el selector de personajes (Docs/port/EXPORTAR_TODO_DISENO.md, §6.1 / §8).

    python3 plantel.py <PZS3US1.AFS original>

Fuente (descompilación, Source/repo):
- Archivo 5 del menú = archivo del juego `gProgress->baseFile` = 0x1C1 (include/menu/menu_a.h); el modo versus llama
  a `CharSel_Run(2)` (docs/systems/menu_overlay.md, Duel_Main) → sección 2 del archivo, comprimida con BPE
  (`Sprite_Unpack` → `Bpe_Decode`, src/sys/bpe.c; `bt3tex.unpack`).
- `CharSel_Init` (src/menu/menu_c_e.c): sección 42 = cuadrícula (palabra de cuenta, celdas desde +0x10),
  43 = nombres de personaje, 44 = nombres de forma.
- Celda `MChrCell` (include/menu/menu_d.h, 0x24 bytes): `id` (0..0xA0, o marcas 0xA1..0xA4), `formCount`, `form[7]`.
  `formCount` 0 = una sola forma (`form[0]`).
- Textos: tabla de desplazamientos (la primera palabra es la cuenta + 1); cada línea es UTF-16 con BOM; la línea
  i + 1 es la del personaje / forma i.
- Stocks: coste de `transTarget` de la forma base (miembro 0x11 del modelo, +0x98 destinos, +0x9C costes;
  inventario_personaje.py).
"""
import struct, sys

from afs_list import toc, read_id
import bt3tex
from inventario_personaje import inventario

ARCHIVO_MENU_VERSUS = 0x1C1
SECCION_SELECTOR = 2
MARCA_MIN = 0xA1
u32 = lambda d, o: struct.unpack_from("<I", d, o)[0]


def _seccion(res, k):
    return res[u32(res, k * 4) & ~3:]


def _textos(s):
    out = []
    for i in range(1, u32(s, 0)):
        o = u32(s, 4 * i)
        t = s[o + 2:o + 64].decode("utf-16-le", "replace").split("\0")[0]
        out.append("".join(ch for ch in t if ch.isascii()).strip())
    return out


def _selector(afs):
    return bt3tex.unpack(bt3tex.section(read_id(afs, ARCHIVO_MENU_VERSUS), SECCION_SELECTOR))


def celdas(afs):
    """Listas de formas de cada celda del selector, en su orden (sin las marcas)."""
    res = _selector(afs)
    o = u32(res, 42 * 4) & ~3
    out = []
    for i in range(struct.unpack_from("<i", res, o)[0]):
        v = struct.unpack_from("<9i", res, o + 0x10 + i * 0x24)
        if v[0] >= MARCA_MIN:
            continue
        out.append([v[2 + j] for j in range(max(1, v[1]))])
    return out


def nombres(afs):
    """(nombres de personaje, nombres de forma) indexados por chara."""
    res = _selector(afs)
    return _textos(_seccion(res, 43)), _textos(_seccion(res, 44))


def plantel(afs):
    ents, _ = toc(afs)
    npers, nformas = nombres(afs)
    out = []
    for formas in celdas(afs):
        _, trans, costes = inventario(afs, formas[0], ents)
        lista = []
        for c in formas:
            inv, _, _ = inventario(afs, c, ents)
            trajes = sum(1 << i["n"] for i in inv if i["n"] < 8 and i["existe"])
            stocks = costes[trans.index(c)] if c in trans and trans.index(c) < len(costes) else 0
            nombre = nformas[c] if c < len(nformas) and nformas[c] else npers[c]
            lista.append({"nombre": nombre, "chara": c, "trajes": trajes, "stocks": stocks})
        out.append({"nombre": npers[formas[0]] or "Personaje %d" % formas[0], "formas": lista})
    return out


if __name__ == "__main__":
    for p in plantel(sys.argv[1]):
        print(p["nombre"], "|", ", ".join("%s (c%d, trajes %02x, %d stocks)" % (f["nombre"], f["chara"], f["trajes"],
                                                                                f["stocks"]) for f in p["formas"]))
