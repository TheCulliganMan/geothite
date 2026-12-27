"""Editable native art authoring: blender -b -t 8 --python-exit-code 1 -P build-lure-family.py."""
import bpy, bmesh, math, json, os, collections
from mathutils import Vector
from math import sin,cos,pi,sqrt
ROOT=os.path.dirname(os.path.abspath(__file__)); OUT=os.path.join(ROOT,'output')
os.makedirs(OUT,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
parts=[]; species_objects={}; material={}
WHITE=(1,0,0); AMBER=(0,1,0); VIOLET=(0,0,1); INK=(0,0,0)
palettes={'trollure':[(255,255,255),(230,139,65),(41,82,131),(0,0,0)],'crappeller':[(255,255,255),(246,189,82),(32,98,139),(0,0,0)]}
def mix(a,b,t): return tuple(x+(y-x)*max(0,min(1,t)) for x,y in zip(a,b))
def V(p):return Vector((p[0]/100,-p[2]/100,p[1]/100))
def native(p):return [round(p.x*100,6),round(p.z*100,6),round(-p.y*100,6)]
def lin(s):s=s/255;return s/12.92 if s<=.04045 else ((s+.055)/1.055)**2.4
def mat(species,glass):
 key=species,glass
 if key in material:return material[key]
 m=bpy.data.materials.new(species+(' enamel' if glass else ' plated steel'));m.use_nodes=True
 nt=m.node_tree;n=nt.nodes;link=nt.links.new
 bs=n.get('Principled BSDF');bs.inputs['Roughness'].default_value=.30 if glass else .26
 bs.inputs['Coat Weight'].default_value=.38 if glass else .25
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
 if species=='crappeller':
  n=max(10,round(n*0.91));m=max(12,round(m*0.91))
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
def lure(s,stage):
 adult=stage==3;depth=18+5*stage;height=11+6*stage
 # Continuous painted stamped lure housing; rounded oval with flattened
 # lower keel, sculpted panel edging and asymmetric native mottled paint.
 def shell(name,joint,center,radii,face=False):
  def f(t,a):
   # from posterior to anterior, tapered closed lobe
   q=sin(pi*t)**.76;u=cos(a);v=sin(a);long=-cos(pi*t)
   fluting=1+.012*cos(12*a)*q
   x=radii[0]*q*u*fluting
   y=radii[1]*q*v*(.90 if v<0 else 1.04)
   z=radii[2]*long
   stripe=(.18-abs(v-.32*long))*8
   saddle=(v+.24*sin(long*9)-.64)*7
   if face:
    w=mix(AMBER,WHITE,max(0,min(1,(v-.46-.32*abs(u))*5)))
    w=mix(w,VIOLET,max(0,min(1,(-v-.18)*4)))
   else:
    w=mix(VIOLET,AMBER,max(0,min(1,max(saddle,stripe*.76))))
    if adult:
     # gold crappie mottling, constrained to upper flanks
     fleck=cos(11*long+2*sin(4*a))*cos(7*a-2*long)
     w=mix(w,AMBER,max(0,min(1,(fleck-.35)*3))*max(0,min(1,(v+.4)*1.4))*.84)
   w=mix(w,WHITE,.24*max(0,(-u-.55)*2)**2*max(0,v)**2)
   return (center[0]+x,center[1]+y,center[2]+z),w
  loft(s,name,joint,f,36,44,True)
 shell('painted pressed spinner lure hull','body',(0,43,0),(depth,height,22+stage*8))
 shell('sculpted painted lure cheek and snout','head',(0,43,17),(depth-1,height-1,23),True)
 # Real dimensional inset amber iris/gaze; preserve source lid/focus edge.
 sp=10+stage*2
 for sign in (-1,1):
  lr='left' if sign<0 else 'right'
  ell(s,'painted lure white eye socket '+lr,'lid_0',(sign*sp,46,33),(9,10,8),WHITE,shade=False)
  ell(s,'amber iris inset '+lr,'lid_0',(sign*sp,46,39),(6.7,8,3.8),AMBER,shade=False)
  ell(s,'animated dark gaze '+lr,'focus_0',(sign*sp,46.4,41),(4.3,6.5,2.5),INK,shade=False)
  ell(s,'eye catchlight '+lr,'focus_0',(sign*sp-1.25,48.6,43.1),(1.25,1.75,.7),WHITE,shade=False,n=10,m=14)
  ell(s,'dark eyelid metal edge '+lr,'edge_0',(sign*sp,53,39),(6.5,1.1,1.6),VIOLET,shade=False)
 # tapered beak and mouth, same jaw pivot (35,30).
 tube(s,'tapered lure nose','head',[(0,39,31,0,0),(0,39,34,8,5),(0,39,40,5,3),(0,39,44+3*stage,0,0)],AMBER)
 zz=44+3*stage;width=7+stage;dep=14+3*stage
 def lip(t,a):
  rr=sin(pi*t);x=cos(pi*t);fr=sin(a);up=cos(a);thick=max(2.7,min(6,width*.32));arc=x*x
  p=(x*width,35+3*arc+thick*(up-.24)*rr,zz-dep*(.53+arc*.42-.53*fr*rr))
  return p,mix(AMBER,INK,max(0,min(1,(up-.04)*5)))
 loft(s,'curved smiling articulated lure lip','jaw',lip,26,24)
 for sign in (-1,1):
  lr='left' if sign<0 else 'right';joint='foot_'+lr
  # Fluted metal pectoral spoon, not a generic soft fish fan.
  base=Vector((sign*10,41,7));end=Vector((sign*(40+stage*8),24-stage*4,-8));axis=(end-base).normalized();U=axis.cross(Vector((0,1,0))).normalized();W=U.cross(axis)
  def spinner(t,a):
   q=sin(pi*t)**.79;u=cos(a);v=sin(a);fan=(11+stage)*(.45+1.24*t)
   p=base.lerp(end,t)+q*(U*(u*fan)+W*(v*(5.5-3.7*t)+1.4*(1-u*u))+Vector((0,0,5)))
   gold=max(0,min(1,(t+.22*abs(u)-.68)*7))
   w=mix(VIOLET,AMBER,gold);w=mix(w,WHITE,.86*max(0,min(1,(abs(u)-.84)*7))*max(.45,v))
   return tuple(p),w
  loft(s,'shaped metal pectoral spoon '+lr,joint,spinner,30,28,True)
  ell(s,'spinner hinge rivet '+lr,joint,(sign*(19+stage*6),28-stage,-1),(4,4,3),AMBER,glass=True,shade=False)
  # Curved gill cover is a shallow articulated metal stamping.
  hh=9+3*stage
  def gill(t,a):
   rr=sin(pi*t);v=cos(pi*t);fr=sin(a);side=cos(a);sweep=(v*v+.24*v)*hh
   p=(sign*(depth-1-4*v*v-2.8*rr*fr)+6*side*rr,43-v*hh,13+.72*sweep+10*fr*rr)
   w=mix(AMBER,VIOLET,max(0,min(1,(.03-fr)*4)));w=mix(w,INK,.79*max(0,min(1,(-fr-.54)*5)))
   return p,w
  loft(s,'pressed operculum metal cover '+lr,joint,gill,28,24,True)
  ell(s,'gold flank inset rivet '+lr,'body',(sign*(depth-3),46,-11),(4,7,7),AMBER,glass=True,shade=False)
  if adult:
   ell(s,'adult dorsal shoulder plate '+lr,'body',(sign*21,55,-24),(6,13,7),AMBER,glass=True,shade=False)
   tube(s,'adult broad painted chrome flank flange '+lr,'body',[(sign*12,61,9,0,0),(sign*10,60,0,11,6),(sign*8,55,-22,7,4),(sign*6,53,-32,0,0)],AMBER)
 # Crown blade: true shallow domed spoon stamping, tilted to show
 # blue enamel with white silver bevel, gold edge. Native crest pivot.
 crown=65+6*stage
 tube(s,'crown spinner hinged stem','crest',[(0,54,3,0,0),(0,59,3,5,5),(0,crown-3,0,4,4),(0,crown,0,0,0)],VIOLET)
 def crownblade(t,a):
  q=sin(pi*t)**.76;u=cos(a);v=sin(a)
  # broad rounded spoon, convex/concave faces in one solid.
  dx=(16+stage*5)*q*u;dy=8.5*cos(pi*t)+2.2*q*(1-u*u);z=15*q*v
  angle=math.radians(23);x=dx*cos(angle)-dy*sin(angle);y=dx*sin(angle)+dy*cos(angle)
  rim=max(0,min(1,(abs(u)-.76)*5));w=mix(VIOLET,AMBER,rim);w=mix(w,WHITE,.92*max(0,min(1,(abs(u)-.88)*8)))
  w=mix(w,WHITE,.65*math.exp(-((t-.35)/.12)**4-((v-.72)/.28)**4))
  return (x,crown+y,z),w
 loft(s,'convex painted crown spinner spoon','crest',crownblade,38,44,True)
 # Eyelet loop with narrow split seam; genus-zero closed tubing rather
 # than impossible torus topology in runtime.
 ringy=52+stage*5
 ctr=[]
 for i in range(11):
  t=i/10;th=(t-.5)*5.1;x=6.5*sin(th);y=cos(th);rad=0 if i in (0,10) else 2.8;ctr.append((x,ringy+4+8*y,24-y,rad,rad))
 tube(s,'split metal line eyelet','head',ctr,AMBER,n=40,m=16)
 # Tail swivel, asymmetric native tail positions/animation pivots,
 # actual distinct hooked tines with curved continuously tapered shafts.
 def tail(t,a):
  q=sin(pi*t)**.5;v=sin(a);u=cos(a)
  p=(35*t+q*u*(13-9*t),42+3*t+q*v*(13-9*t),-13-39*t)
  wrap=max(0,min(1,cos(t*6*pi)*2))
  w=mix(VIOLET,AMBER,wrap);w=mix(w,WHITE,.54*max(0,v)**4)
  return p,w
 loft(s,'segmented swivel neck with wrapped paint bands','right',tail,36,28,True)
 ell(s,'tail swivel brass bearing','right',(30,45,-47),(8,8,8),AMBER,glass=True,shade=False)
 for i in range(stage):
  delta=[0,1,-1][i];hh=46+delta*16
  # Continuous J-shaped hook, distinct individual treble hook stems.
  ctr=[(32,45,-49,0,0),(39,45+delta*5,-54,4,4),(49,hh,-59,3.5,3.5),(57,hh,-62,3,3)]
  for j in range(1,11):
   t=j/10;a=t*2.54;x=57+14*sin(a);y=hh+12*(1-cos(a));z=-62-5*sin(a)
   rad=3.2-.8*t;ctr.append((x,y,z,rad,rad))
  ctr.extend([(60,hh+21,-57,2.4,2.0),(55,hh+23,-55,0,0)])
  tube(s,'separate curved hook tine '+str(i),'tip_right',ctr,VIOLET,n=48,m=20)
  # Bright narrow reflected tip and return tooth remain on native hook owner.
  tube(s,'silver hook tip '+str(i),'tip_right',[(65,hh+18,-63,0,0),(62,hh+20,-60,2.6,2.5),(58,hh+22,-57,1.7,1.7),(55,hh+23,-55,0,0)],WHITE,n=18,m=14)
  tube(s,'inner hook barb '+str(i),'tip_right',[(62,hh+20,-60,0,0),(64,hh+17,-61,2.3,2.2),(65,hh+13,-61,0,0)],VIOLET,n=16,m=14)
for s,stage in [('trollure',2),('crappeller',3)]:lure(s,stage)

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
 # Native Model::finish normalizes hovering lures against source bounding min.
with open(os.path.join(OUT,'lure-family.json'),'w')as f:json.dump({'schema':1,'parts':parts},f,separators=(',',':'))
with open(os.path.join(OUT,'validation.json'),'w')as f:json.dump(summary,f,indent=2)
# editable source, same native centerline coordinates; separately isolated collections.
for s,obs in species_objects.items():
 c=bpy.data.collections.new(s);bpy.context.scene.collection.children.link(c)
 for ob in obs:
  for old in list(ob.users_collection):old.objects.unlink(ob)
  c.objects.link(ob)
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT,'lure-family.blend'))
# studio render of EXACT evaluated meshes (no replacement image); camera three-quarter views.
scene=bpy.context.scene;scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=64;scene.cycles.use_denoising=False
scene.render.resolution_x=720;scene.render.resolution_y=584;scene.render.resolution_percentage=100
scene.world.color=(.35,.35,.35);scene.view_settings.view_transform='Standard'
bpy.ops.object.camera_add();cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=1.95
def target(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
for pos,power,size in [((2,-3,4),420,3),((-3,-1,2),225,3),((1,3,3),300,2)]:
 bpy.ops.object.light_add(type='AREA',location=pos);l=bpy.context.object;l.data.energy=power;l.data.shape='DISK';l.data.size=size;target(l,(0,0,.35))
for s,obs in species_objects.items():
 if s not in ('crappeller',): continue
 for t,oo in species_objects.items():
  for ob in oo:ob.hide_render=(s!=t)
 cam.data.ortho_scale=1.90 if s=='trollure' else 2.13
 for label,loc in [('front',(2.3,-3.2,1.8)),('rear',(-2.6,3.4,1.7))]:
  cam.location=loc;target(cam,(.14,.10,.49));scene.render.filepath=os.path.join(OUT,s+'-'+label+'.png');bpy.ops.render.render(write_still=True)
print(json.dumps(summary,indent=2))
