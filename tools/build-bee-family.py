"""Editable native art authoring: blender -b -t 8 --python-exit-code 1 -P build-bee-family.py."""
import bpy, bmesh, math, json, os, collections, sys
from mathutils import Vector
from math import sin,cos,pi,sqrt
ROOT=os.path.dirname(os.path.abspath(__file__)); OUT=os.path.join(ROOT,'output')
os.makedirs(OUT,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
parts=[]; species_objects={}; material={}
WHITE=(1,0,0); AMBER=(0,1,0); VIOLET=(0,0,1); INK=(0,0,0)
palettes={'rustlebee':[(255,255,255),(238,189,41),(82,57,32),(0,0,0)],'patchebee':[(255,255,255),(205,106,41),(41,82,106),(0,0,0)],'rivetqueen':[(255,255,255),(222,65,32),(123,164,180),(0,0,0)]}
def mix(a,b,t): return tuple(x+(y-x)*max(0,min(1,t)) for x,y in zip(a,b))
def V(p):return Vector((p[0]/100,-p[2]/100,p[1]/100))
def native(p):return [round(p.x*100,6),round(p.z*100,6),round(-p.y*100,6)]
def lin(s):s=s/255;return s/12.92 if s<=.04045 else ((s+.055)/1.055)**2.4
def mat(species,glass):
 key=species,glass
 if key in material:return material[key]
 m=bpy.data.materials.new(species+(' wax plate' if glass else ' bumblebee fur and membrane'));m.use_nodes=True
 nt=m.node_tree;n=nt.nodes;link=nt.links.new
 bs=n.get('Principled BSDF');bs.inputs['Roughness'].default_value=.35 if glass else .72
 bs.inputs['Coat Weight'].default_value=.20 if glass else .02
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
 if species=='rivetqueen' and 'veined ' not in name:
  n=max(10,round(n*.76));m=max(12,round(m*.76))
 elif species=='patchebee' and 'veined ' not in name:
  n=max(10,round(n*.83));m=max(12,round(m*.83))
 elif species=='rustlebee' and 'veined ' not in name:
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
def bee(s,stage):
 worker=stage==1;queen=stage==3;width=32 if queen else 24;span=78 if queen else 57 if worker else 65
 # Actual rusty-patched bee abdomen: segmented continuous curved chitin
 # or wax armor, yellow/orange/red pigment exposed between dark rings.
 def ab(t,a):
  x=cos(a);up=sin(a);band=t+.042*up
  seam=max(0,min(1,(band-.22)*22,(.38-band)*22),min(1,(band-.57)*22,(.72-band)*22))
  patch=.38<t<.59 and abs(x)>.74 and up>0
  q=sqrt(max(0,sin(pi*t)))*(.93+.15*t+.065*seam)
  if worker:q*=1+.022*cos(12*a+4*t)*cos(35*t)
  p=(width*q*x,39-7*t+16*t*(1-t)+width*q*up,20-75*t)
  c=mix(AMBER,VIOLET,0 if patch else max(seam,max(0,min(1,(t-.91)*15))))
  c=mix(c,WHITE,.12*max(0,up)*max(0,1-abs(x))*max(0,1-seam))
  return p,c
 loft(s,'rusty patch striped abdomen' if worker else 'wax plated ring abdomen','body',ab,38,40,not worker)
 tube(s,'tapered small stinger','body',[(0,36,-45,0,0),(0,33,-52,8,6),(0,27,-66,0,0)],VIOLET,n=16,m=14)
 def thorax(t,a):
  u=cos(a);f=sin(a);q=sin(pi*t)**.79;rib=cos(20*a+10*t)*cos(14*pi*t)
  x=23*q*u*(1+.035*rib if worker else 1);y=46-22*cos(pi*t);z=11+24*q*f
  c=mix(VIOLET,AMBER if worker else WHITE,max(0,min(1,(t-.18)*2))*max(0,min(1,(f+.18)*2)))
  return (x,y,z),c
 loft(s,'furry bumblebee thorax and pale shoulder mantle','body',thorax,30,36)
 ell(s,'dark bumblebee cranium','head',(0,60,30),(21,19,20),VIOLET,shade=False,n=22,m=28)
 ell(s,'worker creamy muzzle' if worker else 'plated bee lower face','head',(0,51,43),(14,10,8),WHITE if worker else VIOLET,shade=False,n=16,m=20)
 ell(s,'articulated small mouth seam','jaw',(0,48,50),(7,3,3),INK,shade=False,n=10,m=16)
 ell(s,'articulated chin','jaw',(0,45,48),(7,3,5),WHITE if worker else VIOLET,shade=False,n=10,m=16)
 def blade(name,j,base,tip,width,depth,bend,c=WHITE,wing=False,n=24,m=20):
  base=Vector(base);tip=Vector(tip);axis=(tip-base).normalized();U=axis.cross(Vector((0,0,1)))
  if U.length<.01:U=axis.cross(Vector((0,1,0)))
  U.normalize();W=U.cross(axis);B=Vector(bend);B-=axis*B.dot(axis)
  def f(t,a):
   u=cos(a);v=sin(a);q=sin(pi*t)**(.59 if wing else .75)
   w=width*q*(.6+.65*t if wing else 1-.2*t)
   mid=max(0,1-6*abs(u));mesh=max(0,1-8*abs(t-.55-.23*u))
   p=base.lerp(tip,t)+B*q+U*u*w+W*q*(v*depth*(.8-.38*t)+.4*mid*max(0,v))
   pigment=c
   if wing:
    # Separately articulated wax-veined membranes, opaque native pale
    # pigments with actual venation and slightly raised veins.
    p+=W*max(0,v)*q*.35*max(mid,mesh)
    pigment=mix(WHITE,AMBER,(.32 if worker else .74)*max(mid if t<.72 else 0,mesh))
    pigment=mix(pigment,VIOLET,.10*max(0,(abs(u)-.93)*14))
   else:pigment=mix(c,WHITE,.11*mid)
   return tuple(p),pigment
  return loft(s,name,j,f,n,m)
 if queen:
  tube(s,'queen crown central hardened wax horn','head',[(0,72,36,0,0),(0,78,38,10,8),(0,95,41,0,0)],AMBER,n=20,m=16)
  ell(s,'queen white crown rivet','head',(0,79,44),(3,4,2),WHITE,shade=False,n=10,m=14)
 for sign in (-1,1):
  lr='left' if sign<0 else 'right';arm=lr;tip='tip_'+lr;crest='crest' if sign<0 else 'crest_right'
  ell(s,'white sclera '+lr,'lid_0',(sign*10,61,46),(7,10,4),WHITE,shade=False,n=14,m=18)
  ell(s,'recessed iris '+lr,'lid_0',(sign*10,61,49),(5.3,7.5,3),AMBER if worker else VIOLET,shade=False,n=12,m=16)
  ell(s,'animated focused pupil '+lr,'focus_0',(sign*10,61.4,51.4),(3.6,6.2 if worker else 5.1,1.8),INK,shade=False,n=12,m=16)
  ell(s,'eye gleam '+lr,'focus_0',(sign*10-1.1,63.6,52.9),(1.1,1.45,.65),WHITE,shade=False,n=10,m=12)
  ell(s,'moving eye edge '+lr,'edge_0',(sign*10,67.7,50),(5.2,.9,1.2),VIOLET,shade=False,n=10,m=12)
  ell(s,'articulated brow '+lr,'brow_'+lr,(sign*10,71 if worker else 69,44),(8,3,5),AMBER if queen else VIOLET,sign*(5 if worker else 22),shade=False,n=12,m=16)
  tube(s,'slender bee club antenna '+lr,crest,[(sign*7,72,28,0,0),(sign*13,88,31,3,2.5),(sign*20,91,37,2,2),(sign*22,92,37,0,0)],VIOLET,n=18,m=14)
  ell(s,'gold or red antenna club '+lr,crest,(sign*20,91,37),(5,5,5),AMBER,shade=False,n=12,m=16)
  if worker:
   ell(s,'worker golden cheek patch '+lr,'head',(sign*15,53,43),(5,3,4),AMBER,shade=False,n=10,m=14)
   for i in range(3):blade('layered furry worker ruff '+lr+str(i),'body',(sign*12,62,19),(sign*(28-3*i),55-7*i,25),7,6,(sign,1,1),AMBER,n=16,m=14)
  else:
   tube(s,'small wax mandible '+lr,'jaw',[(sign*10,47,45,0,0),(sign*8,45,49,4,3),(sign*5,42,54,0,0)],AMBER,n=14,m=12)
  rise=87 if worker else 94 if queen else 90
  blade('veined inner bee wing '+lr,arm,(sign*8,48,2),(sign*(span-13),rise,-17),13 if worker else 16,3.6,(-sign*4,5,1),WHITE,True,n=32,m=26)
  blade('veined outer bee wing '+lr,tip,(sign*10,46,2),(sign*span,66 if queen else 61,-23 if worker else -31),11,3.4,(sign*5,7,1),WHITE,True,n=30,m=24)
  ell(s,'rusty patch wax plate '+lr,'body',(sign*(width-1),42,-16),(5,12,12),AMBER,sign*23,True,False,n=14,m=18)
  if worker:
   blade('gold head fringe '+lr,'head',(sign*4,70,44),(sign*15,75,27),4,4,(sign,1,0),AMBER,n=14,m=12)
   ell(s,'white thorax side tuft '+lr,'body',(sign*16,57,5),(10,10,13),WHITE,shade=False,n=14,m=18)
   ell(s,'worker leg pollen pannier '+lr,'foot_'+lr,(sign*22,20,21),(6,7,6),AMBER,shade=False,n=12,m=16)
  else:
   blade('mature plated forehead stripe '+lr,'head',(0,63,50),(sign*19,75,35),5,5,(sign,1,0),AMBER if queen else WHITE,n=18,m=14)
   ell(s,'mature cheek armor '+lr,'head',(sign*19,62,30),(5,12,11),AMBER,sign*8,True,False,n=14,m=18)
   ell(s,'mature white cheek rivet '+lr,'head',(sign*22,65,34),(3,3,3),WHITE,shade=False,n=10,m=12)
   ell(s,'rear carapace armor '+lr,'body',(sign*12,44,-44),(9,11,7),VIOLET,shade=False,n=14,m=18,glass=True)
   ell(s,'rear carapace rivet '+lr,'body',(sign*12,46,-50),(3,3,3),WHITE,shade=False,n=10,m=12)
   hand=(sign*31,29,41)
   tube(s,'plated forelimb shield base '+lr,'body',[(sign*13,45,15,0,0),(sign*21,38,28,7,6),(*hand,0,0)],VIOLET,n=18,m=14)
   ell(s,'broad wax shield forelimb '+lr,'body',hand,(11,10,12),VIOLET,shade=False,n=16,m=20,glass=True)
   ell(s,'orange or red forelimb armor insert '+lr,'body',(sign*30,32,46),(12,6,8),AMBER,sign*12,True,False,n=14,m=18)
   ell(s,'white forelimb rivet '+lr,'body',(sign*29,35,51),(3,3,3),WHITE,shade=False,n=10,m=12)
   for i in (-1,1):
    tube(s,'paired wax repair claw '+lr+str(i),'body',[(sign*31+i*7,31,43,0,0),(sign*31+i*6,27,51,5,4),(sign*31+i*5,21,60,0,0)],AMBER,n=14,m=12)
   for i in (-1,0,1):
    ell(s,'hard wax abdomen rivet '+lr+str(i),'body',(sign*(width+3-2*i*i),38+i*6,-14+i*10),(4,4,4),WHITE,shade=False,n=10,m=14)
  if queen:
   tube(s,'queen side crown horn '+lr,'head',[(sign*11,75,32,0,0),(sign*13,80,34,6,5),(sign*17,90,37,0,0)],AMBER,n=16,m=12)
   ell(s,'queen heavy side armor shell '+lr,'body',(sign*22,44,-28),(15,20,18),VIOLET,-sign*30,True,False,n=20,m=24)
   ell(s,'queen red side armor insert '+lr,'body',(sign*23,45,-40),(11,14,7),AMBER,-sign*30,True,False,n=16,m=20)
   ell(s,'queen raised shell rivet '+lr,'body',(sign*23,48,-46),(4,4,3),WHITE,shade=False,n=10,m=14)
  # Six source-authenticated tripod limbs. Preserve opposite ownership
  # of the middle limb and exact original ground contacts.
  for i in (-1,0,1):
   joint='hind_'+lr if i==-1 else 'foot_'+ (lr if i==1 else ('right' if lr=='left' else 'left'))
   spread=width+7;knee=(sign*(spread-8),22,i*21);toe=(sign*spread,4,i*28)
   tube(s,'six-legged bumblebee limb '+lr+str(i),joint,[(sign*7,36,i*12,0,0),(sign*13,29,i*16,5,4),(*knee,4,4),(toe[0],5,toe[2],2.3,2.3),(*toe,0,0)],VIOLET,n=20,m=14)
   ell(s,'tarsus '+lr+str(i),joint,toe,(4,4,6),VIOLET,shade=False,n=10,m=14)
   for claw in (-1,1):
    tube(s,'tiny gripping toe '+lr+str(i)+str(claw),joint,[(toe[0],5,toe[2]+2,0,0),(toe[0]+claw*2,3,toe[2]+5,1.6,1.5),(toe[0]+3*claw,1,toe[2]+9,0,0)],VIOLET,n=12,m=12)
for s,stage in [('rustlebee',1),('patchebee',2),('rivetqueen',3)]:bee(s,stage)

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
 # Native Model::finish authoritative original ground bounds.
sys.path.insert(0,ROOT)
from rivetqueen_plates import apply_rivetqueen_plates
apply_rivetqueen_plates(parts)
# Keep the editable Blender preview exactly aligned with exported sculpt.
queen_parts={p['name']:p for p in parts if p['species']=='rivetqueen'}
for ob in species_objects['rivetqueen']:
 p=queen_parts[ob['part']]
 for i,(v,w) in enumerate(zip(p['positions'],p['pigments'])):
  ob.data.vertices[i].co=V(v)
  ob.data.color_attributes['NativePigmentWeights'].data[i].color=(*w,1)
  ob.data.color_attributes['PreviewColor'].data[i].color=(*(sum(lin(palettes['rivetqueen'][j][k])*w[j] for j in range(3)) for k in range(3)),1)
 ob.data.update()
with open(os.path.join(OUT,'bee-family.json'),'w')as f:json.dump({'schema':1,'parts':parts},f,separators=(',',':'))
with open(os.path.join(OUT,'validation.json'),'w')as f:json.dump(summary,f,indent=2)
# editable source, same native centerline coordinates; separately isolated collections.
for s,obs in species_objects.items():
 c=bpy.data.collections.new(s);bpy.context.scene.collection.children.link(c)
 for ob in obs:
  for old in list(ob.users_collection):old.objects.unlink(ob)
  c.objects.link(ob)
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT,'bee-family.blend'))
# studio render of EXACT evaluated meshes (no replacement image); camera three-quarter views.
scene=bpy.context.scene;scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=64;scene.cycles.use_denoising=False
scene.render.resolution_x=720;scene.render.resolution_y=584;scene.render.resolution_percentage=100
scene.world.color=(.35,.35,.35);scene.view_settings.view_transform='Standard';scene.view_settings.exposure=-.90
bpy.ops.object.camera_add();cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=1.95
def target(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
for pos,power,size in [((2,-3,4),420,3),((-3,-1,2),225,3),((1,3,3),300,2)]:
 bpy.ops.object.light_add(type='AREA',location=pos);l=bpy.context.object;l.data.energy=power;l.data.shape='DISK';l.data.size=size;target(l,(0,0,.35))
for s,obs in species_objects.items():
 for t,oo in species_objects.items():
  for ob in oo:ob.hide_render=(s!=t)
 cam.data.ortho_scale=1.74 if s=='rustlebee' else 1.94 if s=='patchebee' else 2.13
 for label,loc in [('front',(2.3,-3.2,1.8)),('rear',(-2.6,3.4,1.7))]:
  cam.location=loc;target(cam,(0,.04,.52));scene.render.filepath=os.path.join(OUT,s+'-'+label+'.png');bpy.ops.render.render(write_still=True)
print(json.dumps(summary,indent=2))
