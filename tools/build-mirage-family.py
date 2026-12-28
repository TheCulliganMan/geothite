"""Editable native art authoring: blender -b -t 8 --python-exit-code 1 -P build-mirage-family.py."""
import bpy, bmesh, math, json, os, collections
from mathutils import Vector
from math import sin,cos,pi,sqrt
ROOT=os.path.dirname(os.path.abspath(__file__)); OUT=os.path.abspath(__import__('sys').argv[__import__('sys').argv.index('--')+1]) if '--' in __import__('sys').argv else os.path.join(ROOT,'output')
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
 bs=n.get('Principled BSDF');bs.inputs['Roughness'].default_value=(.50 if species=='inverveil' else .32) if glass else .52
 bs.inputs['Coat Weight'].default_value=(.05 if species=='inverveil' else .22) if glass else .06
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
  px,py,pz=c[0]+x,c[1]+y,c[2]+dz
  if s=='loomlet' and any(name.startswith(k) for k in ('sloping spectral','animated hollow','dim spectral','moving eye edge')):
   # Place the moving glyph on the actual curved optical surface rather
   # than a fixed plane, so the front and oblique views cannot expose
   # detached pupils or bits of eyelid poking through the head.
   def xy(t):
    q=max(.0001,1-abs(2*t-1))**.82
    u=max(-1,min(1,(px-8*sin(pi*t)*(2*t-1))/(24*q)))
    u=math.copysign(abs(u)**(1/.78),u)
    return 56+43*t+q*(7*abs(u)+4*u),u
   lo,hi=0.,1.
   for _ in range(32):
    t=(lo+hi)/2
    if xy(t)[0]<py:lo=t
    else:hi=t
   _,u=xy(t)
   front=16.5*(max(0,1-u*u)**.24)*sin(pi*t)**.5*(1-.10*abs(u))
   off=.10 if name.startswith('sloping') else .65 if name.startswith('animated') else .91 if name.startswith('dim') else .42
   pz=front+off+dz
  return (px,py,pz),w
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
  f=sin(a);x=cos(a);w=(max(0,1-abs(2*t-1))**(.93 if upper else .82));r=35 if upper else 24
  # Flatten front/back surfaces, pronounced pointed bottom/crest.
  zz=16.5*math.copysign(abs(f)**.48,f)*sin(pi*t)**.5
  if upper:
   zz*=.78
   # A pointed optical lozenge with a recessed central rim. Fill the
   # former physical gap under the projected glyphs using the actual
   # reflective plane; the gaze owners and existing glints do not move.
   if f>0:
    px0=w*r*math.copysign(abs(x)**.78,x)
    zz+=4.0*max(0,1-abs(px0)/31)**.55*max(0,1-abs(t-.47)/.43)*f**.65
  yy=56+43*t+w*(7*abs(x)+4*x)
  if upper: yy=56+51*t+w*(5*abs(x)**3)
  px=w*r*math.copysign(abs(x)**.78,x)
  if not upper:
   # One wind-swept reflected flame, not a feline head with twin ears.
   # The optical plane remains flattened, with its dark diagonal fold
   # on both front and rear from the original four-ink sprite.
   px += 8*sin(pi*t)*(2*t-1)
   zz *= 1-.10*abs(x)
  stripe=max(0,1-13*abs(t-.23));shine=max(0,1-15*abs(t-.79+.13*x))
  c=mix(AMBER,VIOLET,stripe);c=mix(c,WHITE,.75*shine)
  # subtle dark rim conveys refracted outline, not a separate mask.
  c=mix(c,VIOLET,.23*max(0,(abs(x)-.68)*3))
  if upper:
   # The original reflected diamond has a sharply readable chevron
   # across both faces. Dark edge bands outline the pale upper cap,
   # and a fine icy highlight tracks the real peaked optical geometry.
   edge=max(0,1-18*abs(t-(.28+.21*abs(x))))
   rim=max(0,(abs(x)-.68)/.32)
   ridge=max(0,1-20*abs(t-(.69+.15*abs(x))))
   # The packed rear has a dark triangular lower half rather than a
   # small wavy horizontal stripe. Both optical faces must own it.
   lower=max(0,min(1,(.48+.18*abs(x)-t)*11))
   c=mix(c,VIOLET,max(.68*edge+.52*rim*(1-edge),lower*(.82 if f<0 else .60)))
   c=mix(c,WHITE,.67*ridge*(1-lower))
  if not upper:
   fold=1 if t<.43+.22*x else 0
   c=mix(AMBER,VIOLET,.80*fold+.12*(1-fold)*abs(x)**4)
   rim=max(0,(abs(x)-.85)/.15)
   c=mix(c,VIOLET,.72*rim)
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
  if upper: y=12-7*cos(pi*t)+q*(4*abs(u)+2*u);z=-3+8*q*v
  angle=math.radians(-11);px=x*cos(angle)-(y-17)*sin(angle);py=x*sin(angle)+(y-17)*cos(angle)+17
  c=mix(VIOLET,AMBER,.23*max(0,v)*max(0,min(1,(t-.25)*2)))
  if not upper:c=mix(c,INK,.65-.23*max(0,v)*q)
  return (px,py,z),c
 loft(s,'dark real low mirage pool','body',pool,28 if not upper else 22,36 if not upper else 28,True)
 # Curved thin spectral ribbons, with flattened angular edges.
 def ribbon(name,j,base,tip,width,depth,bend,color,n=26,m=22):
  base=Vector(base);tip=Vector(tip);axis=(tip-base).normalized();U=axis.cross(Vector((0,0,1)))
  if U.length<.01:U=axis.cross(Vector((0,1,0)))
  U.normalize();W=axis.cross(U).normalized();B=Vector(bend);B-=axis*B.dot(axis)
  def f(t,a):
   u=cos(a);v=sin(a);q=sin(pi*t)**.64
   # Reflected strata are thin broad angular optical blades, not six
   # inflated lips. Preserve the native endpoint and the existing
   # crest ownership. Real sheet depth is thinner on adult strata.
   strata=upper and ('reflected light plane' in name or 'underside of reflected plane' in name)
   thick=depth*(.46 if strata else 1)
   depth_wave=q*math.copysign(abs(v)**.52,v)
   p=base.lerp(tip,t)+B*q+U*u*width*q*(1-.18*t)+W*depth*q*math.copysign(abs(v)**.52,v)
   # Preserve projected front profile and all native head anchor bounds;
   # compress only the real front/rear cross-section of the sheet.
   if strata:p.z+=W.z*(thick-depth)*depth_wave
   crest=max(0,1-abs(u)*4);c=mix(color,WHITE,.22*crest*max(0,v));c=mix(c,VIOLET,.22*abs(u)**5)
   if strata and color==AMBER:
    rim=max(0,1-abs(abs(u)-.76)*5)
    c=mix(c,WHITE,.52*rim)
   if strata and color==VIOLET:
    c=mix(c,INK,.40*max(0,-v))
   return tuple(p),c
  return loft(s,name,j,f,n,m,True)
 # Adult lift-fins are curved, flattened currents, not spherical
 # wrists. A plane-normal frame has no roll at the tight hooked tips.
 def current(name,j,controls,n=30,m=24):
  def sample(t):
   k=min(len(controls)-2,int(t*(len(controls)-1)));u=t*(len(controls)-1)-k
   a,b,c,d=[controls[max(0,k-1)],controls[k],controls[k+1],controls[min(len(controls)-1,k+2)]]
   return [.5*((2*y)+(-x+z)*u+(2*x-5*y+4*z-w)*u*u+(-x+3*y-3*z+w)*u*u*u) for x,y,z,w in zip(a,b,c,d)]
  def f(t,a):
   x,y,z,r,d=sample(t);P=Vector((x,y,z));axis=Vector(sample(min(1,t+.001))[:3])-Vector(sample(max(0,t-.001))[:3]);axis.normalize()
   U=axis.cross(Vector((0,0,1))).normalized();W=U.cross(axis).normalized()
   # The lower currents are broad flattened curling sheets. Do not
   # compress the true creature keel or its actual small eyes.
   lower_current=name.startswith(('lower current arm','lower curled current wrist'))
   d*=.48 if lower_current else 1
   r*=.73 if lower_current else 1
   q=P if t in (0,1) else P+U*(max(.001,r)*cos(a))+W*(max(.001,d)*sin(a))
   # Strong pale directional outer rim with dark underfold across the
   # swept cloth-like surface; fronts/rears both describe the real curl.
   ridge=max(0,1-abs(abs(cos(a))-.83)*4)
   w=mix(VIOLET,AMBER,.025+.56*max(0,(q.y-y)/max(1,r))+.14*ridge)
   w=mix(w,WHITE,.48*ridge*max(0,(q.y-y)/max(1,r)))
   if lower_current:
    upper_edge=max(0,(q.y-y)/max(1,r))
    w=mix(w,WHITE,.42*max(0,(upper_edge-.25)/.75)*ridge)
   return tuple(q),w
  return loft(s,name,j,f,n,m,True)
 if upper:
  # Pointed little true creature, distinct from the projected false mask.
  # Two slanted actual whites on the lower face, visible under the swept keel.
  current('true creature swept central keel','body',[(0,8,19,0,0),(0,15,14,4,4),(0,24,2,8,5),(0,36,-9,7,3),(0,40,-19,0,0)],28,22)
  for side in (-1,1):
   lr='left' if side<0 else 'right'
   ell(s,'true creature eye dark socket '+lr,'body',(side*10,15,14.5),(7.1,4.5,2.6),INK,side*-28,False,False,n=12,m=16)
   ell(s,'true creature white eye '+lr,'body',(side*11,15,16.7),(5.5,2.9,.8),WHITE,side*-28,False,False,n=12,m=16)
   ell(s,'true creature focused pupil '+lr,'body',(side*10,14.5,17.4),(1.9,2.0,.65),INK,side*-28,False,False,n=10,m=14)
 for sign in (-1,1):
  lr='left' if sign<0 else 'right';crest='crest' if sign<0 else 'crest_right';arm=lr;tip='tip_'+lr;foot='foot_'+lr
  # Original art has unusual long slanted dark spectral eye glyphs.
  # Preserve native lid/focus/edge track, but avoid generic googly eyes.
  if not upper:
   # Shallow engraved slit on a phantom projection. Existing owner and
   # animated eye hierarchy remain the same as the adult.
   ell(s,'sloping spectral eye glyph '+lr,'lid_0',(sign*10,78,14.0),(3.8,9,.68),VIOLET,sign*24,True,False,n=20,m=24)
   ell(s,'animated hollow gaze '+lr,'focus_0',(sign*10,78,14.66),(1.9,6.5,.33),INK,sign*24,False,False,n=14,m=18)
   ell(s,'dim spectral reflected eye glint '+lr,'focus_0',(sign*10-sign*.9,80.1,14.99),(.36,.7,.14),AMBER,sign*24,False,False,n=10,m=14)
   ell(s,'moving eye edge '+lr,'edge_0',(sign*10,83,14.7),(3.8,.9,.5),VIOLET,sign*30,False,False,n=12,m=16)
  else:
   ell(s,'sloping spectral eye glyph '+lr,'lid_0',(sign*10,78,16.0),((3.6,10.6,1.7) if upper else (5.9,9,2.0)),VIOLET,sign*40 if upper else sign*24,True,False,n=20,m=24)
   ell(s,'animated hollow gaze '+lr,'focus_0',(sign*10,78,17.5),((1.3,6.5,.45) if upper else (4.0,6.5,1.1)),AMBER if upper else VIOLET,sign*40 if upper else sign*24,False,False,n=14,m=18)
   ell(s,'dim spectral reflected eye glint '+lr,'focus_0',(sign*10-sign*.9,80.1,18.45),(.45,.85,.3) if upper else (.7,1.4,.5),AMBER,sign*24,False,False,n=10,m=14)
   ell(s,'moving eye edge '+lr,'edge_0',(sign*7,83,17.0),(2.1,.9,.75),VIOLET,sign*40,False,False,n=12,m=16)
  if upper:
   ell(s,'angled spectral brow '+lr,'brow_'+lr,(sign*11,84,13),(5.2,1.7,3.0),VIOLET,sign*24,False,False,n=12,m=18)
  # Native reflective strata: younger one narrow pair, upper three
  # true alternating pairs of broad white/dark rays.
  for i in range(3 if upper else 1):
   w=56-i*4 if upper else 21
   if upper: ribbon('long stepped reflected light plane '+lr+str(i),'head',(0,76-10*i,-1),(w*sign,96-11*i,1),6,7,(sign*2,-3,2),AMBER,n=30,m=24)
   else: ribbon('long stepped reflected light plane '+lr+str(i),'head',(0,76,-1),(sign*11,89,-1),4,5,(2,-3,1),AMBER,n=30,m=24)
   if upper:ribbon('dark underside of reflected plane '+lr+str(i),'head',(0,72-10*i,-2),(w*sign,92-11*i,0),5,5,(sign*1,-3,-1),VIOLET,n=28,m=22)
  xx=sign*41 if upper else 21+5*sign
  if upper:
   ribbon('crest distorted refraction tip '+lr,crest,(17*sign,72,0),(xx,105,-7),9,4,(sign*2,2,-4),AMBER,n=28,m=24)
  else:
   ribbon('crest distorted refraction tip '+lr,crest,(5 if sign<0 else 8,74,-1),(19 if sign<0 else 26,96 if sign<0 else 107,-7),4 if sign<0 else 9,3 if sign<0 else 8,(3,1,-2),AMBER,n=28,m=24)
  # Small low-body curved undertow appendages exact original rest
  # source positions and foot bindings.
  def undertow(t,a):
   f=sin(a);u=cos(a);q=sin(pi*t)**.59;c0=cos(3*a+7*t)
   p=(sign*(36*t-3),24-21*t+q*(1.5-10*sign*u),-3+15*t+q*(12*f+4*c0))
   if upper:p=(sign*(36*t-3),17-14*t+q*(.8-5*sign*u),-5+11*t+q*(6*f+2*c0))
   c=mix(VIOLET,AMBER,.58*(.5+.5*c0)**4)
   if not upper:c=mix(c,INK,.65-.40*(.5+.5*c0)**6)
   return p,c
  loft(s,'low spreading undertow foot '+lr,foot,undertow,28,30,True)
  if upper:
   # Separate arm and tip, broad curled two-part lower current, same
   # physical pivot roots and elbow/wrist ownership from native code.
   current('lower current arm '+lr,arm,[(sign*2,19,-4,0,0),(sign*12,19,-3,9,6),(sign*26,20,0,10,6),(sign*36,22,2,8,5),(sign*43,25,1,0,0)],30,24)
   current('lower curled current wrist '+lr,tip,[(sign*27,21,1,0,0),(sign*34,22,2,8,5),(sign*43,26,1,9,5),(sign*49,34,0,7,4),(sign*47,43,-1,5,3),(sign*40,46,-2,3.5,2),(sign*36,42,-2,0,0)],34,24)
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
if '--mesh-only' in __import__('sys').argv: raise SystemExit(0)
# studio render of EXACT evaluated meshes (no replacement image); camera three-quarter views.
scene=bpy.context.scene;scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=24;scene.cycles.use_denoising=False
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
 for label,loc in [('front',(1.3,-3.9,1.4)),('rear',(-1.4,4.1,1.4))]:
  cam.location=loc;target(cam,(0,.02,.54));scene.render.filepath=os.path.join(OUT,s+'-'+label+'.png');bpy.ops.render.render(write_still=True)
print(json.dumps(summary,indent=2))


