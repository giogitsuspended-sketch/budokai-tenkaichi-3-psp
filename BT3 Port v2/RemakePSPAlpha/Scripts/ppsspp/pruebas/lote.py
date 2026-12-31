# lote: una pelea cargada una vez y muchas pruebas desde el mismo savestate, 4 procesos. casos: lista de dict(n, g (guion), t (actualizaciones), f [actualizaciones con foto])
import os,subprocess,time
from concurrent.futures import ThreadPoolExecutor
H=os.environ['HOME']; HL=[H+'/hl/lib/ld-linux-x86-64.so.2','--library-path',H+'/hl/lib',H+'/hl/PPSSPPHeadless','--graphics=software']
def tanda(k,prueba,casos,nom,limite):
    W=f'{H}/lt{k}'; G=W+'/.ppsspp/PSP/GAME/P'; os.makedirs(G,exist_ok=True); os.makedirs(f'{H}/sal/{nom}',exist_ok=True)
    for x in ('EBOOT.PBP','data','assets'):
        if not os.path.lexists(G+'/'+x): os.symlink(f'{H}/juego/{x}',G+'/'+x)
    open(G+'/pruebas.txt','w').write('[a]\nmodo = agresivo\ndificultad = 0\nready = si\ndebug = no\nauto = si\n'+prueba)
    open(G+'/guion.txt','w').write('N 9\n')
    for f in ('traza.txt','registro.txt'): open(G+'/'+f,'w').close()
    l=['dibuja 0','hasta 90 registro.txt sonido del combate','espera 10',f'guarda {W}/listo.ppst']
    for c in casos:
        S=f"{H}/sal/{nom}/{c['n']}"; open(S+'.g','w').write(c['g']+f"\nN {c['t']+5}\n")
        l+=[f"prueba {c['n']}",f'carga {W}/listo.ppst',f'copia {S}.g {G}/guion.txt',f'vacia {G}/traza.txt','hasta 20 traza.txt 0 0']
        t=0
        for f in c.get('f',[]):
            l+=[f'espera {max(0,(f-t)*2-4)}','dibuja 1','espera 4',f'foto {S}_{f:04}.png','dibuja 0']; t=f
        l+=[f"espera {(c['t']-t)*2}",f'copia {G}/traza.txt {S}.t']
    open(W+'/g.txt','w').write('\n'.join(l)+'\n')
    try: r=subprocess.run(HL+[G+'/EBOOT.PBP',f'--guion={W}/g.txt'],env=dict(os.environ,HOME=W),cwd=G,capture_output=True,text=True,errors='replace',timeout=limite)
    except subprocess.TimeoutExpired as e: return ['TIEMPO '+nom]
    return [x for x in r.stdout.splitlines() if 'FALLO' in x or 'EXC' in x or 'GUION' in x]
def lote(prueba,casos,nom,limite=165,n=4):
    t=time.time()
    with ThreadPoolExecutor(n) as e: r=list(e.map(lambda k:tanda(k,prueba,casos[k::n],nom,limite) if casos[k::n] else [],range(n)))
    print(nom,len(casos),'casos %.0f s'%(time.time()-t),[x for y in r for x in y if 'BIEN' not in x])
def lee(nom,c):
    p={};cam={}
    for l in open(f'{H}/sal/{nom}/{c}.t',errors='replace'):
        w=l.split()
        if l.startswith('# c '): cam[int(w[2])]=[int(x) for x in w[3:9]]
        elif w and w[0].isdigit() and len(w)>13: p[int(w[0]),int(w[1])]=dict(act=int(w[2]),anim=int(w[3]),f=int(w[4]),pos=[int(x)/1000 for x in w[6:9]],yaw=int(w[9])/10,hp=int(w[12]),ki=int(w[13]),nom=' '.join(w[14:]))
    return p,cam
