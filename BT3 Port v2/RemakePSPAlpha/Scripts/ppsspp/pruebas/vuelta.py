# vuelta.py ESTADO "teclas hasta lanzar" "guion" SALIDA.png teclas_despues... : pelea entera desde el menu (CPU contra CPU), vuelta al menu y resultado. GUARDA=nombre guarda el estado al final
import sys,os,struct,zlib,subprocess,time
H=os.environ['HOME']; G=H+'/menu'; est,tec,gui,out=sys.argv[1],sys.argv[2].split(),sys.argv[3],sys.argv[4]; tras=sys.argv[5:]; CPU=int(os.environ.get('CPU1','1')); t0=time.time()
def limpia():
    for f in ('traza.txt','registro.txt','traspaso.bin'): open(G+'/'+f,'w').close()
def corre(l,s):
    open(H+'/g_v.txt','w').write('\n'.join(l)+'\n'); return subprocess.run(['sh',H+'/corre.sh','BT3',H+'/g_v.txt',str(int(s)),'12'],capture_output=True,text=True).stdout
def teclas(ts):
    l=[]
    for a in ts:
        b,_,w=a.partition(':'); l+=[f'pulsa {b} 6'] if b!='nada' else []; l.append(f'espera {w or 60}')
    return l
open(G+'/guion.txt','w').write(gui.replace('/','\n')+'\nN 200000\n'); [os.remove(f'{H}/fotos/'+x) for x in os.listdir(H+'/fotos') if x[0]=='z']
ini=['dibuja 0',f'carga {H}/e/{est}.ppst','espera 20']+teclas(tec)+['hasta 20 traspaso.bin BT3T']
if CPU:
    limpia(); corre(ini+[f'copia {G}/traspaso.bin {H}/e/tr0.bin'],60)
    d=bytearray(open(H+'/e/tr0.bin','rb').read()); w=lambda o,v: struct.pack_into('<I',d,o,v)
    w(0xE0+0x208,2)
    for i in range(5): w(0xE0+4+i*0x64+0xC,29)
    w(0xC,zlib.crc32(bytes(d[0x10:]))); open(H+'/e/tr1.bin','wb').write(d)
limpia()
l=ini+([f'copia {H}/e/tr1.bin {G}/traspaso.bin'] if CPU else [])+['prueba pelea','hasta 60 traza.txt 0 0','hasta %s registro.txt fin:'%os.environ.get('TOPE','200')]
l+=['prueba vuelta','hasta 40 registro.txt resultado escrito',f'copia {G}/traspaso.bin {H}/e/tr2.bin','espera 150']
fs=[]
for a in ['nada:200']+tras:
    m=a[0]=='.'; l+=teclas([a.lstrip('.')])
    if not m: f=f'{H}/fotos/z{len(fs):03}.png'; l+=['dibuja 1','espera 3',f'foto {f}','dibuja 0']; fs.append(f)
if os.environ.get('GUARDA'): l.append(f'guarda {H}/e/{os.environ["GUARDA"]}.ppst')
if os.path.exists(H+'/e/tr2.bin'): os.remove(H+'/e/tr2.bin')
r=corre(l,172-(time.time()-t0)); print('\n'.join(x for x in r.splitlines() if 'ok: carga' not in x))
if os.path.exists(H+'/e/tr2.bin'):
    d=open(H+'/e/tr2.bin','rb').read(); R=0x6B18; u=lambda o:struct.unpack_from('<I',d,o)[0]; f=lambda o:struct.unpack_from('<f',d,o)[0]
    res=struct.unpack_from('<Q',d,R+0x10)[0]; ev=struct.unpack_from('<Q',d,0x6B60+8+0x20)[0]|struct.unpack_from('<Q',d,0x6B60+16+0x20)[0]<<64
    print('RESULTADO gana',u(R),'motivo',u(R+4),'abandona',u(R+8),'resumen',[i for i in range(64) if res>>i&1],'caidos',u(R+0x18),'combo daño',u(R+0x1C),u(R+0x20),'golpes',u(R+0x24),u(R+0x28),'vida %.1f %.1f'%(f(R+0x2C),f(R+0x30)),'seg',u(R+0x3C)&0xffff,'min',u(R+0x38)>>16)
    print('sucesos P1',' '.join('%x'%i for i in range(128) if ev>>i&1))
subprocess.run(['python3',H+'/hoja.py',out]+[x for x in fs if os.path.exists(x)])
