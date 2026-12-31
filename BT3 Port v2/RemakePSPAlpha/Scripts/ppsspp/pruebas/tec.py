# tec.py P1 P2 mapa tecnica [n fotos] [cada vblanks] [desde] : la tecnica sola y fotos
import sys,os,subprocess
H=os.environ['HOME']; p1,p2,mp,tec=sys.argv[1:5]; n=int((sys.argv+['']*9)[5] or 12); c=int((sys.argv+['']*9)[6] or 20); de=int((sys.argv+['']*9)[7] or 10); extra=os.environ.get('X','')
nom=(p1+tec).replace(' ','_'); W=f'{H}/t_{nom}'; G=W+'/.ppsspp/PSP/GAME/P'; os.makedirs(G,exist_ok=True)
for x in ('EBOOT.PBP','data','assets'):
    if not os.path.lexists(G+'/'+x): os.symlink(f'{H}/juego/{x}',G+'/'+x)
open(G+'/pruebas.txt','w').write(f'[a]\np1 = {p1}\np2 = {p2}\nmodo = agresivo\ndificultad = 0\nready = no\ndebug = no\nmapa = {mp}\np1_infinito = si\np1_tecnica = {tec}\nauto = si\n{extra}')
open(G+'/guion.txt','w').write(os.environ.get('GUI','K 0 1 0 0 0\nP 0 0 0 -4000 0\nP 1 0 0 4000 1800\nN 3000\n'))
for f in ('traza.txt','registro.txt'): open(G+'/'+f,'w').close()
l=['dibuja 0','hasta 90 traza.txt 0 0',f'espera {de}']; fs=[]
for k in range(n):
    f=f'{W}/{k:02}.png'; l+=['dibuja 1','espera 3','foto '+f,'dibuja 0',f'espera {c-3}']; fs.append(f)
open(W+'/g.txt','w').write('\n'.join(l)+'\n')
r=subprocess.run([H+'/hl/lib/ld-linux-x86-64.so.2','--library-path',H+'/hl/lib',H+'/hl/PPSSPPHeadless','--graphics=software',G+'/EBOOT.PBP',f'--guion={W}/g.txt'],env=dict(os.environ,HOME=W),cwd=G,capture_output=True,text=True,errors='replace')
print(nom,r.stdout.strip().splitlines()[-2:]); subprocess.run(['python3',H+'/hoja.py',nom+'.png']+[f for f in fs if os.path.exists(f)])
print([l.strip() for l in open(G+'/registro.txt',errors='replace') if 'tecnica:' in l or 'prueba' in l][:12])
