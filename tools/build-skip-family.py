"""Editable native art authoring: blender -b -t 8 --python-exit-code 1 -P build-skip-family.py."""
import bpy, bmesh, math, json, os, collections
from mathutils import Vector
from math import sin,cos,pi,sqrt
ROOT=os.path.dirname(os.path.abspath(__file__)); OUT=os.path.join(ROOT,'output')
os.makedirs(OUT,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
parts=[]; species_objects={}; material={}
WHITE=(1,0,0); AMBER=(0,1,0); VIOLET=(0,0,1); INK=(0,0,0)
palettes={'tussnip':[(255,255,255),(189,213,82),(57,115,57),(0,0,0)],'silksod':[(255,255,255),(156,164,74),(74,82,32),(0,0,0)],'dakotaskip':[(255,255,255),(246,180,57),(98,57,32),(0,0,0)]}
def mix(a,b,t): return tuple(x+(y-x)*max(0,min(1,t)) for x,y in zip(a,b))
def V(p):return Vector((p[0]/100,-p[2]/100,p[1]/100))
def native(p):return [round(p.x*100,6),round(p.z*100,6),round(-p.y*100,6)]
def lin(s):s=s/255;return s/12.92 if s<=.04045 else ((s+.055)/1.055)**2.4
def mat(species,glass):
 key=species,glass
 if key in material:return material[key]
 m=bpy.data.materials.new(species+(' eye/chitin' if glass else ' grass and wing scales'));m.use_nodes=True
 nt=m.node_tree;n=nt.nodes;link=nt.links.new
 bs=n.get('Principled BSDF');bs.inputs['Roughness'].default_value=.36 if glass else .72
 bs.inputs['Coat Weight'].default_value=.15 if glass else .02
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
 if species=='dakotaskip' and 'white arrow' not in name:
  n=max(10,round(n*.82));m=max(12,round(m*.82))
 elif species=='silksod':
  n=max(10,round(n*.90));m=max(12,round(m*.90))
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
def skipper(s,stage):
 larva=stage==1;pupa=stage==2;adult=stage==3
 # Continuous real folded leaf blade with centerline relief and optional
 # adult wing pattern: distinct actual leaf vs scale-wing anatomy.
 def blade(name,j,base,tip,width,depth,bend,c=VIOLET,pattern='leaf',n=24,m=20):
  base=Vector(base);tip=Vector(tip);axis=(tip-base).normalized();U=axis.cross(Vector((0,0,1)))
  if U.length<.01:U=axis.cross(Vector((0,1,0)))
  U.normalize();W=U.cross(axis).normalized();B=Vector(bend);B-=axis*B.dot(axis)
  def f(t,a):
   u=cos(a);v=sin(a);q=sin(pi*t)**(.52 if pattern=='arrow' else .64)
   fan=width*q*(.6+.66*t if pattern=='arrow' else 1-.15*t)
   vein=max(0,1-8*abs(u));branch=(.5+.5*cos(25*t-8*abs(u)))**6
   p=base.lerp(tip,t)+B*q+U*u*fan+W*q*(v*depth*(.85-.35*t)+.65*vein*max(0,v))
   w=c
   if pattern=='arrow':
    ch=t+.27*abs(u)
    # exact source arrow and marginal brown edge; narrow smooth pigment
    # transitions remain fixed to the wing on both faces.
    band=max(0,min(1,(ch-.66)*24))*max(0,min(1,(.86-ch)*24))
    edge=max(0,min(1,(abs(u)-.85)*12),min(1,max(0,(.19-t)*18)),min(1,max(0,(t-.92)*18)))
    w=mix(AMBER,WHITE,band);w=mix(w,VIOLET,edge)
    w=mix(w,VIOLET,.82*max(0,min(1,(ch-.86)*15)))
    w=mix(w,VIOLET,.24*vein*max(0,.44-t))
   elif pattern=='hood':
    w=mix(AMBER,VIOLET,max(0,min(1,(abs(u)-.63)*3)));w=mix(w,WHITE,.13*vein)
   elif pattern=='leaf':
    w=mix(c,AMBER,.40*vein+.12*branch);w=mix(w,INK,.15*abs(u)**4)
   return tuple(p),w
  return loft(s,name,j,f,n,m)
 def eyes(y,z,sp,sz,white=True):
  for sg in (-1,1):
   lr='left' if sg<0 else 'right'
   ell(s,'eye socket '+lr,'lid_0',(sg*sp,y,z-3),(sz*.88,sz*1.15,sz*.55),WHITE if white else VIOLET,shade=False,n=14,m=18)
   ell(s,'inset iris '+lr,'lid_0',(sg*sp,y,z+.2),(sz*.72,sz*.91,sz*.36),AMBER if adult else VIOLET,shade=False,n=12,m=16)
   ell(s,'animated dark pupil '+lr,'focus_0',(sg*sp,y+.25,z+sz*.31),(sz*.49,sz*.72,sz*.27),INK,shade=False,n=12,m=16)
   ell(s,'eye gleam '+lr,'focus_0',(sg*sp-sz*.15,y+sz*.26,z+sz*.52),(sz*.15,sz*.19,sz*.10),WHITE,shade=False,n=10,m=12)
   ell(s,'upper eyelid '+lr,'edge_0',(sg*sp,y+sz*.72,z+sz*.22),(sz*.72,sz*.13,sz*.21),VIOLET,shade=False,n=10,m=12)
 def brow(sign,c,rr,angle):
  ell(s,'moving brow '+str(sign),'brow_left' if sign<0 else 'brow_right',c,rr,AMBER,angle,shade=False,n=12,m=16)
 if larva:
  # Segmented tapered caterpillar abdomen with true raised ridges
  # and grass tail. This is one continuous body, no ball stack.
  def belly(t,a):
   x=cos(a);up=sin(a);groove=abs(sin(pi*(3.2*t+.12*up)))
   r=sin(pi*t)**.5*(.92+.11*groove)
   p=(20*r*x,25+8*t+4*t*(1-t)+19*r*up,26-67*t)
   w=mix(VIOLET,AMBER,max(0,min(1,(groove-.25)*5)));w=mix(w,VIOLET,max(0,min(1,(abs(x)-.89)*12))*max(0,min(1,(groove-.8)*5)))
   return p,w
  loft(s,'segmented grass-clipping larval abdomen','body',belly,30,32)
  blade('upturned larval leaf tail','body',(0,23,-27),(0,55,-41),10,8,(0,4,-1),VIOLET)
  blade('small leaf tail highlight','body',(0,32,-32),(0,51,-37),5,4,(0,1,-1),AMBER)
  ell(s,'gentle round larval head','head',(0,40,22),(22,22,22),AMBER,shade=False,n=24,m=30)
  eyes(41,41,11,7)
  ell(s,'pale grass-clipping cheek','head',(0,30,39),(15,8,7),WHITE,shade=False,n=16,m=20)
  ell(s,'open larval mouth','jaw',(0,27,43),(10,6,5),INK,shade=False,n=14,m=18)
  ell(s,'green lower mouth','jaw',(0,24,46),(6,3,3),AMBER,shade=False,n=12,m=16)
  ell(s,'dark clamping chin','jaw',(0,21,41),(9,4,6),VIOLET,shade=False,n=12,m=18)
  blade('central grass sprout','head',(0,54,22),(0,76,8),6,4,(0,1,2),VIOLET)
  for sign in (-1,1):
   lr='left' if sign<0 else 'right';crest='crest' if sign<0 else 'crest_right'
   brow(sign,(sign*10,49,39),(8,3,4),-sign*9)
   blade('articulated clipping grass sprout '+lr,crest,(sign*4,54,16),(sign*17,76,4),7,4,(sign*3,0,0),VIOLET)
   tube(s,'small larval mandible '+lr,'jaw',[(sign*12,28,40,0,0),(sign*9,25,45,6,4),(sign*4,22,52,0,0)],VIOLET,n=16,m=12)
   blade('raised head grass ridge '+lr,'head',(sign*2,56,34),(sign*16,60,20),6,5,(sign,1,0),AMBER)
   for joint,root,toe,radii in [('foot_'+lr,(sign*6,28,7),(sign*14,9,13),(7,9,9)),('hind_'+lr,(sign*7,30,-15),(sign*14,11,-19),(8,11,9))]:
    tube(s,'rooted larval proleg '+joint,joint,[(*root,0,0),((root[0]+toe[0])/2,(root[1]+toe[1])/2,(root[2]+toe[2])/2,6,5),(*toe,0,0)],VIOLET,n=18,m=14)
    ell(s,'planted larval proleg pad '+joint,joint,toe,radii,VIOLET,shade=False,n=12,m=16)
 elif pupa:
  # The chrysalis is a real closed plant sleeping bag, with overlapping
  # folded sod bands and visible white thread cross-stitches.
  def core(t,a):
   q=sin(pi*t)**.60;u=cos(a);v=sin(a);rib=cos(a*12+5*t)
   p=(32*q*u*(1+.022*rib),4+78*t,-2+28*q*v)
   return p,mix(VIOLET,AMBER,.13*(.5+.5*rib)**4)
  loft(s,'tapered cocoon grass body','body',core,34,36)
  ell(s,'dark recessed pupa face','head',(0,54,11),(24,19,18),VIOLET,shade=False,n=20,m=24)
  eyes(54,31,10,6)
  for sign in (-1,1):
   lr='left' if sign<0 else 'right'
   brow(sign,(sign*10,61,26),(9,3,5),-sign*14)
   blade('white small hood seam '+lr,'head',(sign*6,61,26),(sign*16,73,22),3,3,(sign,0,0),WHITE,'plain',n=14,m=14)
   blade('folded side hood fiber '+lr,'head',(sign*17,54,22),(sign*27,66,9),6,5,(sign*1,1,0),AMBER)
   blade('interleaved diagonal sod hood '+lr,'head',(-sign*25,50,11),(5,92,-3),17,15,(sign*3,4,5),AMBER,'hood',n=30,m=24)
   blade('smaller hood overlap '+lr,'head',(-sign*24,54,15),(sign*13,81,10),10,10,(sign,2,0),AMBER,'hood')
   foot='foot_'+lr;toe=(sign*16,9,0)
   tube(s,'sleeping bag grounded foot '+lr,foot,[(sign*8,43,0,0,0),(sign*12,23,0,7,6),(*toe,0,0)],VIOLET,n=18,m=14)
   ell(s,'planted foot '+lr,foot,toe,(9,9,11),VIOLET,shade=False,n=14,m=16)
  blade('high folded leaf hood tip','head',(-14,60,0),(12,102,-12),19,14,(-4,4,3),AMBER,'hood',n=32,m=24)
  blade('white hood stitch edge','head',(-19,69,15),(8,96,-6),3,4,(1,1,0),WHITE,'plain',n=18,m=14)
  # Broad bands molded around body with layered seams and actual X threads.
  for i in range(3):
   ell(s,'overlapping wrapped sod band '+str(i),'body',(0,15+13*i,8),(32,11,23),AMBER,13,shade=False,n=16,m=22)
   h=19+18*i
   ell(s,'rear folded sod band '+str(i),'body',(0,h+4,-15),(32,11,15),AMBER,-19,shade=False,n=16,m=22)
   for z in (-1,1):
    for k in (-1,1):
     # Each X sewn in actual three-dimensional silk fiber.
     tube(s,'white crossing silk stitch '+str(i)+str(z)+str(k),'body',[(8,h+(6 if k<0 else 0),z*29,0,0),(13.5,h+3,z*28,1.6,1.4),(19,h+(0 if k<0 else 6),z*23,0,0)],WHITE,n=14,m=12)
 else:
  # Mature insect with real broad wing scales, narrow tapered abdomen,
  # fuzzy thorax and four independent courier-arrow wing sheets.
  def thorax(t,a):
   q=sin(pi*t)**.74;u=cos(a);v=sin(a)
   p=(15*q*u,20+46*t,-3+21*q*v)
   c=mix(VIOLET,AMBER,.20*max(0,v)*max(0,(t-.5)*2));return p,c
  loft(s,'adult dark segmented skipper body','body',thorax,30,32)
  ell(s,'gold skipper thorax','body',(0,54,7),(19,13,20),AMBER,shade=False,n=20,m=24)
  ell(s,'mature golden skipper head','head',(0,68,12),(19,19,19),AMBER,shade=False,n=22,m=28)
  eyes(68,26,11,9,False)
  tube(s,'curled nectar feeding proboscis','jaw',[(0,61,25,0,0),(0,53,33,3,2),(0,56,39,2,2),(0,60,37,0,0)],VIOLET,n=20,m=14)
  for sign in (-1,1):
   lr='left' if sign<0 else 'right';arm=lr;tip='tip_'+lr;crest='crest' if sign<0 else 'crest_right'
   # Native feelers base [6,77,11], height23.
   tube(s,'slender skipper club antenna '+lr,crest,[(sign*6,77,11,0,0),(sign*12,97,14,3,2.5),(sign*19,100,20,2,2),(sign*21,101,20,0,0)],VIOLET,n=18,m=14)
   ell(s,'amber antenna club '+lr,crest,(sign*19,100,20),(5,5,5),AMBER,shade=False,n=12,m=14)
   blade('white cheek ruff '+lr,'head',(sign*4,60,22),(sign*22,63,8),6,5,(sign,1,0),WHITE,'plain')
   brow(sign,(sign*9,77,23),(8,3,4),-sign*11)
   tube(s,'wing base musculature '+lr,arm,[(sign*7,51,-1,0,0),(sign*20,54,-5,9,9),(sign*41,59,-9,11,9),(sign*42,59,-9,0,0)],VIOLET,n=20,m=16)
   blade('white ventral thorax fur '+lr,'body',(sign*3,61,21),(sign*19,42,15),7,6,(sign,1,0),WHITE,'plain')
   blade('gold scale shoulder '+lr,'body',(sign*5,60,-8),(sign*11,33,-22),9,6,(sign,1,0),AMBER,'plain')
   for xx,yy,bow in [(80,105,7),(64,9,-3)]:
    blade(('forewing' if yy>50 else 'hindwing')+' white arrow '+lr,tip,(sign*6,48,0),(sign*xx,yy,-23),24 if yy>50 else 20,5.3,(sign*4,bow,2),AMBER,'arrow',n=40,m=34)
   for i in (-1,0,1):
    joint='hind_'+lr if i==-1 else 'foot_'+ (lr if i==1 else ('right' if lr=='left' else 'left'))
    knee=(sign*13,26,21*i);toe=(sign*21,4,28*i)
    tube(s,'articulated six-legged skipper leg '+lr+str(i),joint,[(sign*4,43,i*5,0,0),(sign*8,37,i*12,5,4),(*knee,4,4),(toe[0],toe[1]+1,toe[2],2.3,2.3),(*toe,0,0)],VIOLET,n=20,m=14)
    ell(s,'small foot tarsus '+lr+str(i),joint,toe,(4,4,6),VIOLET,shade=False,n=10,m=14)
    for claw in (-1,1):
     tube(s,'tiny gripping tarsal toe '+lr+str(i)+str(claw),joint,[(toe[0],5,toe[2]+2,0,0),(toe[0]+claw*2,3,toe[2]+5,1.6,1.5),(toe[0]+claw*3,1,toe[2]+9,0,0)],VIOLET,n=12,m=10)
for s,stage in [('tussnip',1),('silksod',2),('dakotaskip',3)]:skipper(s,stage)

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
 # Native Model::finish uses original authored rest bound.
with open(os.path.join(OUT,'skip-family.json'),'w')as f:json.dump({'schema':1,'parts':parts},f,separators=(',',':'))
with open(os.path.join(OUT,'validation.json'),'w')as f:json.dump(summary,f,indent=2)
# editable source, same native centerline coordinates; separately isolated collections.
for s,obs in species_objects.items():
 c=bpy.data.collections.new(s);bpy.context.scene.collection.children.link(c)
 for ob in obs:
  for old in list(ob.users_collection):old.objects.unlink(ob)
  c.objects.link(ob)
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT,'skip-family.blend'))
# studio render of EXACT evaluated meshes (no replacement image); camera three-quarter views.
scene=bpy.context.scene;scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=64;scene.cycles.use_denoising=False
scene.render.resolution_x=720;scene.render.resolution_y=584;scene.render.resolution_percentage=100
scene.world.color=(.35,.35,.35);scene.view_settings.view_transform='Standard';scene.view_settings.exposure=-.65
bpy.ops.object.camera_add();cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=1.95
def target(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
for pos,power,size in [((2,-3,4),420,3),((-3,-1,2),225,3),((1,3,3),300,2)]:
 bpy.ops.object.light_add(type='AREA',location=pos);l=bpy.context.object;l.data.energy=power;l.data.shape='DISK';l.data.size=size;target(l,(0,0,.35))
for s,obs in species_objects.items():
 for t,oo in species_objects.items():
  for ob in oo:ob.hide_render=(s!=t)
 cam.data.ortho_scale=1.43 if s=='tussnip' else 1.62 if s=='silksod' else 2.17
 for label,loc in [('front',(2.3,-3.2,1.8)),('rear',(-2.6,3.4,1.7))]:
  cam.location=loc;target(cam,(0,.03,.46 if s=='tussnip' else .52));scene.render.filepath=os.path.join(OUT,s+'-'+label+'.png');bpy.ops.render.render(write_still=True)
print(json.dumps(summary,indent=2))
