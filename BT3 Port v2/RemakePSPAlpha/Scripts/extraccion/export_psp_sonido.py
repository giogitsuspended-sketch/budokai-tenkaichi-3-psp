#!/usr/bin/env python3
"""Exporta el sonido del juego para el programa de PSP (Logic/src/sonido): bancos de efectos y música ADX.

    python3 export_psp_sonido.py <PZS3US1.AFS original> <PZS3US2.AFS original> <carpeta assets> [--max N]
    python3 export_psp_sonido.py <PZS3US1.AFS> <PZS3US2.AFS> <carpeta assets> --combate [--idioma ingles|japones] [--solo-voces] [personaje ...]
        --sin-suavizar: los bancos tal cual están en el disco (por defecto, con el suavizado de la SPU2: suavizar_banco.py)

Escrito por Claude (sesión de combate y sonido). Los archivos se copian sin convertir, salvo el suavizado de los bancos: el programa de PSP lee el
formato del juego (bancos SndBankFile con su cabecera HD y sus muestras PS-ADPCM; música CRI ADX) y lo decodifica
en su hilo de audio. Origen de cada id (docs/systems/files_and_assets.md y audio.md del repositorio de la
descompilación; ids <= 0xD47 en PZS3US1.AFS con índice id - 1, el resto en PZS3US2.AFS con índice id - 0xD48):

  snd_14b.bin           banco común, archivo 0x14B (Snd_LoadBankFile(1, 0x14B) al arrancar; menús: sonidos 0..2)
  snd_14a.bin           banco común de combate, archivo 0x14A (máscara 4)
  snd_e<NN>.bin         banco del escenario NN (0..34), archivo 0x14E + NN (máscara 8)
  (los bancos de voz de los personajes, snd_voz*_c<N>.bin, van con --combate)
  bgm_NNN.adx           música NNN, archivo 0x10B16 + NNN (Bgm_Play; MENU_BGM_TITLE = 0x10B16, src/menu/menu_a_b.c),
                        hasta antes de 0x10BC8 (el primer efecto en streaming, StreamSe_PlayPausedDefault en
                        src/menu/menu_c_c.c) o --max pistas. El programa cuenta las pistas seguidas desde la 000.

Con --combate, lo que piden los sonidos del combate (Logic/src/sonido/combate.rs), en vez de lo de arriba:

  comun_voces.bin       tabla de voces: archivo 2 (común 2), palabra 6 de su cabecera (gBtlChars->tbl[2] = roster + 0x28,
                        la que lee BtlChar_GetVoiceEntry): 57 entradas {s16 primera, s16 cuántas, f32 segundos de espera}
  snd_e<NN>.bin         banco del escenario NN, archivo 0x14E + NN (BTL_STAGE_BANK, máscara 8), 0..34
  se_largos.bin         los efectos en streaming del combate, archivos 0x8D30..0x8D4D (StreamSe_Play), y las frases de
                        los ocho locutores en japonés, 0x10B34..0x10B6B, y detrás en inglés, 0x10B6C..0x10BA3
                        (HudNotice_GetVoiceBase)
  voces_c<N>.bin        las 100 frases del personaje N en inglés, archivos 0xCC32 + N * 100 + frase (Voice_PlayCharaEx con
                        SAVE_FLAG_ALT_VOICE, que una partida nueva trae puesto), y vocesj_c<N>.bin en japonés, desde 0x8D4E
  snd_voz_c<N>.bin      su banco de voz (gritos y golpes) en inglés, archivo 0xC7B + N, y snd_vozj_c<N>.bin, 0xBDA + N

Sin --idioma, los dos. Sin personajes, 0..160. --solo-voces: solo los de los personajes.

Los dos últimos son paquetes: "SNDP", u32 cuántos, cuántos + 1 desplazamientos u32 y los ADX seguidos, tal cual.

Comprueba cada banco con la misma lectura que Logic/src/sonido/banco.rs (secciones dentro del archivo, bloque Vagi en
la palabra 0xC del HD) y cada pista con la cabecera ADX (0x8000, tipo 3, bloque de 18, 4 bits; sin cifrar).
Datos del juego: la salida no se comparte ni se sube (BT3Assets).
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import toc  # noqa: E402
from suavizar_banco import suavizar  # noqa: E402

PT2 = 0xD48
# idioma: (sufijo, frases, banco)
IDIOMAS = {"ingles": ("", 0xCC32, 0xC7B), "japones": ("j", 0x8D4E, 0xBDA)}
MUSICA = 0x10B16
FIN_MUSICA = 0x10BC8
SUAVIZAR = True


class Archivos:
    def __init__(self, afs1, afs2):
        self.p = (afs1, afs2)
        self.t = (toc(afs1)[0], toc(afs2)[0])
        # abiertos y leyendo de 2 MB en 2 MB: las frases de un personaje van seguidas en el disco
        self.f = [open(p, "rb", buffering=2 << 20) for p in self.p]

    def leer(self, fid):
        k, i = (0, fid - 1) if fid < PT2 else (1, fid - PT2)
        ents = self.t[k]
        if not 0 <= i < len(ents):
            return None
        off, size = ents[i]
        self.f[k].seek(off)
        return self.f[k].read(size)


def banco_valido(b):
    """La lectura de banco.rs: (muestras, bytes del cuerpo) o None."""
    if len(b) < 0x14:
        return None
    _, cuerpo, hd, seq, _ = struct.unpack_from("<5I", b, 0)
    if not cuerpo <= hd <= seq <= len(b) or hd + 0x34 > len(b):
        return None
    vagi = hd + struct.unpack_from("<I", b, hd + 0x30)[0]
    if vagi + 0x10 > len(b):
        return None
    if b[vagi:vagi + 8] != b"IECSigaV":
        # el juego no lo mira (SndHd_GetVagInfo solo sigue el desplazamiento): solo un aviso
        print("  aviso: el bloque en HD+[0x30] no empieza por SCEI Vagi")
    n = struct.unpack_from("<I", b, vagi + 0xC)[0] + 1
    if n > 256 or vagi + 0x10 + n * 12 > len(b):
        return None
    return n, hd - cuerpo


def adx_valido(b):
    if b is None or len(b) < 0x14 or b[0] != 0x80 or b[1] != 0:
        return False
    return b[4] == 3 and b[5] == 18 and b[6] == 4 and b[7] in (1, 2) and b[0x13] not in (8, 9)


def paquete(adx):
    """SNDP: los archivos seguidos, con su tabla de desplazamientos."""
    o = [8 + 4 * (len(adx) + 1)]
    for b in adx:
        o.append(o[-1] + len(b))
    return b"SNDP" + struct.pack("<%dI" % (len(adx) + 2), len(adx), *o) + b"".join(adx)


def combate(argv):
    idiomas = list(IDIOMAS)
    if "--idioma" in argv:
        k = argv.index("--idioma")
        idiomas = [argv[k + 1]]
        del argv[k:k + 2]
    solo_voces = "--solo-voces" in argv
    argv = [x for x in argv if x not in ("--combate", "--solo-voces")]
    if len(argv) < 3 or idiomas[0] not in IDIOMAS:
        print(__doc__)
        return 2
    afs1, afs2, out = argv[:3]
    charas = [int(x) for x in argv[3:]] or range(161)
    os.makedirs(out, exist_ok=True)
    a = Archivos(afs1, afs2)
    errores = 0
    bancos, partes = [], []
    if not solo_voces:
        c2 = a.leer(2)
        o = struct.unpack_from("<I", c2, 6 * 4)[0]
        open(os.path.join(out, "comun_voces.bin"), "wb").write(c2[o:o + 57 * 8])
        bancos += [("snd_e%02d.bin" % n, 0x14E + n) for n in range(35)]
        partes += [("se_largos.bin", list(range(0x8D30, 0x8D4E)) + list(range(0x10B34, 0x10B34 + 2 * 56)))]
    for idioma in idiomas:
        letra, frases, banco = IDIOMAS[idioma]
        bancos += [("snd_voz%s_c%d.bin" % (letra, c), banco + c) for c in charas]
        partes += [("voces%s_c%d.bin" % (letra, c), [frases + c * 100 + k for k in range(100)]) for c in charas]
    for nombre, fid in bancos:
        b = a.leer(fid)
        if not b or banco_valido(b) is None:
            print("%s: archivo %#x NO es un banco (no se escribe)" % (nombre, fid))
            errores += not nombre.startswith("snd_voz")      # a cinco personajes les falta en el disco
            continue
        open(os.path.join(out, nombre), "wb").write(suave(b))
    total = 0
    for nombre, ids in partes:
        adx = [a.leer(k) for k in ids]
        malos = [k for k, b in enumerate(adx) if not adx_valido(b)]
        if malos:
            print("%s: %d archivos que no son ADX sin cifrar (van vacíos): %s" % (nombre, len(malos), malos[:8]))
            adx = [b if k not in malos else b"" for k, b in enumerate(adx)]
        p = paquete(adx)
        open(os.path.join(out, nombre), "wb").write(p)
        total += len(p)
    print("combate: %d paquetes, %.1f MB, %d bancos con error" % (len(partes), total / 1048576, errores))
    return 1 if errores else 0


def suave(b):
    return suavizar(b)[0] if SUAVIZAR else b


def main():
    global SUAVIZAR
    argv = sys.argv[1:]
    if "--sin-suavizar" in argv:
        SUAVIZAR = False
        argv.remove("--sin-suavizar")
    if "--combate" in argv:
        sys.exit(combate(argv))
    maximo = FIN_MUSICA - MUSICA
    if "--max" in argv:
        i = argv.index("--max")
        maximo = min(int(argv[i + 1], 0), maximo)
        del argv[i:i + 2]
    if len(argv) != 3:
        print(__doc__)
        sys.exit(2)
    afs1, afs2, out = argv
    os.makedirs(out, exist_ok=True)
    a = Archivos(afs1, afs2)
    bancos = [("snd_14b.bin", 0x14B), ("snd_14a.bin", 0x14A)]
    bancos += [("snd_e%02d.bin" % e, 0x14E + e) for e in range(35)]
    errores = 0
    for nombre, fid in bancos:
        b = a.leer(fid)
        v = banco_valido(b) if b else None
        if v is None:
            print("%-18s archivo %#x: NO es un banco (no se escribe)" % (nombre, fid))
            errores += 1
            continue
        open(os.path.join(out, nombre), "wb").write(suave(b))
        print("%-18s archivo %#x: %d muestras, cuerpo %d bytes, %d bytes" % (nombre, fid, v[0], v[1], len(b)))
    total = 0
    n = 0
    for k in range(maximo):
        b = a.leer(MUSICA + k)
        if not adx_valido(b):
            print("bgm_%03d: archivo %#x no es un ADX estándar sin cifrar: se para aquí" % (k, MUSICA + k))
            break
        open(os.path.join(out, "bgm_%03d.adx" % k), "wb").write(b)
        canales, hz = b[7], struct.unpack_from(">I", b, 8)[0]
        muestras = struct.unpack_from(">I", b, 0xC)[0]
        print("bgm_%03d.adx       archivo %#x: %d canales, %d Hz, %.1f s, %d bytes"
              % (k, MUSICA + k, canales, hz, muestras / max(hz, 1), len(b)))
        total += len(b)
        n += 1
    print("música: %d pistas, %.1f MB" % (n, total / 1048576))
    sys.exit(1 if errores else 0)


if __name__ == "__main__":
    main()
