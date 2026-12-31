#!/usr/bin/env python3
"""Cuánta pantalla cubren los efectos de un archivo (BT3C), sin compilar: simula los emisores de una fase y suma los píxeles de sus cuadros.

    python3 medir_relleno.py <archivo> <cabecera: 1 carga, 4 técnicas> <fase> <metros a la cámara>

Es una estimación para comparar la versión fiel con la ligera y ver qué emisor pesa: tipos 5, 9, 10, 14 y 16, con sus valores de la última
clave, sin contar lo que tapa el escenario, y la cámara fija delante. No sustituye a «Medir GE» en la PSP. Escrito por Claude, 29-12-2026.
"""
import struct
u16=lambda b,o:struct.unpack_from("<H",b,o)[0]
i16=lambda b,o:struct.unpack_from("<h",b,o)[0]
u32=lambda b,o:struct.unpack_from("<I",b,o)[0]
f=lambda b,o:struct.unpack_from("<f",b,o)[0] if o+4<=len(b) else 0.0
def entradas(b):
    n=u32(b,8); out=[(b"",0)]
    for i in range(1,n):
        o,l,t,_=struct.unpack_from("<IIII",b,16+i*16); out.append((b[o:o+l],t))
    return out
def emisores(b,cab):
    E=entradas(b); h=E[cab][0]; ng=h[4]; nxt=cab+1; np_=0
    for g in range(ng):
        k,n,nr=h[0x40+g*32:0x43+g*32]; uno=k in(2,14)
        for e in range(n):
            p=h[0x40+ng*32+(np_+e)*0x40:][:0x40]; a=nxt+nr+e*(1 if uno else 2)
            if k and a<len(E): yield k,e,p,E[a][0],(b"" if uno or a+1>=len(E) else E[a+1][0])
            elif not k: yield k,e,p,b"",b""
        nxt+=(nr+n*(1 if uno else 2)) if k else 0; np_+=n
import struct,sys,math,random
PI=math.pi
ANCHO,ALTO=480,272; FOCO=260.0  # px por m a 1 m (aura_media::fina)
def recorta(poly):
    for eje,lim,s in((0,0,1),(0,ANCHO,-1),(1,0,1),(1,ALTO,-1)):
        out=[]
        for i in range(len(poly)):
            a,b=poly[i],poly[(i+1)%len(poly)]; da=(a[eje]-lim)*s; db=(b[eje]-lim)*s
            if da>=0: out.append(a)
            if (da>=0)!=(db>=0):
                t=da/(da-db); out.append((a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t))
        poly=out
        if len(poly)<3: return 0.0
    return abs(sum(poly[i][0]*poly[(i+1)%len(poly)][1]-poly[(i+1)%len(poly)][0]*poly[i][1] for i in range(len(poly))))/2
class Cam:
    """camara a dist m del emisor, mirando a el desde +z; dx,dy: donde queda el emisor en pantalla"""
    def __init__(s,dist,dx=0,dy=0): s.d,s.cx,s.cy=dist*10,240+dx,136+dy
    def area(s,q):
        p=[]
        for x,y,z in q:
            w=s.d-z
            if w<2: return 0.0
            p.append((s.cx+x*FOCO/w,s.cy+y*FOCO/w))
        return recorta([p[0],p[1],p[3],p[2]])
def pasadas(a): return (1 if a>=1 else 0)+(1 if a>=129 else 0)
def lerp3(v,k2):  # valor por etapas 0..2
    return v
def rot(v,rx,ry,rz):
    x,y,z=v
    y,z=y*math.cos(rx)-z*math.sin(rx),y*math.sin(rx)+z*math.cos(rx)
    x,z=x*math.cos(ry)+z*math.sin(ry),-x*math.sin(ry)+z*math.cos(ry)
    return [x*math.cos(rz)-y*math.sin(rz),x*math.sin(rz)+y*math.cos(rz),z]
def norm(v):
    l=math.sqrt(sum(a*a for a in v)); return [a/l for a in v] if l>1e-9 else [0,0,0]
def cruz(a,b): return [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]
def al_dir(v,d):  # gira +z a d
    x=norm(cruz([0,0,1] if abs(d[2])<.99 else [0,1,0],d)); y=cruz(d,x)
    return [v[0]*x[i]+v[1]*y[i]+v[2]*d[i] for i in range(3)]
