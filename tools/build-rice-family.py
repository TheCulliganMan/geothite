"""Editable native art authoring: blender -b -t 8 --python-exit-code 1 -P build-rice-family.py."""
import bpy, bmesh, math, json, os, collections
from mathutils import Vector
from math import sin,cos,pi,sqrt
ROOT=os.path.dirname(os.path.abspath(__file__)); OUT=os.path.abspath(__import__('sys').argv[__import__('sys').argv.index('--')+1]) if '--' in __import__('sys').argv else os.path.join(ROOT,'output')
os.makedirs(OUT,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
parts=[]; species_objects={}; material={}
WHITE=(1,0,0); AMBER=(0,1,0); VIOLET=(0,0,1); INK=(0,0,0)
palettes={'riceling':[(255,255,255),(189,222,74),(74,123,41),(0,0,0)],'reedraft':[(255,255,255),(230,197,106),(24,106,57),(0,0,0)],'zizalith':[(255,255,255),(238,156,57),(24,90,98),(0,0,0)]}
def mix(a,b,t): return tuple(x+(y-x)*max(0,min(1,t)) for x,y in zip(a,b))
def V(p):return Vector((p[0]/100,-p[2]/100,p[1]/100))
def native(p):return [round(p.x*100,6),round(p.z*100,6),round(-p.y*100,6)]
def lin(s):s=s/255;return s/12.92 if s<=.04045 else ((s+.055)/1.055)**2.4
def mat(species,glass):
 key=species,glass
 if key in material:return material[key]
 m=bpy.data.materials.new(species+(' grain' if glass else ' woven reed'));m.use_nodes=True
 nt=m.node_tree;n=nt.nodes;link=nt.links.new
 bs=n.get('Principled BSDF');bs.inputs['Roughness'].default_value=.42 if glass else .68
 bs.inputs['Coat Weight'].default_value=.12 if glass else .03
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
 if species=='zizalith':
  n=max(10,round(n*0.89));m=max(12,round(m*0.89))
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
  if s=='zizalith' and name.startswith(('ivory eye','animated oval pupil','pupil shine','eyelid rim')):
   y=.68*y+(1 if c[0]>0 else -1)*.20*x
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
def rice(s,stage):
 small=stage==1; adult=stage==3;r=21 if small else 28
 # Ground-contacting basket of real cross-woven stalk relief. Opposite
 # sinusoidal strip families are phase interleaved over a sealed hull,
 # with raised overlapping warp and weft and tension at the knot.
 def weave(t,a):
  x=cos(a);z=sin(a);p=sin(pi*t)**.65
  A=cos(a*8+15*t);B=cos(a*8-15*t);cross=A*B
  ridge=(abs(A)**7+abs(B)**7)*.045+cross*.036
  span=p*(1+ridge)
  # Alternating over-under weave subtly switches ink at the crossing.
  band=.14+.38*max(0,cross)**3+.12*max(0,A)**5
  w=mix(VIOLET,AMBER,band);w=mix(w,INK,.18*(1-t))
  return ((r+6)*span*x,7+38*t,-3+r*span*z),w
 loft(s,'interlaced woven root raft' if not small else 'woven cotyledon husk','body',weave,34,56)
 # Stylized rice seed: pointed hulled top in the juvenile, wide ribbed
 # boat-shaped grain in the later forms. Face front exposed above roots.
 def grain(t,a):
  z=sin(pi*t);up=sin(a);across=cos(a);seam=cos(12*a+1.7*t)
  w=r*z*(1-.17*up*z if small else 1)*(1+.025*seam)
  y=39-25*up*z
  zz=5-(r-3)*cos(pi*t)
  if small:
   # same centerline endpoints, rising pointed silhouette.
   y+=6*z*max(0,-up)**4
  color=mix(AMBER,VIOLET,.19*(.5+.5*seam)**4*z)
  color=mix(color,VIOLET,.44*max(0,up)**4)
  if adult:
   # The wild-rice haven sprite has a teal crossed reed brace over
   # its amber rear grain hull, with a dark frontal eye surround.
   xx=w*across
   if zz<4:
    brace=max(0,1-abs(abs(xx)-abs(y-38)*.88)/4.2)
    color=mix(color,VIOLET,min(1,brace*2.7)*.96)
   else:
    # Entire central head visible through the orange shoulder crop
    # is teal in the original sprite, not just painted eyewear.
    brow=max(0,min(1,(zz-3)/7))*max(0,min(1,(32-abs(xx))/8))
    color=mix(color,VIOLET,.94*brow)
  return (w*across,y,zz),color
 loft(s,'ribbed living grain hull','head',grain,34,48,True)
 y=50 if adult else 42;z=25 if adult else r-1
 # native gaze tracks retain original lid/pupil/edge ownership.
 for sign in (-1,1):
  lr='left' if sign<0 else 'right'
  ell(s,'ivory eye '+lr,'lid_0',(sign*11,y,z-2),(7,6,5),WHITE,shade=False)
  ell(s,'animated oval pupil '+lr,'focus_0',(sign*10,y+.1,z+2),(3.7,5,2.8),INK,shade=False)
  ell(s,'pupil shine '+lr,'focus_0',(sign*10-1.2,y+1.5,z+4.4),(1.05,1.2,.7),WHITE,shade=False,n=10,m=14)
  ell(s,'eyelid rim '+lr,'edge_0',(sign*10,y+4.2,z+2),(4.6,.65,1.35),VIOLET,shade=False,n=10,m=14)
 if adult:
  # Recessed closed cavity, one continuous turned-back surface, not
  # a separate disk. Entrance is shaded dark and ring has woven ribs.
  rim=[(17.,0.),(23.,16.),(29.,16.),(34.,14.),(35.,12.),(34.,10.),(31.,9.),(29.,0.)]
  def entrance(t,a):
   k=min(6,int(t*7));u=t*7-k
   zz= rim[k][0]*(1-u)+rim[k+1][0]*u;w=rim[k][1]*(1-u)+rim[k+1][1]*u
   # Low broad arched opening framing the original pale woven
   # threshold. Not a circular cannon/nozzle protruding from a face.
   u=cos(a);v=sin(a)
   shade=mix(VIOLET,INK,.36+.55*max(0,min(1,(t-.59)*4)))
   sill=max(0,v)**.55*max(0,1-abs(t-.59)*4)
   shade=mix(shade,AMBER,.94*sill)
   shade=mix(shade,WHITE,.90*sill**2)
   cross=cos(a*14);w*=1+.022*cross
   # Broad flat sill and rounded vertical sides, with a low roof.
   # The side walls roll back into the grain instead of projecting as
   # an eye-level tube. Centre of the sill keeps the established depth.
   zz-=4.0*abs(u)**1.5*max(0,1-abs(t-.55)*3)
   if zz>30:zz=30+(zz-30)*4.920001/4.89292
   return (1.12*w*math.copysign(abs(u)**.65,u),30-.58*w*math.copysign(abs(v)**.55,v)+1.9*w*(1-abs(u))*(1 if v<0 else 0)/16,zz),shade
  loft(s,'inward turned hollow reed haven entrance','head',entrance,28,48)
 else:
  ell(s,'gentle small mouth','head',(0,35,r+1),(4 if small else 7,2.3,2.1),INK,shade=False)
 # swept blade with folded central rib, asymmetrical curving taper and
 # green-to-dark blade pigmentation. Single closed genus-zero surface.
 def blade(name,joint,base,tip,width,depth,bend):
  base=Vector(base);tip=Vector(tip);axis=(tip-base).normalized();U=axis.cross(Vector((0,0,1))).normalized();W=axis.cross(U).normalized()
  def f(t,a):
   p=base.lerp(tip,t)+Vector(bend)*sin(pi*t)
   radius=sin(pi*t)**.7
   across=cos(a);fr=sin(a)
   q=p+U*(width*radius*across)+W*(depth*radius*fr+.24*width*radius*(1-abs(across))**3)
   pigment=mix(VIOLET,AMBER,.18*(1-abs(across))**5*max(0,fr));pigment=mix(pigment,INK,.28*abs(across)**5)
   return tuple(q),pigment
  return loft(s,name,joint,f,28,22)
 for sign in (-1,1):
  lr='left' if sign<0 else 'right';foot='foot_'+lr;arm=lr
  if small:
   blade('swept folded juvenile leaf '+lr,arm,(sign*8,32,0),(sign*43,11,6),8,4,(sign*4,4,-1))
  else:
   blade('broad outward drooping leaf paddle '+lr,arm,(0,19,0),(sign*(r+20),48,5),12,6,(sign*15,2,5))
  # root branch is anatomically grown into broad planted leaf foot.
  tube(s,'root leg '+lr,foot,[(sign*8,41,-2,0,0),(sign*11,29,0,8,7),(sign*15,12,3,7,7),(sign*15,9,3,0,0)],VIOLET,n=24,m=18)
  ell(s,'planted root pad '+lr,foot,(sign*15,9,3),(11,9,12))
  if not small:
   # Rounded striped ripe grain bundles flank the central seed/entrance.
   def pod(t,a):
    q=sin(pi*t);dx=15*q*cos(a);dy=-19*cos(pi*t);dz=18*q*sin(a)
    ang=math.radians(sign*23);x=dx*cos(ang)-dy*sin(ang);dy2=dx*sin(ang)+dy*cos(ang)
    rib=cos(9*a+1.4*t)
    w=mix(AMBER,VIOLET,.20*(.5+.5*rib)**4+.30*max(0,-dy/19)**3)
    if adult:
     # Actual teal seams between the mature angular rice bundles,
     # with bright amber outer hull and tapered pointed end.
     cut=max(0,1-abs(t-(.19+.08*cos(a)))*11)
     rim=max(0,1-abs(abs(sin(a))-.78)*7)
     w=mix(w,VIOLET,.92*max(cut,rim*.70))
    return (30*sign+x,41+dy2,-6+dz),w
   loft(s,'ripe shoulder grain bundle '+lr,'head',pod,26,32,True)
   for i in (-1,1):
    blade('floating root fan '+lr+str(i),foot,(12*sign,18,i*4),(sign*52,7,i*31),10,6,(sign*4,6,i*5))
   blade('folded brow reed '+lr,'head',(0,y+5,18),(32*sign,y+17,7),8,3,(sign*2,1,2))
 count=5 if adult else 1 if small else 2
 # Seed panicle clusters with folded husks and a real hull ridge on
 # hanging kernels. Same original two dynamic crown owners/pivots.
 for i in range(count):
  side=-1 if i*2<count-1 else 1
  spread=2*i-count+1;x=25 if small else spread*10+side*10
  yy=92-spread*spread*.85+side*3
  joint='crest' if side<0 or small else 'crest_right'
  def stalk(t,a):
   bend=pi*.68*t;front=sin(a);across=cos(a)
   w=(3.6-t)*max(0,min(1,7*sin(pi*t)))
   p=(x*(.21+.52*(1-cos(bend)))+w*across*cos(bend),48+(yy-48)*sin(bend)-w*across*side*sin(bend),-8+3*t+front*w)
   return p,mix(VIOLET,AMBER,.14*abs(front)**4)
  loft(s,'arched rice panicle '+str(i),joint,stalk,28,16)
  for j in range(2):
   reach=1 if j==0 else .63
   def kernel(t,a):
    f=sin(a);u=cos(a);span=sin(pi*t)**.68
    px=x*reach+side*4*(1-2*t)+5*u*span
    py=yy-22-3*j+24*t;pz=-4+span*(4.4*f+1.2*abs(u))
    w=mix(AMBER,WHITE,.42*span*max(0,1-4*abs(u))*max(0,f))
    w=mix(w,VIOLET,.15*(abs(u)**5))
    return (px,py,pz),w
   loft(s,'suspended folded rice kernel '+str(i)+'-'+str(j),joint,kernel,22,20,True)
for s,stage in [('riceling',1),('reedraft',2),('zizalith',3)]:rice(s,stage)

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
 assert abs(summary[s]['bounds_min'][1])<1e-5,summary
with open(os.path.join(OUT,'rice-family.json'),'w')as f:json.dump({'schema':1,'parts':parts},f,separators=(',',':'))
with open(os.path.join(OUT,'validation.json'),'w')as f:json.dump(summary,f,indent=2)
# editable source, same native centerline coordinates; separately isolated collections.
for s,obs in species_objects.items():
 c=bpy.data.collections.new(s);bpy.context.scene.collection.children.link(c)
 for ob in obs:
  for old in list(ob.users_collection):old.objects.unlink(ob)
  c.objects.link(ob)
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT,'rice-family.blend'))
if '--mesh-only' in __import__('sys').argv: raise SystemExit(0)
# studio render of EXACT evaluated meshes (no replacement image); camera three-quarter views.
scene=bpy.context.scene;scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=64;scene.cycles.use_denoising=False
scene.render.resolution_x=720;scene.render.resolution_y=584;scene.render.resolution_percentage=100
scene.world.color=(.35,.35,.35);scene.view_settings.view_transform='Standard'
bpy.ops.object.camera_add();cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=1.95
def target(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
for pos,power,size in [((2,-3,4),420,3),((-3,-1,2),225,3),((1,3,3),300,2)]:
 bpy.ops.object.light_add(type='AREA',location=pos);l=bpy.context.object;l.data.energy=power;l.data.shape='DISK';l.data.size=size;target(l,(0,0,.35))
for s,obs in species_objects.items():
 if s not in ('zizalith',): continue
 for t,oo in species_objects.items():
  for ob in oo:ob.hide_render=(s!=t)
 cam.data.ortho_scale=1.35 if s=='riceling' else 1.60 if s=='reedraft' else 1.85
 for label,loc in [('front',(2.3,-3.2,1.8)),('rear',(-2.6,3.4,1.7))]:
  cam.location=loc;target(cam,(0,.03,.48));scene.render.filepath=os.path.join(OUT,s+'-'+label+'.png');bpy.ops.render.render(write_still=True)
print(json.dumps(summary,indent=2))
