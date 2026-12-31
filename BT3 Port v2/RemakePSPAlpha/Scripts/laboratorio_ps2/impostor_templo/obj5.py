import struct,sys,numpy as np
from PIL import Image
import os; A=os.path.join(os.environ["BT3_ASSETS"],""); S=os.path.join(os.environ["BT3_TEMPLO"],"")
d=open(A+"e05_obj.bin","rb").read(); T=[open(A+"e05_mapa_tex%s.bin"%s,"rb").read() if __import__("os").path.exists(A+"e05_mapa_tex%s.bin"%s) else None for s in ("","2")]
n0=struct.unpack_from("<I",T[0],8)[0]
def tex(i,niv=0):
    t=T[0] if i<n0 else T[1]; j=i if i<n0 else i-n0
    w,h,b,f,c,px,pl=struct.unpack_from("<2H2BH2I",t,16+j*16); m=struct.unpack_from("<I",t,12)[0]; nm=struct.unpack_from("<I",t,m+j*32)[0] if m else 0
    off=px if niv==0 else struct.unpack_from("<I",t,m+j*32+4*niv)[0]; w>>=niv;h>>=niv
    r=np.frombuffer(t,np.uint8,w*h*b//8,off)
    if b==4: r=np.stack([r&15,r>>4],1).ravel()
    return np.frombuffer(t,np.uint8,4<<b,pl).reshape(-1,4)[r].reshape(h,w,4),nm,b
_,ver,np_,nl,no=struct.unpack_from("<4s4I",d,0)
def lotes(a,n):
    o=[]
    for k in range(a,a+n):
        g,e,_,nv,ov,ni,oi,lado=struct.unpack_from("<BBHIIIIf",d,32+np_*64+k*40)
        v=np.frombuffer(d,np.dtype([("uv","<f4",2),("c","u1",4),("p","<f4",3)]),nv,ov); ix=np.frombuffer(d,"<u2",ni,oi); o.append((g,e,v[ix].reshape(-1,3)))
    return o
P=[]
for k in range(np_):
    q=struct.unpack_from("<4fI4H5f4I",d,32+k*64); P.append(dict(c=q[:3],r=q[3],l0=q[4],nl=q[5],ob=q[6],rota=q[7],imp=q[8],pie=q[9:12],ancho=q[12],alto=q[13]))
if __name__=="__main__":
    for p in P:
        if p["rota"]: continue
        L=lotes(p["l0"],p["nl"]); v=np.concatenate([x[2] for x in L])["p"].reshape(-1,3)
        print("ob%2d tris %4d lotes %2d tex %s imp %s centro (%.0f %.0f %.0f) r %.1f caja %s"%(p["ob"],sum(len(x[2]) for x in L),p["nl"],sorted({x[1] for x in L}),p["imp"],*p["c"],p["r"],(v.max(0)-v.min(0)).round(1)))
    for e in sorted({x[1] for p in P if not p["rota"] for x in lotes(p["l0"],p["nl"])}):
        i,nm,b=tex(e); print("tex",e,i.shape[1::-1],b,"bits mips",nm)
