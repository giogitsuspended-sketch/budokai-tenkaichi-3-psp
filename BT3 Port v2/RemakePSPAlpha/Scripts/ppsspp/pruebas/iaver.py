import sys,os
H=os.environ['HOME']; f=sys.argv[1]; a,b=map(int,sys.argv[2].split('-')); ia={};p={}
for l in open(f,errors='replace'):
    w=l.split()
    if l.startswith('# ia '): v=list(map(int,w[2:])); ia[v[0]]=v
    elif l[0]!='#' and len(w)>13: p[int(w[0]),int(w[1])]=(int(w[3]),[int(x)/100 for x in w[6:9]],int(w[13])//1000)
ant=None
for t in sorted(ia):
    v=ia[t]
    if a<=t<=b and (t,1) in p:
        k=(v[4],v[5],v[8],v[9],v[22],p[t,1][0])
        if k!=ant or t%60==0: print(t,'an%x'%p[t,1][0],'pos',[round(x/1) for x in p[t,1][1]],'ki',p[t,1][2],'dist',v[2],'id%x/%d f%d mt%d modo%d atasco%d b%x stick%d,%d vista%d cls%d r%d ruta%d obj%d,%d pt %d,%d,%d'%(v[4],v[5],v[6],v[8],v[9],v[10],v[12],v[13],v[14],v[15],v[19],v[20],v[22],v[23],v[24],v[25],v[26],v[27]))
        ant=k
