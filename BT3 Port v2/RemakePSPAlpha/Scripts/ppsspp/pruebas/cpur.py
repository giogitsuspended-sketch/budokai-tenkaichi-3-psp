# cpur.py nivel_indice d1,d2,... [juego|viejo]: la CPU sola contra el jugador quieto, 1800 actualizaciones, y el reparto de sus acciones
import sys,os,subprocess,zlib
from concurrent.futures import ThreadPoolExecutor
H=os.environ['HOME']; sys.path.insert(0,H+'/mnt/ppsspp_lab/claude_pruebas/scripts'); import parado
niv=int(sys.argv[1]); D=sys.argv[2].split(','); dd=(sys.argv+['juego']*2)[3]; N=int(os.environ.get('NN','1800'))
def uno(d):
    W=f'{H}/t_cpur_{dd}_{niv}_{d}'; G=W+'/.ppsspp/PSP/GAME/P'; os.makedirs(G,exist_ok=True)
    for x in ('EBOOT.PBP','data','assets'):
        if not os.path.lexists(G+'/'+x): os.symlink(f'{H}/{dd}/{x}',G+'/'+x)
    dist,lado=(d.split('/')+['0'])[:2]; z=int(float(dist)*100)//2; x=int(float(lado)*100)
    open(G+'/pruebas.txt','w').write(f'[a]\np1 = Goku (Early)\np2 = {os.environ.get("P2","Kid Gohan")}\nmodo = agresivo\ndificultad = {niv}\nready = no\ndebug = no\nmapa = 0\np1_infinito = si\nauto = si\n'+os.environ.get('X',''))
    open(G+'/guion.txt','w').write(f'P 0 {x} 0 {-z} 0\nP 1 {x} 0 {z} 1800\nA {zlib.crc32(d.encode())%99991}\nN {N}\n')
    for f in ('traza.txt','registro.txt'): open(G+'/'+f,'w').close()
    open(W+'/g.txt','w').write(f'dibuja 0\nhasta 90 traza.txt 0 0\nespera {2*N+30}\n')
    r=subprocess.run([H+'/hl/lib/ld-linux-x86-64.so.2','--library-path',H+'/hl/lib',H+'/hl/PPSSPPHeadless','--graphics=software',G+'/EBOOT.PBP',f'--guion={W}/g.txt'],env=dict(os.environ,HOME=W),cwd=G,capture_output=True,text=True,errors='replace')
    return d,parado.analizar('port',G+'/traza.txt')
A=[]
with ThreadPoolExecutor(4) as e:
    for d,a in e.map(uno,D):
        A.append(a); print(d,a['n'],' '.join('%s %.0f'%(k,a['pc'].get(k,0)) for k in parado.ORDEN),'racha %.1f'%(a['max_racha']/30),a['otros'],flush=True)
print('MEDIA',niv,len(A),' '.join('%s %.1f'%(k,sum(a['pc'].get(k,0) for a in A)/len(A)) for k in parado.ORDEN))
