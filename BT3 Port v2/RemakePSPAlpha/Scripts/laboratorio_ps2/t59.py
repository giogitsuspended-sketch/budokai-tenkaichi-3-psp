# t59: 12 personajes nunca grabados (lado 0) contra Goku (Early) (lado 1), escenario 0 (Wasteland - Noon). Bases por los
# menús, los dos en 0xB (solo en ps2_savestates_NO_COMPARTIR). Por personaje: rush x5, golpe cargado, agarre, los dos
# Blast 2 y el Ultimate (Max Power). `port`: su índice en el menú del port.
KI = [(0, 0xC, 90000), (1, 0xC, 90000), (0, 0x14, 500000)]
def T(d=''): return [(5, 14, 'L2'), (8, 10, 'L2+T' + d)]
PORT = {'Chiaotzu': '12', 'Saibamen': '34', 'Kid Buu': '59', 'Nappa': '33', 'Dodoria': '41', 'Majin Buu': '56',
 'Broly (Legendary Super Saiyan, forma 3)': '72\np1_forma = 2', 'Great Ape Nappa (Nappa forma 2)': '33\np1_forma = 1',
 'Android #16': '55', 'Android #17': '54', 'Cell (Perfect, forma 3)': '49\np1_forma = 2', 'Demon King Dabura': '61'}
LUCHADORES = [  # (base, nombre, tipo)
 ('base_chiaotzu_goku.p2s', 'Chiaotzu', 'pequeño'),
 ('base_saibaman_goku.p2s', 'Saibamen', 'pequeño'),
 ('base_kid_buu_goku.p2s', 'Kid Buu', 'pequeño'),
 ('base_nappa_goku.p2s', 'Nappa', 'grande'),
 ('base_dodoria_goku.p2s', 'Dodoria', 'grande'),
 ('base_majin_buu_goku.p2s', 'Majin Buu', 'grande'),
 ('base_broly_lss_goku.p2s', 'Broly (Legendary Super Saiyan, forma 3)', 'grande'),
 ('base_ozaru_nappa_goku.p2s', 'Great Ape Nappa (Nappa forma 2)', 'gigante'),
 ('base_a16_goku.p2s', 'Android #16', 'androide grande'),
 ('base_a17_goku.p2s', 'Android #17', 'androide'),
 ('base_cell_perfecto_goku.p2s', 'Cell (Perfect, forma 3)', 'androide'),
 ('base_dabura_goku.p2s', 'Demon King Dabura', 'espada'),
]
PRUEBAS = []
for base, nom, tipo in LUCHADORES:
    B = dict(base=base, port=(PORT[nom], '0'), gauge=KI, p1=[])
    PRUEBAS += [
     dict(B, n=nom + ': rush x5', dist=9, p0=[(5 + 9 * k, 8 + 9 * k, 'S') for k in range(5)]),
     dict(B, n=nom + ': golpe cargado', dist=9, p0=[(5, 56, 'S')]),
     dict(B, n=nom + ': agarre (X X)', dist=9, p0=[(5, 6, 'X'), (8, 9, 'X')]),
     dict(B, n=nom + ': Blast 2 (L2 + T)', dist=150, rumbo=160, max=500, p0=T()),
     dict(B, n=nom + ': Blast 2 (L2 + T + arriba)', dist=150, rumbo=160, max=500, p0=T('+up')),
     dict(B, n=nom + ': Ultimate (L2 + T + abajo, Max Power)', dist=150, rumbo=160, max=700,
          poke=[(0, 0x1085, 'B', 0x68)], gauge=KI + [(0, 0x1C, 30000)], p0=T('+dn')),
    ]

# Ultimate otra vez para los que no lo sacaron con la barra de blast tope a 400000 (4 barras): con el tope (+0x18) y la
# barra (+0x14) a 700000.
FALLARON = ('Chiaotzu', 'Saibamen', 'Kid Buu', 'Dodoria', 'Broly', 'Android #16', 'Android #17', 'Demon King Dabura')
KI7 = [(0, 0xC, 90000), (1, 0xC, 90000), (0, 0x18, 700000), (0, 0x14, 700000), (0, 0x1C, 30000)]
ULT2 = [dict(base=b, port=(PORT[n], '0'), p1=[], n=n + ': Ultimate con 7 barras de blast', dist=150, rumbo=160, max=700,
             poke=[(0, 0x1085, 'B', 0x68)], gauge=KI7, p0=T('+dn')) for b, n, t in LUCHADORES if n.startswith(FALLARON)]
# y otra vez, cerca (0.9 m) y con poca vida propia (10000)
ULT3 = [dict(p, n=p['n'].replace('7 barras de blast', '7 barras, cerca y con 10000 de vida'), dist=9, gauge=KI7 + [(0, 0x0, 10000)]) for p in ULT2]
