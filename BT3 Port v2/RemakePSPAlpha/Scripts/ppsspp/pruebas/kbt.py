# kbt.py P1 P2 mapa z0(mm) "J ordenes;..." desde cada n [recorte]: fotos de un ki blast (n fotos cada `cada` vblanks)
import sys,os,subprocess
H=os.environ['HOME']; p1,p2,mp,z,J,de,c,n=sys.argv[1:9]; de,c,n=int(de),int(c),int(n)
nom='kb_'+os.environ.get('N',p1.replace(' ','_')); W=f'{H}/t_{nom}'; G=W+'/.ppsspp/PSP/GAME/P'; os.makedirs(G,exist_ok=True)
for x in ('EBOOT.PBP','data','assets'):
    if not os.path.lexists(G+'/'+x): os.symlink(f'{H}/juego/{x}',G+'/'+x)
open(G+'/pruebas.txt','w').write(f'[a]\np1 = {p1}\np2 = {p2}\nmodo = agresivo\ndificultad = 0\nready = no\ndebug = no\nmapa = {mp}\np1_infinito = si\nauto = si\n'+os.environ.get('X',''))
z=int(z)//2
open(G+'/guion.txt','w').write((lambda X,Y,Z: f'P 0 {X} {Y} {Z-z} 0\nP 1 {X} {Y} {Z+z} 1800\n')(*map(int,os.environ.get('POS','0 0 0').split()))+J.replace(';','\n')+'\n'+os.environ.get('K','K 0 1 0 0 0')+'\nN 3000\n')
for f in ('traza.txt','registro.txt'): open(G+'/'+f,'w').close()
l=['dibuja 0','hasta 90 traza.txt 0 0',f'espera {de}']; fs=[]
for k in range(n):
    f=f'{W}/{k:02}.png'; l+=['dibuja 1','espera 3','foto '+f,'dibuja 0',f'espera {c-3}']; fs.append(f)
open(W+'/g.txt','w').write('\n'.join(l)+'\n')
r=subprocess.run([H+'/hl/lib/ld-linux-x86-64.so.2','--library-path',H+'/hl/lib',H+'/hl/PPSSPPHeadless','--graphics=software',G+'/EBOOT.PBP',f'--guion={W}/g.txt'],env=dict(os.environ,HOME=W),cwd=G,capture_output=True,text=True,errors='replace')
print(nom,r.stdout.strip().splitlines()[-2:]); subprocess.run(['python3',H+'/hoja.py',nom+'.png']+[f for f in fs if os.path.exists(f)])
print([l.strip() for l in open(G+'/registro.txt',errors='replace') if 'ki blast' in l or 'prueba' in l or 'objeto' in l][:16])
