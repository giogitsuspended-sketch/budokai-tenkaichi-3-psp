# ve.py OUT set nn t0 t1 [paso]: animación, acción, vida, ki y posición de los dos, PS2 | port
import sys,os
src=open('/tmp/lab/comparar58.py').read().split("if __name__")[0]
g={'__name__':'x','__file__':'/tmp/lab/comparar58.py'}; A=sys.argv[:]; sys.argv=['x','x','x']
os.chdir('/tmp/lab'); exec(src,g)
O,t,n,t0,t1=A[1:6]; paso=int(A[6]) if len(A)>6 else 1
a=g['ps2']('/tmp/lab/sonps2/sonido_%s/%s.txt'%(t,n)); b=g['port']('/tmp/so/%s/sonido_%s/%s/traza.txt'%(O,t,n))
def f(r):
    if r is None: return '-'
    return ' '.join('%s=%s'%(k,(hex(v) if k in('acc','anim','ac','an') and isinstance(v,int) else v)) for k,v in r.items())
print('campos',list(next(iter(a.values())).keys()))
u={}
for k in range(int(t0),int(t1)+1,paso):
    for i in (0,1):
        s=(f(a.get((k,i))),f(b.get((k,i))))
        print(k,i,'PS2',s[0]); print('     port',s[1])
