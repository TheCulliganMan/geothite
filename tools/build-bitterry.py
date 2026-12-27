"""Editable native art authoring: blender -b -t 8 --python-exit-code 1 -P build-bitterry.py."""
import bpy, bmesh, math, json, os, collections
from mathutils import Vector
from math import sin,cos,pi,sqrt
ROOT=os.path.dirname(os.path.abspath(__file__)); OUT=os.path.join(ROOT,'output')
os.makedirs(OUT,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
parts=[]; species_objects={}; material={}
WHITE=(1,0,0); AMBER=(0,1,0); VIOLET=(0,0,1); INK=(0,0,0)
palettes={'bitterry':[(255,255,255),(255,74,189),(24,106,49),(0,0,0)]}
def mix(a,b,t): return tuple(x+(y-x)*max(0,min(1,t)) for x,y in zip(a,b))
def V(p):return Vector((p[0]/100,-p[2]/100,p[1]/100))
def native(p):return [round(p.x*100,6),round(p.z*100,6),round(-p.y*100,6)]
def lin(s):s=s/255;return s/12.92 if s<=.04045 else ((s+.055)/1.055)**2.4
def mat(species,glass):
 key=species,glass
 if key in material:return material[key]
 m=bpy.data.materials.new(species+(' ripe berry skin' if glass else ' broad green foliage'));m.use_nodes=True
 nt=m.node_tree;n=nt.nodes;link=nt.links.new
 bs=n.get('Principled BSDF');bs.inputs['Roughness'].default_value=.31 if glass else .73
 bs.inputs['Coat Weight'].default_value=.24 if glass else .02
 vc=n.new('ShaderNodeVertexColor');vc.layer_name='PreviewColor'
 link(vc.outputs['Color'],bs.inputs['Base Color']);material[key]=m;return m
def mesh(species,name,joint,verts,faces,weights,glass=False):
 mesh=bpy.data.meshes.new(name);mesh.from_pydata([V(p) for p in verts],[],faces);mesh.update()
 bm=bmesh.new();bm.from_mesh(mesh);bmesh.ops.recalc_face_normals(bm,faces=bm.faces);bm.to_mesh(mesh);bm.free()
 a=mesh.color_attributes.new(name='NativePigmentWeights',type='FLOAT_COLOR',domain='POINT');b=mesh.color_attributes.new(name='PreviewColor',type='FLOAT_COLOR',domain='POINT')
 for i,w in enumerate(weights):
  a.data[i].color=(*w,1);b.data[i].color=(*(sum(lin(palettes[species][j][k])*w[j] for j in range(3)) for k in range(3)),1)
 for f in mesh.polygons:f.use_smooth=True
 ob=bpy.data.objects.new(species+' | '+name,mesh);bpy.context.collection.objects.link(ob);ob.data.materials.append(mat(species,glass));ob['species']=species;ob['joint']=joint;ob['part']=name;species_objects.setdefault(species,[]).append(ob)
 return ob
def loft(species,name,joint,fn,n=24,m=32,glass=False):
 if 'ripe glossy warning berry' not in name:
  n=max(10,round(n*.82));m=max(12,round(m*.82))
 else:
  n=max(10,round(n*.88));m=max(12,round(m*.88))
 vertices=[];weights=[];faces=[]
 for k in range(n+1):
  for j in range(1 if k in (0,n) else m):
   p,w=fn(k/n,2*pi*j/m);vertices.append(p);weights.append(w)
 for j in range(m):faces.append((0,1+(j+1)%m,1+j))
 for k in range(n-2):
  a=1+k*m;b=a+m
  for j in range(m):faces.append((a+j,a+(j+1)%m,b+(j+1)%m,b+j))
 a=1+(n-2)*m;z=len(vertices)-1
 for j in range(m):faces.append((a+j,a+(j+1)%m,z))
 return mesh(species,name,joint,vertices,faces,weights,glass)
def ell(s,name,j,c,r,color=VIOLET,tilt=0,glass=False,shade=True,n=14,m=18):
 def f(t,a):
  dx=r[0]*sin(pi*t)*cos(a);dz=r[2]*sin(pi*t)*sin(a);dy=-r[1]*cos(pi*t)
  q=math.radians(tilt);x=dx*cos(q)-dy*sin(q);y=dx*sin(q)+dy*cos(q)
  w=color
  if shade and color==VIOLET:w=mix(VIOLET,INK,.44*max(0,-dy/r[1])**2);w=mix(w,AMBER,.16*max(0,dy/r[1])**3)
  return (c[0]+x,c[1]+y,c[2]+dz),w
 return loft(s,name,j,f,n,m,glass)
def tube(s,name,j,controls,color=VIOLET,n=24,m=14,ridge=0):
 # smoothly interpolated centerline / asymmetric tapered cross-section; sealed end poles.
 def sample(t):
  k=min(len(controls)-2,int(t*(len(controls)-1)));u=t*(len(controls)-1)-k
  p0=controls[max(0,k-1)];p1=controls[k];p2=controls[k+1];p3=controls[min(len(controls)-1,k+2)]
  return [0.5*((2*b)+(-a+c)*u+(2*a-5*b+4*c-d)*u*u+(-a+3*b-3*c+d)*u*u*u) for a,b,c,d in zip(p0,p1,p2,p3)]
 def f(t,a):
  x,y,z,rx,ry=sample(t);p=Vector((x,y,z));tangent=Vector(sample(min(1,t+.001))[:3])-Vector(sample(max(0,t-.001))[:3]);tangent.normalize()
  U=tangent.cross(Vector((0,1,0)))
  if U.length<.01:U=tangent.cross(Vector((1,0,0)))
  U.normalize();W=tangent.cross(U).normalized()
  gain=1+ridge*cos(t*pi*8);rx=max(.001,rx)*gain;ry=max(.001,ry)*gain
  if t in (0,1):q=p
  else:q=p+U*(rx*cos(a))+W*(ry*sin(a))
  w=color
  if color==VIOLET:w=mix(VIOLET,INK,.32*max(0,-sin(a))+.18*max(0,cos(t*pi*8))**7)
  elif color==AMBER:w=mix(AMBER,VIOLET,.22*max(0,-sin(a)))
  return tuple(q),w
 return loft(s,name,j,f,n,m)
def bitterry(s):
 # Broad low concealed woody plant head with leaf-like ridges
 # and native original core size. Stern face is below decoy berries.
 def trunk(t,a):
  f=sin(a);u=cos(a);q=sin(pi*t)**.72
  rib=cos(8*a+9*t);grit=cos(19*a+12*t)*cos(22*t)
  p=(35*q*u*(1+.03*rib+.015*grit),11+38*t,1+27*q*f*(1+.02*rib))
  c=mix(VIOLET,INK,.26*max(0,-rib)**4);c=mix(c,AMBER,.07*max(0,f)*max(0,t-.4))
  return p,c
 loft(s,'low concealed ridged berry shrub trunk','head',trunk,34,42)
 def leaf(name,j,base,tip,width,depth,bend,n=24,m=22,c=VIOLET):
  base=Vector(base);tip=Vector(tip);axis=(tip-base).normalized();U=axis.cross(Vector((0,0,1)))
  if U.length<.01:U=axis.cross(Vector((0,1,0)))
  U.normalize();W=U.cross(axis).normalized();B=Vector(bend);B-=axis*B.dot(axis)
  def f(t,a):
   u=cos(a);v=sin(a);q=sin(pi*t)**.70;lobe=1+.10*cos(9*pi*t)
   mid=max(0,1-6*abs(u));branch=(.5+.5*cos(23*t-8*abs(u)))**6
   p=base.lerp(tip,t)+B*q+U*u*width*q*lobe+W*q*(v*depth*(.91-.32*t)+1.15*mid*max(0,v)+.45*branch*max(0,v))
   w=mix(c,WHITE,.14*max(mid,.6*branch));w=mix(w,INK,.23*abs(u)**5)
   return tuple(p),w
  return loft(s,name,j,f,n,m)
 # Five genuine dark-pink glossy deception berries, each with
 # dimensional calyx and rough subtle lenticels. No food-container
 # design or invented real-world poisonous preparation.
 centers=[(0,80,0),(-21,61,0),(21,61,0),(0,57,20),(0,56,-19)]
 for i,(x,y,z) in enumerate(centers):
  # Supporting branch from same CREST owner, berry group sways intact.
  tube(s,'supporting woody fruit petiole '+str(i),'crest',[(0,42,1,0,0),(x*.60,48,z*.62,4,4),(x,y-10,z,3,3),(x,y-6,z,0,0)],VIOLET,n=18,m=14)
  def fruit(t,a):
   f=sin(a);u=cos(a);span=sin(pi*t);h=cos(pi*t);ridge=cos(5*a+.1*x)
   r=span*(20+.86*ridge+.35*cos(15*a+7*t))
   p=(x+r*u,y-h*(17+4*span),z+r*f)
   shine=max(0,1-((t-.64)*8)**2-((u+.37)*4)**2)
   fleck=(.5+.5*cos(15*a+7*t))**8*(.5+.5*sin(29*t+a))**6
   # Source deepening near bottom with subtle dark stippled seed skin,
   # not a flat globe.
   c=mix(AMBER,VIOLET,.48*fleck+.30*max(0,.38-t)*2);c=mix(c,WHITE,.88*shine)
   return p,c
  loft(s,'actual ripe glossy warning berry '+str(i),'crest',fruit,34,34,True)
  # 4 little leaves form star-shaped calyx, exact source paired blades
  # plus two shorter attached midrib lobes. Native CREST owner.
  for sign in (-1,1):
   leaf('berry calyx leaf '+str(i)+str(sign),'crest',(x,y+12,z),(x+14*sign,y+24,z+4),4.5,2.7,(0,1,1),18,16)
   leaf('short berry calyx lobe '+str(i)+str(sign),'crest',(x,y+13,z),(x+3*sign,y+23,z+10*sign),3.4,2,(0,1,1),16,14)
  ell(s,'small fruit calyx crown '+str(i),'crest',(x,y+15,z),(3.2,2.2,3.2),VIOLET,shade=False,n=10,m=14)
 # Stern low eyes visible under foliage in source. Dynamic native
 # eye track, slanted angular white sclera, dark concealed pupils.
 y=31;z=26
 for sign in (-1,1):
  lr='left' if sign<0 else 'right';arm=lr;foot='foot_'+lr
  ell(s,'angled concealed ivory eye '+lr,'lid_0',(13*sign,y,z-2),(9,6,4),WHITE,sign*32,shade=False,n=16,m=20)
  ell(s,'stern dark green eye iris '+lr,'lid_0',(12*sign,y,z+2),(6.1,6,2.6),VIOLET,sign*20,shade=False,n=14,m=18)
  ell(s,'animated focused berry shrub pupil '+lr,'focus_0',(12.4*sign,y+.2,z+4.2),(3.5,4.7,1.7),INK,sign*18,shade=False,n=12,m=16)
  ell(s,'small pupil glint '+lr,'focus_0',(12.4*sign-.85,y+1.5,z+5.65),(.8,1.1,.5),WHITE,shade=False,n=10,m=14)
  ell(s,'sharp moving eyelid '+lr,'edge_0',(12*sign,y+4.5,z+3),(7.0,1.8,1.4),VIOLET,sign*35,shade=False,n=12,m=16)
  # Wide layered branch-leaf arms hide face from some angles, while
  # upper native eyes remain readable from front.
  leaf('broad front shielding serrated foliage '+lr,arm,(sign*14,42,2),(sign*53,21,10),12,9,(sign*3,3,5),30,26)
  for i in (-1,1):
   leaf('second layered broad leaf fan '+lr+str(i),arm,(0,51,10*i),(sign*47,31,32*i),10,8,(sign*4,3,5*i),28,24)
  tube(s,'rooted woody plant leg '+lr,foot,[(sign*12,23,1,0,0),(sign*16,17,5,8,7),(sign*20,7,9,0,0)],VIOLET,n=18,m=16)
  # Source sprite pink root ends blended with green original foot.
  def root(t,a):
   f=sin(a);u=cos(a);q=sin(pi*t)**.65;dx=11*q*u;z0=16*q*f;angle=math.radians(25*sign)
   p=(sign*21+dx*cos(angle)+z0*sin(angle),8-8*cos(pi*t),9-dx*sin(angle)+z0*cos(angle))
   c=mix(VIOLET,AMBER,.85*max(0,min(1,(f+.4)*1.5))*max(0,min(1,(.83-t)*1.7)))
   return p,c
  loft(s,'planted berry-colored root foot '+lr,foot,root,24,28)
 ell(s,'small hidden berry creature mouth','jaw',(0,20,26),(5,2.2,2.2),INK,shade=False,n=12,m=18)
 ell(s,'moving lower mouth lip','jaw',(0,17.8,27.5),(3,1.3,1.6),VIOLET,shade=False,n=10,m=14)
bitterry('bitterry')

# Evaluate EXACT Blender geometry to native format; certify closed, orientable, manifold parts.
dg=bpy.context.evaluated_depsgraph_get();summary={}
for s,obs in species_objects.items():
 rec=[]
 for ob in obs:
  ev=ob.evaluated_get(dg);me=ev.to_mesh();me.calc_loop_triangles()
  P=[native(v.co) for v in me.vertices];N=[[round(v.normal.x,7),round(v.normal.z,7),round(-v.normal.y,7)] for v in me.vertices];W=[[round(float(c),7) for c in a.color[:3]] for a in me.color_attributes['NativePigmentWeights'].data];I=[i for tri in me.loop_triangles for i in tri.vertices]
  # runtime topology contract and edge incidence, signed volumes, nonempty area.
  edges=collections.Counter();volume=0
  for ia,ib,ic in zip(I[::3],I[1::3],I[2::3]):
   for a,b in ((ia,ib),(ib,ic),(ic,ia)):edges[tuple(sorted((a,b)))]+=1
   v0,v1,v2=map(Vector,[P[ia],P[ib],P[ic]]);assert (v1-v0).cross(v2-v0).length>1e-7,(s,ob.name,'degenerate')
   volume+=v0.dot(v1.cross(v2))/6
  assert len(I)==6*(len(P)-2) and set(edges.values())=={2} and volume>0,(s,ob.name,volume)
  assert all(abs(Vector(n).length-1)<1e-4 for n in N)
  assert all(all(0<=v<=1 for v in w) and sum(w)<=1.00001 for w in W)
  part=dict(species=s,name=ob['part'],joint=ob['joint'],positions=P,normals=N,pigments=W,indices=I);parts.append(part);rec.append(part);ev.to_mesh_clear()
 allp=[p for v in rec for p in v['positions']]
 summary[s]={'parts':len(rec),'vertices':len(allp),'triangles':sum(len(p['indices'])//3 for p in rec),'bounds_min':[min(p[i] for p in allp) for i in range(3)],'bounds_max':[max(p[i] for p in allp) for i in range(3)],'joint_counts':dict(collections.Counter(p['joint'] for p in rec))}
 # Native planted foot y0 preserved.
with open(os.path.join(OUT,'bitterry.json'),'w')as f:json.dump({'schema':1,'parts':parts},f,separators=(',',':'))
with open(os.path.join(OUT,'validation.json'),'w')as f:json.dump(summary,f,indent=2)
# editable source, same native centerline coordinates; separately isolated collections.
for s,obs in species_objects.items():
 c=bpy.data.collections.new(s);bpy.context.scene.collection.children.link(c)
 for ob in obs:
  for old in list(ob.users_collection):old.objects.unlink(ob)
  c.objects.link(ob)
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT,'bitterry.blend'))
# studio render of EXACT evaluated meshes (no replacement image); camera three-quarter views.
scene=bpy.context.scene;scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=64;scene.cycles.use_denoising=False
scene.render.resolution_x=720;scene.render.resolution_y=584;scene.render.resolution_percentage=100
scene.world.color=(.35,.35,.35);scene.view_settings.view_transform='Standard';scene.view_settings.exposure=-.75
bpy.ops.object.camera_add();cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=1.95
def target(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
for pos,power,size in [((2,-3,4),420,3),((-3,-1,2),225,3),((1,3,3),300,2)]:
 bpy.ops.object.light_add(type='AREA',location=pos);l=bpy.context.object;l.data.energy=power;l.data.shape='DISK';l.data.size=size;target(l,(0,0,.35))
for s,obs in species_objects.items():
 for t,oo in species_objects.items():
  for ob in oo:ob.hide_render=(s!=t)
 cam.data.ortho_scale=1.98
 for label,loc in [('front',(2.3,-3.2,1.8)),('rear',(-2.6,3.4,1.7))]:
  cam.location=loc;target(cam,(0,.03,.54));scene.render.filepath=os.path.join(OUT,s+'-'+label+'.png');bpy.ops.render.render(write_still=True)
print(json.dumps(summary,indent=2))
