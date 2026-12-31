import os, sys
sys.path.insert(0, os.getcwd())
from obj66 import KI, obj, s

# esquivar tecnicas pulsando a tiempo. Escrito por Claude.
B = dict(dist=60, rumbo=160, gauge=KI)
N = [(1, 2, '')]
PRUEBAS = [dict(B, n='rayo del rival, O en %d' % t, p1=[(5, 8, 'L2+T')], p0=[(t, t + 2, 'O')]) for t in (34, 35, 36, 37)] \
    + [dict(B, n='carrera del jugador, O del rival en %d' % t, p0=[(5, 8, 'L2+T+up')], p1=[(t, t + 2, 'O')]) for t in (49, 50, 51)] \
    + [dict(B, n='rafaga del rival, O en 52', p1=[(5, 8, 'L2+T+up')], p0=[(52, 54, 'O')])]
