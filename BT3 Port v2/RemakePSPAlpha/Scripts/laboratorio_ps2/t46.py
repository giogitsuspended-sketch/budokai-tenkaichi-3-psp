# Androide 18 (lado 0) contra Goku (Early) (lado 1), escenario 0, con base_a18_goku.p2s (por los menús, los dos en
# 0xB antes de guardar): las entradas de t11/02..06 y sus técnicas: L2 + △ y L2 + △ + arriba (Blast 2) y
# L2 + △ + abajo en Max Power (Ultimate, como t40/09). Las escribe Claude Code para la _58.
KI = [(0, 0xC, 90000), (1, 0xC, 90000), (0, 0x14, 500000)]
B = dict(base='base_a18_goku.p2s', port=('53', '0'), dist=60, rumbo=160, gauge=KI, p1=[])
def C(b, de, a, cada, dur=2): return [(t, t + dur, b) for t in range(de, a, cada)]
def T(d=''): return [(5, 14, 'L2'), (8, 10, 'L2+T' + d)]
PRUEBAS = [
 dict(B, n='ki blasts seguidos', p0=C('T', 5, 60, 6, 2)),
 dict(B, n='ki blast cargado', p0=[(5, 40, 'T')]),
 dict(B, n='ki blast en el dash', dist=150, p0=[(5, 60, 'X+up'), (20, 22, 'T')]),
 dict(B, n='ki blast en el salto', p0=[(5, 7, 'R1'), (12, 14, 'T')]),
 dict(B, n='cargar ki', gauge=[(0, 0xC, 20000), (0, 0x14, 300000)], p0=[(5, 200, 'L2')]),
 dict(B, n='Blast 2: L2 + T', dist=150, p0=T()),
 dict(B, n='Blast 2: L2 + T + arriba', dist=150, p0=T('+up')),
 dict(B, n='Ultimate: L2 + T + abajo en Max Power', dist=150, max=700, gauge=KI + [(0, 0x1C, 30000)],
      poke=[(0, 0x1085, 'B', 0x68)], p0=T('+dn')),
]
