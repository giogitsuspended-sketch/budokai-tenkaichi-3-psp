import bpy,numpy as np,os,math
from mathutils import Vector
O=os.path.join(os.environ["BT3_TEMPLO"],"")   # BT3Assets/impostores/templo
def limpiar():
    bpy.ops.wm.read_factory_settings(use_empty=True); s=bpy.context.scene; s.render.engine="CYCLES"; s.cycles.device="CPU"; s.cycles.samples=8; s.cycles.max_bounces=0; s.cycles.transparent_max_bounces=16; s.cycles.use_denoising=False
    s.view_settings.view_transform="Raw" if "Raw" in [x.name for x in type(s.view_settings).bl_rna.properties["view_transform"].enum_items] else "Standard"; w=bpy.data.worlds.new("w"); s.world=w; s.render.film_transparent=False; return s
def mat(nombre,img,color=True,inter="Linear"):
    m=bpy.data.materials.new(nombre); m.use_nodes=True; n=m.node_tree.nodes; l=m.node_tree.links; n.clear()
    t=n.new("ShaderNodeTexImage"); t.image=img; t.interpolation=inter; img.colorspace_settings.name="Non-Color"; img.alpha_mode="CHANNEL_PACKED"
    e=n.new("ShaderNodeEmission"); o=n.new("ShaderNodeOutputMaterial"); tr=n.new("ShaderNodeBsdfTransparent"); mx=n.new("ShaderNodeMixShader"); g=n.new("ShaderNodeMath"); g.operation="GREATER_THAN"; g.inputs[1].default_value=.98
    if color:
        a=n.new("ShaderNodeAttribute"); a.attribute_name="col"; v=n.new("ShaderNodeVectorMath"); v.operation="MULTIPLY"; l.new(t.outputs[0],v.inputs[0]); l.new(a.outputs[0],v.inputs[1]); l.new(v.outputs[0],e.inputs[0])
    else: l.new(t.outputs[0],e.inputs[0])
    l.new(t.outputs[1],g.inputs[0]); l.new(g.outputs[0],mx.inputs[0]); l.new(tr.outputs[0],mx.inputs[1]); l.new(e.outputs[0],mx.inputs[2]); l.new(mx.outputs[0],o.inputs[0]); return m
def alta(ob,nivel=lambda e:0):
    d=np.load(O+"alta.npz"); p,uv,c,t=(d[k+str(ob)] for k in ("p","uv","c","t")); n=len(p)
    P=p.reshape(-1,3)[:,[0,2,1]]*[1,-1,1]
    me=bpy.data.meshes.new("alta%d"%ob); me.from_pydata(P.tolist(),[],np.arange(n*3).reshape(-1,3).tolist())
    U=me.uv_layers.new(name="uv"); q=uv.reshape(-1,2).copy(); q[:,1]=1-q[:,1]; U.data.foreach_set("uv",q.ravel())
    A=me.attributes.new("col","FLOAT_COLOR","CORNER"); k=np.ones((n*3,4),np.float32); k[:,:3]=c.reshape(-1,4)[:,:3]/128.; A.data.foreach_set("color",k.ravel())
    es=sorted(set(t.tolist())); nv={}
    for e in es:
        f=nivel(e); 
        while not os.path.exists(O+"t%02d_%d.png"%(e,f)): f-=1
        nm="t%02d_%d"%(e,f); m=bpy.data.materials.get(nm) or mat(nm,bpy.data.images.load(O+nm+".png")); me.materials.append(m)
    me.polygons.foreach_set("material_index",np.array([es.index(x) for x in t],np.int32)); me.update()
    o=bpy.data.objects.new(me.name,me); bpy.context.scene.collection.objects.link(o); return o
def camara(ang,cab,dist,mira=(1,23,8),fov=40):
    c=bpy.data.cameras.new("c"); o=bpy.data.objects.new("c",c); bpy.context.scene.collection.objects.link(o); c.angle=math.radians(fov); c.clip_end=2000
    a,b=math.radians(ang),math.radians(cab); m=Vector(mira); o.location=m+Vector((math.sin(a)*math.cos(b),-math.cos(a)*math.cos(b),math.sin(b)))*dist
    o.rotation_euler=(m-o.location).to_track_quat("-Z","Y").to_euler(); bpy.context.scene.camera=o; return o
def foto(f,w=640,h=480):
    s=bpy.context.scene; s.render.resolution_x=w; s.render.resolution_y=h; s.render.resolution_percentage=100; s.render.filepath=O+f; s.render.image_settings.file_format="PNG"; bpy.ops.render.render(write_still=True)
