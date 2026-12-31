# dash sin objetivo fijado, cadena de desvanecimientos (0x20..0x23 desde el golpe 0x44 y 0x24 detrás) y guardia contra
# ki blasts con ○ + lado (0x3B / 0x3D, condición 43). Sin fijar: flag 5 (bit 5 de chr + 0x1085) quitado en el savestate;
# solo vuelve cerca (BtlChar_UpdateLockOn, btl_char_flag.c:153)
KI = [(0, 0xC, 90000), (1, 0xC, 90000)]
B = dict(dist=9, rumbo=160, gauge=KI)
SIN = [(0, 0x1085, 'B', 0x08)]
def s(n, de=5): return [(de + 9 * k, de + 3 + 9 * k, 'S') for k in range(n)]
# el jugador: dos golpes y paso de desvanecimiento a la izquierda desde el combo (0x21 con el anterior 0x44: flag 0x83)
V = s(2) + [(20, 22, 'O+lf')]
PRUEBAS = [
 dict(B, n='dash sin fijar', dist=80, poke=SIN, p0=[(5, 60, 'X+up')]),
 dict(B, n='dash sin fijar con giro', dist=150, poke=SIN, p0=[(5, 25, 'X+up'), (25, 60, 'X+rt')]),
 dict(B, n='dash dragon sin fijar', dist=60, poke=SIN, p0=[(5, 8, 'L2+X')]),
 dict(B, n='desvanecimiento y O del rival a 24', p0=V, p1=[(24, 25, 'O')]),
 dict(B, n='desvanecimiento y O del rival a 27', p0=V, p1=[(27, 28, 'O')]),
 dict(B, n='desvanecimiento y O del rival a 30', p0=V, p1=[(30, 31, 'O')]),
 dict(B, n='guardia y lado contra ki blasts', dist=40, p1=[(5, 7, 'T'), (15, 17, 'T'), (25, 27, 'T')],
      p0=[(3, 80, 'O'), (10, 11, 'lf'), (20, 21, 'lf'), (30, 31, 'lf')]),
 dict(B, n='guardia y lado contra ki blast cargado', dist=40, p1=[(5, 40, 'T')],
      p0=[(3, 90, 'O'), (38, 39, 'lf'), (44, 45, 'lf'), (50, 51, 'lf')]),
]
