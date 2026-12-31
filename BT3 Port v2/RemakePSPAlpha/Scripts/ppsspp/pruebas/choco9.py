from choco3 import *
import sys,pickle
esc=int(sys.argv[1]); n=int(sys.argv[2])
c,C=casos(esc,n,esc+31); nom=f'c9_{esc}'
lote(f'p1 = 0\np2 = Super Buu\nmapa = {esc}\n',C,nom)
D=[]
for k in C:
    p,cam=lee(nom,k['n']); ts=sorted(cam); T=ts[-1]
    if p[0,0]['hp']-p[T,0]['hp']<5000: continue
    f=lambda t: math.dist([x/1000 for x in cam[t][:3]],[p[t,0]['pos'][0],p[t,0]['pos'][1]+1,p[t,0]['pos'][2]])
    d=[round(f(t),1) for t in (3,205,212,225,245,270,300,T)]
    if min(d[3:])<3: print(k['n'],'ojo-jug en 3,205,212,225,245,270,300,fin',d,'pos',p[T,0]['pos'],'buu',p[T,1]['pos'],'anim',p[T,0]['anim'],'alto',round(cam[T][1]/1000-p[T,0]['pos'][1],1)); D.append(k)
print(len(D),'cerca')
