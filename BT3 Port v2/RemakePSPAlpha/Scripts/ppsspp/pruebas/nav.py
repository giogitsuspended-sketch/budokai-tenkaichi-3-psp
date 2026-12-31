# nav.py ESTADO SALIDA.png tecla[:espera] ... ; una foto tras cada tecla. ESTADO- carga; «=nombre» guarda
import sys,os,subprocess
H=os.environ['HOME']; carga,out=sys.argv[1],sys.argv[2]
l=['dibuja 0']+([] if carga=='-' else [f'carga {H}/e/{carga}.ppst','espera 20'] if carga!='-' else [])
fs=[]; [os.remove(f'{H}/fotos/'+x) for x in os.listdir(H+'/fotos') if x[0]=='z']
for k,a in enumerate(sys.argv[3:]):
    if a[0]=='=': l.append(f'guarda {H}/e/{a[1:]}.ppst'); continue
    mudo=a[0]=='.'; b,_,w=a.lstrip('.').partition(':'); w=int(w or 90)
    if b!='nada': l.append(f'pulsa {b} 6')
    if mudo: l.append(f'espera {w}'); continue
    l+= [f'espera {w}','dibuja 1','espera 3',f'foto {H}/fotos/z{k:02}.png','dibuja 0']; fs.append(f'{H}/fotos/z{k:02}.png')
open(H+'/e/nav.txt','w').write('\n'.join(l)+'\n')
subprocess.run(['sh',H+'/corre.sh',os.environ.get('C','BT3'),H+'/e/nav.txt','150','6'])
subprocess.run(['python3',H+'/hoja.py',out]+[f for f in fs if os.path.exists(f)])
