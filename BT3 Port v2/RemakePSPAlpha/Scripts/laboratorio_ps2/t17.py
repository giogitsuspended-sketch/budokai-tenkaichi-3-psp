# Vegeta Super Saiyan contra Frieza 1st Form: lo básico de t2 / t3 / t8 / t9 con otros personajes. El jugador aterriza
# las 10 primeras actualizaciones (0x11): las entradas van desde la 25
KI = [(0, 0xC, 90000), (1, 0xC, 90000), (0, 0x14, 500000), (1, 0x14, 500000)]
B = dict(base='base_vegeta_frieza.p2s', port=('10\np1_forma = 1', '42\np2_forma = 0'), cam=(171.4, -8.4), gauge=KI)
def s(n, de=25): return [(de + 9 * k, de + 3 + 9 * k, 'S') for k in range(n)]
PRUEBAS = [
 dict(B, n='combo de 3 y remate abajo', dist=9, p0=s(3) + [(51, 56, 'dn'), (52, 54, 'T')]),
 dict(B, n='ki blast', dist=40, p0=[(25, 27, 'T')]),
 dict(B, n='dash dragon', dist=60, p0=[(25, 28, 'L2+X')]),
 dict(B, n='dash atras', dist=9, p0=[(25, 70, 'X+dn')]),
 dict(B, n='guardia contra el combo', dist=9, p0=[(20, 120, 'O')], p1=s(5)),
 dict(B, n='desvanecimiento y O del rival a 44', dist=9, p0=s(2) + [(40, 42, 'O+lf')], p1=[(44, 45, 'O')]),
 dict(B, n='desvanecimiento y O del rival a 47', dist=9, p0=s(2) + [(40, 42, 'O+lf')], p1=[(47, 48, 'O')]),
 dict(B, n='subir y bajar', dist=30, p0=[(25, 50, 'R1'), (60, 85, 'R2')]),
]
