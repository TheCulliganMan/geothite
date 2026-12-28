"""CPU review of exact source-space south pool mask, the production clipped
curve, and existing original Spoonbridge GLB. This is a studio geometry
receipt; actual game optics/camera/terrain are verified by native recapture."""
import bpy,sys,math,json
from pathlib import Path
from mathutils import Vector
asset,out=(Path(s).resolve()for s in sys.argv[sys.argv.index('--')+1:]);out.mkdir(parents=True,exist_ok=True)
def mask(x,z):
 x,z=x//4,z//4
 if z==10:return 0x43 if x in (12,16)else 0x47
 if z in (11,12):return 0x41 if x==12 else 0x42 if x==16 else 7
 if z==13:return 0x0c if x==12 else 0x0d if x==16 else 0x45
 return -1
masks={7:0xffff,0xc:0x0cee,0xd:0x0377,0x41:0xeeee,0x42:0x7777,0x43:0,0x45:0x0fff,0x47:0xff00}
def distance(x,z):
 u=(x-58.)/9.;center=48.3+.40*u+.14*math.sin(math.pi*u);half=6.9+.65*u
 exponent=1.6+.72*min(1,max(0,(u+.55)/1.1))
 return (math.sqrt(u*u+abs((z-center)/half)**exponent)-1)*6.7
def clip(tri,wet):
 out=[];prev=tri[-1];pd=distance(*prev)
 for p in tri:
  d=distance(*p)
  if (d<0)!=(pd<0):
   f=pd/(pd-d);out.append(tuple(a+(b-a)*f for a,b in zip(prev,p)))
  if (d<0)==wet:out.append(p)
  prev,pd=p,d
 return out
def height(d):return -.12+.15*min(max(d,0)/.85,1)
def bank_color(p):
 d=max(0.,distance(*p));t=min(1,max(0,(d-.24)/.54));green=t*t*(3-2*t);damp=min(1,d/.23)
 wet=(.25,.29,.25);gravel=(.44,.43,.35);grass=(.20,.39,.14)
 return tuple((wet[i]*(1-damp)+gravel[i]*damp)*(1-green)+grass[i]*green for i in range(3))+(1.,)
def matte(name,ink,rough=.84):
 m=bpy.data.materials.new(name);m.use_nodes=True;b=m.node_tree.nodes['Principled BSDF'];b.inputs['Base Color'].default_value=(*ink,1);b.inputs['Roughness'].default_value=rough;return m
def paint(m,name,pts,faces,materials):
 o=bpy.data.objects.new(name,m);bpy.context.collection.objects.link(o);m.from_pydata(pts,[],faces);m.update()
 for a in materials:m.materials.append(a)
 return o
