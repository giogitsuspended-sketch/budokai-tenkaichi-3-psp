# t63h, combos que acaban en golpe con direccion contra la guardia (como t63g): Goku (Early) contra Gohan (nino), base_lejos.
KI = [(0, 0xC, 100000), (1, 0xC, 100000), (0, 0x14, 500000)]
B = dict(gauge=KI, dist=9, max=300, p1=[(3, 250, 'O')])
R = lambda n: [(5 + 9 * k, 8 + 9 * k, 'S') for k in range(n)]
PRUEBAS = [dict(B, n='combo de %d y S+%s contra la guardia' % (n, d), p0=R(n) + [(5 + 9 * n, 8 + 9 * n, 'S+' + d)])
           for n, d in ((4, 'up'), (4, 'dn'), (4, 'lf'), (2, 'up'), (5, 'up'))] + [
    dict(B, n='combo de 4 y cargado arriba contra la guardia', p0=R(4) + [(45, 96, 'S+up')]),
    dict(B, n='combo de 4 y T contra la guardia', p0=R(4) + [(45, 48, 'T')]),
    dict(B, n='combo de 4 y X+arriba contra la guardia', p0=R(4) + [(45, 48, 'X+up')])]