def escala_em(p,t):
    s0,s1,s2,dur,sp,paso=[f(p,o) for o in(0x1c,0x20,0x24,0x28,0x2c,0x30)]
    if dur>0:
        T=dur*30; a=T*sp
        if t<a: return max(0,s0+(s1-s0)*t/a)
        if t<T: return max(0,s1+(s2-s1)*(t-a)/(T-a))
        return s2
    s=s0+paso*t
    if s2!=0: s=min(s,s2) if paso>0 else (max(s,s2) if paso<0 else s)
    return max(s,0) 
def emisor(k,p,d,d2,cam,direc,pasos,az,E=None):
    """lista por paso de (pixeles, cuadros)"""
    R=az.random; rate=f(p,0x18); vida_em=rate*30 if rate>0 else 1e9; ret=p[5]
    off=[c*f(p,0x10) for c in direc]; res=[]; vivas=[]; tmr=0; ang=[0,0,0]; edad=0
    for t in range(pasos):
        px=0.0;n=0; S=escala_em(p,t)
        if t<ret: res.append((0,0)); continue
        if k==5:
            K=2
            w=lambda o,i:f(d,o+K*12+i*4)
            if edad<vida_em:
                while tmr<=0:
                    c=i16(d,0x1c+4)+max(0,i16(d,0x22+4))*R()
                    for _ in range(int(c)):
                        if len(vivas)>=500: break
                        q={}; q['L']=max(1e-3,(f(d,0x34+8)+f(d,0x40+8)*R())*30); q['a']=0
                        q['w']=[w(0xa0,i)+w(0xc4,i)*R() for i in range(3)]; q['h']=[w(0xe8,i)+w(0x10c,i)*R() for i in range(3)]
                        q['v']=[w(0x58,i)+w(0x7c,i)*R() for i in range(3)]
                        ca,cb=f(d,0x1cc+8)*PI,f(d,0x1d8+8)*PI; a=(ca-cb)*R()+cb; r=R()*2*PI if (f(d,0x1e4+8) or f(d,0x1f0+8)) else 0
                        ax=[math.sin(a)*math.cos(r),math.sin(a)*math.sin(r),math.cos(a)]
                        q['ax']=al_dir(ax,direc)
                        rr=((f(d,0x190+8)+f(d,0x19c+8)*R())*R()+f(d,0x1a8+8)+f(d,0x1b4+8)*R())*S
                        th=R()*2*PI; q['o']=[rr*math.cos(th),0,rr*math.sin(th)] if d[8]<=1 else (al_dir([rr*math.cos(th),rr*math.sin(th),0],direc) if d[8]==2 else [0,0,0])
                        q['t']=[c*(f(d,0x1fc+8)+f(d,0x208+8)*R())*S for c in q['ax']]
                        q['c']=[f(d2,0x20+12)+f(d2,0x50+12)*R(),f(d2,0x80+12)+f(d2,0xb0+12)*R()]
                        vivas.append(q)
                    iv=f(d,0x28+8)*30; tmr+=iv
                    if iv<=0: break
                tmr-=1
            sp=f(d,0x4c+8); fi,fo=f(d,0x220+8)*30,f(d,0x22c+8)*30
            for q in vivas:
                u=q['a']/q['L']; i,kk=(0,u/sp) if sp>0 and u<sp else (1,(u-sp)/(1-sp) if sp<1 else 1)
                g=lambda v:v[i]+(v[i+1]-v[i])*min(kk,1)
                W,H,V=g(q['w'])*S,g(q['h'])*S,g(q['v'])*S
                q['t']=[a+b*V for a,b in zip(q['t'],q['ax'])]
                pos=[off[j]+q['o'][j]+q['t'][j] for j in range(3)]
                al=q['c'][0]+(q['c'][1]-q['c'][0])*u
                if fi>1e-3 and q['a']<fi: al*=q['a']/fi
                if fo>1e-3 and q['a']>q['L']-fo: al*=max(0,(q['L']-q['a'])/fo)
                q['a']+=1
                if d[5]==0:
                    lado=[c*W for c in norm(cruz(q['ax'],[pos[0],pos[1],pos[2]-cam.d]))]; lar=[c*H for c in q['ax']]
                    a0=[x+y for x,y in zip(pos,lado)];b0=[x-y for x,y in zip(pos,lado)]
                    c0=[x+y for x,y in zip(a0,lar)];d0=[x+y for x,y in zip(b0,lar)]
                    if d[7]: a0=[x-y for x,y in zip(a0,lar)];b0=[x-y for x,y in zip(b0,lar)]
                    Q=[a0,b0,c0,d0]
                else:
                    hw=H if d[5]==1 else W; Q=[[pos[0]+sx*hw,pos[1]+sy*H,pos[2]] for sx,sy in((-1,-1),(1,-1),(-1,1),(1,1))]
                m=pasadas(al) if d[10] in(1,2) else(1 if al>=1 else 0)
                if m: px+=m*cam.area(Q); n+=m
            vivas=[q for q in vivas if q['a']<q['L']]
        elif k==9:
            C=lambda o,j=0,s=12:f(d,o+2*s+j*4)
            iv=max(1,d[0x23a]); cnt=d[0x23d]
            if edad<vida_em and edad%iv==0:
                for _ in range(cnt):
                    q={'L':(C(0x1ec,0,4)+C(0x1f8,0,4)*R())*30,'a':0}
                    if q['L']<=0: continue
                    q['s']=f(d,0x224)+f(d,0x228)*R(); q['m']=[C(0,j)+C(0x24,j)*R() for j in range(3)]
                    q['r']=[(C(0x90,j)+C(0xb4,j)*R())*2*PI for j in range(3)]; q['rv']=[(C(0x120,j)+C(0x144,j)*R())*PI for j in range(3)]
                    q['p']=[C(0x1a4,0,4)+C(0x1b0,0,4)*R(),C(0x1bc,0,4)+C(0x1c8,0,4)*R(),C(0x1d4,0,4)+C(0x1e0,0,4)*R()]
                    q['c']=f(d2,0x20+12)+f(d2,0x50+12)*R(); vivas.append(q)
            for q in vivas:
                u=min(1,q['a']/q['L']); m=q['m'][0]+(q['m'][1]-q['m'][0])*u*2 if u<.5 else q['m'][1]+(q['m'][2]-q['m'][1])*(u*2-1)
                hs=max(0,q['s']*m)*S; q['r']=[a+b for a,b in zip(q['r'],q['rv'])]
                fi,fo=f(d,0x218),f(d,0x21c); al=q['c']*(u/fi if fi>0 and u<fi else 1)*((1-u)/(1-fo) if fo<1 and u>fo else 1); q['a']+=1
                Q=[]
                for sx,sy in((-1,-1),(1,-1),(-1,1),(1,1)):
                    v=rot([sx*hs,sy*hs,0],*q['r']); v=[v[j]+q['p'][j]*S for j in range(3)]; v=al_dir(v,direc); Q.append([v[j]+off[j] for j in range(3)])
                m=pasadas(al) if d[0x23e]%2 else 1
                if hs>0 and al>=1: px+=m*cam.area(Q);n+=m
            vivas=[q for q in vivas if q['a']<q['L']]
        elif k==10:
            c=int(f(d,0x1cc)); L=f(d,0x12c+8)*30
            lim=(int(c*f(d,0x1fc)),int(c*f(d,0x200)))
            for i in range(c+1):
                if i<lim[0] or i>lim[1] or c==0: continue
                for j in range(c):
                    ya,pi_=2*PI*i/c,2*PI*j/c; b=[math.sin(pi_)*math.cos(ya),math.cos(pi_)*math.cos(ya),math.sin(ya)]
                    u=(t%max(1,L))/max(1,L); sz=[f(d,24+4*q)+f(d,0x24+24+4*q)/2 for q in range(3)]; mid=f(d,0x1f0) or .5
                    s_=sz[0]+(sz[1]-sz[0])*u/mid if u<mid else sz[1]+(sz[2]-sz[1])*(u-mid)/(1-mid)
                    fi,fo=f(d,0x1e8),f(d,0x1ec); al=f(d2,0x20+12)*(u/fi if fi>0 and u<fi else 1)*((1-u)/(1-fo) if fo<1 and u>fo else 1)
                    dist=(f(d,0xd8+8)+f(d,0xf0+8)+f(d,0xe4+8)/2)*S; e=s_*S*ESC10
                    x=norm(cruz([0,1,0] if abs(b[1])<.99 else [0,0,1],b)); y=cruz(b,x)
                    Q=[[off[q]+b[q]*dist+x[q]*sx*e+y[q]*sy*e for q in range(3)] for sx,sy in((-1,-1),(1,-1),(-1,1),(1,1))]
                    m=pasadas(al)
                    if m: px+=m*cam.area(Q);n+=m
        elif k==16:
            if edad<vida_em:
                w,h=f(d,0x28+8),f(d,0x34+8); pu=max(f(d,0x40+8),f(d,0x4c+8)) if u32(d,0)&4 else 1
                m=pasadas(f(d2,32+12)) if d[4] in(1,2) else 1
                if d[5]==1: W,H=w*S*pu,h*S*pu/2
                else: W,H=w*S*pu/16,h*S*pu/16
                px+=m*cam.area([[off[0]+sx*W,off[1]+sy*H,off[2]] for sx,sy in((-1,-1),(1,-1),(-1,1),(1,1))]);n+=m
        elif k==14:
            for (esc,al,ot,sub) in animado(d,t-ret):
                m=pasadas(al) if ot%2 else (1 if al>=1 else 0)
                W,H=5*esc[0]*S*(1 if not sub else 1),5*esc[1]*S
                if m: px+=m*cam.area([[off[0]+sx*W,off[1]+sy*H,off[2]] for sx,sy in((-1,-1),(1,-1),(-1,1),(1,1))]);n+=m
        edad+=1; res.append((px/(ANCHO*ALTO),n))
    return res
