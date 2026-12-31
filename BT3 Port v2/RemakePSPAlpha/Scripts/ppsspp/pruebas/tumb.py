import glob,os,collections,sys
H=os.environ['HOME']
S=set([0xd5,0xd6]+[0xb9,0xba]+list(range(0xca,0xd0)))
def lee(f,b):
    a={},{}
    for l in open(f,errors='replace'):
        w=l.split()
        if l[0]=='#' or len(w)<9: continue
        e=1 if b==16 else 100
        a[int(w[1])][int(w[0])]=(int(w[3],b),[float(x)/e for x in w[6:9]])
    return a
def an(fs,b):
    tot=0; c=collections.Counter(); dc=collections.Counter(); sig=collections.Counter()
    for f in fs:
        v,m=lee(f,b); T=[t for t in sorted(v) if t in m]; ant=None
        for t in T:
            if v[t][0] in S:
                tot+=1; x=m[t][0]; c[x]+=1
                p,q=v[t][1],m[t][1]; d=((p[0]-q[0])**2+(p[2]-q[2])**2)**.5
                dc['<8' if d<8 else '<16' if d<16 else '<32' if d<32 else '<64' if d<64 else '>=64']+=1
                if ant in(0,1,0x26) and x not in(0,1,0x26): sig[x]+=1
                ant=x
            else: ant=None
    print('  lying',tot,'dist',{k:round(100*n/tot) for k,n in dc.items()})
    print('  next from idle',[('%x'%k,round(1000*n/tot,1)) for k,n in sig.most_common(14)])
    print('  time %',[('%x'%k,round(100*n/tot)) for k,n in c.most_common(14)])
for L,i in ((21,3),(29,4)):
    print('PS2',L); an(glob.glob(H+'/mnt/ppsspp_lab/claude_pruebas/cpu_ps2/nivel%d_*.txt'%L),16)
    print('port',L); an(sorted(glob.glob(H+'/t_cpur_juego_%d_*/[0-9]/.ppsspp/PSP/GAME/P/traza.txt'%i)),10)
