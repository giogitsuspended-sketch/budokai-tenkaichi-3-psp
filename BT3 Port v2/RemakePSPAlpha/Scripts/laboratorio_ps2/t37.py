# Recoome contra Janemba: dash desvanecido 0x35 (Max Power, dirección + O: entrada 49, BtlAct_TestPoweredSkill(8))
# y Power Guard de un gigante y de Recoome
# base_recoome_janemba.p2s: Recoome (chara 87, grande, flags 0x200: agarre 0xBB; flags2 0x80000: agarre fuerte 0xB6;
# flags3 0x40) contra Janemba (chara 137, gigante BtlParam_GetUnk2 4, flags3 0x40 y 0x8: dash desvanecido 0x35), escenario
# 0, hecho por los menús del juego el 23-12-2026. El lado 1 (Janemba, COM) sin guion lo mueve la IA y el lado 0 es el
# jugador: cada prueba da guion a los dos ([] = quieto)
KI = [(0, 0xC, 90000), (1, 0xC, 90000)]
R = dict(base='base_recoome_janemba.p2s', port=('36', '75'), dist=9, gauge=KI)
def s(n, de=5): return [(de + 9 * k, de + 3 + 9 * k, 'S') for k in range(n)]
def C(b, de, a, cada, dur=2): return [(t, t + dur, b) for t in range(de, a, cada)]
def MP(lado): return dict(poke=[(lado, 0x1085, 'B', 0x68)], gauge=KI + [(lado, 0x1C, 30000)])
PRUEBAS = [
 dict(R, n='0x35 Janemba MP arriba + O', dist=40, **MP(1), p0=[], p1=[(5, 12, 'up'), (7, 8, 'O')]),
 dict(R, n='0x35 Janemba MP izquierda + O', dist=40, **MP(1), p0=[], p1=[(5, 12, 'lf'), (7, 8, 'O')]),
 dict(R, n='0x35 Janemba MP abajo + O', dist=40, **MP(1), p0=[], p1=[(5, 12, 'dn'), (7, 8, 'O')]),
 dict(R, n='0x35 Janemba MP derecha + O cerca', dist=9, **MP(1), p0=[], p1=[(5, 12, 'rt'), (7, 8, 'O')]),
 dict(R, n='Power Guard: Janemba MP y combo', **MP(1), p0=s(5), p1=[]),
 dict(R, n='Power Guard: Janemba MP y cargado', **MP(1), p0=[(5, 56, 'S')], p1=[]),
 dict(R, n='Power Guard: Recoome MP y combo', **MP(0), p0=[], p1=s(5)),
 dict(R, n='Janemba sin MP: arriba + O', dist=40, p0=[], p1=[(5, 12, 'up'), (7, 8, 'O')]),
]
