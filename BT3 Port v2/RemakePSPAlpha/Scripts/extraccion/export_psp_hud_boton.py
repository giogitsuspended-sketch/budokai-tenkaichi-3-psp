#!/usr/bin/env python3
"""Exporta las texturas del aviso de botón del HUD de combate para el programa de PSP.

    python3 export_psp_hud_boton.py <PZS3US1.AFS original> <salida hud_boton_tex.bin>

Dos hojas en un solo paquete, en este orden:
- la de la parte de avisos de botón: la palabra 2 de la cabecera del archivo de HUD (id 6; gHud->res[3] en Hud_Init,
  src/battle/hud_a.c). La usa HudPrompt_UpdateButton (src/battle/hud_e_b.c): la textura 0 es la llama que late detrás
  del botón, la 7 el brillo de los botones que se mantienen, 1..6 los dibujos del stick que gira y la 8 la base del
  aviso de los sucesos del guion;
- los cuatro botones de la hoja de iconos: miembro 8 del archivo de arranque (id 5, COMMON_FILE_BOOT; FontIcon_Init,
  src/battle/col_c_b.c), definiciones 20..23 de D_002C6838 (○, □, △ y ×: celdas de 32 × 32, suelto y pulsado);
- de la misma hoja, las de la fila de botones de las técnicas (gHudPromptIconDefs16: ↑, ↓, ←, → y +).

Formato de salida: el paquete "BT3T" de export_psp_interfaz.py (se usan sus funciones sin cambiarlas), con las entradas
de la primera hoja y detrás las nueve de los botones: la entrada de ○ es la primera después de las de la hoja.
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from export_psp_interfaz import entrada_comun, paquete  # noqa: E402

BOTONES = (20, 21, 22, 23, 4, 5, 7, 6, 0)  # ○ □ △ × ↑ ↓ ← → +
u32 = lambda d, o: struct.unpack_from("<I", d, o)[0]


def juntar(a, b, cuales):
    """El paquete BT3T `a` con las entradas `cuales` del paquete BT3T `b` detrás."""
    na, nb = u32(a, 8), u32(b, 8)
    ent = [list(struct.unpack_from("<HHBBHII", a, 16 + i * 16)) for i in range(na)]
    datos = bytearray(a[16 + na * 16:])
    base_a, base = 16 + na * 16, 16 + (na + len(cuales)) * 16
    for e in ent:
        for k in (5, 6):
            if e[k]:
                e[k] += base - base_a
    for i in cuales:
        assert i < nb, "la hoja de iconos tiene %d entradas" % nb
        w, h, bits, marca, col, pix, pal = struct.unpack_from("<HHBBHII", b, 16 + i * 16)
        assert pix and pal, "icono %d sin imagen" % i
        fila = max(w * bits // 8, 16)
        px = b[pix:pix + (fila * h + 15) // 16 * 16]
        p = base + len(datos)
        datos += px
        q = base + len(datos)
        datos += b[pal:pal + col * 4]
        ent.append([w, h, bits, marca, col, p, q])
    return b"BT3T" + struct.pack("<III", 1, len(ent), 0) + b"".join(struct.pack("<HHBBHII", *e) for e in ent) + \
        bytes(datos)


def main():
    afs, out = sys.argv[1], sys.argv[2]
    hoja = paquete(entrada_comun(read_id(afs, 6), 2))
    iconos = paquete(entrada_comun(read_id(afs, 5), 8))
    blob = juntar(hoja, iconos, BOTONES)
    os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
    open(out, "wb").write(blob)
    n = u32(blob, 8)
    for i in range(n):
        w, h, bits, _, col, pix, pal = struct.unpack_from("<HHBBHII", blob, 16 + i * 16)
        print("  %2d: %3d x %3d, %d bits, %3d colores%s" % (i, w, h, bits, col, "" if pix else " (solo paleta)"))
    print("%s: %d bytes, %d entradas" % (out, len(blob), n))


if __name__ == "__main__":
    main()
