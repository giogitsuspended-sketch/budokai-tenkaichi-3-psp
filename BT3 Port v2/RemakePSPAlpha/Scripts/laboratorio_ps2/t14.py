# estallido de Max Power, onda 0x42 (LOCKON dos veces) y machacar / recuperarse, con BTLB_ANY_FACE
KI = [(0, 0xC, 90000), (1, 0xC, 90000)]
MP = [(0, 0xC, 95000), (1, 0xC, 90000), (0, 0x14, 500000)]
B = dict(dist=9, rumbo=160, gauge=KI)
def s(n, de=5): return [(de + 9 * k, de + 3 + 9 * k, 'S') for k in range(n)]
def C(b, de, a, cada, dur=2): return [(t, t + dur, b) for t in range(de, a, cada)]
PRUEBAS = [
 dict(B, n='estallido de Max Power cerca', gauge=MP, p0=[(5, 200, 'L2')]),
 dict(B, n='estallido de Max Power a 45', dist=45, gauge=MP, p0=[(5, 200, 'L2')]),
 dict(B, n='estallido contra la guardia', gauge=MP, p0=[(5, 200, 'L2')], p1=[(3, 200, 'O')]),
 dict(B, n='onda 0x42 en un combo', p1=s(5), p0=[(24, 26, 'L1'), (28, 30, 'L1')]),
 dict(B, n='onda 0x42 en un vuelo', p1=[(5, 56, 'S')], p0=[(68, 70, 'L1'), (72, 74, 'L1')]),
 dict(n='remate arriba del rival + abajo', dist=9, gauge=KI, p1=s(3) + [(31, 36, 'up'), (32, 34, 'T')], p0=[(45, 90, 'dn')] + C('S', 50, 90, 4)),
 dict(n='golpe cargado del rival + machacar', dist=9, gauge=KI, p1=[(5, 56, 'S')], p0=C('S', 70, 230, 3)),
 dict(B, n='esquiva justa', p1=s(3), p0=[(10, 11, 'O')]),
]
