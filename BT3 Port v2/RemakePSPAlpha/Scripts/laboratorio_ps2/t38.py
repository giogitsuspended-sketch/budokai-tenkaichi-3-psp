# agarre fuerte 0xB6 de Recoome a Janemba (gigante) acercándose antes: en t33/07 el cuerpo del gigante los separa a 24
# unidades y el agarre no avanza (no conecta). Aquí: andando, con dash, nada más acabar el dash y en el aire
KI = [(0, 0xC, 90000), (1, 0xC, 90000)]
R = dict(base='base_recoome_janemba.p2s', port=('36', '75'), dist=9, gauge=KI)
AG = lambda t: [(t, t + 5, 'up'), (t + 1, t + 3, 'T')]
PRUEBAS = [
 dict(R, n='andar hacia Janemba y agarre fuerte', p0=[(5, 40, 'up')] + AG(40), p1=[]),
 dict(R, n='dash hacia Janemba y agarre fuerte', dist=60, p0=[(5, 40, 'X+up')] + AG(40), p1=[]),
 dict(R, n='dash corto y agarre fuerte al acabar', dist=60, p0=[(5, 30, 'X+up'), (30, 31, 'up')] + AG(31), p1=[]),
 dict(R, n='agarre fuerte a 30', dist=30, p0=AG(5), p1=[]),
 dict(R, n='subir, acercarse y agarre fuerte', p0=[(5, 15, 'R1'), (15, 45, 'up')] + AG(45), p1=[]),
]
