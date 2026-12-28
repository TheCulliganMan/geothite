"""CPU geometry studio of authenticated native R4 rose/curb quadrants.
Native game source is park_parterre.rs, not this studio camera."""
import bpy,math,sys
from pathlib import Path
from mathutils import Vector
out=Path(sys.argv[sys.argv.index('--')+1]).resolve();out.mkdir(parents=True,exist_ok=True)
# Raw 2603 block positions; exact effective movement receipt confirmed
# these WALL/FLOOR quadrants. Source code matches all actual glyphs.
blocks={(15,14):(0x6d,7),(16,14):(0x6f,11),(17,14):(0x6d,7),(18,14):(0x72,3),
        (15,15):(0x6d,7),(16,15):(0x70,2),(17,15):(0x71,1),(15,16):(0x6e,5),(17,13):(0x14,5)}
roles={}
for (x,z),(block,wall) in blocks.items():
 for q in range(4):
  if block==0x14 and not (wall&(1<<q)):continue
  roles[x*4+q%2*2,z*4+q//2*2]='curb'if block==0x14 else'bed'if wall&(1<<q)else'walk'
def mat(name,c):
 m=bpy.data.materials.new(name);m.use_nodes=True;b=m.node_tree.nodes['Principled BSDF'];b.inputs['Base Color'].default_value=(*c,1);b.inputs['Roughness'].default_value=.72;return m
def native(x,y,z):return Vector((x-68.,60.-z,y))
def look(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
turf=mat('native lawn',(.23,.37,.13));soil=mat('rose soil',(.22,.15,.10));stone=mat('dressed limestone',(.54,.47,.35));side=mat('stone bevel',(.31,.26,.18));bronze=mat('low bronze border',(.37,.27,.13))
path=mat('native paving',(.61,.59,.52));joint=mat('paving seams',(.36,.37,.34))
leaf=mat('green leaves',(.043,.315,.067));stem=mat('stem',(.012,.128,.048));heart=mat('gold cup interior',(1.,.694,.032))
colors=[mat('rose swatch '+str(i),c)for i,c in enumerate([(.62,.075,.13),(.49,.043,.09),(.75,.22,.22),(.86,.61,.43)])]
def box(b,y0,y1,m):
 w,e,n,s=b
 if e<=w or s<=n:return
 p=native((w+e)/2,(y0+y1)/2,(n+s)/2)
 bpy.ops.mesh.primitive_cube_add(size=1,location=p);o=bpy.context.object;o.scale=(e-w,s-n,y1-y0);o.data.materials.append(m)
def surface(name,verts,faces,m):
 me=bpy.data.meshes.new(name);me.from_pydata(verts,[],faces);me.update();o=bpy.data.objects.new(name,me);bpy.context.collection.objects.link(o);me.materials.append(m)
def plant(x,z,u,turn,color):
 root=native(x,.065,z)
 def radial(a):return Vector((math.cos(a),math.sin(a),0))
 for j in range(6):
  axis=radial(turn+math.tau*j/6);cross=Vector((-axis.y,axis.x,0))
  le=.426 if j%2==0 else .354;rise=.209 if j%2==0 else .432
  tip=root+u*(axis*le+Vector((0,0,rise)));mid=root.lerp(tip,.56)+Vector((0,0,.087*u))
  ridge=mid+Vector((0,0,.067*u));p=[root,mid-cross*.136*u,tip,mid+cross*.136*u,ridge]
  surface('actual folded rosette leaf',p,[(0,1,4),(1,2,4),(2,3,4),(3,0,4)],leaf)
 for j,h in enumerate([.426,.609,.738]):
  a=turn+math.tau*j/3;axis=radial(a);head=root+u*(axis*.208+Vector((0,0,h)))
  direction=head-root;side_v=Vector((0,0,1)).cross(direction).normalized()
  if side_v.length<.01:side_v=Vector((1,0,0))
  other=direction.normalized().cross(side_v);verts=[q+(side_v*math.cos(k*math.tau/3)+other*math.sin(k*math.tau/3))*u*.026 for q in (root,head)for k in range(3)]
  surface('stem',verts,[(k,(k+1)%3,(k+1)%3+3,k+3)for k in range(3)],stem)
  rim=[]
  for k in range(6):
   direction=radial(a+math.tau*k/6);r=.144 if k%2==0 else .207;rise=.133 if k%2==0 else .221
   rim.append((head+direction*u*.029,head+(direction*r+Vector((0,0,rise)))*u))
  verts=[q for pair in rim for q in pair]
  surface('faceted flower cup',verts,[(2*k,2*k+1,2*((k+1)%6)+1,2*((k+1)%6))for k in range(6)],color)
  surface('cup interior',[head+Vector((0,0,.108*u))]+[v[1]for v in rim],[(0,k+1,(k+1)%6+1)for k in range(6)],heart)
for (x,z),role in sorted(roles.items()):
 b=[x,x+2,z,z+2]
 if role=='walk':
  box(b,-.06,-.003,joint)
  for j in range(2):
   for i in range(2):
    box((x+i+.022,x+i+.978,z+j+.022,z+j+.978),-.002,0.,path)
  continue
 box(b,-.06,0.,turf)
 exp=[roles.get(q)!=role for q in [(x,z-2),(x+2,z),(x,z+2),(x-2,z)]]
 if role=='curb':
  ns=z+(.06 if exp[0]else 0);ss=z+2-(.06 if exp[2]else 0)
  box((x+1-.28,x+1+.28,ns,ss),0.,.12,stone);box((x+1-.075,x+1+.075,ns,ss),.12,.34,bronze)
  for n in (ns+.13,ss-.13):box((x+1-.12,x+1+.12,n-.10,n+.10),.08,.41,bronze)
  continue
 w,e,n,s=(x+(.07 if exp[3]else 0),x+2-(.07 if exp[1]else 0),z+(.07 if exp[0]else 0),z+2-(.07 if exp[2]else 0))
 box((w,e,n,s),0.,.065,soil)
 for show,lo_x,lo_z,hor in [(exp[0],w,n,True),(exp[2],w,s-.18,True),(exp[3],w,n+(.18 if exp[0]else 0),False),(exp[1],e-.18,n+(.18 if exp[0]else 0),False)]:
  if not show:continue
  length=(e-w if hor else s-lo_z-(.18 if exp[2]else 0));count=math.ceil(length*1.6)
  for j in range(count):
   a=length*j/count+.016;d=length*(j+1)/count-.016
   bb=(lo_x+a,lo_x+d,lo_z,lo_z+.18)if hor else(lo_x,lo_x+.18,lo_z+a,lo_z+d)
   box(bb,-.015,.14,side);box((bb[0]+.018,bb[1]-.018,bb[2]+.018,bb[3]-.018),.14,.185,stone)
 long_z=(not exp[0]or not exp[2])and exp[1]and exp[3]
 seed=(x*23^z*71)%19
 for i in range(2):
  along=-.39 if i==0 else .39;across=-.12 if (seed+i)%2==0 else .12
  color=colors[3 if (seed+i)%7==0 else(seed+i)%3]
  plant(x+1+(across if long_z else along),z+1+(along if long_z else across),.68,seed*1.137+i*2.1,color)
for at,power,size in [((1,-7,14),1800,10),((-8,-1,8),1100,8),((8,7,9),1500,8)]:
 bpy.ops.object.light_add(type='AREA',location=at);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;look(o,(0,0,0))
bpy.ops.object.camera_add(location=(6,-20,18));cam=bpy.context.object;cam.data.type='ORTHO';cam.data.ortho_scale=19.5;look(cam,(-1,0,0))
scene=bpy.context.scene;scene.camera=cam;scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=24;scene.cycles.use_denoising=True;scene.render.threads_mode='FIXED';scene.render.threads=4
scene.world.use_nodes=True;scene.world.node_tree.nodes['Background'].inputs[0].default_value=(.15,.18,.20,1);scene.world.node_tree.nodes['Background'].inputs[1].default_value=.75
scene.render.resolution_x=960;scene.render.resolution_y=740;scene.render.resolution_percentage=100;scene.view_settings.view_transform='AgX'
floor=mat('studio backing',(.09,.105,.11));box((54,82,46,74),-.18,-.07,floor)
scene.render.filepath=str(out/'parterre-source-studio.png');bpy.ops.render.render(write_still=True)