def native(q,h):return(q[0]-58.,48.5-q[1],h)
def look(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
for label in ['raw-native-footprint','curved-native-landscape']:
 bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
 water=matte('still pond, studio material only',(.028,.16,.19),.19)
 wb=water.node_tree.nodes['Principled BSDF'];wb.inputs['IOR'].default_value=1.333;wb.inputs['Coat Weight'].default_value=.32
 stone=matte('exposed mineral edge',(.44,.43,.35));grass=matte('upper native garden bank',(.20,.39,.14))
 if label.startswith('curved'):
  for mat in (stone,grass):
   node=mat.node_tree.nodes.new('ShaderNodeVertexColor');node.layer_name='BankPaint';mat.node_tree.links.new(node.outputs['Color'],mat.node_tree.nodes['Principled BSDF'].inputs['Base Color'])
 path=matte('retained park paving context',(.46,.43,.34))
 floor=matte('studio base',(.08,.10,.09))
 pts=[];faces=[];ids=[];colors=[]
 for z in range(40,56):
  for x in range(48,68):
   b=mask(x,z);wet=bool(masks[b]&(1<<((z%4)*4+x%4)))
   # Raw WALL upper side cells in $43 first half are real path, not claimed.
   public=(b==0x43 and z<42)
   n=4 if wet and b!=7 and label.startswith('curved') else 1
   for row in range(n):
    for col in range(n):
     a=(x+col/n,z+row/n);q=(a,(a[0],a[1]+1/n),(a[0]+1/n,a[1]+1/n),(a[0]+1/n,a[1]))
     for tri in [(q[0],q[1],q[2]),(q[0],q[2],q[3])]:
      for iswater in (False,True):
       if wet and b!=7 and label.startswith('curved'):poly=clip(tri,iswater)
       else:poly=tri if (wet==iswater)else []
       for k in range(1,len(poly)-1):
        uv=[poly[0],poly[k],poly[k+1]]
        h=[-.12]*3 if iswater else [height(distance(*p)) if label.startswith('curved') and not public else .03 for p in uv]
        j=len(pts);pts.extend(native(p,y) for p,y in zip(uv,h));faces.append((j,j+1,j+2));colors.extend(bank_color(p)for p in uv)
        ids.append(0 if iswater else 3 if public or not label.startswith('curved') else 1 if sum(max(0,distance(*p))for p in uv)/3<.7 else 2)
 mesh=bpy.data.meshes.new('exact southern basin layout');o=paint(mesh,'exact native footprint and clipped bank',pts,faces,[water,stone,grass,path])
 for poly,i in zip(mesh.polygons,ids):poly.material_index=i
 if label.startswith('curved'):
  attr=mesh.color_attributes.new(name='BankPaint',type='FLOAT_COLOR',domain='POINT')
  for i,c in enumerate(colors):attr.data[i].color=c
 if label.startswith('curved'):
  kit=Path(__file__).resolve().parents[1]/'crates/crystal-voxel-view/models/northstar_woodlands'
  beds={'wildflower_green':[(49,42),(51,42),(49,44),(49,51),(51,53),(52,54),(66,42),(66,44),(65,54),(66,54),(50,54),(49,53)],
        'sedge_green':[(52,42),(50,43),(49,50),(50,52),(64,42),(66,53)]}
  for species,positions in beds.items():
   data=json.loads((kit/(species+'.mesh.json')).read_text());mesh=bpy.data.meshes.new(species)
   pts=[(x,-z,y)for x,y,z in data['positions']];idx=data['indices']
   mesh.from_pydata(pts,[],list(zip(idx[::3],idx[1::3],idx[2::3])));mesh.update()
   attr=mesh.color_attributes.new(name='NativePaint',type='FLOAT_COLOR',domain='POINT')
   for i,c in enumerate(data['colors']):attr.data[i].color=c
   mat=matte(species,(.2,.3,.1));node=mat.node_tree.nodes.new('ShaderNodeVertexColor');node.layer_name=attr.name;mat.node_tree.links.new(node.outputs['Color'],mat.node_tree.nodes['Principled BSDF'].inputs['Base Color']);mesh.materials.append(mat)
   for poly in mesh.polygons:poly.use_smooth=True
   for x,z in positions:
    obj=bpy.data.objects.new(species,mesh);bpy.context.collection.objects.link(obj)
    obj.location=native((x+.5,z+.5),height(distance(x+.5,z+.5)))
    obj.rotation_euler.z=((x*73^z*151)%19)/19*6.283185
    obj.scale=(.56,.56,.54)if species.startswith('wildflower')else(.32,.32,.50)
 if label.startswith('curved'):
  bronze=matte('site bronze rail',(.43,.32,.15),.48)
  postmat=matte('bronze posts',(.25,.20,.10),.54)
  def box(a,b,mat):
   x,y,z=[(a[i]+b[i])/2 for i in range(3)];bpy.ops.mesh.primitive_cube_add(size=1,location=(x,y,z));o=bpy.context.object
   o.scale=tuple(abs(a[i]-b[i])for i in range(3));o.data.materials.append(mat)
  lines=[((48.45,42.45),(48.45,55.55)),((67.55,42.45),(67.55,55.55)),((48.45,55.55),(67.55,55.55))]
  for i,(a,b) in enumerate(lines):
   steps=max(1,round(math.dist(a,b)/2))
   points=[tuple(a[k]+(b[k]-a[k])*j/steps for k in range(2))for j in range(steps+1)]
   for j,(x,z) in enumerate(points):
    if i==2 and j in (0,steps):continue
    p=native((x,z),0.);box((p[0]-.07,p[1]-.07,-.13),(p[0]+.07,p[1]+.07,.71),postmat);box((p[0]-.11,p[1]-.11,.71),(p[0]+.11,p[1]+.11,.78),bronze)
   for a,b in zip(points,points[1:]):
    for h in (.25,.57):
     a0=native(a,h);b0=native(b,h)
     box((min(a0[0],b0[0])-.041,min(a0[1],b0[1])-.041,h-.037),(max(a0[0],b0[0])+.041,max(a0[1],b0[1])+.041,h+.037),bronze)
 bpy.ops.import_scene.gltf(filepath=str(asset))
 for o in bpy.context.selected_objects:
  o.location+=(Vector((-5.7,-3.3,-.250653)))
 bpy.ops.mesh.primitive_plane_add(size=32,location=(0,0,-.15));bpy.context.object.data.materials.append(floor)
 for at,power,size in [((5,-9,15),1600,9),((-9,3,10),1200,10),((5,9,7),1200,8)]:
  bpy.ops.object.light_add(type='AREA',location=at);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;look(o,(0,0,0))
 bpy.ops.object.camera_add(location=(5,-18,20));cam=bpy.context.object;cam.data.type='ORTHO';cam.data.ortho_scale=25.;look(cam,(0,0,0))
 scene=bpy.context.scene;scene.camera=cam;scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=20;scene.cycles.use_denoising=True;scene.render.threads_mode='FIXED';scene.render.threads=4
 scene.world.use_nodes=True;scene.world.node_tree.nodes['Background'].inputs[0].default_value=(.15,.19,.24,1);scene.world.node_tree.nodes['Background'].inputs[1].default_value=.8;scene.view_settings.view_transform='AgX'
 scene.render.resolution_x=800;scene.render.resolution_y=700;scene.render.resolution_percentage=100
 scene.render.filepath=str(out/(label+'.png'));bpy.ops.render.render(write_still=True)

