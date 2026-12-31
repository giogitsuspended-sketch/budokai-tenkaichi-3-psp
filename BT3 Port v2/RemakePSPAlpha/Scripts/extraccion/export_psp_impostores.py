#!/usr/bin/env python3
"""Pone los impostores 3D de Kami's Lookout (escenario 5) en e05_obj.bin y e05_mapa_tex2.bin, en lugar de los carteles de los objetos
0 a 9 (no son del juego). Va detrás de export_psp_mapa.py; lo llama exportar_todo.py.

    python3 export_psp_impostores.py <carpeta de assets> <BT3Assets/impostores/templo>

La segunda carpeta trae las mallas y las texturas ya horneadas (baja.npz y atlas.npy; las hacen con Blender los guiones de
Scripts/laboratorio_ps2/impostor_templo). Si falta, o si ya están puestos, no hace nada. Formato: Logic/src/graficos/escenario.rs, DE_LEJOS.
"""
import os, struct, sys
import numpy as np
from PIL import Image

if len(sys.argv) != 3:
    raise SystemExit(__doc__)
A = D = os.path.join(sys.argv[1], ""); O = os.path.join(sys.argv[2], ""); DIST = 45.0
if not all(os.path.exists(O + f) for f in ("baja.npz", "atlas.npy", "torres/baja.npz", "torres/atlas.npy")):
    print("impostores 3D: no están horneados, se quedan los carteles"); sys.exit()
_d = open(A + "e05_obj.bin", "rb").read()
if any(struct.unpack_from("<H", _d, 32 + k * 64 + 24)[0] == 2 for k in range(struct.unpack_from("<I", _d, 8)[0])):
    print("impostores 3D: ya estaban puestos"); sys.exit()
