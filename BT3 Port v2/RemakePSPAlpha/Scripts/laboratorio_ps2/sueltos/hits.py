# hits.py SALIDA set: daños por golpe, ki inicial y final, en la PS2 y en el port
import sys,glob,os,runpy
sys.path.insert(0,'/tmp/lab')
import importlib.util
src=open('/tmp/lab/comparar58.py').read().split("if __name__")[0]
g={'__name__':'x','__file__':'/tmp/lab/comparar58.py'}; sys.argv=['x','x','x']+sys.argv[1:]
os.chdir('/tmp/lab'); exec(src,g)
O,t=sys.argv[3],sys.argv[4]; N=int(sys.argv[5]) if len(sys.argv)>5 else 199
pr=runpy.run_path('/tmp/lab/%s.py'%t)['PRUEBAS']
def d(r,i): 
    h=[(k,r[k-1,i]['hp']-r[k,i]['hp']) for k in range(1,N) if (k,i) in r and (k-1,i) in r and r[k,i]['hp']!=r[k-1,i]['hp']]
    return ' '.join('%d@%d'%(-v if 0 else v,k) for k,v in h)
for k,p in enumerate(pr):
    n='%02d'%(k+2); a=g['ps2']('/tmp/lab/sonps2/sonido_%s/%s.txt'%(t,n))
    try: b=g['port']('/tmp/so/%s/sonido_%s/%s/traza.txt'%(O,t,n))
    except Exception as e: print(n,'sin traza',e); continue
    print(n,p['n']); 
    for i in (0,1):
        A,B=d(a,i),d(b,i); ka=[a[x,i]['ki'] for x in (0,60,120,N) if (x,i) in a]; kb=[b[x,i]['ki'] for x in (0,60,120,N) if (x,i) in b]
        if A!=B or A: print('   hp%d'%i,'OK ' if A==B else 'DIF',A,'|',B)
        if i==0 or ka!=kb: print('   ki%d'%i,'OK ' if ka==kb else 'DIF',ka,kb)
