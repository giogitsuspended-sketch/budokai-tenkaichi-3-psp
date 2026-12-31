# entradas de t2 / t3 / t8 / t9 hechas por un personaje gigante: Janemba (lado 1) contra Recoome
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
 dict(R, n='cargado neutro + X (t2/02)', dist=9, p0=[], p1=[(5, 56, 'S'), (84, 86, 'X')]),
 dict(R, n='rush x6 (t2/07)', dist=9, p0=[], p1=[(5 + 9 * k, 8 + 9 * k, 'S') for k in range(6)]),
 dict(R, n='agarre X X (t2/08)', dist=9, p0=[], p1=[(5, 6, 'X'), (8, 9, 'X')]),
 dict(R, n='desvanecido neutro (t3/02)', dist=9, p0=[], p1=[(5, 56, 'S'), (64, 66, 'T')]),
 dict(R, n='dash dragon + S (t3/09)', dist=150, p0=[], p1=[(5, 8, 'L2+X'), (14, 17, 'S'), (60, 62, 'S')]),
 dict(R, n='andar de lado cerca (t8/03)', dist=9, p0=[], p1=[(5, 60, 'lf')]),
 dict(R, n='pasos (t8/09)', dist=9, p0=[], p1=[(5, 7, 'X+lf'), (45, 47, 'X+dn'), (90, 92, 'X+rt'), (130, 132, 'X+up')]),
 dict(R, n='dash hasta el rival (t9/09)', dist=40, p0=[], p1=[(5, 100, 'X+up')]),
]
