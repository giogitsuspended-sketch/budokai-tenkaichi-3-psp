import sys; sys.path.insert(0,__import__("os").path.dirname(__import__("os").path.abspath(__file__))); sys.dont_write_bytecode=True
from bl_base import *
def baja(png="atlas.png",rotos=0):
    d0=np.load(O+"baja.npz"); ve={k+1:not rotos>>k&1 for k in range(4)}; ve.update({5:True,6:rotos>0,7:rotos>0 and not rotos&1}); f=np.repeat([ve[int(x)] for x in d0["s"]],3); d={k:d0[k][f] for k in ("p","uv","c")}; P=(d["p"]+[0,0,-25.55])[:,[0,2,1]]*[1,-1,1]; me=bpy.data.meshes.new("baja"); me.from_pydata(P.tolist(),[],np.arange(len(P)).reshape(-1,3).tolist())
    U=me.uv_layers.new(name="uv"); q=d["uv"].copy(); q[:,1]=1-q[:,1]; U.data.foreach_set("uv",q.ravel()); m=mat("baja",bpy.data.images.load(O+png)); m.node_tree.nodes["Math"].inputs[1].default_value=.5; me.materials.append(m); A=me.attributes.new("col","FLOAT_COLOR","CORNER"); k=np.ones((len(P),4),np.float32); k[:,:3]=d["c"]; A.data.foreach_set("color",k.ravel())
    o=bpy.data.objects.new("baja",me); bpy.context.scene.collection.objects.link(o)
if __name__=="__main__":
    V=((20,12),(110,12),(200,12),(290,12),(30,45),(0,5))
    for modo in ("alta","baja"):
        limpiar(); 
        if modo=="alta": [alta(i) for i in range(4)]
        else: baja()
        for i,(a,b) in enumerate(V): camara(a,b,48); foto("%s_%d.png"%(modo,i))
