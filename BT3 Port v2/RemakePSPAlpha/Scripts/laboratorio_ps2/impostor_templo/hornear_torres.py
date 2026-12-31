import sys,time; sys.path.insert(0,__import__("os").path.dirname(__import__("os").path.abspath(__file__))); sys.dont_write_bytecode=True
from bl_base2 import *
from bisect import bisect_right
from mathutils.bvhtree import BVHTree
from mathutils import Vector as V3
ANCHO,ALTO,SS=256,128,3; INCL=0.
D=np.load(O+"alta.npz"); EJES={4:(-14.144,-45.426),5:(14.42,-45.43),6:(-26.312,-14.925),7:(-26.31,-34.04),8:(26.39,-34.04),9:(26.39,-14.92)}
HT=np.concatenate([D[k] for k in D.files if k[0]=="t"])
def objeto(ob):
    """Deja el objeto ob (entero y roto) como el edificio contra el que se lanzan los rayos, con su eje en el origen."""
    global HP,HU,HC,HT,HG,HO,ENTERO,ROTO
    c=lambda k:np.concatenate([D[k+str(i)] for i in (ob,ob+100)]); HP=c("p").astype(float)-np.array([EJES[ob][0],0,EJES[ob][1]]); HU,HC,HT,HG=c("uv"),c("c").astype(float),c("t"),c("g"); HC[...,:3]/=128.; HC[...,3]/=255.
    HO=np.concatenate([np.full(len(D["p%d"%i]),i) for i in (ob,ob+100)])
    def monta(sel):
        f=np.nonzero(sel)[0]; return BVHTree.FromPolygons(HP[f].reshape(-1,3).tolist(),np.arange(len(f)*3).reshape(-1,3).tolist()),f
    ENTERO,ROTO=monta(HO<100),monta(HO>=100)
TX={}
for e in sorted(set(HT.tolist())):
    n=[k for k in range(6) if os.path.exists(O+"t%02d_%d.png"%(e,k))]
    im=None
    for k in n:
        q=bpy.data.images.load(O+"t%02d_%d.png"%(e,k)); q.colorspace_settings.name="Non-Color"; q.alpha_mode="CHANNEL_PACKED"; w,h=q.size
        if max(w,h)<=64 or k==n[-1]: im=np.array(q.pixels[:],np.float32).reshape(h,w,4)[::-1]; break
    TX[e]=im
print("mipmaps usados",sorted({t.shape[1::-1] for t in TX.values()}))
def muestra(e,u,v):
    t=TX[e]; h,w=t.shape[:2]; x,y=u*w-.5,v*h-.5; x0,y0=math.floor(x),math.floor(y); fx,fy=x-x0,y-y0
    return (t[y0%h,x0%w]*(1-fx)+t[y0%h,(x0+1)%w]*fx)*(1-fy)+(t[(y0+1)%h,x0%w]*(1-fx)+t[(y0+1)%h,(x0+1)%w]*fx)*fy
def rayo(p,n,sal,hondo,incl=0.,de=None,quien=False):
    B,IX=de or ENTERO
    o=V3(p+n*sal); di=V3((-n[0],-n[1]-incl,-n[2])).normalized(); queda=sal+hondo; tapa=np.zeros(3); pasa=1.; prof=0.
    for _ in range(12):
        h=B.ray_cast(o,di,queda)
        if h[0] is None: return None
        i=IX[h[2]]; a,b,c=HP[i]; q=np.array(h[0]); v0,v1,v2=b-a,c-a,q-a; d00,d01,d11,d20,d21=v0@v0,v0@v1,v1@v1,v2@v0,v2@v1; de=d00*d11-d01*d01; prof+=h[3]
        if abs(de)>1e-12:
            s=(d11*d20-d01*d21)/de; t=(d00*d21-d01*d20)/de; k=(1-s-t,s,t); uv=k[0]*HU[i,0]+k[1]*HU[i,1]+k[2]*HU[i,2]; m=muestra(HT[i],uv[0],uv[1]); L=k[0]*HC[i,0]+k[1]*HC[i,1]+k[2]*HC[i,2]
            if HG[i]==5: pass   # sombras mezcladas: en el juego casi no se notan
            elif m[3]>.5 and quien: return int(HO[i])
            elif m[3]>.5: return tapa+pasa*m[:3],np.array(L[:3]),prof-sal
        o=h[0]+di*.002; queda-=h[3]+.002
        if queda<=0: return None
    return None
def cruz(a,b):   # np.cross without its overhead: this runs a million times
    a0,a1,a2=a.tolist(); b0,b1,b2=b.tolist(); return np.array([a1*b2-a2*b1,a2*b0-a0*b2,a0*b1-a1*b0])
