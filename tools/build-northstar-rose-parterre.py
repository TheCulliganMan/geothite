"""Northstar original formal rose hedge: compact clipped parterre planting.
Blender CPU author/export; source-normalized footprint ±.5; no external art."""
from pathlib import Path
import bpy, sys, random, math, json
from mathutils import Vector
from math import sin,cos,pi,tau
OUT=Path(sys.argv[sys.argv.index('--')+1]).resolve();OUT.mkdir(parents=True,exist_ok=True)
V=lambda x,y,z:Vector((x,y,z))
Z=V(0,0,1)
def rgba(c,brightness=1):return [min(1,max(0,k*brightness)) for k in c]+[1.]
class Model:
 def __init__(self):self.p=[];self.c=[];self.f=[]
 def v(self,p,c):i=len(self.p);self.p.append(tuple(p));self.c.append(c);return i
 def tri(self,a,b,c):self.f.append((a,b,c))
 def quad(self,a,b,c,d):self.tri(a,b,c);self.tri(a,c,d)
 def surface(self,points,colors):
  ids=[self.v(p,c)for p,c in zip(points,colors)]
  for j in range(1,len(ids)-1):self.tri(ids[0],ids[j],ids[j+1])
def outline(a):
 # Squared-off, subtly scalloped clipped rose bed, not nine spheres.
 c,s=cos(a),sin(a)
 r=1.+.025*sin(9*a+.5)+.016*cos(13*a)
 return V(.445*math.copysign(abs(c)**.52,c)*r,.445*math.copysign(abs(s)**.52,s)*r,0)
def leaf(m,root,axis,L,w,col):
 side=Z.cross(axis)
 if side.length<.05:side=V(1,0,0)
 side.normalize();n=axis.cross(side).normalized()
 # Tiny actual folded oval leaves, smooth matte pigment across central vein.
 p=root+axis*L*.43
 ring=[root,p+side*w,root+axis*L,p-side*w]
 ids=[m.v(x,rgba(col,.88+.14*(j%2)))for j,x in enumerate(ring)]
 top=m.v(p+n*L*.10,rgba(col,1.07));low=m.v(p-n*L*.045,rgba(col,.69))
 for j in range(4):
  m.tri(top,ids[(j+1)%4],ids[j]);m.tri(low,ids[j],ids[(j+1)%4])
def twig(m,a,b,r,col):
 d=(b-a).normalized();u=Z.cross(d)
 if u.length<.001:u=V(1,0,0)
 u.normalize();v=d.cross(u)
 i=[m.v(a+(u*cos(j*tau/3)+v*sin(j*tau/3))*r,rgba(col,.83))for j in range(3)]
 k=[m.v(b+(u*cos(j*tau/3)+v*sin(j*tau/3))*r*.48,rgba(col,1.15))for j in range(3)]
 for j in range(3):m.quad(i[j],i[(j+1)%3],k[(j+1)%3],k[j])
def rose(m,root,phase,r,col):
 # Five curled overlapping petals around one smaller inner whorl.
 for ring,scale in [(0,1.),(1,.58)]:
  for j in range(5):
   a=phase+j*tau/5+ring*.65;d=V(cos(a),sin(a),0);side=Z.cross(d)
   p=root+Z*(.003+.008*ring)
   points=[p+d*r*.17,p+d*r*.55*scale-side*r*.42*scale+Z*r*.26,
           p+d*r*scale+Z*r*.43,p+d*r*.55*scale+side*r*.42*scale+Z*r*.26]
   colors=[rgba(col,.68+ring*.12),rgba(col,.98),rgba(col,1.10),rgba(col,.87)]
   m.surface(points,colors);m.surface(list(reversed(points)),[rgba(col,.66)]*4)
 # Low warm pollen center, not a yellow ball.
 a=[m.v(root+V(cos(i*tau/6)*r*.23,sin(i*tau/6)*r*.23,r*.35),rgba([.73,.39,.12]))for i in range(6)]
 q=m.v(root+Z*r*.47,rgba([.88,.59,.26]))
 for i in range(6):m.tri(q,a[i],a[(i+1)%6])
