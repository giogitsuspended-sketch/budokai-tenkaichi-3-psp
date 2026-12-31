# guardia rota: el defensor mantiene O y el atacante, en Max Power, suelta el golpe cargado de nivel 2 (en Max Power la
# carga de □ vuelve a empezar 0x4A..0x4B antes de soltarse, como en t5/04: registro de ataque 0x1D). El agarre gigante que
# conecta (con base_recoome_janemba: Janemba es gigante) va en 07..09.
# En base_svegeta_frieza2 el lado 0 aterriza (0x11) hasta la 10 y sin guion lo mueve la IA: sus entradas desde la 25
KI = [(0, 0xC, 90000), (1, 0xC, 90000)]
B = dict(dist=9, rumbo=160, gauge=KI)
KI2 = [(0, 0xC, 90000), (1, 0xC, 90000), (0, 0x14, 500000), (1, 0x14, 500000)]
V = dict(base='base_svegeta_frieza2.p2s', port=('10\np1_forma = 2', '42\np2_forma = 1'), cam=(171.7, -8.3), dist=9,
         gauge=KI2)
RJ = dict(base='base_recoome_janemba.p2s', port=('36', '75'), dist=9, gauge=KI)
AG = [(5, 10, 'up'), (6, 8, 'T')]
def C(b, de, a, cada, dur=2): return [(t, t + dur, b) for t in range(de, a, cada)]
def MP(lado, ki): return dict(poke=[(lado, 0x1085, 'B', 0x68)], gauge=ki + [(lado, 0x1C, 30000)])
PRUEBAS = [
 dict(B, n='Gohan nino MP cargado nivel 2 contra la guardia', **MP(1, KI), p0=[(3, 200, 'O')], p1=[(5, 56, 'S')]),
 dict(B, n='Gohan nino MP cargado mas largo contra la guardia', **MP(1, KI), p0=[(3, 200, 'O')], p1=[(5, 90, 'S')]),
 dict(B, n='Goku MP cargado nivel 2 contra la guardia', **MP(0, KI), p0=[(5, 56, 'S')], p1=[(3, 200, 'O')]),
 dict(V, n='Super Vegeta MP cargado contra la guardia', **MP(0, KI2), p0=[(25, 76, 'S')], p1=[(3, 200, 'O')]),
 dict(V, n='Frieza 2.a MP cargado contra la guardia', **MP(1, KI2), p0=[(25, 200, 'O')], p1=[(5, 56, 'S')]),
 dict(RJ, n='agarre fuerte de Recoome a Janemba (gigante)', p0=AG, p1=[]),
 dict(RJ, n='agarre fuerte a Janemba y machaca', p0=AG, p1=C('S', 8, 90, 3, 1)),
 dict(RJ, n='agarre normal X X a Janemba (gigante)', p0=[(5, 6, 'X'), (8, 9, 'X')], p1=[]),
]
