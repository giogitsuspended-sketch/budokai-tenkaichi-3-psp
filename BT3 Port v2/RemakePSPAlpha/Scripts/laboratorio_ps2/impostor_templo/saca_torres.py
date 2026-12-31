import sys,os
sys.path.insert(0,__import__("os").path.dirname(__import__("os").path.abspath(__file__))); sys.dont_write_bytecode=True
from obj5 import *
O=S+"torres/"; D={}; us=set()
for ob in range(4,10):
    for ro in (0,1):
        q=[p for p in P if p["ob"]==ob and p["rota"]==ro]
        if not q: print(ob,ro,"no hay"); continue
        p=q[0]; L=lotes(p["l0"],p["nl"])
        if not L: print(ob,ro,"vacia"); continue
        v=np.concatenate([x[2] for x in L]); k=str(ob+100*ro); D["p"+k]=v["p"]; D["uv"+k]=v["uv"]; D["c"+k]=v["c"]; D["t"+k]=np.concatenate([np.full(len(x[2]),x[1]) for x in L]); D["g"+k]=np.concatenate([np.full(len(x[2]),x[0]) for x in L]); us|=set(D["t"+k].tolist())
        print(ob,"rota" if ro else "entera",len(v),"tris",v["p"].reshape(-1,3).min(0).round(1),v["p"].reshape(-1,3).max(0).round(1))
np.savez(O+"alta.npz",**D)
for e in us:
    for n in range(tex(e)[1]+1):
        f=O+"t%02d_%d.png"%(e,n)
        if not os.path.exists(f): Image.fromarray(tex(e,n)[0].copy()).save(f)
e=open(A+"e05_esc.bin","rb").read(); of=struct.unpack_from("<I",e,28)[0]
for k in range(4,10): print(k,"hp %d tipo %x padre %d fin %d"%struct.unpack_from("<iIii",e,64+k*48),"trozos",struct.unpack_from("<I",e,64+k*48+36)[0])
