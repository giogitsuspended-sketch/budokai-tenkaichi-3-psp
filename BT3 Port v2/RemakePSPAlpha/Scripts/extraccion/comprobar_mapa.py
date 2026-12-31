#!/usr/bin/env python3
"""Comprueba los archivos del terreno que lee el port (Docs/escenarios/LOD_PLAN.md). Sale con 0 e imprime OK si todo
está bien; si no, con 1 y la primera falta.

    python3 comprobar_mapa.py --tex <e<NN>_mapa_tex.bin>
    python3 comprobar_mapa.py --mapa <e<NN>_mapa.bin>

--tex: paquete BT3T versión 2 (con mipmaps; formato en export_psp_mapa.py): cada imagen, paleta y nivel dentro del
archivo y alineado a 16; cada nivel mide la mitad del anterior y se puede reordenar para el GE; índices < colores.
--mapa: BT3M versión 4 (formato en export_psp_mapa.py): tablas, lotes e índices dentro del archivo; tipo de vértice 0
o 1; en los de tipo 1, cada posición decodificada (centro de la tesela + escala x q / 32768) dentro de la esfera del
lote y de la de su tesela (+ 1 cm), y u v decodificadas finitas.
"""
import struct
import sys


def u16(b, o):
    return struct.unpack_from("<H", b, o)[0]


def u32(b, o):
    return struct.unpack_from("<I", b, o)[0]


class Falta(Exception):
    pass


def comprobar_tex(b):
    if b[0:4] != b"BT3T":
        raise Falta("no es BT3T")
    if u32(b, 4) != 2:
        raise Falta("versión %d (se espera 2, con mipmaps)" % u32(b, 4))
    n, tabla = u32(b, 8), u32(b, 12)
    if tabla % 16 or tabla + n * 32 > len(b):
        raise Falta("tabla de mipmaps fuera del archivo")
    total = [0, 0]
    for i in range(n):
        o = 16 + i * 16
        w, h, bits, col, pix, pal = u16(b, o), u16(b, o + 2), b[o + 4], u16(b, o + 6), u32(b, o + 8), u32(b, o + 12)
        if bits not in (4, 8) or col != (256 if bits == 8 else 16):
            raise Falta("entrada %d: bits %d, colores %d" % (i, bits, col))
        if pal % 16 or pal + col * 4 > len(b):
            raise Falta("entrada %d: paleta fuera" % i)
        nm = u32(b, tabla + i * 32)
        if nm > 7:
            raise Falta("entrada %d: %d niveles" % (i, nm))
        niveles = [pix] + [u32(b, tabla + i * 32 + 4 + 4 * k) for k in range(nm)]
        for k, off in enumerate(niveles):
            ww, hh = w >> k, h >> k
            fila = ww * bits // 8
            tam = fila * hh
            if off % 16 or off + tam > len(b):
                raise Falta("entrada %d nivel %d: fuera del archivo" % (i, k))
            if k > 0 and (ww < 8 or hh < 8 or fila % 16 or hh % 8 or fila > 512):
                raise Falta("entrada %d nivel %d: %dx%d no se puede reordenar" % (i, k, ww, hh))
            datos = b[off:off + tam]
            if bits == 8 and max(datos) >= col:
                raise Falta("entrada %d nivel %d: índice >= colores" % (i, k))
            total[0 if k == 0 else 1] += tam
        for k in range(nm, 7):
            if u32(b, tabla + i * 32 + 4 + 4 * k) != 0:
                raise Falta("entrada %d: desplazamiento de nivel sin uso distinto de 0" % i)
    print("texturas: %d entradas, nivel 0 %d bytes, mipmaps %d bytes, archivo %d bytes"
          % (n, total[0], total[1], len(b)))


def f32s(b, o, n):
    return struct.unpack_from("<%df" % n, b, o)


def comprobar_mapa(b):
    if b[0:4] != b"BT3M":
        raise Falta("no es BT3M")
    if u32(b, 4) != 4:
        raise Falta("versión %d (se espera 4, vértices de 16 bytes)" % u32(b, 4))
    nt, nl = u32(b, 8), u32(b, 12)
    if 32 + nt * 48 + nl * 56 > len(b):
        raise Falta("tablas fuera del archivo")
    tipos = [0, 0]
    for i in range(nt):
        o = 32 + i * 48
        c, r, escala = f32s(b, o, 3), f32s(b, o, 4)[3], f32s(b, o + 44, 1)[0]
        nlot, lote0 = u16(b, o + 26), u32(b, o + 28)
        if not (escala >= r > 0.0) or lote0 + nlot > nl:
            raise Falta("tesela %d: escala %r, radio %r, lotes" % (i, escala, r))
        for j in range(lote0, lote0 + nlot):
            lo = 32 + nt * 48 + j * 56
            g, tipo = b[lo], b[lo + 2]
            nv, ov, ni, oi = u32(b, lo + 4), u32(b, lo + 8), u32(b, lo + 12), u32(b, lo + 16)
            lc, lr = f32s(b, lo + 24, 3), f32s(b, lo + 36, 1)[0]
            su, sv, ou, ovv = f32s(b, lo + 40, 4)
            tam = 16 if tipo == 1 else 24
            if g not in (2, 3, 4, 5) or tipo not in (0, 1) or ov % 16 or oi % 2 or ni % 3:
                raise Falta("lote %d: grupo %d, tipo %d, alineación" % (j, g, tipo))
            if ov + nv * tam > len(b) or oi + ni * 2 > len(b):
                raise Falta("lote %d: fuera del archivo" % j)
            if any(u16(b, oi + 2 * k) >= nv for k in range(ni)):
                raise Falta("lote %d: índice >= vértices" % j)
            tipos[tipo] += 1
            if tipo == 0:
                continue
            for k in range(nv):
                qu, qv, _, qx, qy, qz, pad = struct.unpack_from("<HHIhhhH", b, ov + 16 * k)
                p = [c[a] + escala * q / 32768.0 for a, q in enumerate((qx, qy, qz))]
                dt = sum((p[a] - c[a]) ** 2 for a in range(3)) ** 0.5
                dl = sum((p[a] - lc[a]) ** 2 for a in range(3)) ** 0.5
                if pad or dt > r + 0.01 or dl > lr + 0.01:
                    raise Falta("lote %d vértice %d: fuera de su esfera (%.3f / %.3f, %.3f / %.3f)"
                                % (j, k, dt, r, dl, lr))
                u, v = ou + su * qu, ovv + sv * qv
                if u != u or v != v or abs(u) > 1e6 or abs(v) > 1e6:
                    raise Falta("lote %d vértice %d: u v %r %r" % (j, k, u, v))
    print("mapa: %d teselas, %d lotes (%d de 16 bytes, %d de 24), archivo %d bytes"
          % (nt, nl, tipos[1], tipos[0], len(b)))


def main():
    if len(sys.argv) != 3 or sys.argv[1] not in ("--tex", "--mapa"):
        print(__doc__)
        sys.exit(2)
    with open(sys.argv[2], "rb") as f:
        b = f.read()
    try:
        (comprobar_tex if sys.argv[1] == "--tex" else comprobar_mapa)(b)
    except Falta as e:
        print("FALTA: %s" % e)
        sys.exit(1)
    print("OK")


if __name__ == "__main__":
    main()
