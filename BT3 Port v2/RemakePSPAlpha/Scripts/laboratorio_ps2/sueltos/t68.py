def B(blast): return dict(port=('14','13'), extra='equipo1 = 17\n', modo='agresivo', lado_cam=(0,0), seg=4, dist=60, p1=[(1,2,'')], gauge=[(0,0,20000),(1,0,20000),(0,0xC,100000),(1,0xC,100000),(0,0x14,blast)])
def E(d): return [(110,115,d),(115,136,'R3+'+d),(136,140,d)]
PRUEBAS=[dict(B(400000),n='Super Gogeta',p0=E('rt')),dict(B(300000),n='Vegito',p0=E('lf')),dict(B(400000),n='Super Vegito',p0=E('up'))]
