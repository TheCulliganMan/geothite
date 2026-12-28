"""Original source geometry studio for the native R4 hoop refinement."""
from pathlib import Path
from mathutils import Vector
from math import sin,cos,pi,tau
import bpy,sys
out=Path(sys.argv[sys.argv.index('--')+1]).resolve();out.mkdir(parents=True,exist_ok=True)
def mat(name,c,rough=.82,metal=0.):
 m=bpy.data.materials.new(name);m.diffuse_color=(*c,1);m.use_nodes=True;b=m.node_tree.nodes.get('Principled BSDF');b.inputs['Base Color'].default_value=(*c,1);b.inputs['Roughness'].default_value=rough;b.inputs['Metallic'].default_value=metal;return m
def mesh(name,p,faces,m,smooth=False):
 d=bpy.data.meshes.new(name);d.from_pydata(p,[],faces);d.update();o=bpy.data.objects.new(name,d);bpy.context.collection.objects.link(o);d.materials.append(m)
 for f in d.polygons:f.use_smooth=smooth
def rings(name,cx,z,steps,stone):
 p=[];f=[]
 for h,a,b,c,_ in steps:
  p += [(cx+x,z+y,h) for x,y in [(-a,-b+c),(-a+c,-b),(a-c,-b),(a,-b+c),(a,b-c),(a-c,b),(-a+c,b),(-a,b-c)]]
 for i in range(len(steps)-1):
  for j in range(8):f.append((i*8+j,i*8+(j+1)%8,(i+1)*8+(j+1)%8,(i+1)*8+j))
 f.append(tuple(range((len(steps)-1)*8,len(steps)*8)));mesh(name,p,f,stone)
def hoop(cx,z,old):
 radius=.68;steps=16 if old else 20;thickness=.055 if old else .046
 stone=mat('old masonry' if old else 'dressed warm limestone',(.47,.33,.15) if old else(.57,.43,.24))
 metal=mat('old flat silver' if old else 'forged matte pewter',(.64,.67,.64) if old else(.50,.56,.53),.55 if old else .44,.12 if not old else 0)
 bronze=mat('cast bronze sockets',(.44,.30,.14),.46,.18)
 for x in [cx-radius,cx+radius]:
  if old:
   bpy.ops.mesh.primitive_cube_add(size=1,location=(x,z,.19));o=bpy.context.object;o.scale=(.38,.26,.38);o.data.materials.append(stone)
  else:
   rings('native bevelled post',x,z,[(0,.19,.13,.035,.77),(.045,.19,.13,.035,.92),(.075,.155,.109,.032,1.02),(.285,.151,.105,.029,.90),(.315,.185,.125,.033,.98),(.355,.178,.12,.033,1.13),(.38,.147,.099,.031,1.2)],stone)
   p=[];f=[]
   for h,r in [(.365,.083),(.385,.083),(.415,.063),(.425,.055)]:p += [(x+cos(j*tau/10)*r,z+sin(j*tau/10)*r,h)for j in range(10)]
   for i in range(3):
    for j in range(10):f.append((i*10+j,i*10+(j+1)%10,(i+1)*10+(j+1)%10,(i+1)*10+j))
   mesh('bronze socket',p,f,bronze,True)
 path=[Vector((cx-radius,z,.27 if old else .28))]
 for j in range(steps+1):
  a=pi*(1-j/steps);path.append(Vector((cx+radius*cos(a),z,.54+.56*sin(a))))
 path.append(Vector((cx+radius,z,.27 if old else .28)))
 n=8 if old else 10;p=[];f=[]
 for i,q in enumerate(path):
  tangent=(path[min(len(path)-1,i+1)]-path[max(0,i-1)]).normalized();r=tangent.cross(Vector((0,1,0))).normalized()
  for j in range(n):
   a=j*tau/n;p.append(tuple(q+(Vector((0,1,0))*cos(a)+r*sin(a))*thickness))
 for i in range(len(path)-1):
  for j in range(n):f.append((i*n+j,i*n+(j+1)%n,(i+1)*n+(j+1)%n,(i+1)*n+j))
 mesh('native forged arch',p,f,metal,not old)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
hoop(-1.22,0,True);hoop(1.22,0,False)
bpy.ops.mesh.primitive_plane_add(size=100,location=(0,0,-.005));bpy.context.object.data.materials.append(mat('neutral grass backing',(.20,.30,.14)))
s=bpy.context.scene;s.render.engine='CYCLES';s.cycles.device='CPU';s.cycles.samples=20;s.cycles.use_denoising=True;s.render.threads_mode='FIXED';s.render.threads=4;s.world.color=(.20,.20,.20)
def look(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
for loc,power,size in [((2,-4,6),450,4),((-3,2,4),250,3)]:
 bpy.ops.object.light_add(type='AREA',location=loc);o=bpy.context.object;o.data.energy=power;o.data.size=size;look(o,(0,0,.4))
bpy.ops.object.camera_add(location=(0,-7,4));cam=bpy.context.object;look(cam,(0,0,.5));cam.data.type='ORTHO';cam.data.ortho_scale=5.4;s.camera=cam
s.render.resolution_x=950;s.render.resolution_y=470;s.render.resolution_percentage=100;s.render.filepath=str(out/'hoop-studio.png');bpy.ops.render.render(write_still=True)
