# (grabada como t22 el 23-12-2026; renumerada: Opus 5.6 usa t19..t21)
# entradas de t2 / t3 / t8 / t9 hechas por un personaje grande: Frieza 2.a forma (rival, lado 1) contra Super Vegeta
# En base_vegeta_frieza el lado 0 sin guion lo mueve la IA: p0=[] lo deja quieto
KI = [(0, 0xC, 90000), (1, 0xC, 90000)]
KI2 = [(0, 0xC, 90000), (1, 0xC, 90000), (0, 0x14, 500000), (1, 0x14, 500000)]
V = dict(base='base_svegeta_frieza2.p2s', port=('10\np1_forma = 2', '42\np2_forma = 1'), cam=(171.7, -8.3), gauge=KI2)
L = dict(rumbo=160, gauge=KI)
PRUEBAS = [
 dict(V, n='cargado neutro + X (t2/02)', dist=9, p0=[], p1=[(5, 56, 'S'), (84, 86, 'X')]),
 dict(V, n='rush x6 (t2/07)', dist=9, p0=[], p1=[(5 + 9 * k, 8 + 9 * k, 'S') for k in range(6)]),
 dict(V, n='agarre X X (t2/08)', dist=9, p0=[], p1=[(5, 6, 'X'), (8, 9, 'X')]),
 dict(V, n='desvanecido neutro (t3/02)', dist=9, p0=[], p1=[(5, 56, 'S'), (64, 66, 'T')]),
 dict(V, n='dash dragon + S (t3/09)', dist=150, p0=[], p1=[(5, 8, 'L2+X'), (14, 17, 'S'), (60, 62, 'S')]),
 dict(V, n='andar de lado cerca (t8/03)', dist=9, p0=[], p1=[(5, 60, 'lf')]),
 dict(V, n='pasos (t8/09)', dist=9, p0=[], p1=[(5, 7, 'X+lf'), (45, 47, 'X+dn'), (90, 92, 'X+rt'), (130, 132, 'X+up')]),
 dict(V, n='dash hasta el rival (t9/09)', dist=40, p0=[], p1=[(5, 100, 'X+up')]),
]
