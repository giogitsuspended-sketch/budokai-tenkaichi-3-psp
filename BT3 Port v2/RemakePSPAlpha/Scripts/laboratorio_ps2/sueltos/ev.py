import sys,os
src=open('/tmp/lab/comparar58.py').read().split("if __name__")[0]
A=sys.argv[:]; sys.argv=['x','x','x']; g={'__name__':'x','__file__':'/tmp/lab/comparar58.py'}; os.chdir('/tmp/lab'); exec(src,g); O=A[1]
for t in A[2:]:
    for n in ('02','03','04'):
        a=g['ps2']('sonps2/sonido_%s/%s.txt'%(t,n)); b=g['port']('/tmp/so/%s/sonido_%s/%s/traza.txt'%(O,t,n))
        for q,r in (('PS2',a),('PSP',b)):
            u=None; L=[]
            for k in range(100,720):
                if (k,0) not in r: continue
                x=r[k,0]; c=(x['anim'],x['hp'])
                if c!=u: L.append('%d:%x/%d'%(k,x['anim'],x['hp']) if u is None or x['hp']!=u[1] else '%d:%x'%(k,x['anim'])); u=c
            print(t,n,q,' '.join(L[:16]))
