"""Editable native art authoring: blender -b -t 8 --python-exit-code 1 -P build-beet-family.py."""
import bpy, bmesh, math, json, os, collections, sys
from mathutils import Vector
from math import sin,cos,pi,sqrt
ROOT=os.path.dirname(os.path.abspath(__file__)); OUT=sys.argv[sys.argv.index('--')+1] if '--' in sys.argv else os.path.join(ROOT,'output')
os.makedirs(OUT,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
parts=[]; species_objects={}; material={}
WHITE=(1,0,0); AMBER=(0,1,0); VIOLET=(0,0,1); INK=(0,0,0)
palettes={'zapsap':[(255,255,255),(230,230,123),(65,115,57),(0,0,0)],'tapacitor':[(255,255,255),(246,213,106),(49,98,74),(0,0,0)],'beetynamo':[(255,255,255),(205,222,98),(82,49,115),(0,0,0)]}
def mix(a,b,t): return tuple(x+(y-x)*max(0,min(1,t)) for x,y in zip(a,b))
def V(p):return Vector((p[0]/100,-p[2]/100,p[1]/100))
def native(p):return [round(p.x*100,6),round(p.z*100,6),round(-p.y*100,6)]
def lin(s):s=s/255;return s/12.92 if s<=.04045 else ((s+.055)/1.055)**2.4
def mat(species,glass):
 key=species,glass
 if key in material:return material[key]
 m=bpy.data.materials.new(species+(' root' if glass else ' foliage'));m.use_nodes=True
 nt=m.node_tree;n=nt.nodes;link=nt.links.new
 bs=n.get('Principled BSDF');bs.inputs['Roughness'].default_value=.55 if glass else .66
 bs.inputs['Coat Weight'].default_value=.08 if glass else .04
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
 if species=='beetynamo':
  n=max(10,round(n*0.93));m=max(12,round(m*0.93))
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
  if s=='beetynamo' and name=='small mature root crown face':
   # Exact native crown is the pointed growing root, not a spherical
   # yellow head atop the oval. Preserve its y extremes and cheek/eye
   # support while tapering the upper growth shoulder.
   taper=max(0,min(1,(dy/r[1]-.19)/.68))
   x*=1-.45*taper;dz*=1-.24*taper
   glint=max(0,1-abs((x+6)/4))*max(0,1-abs((y-8)/9))*max(0,dz/r[2])
   groove=max(0,1-abs((x-10)/3))*max(0,-dz/r[2])*max(0,taper)
   w=mix(AMBER,WHITE,.86*glint);w=mix(w,VIOLET,.55*groove)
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
def beet(s,stage):
 root=stage==1;old=stage==3
 # Student form is a tapering sugarbeet with fine engraved rib creases;
 # middle form develops fuller energy-storing lobes. Final form grows
 # a real open root ring, preserving the ability to see through.
 if old:
  for sign in (-1,1):
   def ring(t,a):
    f=sin(a);x=cos(a);span=sin(pi*t);w=span**.51*(15+4*t)
    rib=cos(7*a+4*t);w*=1+.035*rib
    # The approved mature root is a genuinely open ring. Widen the
    # two continuous arches at their midspan while leaving the exact
    # rooted base and crown attachment endpoints unchanged. Flatten
    # only the inner throat so a three-quarter camera sees through it;
    # outer root bulk and the authentic rear support extrema remain.
    throat=max(0,-sign*x)**.56
    p=(sign*(8+27*span)+w*x,8+54*t,w*f*(1-.44*throat))
    c=mix(AMBER,VIOLET,.14*(.5+.5*rib)**3)
    c=mix(c,WHITE,.12*max(0,f)*span)
    return p,c
   loft(s,'curving living root arch '+str(sign),'body',ring,34,40,True)
  ell(s,'lower living root bridge','body',(0,13,-2),(23,7,9),AMBER,glass=True,shade=False)
  ell(s,'small mature root crown face','head',(0,64,1),(17,19,15),AMBER,-7,True,False,n=26,m=30)
  # The exact packed adult has a separate little dark crooked crown
  # leaf above its eyes, not a bald root head between the six side
  # fronds. One real small folded blade shares the existing right
  # crest joint and grows inside the original root crown. Its reach
  # remains inside the existing overall authored extent.
  def crown_sprout(t,a):
   u,f=cos(a),sin(a);q=sin(pi*t)**.66
   vein=max(0,1-7*abs(u))
   p=(2+9*t+q*7*u,78+20*t+q*.8*f,-1-7*t+q*(2.0*f+1.8*u*u))
   c=mix(VIOLET,INK,.27*vein+.15*abs(u)**4)
   c=mix(c,AMBER,.18*max(0,f)*vein*q)
   return p,c
  y=65;zz=15;spacing=7;eyes=4
 else:
  def bulb(t,a):
   f=sin(a);x=cos(a);width=sin(pi*t)**.67*(17+21*t)
   rib=cos(7*a+1.6*t)
   # Slightly fuller shoulder storage chamber only on middle form.
   width*=1+.035*rib+(.07*sin(pi*t)**2 if stage==2 else 0)
   p=(x*width,8+64*t,(.91+.025*rib)*width*f+2)
   c=mix(AMBER,VIOLET,.13*(.5+.5*rib)**3)
   c=mix(c,VIOLET,.31*max(0,(.22-t)*3)*max(0,-f))
   if root:
    # Pale yellow juvenile root; violet shadow only in carved basal creases.
    c=mix(AMBER,WHITE,.12*max(0,f)*max(0,sin(pi*t)))
    c=mix(c,VIOLET,.19*max(0,(.26-t)*3)*max(0,-f))
   return p,c
  loft(s,'ribbed sugar-storing taproot hull','head',bulb,32,40,True)
  y=43;zz=26;spacing=11;eyes=6
 for sign in (-1,1):
  lr='left' if sign<0 else 'right'
  # Source face has large dark irises against narrow white eyes.
  ell(s,'seed eye white '+lr,'lid_0',(sign*spacing,y+.4 if root else y,zz-.15 if root else zz-1),(eyes*.93 if root else eyes*.85,eyes*1.18 if root else eyes,eyes*.50 if root else eyes*.52),WHITE,shade=False)
  ell(s,'shaped animated iris '+lr,'focus_0',(sign*spacing,y+.1,zz+eyes*.30),(eyes*.45 if root else eyes*.59,eyes*.88 if root else eyes*.84,eyes*.34),INK,shade=False)
  ell(s,'eye gleam '+lr,'focus_0',(sign*spacing-eyes*.19,y+eyes*.25,zz+eyes*.60),(eyes*.17,eyes*.20,eyes*.12),WHITE,shade=False,n=10,m=14)
  ell(s,'upper eye border '+lr,'edge_0',(sign*spacing,y+eyes*.74,zz+eyes*.22),(eyes*.72,eyes*.12,eyes*.21),VIOLET,shade=False,n=10,m=16)
 if old:
  ell(s,'mature quiet mouth','head',(0,59,15),(4,1.35,1.8),INK,shade=False)
 else:
  ell(s,'juvenile grin' if root else 'energy bulb grin','head',(0,36,26),(5,1.1 if root else 2.4,1.8),INK,shade=False)
  for sign in (-1,1):ell(s,'small reflective root cheek '+str(sign),'head',(sign*16,36,22),((2.1 if root else 4),(.85 if root else 2),(2.0 if root else 3)),AMBER if root else WHITE,shade=False)
 # Three separately directed broad adult fronds. Each stem grows
 # through the actual leaf center; the three surface planes fan
 # around the head and remain visible at the native oblique camera.
 def mature_frame(t,a,i):
  span=sin(pi*t)**.68;u=cos(a);f=sin(a)
  cy=64+(24-5*i)*span-(2+11*i)*t
  cz=-7+i*7+(-5+6*i)*t
  theta=(-.46,.74,-.58)[i]
  width=span*(15.5+2.0*(i==1))*(1+.18*cos(6*pi*t+.77*i))
  depth=span*(2.5+1.5*max(0,1-5*abs(u)))
  py=cy+width*u*cos(theta)-depth*f*sin(theta)
  pz=cz+width*u*sin(theta)+depth*f*cos(theta)+span*1.1*abs(u)**3
  px=3+51*t
  # True dark folded vein with angular serrated lobe edge. Height fit
  # of the high frond preserves the exact original crown envelope.
  return px,py,pz
 if old:
  crown_max=max(mature_frame(k/32,2*pi*j/26,0)[1] for k in range(33) for j in range(1 if k in (0,32) else 26))
 def mature_position(t,a,i,sign):
  px,py,pz=mature_frame(t,a,i)
  if i==0:py=64+(py-64)*(101.782-64)/(crown_max-64)
  # Keep the authored native depth and ground/rig envelope. Soft
  # limit only foliage that would otherwise extend beyond existing root.
  if pz < -16.:pz=-16.-.99*math.tanh((-16.-pz)/.99)
  if pz > 24.:pz=24.+1.10*math.tanh((pz-24.)/1.10)
  return sign*px,py,pz
 for sign in (-1,1):
  lr='left' if sign<0 else 'right';arm=lr;tip='tip_'+lr;crest='crest' if sign<0 else 'crest_right';foot='foot_'+lr
  # Thick broad taproot feet end in tapered soil-contact surfaces,
  # not human shoes. The original foot / arm ownership remains.
  if not old:
   tube(s,'tapered taproot leg '+lr,foot,[(9*sign,40,-3,0,0),(11*sign,31,-1,9,7),(17*sign,10,7,7,6),(18*sign,7,9,0,0)],VIOLET,n=24,m=18)
  base=Vector((13*sign,24,0));end=Vector((27*sign,1,16));axis=(end-base).normalized();U=axis.cross(Vector((0,1,0))).normalized();W=axis.cross(U)
  def footpad(t,a):
   q=sin(pi*t)**.72;u=cos(a);v=sin(a)
   p=base.lerp(end,t)+q*(U*u*10+W*v*9)
   c=mix(AMBER,VIOLET,.22*max(0,-v)**2)
   return tuple(p),c
  loft(s,'planted broad taproot foot '+lr,foot,footpad,28,24,True)
  if old:
   tube(s,'mature arch root foot '+lr,foot,[(27*sign,28,0,0,0),(25*sign,22,1,11,10),(16*sign,8,8,6,6),(16*sign,5,9,0,0)],AMBER)
  count=3 if old else 1 if root else 2
  for i in range(count):
   # Veined lobed leaf blade, actual 3D raised midrib and lateral
   # sublobes, distinct layer plus original stem and leaf hinge.
   # Join exact leaf underside instead of a blunt stalk protruding above the leaf.
   T=.36; sy=64+(26*T if root else 31*sin(pi*T)**.68-10*T-13*i)
   if old:
    # Real inside leaf centers from opposite closed cross-section
    # points, so all six folded leaves retain a live rooted stalk.
    def center(t):
     a=Vector(mature_position(t,0,i,sign));b=Vector(mature_position(t,pi,i,sign))
     return tuple((a+b)*.5)
    x,y,z=center(T);ex,ey,ez=center(T+.055)
    tube(s,'curved beet leaf stalk '+lr+str(i),crest,[(0,60,0,0,0),(sign*8,60+(y-60)*.35,z*.42,3.2,3.0),(x,y,z,2.4,2.4),(ex,ey,ez,0,0)],VIOLET,n=18,m=14)
   else:
    tube(s,'curved beet leaf stalk '+lr+str(i),crest,[(0,60,0,0,0),(sign*8,60+(sy-60)*.35,-3+i*7,3.2,3.0),(sign*(3+51*T),sy,-7+i*9,2.4,2.4),(sign*(3+51*(T+.055)),sy+1,-7+i*9,0,0)],VIOLET,n=18,m=14)
   # Original Zapsap's two large, dark, spoon-shaped leaf blades
   # have broad rounded lobes and a slight curled lip. Keep the original
   # crown height, rooted leaf stem, crest pivots and maximum width.
   def juvenile_y(t,a):
    span=sin(pi*t)**.55
    return 64+19*t+14*sin(pi*t)-cos(a)*20*span*(.96+.04*cos(4*pi*t))
   if root:
    sample=[juvenile_y(k/34,2*pi*j/28) for k in range(35) for j in range(1 if k in (0,34) else 28)]
    low,high=min(sample),max(sample)
   def leaf(t,a):
    f=sin(a);x=cos(a);span=sin(pi*t)**.68;lobe=1+.18*sin(7*pi*t+i)
    px=sign*(3+51*t)
    py=64+(26*t if root else 31*span-10*t-13*i)-sign*x*11*span*lobe
    pz=-7+i*9+span*(7*f+4*abs(x))
    if root:
     # Smooth broad leaf surface, a rounded tip curled down, narrow raised
     # vein and dark edge instead of the thin angular green zigzag.
     px=sign*(3+51*t)
     py=60.971996+(juvenile_y(t,a)-low)*(93.028003-60.971996)/(high-low)
     pz=-7+sin(pi*t)**.7*(2.9*f+2.9*abs(x))-4.0*sin(pi*t)**2
     vein=max(0,1-8*abs(x))
     pz+=sin(pi*t)*max(0,f)*(vein*.7+3.3*max(0,1-abs(t-.34)*4))
     c=mix(VIOLET,AMBER,.10)
     c=mix(c,INK,.24*abs(x)**5+.34*vein)
     return (px,py,pz),c
    if old:
     px,py,pz=mature_position(t,a,i,sign)
     stripe=max(0,1-7*abs(x))
     vein=max(0,1-5*abs(sin(3.4*pi*t-2.4*abs(x))))
     edge=max(0,(abs(x)-.72)*3.6)
     c=mix(VIOLET,INK,.77*stripe+.56*vein*span+.26*edge)
     c=mix(c,AMBER,.17*max(0,f)*stripe)
     return (px,py,pz),c
    stripe=max(0,1-5*abs(x));fork=(.5+.5*cos(19*t-6*abs(x)))**5
    # subtle raised central and branching vascular ridges physically
    # carried by the leaf, not a paint decal.
    pz+=span*max(0,f)*(stripe*1.7+fork*.65)
    c=mix(VIOLET,AMBER,.58*max(stripe,span*fork*.54));c=mix(c,INK,.12*abs(x)**5)
    return (px,py,pz),c
   loft(s,'ribbed scalloped beet leaf '+lr+str(i),crest,leaf,34,28)
  if not root:
   # Middle stage gains distinct roots as hands; final stage's lower
   # roots brace the open body against the soil.
   tube(s,'thick grown root limb '+lr,arm,[(sign*20,38,0,0,0),(sign*25,34,1,10,10),(sign*37,23,10,15 if old else 8,10),(sign*37,20,11,0,0)],AMBER,n=30,m=24)
   for i in (-1,0,1):
    xx=sign*(35+6*i);endx=sign*(41+10*i);endy=5+i*i*4
    tube(s,'distinct tapered soil contact root '+lr+str(i),tip,[(xx,26,11,0,0),(xx,23,13,7,6),(endx,endy+4,22,3,3),(endx,endy,25,0,0)],AMBER,n=26,m=18)
 if old:
  # Append the distinct little blade after every original anatomical
  # record, retaining the exact prior owner and part ordering.
  loft(s,'small swept mature crown sprout','crest_right',crown_sprout,26,22)
for s,stage in [('zapsap',1),('tapacitor',2),('beetynamo',3)]:beet(s,stage)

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
 # Native root pads normalize from actual source bounding minimum at runtime.
sys.path.insert(0,ROOT)
from tapacitor_crown import apply_tapacitor_crown
apply_tapacitor_crown(parts)
# The actual native export and editable preview are identical.
tapacitor_parts={p['name']:p for p in parts if p['species']=='tapacitor'}
for ob in species_objects['tapacitor']:
 p=tapacitor_parts[ob['part']]
 for i,(v,w) in enumerate(zip(p['positions'],p['pigments'])):
  ob.data.vertices[i].co=V(v)
  ob.data.color_attributes['NativePigmentWeights'].data[i].color=(*w,1)
  ob.data.color_attributes['PreviewColor'].data[i].color=(*(sum(lin(palettes['tapacitor'][j][k])*w[j] for j in range(3)) for k in range(3)),1)
 ob.data.update()
with open(os.path.join(OUT,'beet-family.json'),'w')as f:json.dump({'schema':1,'parts':parts},f,separators=(',',':'))
with open(os.path.join(OUT,'validation.json'),'w')as f:json.dump(summary,f,indent=2)
# editable source, same native centerline coordinates; separately isolated collections.
for s,obs in species_objects.items():
 c=bpy.data.collections.new(s);bpy.context.scene.collection.children.link(c)
 for ob in obs:
  for old in list(ob.users_collection):old.objects.unlink(ob)
  c.objects.link(ob)
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT,'beet-family.blend'))
if '--mesh-only' in sys.argv: raise SystemExit(0)
# studio render of EXACT evaluated meshes (no replacement image); camera three-quarter views.
scene=bpy.context.scene;scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=64;scene.cycles.use_denoising=False
scene.render.resolution_x=720;scene.render.resolution_y=584;scene.render.resolution_percentage=100
scene.world.color=(.35,.35,.35);scene.view_settings.view_transform='Standard'
bpy.ops.object.camera_add();cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=1.95
def target(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
for pos,power,size in [((2,-3,4),420,3),((-3,-1,2),225,3),((1,3,3),300,2)]:
 bpy.ops.object.light_add(type='AREA',location=pos);l=bpy.context.object;l.data.energy=power;l.data.shape='DISK';l.data.size=size;target(l,(0,0,.35))
for s,obs in species_objects.items():
 for t,oo in species_objects.items():
  for ob in oo:ob.hide_render=(s!=t)
 cam.data.ortho_scale=1.40 if s=='zapsap' else 1.70 if s=='tapacitor' else 1.92
 for label,loc in [('front',(2.3,-3.2,1.8)),('rear',(-2.6,3.4,1.7))]:
  cam.location=loc;target(cam,(0,.03,.46));scene.render.filepath=os.path.join(OUT,s+'-'+label+'.png');bpy.ops.render.render(write_still=True)
print(json.dumps(summary,indent=2))
