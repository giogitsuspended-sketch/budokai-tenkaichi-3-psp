# persecuciones (Lightning Attack): golpe cargado que lo saca volando (0xD5) y, con el rival volando, L2 + X (condición
# 20 con objetivo fijado y BtlOpp_GetSeenAction 0xD5: dash circular 0x33, btl_act_h_b.c:2182), golpes desde él
# (0x6B..0x6F) o el dash dragón
KI = [(0, 0xC, 90000), (1, 0xC, 90000)]
B = dict(dist=9, rumbo=160, gauge=KI)
CARGADO = [(5, 56, 'S')]
def C(b, de, a, cada, dur=2): return [(t, t + dur, b) for t in range(de, a, cada)]
PRUEBAS = [
 dict(B, n='cargado y L2X', p0=CARGADO + [(64, 67, 'L2+X')]),
 dict(B, n='cargado, L2X y S', p0=CARGADO + [(64, 67, 'L2+X')] + C('S', 70, 130, 4)),
 dict(B, n='cargado, L2X y S arriba', p0=CARGADO + [(64, 67, 'L2+X')] + C('S+up', 70, 130, 4)),
 dict(B, n='cargado, L2X y S abajo', p0=CARGADO + [(64, 67, 'L2+X')] + C('S+dn', 70, 130, 4)),
 dict(B, n='cargado y X', p0=CARGADO + [(64, 110, 'X')]),
 dict(B, n='cargado y L2X con direccion', p0=CARGADO + [(64, 67, 'L2+X+rt')] + C('S', 70, 130, 4)),
 dict(B, n='cadena: L2X y S dos veces', p0=CARGADO + C('L2+X', 64, 200, 12, 3) + C('S', 70, 200, 4)),
 dict(B, n='cargado y ki blast', p0=CARGADO + C('T', 64, 100, 4)),
]
