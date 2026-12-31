import sys,os; H=os.environ['HOME']
import glob,struct,math
import numpy as np
from col import Col
import col
for f in glob.glob(H+'/v2/data/stages/e*/e*_col.bin'):
    d=H+'/'+os.path.basename(f)
    if not os.path.exists(d): os.symlink(f,d)
def suelos(c,x,z):
    A,B,D=c.v[c.i[:,0]],c.v[c.i[:,1]],c.v[c.i[:,2]]
    den=(B[:,2]-D[:,2])*(A[:,0]-D[:,0])+(D[:,0]-B[:,0])*(A[:,2]-D[:,2]); ok=(abs(den)>1e-9)&(c.n[:,1]>0.3)&((c.f&0x08000000)==0)
    with np.errstate(all='ignore'):
        u=((B[:,2]-D[:,2])*(x-D[:,0])+(D[:,0]-B[:,0])*(z-D[:,2]))/den; v=((D[:,2]-A[:,2])*(x-D[:,0])+(A[:,0]-D[:,0])*(z-D[:,2]))/den
    m=ok&(u>=0)&(v>=0)&(u+v<=1); return sorted((u*A[:,1]+v*B[:,1]+(1-u-v)*D[:,1])[m].tolist())
if __name__=='__main__':
    for e in range(0,40):
        try: c=Col(e)
        except Exception: continue
        b=open(f'{H}/e{e:02}_col.bin','rb').read(); fo=struct.unpack('<f',b[48:52])[0]
        n=h=0
        for a in range(0,360,20):
            for R in range(10,int(c.radio)-5,12):
                n+=1; h+=not suelos(c,R*math.sin(math.radians(a)),R*math.cos(math.radians(a)))
        print(e,'radio %.0f fondo %.0f sin suelo %d%%'%(c.radio,fo,100*h/n),'centro',[round(x,1) for x in suelos(c,0.3,0.4)],end=' | ')
