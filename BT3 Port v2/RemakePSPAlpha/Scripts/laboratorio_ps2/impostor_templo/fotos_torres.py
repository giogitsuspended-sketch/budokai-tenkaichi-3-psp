import sys; sys.path.insert(0,__import__("os").path.dirname(__import__("os").path.abspath(__file__))); sys.dont_write_bytecode=True
from bl_base2 import *
A,B=np.load(O+"alta.npz"),np.load(O+"baja.npz"); n=0
for ob in (4,5,6,8):
    m=A["p%d"%ob][A["g%d"%ob]==2].reshape(-1,3); m=(m.min(0)+m.max(0))/2
    for roto in (0,1):
        for q in (0,1):
            limpiar()
            if q:
                f=np.repeat(B["s%d"%ob]==(6 if roto else 1),3); P=B["p%d"%ob][f][:,[0,2,1]]*[1,-1,1]; me=bpy.data.meshes.new("b"); me.from_pydata(P.tolist(),[],np.arange(len(P)).reshape(-1,3).tolist()); U=me.uv_layers.new(name="uv"); w=B["uv%d"%ob][f].copy(); w[:,1]=1-w[:,1]; U.data.foreach_set("uv",w.ravel())
                M=mat("b",bpy.data.images.load(O+"atlas.png")); M.node_tree.nodes["Math"].inputs[1].default_value=.5; me.materials.append(M); c=me.attributes.new("col","FLOAT_COLOR","CORNER"); k=np.ones((len(P),4),np.float32); k[:,:3]=B["c%d"%ob][f]; c.data.foreach_set("color",k.ravel()); o=bpy.data.objects.new("b",me); bpy.context.scene.collection.objects.link(o)
            else: alta(ob+100*roto)
            for a in ((20,200) if not roto else (20,)): camara(a,18,27 if ob<6 else 34,(m[0],-m[2],m[1])); foto("t_%d.png"%n,480,400); n+=1
