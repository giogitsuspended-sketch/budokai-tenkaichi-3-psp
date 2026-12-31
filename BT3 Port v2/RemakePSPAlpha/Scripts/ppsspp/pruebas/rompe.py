import glob,os,collections,sys
sys.path.insert(0,os.environ['HOME']); H=os.environ['HOME']
exec(open(H+'/tumb.py').read().split("def an(")[0])
def go(fs,b,n):
    C=collections.Counter(); ex=[]; near=0; entr=0
    for f in fs:
        v,m=lee(f,b); T=[t for t in sorted(v) if t in m]; cer=False; seq=[]
        for t in T:
            p,q=v[t][1],m[t][1]; d=((p[0]-q[0])**2+(p[2]-q[2])**2)**.5; ly=v[t][0] in S
            x=(m[t][0],v[t][0])
            if not seq or seq[-1][:2]!=x: seq.append(x+(t,round(d)))
            if ly and d<16:
                near+=1
                if not cer: entr+=1; cer=True; t0=t
            elif cer and (not ly or d>24):
                C['rival se va' if not ly else 'lejos']+=1; ex.append((t-t0,' '.join('%x/v%x@%d'%(a,c,e) for a,c,_,e in seq[-7:]))); cer=False
    print(n,'cerca',near,'entradas',entr,C)
    for k,e in ex: print('  ',k,e)
P='/mnt/ppsspp_lab/claude_pruebas/cpu_ps2/'
go(glob.glob(H+P+'nivel29_*.txt'),16,'PS2 29'); go(glob.glob(H+P+'nivel21_*.txt'),16,'PS2 21')
go(sorted(glob.glob(H+'/t_cpur_juego_4_*/[0-9]/.ppsspp/PSP/GAME/P/traza.txt')),10,'port 29')