ESC10=0.5
def animado(d,t):
    out=[]; n=d[4]; k=u32(d,8)
    for l in range(n):
        o=0x20+l*0x20; kc=d[o+4]; fl=u32(d,o+0x10); fr=2*d[o+3]*(t+1); last=i16(d,o+8)-1
        kf=lambda i:struct.unpack_from("<i",d,k+i*0x40+0x34)[0]
        if fl&1:
            ls,le=kf(d[o+6]),kf(d[o+5])
            if fr>=le: fr=ls+(fr-ls)%max(1,le-ls) if d[o+7]==255 else le
        else: fr=min(fr,last)
        for i in range(kc-1):
            if kf(i)<=fr<=kf(i+1):
                u=(fr-kf(i))/max(1,kf(i+1)-kf(i)); a,b=k+i*0x40,k+(i+1)*0x40
                e=[f(d,a+0x20+4*j)+(f(d,b+0x20+4*j)-f(d,a+0x20+4*j))*u for j in range(2)]
                out.append((e,d[a+0x33]+(d[b+0x33]-d[a+0x33])*u,d[o+2],fl&8)); break
        k+=kc*0x40
    return out
def medir(b,cab,fase,cam,direc=(0,-1,0),pasos=60,fases=None,ver=True):
    tot=[[0,0] for _ in range(pasos)]; filas=[]
    for(k,i,p,d,d2)in emisores(b,cab):
        if p[8] not in(fases or[fase]): continue
        if k not in(5,9,10,14,16): continue
        r=emisor(k,p,d,d2,cam,list(direc),pasos,random.Random(7))
        for t,(a,n) in enumerate(r): tot[t][0]+=a;tot[t][1]+=n
        m=pasos//3; filas.append((k,i,sum(x[0] for x in r[m:])/(pasos-m),max(x[0] for x in r),sum(x[1] for x in r[m:])/(pasos-m)))
    m=pasos//3
    if ver:
        for x in filas: print("   tipo%-2d #%-2d  media %6.2f pant  pico %6.2f  cuadros %5.0f"%x)
        print("   TOTAL media %.2f pantallas, pico %.2f, cuadros %.0f"%(sum(x[0] for x in tot[m:])/(pasos-m),max(x[0] for x in tot),sum(x[1] for x in tot[m:])/(pasos-m)))
    return tot


if __name__ == "__main__":
    if len(sys.argv) != 5:
        sys.exit(__doc__)
    medir(open(sys.argv[1], "rb").read(), int(sys.argv[2]), int(sys.argv[3]), Cam(float(sys.argv[4])))
