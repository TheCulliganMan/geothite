"""Editable native art authoring: blender -b -t 8 --python-exit-code 1 -P build-owl-family.py."""
import bpy, bmesh, math, json, os, collections
from mathutils import Vector
from math import sin,cos,pi,sqrt
ROOT=os.path.dirname(os.path.abspath(__file__)); OUT=os.path.join(ROOT,'output')
os.makedirs(OUT,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
parts=[]; species_objects={}; material={}
WHITE=(1,0,0); AMBER=(0,1,0); VIOLET=(0,0,1); INK=(0,0,0)
palettes={'owletch':[(255,255,255),(205,115,255),(49,57,148),(0,0,0)],'hollowl':[(255,255,255),(180,90,246),(32,65,164),(0,0,0)],'gloamowl':[(255,255,255),(156,74,238),(16,74,156),(0,0,0)]}
def mix(a,b,t): return tuple(x+(y-x)*max(0,min(1,t)) for x,y in zip(a,b))
def V(p):return Vector((p[0]/100,-p[2]/100,p[1]/100))
def native(p):return [round(p.x*100,6),round(p.z*100,6),round(-p.y*100,6)]
def lin(s):s=s/255;return s/12.92 if s<=.04045 else ((s+.055)/1.055)**2.4
def mat(species,glass):
 key=species,glass
 if key in material:return material[key]
 m=bpy.data.materials.new(species+(' keratin' if glass else ' feather'));m.use_nodes=True
 nt=m.node_tree;n=nt.nodes;link=nt.links.new
 bs=n.get('Principled BSDF');bs.inputs['Roughness'].default_value=.42 if glass else .72
 bs.inputs['Coat Weight'].default_value=.09 if glass else .02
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
 # Keep silhouette-critical giant primaries crisp while controlling actor cost.
 n=max(10,round(n*.80));m=max(12,round(m*.80))
 if species=='gloamowl':
  n=max(10,round(n*.89));m=max(12,round(m*.89))
 elif species=='hollowl':
  n=max(10,round(n*.96));m=max(12,round(m*.96))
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
def owl(s,stage):
 chick=stage==1;ghost=stage==3;head=32 if chick else 27;y=59 if ghost else 69
 # Round barred owl torso, changing stripe/bar scale and feather relief
 # continuous over belly and mantle; no stack of separate spheres.
 def body(t,a):
  q=sin(pi*t)**.82;u=cos(a);f=sin(a)
  scale=1+.025*cos(12*a+4*t)*cos(14*pi*t)
  x=26*q*u*scale;yy=37-28*cos(pi*t);z=-2+23*q*f*scale
  front=max(0,min(1,(f-.2)*2.5));bar=(.5+.5*cos(8*pi*t+1.4*abs(u)))**5
  c=mix(VIOLET,AMBER,front*.73);c=mix(c,WHITE,front*bar*.88)
  return (x,yy,z),c
 loft(s,'continuous barred owl plumage torso','body',body,36,44)
 # Soft round chick, adult hood with strong dark outer mask; final lowered
 # hood and face V below the expanded wings.
 def hood(t,a):
  q=sin(pi*t)**.83;u=cos(a);f=sin(a);yy=y-26*cos(pi*t)
  xx=(head+3)*q*u;z=12+23*q*f
  crown=max(0,min(1,(t-.50)*4));fr=max(0,min(1,(f-.20)*2))
  bar=(.5+.5*cos(8*pi*t+2.7*u))**5
  c=mix(VIOLET,AMBER,.28+crown*.55+fr*.10)
  c=mix(c,WHITE,.42*max(0,bar)*crown*fr)
  return (xx,yy,z),c
 loft(s,'sculpted barred facial hood','head',hood,36,44)
 # True facial disks grooved radially; nest eyes inside surface. Exact
 # source spacing and pupil tracks retained, not bulbous googly eyes.
 rr=head//2;eyesize=11 if chick else 8
 for sign in (-1,1):
  lr='left' if sign<0 else 'right';crest='crest' if sign<0 else 'crest_right'
  def disk(t,a):
   q=sin(pi*t)**.78;u=cos(a);v=sin(a)
   xx=sign*rr+(rr+3)*q*u;yy=y-1+18*q*v
   zz=28+9*cos(pi*t)
   c=mix(WHITE,AMBER,max(0,min(1,(q-.78)*4)))
   c=mix(c,VIOLET,.24*max(0,cos(20*a))**5*max(0,(q-.42)))
   return (xx,yy,zz),c
  loft(s,'finely grooved feather facial disk '+lr,'head',disk,28,40)
  ell(s,'white gaze socket '+lr,'lid_0',(sign*rr,y,31),(12,14,7),WHITE,shade=False,n=18,m=24)
  ell(s,'dark iris rim '+lr,'lid_0',(sign*rr,y,37),(eyesize*.74,eyesize*.96,eyesize*.44),VIOLET,shade=False,n=16,m=22)
  ell(s,'expressive animated dark pupil '+lr,'focus_0',(sign*rr,y+.5,40.5 if chick else 39.7),(eyesize*.56,eyesize*.83,eyesize*.29),INK,shade=False)
  ell(s,'glint '+lr,'focus_0',(sign*rr-eyesize*.18,y+eyesize*.23,43.25 if chick else 41.85),(eyesize*.18,eyesize*.24,eyesize*.11),WHITE,shade=False,n=10,m=14)
  ell(s,'moving upper eye edge '+lr,'edge_0',(sign*rr,y+eyesize*.81,38),(eyesize*.76,1.2,1.5),INK,shade=False,n=10,m=16)
  ell(s,'expressive moving brow '+lr,'brow_'+lr,(sign*13,y+(14 if chick else 10),35),(11,3,4),WHITE if chick else VIOLET,sign*(-9 if chick else 25))
 # Hooked beak, actual two individually closed upper/lower mandibles.
 for j,stop in [('head',1),('jaw',.78)]:
  def bill(t,a):
   along=stop*t;dn=sin(a);x=cos(a);q=sin(pi*t)**.62*(1.26-.73*t)
   depth=(1+.19*(1-abs(x)) if dn<0 else .16) if j=='head' else (.60 if dn>0 else .17)
   p=(6*q*x,y-8-9*along**4-dn*6*depth*q-(0 if j=='head' else 1.8),31+16*along)
   edge=dn if j=='head' else -dn;c=mix(VIOLET,WHITE,.14*max(0,1-abs(x)*4));c=mix(c,INK,max(0,min(1,(edge-.24)*3)))
   return p,c
  loft(s,'hooked upper bill' if j=='head' else 'moving lower hooked mandible',j,bill,24,22,True)
 # Anatomical feather vane with tapered fan or sickle, articulated,
 # raised central rachis and actual striate barb geometry.
 def vane(name,j,base,tip,width,depth,bend,colors=VIOLET,pattern='bar',sickle=False,n=24,m=20):
  base=Vector(base);tip=Vector(tip);axis=(tip-base).normalized();U=axis.cross(Vector((0,0,1)))
  if U.length<.01:U=axis.cross(Vector((0,1,0)))
  U.normalize();W=U.cross(axis).normalized();B=Vector(bend);B-=axis*B.dot(axis)
  def f(t,a):
   u=cos(a);v=sin(a);q=sin(pi*t)**(.80 if sickle else .64);w=width*q*(1-.38*t if sickle else .6+.62*t)
   barb=.5+.5*cos(33*t-6*abs(u));ridge=(1-abs(u))**5
   p=base.lerp(tip,t)+B*q+U*u*w+W*q*(v*depth*(.85-.29*t)+.8*max(0,v)*ridge+.18*barb)
   c=colors
   if pattern=='bar':
    c=mix(AMBER,VIOLET,max(0,min(1,(cos(4*pi*t)-.40)*2)));c=mix(c,WHITE,.48*ridge*max(0,v))
   elif pattern=='branch':
    c=mix(AMBER,VIOLET,max(0,min(1,((.25-abs(u))*6))));c=mix(c,VIOLET,max(0,min(1,(t-.76)*7)))
   elif pattern=='plain':
    c=mix(colors,WHITE,.10*ridge)
   return tuple(p),c
  return loft(s,name,j,f,n,m)
 for sign in (-1,1):
  lr='left' if sign<0 else 'right';arm=lr;tip='tip_'+lr;crest='crest' if sign<0 else 'crest_right';foot='foot_'+lr
  # Sculpted cheek ruff and brow V; three cheek feathers, two layered
  # barred nape feathers each side, real short barred tail.
  for i in range(3):
   vane('layered facial ruff feather '+lr+str(i),'head',(sign*(head-9),y+6-6*i,29),(sign*(head+7-2*i),y-2-8*i,13),6,3,(sign*2,1,1),AMBER if i==1 else WHITE,'plain',n=20,m=18)
  vane('dark upper V crest feather '+lr,'head',(0,y+13,32),(sign*25,y+20,11),6,4,(sign*1,2,1),VIOLET,'plain',n=22,m=18)
  vane('white V brow feather '+lr,'head',(0,y+11,34),(sign*23,y+23,14),4,3,(sign,1,2),WHITE,'plain',n=22,m=18)
  for i in range(2):
   vane('barred nape feather '+lr+str(i),'head',(0,y+10-11*i,-13),(sign*(head-2),y+17-11*i,-1),5,3,(sign*2,1,-3),AMBER,'bar',n=20,m=18)
   vane('overlapping mantle feather '+lr+str(i),'body',(0,38-11*i,-23),(sign*22,50-11*i,-14),5,3,(sign*1,1,-2),AMBER,'bar',n=20,m=18)
  vane('short barred owl tail '+lr,'body',(sign*5,38,-11),(sign*18,10,-36),11,5,(sign*4,1,-3),VIOLET,'bar')
  if not chick:
   vane('outer hood brow '+lr,'head',(0,y+1,40),(29*sign,y+20,26),6,4,(sign*3,4,1),VIOLET,'plain')
   vane('raised feather hood tuft '+lr,crest,(sign*10,y+5,6),(sign*34,y+28,-6),8,5,(sign*2,4,0),VIOLET,'branch',True)
  if ghost:
   # Real negative space between separated sickle vanes (do not fill
   # slots with generic wing membrane), source tips/owners exact.
   vane('broad open branch wing leading edge '+lr,arm,(sign*10,38,0),(sign*81,88,-10),20,9,(sign*4,5,-1),VIOLET,'plain',True,30,24)
   vane('layered leading wing coverts '+lr,arm,(sign*19,41,-3),(sign*71,88,-18),9,7,(sign*3,8,0),AMBER,'bar',True)
   vane('upper branch wing covert '+lr,arm,(sign*27,54,8),(sign*77,86,-7),6,4,(sign*3,6,0),AMBER,'plain',True)
   for i in range(4):
    start=(sign*(44-5*i),63-6*i,-6);end=(sign*(106-11*i),70-19*i,-16-2*i)
    vane('separated branch primary vane '+lr+str(i),tip,start,end,10,7,(sign*6,15-2*i,0),AMBER,'branch',True,30,22)
    # Root the return hook directly inside its main vane at t=.85.
    A=Vector(start);D=Vector(end);axis=(D-A).normalized();B=Vector((sign*6,15-2*i,0));B-=axis*B.dot(axis);T=.85;hookroot=A.lerp(D,T)+B*sin(pi*T)**.80
    vane('attached hooked ghost primary edge '+lr+str(i),tip,tuple(hookroot),(end[0]-sign*5,end[1]-9,end[2]),4.8,3,(sign*2,1,0),VIOLET,'plain',True,18,16)
  else:
   ell(s,'folded owl wing shoulder '+lr,arm,(sign*27,39,1),(15,25,16),VIOLET,sign*22)
   vane('broad overlapping wing secondary '+lr,arm,(sign*19,55,-3),(sign*45,29,-12),11,7,(sign*4,3,-2),AMBER,'bar')
   vane('folded rear wing covert '+lr,arm,(sign*21,51,-8),(sign*42,20,-16),8,6,(sign*3,2,-4),VIOLET,'plain')
   for i in range(3):
    end=(sign*((42 if chick else 47)-i*6),24-i*4 if chick else 19-i*5,6-i*4)
    vane('barred feather primary '+lr+str(i),tip,(sign*25,53,11),end,9,5,(sign*7,3,4),AMBER,'bar')
  # Owl feet four gripping digits; natural claw bend, exact native toes.
  x=sign*12;dep=7
  tube(s,'scaled owl tarsus '+lr,foot,[(x,31,dep-5,0,0),(x,20,dep-2,6,5),(x,6,dep,4,4),(x,3,dep,0,0)],VIOLET,n=20,m=16,ridge=.075)
  ell(s,'foot palm '+lr,foot,(x,6,dep+2),(7,5,8),VIOLET,shade=False,n=12,m=18)
  for i in (-1,0,1):
   reach=dep+16-4*abs(i);pad=x+8*i
   tube(s,'gripping toe '+lr+str(i),foot,[(x,6,dep,0,0),(x+4*i,5,dep+7,4,3.5),(pad,4,reach,3,3),(pad,3,reach+2,0,0)],VIOLET,n=18,m=14,ridge=.08)
   tube(s,'curved owl claw '+lr+str(i),foot,[(pad,5,reach+2,0,0),(pad+i,4.7,reach+4,3,2.3),(pad+2*i,1,reach+8,0,0)],INK,n=14,m=12)
  tube(s,'rear gripping toe '+lr,foot,[(x,6,dep,0,0),(x,5,dep-6,4,3),(x-sign*2,3,dep-10,2,1.6),(x-sign*3,1,dep-14,0,0)],VIOLET,n=16,m=14)
for s,stage in [('owletch',1),('hollowl',2),('gloamowl',3)]:owl(s,stage)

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
 # Ground contact or native hover normalization preserved by Model::finish.
with open(os.path.join(OUT,'owl-family.json'),'w')as f:json.dump({'schema':1,'parts':parts},f,separators=(',',':'))
with open(os.path.join(OUT,'validation.json'),'w')as f:json.dump(summary,f,indent=2)
# editable source, same native centerline coordinates; separately isolated collections.
for s,obs in species_objects.items():
 c=bpy.data.collections.new(s);bpy.context.scene.collection.children.link(c)
 for ob in obs:
  for old in list(ob.users_collection):old.objects.unlink(ob)
  c.objects.link(ob)
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT,'owl-family.blend'))
# studio render of EXACT evaluated meshes (no replacement image); camera three-quarter views.
scene=bpy.context.scene;scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=64;scene.cycles.use_denoising=False
scene.render.resolution_x=720;scene.render.resolution_y=584;scene.render.resolution_percentage=100
scene.world.color=(.35,.35,.35);scene.view_settings.view_transform='Standard'
bpy.ops.object.camera_add();cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=1.95
def target(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
for pos,power,size in [((2,-3,4),420,3),((-3,-1,2),225,3),((1,3,3),300,2)]:
 bpy.ops.object.light_add(type='AREA',location=pos);l=bpy.context.object;l.data.energy=power;l.data.shape='DISK';l.data.size=size;target(l,(0,0,.35))
for s,obs in species_objects.items():
 if s not in ('gloamowl','hollowl'): continue
 for t,oo in species_objects.items():
  for ob in oo:ob.hide_render=(s!=t)
 cam.data.ortho_scale=1.68 if s=='owletch' else 1.78 if s=='hollowl' else 2.60
 for label,loc in [('front',(2.3,-3.2,1.8)),('rear',(-2.6,3.4,1.7))]:
  cam.location=loc;target(cam,(0,.03,.49 if s!='gloamowl' else .46));scene.render.filepath=os.path.join(OUT,s+'-'+label+'.png');bpy.ops.render.render(write_still=True)
print(json.dumps(summary,indent=2))