def build(winter):
 rng=random.Random(761);m=Model()
 # Low shadowed interior below an interlocking clipped crown. No visible
 # broad flat cushion and no 3x3 spherical ornaments.
 rings=[]
 for rad,z in [(1.,.014),(.88,.055)]:
  loop=[]
  for i in range(40):
   a=i*tau/40;p=outline(a)*rad;p.z=z
   loop.append(m.v(p,rgba([.041,.13,.037] if not winter else [.055,.14,.10],.85+.15*rng.random())))
  if rings:
   prev=rings[-1]
   for i in range(40):m.quad(prev[i],prev[(i+1)%40],loop[(i+1)%40],loop[i])
  rings.append(loop)
 q=m.v(V(0,0,.075),rgba([.052,.15,.044]))
 for j in range(40):m.tri(rings[-1][j],rings[-1][(j+1)%40],q)
 clusters=[]
 # Overlapping uneven foliar tuft clumps, not independent round fruit.
 # 23 native low layered shrubby boughs across the plot.
 for j in range(5):
  for i in range(5):
   if (i,j) in [(0,0),(4,4)]:continue
   x=(i-2)*.157+rng.uniform(-.033,.033);y=(j-2)*.157+rng.uniform(-.033,.033)
   r=rng.uniform(.104,.143);r=min(r,.485-max(abs(x),abs(y)))
   h=rng.uniform(.148,.218)+.012*(1-min(1,abs(x)+abs(y)))
   phase=rng.random()*tau;clusters.append((x,y,r,h,phase))
   # Closed, asymmetric leaf-cluster lobes with scalloped edges and
   # uneven height. Understorey is dark, sunlit tips are richer.
   rings=[];n=8
   for row,(rz,height) in enumerate([(.82,.035),(1.,h*.49),(.79,h*.83)]):
    loop=[]
    for k in range(n):
     a=phase+k*tau/n;rr=rz*r*(.88+.14*sin(a*3+phase)+.10*cos(a*5))
     p=V(x+cos(a)*rr,y+sin(a)*rr,height+.009*sin(a*4+phase))
     p.x=max(-.485,min(.485,p.x));p.y=max(-.485,min(.485,p.y))
     leaf_c=[.064,.218,.047] if row<2 else [.104,.293,.076]
     if winter:
      q=(.06 if row==0 else .16 if row==1 else .57)*(.58+.42*rng.random())
      leaf_c=[a*(1-q)+b*q for a,b in zip([.07,.19,.135],[.77,.87,.91])]
     loop.append(m.v(p,rgba(leaf_c,.74+.27*rng.random())))
    if rings:
     prev=rings[-1]
     for k in range(n):m.quad(prev[k],prev[(k+1)%n],loop[(k+1)%n],loop[k])
    rings.append(loop)
   crown=V(x+r*.06*cos(phase),y+r*.08*sin(phase),h)
   q=m.v(crown,rgba([.132,.31,.09] if not winter else [.49,.63,.64]))
   for k in range(n):m.tri(rings[-1][k],rings[-1][(k+1)%n],q)
   # A handful of actual individual folded leaves across the silhouette
   # conceal the geometry seams and catch small side highlights.
   for k in range(9):
    a=phase+k*tau/9+rng.uniform(-.24,.24);rr=r*rng.uniform(.35,.70) if k<6 else r*rng.uniform(.84,.97)
    p=V(x+rr*cos(a),y+rr*sin(a),h*rng.uniform(.84,.97) if k<6 else h*rng.uniform(.45,.70))
    d=V(cos(a+rng.uniform(-.8,.8)),sin(a+rng.uniform(-.8,.8)),rng.uniform(-.18,.35)).normalized()
    length=rng.uniform(.052,.073)
    if abs(p.x)+length>.49 or abs(p.y)+length>.49 or p.z+length>.28:continue
    c=[.104,.318,.072] if k%3 else [.15,.36,.082]
    if winter:
     q=(.26+.42*rng.random()) if k<6 else .05+.20*rng.random();c=[a*(1-q)+b*q for a,b in zip([.08,.22,.15],[.79,.88,.92])]
    leaf(m,p,d,length,length*.31,c)
 # Flower clusters nest on the actual shrubby branch crowns. Original
 # petals are small and selectively warm, leaving variety between clumps.
 if not winter:
  for i,(x,y,r,h,a) in enumerate(clusters):
   if i%3==0:continue
   p=V(x+r*.24*cos(a),y+r*.24*sin(a),h+.005)
   col=[.67,.035,.10] if i%4 else [.78,.14,.24]
   if i==13:col=[.85,.62,.42]
   rose(m,p,a,.029+rng.random()*.005,col)
 return m
