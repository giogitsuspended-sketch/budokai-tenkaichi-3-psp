# (grabada como t19 el 23-12-2026; renumerada: Opus 5.6 usa t19..t21)
# guardias a tiempo (flags 0x40 / 0x41 y desvío a tiempo 0x6B) y Power Guard (flags3 & 0x40 en Max Power).
# base_svegeta_frieza2: base_vegeta_frieza tras transformarse los dos (Super Vegeta, chara 33, flags3 0x40; Frieza 2.a
# forma, chara 92, grande y flags3 0x40). Goku (Early) y Gohan niño no tienen 0x40
# En base_vegeta_frieza el lado 0 sin guion lo mueve la IA: p0=[] lo deja quieto
KI = [(0, 0xC, 90000), (1, 0xC, 90000)]
B = dict(dist=9, rumbo=160, gauge=KI)
KI2 = [(0, 0xC, 90000), (1, 0xC, 90000), (0, 0x14, 500000), (1, 0x14, 500000)]
V = dict(base='base_svegeta_frieza2.p2s', port=('10\np1_forma = 2', '42\np2_forma = 1'), cam=(171.7, -8.3), dist=9,
         gauge=KI2)
MP0 = dict(poke=[(0, 0x1085, 'B', 0x68)])
def s(n, de=5): return [(de + 9 * k, de + 3 + 9 * k, 'S') for k in range(n)]
def C(b, de, a, cada, dur=2): return [(t, t + dur, b) for t in range(de, a, cada)]
PRUEBAS = [
 dict(B, n='combo del rival, O desde el 2.o golpe', p1=s(5), p0=[(19, 120, 'O')]),
 dict(B, n='combo del rival, O+arriba desde el 2.o', p1=s(5), p0=[(19, 120, 'O+up')]),
 dict(B, n='combo del rival, O+abajo desde el 2.o', p1=s(5), p0=[(19, 120, 'O+dn')]),
 dict(B, n='golpe y ki blast a 18, O y lados', p1=s(1) + [(18, 20, 'T')], p0=[(12, 70, 'O')] + C('lf', 14, 50, 3, 1)),
 dict(B, n='golpe y ki blast a 24, O y lados', p1=s(1) + [(24, 26, 'T')], p0=[(12, 70, 'O')] + C('lf', 14, 50, 3, 1)),
 dict(V, n='Power Guard: Super Vegeta MP y combo', poke=MP0['poke'], gauge=KI2 + [(0, 0x1C, 30000)], p0=[], p1=s(5)),
 dict(V, n='Power Guard: Super Vegeta MP y cargado', poke=MP0['poke'], gauge=KI2 + [(0, 0x1C, 30000)],
      p0=[], p1=[(5, 56, 'S')]),
 dict(B, n='sin Power Guard: Goku MP y combo', poke=MP0['poke'], gauge=KI + [(0, 0x1C, 30000)], p1=s(5)),
]
