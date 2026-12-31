# guardias a tiempo (flag 0x41: solo contra golpes con el flag 0x10, el primero de un combo o los cargados), desvío a
# tiempo de un ki blast y Power Guard. `param=[(lado, desplazamiento, valor)]`: el parámetro del personaje (BtlParam) en
# la PS2 y la orden Q en el port; +0x18 = flags3 (habilidades de Max Power; 0x40 = Power Guard)
KI = [(0, 0xC, 90000), (1, 0xC, 90000)]
B = dict(dist=9, rumbo=160, gauge=KI)
MP = dict(B, poke=[(0, 0x1085, 'B', 0x68)], gauge=KI + [(0, 0x1C, 30000)])
def s(n, de=5): return [(de + 9 * k, de + 3 + 9 * k, 'S') for k in range(n)]
TS = [(5, 7, 'T'), (12, 15, 'S')]
PRUEBAS = [
 dict(B, n='ki blast y rush contra O', p1=TS, p0=[(14, 60, 'O')]),
 dict(B, n='ki blast y rush contra O arriba', p1=TS, p0=[(14, 60, 'O+up')]),
 dict(B, n='ki blast y rush contra O abajo', p1=TS, p0=[(14, 60, 'O+dn')]),
 dict(B, n='combo y cargado corto contra O', p1=s(2) + [(23, 33, 'S')], p0=[(15, 90, 'O')]),
 dict(B, n='combo y cargado arriba contra O arriba', p1=s(2) + [(23, 33, 'S+up')], p0=[(15, 90, 'O+up')]),
 dict(B, n='ki blasts contra O y lado', p1=[(5 + 6 * k, 7 + 6 * k, 'T') for k in range(5)],
      p0=[(13, 70, 'O'), (16, 18, 'lf'), (34, 36, 'lf')]),
 dict(MP, n='power guard contra el combo', param=[(0, 0x18, 0x40187351)], p1=s(5), p0=[]),
 dict(MP, n='power guard contra el golpe cargado', param=[(0, 0x18, 0x40187351)], p1=[(5, 56, 'S')], p0=[]),
]