def punto(r,s,t):
    G=r["G"]; u,v=r.get("uv_") or r.setdefault("uv_",(r["u"].tolist(),r["v"].tolist())); s,t=float(s),float(t); i=min(max(bisect_right(u,s)-1,0),len(u)-2); j=min(max(bisect_right(v,t)-1,0),len(v)-2)
    a=(s-u[i])/(u[i+1]-u[i]); b=(t-v[j])/(v[j+1]-v[j]); A,B_,C,D=G[j,i],G[j,i+1],G[j+1,i],G[j+1,i+1]
    p=(A*(1-a)+B_*a)*(1-b)+(C*(1-a)+D*a)*b
    if r["nor"] is not None: return p,np.array(r["nor"],float)
    n=cruz((B_-A)*(1-b)+(D-C)*b,(C-A)*(1-a)+(D-B_)*a); n/=math.sqrt(n.dot(n))+1e-12; ref=p-np.array([0,p[1]-.001,0])
    if "toldo" in r["n"]: ref=np.array([0,1,0])+0*p; ref=p-(r["G"][0].mean(0)*(1-t)+r["G"][-1].mean(0)*t-np.array([0,1.,0]))
    return p,(n if n@ref>0 else -n)
R=[]
def parche(nom,G,us,vs,w,h,sal,hondo,nor=None,**k): r=dict(n=nom,G=np.array(G,float),u=np.array(us,float),v=np.array(vs,float),w=w,h=h,sal=sal,hondo=hondo,nor=nor,luz=True,incl=0.,de=None,seg=1,igual=None,clase=CL); r.update(k); R.append(r)
def giro(nom,perfil,n,rep,w,h,sal,hondo,fase,**k):
    """Superficie de revolución de n lados que repite la textura rep veces."""
    l=np.concatenate([[0],np.cumsum([math.hypot(p[0]-q[0],p[1]-q[1]) for p,q in zip(perfil,perfil[1:])])]); m=n//rep
    for c in range(rep):
        a=fase+(c*m+np.arange(m+1))*2*math.pi/n; parche(nom+str(c),[[(math.sin(x)*r,y,math.cos(x)*r) for x in a] for y,r in perfil],np.arange(m+1)/m,l/l[-1],w,h,sal,hondo,igual=nom+"0" if c else None,**k)
def disco(nom,r,y,w,n,fase,arr,**k): parche(nom,[[(-r,y,-r),(r,y,-r)],[(-r,y,r),(r,y,r)]],(0,1),(0,1),w,w,.5,.6,(0,1,0) if arr else (0,-1,0),disco=(r,n,fase),**k)
g=math.radians
# ---- cúpula pequeña (objetos 4 y 5)
CL="cupula"; F=g(45)
giro("base",[(3.72,4.6),(2.9,5.4),(1.4,5.9),(0,6.)],12,4,72,34,.25,.6,F)
giro("faja",[(4.8,4.6),(3.72,4.6)],12,4,72,12,.3,14,F)
giro("oro",[(7.2,3.1),(6.1,4.2),(4.8,4.62)],12,4,64,26,.3,.6,F)
giro("gorro",[(11.72,.45),(11.35,2.1),(10.55,2.88),(9.8,3.1)],12,4,60,28,.35,2.5,F)
giro("cols",[(9.83,2.8),(7.2,2.8)],4,4,36,24,.5,.5,0.)
giro("bola",[(12.4,.02),(12.1,.42),(11.68,.52)],6,1,24,8,.15,.4,0.)
disco("suelo",3.1,7.22,36,12,g(15),True); disco("techo",3.05,9.82,14,12,g(15),False)
disco("mosaico",5.75,.36,52,12,g(15),True,de="r",seg=6)
# ---- torre (objetos 6 a 9)
CL="torre"; F=g(18)
giro("palo",[(11.85,.42),(0,.42)],4,1,24,62,.3,.4,g(45),luz=False)
giro("plato",[(13.1,3.1),(12.15,2.3),(11.8,.45)],10,2,64,14,.25,.6,F)
giro("sombrero",[(15.2,.45),(14.85,2.35),(14.3,2.95),(13.8,3.1)],10,2,64,22,.25,.6,F)
giro("pilares",[(13.8,2.8),(13.1,2.8)],4,4,28,8,.5,.5,F)
giro("punta",[(15.78,.02),(15.5,.42),(15.15,.52)],5,1,20,7,.15,.4,0.)
disco("cubierta",3.05,13.1,22,10,F,True); disco("sotabanco",3.05,13.79,14,10,F,False)
nom={r["n"]:r for r in R}; prop=[r for r in R if not r["igual"]]
yb=0; x=xs=0
for r in sorted(prop,key=lambda r:-r["h"]):
    w,h=r["w"]+2,r["h"]+2
    if x+w>ANCHO: yb+=xs; x=xs=0
    r["x"],r["y"]=x+1,yb+1; x+=w; xs=max(xs,h)
