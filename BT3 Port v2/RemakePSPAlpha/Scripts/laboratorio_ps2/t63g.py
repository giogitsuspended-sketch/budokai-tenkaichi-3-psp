# t63g, romper la guardia (RESULTADO_63): Goku (Early) (lado 0) ataca a Gohan (nino) (lado 1), que mantiene O (guardia)
# desde t3. Escenario 0, base_lejos. Con sonido.
KI = [(0, 0xC, 100000), (1, 0xC, 100000), (0, 0x14, 500000)]
G = [(3, 250, 'O')]
B = dict(gauge=KI, dist=9, max=300, p1=G)
R = lambda n: [(5 + 9 * k, 8 + 9 * k, 'S') for k in range(n)]
PRUEBAS = [
 dict(B, n='golpe cargado contra la guardia', p0=[(5, 56, 'S')]),
 dict(B, n='golpe cargado arriba contra la guardia', p0=[(5, 56, 'S+up')]),
 dict(B, n='combo de 6 contra la guardia', p0=R(6)),
 dict(B, n='combo de 10 contra la guardia', p0=R(10)),
 dict(B, n='combo de 4 y cargado contra la guardia', p0=R(4) + [(45, 96, 'S')]),
 dict(B, n='Blast 2 rush (L2+T+arriba) contra la guardia', dist=80, p0=[(5, 14, 'L2'), (8, 10, 'L2+T+up')]),
 dict(B, n='Blast 2 rush de cerca contra la guardia', dist=20, p0=[(5, 14, 'L2'), (8, 10, 'L2+T+up')]),
 dict(B, n='golpe cargado sin guardia (referencia)', p0=[(5, 56, 'S')], p1=[]),
]
