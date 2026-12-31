#!/usr/bin/env python3
"""Exporta las texturas del HUD de combate y del aura, y los parámetros del aura, para el programa de PSP.

    python3 export_psp_interfaz.py <PZS3US1.AFS original> <carpeta salida>

Salida (junto al EBOOT, en assets/):
- hud_tex.bin: hoja de sprites 0 del archivo de HUD (id 6 = 6 + gProgress->unk0[0]; Hud_Init lee la hoja 0 en la
  palabra 1 de su cabecera, gCommonRes->hudFile, src/battle/hud_a.c). La usa la parte de indicadores (HudGauge_Init,
  src/battle/hud_b.c): marco, barras de vida / ki / Max Power, dígitos del stock de blast, luces, chispas.
- aura_tex.bin: paquete de texturas de las llamas del aura, entrada 3 del común 3 (id 3; BtlScene_GetCommonEntry(3),
  EftAuraMgr_Init en src/battle/eft_n.c). Imagen 0 con las paletas 0..7 (una por tipo de aura) e imagen 8 con las
  paletas 8..13 (tipos 8..10, de dos colores).
- aura_prm.bin: la entrada 1 del común 3 tal cual (0x1080 bytes): EftAuraPrm + EftAuraCfg / EftAuraData
  (include/battle/eft_m.h, eft_n.h): tiempos, velocidades y tamaños de las llamas, esquinas y UV del cuadro de
  llama, nodos de las partes del cuerpo y los colores por tipo de aura.

Formato de los dos .bin de texturas ("BT3T", little endian), una entrada por entrada del paquete del juego:
  cabecera 16 bytes: "BT3T", u32 versión (1), u32 entradas, u32 0
  (la versión 2, solo de e<NN>_mapa_tex.bin, añade mipmaps: export_psp_mapa.py)
  entrada  16 bytes: u16 ancho, u16 alto, u8 bits (0 sin imagen, 4, 8), u8 marca, u16 colores (0, 16, 256),
                     u32 desplazamiento de los píxeles (0 = sin imagen), u32 desplazamiento de la paleta (0 = sin)
  píxeles: índices lineales de PSP (8 bits: un byte por píxel; 4 bits: dos por byte, el de la izquierda en el
           nibble bajo), filas seguidas, alineados a 16. Una imagen con filas de menos de 16 bytes (16 x 16 a 4
           bits) lleva cada fila rellenada a 16 bytes y la marca 2 (filas16: el GE lee las filas de 16 en 16 bytes
           como mínimo; Logic/src/graficos/texpack.rs FILA16).
  paleta:  colores RGBA de 8 bits ya en el orden del índice (CSM1 deshecho); alfa del PS2 (0x80 = opaco) pasado a
           0..255 como min(255, a * 2); RGB tal cual. Alineada a 16.
Una entrada sin imagen (solo paleta: las que HudSprite_InitTex / EftVram_AddClut usan como `tex + sub`) toma el
número de colores de la última entrada con imagen anterior a ella.
La decodificación de las imágenes es la de bt3tex.texture (la misma que las texturas de los modelos).
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
import bt3tex  # noqa: E402

u32 = lambda d, o: struct.unpack_from("<I", d, o)[0]


def a16(b):
    return b + b"\0" * (-len(b) % 16)


def filas16(px, w, h, bits):
    """(píxeles, marca): las filas de menos de 16 bytes rellenadas a 16 con ceros y la marca 2 (byte +5 de la
    entrada); las demás tal cual y marca 0. El GE de la PSP lee una textura por filas de 16 bytes como mínimo: con el
    ancho de una imagen estrecha como paso entre filas, sus filas de abajo saldrían de lo que sigue en memoria."""
    fila = w * bits // 8
    if fila >= 16 or fila == 0:
        return px, 0
    return b"".join(px[y * fila:(y + 1) * fila] + b"\0" * (16 - fila) for y in range(h)), 2


def paleta(d, at, n):
    """n colores de la paleta en `at` (sin la cabecera del paquete GIF), CSM1 deshecho para 256."""
    out = bytearray()
    for i in range(n):
        j = ((i & 0xE7) | ((i & 8) << 1) | ((i & 16) >> 1)) if n == 256 else i
        r, g, b, a = d[at + j * 4:at + j * 4 + 4]
        out += bytes((r, g, b, min(255, a * 2)))
    return bytes(out)


def paquete(d):
    """Paquete de texturas del juego (cabecera: cuenta, tabla en palabras) -> bytes BT3T."""
    n = u32(d, 0)
    entradas, datos = [], bytearray()
    base = 16 + n * 16
    colores_previos = 0
    for i in range(n):
        en = bt3tex.entry(d, i)
        w = h = bits = col = marca = 0
        pix_off = pal_off = 0
        r = bt3tex.texture(d, i) if en['pix'] else None
        if r is not None:
            w, h = r['w'], r['h']
            bits = 8 if r['psm'] == 19 else 4
            col = 256 if bits == 8 else 16
            colores_previos = col
            idx = r['idx']
            if bits == 8:
                px = idx.tobytes()
            else:
                px = (idx.reshape(-1)[0::2] | idx.reshape(-1)[1::2] << 4).tobytes()
            px, marca = filas16(px, w, h, bits)
            pix_off = base + len(datos)
            datos += a16(px)
            pal_off = base + len(datos)
            datos += a16(paleta(d, en['pal'] * 4 + 96, col))
        elif en['pal'] and colores_previos:
            col = colores_previos
            pal_off = base + len(datos)
            datos += a16(paleta(d, en['pal'] * 4 + 96, col))
        entradas.append(struct.pack("<HHBBHII", w, h, bits, marca, col, pix_off, pal_off))
    return b"BT3T" + struct.pack("<III", 1, n, 0) + b"".join(entradas) + bytes(datos)


def entrada_comun(d, k):
    """Entrada k del común 3 (BtlScene_GetCommonEntry: palabra k redondeada a 4, hasta la palabra k + 1)."""
    return d[u32(d, 4 * k) >> 2 << 2:u32(d, 4 * (k + 1)) >> 2 << 2]


def main():
    afs, out = sys.argv[1], sys.argv[2]
    os.makedirs(out, exist_ok=True)
    hud = read_id(afs, 6)
    hoja0 = hud[u32(hud, 4) >> 2 << 2:u32(hud, 8) >> 2 << 2]
    c3 = read_id(afs, 3)
    salidas = {
        "hud_tex.bin": paquete(hoja0),
        "aura_tex.bin": paquete(entrada_comun(c3, 3)),
        "aura_prm.bin": entrada_comun(c3, 1),
    }
    for nombre, b in salidas.items():
        with open(os.path.join(out, nombre), "wb") as f:
            f.write(b)
        print("%s: %d bytes" % (nombre, len(b)))


if __name__ == "__main__":
    main()
