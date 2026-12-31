# dif.py OUT set [N]: tramos con otra animación (>2 cuadros) y separación máxima
import sys,os,glob,math
src=open('/tmp/lab/comparar58.py').read().split("if __name__")[0]
A=sys.argv[:]; sys.argv=['x','x','x']; g={'__name__':'x','__file__':'/tmp/lab/comparar58.py'}
os.chdir('/tmp/lab'); exec(src,g); O,t=A[1:3]; N=int(A[3]) if len(A)>3 else 330
for f in sorted(glob.glob('/tmp/so/%s/sonido_%s/*/traza.txt'%(O,t))):
    n=f.split('/')[-2]; q='/tmp/lab/sonps2/sonido_%s/%s.txt'%(t,n)
    if not os.path.exists(q): continue
    a=g['ps2'](q); b=g['port'](f); out=[]
    for i in (0,1):
        ini=None; tr=[]; mx=(0,0); pri=None
        ks=[k for k in range(20,N) if (k,i) in a and (k,i) in b]
        for k in ks:
            x,y=a[k,i],b[k,i]; d=math.dist(x['pos'],y['pos'])
            if d>mx[0]: mx=(d,k)
            if d>1 and pri is None: pri=k
            if x['anim']!=y['anim']:
                if ini is None: ini=k
            elif ini is not None:
                if k-ini>1: tr.append('%d-%d(%x|%x)'%(ini,k-1,a[ini,i]['anim'],b[ini,i]['anim']))
                ini=None
        if ini is not None: tr.append('%d-fin(%x|%x)'%(ini,a[ini,i]['anim'],b[ini,i]['anim']))
        out.append('  j%d dmax %.2f@%d >1:%s  anim: %s'%(i,mx[0],mx[1],pri,' '.join(tr[:7]) or 'IGUAL'))
    print(n); print('\n'.join(out))
