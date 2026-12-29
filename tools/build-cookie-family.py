"""Editable native art authoring: blender -b -t 8 --python-exit-code 1 -P build-cookie-family.py."""
import bpy, bmesh, math, json, os, collections, sys
from mathutils import Vector
from math import sin,cos,pi,sqrt
ROOT=os.path.dirname(os.path.abspath(__file__)); OUT=sys.argv[sys.argv.index('--')+1] if '--' in sys.argv else os.path.join(ROOT,'output')
os.makedirs(OUT,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
parts=[]; species_objects={}; material={}
WHITE=(1,0,0); AMBER=(0,1,0); VIOLET=(0,0,1); INK=(0,0,0)
palettes={'doughlin':[(255,255,255),(246,197,123),(98,49,24),(0,0,0)],'crumcone':[(255,255,255),(238,172,90),(82,41,16),(0,0,0)],'pailbaron':[(255,255,255),(246,189,98),(74,32,16),(0,0,0)]}
def mix(a,b,t): return tuple(x+(y-x)*max(0,min(1,t)) for x,y in zip(a,b))
def V(p):return Vector((p[0]/100,-p[2]/100,p[1]/100))
def native(p):return [round(p.x*100,6),round(p.z*100,6),round(-p.y*100,6)]
def lin(s):s=s/255;return s/12.92 if s<=.04045 else ((s+.055)/1.055)**2.4
def mat(species,glass):
 key=species,glass
 if key in material:return material[key]
 m=bpy.data.materials.new(species+(' folded paper' if glass else ' baked cookie'));m.use_nodes=True
 nt=m.node_tree;n=nt.nodes;link=nt.links.new
 bs=n.get('Principled BSDF');bs.inputs['Roughness'].default_value=.72 if glass else .79
 bs.inputs['Coat Weight'].default_value=.01 if glass else .02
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
 if species=='pailbaron':
  n=max(10,round(n*.82));m=max(12,round(m*.82))
 elif species=='crumcone':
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
  if s=='pailbaron' and name=='folded paper face mask':
   # Dark upper eye line on the actual beveled white face beneath
   # the rim. Sloped brow against both animated eyes, not two beads.
   yy=c[1]+y;xx=c[0]+x
   stripe=max(0,min(1,(4.2-abs(yy-(49.3-.075*abs(xx))))*1.3))
   stripe*=max(0,min(1,(dz-1.0)*.8))
   w=mix(WHITE,INK,.94*stripe)
   # Raised bevel follows existing extent, preserving eye anchors.
   zbevel=6.0*max(0,1-abs(yy-49.5)/7)*max(0,math.sin(a))**.7
   dz+=zbevel
  if s=='pailbaron' and name.startswith('small eye socket'):
   w=WHITE
  if s=='pailbaron' and name.startswith('moving upper eye edge'):
   w=INK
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
def cookies(s,stage):
 cone=stage>0;pail=stage==2
 if cone:
  # Deep open paper container with genuine inward-turned rolled top
  # rim, continuous closed genus-zero shell. Inside visible between
  # cookies. Exact native rim y/outer radius and bottom.
  # Inner path closes at a recessed bottom rather than a top disk.
  base=27 if pail else 3
  profile=[(5,0),(6,base),(15,base+(37-base)*.14),(37,base+(37-base)*.5),(52,base+(37-base)*.76),(54,32),(58,38),(63,40),(66,40),(67,38),(66,36),(60,34),(52,31),(35,base+(32-base)*.47),(12,max(1,base-3)),(11,0)]
  def paper(t,a):
   k=min(len(profile)-2,int(t*(len(profile)-1)));u=t*(len(profile)-1)-k
   y,r=[profile[k][i]*(1-u)+profile[k+1][i]*u for i in (0,1)]
   f=sin(a);x=cos(a)
   seam=cos(a*3+8*t);fold=max(0,seam)**14
   # genuine thin paper flap line on outside, soft ridge at rolled rim
   r*=1+.023*fold if k<7 else 1+.008*cos(12*a)
   c=mix(WHITE,AMBER,.30*fold if k<7 else .13)
   if pail and k<7:
    # Paper wall carries crisp panel seams and an inked rim edge,
    # white majority exactly like the original. Make the front
    # brim overhang lower on the face, preserving its rear lip.
    crease=max(0,cos(4*a+.3))**24
    c=mix(c,VIOLET,.08*crease*max(0,f))
    # Lower shell tapers below the overhanging lid: keep authentic
    # widest rim, but reveal both actual carried cookie discs.
    narrow=max(0,min(1,(53-y)/12))*max(0,min(1,(y-12)/12))
    r*=1-.025*narrow
    visor=max(0,min(1,(3.2-abs(y-(49.0+.7*cos(a))))*1.4))
    visor*=max(0,min(1,(f-.68)*4))
    c=mix(c,INK,.96*visor)
   if pail and 5<=k<=9:
    front=max(0,f)**5
    y-=5.0*front*max(0,min(1,(y-53)/9))
    c=mix(c,VIOLET,.52*front*max(0,min(1,(y-53)/5)))
   if k>=10:c=mix(c,VIOLET,.27 if k<13 else .40)
   if t in (0,1):r=0
   return (x*r,y+.26*cos(12*a)*min(1,r),f*r),c
  # endpoints y must be point poles, make fold zero when r==0.
  loft(s,'actual folded open cookie pail with rolled rim' if pail else 'actual deep folded paper cone and rolled lip','body',paper,60,44,True)
  for sign in (-1,1):
   ell(s,'lower cookie embedded in rolled lip '+str(sign),'crest',(sign*10,65,0),(18,10,15),AMBER,16*sign,shade=False,n=18,m=26)
  z=32 if pail else 25
  # Owner HEAD distinct white paper face as in original, beveled shape.
  ell(s,'folded paper face mask','head',(0,43,z-3),(19,17,6.5),WHITE,shade=False,n=22,m=28,glass=True)
  eye_y=43;eye_z=z+5;spacing=10
  if pail:
   # A broad mischievous angular grin with rising corners, genuine
   # jaw surface and original mouth pivot instead of a round dot.
   def grin(t,a):
    r=sin(pi*t)**.48;u=cos(a);v=sin(a)
    return (10*r*u,34-4*cos(pi*t)+2.1*r*abs(u),z+3+4*r*v),INK
   loft(s,'articulated pail open grin','jaw',grin,12,18)
  else:
   ell(s,'articulated paper cone smile','jaw',(0,34,z+3),(5,4,4),INK,shade=False,n=12,m=18)
  ell(s,'small tongue under paper lip','jaw',(0,33,z+5),(5 if pail else 3,2,2),WHITE if pail else AMBER,shade=False,n=10,m=14)
 else:
  # Soft vanilla dough body with actual irregular embedded chocolate
  # chips and baked pore variation, native original size.
  def dough(t,a):
   f=sin(a);x=cos(a);chip=(.5+.5*sin(5*a+7*t))**5*(.5+.5*cos(16*t+a))**4
   q=sqrt(max(0,sin(pi*t)))*(23+2*chip+1.6*cos(4*a+3*t))
   return (q*x,11+46*t,q*f),mix(AMBER,VIOLET,min(1,chip*2))
  loft(s,'warm chocolate chip dough torso','body',dough,32,42)
  def head(t,a):
   f=sin(a);x=cos(a);q=sin(pi*t)**.73
   chip=(.5+.5*cos(4*a+11*t))**4*(.5+.5*sin(12*t-2*a))**5
   r=1+.025*cos(9*a+8*t)+.02*chip
   p=(30*q*x*r,58-23*cos(pi*t),5+26*q*f*r)
   c=mix(AMBER,VIOLET,min(1,chip*1.55));c=mix(c,WHITE,.13*max(0,f)*max(0,1-chip))
   return p,c
  loft(s,'warm rounded vanilla dough head with chocolate chips','head',head,34,42)
  eye_y=57;eye_z=29;spacing=11
  def smile(t,a):
   f=sin(a);x=cos(a);q=sin(pi*t)**.63
   p=(7*(2*t-1),49+1.5*(t-.5)-q*(3.1+2.7*x),27+q*(2.6+2.6*f))
   return p,mix(INK,AMBER,.68*max(0,min(1,(x-.3)*2.3))*q)
  loft(s,'animated dough smile','jaw',smile,22,22)
 # Actual rounded baked cookies, with convex front/back chip
 # indentations and irregular crumb ridges physical in cross section.
 chips=[(-6.,5.),(4.,-5.),(6.,8.),(-8.,-7.)]
 for i in range(5 if pail else 2):
  x=(i%3)*17-13 if cone else -12+i*14
  y=71+i%2*8 if cone else 73+i*11
  z=3 if i<2 else -8
  def cookie(t,a):
   phase=.5-.5*cos(pi*t);up=sin(a);u=cos(a)
   r=max(0,1-(2*phase-1)**6)**.48*(17+sin(8*a+i)+.45*cos(17*a+2*i))
   dx=r*u;dy=-r*up
   field=max(0,max(1-((dx-cx)**2+(dy-cy)**2)/13 for cx,cy in chips))
   chip=max(0,min(1,field*3))
   brow=.25*(1-abs(2*phase-1))
   color=mix(AMBER,VIOLET,brow);color=mix(color,VIOLET,chip)
   if pail:
    # Crisp irregular toasted rim and scattered pale crumb clusters
    # in the original chunky cookie silhouette, not a flat yellow stack.
    edge=max(0,min(1,(r-14.8)*.52))
    rough=max(0,min(1,(cos(6*a+9*phase+i)*sin(5*a-12*phase)-.10)*3.1))
    color=mix(AMBER,VIOLET,max(chip,.70*edge*rough,.35*rough))
    color=mix(color,WHITE,.48*max(0,cos(13*a+10*phase))**5*(1-chip)*(1-rough))
   # Raised but flush rounded chocolate inclusion, not disconnected balls.
   zz=z+18*phase-7+dx*(.31-.2*i)
   return (x+dx,y+dy,zz),color
  loft(s,'round baked chocolate chip cookie '+str(i),'crest',cookie,36,36)
  # Actual irregular chocolate morsels embedded into both cookie faces.
  # Analytically locate front/rear thickness at native chip coordinates.
  for side in (-1,1):
   for q,(cx,cy) in enumerate(chips):
    rho=sqrt(cx*cx+cy*cy);r0=17
    p0=.5+.5*side*(max(0,1-(rho/r0)**(1/.48)))**(1/6)
    zz=z+18*p0-7+cx*(.31-.2*i)
    def morsel(t,a):
     u=cos(a);v=sin(a);span=sin(pi*t)**.52
     r=(3.0+.34*cos(5*a+q))*span
     return (x+cx+r*u,y+cy+r*v,zz+side*.65+1.35*cos(pi*t)),VIOLET
    loft(s,'embedded chocolate chip morsel '+str(i)+'-'+str(side)+'-'+str(q),'crest',morsel,8,12)

 for sign in (-1,1):
  lr='left' if sign<0 else 'right';arm=lr;tip='tip_'+lr;foot='foot_'+lr
  # Native dynamic eye track, small focus + edge, face on source.
  zc=eye_z+(1.1 if not cone else .5)
  ell(s,'small eye socket '+lr,'lid_0',(sign*spacing,eye_y,zc),(6.3,7.4,2.8),WHITE if not cone else VIOLET,shade=False,n=14,m=20)
  ell(s,'inset dark chocolate iris '+lr,'lid_0',(sign*spacing,eye_y,zc+2),(5.0,6.2,1.9),VIOLET,shade=False,n=12,m=18)
  ell(s,'animated dark gaze '+lr,'focus_0',(sign*spacing,eye_y+.4,zc+3.5),(3.3,4.8,1.35),INK,shade=False,n=12,m=16)
  ell(s,'tiny pupil glint '+lr,'focus_0',(sign*spacing-.85,eye_y+2,zc+4.55),(.9,1.3,.5),WHITE,shade=False,n=10,m=14)
  ell(s,'moving upper eye edge '+lr,'edge_0',(sign*spacing,eye_y+5.7,zc+2.8),(4.8,.7,.9),VIOLET,shade=False,n=10,m=16)
  if pail:
   tube(s,'small cookie carrying arm '+lr,arm,[(sign*6,41,0,0,0),(sign*23,39,8,9,8),(sign*33,37,16,0,0)],AMBER,n=20,m=16)
  else:
   tube(s,'small cookie carrying arm '+lr,arm,[(sign*6,41,0,0,0),(sign*18,39,0,8,7),(sign*30,37,0,0,0)],AMBER,n=20,m=16)
  # articulated cookie palms have actual toasted chips and crust.
  def palm(t,a):
   f=sin(a);x=cos(a);r=sin(pi*t)**.54*(12+1.4*sin(5*a))
   p=(sign*(31+5*t)+x*r,37-r*f,-11+24*t)
   field=max(0,1-(x-.32)**2*10-(f+.30)**2*8)*max(0,min(1,(t-.65)*7))
   c=mix(AMBER,VIOLET,max(field,.42*max(0,min(1,(t-.77)*10))))
   if pail:
    # Two actual broad circular cookie shields on articulated palms.
    # Seat near root while exposing forward baking face and dark chips.
    broaden=max(0,min(1,(t-.25)*4))*max(0,min(1,(.94-t)*5))
    # A solid cookie disc oriented toward the battle opponent.
    # Monotone front/rear thickness, with a broad gently bevelled
    # face: no loop or inverted hollow cup in profile.
    p=(p[0],p[1],5+26*t)
    chip2=max(0,1-(x+.44)**2*11-(f-.18)**2*11)*max(0,min(1,(t-.45)*5))
    chip3=max(0,1-(x-.10)**2*13-(f+.5)**2*13)*max(0,min(1,(t-.42)*5))
    cap=max(0,min(1,(t-.60)*4))*max(0,min(1,(.99-t)*8))
    morsel=.97*max(0,1-4.5*(x-.22)**2-3.5*(f+.18)**2)*cap
    center_chip=.96*max(0,min(1,(t-.74)*10))
    c=mix(AMBER,VIOLET,max(field,.95*chip2,.95*chip3,morsel,center_chip,.56*max(0,min(1,(t-.83)*6))))
   return p,c
  loft(s,'articulated baked cookie palm '+lr,tip,palm,30,30)
  tube(s,'small solid toasted leg '+lr,foot,[(sign*6,31,0,0,0),(sign*10,20,3,7,8),(sign*15,9,5,0,0)],VIOLET,n=18,m=14)
  ell(s,'planted baked foot '+lr,foot,(sign*15,9,12 if pail else 7),(12,9,14),VIOLET,shade=False,n=16,m=20)
  if pail:
   ell(s,'physical dark handle rivet '+lr,'body',(sign*36,58,0),(6,6,6),VIOLET,shade=False,n=12,m=16,glass=True)
 if pail:
  # Continuous pail carry bail. Open half arch, sealed endpoints
  # remain rooted into original rivets (no torus topology).
  def handle(t,a):
   f=sin(a);x=cos(a);rise=sin(pi*t);reach=cos(pi*t);w=sqrt(max(0,min(1,8*rise)))
   return ((36+4*x*w)*reach,56+(52+4*x*w)*rise,4*f*w),mix(WHITE,VIOLET,.12)
  loft(s,'real arched riveted handle','body',handle,40,20,True)
for s,stage in [('doughlin',0),('crumcone',1),('pailbaron',2)]:cookies(s,stage)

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
 # Source foot contact raw y=0.
with open(os.path.join(OUT,'cookie-family.json'),'w')as f:json.dump({'schema':1,'parts':parts},f,separators=(',',':'))
with open(os.path.join(OUT,'validation.json'),'w')as f:json.dump(summary,f,indent=2)
# editable source, same native centerline coordinates; separately isolated collections.
for s,obs in species_objects.items():
 c=bpy.data.collections.new(s);bpy.context.scene.collection.children.link(c)
 for ob in obs:
  for old in list(ob.users_collection):old.objects.unlink(ob)
  c.objects.link(ob)
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT,'cookie-family.blend'))
if '--mesh-only' in sys.argv:raise SystemExit(0)
# studio render of EXACT evaluated meshes (no replacement image); camera three-quarter views.
scene=bpy.context.scene;scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=64;scene.cycles.use_denoising=False
scene.render.resolution_x=720;scene.render.resolution_y=584;scene.render.resolution_percentage=100
scene.world.color=(.35,.35,.35);scene.view_settings.view_transform='Standard';scene.view_settings.exposure=-.95
bpy.ops.object.camera_add();cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=1.95
def target(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
for pos,power,size in [((2,-3,4),420,3),((-3,-1,2),225,3),((1,3,3),300,2)]:
 bpy.ops.object.light_add(type='AREA',location=pos);l=bpy.context.object;l.data.energy=power;l.data.shape='DISK';l.data.size=size;target(l,(0,0,.35))
for s,obs in species_objects.items():
 for t,oo in species_objects.items():
  for ob in oo:ob.hide_render=(s!=t)
 cam.data.ortho_scale=1.62 if s=='doughlin' else 1.76 if s=='crumcone' else 2.03
 for label,loc in [('front',(2.3,-3.2,1.8)),('rear',(-2.6,3.4,1.7))]:
  cam.location=loc;target(cam,(0,.03,.56));scene.render.filepath=os.path.join(OUT,s+'-'+label+'.png');bpy.ops.render.render(write_still=True)
print(json.dumps(summary,indent=2))
