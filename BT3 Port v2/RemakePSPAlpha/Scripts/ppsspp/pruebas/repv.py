# repv.py ESTADO SALIDA ordenes... : desde un estado guardado del menu de resultado. tecla:espera (foto detras; con punto, sin foto); hasta=TEXTO:s espera a que salga en el registro
import sys,os,subprocess
H=os.environ['HOME']; G=H+'/menu'; est,out=sys.argv[1:3]
if os.path.exists(G+'/guion.txt'): os.rename(G+'/guion.txt',G+'/guion_no.txt')
[os.remove(f'{H}/fotos/'+x) for x in os.listdir(H+'/fotos') if x[0]=='z']
open(G+'/registro.txt','w').close(); l=['dibuja 0',f'carga {H}/e/{est}.ppst','espera 5']; fs=[]
for a in sys.argv[3:]:
    if a[0]=='=': l.append(f'guarda {H}/e/{a[1:]}.ppst'); continue
    if a.startswith('hasta='): t,_,s=a[6:].partition(':'); l+=['prueba '+t,f'hasta {s or 100} registro.txt {t}']; continue
    m=a[0]=='.'; b,_,w=a.lstrip('.').partition(':'); l+=[f'pulsa {b} 6'] if b!='nada' else []; l.append(f'espera {w or 60}')
    if not m: f=f'{H}/fotos/z{len(fs):03}.png'; l+=['dibuja 1','espera 3',f'foto {f}','dibuja 0']; fs.append(f)
open(H+'/g_r.txt','w').write('\n'.join(l)+'\n')
r=subprocess.run(['sh',H+'/corre.sh','BT3',H+'/g_r.txt',os.environ.get('S','165'),'14'],capture_output=True,text=True).stdout
print('\n'.join(x for x in r.splitlines() if 'ok: carga' not in x))
print('\n'.join(x for x in open(G+'/registro.txt',errors='replace').read().splitlines() if any(k in x for k in ('repet','fin:','menu:','vuelta','PANIC','excep'))))
subprocess.run(['python3',H+'/hoja.py',out]+[x for x in fs if os.path.exists(x)])
