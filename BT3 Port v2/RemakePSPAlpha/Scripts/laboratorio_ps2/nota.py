"""nota.py TRAZAS_PORT(dir con tN/NN/traza.txt) [...]: nota automatica de cada prueba. Quita la burla del port, iguala las variantes
de la reaccion (9E..A1, A2..A5.., B5/B6), 0/26, y compara animaciones, instantes, daño y posicion"""
import sys, os, math
D = sys.argv[1:]
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import comparar as c  # noqa: E402
PS2 = os.environ.get('PS2_TRAZAS', 'ps2')
def norma(a):
    if a in (0,0x26): return 0
    if 0x9E<=a<=0xAD: return 0x9E
    if a in (0xB5,0xB6,0xB0,0xB1): return 0xB5
    if a in (0xAE,0xAF): return 0xAE
    return a
def ev(r,i,n,busca=False):
    # `busca`: la prueba busca al rival tambien en la PS2 (0x17E, sin fijar), no es la espera del port
    o=[];a=h=None
    for t in range(n):
        q=r.get((t,i))
        if not q: return o,t
        k=norma(q['anim'])
        if k==0x185 or (k==0x17E and not busca): return o,t      # burla del port por inactividad
        if t>=3 and a is not None and k!=a: o.append((t,k))
        if t>=3 and h is not None and q['hp']!=h: o.append((t,'hp%d'%(q['hp']-h)))
        a,h=k,q['hp']
    return o,n
def lcs(x,y):
    # empareja eventos iguales a menos de 25 actualizaciones, en orden
    n,m=len(x),len(y); L=[[(0,0)]*(m+1) for _ in range(n+1)]
    for i in range(n-1,-1,-1):
        for j in range(m-1,-1,-1):
            b=max(L[i+1][j],L[i][j+1])
            if x[i][1]==y[j][1] and abs(x[i][0]-y[j][0])<25:
                e=L[i+1][j+1]; b=max(b,(e[0]+1,e[1]-abs(x[i][0]-y[j][0])))
            L[i][j]=b
    i=j=0;p=[]
    while i<n and j<m:
        e=L[i+1][j+1]
        if x[i][1]==y[j][1] and abs(x[i][0]-y[j][0])<25 and L[i][j]==(e[0]+1,e[1]-abs(x[i][0]-y[j][0])): p.append((i,j)); i+=1;j+=1
        elif L[i][j]==L[i+1][j]: i+=1
        else: j+=1
    return p
tot={}
for d in D:
  for t in sorted(os.listdir(d),key=lambda x:int(x[1:]) if x[1:].isdigit() else 99):
    if not os.path.isdir(PS2+'/'+t): continue
    for k in sorted(os.listdir(d+'/'+t)):
        f='%s/%s/%s.txt'%(PS2,t,k); g=d+'/%s/%s/traza.txt'%(t,k)
        if not os.path.exists(f) or not os.path.exists(g): continue
        A=c.ps2(f);B=c.port(g); nom=open(f).readline().strip('# \n'); peor=0; faltan=[]; n_ev=0; der=0; dA=[0,0]; dB=[0,0]
        lim=[]
        for i in (0,1):
            bu=any(A[t,i]['anim']==0x17E for t in range(280) if (t,i) in A)
            (a,na),(b,nb)=ev(A,i,280,bu),ev(B,i,280,bu); lim.append((a,na,b,nb))
        N=min(min(l[1],l[3]) for l in lim)
        # la burla corta la comparacion de su lado, no la del otro
        for i,(a,na,b,nb) in enumerate(lim):
            n=min(na,nb); a=[e for e in a if e[0]<n-3]; b=[e for e in b if e[0]<n+3]
            n_ev+=len(a); num=lambda l,z:[(w,e) for w,e in enumerate(l) if isinstance(e[1],str)==z]
            p=[]
            for z in (False,True):
                a1,b1=num(a,z),num(b,z); p+=[(a1[x][0],b1[y][0]) for x,y in lcs([e for _,e in a1],[e for _,e in b1])]
            for x,y in p: peor=max(peor,abs(a[x][0]-b[y][0]))
            pa={x for x,_ in p};pb={y for _,y in p}
            faltan+=['%s falta %s@%d'%('JR'[i],e[1] if isinstance(e[1],str) else '%x'%e[1],e[0]) for z,e in enumerate(a) if z not in pa]
            faltan+=['%s sobra %s@%d'%('JR'[i],e[1] if isinstance(e[1],str) else '%x'%e[1],e[0]) for z,e in enumerate(b) if z not in pb and e[0]<n-3]
            dA[i]=sum(int(e[1][2:]) for e in a if isinstance(e[1],str)); dB[i]=sum(int(e[1][2:]) for e in b if isinstance(e[1],str))
            for q in range(n):
                if (q,i) in A and (q,i) in B: der=max(der,math.dist(A[q,i]['pos'],B[q,i]['pos']))
        dd=max(abs(dA[i]-dB[i]) for i in (0,1))
        cl='PASS' if peor<=2 and not faltan and dd<=60 else 'PARTIAL' if len(faltan)<=4 and dd<=700 else 'FAIL'
        if n_ev==0: cl='VACIA'      # nada que comparar: no cuenta como PASS
        tot[cl]=tot.get(cl,0)+1
        print('%-7s %s/%s %-32s ev %2d dt %2d daño %5d/%5d deriva %5.1f %s'%(cl,t,k,nom[:32],n_ev,peor,sum(dA),sum(dB),der,'; '.join(faltan[:8])))
print(tot)
