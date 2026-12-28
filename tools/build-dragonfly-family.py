"""Editable native art authoring: blender -b -t 8 --python-exit-code 1 -P build-dragonfly-family.py."""
import bpy, bmesh, math, json, os, collections
from mathutils import Vector
from math import sin,cos,pi,sqrt
ROOT=os.path.dirname(os.path.abspath(__file__)); OUT=os.path.abspath(__import__('sys').argv[__import__('sys').argv.index('--')+1]) if '--' in __import__('sys').argv else os.path.join(ROOT,'output')
os.makedirs(OUT,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
parts=[]; species_objects={}; material={}
WHITE=(1,0,0); AMBER=(0,1,0); VIOLET=(0,0,1); INK=(0,0,0)
palettes={'skimnymph':[(255,255,255),(82,246,197),(41,74,197),(0,0,0)],'rimefoil':[(255,255,255),(57,230,255),(82,57,205),(0,0,0)]}
def clamp01(v):return max(0,min(1,v))
def mix(a,b,t): return tuple(x+(y-x)*max(0,min(1,t)) for x,y in zip(a,b))
def V(p):return Vector((p[0]/100,-p[2]/100,p[1]/100))
def native(p):return [round(p.x*100,6),round(p.z*100,6),round(-p.y*100,6)]
def lin(s):s=s/255;return s/12.92 if s<=.04045 else ((s+.055)/1.055)**2.4
def mat(species,glass):
 key=species,glass
 if key in material:return material[key]
 m=bpy.data.materials.new(species+(' faceted ice' if glass else ' chitin and membrane'));m.use_nodes=True
 nt=m.node_tree;n=nt.nodes;link=nt.links.new
 bs=n.get('Principled BSDF');bs.inputs['Roughness'].default_value=(.45 if species=='rimefoil' else .32) if glass else .58
 bs.inputs['Coat Weight'].default_value=(.06 if species=='rimefoil' else .18) if glass else .04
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
 if ' wing ' not in name:
  n=max(10,round(n*.80));m=max(12,round(m*.80))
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
def dragonfly(s,adult):
 # True narrow segmented dragonfly abdomen; sweeping upward ice boom.
 def abdomen(t,a):
  up=sin(a);x=cos(a);seg=abs(sin(pi*(5*t+.08*up)))
  q=sqrt(max(0,sin(pi*t)))*(1.34-.86*t+.08*seg)
  p=(11*q*x,33+((76 if adult else 48)-33)*t+4*(-7 if adult else 1)*t*(1-t)+10*q*up,2-81*t)
  c=mix(VIOLET,AMBER,max(0,min(1,(seg-.39)*7))*max(0,min(1,(up+.67)*5)))
  c=mix(c,WHITE,.16*max(0,up)**4*max(0,seg-.5))
  return p,c
 loft(s,'segmented tapered ice boom abdomen','body',abdomen,40,32,True)
 # Compact insect thorax and broader angular true dragonfly head.
 ell(s,'compact thoracic chitin shell','body',(0,33,0),(14,14,21),VIOLET,shade=False,n=22,m=28)
 def face(t,a):
  q=sin(pi*t)**.72;u=cos(a);v=sin(a)
  p=(20*q*u,35-13*cos(pi*t),20+15*q*v)
  c=mix(VIOLET,AMBER,.24*max(0,v)**3)
  return p,c
 loft(s,'broad dragonfly cranial shell','head',face,24,32)
 ell(s,'forward crystalline head plate','head',(0,35,31),(10,10,7),AMBER,shade=False,n=16,m=20,glass=True)
 ell(s,'central ice stripe','head',(0,38,37),(4,5,2),WHITE,shade=False,n=12,m=14)
 ell(s,'articulated mouth seam','jaw',(0,29,34),(9,4,6),INK,shade=False,n=12,m=16)
 ell(s,'articulated lower mandible','jaw',(0,26,34),(8,4,6),AMBER,shade=False,n=12,m=16)
 # Compound eye shape with small-scale physical polyhedral relief,
 # yet dynamic native pupil and upper edge maintain expression.
 def compound(sign,lr):
  def facets(t,a):
   q=sin(pi*t)**.80;u=cos(a);v=sin(a)
   bands=cos(14*a+pi*(int(t*12)%2));cells=(.5+.5*bands)*(.5+.5*cos(24*pi*t))
   ripple=1+.023*cells
   p=(sign*15+10*q*u*ripple,36-13*cos(pi*t),27+10*q*v*ripple)
   c=mix(AMBER,VIOLET,.25*(1-cells));c=mix(c,WHITE,.10*max(0,v)**3*max(0,cells))
   return p,c
  loft(s,'faceted compound eye body '+lr,'head',facets,30,36,True)
  ell(s,'outer ice iris '+lr,'lid_0',(sign*15,37,35),(7.9,9.5,4.1),VIOLET,shade=False,n=16,m=22)
  ell(s,'dark centered compound gaze '+lr,'focus_0',(sign*15,37.4,38.5),(5.1,7.4 if not adult else 6.2,2.5),INK,shade=False,n=14,m=18)
  ell(s,'small reflected eye gleam '+lr,'focus_0',(sign*15-1.5,39.8,40.5),(1.3,1.8,.7),WHITE,shade=False,n=10,m=14)
  ell(s,'moving upper compound eye edge '+lr,'edge_0',(sign*15,43.9,38),(6.5,1.1,1.5),VIOLET,shade=False,n=12,m=16)
 # A distinct crisp four-wing ice sail shape with longitudinal spar,
 # real vein relief plus color cells on both surfaces; no detach.
 def blade(name,j,base,tip,width,depth,bend,wing=False,n=26,m=22):
  base=Vector(base);tip=Vector(tip);axis=(tip-base).normalized();U=axis.cross(Vector((0,0,1)))
  if U.length<.01:U=axis.cross(Vector((0,1,0)))
  U.normalize();W=U.cross(axis).normalized();B=Vector(bend);B-=axis*B.dot(axis)
  if adult and wing:
   # Four actual broad sails, not coplanar narrow paddles. The upper
   # wing presents one oblique face, the lower nearly horizontal foil
   # catches native overhead light. Motion stays on existing tip joint.
   is_lower=name.endswith('1')
   sign=-1 if 'left' in name else 1
   theta=math.radians((40 if not is_lower else 72)*sign)
   oldU,oldW=U,W;U=oldU*cos(theta)+oldW*sin(theta);W=-oldU*sin(theta)+oldW*cos(theta)

  def f(t,a):
   u=cos(a);v=sin(a);q=sin(pi*t)**(.50 if adult and wing else .70);w=width*q*(.54+.67*t if wing else 1-.36*t)
   if adult and wing:
    # The tapered organic sail is broad through its central third,
    # with a swept narrow root and close rounded wingtip.
    w=width*q*(.68+.50*t)*(1+.10*u*sin(pi*t))
   spar=max(0,1-8*abs(u));vein=max(0,1-13*abs(t-.52-.18*abs(u)))
   p=base.lerp(tip,t)+B*q+U*u*w+W*q*(v*depth*(.90-.35*t)+.7*max(0,v)*spar+.32*vein*max(0,v))
   if wing:
    edge=max(0,min(1,(abs(u)-.86)*10),min(1,max(0,(.18-t)*18)))
    if adult:
     # Pale wing fields, real blue longitudinal spar and a thick
     # leading edge. Smaller trailing edge; dark leading stripe on
     # both broad membrane faces, never a wash of shiny plastic.
     lead=u if 'left' in name else -u
     edge=max(clamp01((lead-.64)*5),clamp01((-lead-.91)*10),clamp01((.15-t)*16))
     vein2=max(0,1-15*abs(t-.29-.17*abs(u)))
     vein3=max(0,1-15*abs(t-.73-.12*abs(u)))
     c=mix(WHITE,AMBER,max(.9*spar,.75*vein,.65*vein2,.65*vein3,.50*clamp01((abs(u)-.63)*4)))
    else:c=mix(AMBER,WHITE,.25*max(spar,vein))
    c=mix(c,VIOLET,edge)
    c=mix(c,VIOLET,max(0,1-18*abs(t-.83))*max(0,min(1,(abs(u)-.57)*5))*.88)
   else:c=mix(AMBER,VIOLET,max(0,min(1,(abs(u)-.65)*4)))
   return tuple(p),c
  return loft(s,name,j,f,n,m,wing)
 for sign in (-1,1):
  lr='left' if sign<0 else 'right';crest='crest' if sign<0 else 'crest_right';arm=lr;tip='tip_'+lr
  compound(sign,lr)
  ell(s,'articulated icy brow '+lr,'brow_'+lr,(sign*14,46,32),(9,3,5),AMBER,sign*(22 if adult else -7),shade=False,n=12,m=18)
  blade('backward head ice crest '+lr,'head',(sign*14,44,26),(sign*24,52,5),6,5,(sign,2,0),False,20,16)
  tube(s,'small ice mandible '+lr,'jaw',[(sign*8,28,34,0,0),(sign*7,27,38,3,2),(sign*6,25,42,0,0)],WHITE,n=16,m=12)
  blade('articulated angular ice antenna '+lr,crest,(sign*3,40,18),(sign*10,58,1),6,5,(sign*1,2,0),False,24,20)
  blade('glint ice antenna '+lr,crest,(sign*3,42,21),(sign*10,58,4),4,4,(sign,2,0),False,18,16)
  tail=69 if adult else 45
  blade('forked ice steering abdomen tip '+lr,'body',(0,tail-4,-59),(sign*13,tail+13,-94),7,4,(sign*3,0,0),False,24,20)
  span=92 if adult else 33;h=83 if adult else 48
  for i in (0,1):
   a=(sign*7,36,9-15*i);end=(sign*(span-9*i),h-25*i,-18-30*i)
   ell(s,'wing socket '+lr+str(i),arm,a,(7,7,7),AMBER,shade=False,n=12,m=16)
   blade(('mature taut white foil wing ' if adult else 'small ice paddle wing ')+lr+str(i),tip if adult else arm,a,end,(25 if i==0 else 28) if adult else 10,2.9 if adult else 4.5,(sign*3,11-4*i,0),True,36,30)
  # True six segmented ice runner legs, opposite middle owner, same
  # native original stance and contacts. 6 organically attached
  # blade-edge pads instead of disconnected skates.
  for i in (-1,0,1):
   joint='hind_'+lr if i==-1 else 'foot_'+ (lr if i==1 else ('right' if lr=='left' else 'left'))
   knee=(sign*23,26,i*21);toe=(sign*31,4,i*28)
   root=(sign*(4 if adult else 7),34 if adult else 23,i*(5 if adult else 12))
   tube(s,'articulated dragonfly limb '+lr+str(i),joint,[(*root,0,0),(sign*14,30,i*16,5,4),(*knee,4,4),(toe[0],5,toe[2],2.5,2.5),(*toe,0,0)],VIOLET,n=20,m=16)
   ell(s,'six contact leg tarsus '+lr+str(i),joint,toe,(4,4,6),VIOLET,shade=False,n=12,m=16)
   # Long, sharp bottom edge in source iced foot anatomy, true local
   # closed convex shoe surface joins leg at its tarsus.
   def pad(t,a):
    q=sin(pi*t)**.42;u=cos(a);v=sin(a);zloc=-17*cos(pi*t);x=5*q*u;y=2+2*q*v
    angle=math.radians(sign*11);px=sign*31+x*cos(angle)+zloc*sin(angle);pz=i*28+1-x*sin(angle)+zloc*cos(angle)
    c=mix(AMBER,WHITE if adult else VIOLET,max(0,min(1,(-v+.15)*2.5)))
    return (px,y,pz),c
   loft(s,'blade-edged ice running foot '+lr+str(i),joint,pad,24,20,True)
   tube(s,'tapered ice foot leading edge '+lr+str(i),joint,[(sign*30,8,i*28,0,0),(sign*31,5,i*28+5,5,3),(sign*35,2,i*28+14,0,0)],AMBER,n=16,m=14)
for s,adult in [('skimnymph',False),('rimefoil',True)]:dragonfly(s,adult)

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
 # Original runner pads y=0; Model::finish native scale retained.
with open(os.path.join(OUT,'dragonfly-family.json'),'w')as f:json.dump({'schema':1,'parts':parts},f,separators=(',',':'))
with open(os.path.join(OUT,'validation.json'),'w')as f:json.dump(summary,f,indent=2)
# editable source, same native centerline coordinates; separately isolated collections.
for s,obs in species_objects.items():
 c=bpy.data.collections.new(s);bpy.context.scene.collection.children.link(c)
 for ob in obs:
  for old in list(ob.users_collection):old.objects.unlink(ob)
  c.objects.link(ob)
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT,'dragonfly-family.blend'))
# studio render of EXACT evaluated meshes (no replacement image); camera three-quarter views.
scene=bpy.context.scene;scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=24;scene.cycles.use_denoising=False
scene.render.resolution_x=720;scene.render.resolution_y=584;scene.render.resolution_percentage=100
scene.world.color=(.35,.35,.35);scene.view_settings.view_transform='Standard';scene.view_settings.exposure=-.75
bpy.ops.object.camera_add();cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=1.95
def target(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
for pos,power,size in [((2,-3,4),420,3),((-3,-1,2),225,3),((1,3,3),300,2)]:
 bpy.ops.object.light_add(type='AREA',location=pos);l=bpy.context.object;l.data.energy=power;l.data.shape='DISK';l.data.size=size;target(l,(0,0,.35))
for s,obs in species_objects.items():
 for t,oo in species_objects.items():
  for ob in oo:ob.hide_render=(s!=t)
 cam.data.ortho_scale=1.78 if s=='skimnymph' else 2.42
 for label,loc in [('front',(2.3,-3.2,1.8)),('rear',(-2.6,3.4,1.7)),('side',(4.1,-1.5,1.8))]:
  cam.location=loc;target(cam,(0,.27,.45));scene.render.filepath=os.path.join(OUT,s+'-'+label+'.png');bpy.ops.render.render(write_still=True)
print(json.dumps(summary,indent=2))
