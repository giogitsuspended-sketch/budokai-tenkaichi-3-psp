# dash: los que no se habian comparado
KI = [(0, 0xC, 90000), (1, 0xC, 90000)]
B = dict(dist=80, rumbo=160, gauge=KI)
PRUEBAS = [
 dict(B, n='X solo de lejos', dist=150, p0=[(5, 60, 'X')]),
 dict(B, n='dash atras', p0=[(5, 50, 'X+dn')]),
 dict(B, n='dash corto y parar', dist=150, p0=[(5, 16, 'X+up')]),
 dict(B, n='dash subiendo', p0=[(5, 50, 'X+up+R1')]),
 dict(B, n='dash con giro', dist=150, p0=[(5, 25, 'X+up'), (25, 60, 'X+rt')]),
 dict(B, n='dash dragon de lado', p0=[(5, 8, 'L2+X+lf'), (8, 50, 'lf')]),
 dict(B, n='dash dragon sin golpe', dist=60, p0=[(5, 8, 'L2+X')]),
 dict(B, n='dash hasta el rival', dist=40, p0=[(5, 100, 'X+up')]),
]
