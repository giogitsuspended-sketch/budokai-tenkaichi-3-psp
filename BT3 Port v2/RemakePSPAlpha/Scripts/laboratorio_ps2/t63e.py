# t63e, como t63d pero con el golpe en el vuelo (25..32 a 150; 25..39 a 300) y en la parada (32..35 a 150).
KI = [(0, 0xC, 100000), (1, 0xC, 100000)]
B = dict(gauge=KI, dist=150, max=300)
D = [(5, 8, 'L2+X')]
PRUEBAS = [dict(B, n='dash dragon + S en t%d, a 150' % k, p0=D + [(k, k + 3, 'S')]) for k in (26, 28, 33, 35)] + [
    dict(B, dist=300, n='dash dragon + S en t%d, a 300' % k, p0=D + [(k, k + 3, 'S')]) for k in (27, 32, 37, 40)]
