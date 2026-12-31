import math,random,sys
from lote import *
from col import Col,corta2,suelo2
import numpy as np
base='G 1 100000\nB 1 600000\nK 3 7 16 0 0\nK 4 7 20 0 -100\n'
def casos(esc,n,sem):
    c=Col(esc); r=random.Random(sem); C=[]
    while len(C)<n:
        a=r.uniform(0,2*math.pi); R=r.uniform(0,min(80,c.radio-15)); x,z=R*math.sin(a),R*math.cos(a); b=r.uniform(0,2*math.pi); d=r.uniform(4,25); X,Z=x+d*math.sin(b),z+d*math.cos(b)
        s=[(suelo2(c,u,v) or [None])[-1] for u,v in ((x,z),(X,Z))]
        if None in s or abs(s[0]-s[1])>4 or math.hypot(X,Z)>c.radio-15: continue
        y0=math.degrees(math.atan2(X-x,Z-z)); y1=y0+180
        C.append(dict(n=f'c{len(C):02}',g=base+f'P 0 {int(x*1000)} {int(s[0]*1000)} {int(z*1000)} {int(y0*10)}\nP 1 {int(X*1000)} {int(s[1]*1000)} {int(Z*1000)} {int(y1*10)}',t=330))
    return c,C
def mira(esc,c,C,nom):
    tot=0
    for k in C:
        p,cam=lee(nom,k['n']); ts=sorted(cam); hp=p[0,0]['hp']-p[ts[-1],0]['hp']
        if hp<5000: continue
        tot+=1; m=[]
        for t in ts[::3]:
            if t<30 or (t,0) not in p: continue
            ojo=np.array(cam[t][:3])/1000; j=np.array(p[t,0]['pos'])+[0,1,0]; d=np.linalg.norm(ojo-j)
            esc_=205>t
            if esc_:
                b=np.array(p[t,1]['pos'])+[0,1.2,0]; q=corta2(c,ojo,b) if t>90 else None
                if q: m.append(('tapa a Buu',t,round(float(np.linalg.norm(ojo-b)),1)))
            else:
                q=corta2(c,ojo,j)
                if q: m.append(('tapa jugador',t,round(float(d),1)))
                if d<1.2 or d>8: m.append(('dist',t,round(float(d),1)))
            gy=suelo2(c,ojo[0],ojo[2])
            if gy and ojo[1]<min(gy): m.append(('bajo suelo',t,round(float(ojo[1]),1)))
        if m: print(esc,k['n'],len(m),m[:3],m[-1])
    print('esc',esc,'con escena',tot,'de',len(C))
if __name__=='__main__':
    for e in map(int,sys.argv[2:]):
        c,C=casos(e,int(sys.argv[1]),e+7); lote(f'p1 = 0\np2 = Super Buu\nmapa = {e}\n',C,f'ch3_{e}'); mira(e,c,C,f'ch3_{e}')
