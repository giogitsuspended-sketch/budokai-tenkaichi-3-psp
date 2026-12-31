import struct,sys,os
import numpy as np
H=os.environ['HOME']
class Col:
    def __init__(s,e):
        b=open(f'{H}/e{e:02}_col.bin','rb').read(); s.h=struct.unpack('<5I',b[8:28]); nv,nt=s.h[:2]
        s.radio,s.techo=struct.unpack('<2f',b[40:48])
        cab=64
        s.v=np.frombuffer(b,'<f4',nv*3,cab).reshape(-1,3); T=b[cab+nv*12:cab+nv*12+nt*32]; s.nt=nt
        R=[struct.unpack_from('<4HI5f',T,i*32) for i in range(nt)]
        s.i=np.array([r[:3] for r in R]); s.due=np.array([r[3] for r in R]); s.f=np.array([r[4] for r in R]); s.n=np.array([r[5:8] for r in R]); s.d=np.array([r[8] for r in R])
    def suelo(c,x,z):
        r=[]
        for k in range(c.nt):
            a,b,d=c.v[c.i[k]]
            den=(b[2]-d[2])*(a[0]-d[0])+(d[0]-b[0])*(a[2]-d[2])
            if abs(den)<1e-9: continue
            u=((b[2]-d[2])*(x-d[0])+(d[0]-b[0])*(z-d[2]))/den; v=((d[2]-a[2])*(x-d[0])+(a[0]-d[0])*(z-d[2]))/den
            if u>=-1e-4 and v>=-1e-4 and u+v<=1.0001: r.append((round(float(u*a[1]+v*b[1]+(1-u-v)*d[1]),2),hex(c.f[k]),round(float(c.n[k][1]),2),int(c.due[k])))
        return sorted(r)
    def corta(c,a,b,ex=True):
        """ColSeg_TestTri: el primer corte del segmento a..b (metros, Y arriba)"""
        a=np.array(a,float); b=np.array(b,float); d=a-b; m=None
        for k in range(c.nt):
            if c.f[k]&0x08000000: continue
            v0,v1,v2=c.v[c.i[k]].astype(float); e1=v1-v0;e2=v2-v0;n=np.cross(e1,e2)
            if n@c.n[k]<0: n=-n;e1,e2=e2,e1
            det=d@n
            if det<=0: continue
            w=a-v0; t=w@n
            if t<0 or t>det: continue
            q=np.cross(d,w); u=e2@q
            if u<0 or u>det: continue
            v=-(e1@q)
            if v<0 or u+v>det: continue
            t/=det
            if m is None or t<m[0]: m=(round(float(t),4),k,hex(c.f[k]),[round(float(x),3) for x in c.n[k]],int(c.due[k]))
        return m
def nav(e):
    b=open(f'{H}/e{e:02}_nav.bin','rb').read(); n=struct.unpack_from('<I',b,8)[0]
    return [(struct.unpack_from('<3f',b,16+i*36),struct.unpack_from('<I',b,28+i*36)[0],struct.unpack_from('<8h',b,36+i*36)) for i in range(n)]
def camino(N,p,q):
    P=np.array([n[0] for n in N]); ok=[not n[1]&1 for n in N]
    def near(x):
        m=-1;dm=1000.
        for i in range(len(N)):
            if not ok[i]: continue
            d=np.linalg.norm(np.array(x)-P[i])
            if dm<d: continue
            dm=d;m=i
        return m
    s,g=near(p),near(q); from collections import deque
    pre={s:None};Q=deque([s])
    while Q:
        n=Q.popleft()
        if n==g: break
        for e in N[n][2]:
            if e>=0 and e not in pre: pre[e]=n;Q.append(e)
    r=[];n=g
    while n is not None: r.append(n); n=pre.get(n)
    return r
def _prep(c):
    if hasattr(c,'A'): return
    ok=(c.f&0x08000000)==0; I=c.i[ok]; c.A=c.v[I[:,0]].astype(float); c.E1=c.v[I[:,1]]-c.A; c.E2=c.v[I[:,2]]-c.A; c.K=np.nonzero(ok)[0]
    n=np.cross(c.E1,c.E2); s=(n*c.n[ok]).sum(1)<0; c.E1[s],c.E2[s]=c.E2[s].copy(),c.E1[s].copy(); c.N=np.cross(c.E1,c.E2)
def corta2(c,a,b):
    _prep(c); a=np.array(a,float);b=np.array(b,float); d=a-b; det=c.N@d; w=a-c.A; t=(w*c.N).sum(1); q=np.cross(d,w); u=(c.E2*q).sum(1); v=-(c.E1*q).sum(1)
    m=(det>0)&(t>=0)&(t<=det)&(u>=0)&(v>=0)&(u+v<=det)
    if not m.any(): return None
    j=np.nonzero(m)[0]; k=j[np.argmin(t[j]/det[j])]; return float(t[k]/det[k]),int(c.K[k]),hex(c.f[c.K[k]]),int(c.due[c.K[k]])
def suelo2(c,x,z):
    _prep(c); d=np.array([0.,1000.,0.]); a=np.array([x,500.,z]); det=c.N@d; w=a-c.A; t=(w*c.N).sum(1); q=np.cross(d,w); u=(c.E2*q).sum(1); v=-(c.E1*q).sum(1)
    m=(det>0)&(u>=0)&(v>=0)&(u+v<=det); return sorted(500-1000*float(t[k]/det[k]) for k in np.nonzero(m)[0])
