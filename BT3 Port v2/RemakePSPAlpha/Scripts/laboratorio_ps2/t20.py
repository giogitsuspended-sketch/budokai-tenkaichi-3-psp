# Max Power sin Power Guard, ki blasts que rebotan, guardia rota, lanzamientos gigante y en picado, dash desvanecido 0x35
KI = [(0, 0xC, 90000), (1, 0xC, 90000)]
B = dict(dist=9, rumbo=160, gauge=KI)
MP = dict(B, poke=[(0, 0x1085, 'B', 0x68)], gauge=KI + [(0, 0x1C, 30000)])
def s(n, de=5): return [(de + 9 * k, de + 3 + 9 * k, 'S') for k in range(n)]
def C(b, de, a, cada, dur=2): return [(t, t + dur, b) for t in range(de, a, cada)]
PRUEBAS = [
 dict(MP, n='Max Power sin power guard contra el combo', p1=s(5), p0=[]),
 dict(MP, n='ki blasts que rebotan', dist=40, param=[(0, 0x18, 0x40187391)], p1=C('T', 5, 35, 6), p0=[]),
 dict(B, n='guardia rota', gauge=[(0, 0xC, 30000), (1, 0xC, 90000)], p1=[(5, 120, 'S')], p0=[(3, 200, 'O')]),
 dict(B, n='lanzamiento gigante', p0=[(5, 8, 'up'), (6, 8, 'T')], p1=[]),
 dict(B, n='lanzamiento gigante y machacar', p0=[(5, 8, 'up'), (6, 8, 'T')], p1=C('O', 6, 100, 3, 1)),
 dict(MP, n='dash desvanecido 0x35', dist=40, param=[(0, 0x18, 0x40187319)], p0=[(4, 40, 'lf'), (6, 9, 'O')], p1=[]),
 dict(B, n='lanzamiento en picado', param=[(0, 0x10, 0x240200)], p0=[(5, 6, 'X'), (8, 9, 'X')], p1=[]),
 dict(B, n='dos combos a la vez', p0=s(5), p1=s(5, 9)),
]
