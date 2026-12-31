# rep.py SALIDA VIDA [cpu|mando] : duelo del menu con poca vida, resultado, «View Replay Data» y lo que dice el registro. ORDENES: mas ordenes al acabar de verla
import sys,os,struct,zlib,subprocess,time,random
H=os.environ['HOME']; G=H+'/menu'; out,vida,quien=sys.argv[1],float(sys.argv[2]),sys.argv[3]; t0=time.time()
est=os.environ.get('EST','duelo'); T=os.environ.get('TECLAS','x:160'+' x:120'*9).split()
def corre(l,s):
    open(H+'/g_r.txt','w').write('\n'.join(l)+'\n'); return subprocess.run(['sh',H+'/corre.sh','BT3',H+'/g_r.txt',str(int(s)),'14'],capture_output=True,text=True).stdout
def teclas(ts):
    l=[]
    for a in ts:
        b,_,w=a.partition(':'); l+=[f'pulsa {b} 6'] if b!='nada' else []; l.append(f'espera {w or 60}')
    return l
if os.path.exists(G+'/guion.txt'): os.rename(G+'/guion.txt',G+'/guion_no.txt')
[os.remove(f'{H}/fotos/'+x) for x in os.listdir(H+'/fotos') if x[0]=='z']
def limpia():
    for f in ('registro.txt','traspaso.bin'): open(G+'/'+f,'w').close()
ini=['dibuja 0',f'carga {H}/e/{est}.ppst','espera 20']+teclas(T)+['hasta 20 traspaso.bin BT3T']
limpia(); corre(ini+[f'copia {G}/traspaso.bin {H}/e/tr0.bin'],60)
d=bytearray(open(H+'/e/tr0.bin','rb').read()); w=lambda o,v: struct.pack_into('<I',d,o,v)
for s in (0,1):
    n=struct.unpack_from('<I',d,0xE0+s*0x270)[0]
    for i in range(n): struct.pack_into('<f',d,0xE0+s*0x270+4+i*0x64+0x10,vida); w(0xE0+s*0x270+4+i*0x64+0xC,29)
if quien=='cpu': w(0xE0+0x208,2)
exec(os.environ.get('PATCH','')); w(0xC,zlib.crc32(bytes(d[0x10:]))); open(H+'/e/tr1.bin','wb').write(d); limpia()
fs=[]
def foto():
    f=f'{H}/fotos/z{len(fs):03}.png'; fs.append(f); return ['dibuja 1','espera 3',f'foto {f}','dibuja 0']
l=ini+[f'copia {H}/e/tr1.bin {G}/traspaso.bin','prueba pelea','espera 240']
if quien=='mando':
    r=random.Random(int(os.environ.get('SEM','1')))
    for _ in range(int(os.environ.get('PULSA','60'))): l+=[f'pulsa {r.choice(["c","c","c","x","t","o","arriba","r","l","select","izquierda","derecha","abajo"])} {r.choice([4,10,30])}',f'espera {r.choice([4,8,20])}']
l+=['hasta %s registro.txt repeticion:'%os.environ.get('TOPE','140'),'espera 60']+foto()+[f'guarda {H}/e/{os.environ["GUARDA"]}.ppst']
print('\n'.join(x for x in corre(l,172-(time.time()-t0)).splitlines() if 'ok: carga' not in x))
print('\n'.join(x for x in open(G+'/registro.txt',errors='replace').read().splitlines() if any(k in x for k in ('repet','fin:','menu:','bola'))))
subprocess.run(['python3',H+'/hoja.py',out]+[x for x in fs if os.path.exists(x)])
