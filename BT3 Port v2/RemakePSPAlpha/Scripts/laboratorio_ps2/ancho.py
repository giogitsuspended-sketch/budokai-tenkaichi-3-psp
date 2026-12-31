import sys,subprocess
# lineas añadidas (diff contra HEAD) de mas de 120 columnas
out=subprocess.run(['git','-C',sys.argv[1],'diff','-U0','HEAD'],capture_output=True,text=True).stdout
f=None
for l in out.splitlines():
    if l.startswith('+++ '): f=l[6:]
    elif l.startswith('+') and not l.startswith('+++'):
        s=l[1:].rstrip('\r')
        if len(s)>120: print(f, len(s), s[:80])