def material(name):
 m=bpy.data.materials.new(name);m.use_nodes=True;n=m.node_tree.nodes.new('ShaderNodeVertexColor');n.layer_name='Paint';b=m.node_tree.nodes.get('Principled BSDF');m.node_tree.links.new(n.outputs['Color'],b.inputs['Base Color']);b.inputs['Roughness'].default_value=.92;return m
def obj(name,m,x=0):
 mesh=bpy.data.meshes.new(name);mesh.from_pydata(m.p,[],m.f);mesh.update()
 o=bpy.data.objects.new(name,mesh);bpy.context.collection.objects.link(o);o.location.x=x
 paint=mesh.color_attributes.new(name='Paint',type='FLOAT_COLOR',domain='POINT')
 for i,c in enumerate(m.c):paint.data[i].color=c
 for f in mesh.polygons:f.use_smooth=True
 mesh.materials.append(material(name+' pigment'));return o
def export(name,m):
 o=obj(name,m);mesh=o.data;mesh.calc_loop_triangles()
 out={"positions":[[round(v.co.x,7),round(v.co.z,7),round(-v.co.y,7)]for v in mesh.vertices],
      "normals":[[round(v.normal.normalized().x,7),round(v.normal.normalized().z,7),round(-v.normal.normalized().y,7)]for v in mesh.vertices],
      "colors":[[round(c,6)for c in v.color]for v in mesh.color_attributes['Paint'].data],
      "indices":[int(i)for tri in mesh.loop_triangles for i in tri.vertices]}
 (OUT/(name+'.mesh.json')).write_text(json.dumps(out,separators=(',',':')))
 print(name,len(out['positions']),len(out['indices'])//3)
 bpy.data.objects.remove(o,do_unlink=True)
def reset():
 bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
def look(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
def base(x):
 bpy.ops.mesh.primitive_cube_add(size=1,location=(x,0,-.04));o=bpy.context.object;o.scale=(1.04,1.04,.08)
 mat=bpy.data.materials.new('warm limestone');mat.diffuse_color=(.45,.37,.25,1);o.data.materials.append(mat)
reset();summer=build(False);winter=build(True)
export('rose_parterre',summer);export('rose_parterre_winter',winter)
# Equal footprint studio: existing balls, new green and new winter.
for ii,x in enumerate([-1.18,0,1.18]):
 base(x)
 if ii==0:
  for j in range(3):
   for k in range(3):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=8,ring_count=8,radius=1,location=(x+(k-1)*.30,(j-1)*.30,.085))
    o=bpy.context.object;o.scale=(.148,.148,.132)
    mat=bpy.data.materials.new('legacy hedge sphere');mat.diffuse_color=(.09,.27,.10,1);o.data.materials.append(mat)
 elif ii==1:obj('native living rose hedge',summer,x)
 else:obj('native snow hedge',winter,x)
scene=bpy.context.scene;scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=24;scene.cycles.use_denoising=True
scene.render.threads_mode='FIXED';scene.render.threads=4;scene.world.color=(.20,.20,.20);scene.view_settings.view_transform='AgX'
bpy.ops.mesh.primitive_plane_add(size=100,location=(0,0,-.083));o=bpy.context.object;mat=bpy.data.materials.new('slate ground');mat.diffuse_color=(.11,.14,.16,1);o.data.materials.append(mat)
for at,power,size in [((1,-4,6),500,4),((-4,1,4),275,3),((2,3,4),350,5)]:
 bpy.ops.object.light_add(type='AREA',location=at);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;look(o,(0,0,.05))
bpy.ops.object.camera_add(location=(0,-5,4.1));cam=bpy.context.object;look(cam,(0,0,.03));cam.data.type='ORTHO';cam.data.ortho_scale=4.1;scene.camera=cam
scene.render.resolution_x=1250;scene.render.resolution_y=650;scene.render.resolution_percentage=100
bpy.ops.wm.save_as_mainfile(filepath=str(OUT/'rose-parterre.blend'))
scene.render.filepath=str(OUT/'rose-parterre-studio.png');bpy.ops.render.render(write_still=True)
