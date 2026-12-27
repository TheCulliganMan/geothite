"""Editable native art authoring: blender -b -t 8 --python-exit-code 1 -P build-mirage-family.py."""
import bpy, bmesh, math, json, os, collections
from mathutils import Vector
from math import sin,cos,pi,sqrt
ROOT=os.path.dirname(os.path.abspath(__file__)); OUT=os.path.join(ROOT,'output')
os.makedirs(OUT,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
parts=[]; species_objects={}; material={}
WHITE=(1,0,0); AMBER=(0,1,0); VIOLET=(0,0,1); INK=(0,0,0)
palettes={'loomlet':[(255,255,255),(172,172,222),(65,74,148),(0,0,0)],'inverveil':[(255,255,255),(172,197,255),(74,57,148),(0,0,0)]}
def mix(a,b,t): return tuple(x+(y-x)*max(0,min(1,t)) for x,y in zip(a,b))
def V(p):return Vector((p[0]/100,-p[2]/100,p[1]/100))
def native(p):return [round(p.x*100,6),round(p.z*100,6),round(-p.y*100,6)]
def lin(s):s=s/255;return s/12.92 if s<=.04045 else ((s+.055)/1.055)**2.4
def mat(species,glass):
 key=species,glass
 if key in material:return material[key]
 m=bpy.data.materials.new(species+(' reflected optical sheen' if glass else ' mirage current'));m.use_nodes=True
 nt=m.node_tree;n=nt.nodes;link=nt.links.new
 bs=n.get('Principled BSDF');bs.inputs['Roughness'].default_value=.32 if glass else .52
 bs.inputs['Coat Weight'].default_value=.22 if glass else .06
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
 if species=='inverveil':
  n=max(10,round(n*.86));m=max(12,round(m*.86))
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
def mirage(s,upper):
 # Optical inversion: genuine broad reflected diamond/flame plane.
 # The narrow body below remains distinct in silhouette. A lozenge
 # cross section produces faceted yet organic planes on both faces.
 def reflect(t,a):
  f=sin(a);x=cos(a);w=(max(0,1-abs(2*t-1))**(.67 if upper else .82));r=35 if upper else 24
  # Flatten front/back surfaces, pronounced pointed bottom/crest.
  zz=16.5*math.copysign(abs(f)**.48,f)*sin(pi*t)**.5
  yy=56+43*t+w*(7*abs(x)+4*x)
  px=w*r*math.copysign(abs(x)**.78,x)
  stripe=max(0,1-13*abs(t-.23));shine=max(0,1-15*abs(t-.79+.13*x))
  c=mix(AMBER,VIOLET,stripe);c=mix(c,WHITE,.75*shine)
  # subtle dark rim conveys refracted outline, not a separate mask.
  c=mix(c,VIOLET,.23*max(0,(abs(x)-.68)*3))
  return (px,yy,zz),c
 loft(s,'two-level reflected spectral diamond' if upper else 'small hovering distorted reflected flame','head',reflect,40,44,True)
 # Wavy narrow shimmering inversion connection — genuine space around
 # it between upper face and small grounded current body.
 def column(t,a):
  f=sin(a);x=cos(a);r=sqrt(max(0,sin(pi*t)))*(4+2*cos(23*t))
  p=(6*sin(11*t)+x*r,11+65*t,f*r)
  c=mix(AMBER,WHITE,.54+.18*max(0,f))
  return p,c
 loft(s,'narrow undulating refraction link','body',column,36,24,True)
 # Base real body is a low dark current; source original size, not
 # floating humanoid body or an unrelated vortex creature.
 def pool(t,a):
  q=sin(pi*t)**.68;u=cos(a);v=sin(a)
  width=31 if upper else 18
  x=width*q*u;y=17-12*cos(pi*t);z=-4+14*q*v
  angle=math.radians(-11);px=x*cos(angle)-(y-17)*sin(angle);py=x*sin(angle)+(y-17)*cos(angle)+17
  c=mix(VIOLET,AMBER,.23*max(0,v)*max(0,min(1,(t-.25)*2)))
  return (px,py,z),c
 loft(s,'dark real low mirage pool','body',pool,28,36,True)
 # Curved thin spectral ribbons, with flattened angular edges.
 def ribbon(name,j,base,tip,width,depth,bend,color,n=26,m=22):
  base=Vector(base);tip=Vector(tip);axis=(tip-base).normalized();U=axis.cross(Vector((0,0,1)))
  if U.length<.01:U=axis.cross(Vector((0,1,0)))
  U.normalize();W=axis.cross(U).normalized();B=Vector(bend);B-=axis*B.dot(axis)
  def f(t,a):
   u=cos(a);v=sin(a);q=sin(pi*t)**.64
   p=base.lerp(tip,t)+B*q+U*u*width*q*(1-.18*t)+W*depth*q*math.copysign(abs(v)**.52,v)
   crest=max(0,1-abs(u)*4);c=mix(color,WHITE,.22*crest*max(0,v));c=mix(c,VIOLET,.22*abs(u)**5)
   return tuple(p),c
  return loft(s,name,j,f,n,m,True)
 for sign in (-1,1):
  lr='left' if sign<0 else 'right';crest='crest' if sign<0 else 'crest_right';arm=lr;tip='tip_'+lr;foot='foot_'+lr
  # Original art has unusual long slanted dark spectral eye glyphs.
  # Preserve native lid/focus/edge track, but avoid generic googly eyes.
  ell(s,'sloping spectral eye glyph '+lr,'lid_0',(sign*10,78,16.0),(5.9,9,2.0),VIOLET,sign*30 if upper else sign*24,True,False,n=20,m=24)
  ell(s,'animated hollow gaze '+lr,'focus_0',(sign*10,78,17.5),(4.0,6.5,1.1),VIOLET,sign*30 if upper else sign*24,False,False,n=14,m=18)
  ell(s,'dim spectral reflected eye glint '+lr,'focus_0',(sign*10-sign*.9,80.1,18.45),(.7,1.4,.5),AMBER,sign*24,False,False,n=10,m=14)
  ell(s,'moving eye edge '+lr,'edge_0',(sign*10,83,17.0),(5,1.1,1.1),VIOLET,sign*30,False,False,n=12,m=16)
  if upper:
   ell(s,'angled spectral brow '+lr,'brow_'+lr,(sign*11,84,13),(8,2,4),VIOLET,sign*24,False,False,n=12,m=18)
  # Native reflective strata: younger one narrow pair, upper three
  # true alternating pairs of broad white/dark rays.
  for i in range(3 if upper else 1):
   w=56-i*4 if upper else 21
   ribbon('long stepped reflected light plane '+lr+str(i),'head',(0,76-10*i,-1),(w*sign,96-11*i,1),6,7,(sign*2,-3,2),AMBER,n=30,m=24)
   if upper:ribbon('dark underside of reflected plane '+lr+str(i),'head',(0,72-10*i,-2),(w*sign,92-11*i,0),5,5,(sign*1,-3,-1),VIOLET,n=28,m=22)
  xx=3*sign if upper else 21+5*sign
  ribbon('crest distorted refraction tip '+lr,crest,(4*sign,72,0),(xx,107,-7),9,8,(sign*2,2,-4),AMBER,n=28,m=24)
  # Small low-body curved undertow appendages exact original rest
  # source positions and foot bindings.
  def undertow(t,a):
   f=sin(a);u=cos(a);q=sin(pi*t)**.59;c0=cos(3*a+7*t)
   p=(sign*(36*t-3),24-21*t+q*(1.5-10*sign*u),-3+15*t+q*(12*f+4*c0))
   c=mix(VIOLET,AMBER,.58*(.5+.5*c0)**4)
   return p,c
  loft(s,'low spreading undertow foot '+lr,foot,undertow,28,30,True)
  if upper:
   # Separate arm and tip, broad curled two-part lower current, same
   # physical pivot roots and elbow/wrist ownership from native code.
   ribbon('lower current arm '+lr,arm,(sign*2,19,-4),(sign*52,22,4),13,12,(sign*1,8,-3),AMBER,n=34,m=28)
   ribbon('lower curled current wrist '+lr,tip,(sign*27,23,-2),(sign*58,12,15),10,8,(sign*3,9,4),VIOLET,n=32,m=26)
for s,upper in [('loomlet',False),('inverveil',True)]:mirage(s,upper)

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
 # Float/small real body native bounds normalized by Model::finish.
with open(os.path.join(OUT,'mirage-family.json'),'w')as f:json.dump({'schema':1,'parts':parts},f,separators=(',',':'))
with open(os.path.join(OUT,'validation.json'),'w')as f:json.dump(summary,f,indent=2)
# editable source, same native centerline coordinates; separately isolated collections.
for s,obs in species_objects.items():
 c=bpy.data.collections.new(s);bpy.context.scene.collection.children.link(c)
 for ob in obs:
  for old in list(ob.users_collection):old.objects.unlink(ob)
  c.objects.link(ob)
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT,'mirage-family.blend'))
# studio render of EXACT evaluated meshes (no replacement image); camera three-quarter views.
scene=bpy.context.scene;scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=64;scene.cycles.use_denoising=False
scene.render.resolution_x=720;scene.render.resolution_y=584;scene.render.resolution_percentage=100
scene.world.color=(.35,.35,.35);scene.view_settings.view_transform='Standard';scene.view_settings.exposure=-.8
bpy.ops.object.camera_add();cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=1.95
def target(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
for pos,power,size in [((2,-3,4),420,3),((-3,-1,2),225,3),((1,3,3),300,2)]:
 bpy.ops.object.light_add(type='AREA',location=pos);l=bpy.context.object;l.data.energy=power;l.data.shape='DISK';l.data.size=size;target(l,(0,0,.35))
for s,obs in species_objects.items():
 for t,oo in species_objects.items():
  for ob in oo:ob.hide_render=(s!=t)
 cam.data.ortho_scale=1.56 if s=='loomlet' else 1.92
 for label,loc in [('front',(2.3,-3.2,1.8)),('rear',(-2.6,3.4,1.7))]:
  cam.location=loc;target(cam,(0,.02,.54));scene.render.filepath=os.path.join(OUT,s+'-'+label+'.png');bpy.ops.render.render(write_still=True)
print(json.dumps(summary,indent=2))
