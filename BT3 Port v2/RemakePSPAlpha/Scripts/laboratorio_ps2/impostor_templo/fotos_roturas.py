import sys; sys.path.insert(0,__import__("os").path.dirname(__import__("os").path.abspath(__file__))); sys.dont_write_bytecode=True
from bl_base import *; from bl5 import baja
d=np.load(O+"alta.npz")
for i,m in enumerate((2,4,8,1,6,15)):
    for q in (0,1):
        limpiar()
        if q: baja(rotos=m)
        else: [alta(k+10*(m>>k&1)) for k in range(4) if "p%d"%(k+10*(m>>k&1)) in d]
        for j,(a,b) in enumerate(((20,25),(300,25))): camara(a,b,50); foto("cmp_%d_%d_%d.png"%(i,q,j),480,380)
