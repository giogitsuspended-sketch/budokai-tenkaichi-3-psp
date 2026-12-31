KI = [(0, 0xC, 90000), (1, 0xC, 90000)]
R = [(5 + 9 * k, 8 + 9 * k, 'S') for k in range(6)]
def s(n, de=5): return [(de + 9 * k, de + 3 + 9 * k, 'S') for k in range(n)]
PRUEBAS = [
 dict(n='sonic sway', dist=9, gauge=KI, p0=[(4, 60, 'O'), (8, 10, 'T')], p1=R),
 dict(n='esquiva a tiempo', dist=9, gauge=KI, p0=[(9, 11, 'O')], p1=R),
 dict(n='z counter', dist=9, gauge=KI, p0=[(10, 11, 'S+up')], p1=R),
 dict(n='combo + desvanecerse + S', dist=9, gauge=KI, p0=s(2) + [(22, 26, 'O+lf'), (32, 35, 'S'), (41, 44, 'S')]),
 dict(n='combo + X + S', dist=9, gauge=KI, p0=s(5) + [(52, 54, 'X'), (62, 65, 'S')]),
 dict(n='combo + golpe cargado + T', dist=9, gauge=KI, p0=s(3) + [(32, 60, 'S'), (66, 100, 'T')]),
 dict(n='combo + T', dist=9, gauge=KI, p0=s(3) + [(32, 34, 'T'), (60, 63, 'S')]),
 dict(n='combo + arriba T + X', dist=9, gauge=KI, p0=s(3) + [(31, 36, 'up'), (32, 34, 'T'), (52, 60, 'X')]),
]
