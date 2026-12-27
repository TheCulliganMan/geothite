"""CPU review of exact source-space south pool mask, the production clipped
curve, and existing original Spoonbridge GLB. This is a studio geometry
receipt; actual game optics/camera/terrain are verified by native recapture."""
import bpy,sys,math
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
def distance(x,z):return (math.hypot((x-58-.25*math.sin((z-48.5)*.47))/9,(z-48.5)/6.7)-1)*6.7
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
 stone=matte('exposed mineral edge',(.26,.265,.22));grass=matte('upper native garden bank',(.29,.34,.19))
 path=matte('retained park paving context',(.46,.43,.34))
 floor=matte('studio base',(.08,.10,.09))
 pts=[];faces=[];ids=[]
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
        j=len(pts);pts.extend(native(p,y) for p,y in zip(uv,h));faces.append((j,j+1,j+2))
        ids.append(0 if iswater else 3 if public or not label.startswith('curved') else 1 if sum(max(0,distance(*p))for p in uv)/3<.7 else 2)
 mesh=bpy.data.meshes.new('exact southern basin layout');o=paint(mesh,'exact native footprint and clipped bank',pts,faces,[water,stone,grass,path])
 for poly,i in zip(mesh.polygons,ids):poly.material_index=i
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

