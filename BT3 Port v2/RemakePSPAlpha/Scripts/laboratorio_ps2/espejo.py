"""espejo.py EBOOT SALIDA t12:04 ...: pasa la prueba con los lados cambiados (el rival hace lo del jugador) y la compara con la
traza de la PS2 cambiada de lado"""
import sys, os, math, runpy
EB, SAL = sys.argv[1:3]
L = sys.argv[3:]
os.environ['PORT_EBOOT'] = EB
os.environ['LAB_SALIDA'] = SAL
sys.argv = ['x', 't.py', 'espejo']
AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
import comparar as c  # noqa: E402
PS2 = os.environ.get('PS2_TRAZAS', 'ps2')
c.CAM = (c.CAM[1],c.CAM[0])
def linea(r,i,n):
    o=[];a=h=None
    for t in range(n):
        q=r.get((t,i))
        if not q: break
        if q['anim']!=a: o.append('%d a%x'%(t,q['anim']))
        if h is not None and q['hp']!=h: o.append('%d hp%d'%(t,q['hp']))
        a,h=q['anim'],q['hp']
    return ' | '.join(o)
N=int(os.environ.get('NC','290'))
for x in L:
    t,k=x.split(':'); P=runpy.run_path(AQUI+'/'+t+'.py')['PRUEBAS'][int(k)-2]
    A=c.ps2('%s/%s/%s.txt'%(PS2,t,k)); A={(q,1-i):v for (q,i),v in A.items()}
    P=dict(P); P['p0'],P['p1']=P.get('p1') or [],P.get('p0') or []; P['port']=('1','0')
    P['gauge']=[(1-g[0],)+tuple(g[1:]) for g in P.get('gauge',[])]
    B=c.correr(P,A,t+'_'+k,N)
    print('==',x,P['n'])
    for i in (0,1):
        print('JR'[i],'PS2',linea(A,i,N)); print('  PSP',linea(B,i,N))
        m=max(((math.dist(A[q,i]['pos'],B[q,i]['pos']),q) for q in range(N) if (q,i) in A and (q,i) in B),default=0); print('   deriva max',m)
