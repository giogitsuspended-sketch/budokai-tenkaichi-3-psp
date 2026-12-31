import sys,time; sys.path.insert(0,__import__("os").path.dirname(__import__("os").path.abspath(__file__))); sys.dont_write_bytecode=True
from bl_base import *
from bisect import bisect_right
from mathutils.bvhtree import BVHTree
from mathutils import Vector as V3
EJE=np.array([0.,0.,-25.55]); LADO=256; SS=3; INCL=math.tan(math.radians(14))
d=np.load(O+"alta.npz"); cat=lambda k:np.concatenate([d[k+str(i)] for i in (0,1,2,3,10,11,12,13)]); HO=np.concatenate([np.full(len(d["p%d"%i]),i) for i in (0,1,2,3,10,11,12,13)])
HP,HU,HC,HT,HG=cat("p").astype(float)-EJE,cat("uv"),cat("c").astype(float),cat("t"),cat("g"); HC[...,:3]/=128.; HC[...,3]/=255.
def monta(sel):
    f=np.nonzero(sel)[0]; return BVHTree.FromPolygons(HP[f].reshape(-1,3).tolist(),np.arange(len(f)*3).reshape(-1,3).tolist()),f
ENTERO,ROTO=monta(HO<10),monta(HO>=10)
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
# ---- parches: rejilla de puntos P[j][i] con u,v en 0..1; el atlas los pinta con interpolación bilineal de sus celdas
R=[]
def parche(nom,G,us,vs,w,h,sal,hondo,nor=None): R.append(dict(n=nom,G=np.array(G,float),u=np.array(us,float),v=np.array(vs,float),w=w,h=h,sal=sal,hondo=hondo,nor=nor,luz=True,incl=0.,de=None))
def giro(nom,perfil,n,w,h,sal,hondo,fase=0.,cuarto=True):
    l=np.concatenate([[0],np.cumsum([math.hypot(p[0]-q[0],p[1]-q[1]) for p,q in zip(perfil,perfil[1:])])]); k=4 if cuarto else 1
    for c in range(k):   # el primero (de espaldas) es el que se pinta
        a=fase+math.pi*.75+c*math.pi/2+np.arange(n//k+1)*2*math.pi/n; parche(nom+(str(c) if cuarto else ""),[[(math.sin(x)*r,y,math.cos(x)*r) for x in a] for r,y in perfil],np.arange(n//k+1)/(n//k),l/l[-1],w,h,sal,hondo)
        if c: IG[nom+str(c)]=nom+"0"
IG={}
N=16
# el muro no se repite: la vuelta empieza por detrás, y la mitad de delante (los arcos) se lleva 200 de los 256 texeles
A16=math.pi+np.arange(17)*math.pi/8; MU=np.concatenate([np.arange(4)*7,28+np.arange(8)*25,228+np.arange(5)*7])/256.
parche("muro",[[(math.sin(x)*r,y,math.cos(x)*r) for x in A16] for r,y in ((7.98,5.85),(8.12,0.))],MU,(0,1),256,50,.45,30); R[-1].update(luz=False,incl=INCL)
giro("cupula",[(5.9,9.2),(7.15,8.2),(7.85,7.),(8.15,6.35),(8.0,5.85)],N,126,42,.3,.7)
giro("galeria",[(4.95,12.),(4.95,9.25)],12,80,34,.5,.5,math.pi/12)
giro("campana",[(3.6,14.05),(4.4,13.6),(4.85,12.95),(5.12,12.)],N,84,30,.3,.8)
giro("ventanas",[(3.52,16.15),(3.52,14.05)],12,64,26,.3,30)
for r in R[-4:]: r["incl"]=INCL
giro("cupulita",[(.7,18.4),(1.85,18.1),(2.8,17.5),(3.3,16.9),(3.55,16.15)],12,60,38,.3,.8)
parche("remate",[[(math.sin(x)*r,y,math.cos(x)*r) for x in np.arange(7)*math.pi/3] for r,y in ((.02,19.84),(.62,19.2),(.68,18.8),(.72,18.35))],np.arange(7)/6,(0,.42,.68,1),48,16,.15,.6)
def disco(nom,r,y,w,arr):
    k=r; parche(nom,[[(-k,y,-k),(k,y,-k)],[(-k,y,k),(k,y,k)]],(0,1),(0,1),w,w,.8,.8,(0,1,0) if arr else (0,-1,0)); R[-1]["disco"]=r
disco("suelo",5.9,9.2,48,True); disco("techo",5.1,12.,24,False)
# lo de dentro, que solo se ve con algo roto: el tambor (abajo se queda siempre; arriba cae con el cuerpo), su tapa, el suelo y la bóveda
oc=np.arange(9)*math.pi/4+math.pi/8
for n_,(y0,y1),h_,de in (("tambor",(3.3,.25),26,"r"),):
    parche(n_,[[(math.sin(x)*3.45,y,math.cos(x)*3.45) for x in oc] for y in (y0,y1)],np.arange(9)/8,(0,1),96,h_,.5,.8); R[-1]["de"]=ROTO if de=="r" else ENTERO
parche("boveda",[[(math.sin(x)*r,y,math.cos(x)*r) for x in oc] for r,y in ((7.3,7.1),(3.45,3.7))],np.arange(9)/8,(0,1),48,12,0,0); R[-1]["liso"]=(.74,.74,.74)
disco("piso",8.1,.3,54,True); R[-1]["de"]=ROTO; disco("tapa",3.45,3.3,24,True); R[-1]["de"]=ROTO
def rot(k): c,s=[(1,0),(0,1),(0,-1)][k]; return lambda p:(p[0]*c+p[2]*s,p[1],-p[0]*s+p[2]*c)   # 0 frente, 1 derecha, 2 izquierda
def pl(nom,k,G,us,vs,w,h,sal,hondo,nor): f=rot(k); parche(nom,[[f(p) for p in fl] for fl in G],us,vs,w,h,sal,hondo,f(nor))
for k in range(3):
    pl("portal%d"%k,k,[[(-2.6,5.5,8.3),(2.6,5.5,8.3)],[(-2.6,0,8.3),(2.6,0,8.3)]],(0,1),(0,1),56,56,.05,30,(0,0,1)); R[-1]["incl"]=INCL
    pl("lado%da"%k,k,[[(2.6,5.5,8.3),(2.6,5.5,6.9)],[(2.6,0,8.3),(2.6,0,6.9)]],(0,1),(0,1),10,30,.2,.4,(1,0,0))
    pl("lado%db"%k,k,[[(-2.6,5.5,6.9),(-2.6,5.5,8.3)],[(-2.6,0,6.9),(-2.6,0,8.3)]],(0,1),(0,1),10,30,.2,.4,(-1,0,0))
    pl("tejadillo%d"%k,k,[[(-2.6,5.5,7.),(2.6,5.5,7.)],[(-2.6,5.5,8.3),(2.6,5.5,8.3)]],(0,1),(0,1),30,8,.3,.3,(0,1,0))
# pórticos: el arco del toldo, su frente, el suelo, las columnas de los lados (planos calados) y las de la punta
AR=[(1.72,3.82),(1.62,4.35),(1.2,4.82),(.6,5.1),(0,5.2),(-.6,5.1),(-1.2,4.82),(-1.62,4.35),(-1.72,3.82)]
la=np.concatenate([[0],np.cumsum([math.hypot(p[0]-q[0],p[1]-q[1]) for p,q in zip(AR,AR[1:])])]); la/=la[-1]
for k in range(3):
    F=(14.15,16.3,16.3)[k]; S=(14.92,17.2,17.2)[k]; ex=F-8.3
    pl("toldo%d"%k,k,[[(x,y,8.3) for x,y in AR],[(x,y,F) for x,y in AR]],la,(0,1),42,52,.3,.5,None or (0,1,0)); R[-1]["nor"]=None
    pl("frente%d"%k,k,[[(-1.72,5.2,F),(1.72,5.2,F)],[(-1.72,3.82,F),(1.72,3.82,F)]],(0,1),(0,1),34,16,.2,.3,(0,0,1)); R[-1]["abanico"]=[rot(k)((x,y,F)) for x,y in AR]
    pl("losa%d"%k,k,[[(-2.05,.2,7.5),(2.05,.2,7.5)],[(-2.05,.2,S),(2.05,.2,S)]],(0,1),(0,1),32,50,.3,.4,(0,1,0))
    pl("borde%da"%k,k,[[(2.05,.2,S),(2.05,.2,7.5)],[(2.05,0,S),(2.05,0,7.5)]],(0,1),(0,1),32,3,.2,.5,(1,0,0))
    pl("borde%db"%k,k,[[(-2.05,.2,7.5),(-2.05,.2,S)],[(-2.05,0,7.5),(-2.05,0,S)]],(0,1),(0,1),32,3,.2,.5,(-1,0,0))
    pl("borde%dc"%k,k,[[(-2.05,.2,S),(2.05,.2,S)],[(-2.05,0,S),(2.05,0,S)]],(0,1),(0,1),16,3,.2,.5,(0,0,1))
    pl("cols%da"%k,k,[[(1.35,3.9,F),(1.35,3.9,8.3)],[(1.35,.2,F),(1.35,.2,8.3)]],(0,1),(0,1),72,30,.45,.45,(1,0,0))
    pl("cols%db"%k,k,[[(-1.35,3.9,8.3),(-1.35,3.9,F)],[(-1.35,.2,8.3),(-1.35,.2,F)]],(0,1),(0,1),72,30,.45,.45,(-1,0,0))
    pl("punta%d"%k,k,[[(-1.6,3.9,F-.35),(1.6,3.9,F-.35)],[(-1.6,.2,F-.35),(1.6,.2,F-.35)]],(0,1),(0,1),30,30,.4,.4,(0,0,1))
# buhardilla
BU=[(1.05,6.2),(1.05,7.65),(.6,8.2),(0,8.42),(-.6,8.2),(-1.05,7.65),(-1.05,6.2)]
pl("buhard",0,[[(-1.05,8.42,8.),(1.05,8.42,8.)],[(-1.05,6.2,8.),(1.05,6.2,8.)]],(0,1),(0,1),18,18,.05,5,(0,0,1)); R[-1]["abanico"]=[(x,y,8.) for x,y in BU]
lb=np.concatenate([[0],np.cumsum([math.hypot(p[0]-q[0],p[1]-q[1]) for p,q in zip(BU,BU[1:])])]); lb/=lb[-1]
parche("buhtecho",[[(x,y,6.) for x,y in BU],[(x,y,8.) for x,y in BU]],lb,(0,1),40,10,.15,.4)
# lo repetido (pórticos izquierdo y derecho) comparte texeles
for a,b in {"toldo0":"toldo1","toldo2":"toldo1","losa0":"losa1","losa2":"losa1","frente0":"frente1","frente2":"frente1","punta0":"punta1","punta2":"punta1","portal1":"portal0","portal2":"portal0"}.items(): IG[a]=b
for k in range(3):
    for x in "ab": IG["borde%d%s"%(k,x)]="borde1a"; IG["cols%d%s"%(k,x)]="cols1a"; IG["lado%d%s"%(k,x)]="lado1a"
    IG["borde%dc"%k]="borde1c"; IG["tejadillo%d"%k]="tejadillo0"
for x in ("borde1a","cols1a","lado1a","borde1c","tejadillo0"): del IG[x]
nom={r["n"]:r for r in R}; prop=[r for r in R if r["n"] not in IG]
# ---- colocar: estantes, por alto; las bandas de 256 dan la vuelta y no llevan borde
yb=0; x=xs=0
for r in sorted(prop,key=lambda r:(-(r["w"]==LADO),-r["h"])):
    b=0 if r["w"]==LADO else 1; w,h=r["w"]+2*b,r["h"]+2
    if x+w>LADO: yb+=xs; x=xs=0
    r["x"],r["y"]=x+b,yb+1; x+=w; xs=max(xs,h)
print("alto usado",yb+xs,"parches",len(prop)); assert yb+xs<=LADO
t0=time.time(); at=np.zeros((LADO,LADO,4),np.float32); lleno=np.zeros((LADO,LADO),bool)
def cruz(a,b):   # np.cross without its overhead: this runs a million times
    a0,a1,a2=a.tolist(); b0,b1,b2=b.tolist(); return np.array([a1*b2-a2*b1,a2*b0-a0*b2,a0*b1-a1*b0])
def punto(r,s,t):
    G=r["G"]; u,v=r.get("uv_") or r.setdefault("uv_",(r["u"].tolist(),r["v"].tolist())); s,t=float(s),float(t); i=min(max(bisect_right(u,s)-1,0),len(u)-2); j=min(max(bisect_right(v,t)-1,0),len(v)-2)
    a=(s-u[i])/(u[i+1]-u[i]); b=(t-v[j])/(v[j+1]-v[j]); A,B_,C,D=G[j,i],G[j,i+1],G[j+1,i],G[j+1,i+1]
    p=(A*(1-a)+B_*a)*(1-b)+(C*(1-a)+D*a)*b
    if r["nor"] is not None: return p,np.array(r["nor"],float)
    n=cruz((B_-A)*(1-b)+(D-C)*b,(C-A)*(1-a)+(D-B_)*a); n/=math.sqrt(n.dot(n))+1e-12; ref=p-np.array([0,p[1]-3 if "toldo" in r["n"] or "buh" in r["n"] else p[1]-.001,p[2] if ("toldo" in r["n"] or "buh" in r["n"]) else 0])
    if "toldo" in r["n"]: ref=np.array([0,1,0])+0*p; ref=p-(r["G"][0].mean(0)*(1-t)+r["G"][-1].mean(0)*t-np.array([0,1.,0]))
    return p,(n if n@ref>0 else -n)
# the pieces don't depend on each other: hornear_templo.py runs several of these at once, each with its share, and this one puts them together
PARTE,PARTES=(int(x) for x in os.environ.get("BT3_PARTE","0/1").split("/"))
reparto=[0]*PARTES; mias=[]
for r in sorted(prop,key=lambda r:-r["w"]*r["h"]):
    k=reparto.index(min(reparto)); reparto[k]+=r["w"]*r["h"]
    if k==PARTE: mias.append(r)
for r in mias:
    b=0 if r["w"]==LADO else 1
    for Y in range(-1,r["h"]+1):
        for X in range(-b,r["w"]+b):
            if "liso" in r: at[r["y"]+Y,r["x"]+X]=(*r["liso"],1); lleno[r["y"]+Y,r["x"]+X]=True; continue
            s=[]
            for q in range(SS*SS):
                p,n=punto(r,(X+(q%SS+.5)/SS)/r["w"],(Y+(q//SS+.5)/SS)/r["h"]); s.append(rayo(p,n,r["sal"],r["hondo"],r["incl"],r["de"]))
            ok=[c for c in s if c is not None]; yy,xx=r["y"]+Y,r["x"]+X
            if ok: at[yy,xx,:3]=np.mean([np.clip(c[0]*(c[1] if not r['luz'] or c[2]>.9 else 1),0,1) for c in ok],0); at[yy,xx,3]=len(ok)/len(s)
            lleno[yy,xx]=True
print("horneado %.0f s"%(time.time()-t0))
if PARTE:
    np.savez(O+"parte%d.npz"%PARTE,at=at,lleno=lleno); sys.exit(0)
for k in range(1,PARTES):
    while not os.path.exists(O+"parte%d.listo"%k):
        if os.path.exists(O+"parte%d.mal"%k): raise SystemExit("one part of the temple could not be baked")
        time.sleep(.2)
    q=np.load(O+"parte%d.npz"%k); at[q["lleno"]]=q["at"][q["lleno"]]; lleno|=q["lleno"]; q.close()
np.save(O+"atlas.npy",at)
# ---- malla
vs=[]; SEG=[]
# 1..4: objeto 0..3; 5: se queda siempre; 6: se queda, y se ve con algo roto; 7: del cuerpo (objeto 0), se ve con algo roto
def segmento(r,t):
    n=r["n"]; k=n.rstrip("abc")[-1]
    if n in ("tambor","piso","tapa"): return 6
    if n in ("tamboralto","boveda"): return 7
    if n.startswith(("losa","borde")): return 5
    if n.startswith("buh"): return 2
    if n.startswith(("portal","lado","tejadillo")): return {"0":2,"1":1,"2":3}[k]
    if n.startswith(("toldo","frente","cols","punta")): return {"0":2,"1":4,"2":3}[k]
    return 1
def dueno(r,s_,t_):
    """Objeto al que pertenece la superficie en (s, t) de un giro; en el hueco de un arco, el de encima."""
    t_=min(max(t_,.02),.98)
    for tt in (t_,.3,.2):
        p,_=punto(r,s_,tt); m=np.array([p[0],0,p[2]]); m/=np.linalg.norm(m); q=rayo(p,m,1.2,.6,0.,None,True)
        if q is not None: return q
        if r["n"]!="muro": break
    return 0
def corta(r,t,ob):
    """Parte el triángulo t = [(s, t)] en (dentro, fuera) del objeto ob, por el punto de cada lado donde cambia de dueño."""
    d=[dueno(r,*x)==ob for x in t]
    if all(d): return [t],[]
    if not any(d): return [],[t]
    k=[i for i in range(3) if d[i]!=d[(i+1)%3] and d[i]!=d[(i+2)%3]][0]; a,b,c=t[k],t[(k+1)%3],t[(k+2)%3]
    def cruce(p,q):   # siempre en el mismo sentido: el vecino saca el mismo punto
        g=p>q
        if g: p,q=q,p
        dp=dueno(r,*p)==ob; x,y=0.,1.
        for _ in range(7):
            m=(x+y)/2
            if (dueno(r,p[0]+(q[0]-p[0])*m,p[1]+(q[1]-p[1])*m)==ob)==dp: x=m
            else: y=m
        return (p[0]+(q[0]-p[0])*x,p[1]+(q[1]-p[1])*x)
    u,w=cruce(a,b),cruce(a,c); solo=[[a,u,w]]; otros=[[u,b,c],[u,c,w]]
    return (solo,otros) if d[k] else (otros,solo)
def luces(r,L):
    """Luz media alrededor de cada vértice (s,t)."""
    if not r["luz"] or "liso" in r: return {x:np.ones(3) for x in L}
    def en(S):
        o=[]
        for s,t in S:
            if 0<=s<=1 and 0<=t<=1:
                h=rayo(*punto(r,s,t),r["sal"],min(r["hondo"],.9),0.,r["de"])
                if h: o.append(h[1])
        return o
    g=[(a,b) for a in np.linspace(.04,.96,14) for b in np.linspace(.06,.94,7)]; todo=en(g); med=np.mean(todo,0) if todo else np.ones(3); du=.3/(len(r["u"])-1)/(1 if len(r["u"])>2 else .75); f={}
    for x in L:
        o=en([(x[0]+a*du,x[1]+b*.18) for a in (-1,-.5,0,.5,1) for b in (-1,-.5,0,.5,1)]); f[x]=np.mean(o,0) if len(o)>2 else med
    return f
def tri(*t): vs.extend(t); SEG.append(segmento(RA,t))
for r in R:
    RA=r; q=nom[IG.get(r["n"],r["n"])]; U=lambda s:(q["x"]+s*q["w"])/LADO; W=lambda t:(q["y"]+t*q["h"])/LADO; G,u,v=r["G"],r["u"],r["v"]
    esp=r["n"] in ("cols1b","cols2b","cols0b","borde0b","borde1b","borde2b")   # el lado contrario, en espejo
    pu=lambda s:U(1-s) if esp else U(s)
    Lz=luces(r,[(float(a),float(b)) for a in r["u"] for b in r["v"]]); LM=np.mean(list(Lz.values()),0)
    if "disco" in r:
        L=[(math.sin(a)*r["disco"],r["G"][0,0,1],math.cos(a)*r["disco"]) for a in np.arange(16)*math.pi/8]; k=r["disco"]
        f=lambda p:(p,(U((p[0]/k+1)/2),W((p[2]/k+1)/2)),LM)
        for i in range(1,len(L)-1): tri(f(L[0]),f(L[i]),f(L[i+1]))
        continue
    if "abanico" in r:
        L=r["abanico"]; A0,Bx,Cy=G[0,0],G[0,1]-G[0,0],G[1,0]-G[0,0]
        f=lambda p:(p,(U((np.array(p)-A0)@Bx/(Bx@Bx)),W((np.array(p)-A0)@Cy/(Cy@Cy))),LM)
        for i in range(1,len(L)-1): tri(f(L[0]),f(L[i]),f(L[i+1]))
        continue
    if r["n"]=="muro" or (r["n"].startswith("cupula") and not r["n"].startswith("cupulita")):
        def fin(x):
            i=int(np.clip(np.searchsorted(u,x[0]+1e-9,"right")-1,0,len(u)-2)); j=int(np.clip(np.searchsorted(v,x[1]+1e-9,"right")-1,0,len(v)-2)); a=(x[0]-u[i])/(u[i+1]-u[i]); b=(x[1]-v[j])/(v[j+1]-v[j])
            l=[Lz[(float(u[i+q]),float(v[j+w]))] for w in (0,1) for q in (0,1)]; return tuple(punto(r,*x)[0]),(pu(x[0]),W(x[1])),(l[0]*(1-a)+l[1]*a)*(1-b)+(l[2]*(1-a)+l[3]*a)*b
        for j in range(len(v)-1):
            for i in range(len(u)-1):
                a,b,c,e=[(float(u[ii]),float(v[jj])) for jj,ii in ((j,i),(j,i+1),(j+1,i),(j+1,i+1))]; resto=[[a,b,c],[c,b,e]]
                for ob in (1,2):
                    fuera=[]
                    for t in resto:
                        den,fu=corta(r,t,ob); fuera+=fu
                        for x in den: vs.extend(fin(q) for q in x); SEG.append(ob+1)
                    resto=fuera
                for x in resto: vs.extend(fin(q) for q in x); SEG.append(1)
        continue
    for j in range(len(v)-1):
        for i in range(len(u)-1):
            a,b,c,e=[(tuple(G[jj,ii]),(pu(u[ii]),W(v[jj])),Lz[(float(u[ii]),float(v[jj]))]) for jj,ii in ((j,i),(j,i+1),(j+1,i),(j+1,i+1))]
            for t in ((a,b,c),(c,b,e)):
                if np.linalg.norm(np.cross(np.subtract(t[1][0],t[0][0]),np.subtract(t[2][0],t[0][0])))>.02: tri(*t)
P=np.array([x[0] for x in vs]); T=np.array([x[1] for x in vs]); C=np.array([x[2] for x in vs]); print("luz",C.min(0).round(2),C.max(0).round(2)); SEG=np.array(SEG); print('por segmento',{int(k):int((SEG==k).sum()) for k in np.unique(SEG)}); np.savez(O+"baja.npz",p=P,uv=T,c=C,s=SEG); print("triangulos",len(P)//3)