a16=lambda b:b+b"\0"*(-len(b)%16)
def atlas(dir_):
    a=np.load(dir_+"atlas.npy"); cub=a[...,3]; c=a[...,:3].copy(); h=cub>0
    for _ in range(12):
        s=np.zeros_like(c); n=np.zeros(h.shape)
        for q in ((0,1),(0,-1),(1,0),(-1,0)): s+=np.roll(c*h[...,None],q,(0,1)); n+=np.roll(h,q,(0,1))
        k=(~h)&(n>0); c[k]=s[k]/n[k][:,None]; h=h|k
    # la prueba de alfa del juego (>= 254) come medio texel de cada borde: lo calado se marca con poca cobertura
    niv=[(c,cub>=.1)]; cc,al=c,(cub>=.1).astype(float)
    for _ in range(2):
        m=lambda x:x.reshape(x.shape[0]//2,2,x.shape[1]//2,2,-1).mean((1,3)); w=al[...,None]; p=m(w)[...,0]; cc=np.where(p[...,None]>0,m(cc*w)/np.maximum(p,1e-6)[...,None],m(cc)); al=p; niv.append((cc,p>=.25))
    px=np.concatenate([(x*255)[y] for x,y in niv]).clip(0,255)
    q=Image.fromarray(px[None].astype(np.uint8)).quantize(255,Image.Quantize.MEDIANCUT,kmeans=4,dither=Image.Dither.NONE); pal=np.array(q.getpalette()[:765],float).reshape(-1,3)
    def ind(x,y):
        v=(x*255).reshape(-1,3); d=((v**2).sum(1)[:,None]-2*v@pal.T+(pal**2).sum(1)).argmin(1)+1; e=abs(pal[d-1]-v)[y.ravel()].mean(); return np.where(y.ravel(),d,0).astype(np.uint8).reshape(y.shape),e
    PAL=np.zeros((256,4),np.uint8); PAL[1:1+len(pal),:3]=pal+.5; PAL[1:,3]=255; PAL[0,:3]=px.mean(0)
    I=[ind(*x) for x in niv]; print("error de color",[round(x[1],2) for x in I])
    return (a.shape[1],a.shape[0],[x.tobytes() for x,_ in I],PAL.tobytes())
AT={65:atlas(O),66:atlas(O+'torres/')}
t=open(A+"e05_mapa_tex2.bin","rb").read(); n1=struct.unpack_from("<I",open(A+"e05_mapa_tex.bin","rb").read(16),8)[0]; _,ver,n,tb=struct.unpack_from("<4s3I",t,0); assert ver==2 and n<64
E=65; FUERA=(67,68,69,70,71,72,73)   # el sitio de los carteles viejos del edificio
ents=[]
for k in range(n):
    w,h_,b_,f_,c_,p_,l_=struct.unpack_from("<2H2BH2I",t,16+k*16); nm=struct.unpack_from("<I",t,tb+k*32)[0]; of=[p_]+list(struct.unpack_from("<%dI"%nm,t,tb+k*32+4)) if p_ else []
    if n1+k in AT: w_,h2,niv_,pal_=AT[n1+k]; ents.append((w_,h2,8,0,256,niv_,pal_))
    elif n1+k in FUERA: ents.append((w,h_,b_,f_,c_,[],t[l_:l_+64]))
    else: ents.append((w,h_,b_,f_,c_,[t[o:o+(w>>z)*(h_>>z)*b_//8] for z,o in enumerate(of)],t[l_:l_+(4<<b_)] if l_ else b""))
cu=bytearray(); base=16+n*16; ent=b""; mip=b""
for w,h_,b_,f_,c_,L,pl in ents:
    of=[]
    for x in L: of.append(base+len(cu)); cu+=a16(x)
    op=base+len(cu) if pl else 0; cu+=a16(pl); ent+=struct.pack("<2H2BH2I",w,h_,b_,f_,c_,of[0] if of else 0,op); mip+=struct.pack("<8I",max(len(of)-1,0),*(of[1:]+[0]*(8-max(len(of),1))))
nt=base+len(cu)
def pon(f,b):
    if os.path.exists(D+f): os.remove(D+f)
    open(D+f,"wb").write(b)
nt2=b"BT3T"+struct.pack("<3I",2,n,nt)+bytes(ent)+bytes(cu)+bytes(mip); pon("e05_mapa_tex2.bin",nt2)
# ---- la parte nueva, al final
d=open(A+"e05_obj.bin","rb").read(); _,v,np_,nl,no=struct.unpack_from("<4s4I",d,0); z=np.load(O+"baja.npz"); y=dict(np.load(O+"torres/baja.npz"))
for k in range(6,10): y["c%d"%k][np.repeat(y["s%d"%k]==6,3)]*=1.6
def mod(p,uv,c,sg):
    P=p.astype(np.float32); col=np.clip(c*128+.5,0,255).astype(np.uint32); V=np.zeros(len(P),np.dtype([("uv","<f4",2),("c","<u4"),("p","<f4",3)])); V["uv"]=uv; V["p"]=P; V["c"]=col[:,0]|col[:,1]<<8|col[:,2]<<16|0xff000000
    cen=(P.min(0)+P.max(0))/2; return V,np.repeat(sg,3),cen,float(np.linalg.norm(P-cen,axis=1).max())
MOD=[(0,0b1111,DIST,65)+mod(z["p"]+[0,0,-25.55],z["uv"],z["c"],z["s"])]+[(k,1<<k,35. if k<6 else 40.,66)+mod(y["p%d"%k],y["uv%d"%k],y["c%d"%k],y["s%d"%k]) for k in range(4,10)]
# de cerca (m) siempre el del juego; entre medias, solo el más cercano de su tipo: edificio, cúpulas y torres
CERCA={(65,False):DIST,(66,False):21.,(66,True):20.}
NM=len(MOD); NL=7*NM
sube=64+40; ini=32+np_*64+nl*40; tab=bytearray(d[32:32+np_*64]); lo=bytearray(d[32+np_*64:ini])
for k in range(np_):
    if struct.unpack_from('<H',tab,k*64+22)[0]<10: struct.pack_into('<H',tab,k*64+26,0xffff)
of0=min(struct.unpack_from("<I",lo,k*40+8)[0] for k in range(nl)); cuerpo=d[of0:]
nof=(32+(np_+NM)*64+(nl+NL)*40+15)//16*16; mv=nof-of0
for k in range(nl):
    ov,=struct.unpack_from("<I",lo,k*40+8); oi,=struct.unpack_from("<I",lo,k*40+16); struct.pack_into("<I",lo,k*40+8,ov+mv); struct.pack_into("<I",lo,k*40+16,oi+mv)
cuerpo=bytearray(a16(cuerpo)); nv=0
nt3=0
for m,(ob,mas,dist,ent_,V,SG,cen,rad) in enumerate(MOD):
    for g in range(1,8):
        u,ix=np.unique(V[SG==g],return_inverse=True); ix=ix.ravel(); ov=nof+len(cuerpo); cuerpo+=a16(u.tobytes()); oi=nof+len(cuerpo); cuerpo+=a16(ix.astype("<u2").tobytes()); nv+=len(u); nt3+=len(ix)//3
        lo+=struct.pack("<BBHIIIIf4f",2,ent_,0,len(u),ov if len(u) else nof,len(ix),oi if len(u) else nof,3.0,*cen,rad)
    tab+=struct.pack("<4fI4H5f4I",*cen,rad,nl+m*7,7,ob,2,0xffff,0,0,0,dist,CERCA[ent_,ob>5],2+(ob>3)+(ob>5),0,0,mas)
b=b"BT3O"+struct.pack("<7I",v,np_+NM,nl+NL,no,0,0,0)+bytes(tab)+bytes(lo); b+=bytes(nof-len(b))+bytes(cuerpo); pon("e05_obj.bin",b)
print("vertices",nv,"tris",nt3,"textura %+.0f KB, malla %+.0f KB"%((len(nt2)-len(t))/1024,(len(b)-len(d))/1024))

