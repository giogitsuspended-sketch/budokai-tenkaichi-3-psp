# ki blasts, carga, Max Power, guardia
KI = [(0, 0xC, 90000), (1, 0xC, 90000)]
B = dict(dist=60, rumbo=160, gauge=KI)
R = [(5 + 9 * k, 8 + 9 * k, 'S') for k in range(6)]
def C(b, de, a, cada, dur=2): return [(t, t + dur, b) for t in range(de, a, cada)]
PRUEBAS = [
 dict(B, n='ki blasts seguidos', p0=C('T', 5, 60, 6, 2)),
 dict(B, n='ki blast cargado', p0=[(5, 40, 'T')]),
 dict(B, n='ki blast en el dash', dist=150, p0=[(5, 60, 'X+up'), (20, 22, 'T')]),
 dict(B, n='ki blast en el salto', p0=[(5, 7, 'R1'), (12, 14, 'T')]),
 dict(B, n='cargar ki', gauge=[(0, 0xC, 20000), (0, 0x14, 300000)], p0=[(5, 200, 'L2')]),
 dict(B, n='guardia contra el combo', dist=9, p0=[(3, 80, 'O')], p1=R),
 dict(B, n='guardia contra el golpe cargado', dist=9, p0=[(3, 90, 'O')], p1=[(5, 56, 'S')]),
 dict(B, n='guardia baja contra el combo', dist=9, p0=[(3, 80, 'O+dn')], p1=R),
]
