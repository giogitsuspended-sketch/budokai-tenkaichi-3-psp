import sys,os
from PIL import Image,ImageDraw
H=os.environ['HOME']; out=sys.argv[1]; fs=sys.argv[2:]
c=3 if len(fs)>4 else 2; r=(len(fs)+c-1)//c
w=Image.new('RGB',(480*c,272*r))
for i,f in enumerate(fs):
    im=Image.open(f).convert('RGB').resize((480,272)); ImageDraw.Draw(im).text((3,3),os.path.basename(f)[:-4],fill=(255,0,255)); w.paste(im,((i%c)*480,(i//c)*272))
w.convert("RGB").save(H+'/mnt/ppsspp_lab/claude_pruebas/fotos/'+out)