print("alto usado",yb+xs,"parches",len(prop)); assert yb+xs<=ALTO
at=np.zeros((ALTO,ANCHO,4),np.float32); t0=time.time()
for clase,ob in (("cupula",4),("torre",6)):
    objeto(ob)
    for r in prop:
        if r["clase"]!=clase: continue
        for Y in range(-1,r["h"]+1):
            for X in range(-1,r["w"]+1):
                s=[]
                for q in range(SS*SS):
                    p,n=punto(r,(X+(q%SS+.5)/SS)/r["w"],(Y+(q//SS+.5)/SS)/r["h"]); s.append(rayo(p,n,r["sal"],r["hondo"],0.,ROTO if r["de"] else None))
                ok=[c for c in s if c is not None]
                if ok: at[r["y"]+Y,r["x"]+X]=(*np.mean([np.clip(c[0]*(c[1] if not r["luz"] or c[2]>.9 else 1),0,1) for c in ok],0),len(ok)/len(s))
print("horneado %.0f s"%(time.time()-t0)); np.save(O+"atlas.npy",at)
# ---- una malla por objeto, con su luz
sal={}
for ob in range(4,10):
    objeto(ob); vs=[]; SEG=[]; clase="cupula" if ob<6 else "torre"
    def en(r,S):
        o=[]
        for s,t in S:
            if (0<=s<=1 or "disco" not in r) and 0<=t<=1:
                h=rayo(*punto(r,s,t),r["sal"],min(r["hondo"],.9),0.,ROTO if r["de"] else None)
                if h: o.append(h[1])
        return o
    def tri(sg,*t): vs.extend(t); SEG.append(sg)
    for r in R:
        if r["clase"]!=clase: continue
        q=nom[r["igual"] or r["n"]]; U=lambda s:(q["x"]+s*q["w"])/ANCHO; W=lambda t:(q["y"]+t*q["h"])/ALTO; G,u,v=r["G"],r["u"],r["v"]
        todo=en(r,[(a,b) for a in np.linspace(.04,.96,12) for b in np.linspace(.06,.94,6)]); med=np.mean(todo,0) if todo and r["luz"] else np.ones(3)
        if "disco" in r:
            k,n,f=r["disco"]; L=[(math.sin(f+i*2*math.pi/n)*k,G[0,0,1],math.cos(f+i*2*math.pi/n)*k) for i in range(n)]; P=lambda p:(p,(U((p[0]/k+1)/2),W((p[2]/k+1)/2)),med)
            for i in range(1,n-1): tri(r["seg"],P(L[0]),P(L[i]),P(L[i+1]))
            continue
        du=.3/(len(u)-1); Lz={}
        for a in u:
            for b in v:
                o=en(r,[(a+x*du,b+y*.12) for x in (-1,-.5,0,.5,1) for y in (-1,-.5,0,.5,1)]) if r["luz"] else []; Lz[(float(a),float(b))]=np.mean(o,0) if len(o)>2 else med
        for j in range(len(v)-1):
            for i in range(len(u)-1):
                a,b,c,e=[(tuple(G[jj,ii]),(U(u[ii]),W(v[jj])),Lz[(float(u[ii]),float(v[jj]))]) for jj,ii in ((j,i),(j,i+1),(j+1,i),(j+1,i+1))]
                for t in ((a,b,c),(c,b,e)):
                    if np.linalg.norm(np.cross(np.subtract(t[1][0],t[0][0]),np.subtract(t[2][0],t[0][0])))>.01: tri(r["seg"],*t)
        if r["n"].startswith("base"):   # lo que queda en pie al romperse: el bajo de la base, con el borde a la altura real de cada esquina
            B,_=ROTO; bajo=len(v)-1
            for i in range(len(u)-1):
                C=[]
                for ii in (i,i+1):
                    p=G[bajo,ii]; m=V3((p[0],0,p[2])).normalized(); y=.5
                    for z in np.arange(.1,2.3,.1):
                        hh=B.ray_cast(m*9+V3((0,z,0)),-m,4.3)
                        if hh[0] is not None: y=max(y,float(z)+.05)
                    y=min(y,1.35); t=1-y/1.4; tv=v[bajo-1]+(v[bajo]-v[bajo-1])*t; q2=G[bajo-1,ii]*(1-t)+p*t; C.append(((tuple(q2),(U(u[ii]),W(tv)),Lz[(float(u[ii]),float(v[bajo]))]),(tuple(p),(U(u[ii]),W(1.)),Lz[(float(u[ii]),float(v[bajo]))])))
                (a,c),(b,e)=C; tri(6,a,b,c); tri(6,c,b,e)
    if clase=="torre":   # el tocón: un cuadrado de suelo
        q=nom["cubierta"]; c=((q["x"]+q["w"]/2)/ANCHO,(q["y"]+q["h"]/2)/ALTO); l=[((x,.03,z),(c[0]+x*4/ANCHO,c[1]+z*4/ALTO),np.ones(3)) for x,z in ((-.55,-.55),(.55,-.55),(-.55,.55),(.55,.55))]; tri(6,l[0],l[1],l[2]); tri(6,l[2],l[1],l[3])
    P=np.array([x[0] for x in vs])+[EJES[ob][0],0,EJES[ob][1]]; SEG=np.array(SEG); print("objeto",ob,"entero",int((SEG==1).sum()),"roto",int((SEG==6).sum()))
    sal.update({"p%d"%ob:P,"uv%d"%ob:np.array([x[1] for x in vs]),"c%d"%ob:np.array([x[2] for x in vs]),"s%d"%ob:SEG})
np.savez(O+"baja.npz",**sal)
