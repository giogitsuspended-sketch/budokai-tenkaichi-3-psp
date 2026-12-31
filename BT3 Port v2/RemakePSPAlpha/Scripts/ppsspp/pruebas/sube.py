import math,random,sys
from lote import *
from flota import suelos
from col import Col
import warnings; warnings.filterwarnings('ignore')
niv=int(sys.argv[2]) if len(sys.argv)>2 else 3; NN=int(sys.argv[3]) if len(sys.argv)>3 else 12
def casos(e,n):
    c=Col(e); r=random.Random(e+5); C=[]
    J=[(x,z) for x,z in [(0.3,0.4)]+[(r.uniform(-60,60),r.uniform(-60,60)) for _ in range(200)] if any(-3<s<20 for s in suelos(c,x,z))]
    i=0
    while len(C)<n:
        a=r.uniform(0,2*math.pi); R=r.uniform(15,c.radio-15); x,z=R*math.sin(a),R*math.cos(a)
        if any(s>-45 for s in suelos(c,x,z)): 
            i+=1
            if i>4000: break
            if len(C)%2==0 or i<1000: continue
        X,Z=J[len(C)%len(J)]; y=max(suelos(c,X,Z)); fo=-49 if e==15 else -53
        C.append(dict(n=f's{len(C):02}',g=f'P 0 {int(X*1000)} {int(y*1000)} {int(Z*1000)} 0\nP 1 {int(x*1000)} {fo*1000} {int(z*1000)} 0\nA {77+len(C)*31}',t=1500))
    return C
for e in map(int,sys.argv[1].split(',')):
    C=casos(e,NN); lote(f'p1 = 0\np2 = Kid Gohan\nmapa = {e}\ndificultad = {niv}\np1_infinito = si\n',C,f'su_{e}_{niv}',limite=170)
    for k in C:
        try: p,cam=lee(f'su_{e}_{niv}',k['n'])
        except Exception as x: print(k['n'],x); continue
        T=sorted(t for t,l in p if l==1); t0=None
        for t in T:
            q=p[t,1]['pos']; j=p[t,0]['pos']
            if t>5 and (q[1]>-5 or math.dist(q,j)<12): t0=t; break
        print(e,k['n'],'desde',[round(x) for x in p[T[0],1]['pos']],'llega s','%.1f'%(t0/30) if t0 else 'NO en %d s'%(T[-1]/30),'fin',[round(x) for x in p[T[-1],1]['pos']],'jug',[round(x) for x in p[T[-1],0]['pos']])
