# t60: el Ultimate de los 8 de t59 que no lo sacaron. Le faltaba ki: 81 de las 161 formas gastan 100000 y la prueba daba 90000.
# Lo demás, igual que en t59: Max Power, 4 barras de blast y las mismas bases.
KI = [(0, 0xC, 100000), (1, 0xC, 90000), (0, 0x14, 500000), (0, 0x1C, 30000)]
PRUEBAS = [dict(base=b, port=(p, '0'), p1=[], n=n + ': Ultimate con 100000 de ki', dist=150, rumbo=160, max=700,
                poke=[(0, 0x1085, 'B', 0x68)], gauge=KI, p0=[(5, 14, 'L2'), (8, 10, 'L2+T+dn')]) for b, p, n in (
    ('base_chiaotzu_goku.p2s', '12', 'Chiaotzu'),
    ('base_saibaman_goku.p2s', '34', 'Saibamen'),
    ('base_kid_buu_goku.p2s', '59', 'Kid Buu'),
    ('base_dodoria_goku.p2s', '41', 'Dodoria'),
    ('base_broly_lss_goku.p2s', '72\np1_forma = 2', 'Broly (Legendary Super Saiyan)'),
    ('base_a16_goku.p2s', '55', 'Android #16'),
    ('base_a17_goku.p2s', '54', 'Android #17'),
    ('base_dabura_goku.p2s', '61', 'Demon King Dabura'),
)]
