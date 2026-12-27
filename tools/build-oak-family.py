"""Editable native art authoring: blender -b -t 8 --python-exit-code 1 -P build-oak-family.py."""
import bpy, bmesh, math, json, os, collections
from mathutils import Vector
from math import sin,cos,pi,sqrt
ROOT=os.path.dirname(os.path.abspath(__file__)); OUT=os.path.join(ROOT,'output')
os.makedirs(OUT,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
parts=[]; species_objects={}; material={}
WHITE=(1,0,0); AMBER=(0,1,0); VIOLET=(0,0,1); INK=(0,0,0)
palettes={'burrbud':[(255,255,255),(205,172,98),(82,139,65),(0,0,0)],'burroot':[(255,255,255),(180,148,82),(57,115,65),(0,0,0)]}
def mix(a,b,t): return tuple(x+(y-x)*max(0,min(1,t)) for x,y in zip(a,b))
def V(p):return Vector((p[0]/100,-p[2]/100,p[1]/100))
def native(p):return [round(p.x*100,6),round(p.z*100,6),round(-p.y*100,6)]
def lin(s):s=s/255;return s/12.92 if s<=.04045 else ((s+.055)/1.055)**2.4
def mat(species,glass):
 key=species,glass
 if key in material:return material[key]
 m=bpy.data.materials.new(species+(' nut shell' if glass else ' bark and foliage'));m.use_nodes=True
 nt=m.node_tree;n=nt.nodes;link=nt.links.new
 bs=n.get('Principled BSDF');bs.inputs['Roughness'].default_value=.43 if glass else .72
 bs.inputs['Coat Weight'].default_value=.11 if glass else .02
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
 if species=='burroot':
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
def oak(s,adult):
 # Smoothly pointed juvenile acorn becomes low, ridged wooden nut knot.
 def nut(t,a):
  f=sin(a);x=cos(a);ridge=cos(10*a+1.3*t)
  span=sin(pi*t)**.57*(.89+.25*t+.045*ridge)
  width=35 if adult else 23
  p=(x*width*span,6+50*t,24*f*span)
  c=mix(AMBER,VIOLET,(.34 if adult else .22)*(.5+.5*ridge)**4*span)
  c=mix(c,INK,.18*max(0,-ridge)**6*span if adult else .04*max(0,-ridge))
  return p,c
 loft(s,'furrowed mature woody knot' if adult else 'tapered acorn shell','body',nut,32,44,True)
 ell(s,'mature low rounded face' if adult else 'gentle acorn face','head',(0,47,9),(23,21,20),AMBER,shade=False,glass=True,n=24,m=32)
 for sign in (-1,1):
  lr='left' if sign<0 else 'right'
  # Adult narrowing pupils and angular lid are expression changes,
  # not a copy of juvenile eyes.
  ell(s,'ivory eye socket '+lr,'lid_0',(sign*10,46,26),(5.8,5.8 if adult else 6.8,3.6),WHITE,tilt=sign*8 if adult else 0,shade=False)
  ell(s,'animated oval pupil '+lr,'focus_0',(sign*10,46,29),(3.35,4.3 if adult else 5.1,2.3),INK,shade=False)
  ell(s,'small eye glint '+lr,'focus_0',(sign*10-1,47.6,30.9),(.95,1.15,.7),WHITE,shade=False,n=10,m=14)
  ell(s,'expressive upper lid '+lr,'edge_0',(sign*10,50,28.6),(4.5,1.2 if adult else .75,1.3),VIOLET,tilt=sign*12 if adult else 0,shade=False,n=12,m=18)
 ell(s,'calm mature mouth' if adult else 'gentle seed smile','head',(0,39,27),(6,1.2 if adult else 2,1.8),INK,shade=False)
 # Oak's cup is an organic fringed acorn cup: irregular, overlapping
 # scale-like bosses with darker grooves, modeled on actual surface.
 def cup(t,a):
  f=sin(a);x=cos(a);fringe=cos(15*a+3*t);span=sin(pi*t)**.54
  # 5 rows of overlapping angular scales, staggered in each row.
  scale=(.5+.5*cos(31*t+2*fringe))**4
  w=(30+2*fringe+2.2*scale)*span
  p=(x*w,54+20*t+span*fringe*2,3+w*f)
  c=mix(VIOLET,AMBER,.045*(1+fringe)+.10*scale)
  c=mix(c,INK,.15*(1-scale)*max(0,-fringe)**3)
  return p,c
 loft(s,'true fringed acorn cup with raised scale relief','crest',cup,32,60)
 # Separate 14 organically pointed cup fringe bracts (whole crest),
 # each curves downward from cup edge and embedded into the cup body.
 for i in range(14):
  a=2*pi*i/14;rad=cos(a);front=sin(a);length=5.5 if adult else 4.5
  ctr=[(rad*25,64,3+front*25,0,0),(rad*29,63,3+front*29,2.9,2.2),(rad*31,59,3+front*31,2.2,1.6),(rad*(31+length*.35),55.5,3+front*(31+length*.35),0,0)]
  tube(s,'curved fringed acorn cup scale '+str(i),'crest',ctr,VIOLET,n=12,m=12)
 # Root/leaf fans share native owners. Oak leaves have genuine rounded
 # sinuous lobes, a raised vein and branching vein networks.
 def leaf(name,j,base,tip,width,depth,bend):
  base=Vector(base);tip=Vector(tip);axis=(tip-base).normalized();U=axis.cross(Vector((0,0,1))).normalized();W=axis.cross(U).normalized()
  def f(t,a):
   x=cos(a);z=sin(a);span=sin(pi*t)**.65;lobe=1+.23*cos(6*pi*t)
   p=base.lerp(tip,t)+Vector(bend)*span+U*x*width*span*lobe+W*(z*depth*span+.8*span*max(0,z)*(1-abs(x))**4)
   mid=max(0,1-5*abs(x));branch=(.5+.5*cos(21*t-7*abs(x)))**6
   c=mix(VIOLET,AMBER,.43*max(mid,.55*branch));c=mix(c,INK,.13*abs(x)**5)
   return tuple(p),c
  return loft(s,name,j,f,30,26)
 for sign in (-1,1):
  lr='left' if sign<0 else 'right';arm=lr;tip='tip_'+lr;crest='crest' if sign<0 else 'crest_right';foot='foot_'+lr
  tube(s,'woody walking root '+lr,foot,[(sign*10,27,2,0,0),(sign*13,22,4,10,8),(sign*18,6,8,7,6),(sign*18,3,11,0,0)],AMBER,n=22,m=20)
  for i in range(3 if adult else 1):
   # Native original tip and ribbon center coordinates preserved.
   def fan(t,a):
    f=sin(a);x=cos(a);span=sin(pi*t)**.64;lobe=span*(11+3.5*cos(6*pi*t))
    mid=max(0,1-5*abs(x));branches=(.5+.5*cos(21*t-7*abs(x)))**6
    p=(sign*(45+i*6)*t,66+(31-13*i)*t-sign*lobe*x+9*span,3-12*i*t+span*(6*f+4*abs(x)+1.25*mid*max(0,f)))
    c=mix(VIOLET,AMBER,.48*max(mid,.52*branches));c=mix(c,INK,.15*abs(x)**5)
    return p,c
   loft(s,'rounded lobed oak leaf fan '+lr+str(i),crest,fan,34,30)
  if adult:
   leaf('rear oak leaf '+lr,crest,(0,64,-4),(sign*18,82,-40),15,10,(sign*2,5,-3))
   leaf('spreading woody guardian shoulder leaf '+lr,arm,(0,40,-7),(sign*57,48,-21),14,12,(sign*4,4,-4))
   for i in (-1,0,1):
    # Broad root traces separate into four salient spreading soil
    # contact groups across the whole guardian. Native three tip
    # branches each side kept for outer branching roots.
    a=(sign*24,24,4*i);b=(sign*(49-i*i*7),6,23*i)
    tube(s,'gnarled spreading root branch '+lr+str(i),tip,[(*a,0,0),(sign*30,20,9*i,11,9),(b[0]-sign*5,b[1]+4,b[2]-4*i,6,5),(*b,0,0)],AMBER,n=26,m=20,ridge=.06)
  else:
   tube(s,'little acorn arm '+lr,arm,[(5*sign,40,2,0,0),(sign*12,36,5,8,7),(sign*22,31,10,7,7),(sign*23,30,11,0,0)],AMBER,n=22,m=20)
   ell(s,'little rooted hand '+lr,arm,(sign*22,31,10),(8,10,9),AMBER,shade=False)
for s,adult in [('burrbud',False),('burroot',True)]:oak(s,adult)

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
 # Native Model::finish normalizes rooted geometry from exact sculpt bounds.
with open(os.path.join(OUT,'oak-family.json'),'w')as f:json.dump({'schema':1,'parts':parts},f,separators=(',',':'))
with open(os.path.join(OUT,'validation.json'),'w')as f:json.dump(summary,f,indent=2)
# editable source, same native centerline coordinates; separately isolated collections.
for s,obs in species_objects.items():
 c=bpy.data.collections.new(s);bpy.context.scene.collection.children.link(c)
 for ob in obs:
  for old in list(ob.users_collection):old.objects.unlink(ob)
  c.objects.link(ob)
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT,'oak-family.blend'))
# studio render of EXACT evaluated meshes (no replacement image); camera three-quarter views.
scene=bpy.context.scene;scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=64;scene.cycles.use_denoising=False
scene.render.resolution_x=720;scene.render.resolution_y=584;scene.render.resolution_percentage=100
scene.world.color=(.35,.35,.35);scene.view_settings.view_transform='Standard'
bpy.ops.object.camera_add();cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=1.95
def target(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
for pos,power,size in [((2,-3,4),420,3),((-3,-1,2),225,3),((1,3,3),300,2)]:
 bpy.ops.object.light_add(type='AREA',location=pos);l=bpy.context.object;l.data.energy=power;l.data.shape='DISK';l.data.size=size;target(l,(0,0,.35))
for s,obs in species_objects.items():
 if s not in ('burroot',): continue
 for t,oo in species_objects.items():
  for ob in oo:ob.hide_render=(s!=t)
 cam.data.ortho_scale=1.64 if s=='burrbud' else 1.9
 for label,loc in [('front',(2.3,-3.2,1.8)),('rear',(-2.6,3.4,1.7))]:
  cam.location=loc;target(cam,(0,.03,.54 if s=='burrbud' else .48));scene.render.filepath=os.path.join(OUT,s+'-'+label+'.png');bpy.ops.render.render(write_still=True)
print(json.dumps(summary,indent=2))
