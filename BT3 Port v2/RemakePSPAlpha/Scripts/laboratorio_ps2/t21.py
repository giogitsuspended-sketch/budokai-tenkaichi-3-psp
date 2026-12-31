# guardias a tiempo con el remate del combo 4 + T (registro 0x4B, flag 0x10: guardia A y C sí, B no), desvío a tiempo,
# toque de □ que empieza en un ki blast, golpe cargado en Max Power contra la guardia y rebote de un ki blast cargado
KI = [(0, 0xC, 90000), (1, 0xC, 90000)]
B = dict(dist=9, rumbo=160, gauge=KI)
MP = dict(B, poke=[(0, 0x1085, 'B', 0x68)], gauge=KI + [(0, 0x1C, 30000)])
def s(n, de=5): return [(de + 9 * k, de + 3 + 9 * k, 'S') for k in range(n)]
def C(b, de, a, cada, dur=2): return [(t, t + dur, b) for t in range(de, a, cada)]
R4 = s(4) + [(41, 43, 'T')]
PRUEBAS = [
 dict(B, n='remate 4 + T contra O', p1=R4, p0=[(42, 100, 'O')]),
 dict(B, n='remate 4 + T contra O abajo', p1=R4, p0=[(42, 100, 'O+dn')]),
 dict(B, n='remate 4 + T contra O arriba', p1=R4, p0=[(42, 100, 'O+up')]),
 dict(B, n='desvio a tiempo del segundo ki blast', p1=C('T', 5, 35, 6), p0=[(12, 70, 'O'), (14, 16, 'lf')]),
 dict(B, n='desvio a tiempo del tercero', p1=C('T', 5, 35, 6), p0=[(12, 70, 'O'), (21, 23, 'lf')]),
 dict(B, n='ki blast y toque de S', p1=[(5, 7, 'T'), (15, 18, 'S')], p0=[]),
 dict(B, n='cargado en Max Power contra O', poke=[(1, 0x1085, 'B', 0x68)], gauge=KI + [(1, 0x1C, 30000)],
      p1=[(5, 120, 'S')], p0=[(3, 200, 'O')]),
 dict(MP, n='rebote de un ki blast cargado', dist=40, param=[(0, 0x18, 0x40187391)], p1=[(5, 40, 'T')], p0=[]),
]
