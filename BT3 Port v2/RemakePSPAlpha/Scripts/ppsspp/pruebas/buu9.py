from lote import *
import math
C=[dict(n='b120',g='G 1 100000\nB 1 600000\nK 3 7 16 0 0\nK 4 7 20 0 -100\nP 0 66070 0 33980 -1170\nP 1 -40000 0 -20000 630',t=420),dict(n='b30',g='G 1 100000\nB 1 600000\nK 3 7 16 0 0\nK 4 7 20 0 -100\nP 0 66070 0 33980 -1170\nP 1 60700 0 31200 630',t=420)]
lote('p1 = Android #19\np2 = Super Buu\nmapa = 9\n',C,'buu9')
for c in C:
    p,cam=lee('buu9',c['n']); print(c['n']); ant=None
    for t in sorted(cam):
        if (t,0) not in p: continue
        k=(p[t,1]['anim'],p[t,0]['anim'])
        if k!=ant or t%60==0: print(t,'19',p[t,0]['pos'],'%x'%k[1],'buu',p[t,1]['pos'],'%x'%k[0],'cam',[round(x/1000,1) for x in cam[t][:3]])
        ant=k
