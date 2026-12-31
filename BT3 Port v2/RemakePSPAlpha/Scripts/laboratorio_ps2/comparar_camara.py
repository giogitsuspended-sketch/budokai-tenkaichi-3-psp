# cmpcam.py camara_ps2.txt traza_port.txt [salto]: ojo de la PS2 (unidades del juego) contra el del port
import sys,math
ps={}
for l in open(sys.argv[1]):
    if l[0]=='#': continue
    q=[x.split() for x in l.split('|')]; t=int(q[0][0]); ps[t]=([float(x) for x in q[1]],[float(x) for x in q[2]],q[3])
po={}
for l in open(sys.argv[2]):
    if l.startswith('# c '):
        v=[int(x) for x in l.split()[2:]]; po[v[0]]=v[1:]
k=int(sys.argv[3]) if len(sys.argv)>3 else 4
s=0;n=0;mx=0
for t in sorted(ps):
    if t not in po: continue
    e=ps[t][0]; p=po[t]; q=[p[0]/100,-p[1]/100,-p[2]/100]
    d=math.dist(e,q); s+=d;n+=1;mx=max(mx,d)
    if t%k==0: print(t,'PS2 %.1f %.1f %.1f'%tuple(e),'PORT %.1f %.1f %.1f'%tuple(q),'dif %.1f'%d,ps[t][2][-1])
print('media %.2f max %.2f'%(s/n,mx))
