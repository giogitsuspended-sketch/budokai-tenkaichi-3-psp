# cmpid.py id ranura n cada desde: tecnica de la forma `id` con las dos compilaciones
import sys,json,os,subprocess
H=os.environ['HOME']; d=json.load(open(H+'/roster.json')); n,f,_=d[sys.argv[1]]; r=int(sys.argv[2])
t={2:'blast2_1',3:'blast2_2',4:'ultimate'}[r]
X='p1_forma = %d\np1_ki = max\np1_blast = max\np1_max_power = si\n'%f+os.environ.get('X','')
e=dict(os.environ,X=X,N='')
s=open(H+'/tec.py').read(); ps=[]
for dd,s2 in (('juego','n'),('viejo','v')):
    u=s.replace('{H}/juego/',f'{{H}}/{dd}/').replace("nom=(p1+tec)",f"nom=('{s2}_{sys.argv[1]}_{r}')"); g=f'{H}/_{s2}{sys.argv[1]}.py'; open(g,'w').write(u)
    ps.append(subprocess.Popen(['python3',g,n,'Goku (Early)','0',t]+sys.argv[3:],env=e,stdout=subprocess.PIPE,text=True))
for p in ps: print(p.communicate()[0][-330:].replace('\n',' | '))
