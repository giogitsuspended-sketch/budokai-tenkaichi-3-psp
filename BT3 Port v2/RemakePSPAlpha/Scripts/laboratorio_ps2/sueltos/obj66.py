"""Ayuda de t70..t74: pone en el savestate los objetos Z de un luchador sin pasar por el menu. Escrito por Claude.

La habilidad n (0..127) es un bit de BtlMember.ability (luchador + 0x9A4 + miembro x 0xA4 + 0x28) y el nivel k (0..6), BtlMember.bonus
(+0x0C). `gauge` de lab.py cuenta desde +0x40, asi que son los desplazamientos -0x18 y -0x34."""
KI = [(0, 0xC, 90000), (1, 0xC, 90000)]


def obj(lado, *habs, **niveles):
    w = {}
    for n in habs:
        w[n >> 5] = w.get(n >> 5, 0) | 1 << (n & 31)
    s = lambda v: v - (1 << 32) if v >> 31 else v
    return [(lado, -0x18 + 4 * k, s(v)) for k, v in w.items()] + [(lado, -0x34 + 4 * int(k[1:]), v) for k, v in niveles.items()]


def s(n, de=5):
    return [(de + 9 * k, de + 3 + 9 * k, 'S') for k in range(n)]
