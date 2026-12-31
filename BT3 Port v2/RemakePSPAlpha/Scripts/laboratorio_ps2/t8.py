# movimiento sin dash: andar, saltar, subir, bajar, pasos
KI = [(0, 0xC, 90000), (1, 0xC, 90000)]
B = dict(dist=9, rumbo=160, gauge=KI)
PRUEBAS = [
 dict(B, n='andar adelante de lejos', dist=80, p0=[(5, 60, 'up')]),
 dict(B, n='andar de lado cerca', p0=[(5, 60, 'lf')]),
 dict(B, n='andar atras cerca', p0=[(5, 90, 'dn')]),
 dict(B, n='salto', p0=[(5, 7, 'R1')]),
 dict(B, n='subir y bajar', p0=[(5, 60, 'R1'), (90, 150, 'R2')]),
 dict(B, n='subida rapida', p0=[(5, 60, 'R1x2+R1')]),
 dict(B, n='bajada rapida', alto=300, p0=[(5, 60, 'R2x2+R2')]),
 dict(B, n='pasos', p0=[(5, 7, 'X+lf'), (45, 47, 'X+dn'), (90, 92, 'X+rt'), (130, 132, 'X+up')]),
]
