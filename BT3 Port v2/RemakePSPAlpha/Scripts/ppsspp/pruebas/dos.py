# dos.py SALIDA "guion 1" "guion 2" : dos emuladores a la vez, por ad hoc. Ordenes de cada guion separadas por espacios, como en repv.py; «carga» el estado EST
import sys,os,subprocess,shutil
H=os.environ['HOME']; est=os.environ.get('EST','duelo'); out=sys.argv[1]; S=os.environ.get('S','165'); ps=[]; fotos=[]
for k in (1,2):
    h=f'{H}/par{k}'; g=h+'/.ppsspp/PSP/GAME/BT3'; os.makedirs(g+'/',exist_ok=True); os.makedirs(h+'/fotos',exist_ok=True)
    if not os.path.exists(g+'/data'): os.symlink(H+'/v2/data',g+'/data')
    for f in ('EBOOT.PBP','COMBATE.PBP'): shutil.copy(H+'/menu/'+f,g+'/'+f)
    for f in ('ajustes_psp.txt',):
        if os.path.exists(H+'/menu/'+f): shutil.copy(H+'/menu/'+f,g+'/'+f)
    if os.path.exists(H+'/.ppsspp/PSP/SAVEDATA') and not os.path.exists(h+'/.ppsspp/PSP/SAVEDATA'): shutil.copytree(H+'/.ppsspp/PSP/SAVEDATA',h+'/.ppsspp/PSP/SAVEDATA')
    for f in ('red_fin.txt','red_sala.bin','red_sesion.bin','red_traza.txt','traspaso.bin','guion.txt'):
        if os.path.exists(g+'/'+f): os.remove(g+'/'+f)
    open(g+'/registro.txt','w').close(); [os.remove(h+'/fotos/'+f) for f in os.listdir(h+'/fotos')]
    l=['dibuja 0',f'carga {H}/e/{os.environ.get("EST%d"%k,est)}.ppst','espera 5']; fs=[]
    for a in sys.argv[1+k].split():
        if a[0]=='=': l.append(f'guarda {h}/{a[1:]}.ppst'); continue
        if a.startswith('hasta='): t,_,s=a[6:].partition('@' if '@' in a else ':'); l+=['prueba '+t,f'hasta {s or 100} registro.txt {t.replace("_"," ")}']; continue
        m=a[0]=='.'; b,_,w=a.lstrip('.').partition(':'); l+=[f'pulsa {b} 6'] if b!='nada' else []; l.append(f'espera {w or 60}')
        if not m: f=f'{h}/fotos/z{len(fs):03}.png'; l+=['dibuja 1','espera 15',f'foto {f}','dibuja 0']; fs.append(f)
    open(h+'/g.txt','w').write('\n'.join(l)+'\n'); fotos.append(fs)
    ps.append(subprocess.Popen(['sh',H+'/corre.sh','BT3',h+'/g.txt',S,'8'],env=dict(os.environ,HOME=h,HL=H,ADHOC_ID=str(k)),stdout=subprocess.PIPE,text=True))
for k,p in enumerate(ps):
    r=p.communicate()[0]; print('--',k+1); print('\n'.join(x for x in r.splitlines() if 'ok: carga' not in x))
    print('\n'.join(x for x in open(f'{H}/par{k+1}/.ppsspp/PSP/GAME/BT3/registro.txt',errors='replace').read().splitlines() if any(q in x for q in ('sala','red:','fin:','menu:','vuelta','PANIC','ERROR','simulada'))))
todas=[f for a in zip(*fotos) for f in a] if len(fotos[0])==len(fotos[1]) else fotos[0]+fotos[1]
subprocess.run(['python3',H+'/hoja.py',out]+[f for f in todas if os.path.exists(f)])
