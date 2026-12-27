"""Editable native art authoring: blender -b -t 8 --python-exit-code 1 -P build-hare-family.py."""
import bpy, bmesh, math, json, os, collections
from mathutils import Vector
from math import sin,cos,pi,sqrt
ROOT=os.path.dirname(os.path.abspath(__file__)); OUT=os.path.join(ROOT,'output')
os.makedirs(OUT,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
parts=[]; species_objects={}; material={}
WHITE=(1,0,0); AMBER=(0,1,0); VIOLET=(0,0,1); INK=(0,0,0)
palettes={'flurrit':[(255,255,255),(255,164,213),(74,74,205),(0,0,0)],'hareskift':[(255,255,255),(131,246,230),(106,57,205),(0,0,0)]}
def mix(a,b,t): return tuple(x+(y-x)*max(0,min(1,t)) for x,y in zip(a,b))
def V(p):return Vector((p[0]/100,-p[2]/100,p[1]/100))
def native(p):return [round(p.x*100,6),round(p.z*100,6),round(-p.y*100,6)]
def lin(s):s=s/255;return s/12.92 if s<=.04045 else ((s+.055)/1.055)**2.4
def mat(species,glass):
 key=species,glass
 if key in material:return material[key]
 m=bpy.data.materials.new(species+(' leather' if glass else ' winter fur'));m.use_nodes=True
 nt=m.node_tree;n=nt.nodes;link=nt.links.new
 bs=n.get('Principled BSDF');bs.inputs['Roughness'].default_value=.48 if glass else .80
 bs.inputs['Coat Weight'].default_value=.05 if glass else .01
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
 # Native check_skin total cap: compensate per-component tessellation.
 n=max(10,round(n*.84));m=max(12,round(m*.84))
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
def hare(s,adult):
 L=38 if adult else 27;end=-33 if adult else 3
 # Narrow dorsal saddle and powder-white belly, one continuous
 # anatomy shaped like a crouching snowshoe hare, not stacked spheres.
 def body(t,a):
  q=sin(pi*t)**.72;u=cos(a);v=sin(a);z=(L+4)*(-cos(pi*t))
  neck=1-.18*max(0,(t-.55)*2.2);hip=1+.08*max(0,(.42-t)*2)
  lock=cos(15*a+8*t)*sin(12*pi*t)
  x=24*q*u*neck*hip*(1+.018*lock);yy=34+21*q*v*(1+.012*lock)
  fur=mix(WHITE,AMBER,max(0,min(1,(v+.2)*1.8))*(.83 if adult else .96))
  fur=mix(fur,VIOLET,.15*max(0,(abs(u)-.65)*2)*max(0,.50-t))
  return (x,yy,z),fur
 loft(s,'continuous crouched snowshoe hare body','body',body,36,44)
 # Natural swept tuft, flattened tapered fur blade, true 3D fold.
 def lock(name,j,base,tip,width,depth,bend,c=WHITE,n=26,m=20):
  base=Vector(base);tip=Vector(tip);axis=(tip-base).normalized();U=axis.cross(Vector((0,1,0)))
  if U.length<.01:U=axis.cross(Vector((1,0,0)))
  U.normalize();W=axis.cross(U).normalized()
  def f(t,a):
   u=cos(a);v=sin(a);q=sin(pi*t)**.7
   p=base.lerp(tip,t)+Vector(bend)*q+q*(U*u*width*(1-.25*t)+W*(v*depth*.78+.9*(1-abs(u))**5))
   w=mix(c,AMBER,.15*max(0,v)*(1-abs(u))**3)
   return tuple(p),w
  return loft(s,name,j,f,n,m)
 # Small soft tail vs wind-swept long drift outline, native BRUSH owner.
 ell(s,'rounded powder puff tail','brush',(0,44,-L-3),(13,12,13),WHITE,shade=False,n=18,m=26)
 if adult:
  for sign in (-1,1):
   lock('adult swept drift tail plume '+str(sign),'brush',(sign*5,43,-30),(sign*16,67,-63),12,9,(sign*1,3,-3),WHITE)
 # Sculpt skull with tapered muzzle nose plane and widened hare jowls,
 # alert eye plane, gradually directional cheek and nape locks.
 def skull(t,a):
  yy=-cos(pi*t);q=sin(pi*t)**.82;u=cos(a);f=sin(a)
  cheek=max(0,1-(yy+.30)**2*5)**2;temple=max(0,1-(yy-.42)**2*4)
  width=21*q*(1+.13*cheek+.04*temple-.10*min(0,yy)**2)
  z= L+4+18*q*f*(1+.12*max(0,f)*max(0,-yy))
  x=width*u;Y=43+18*yy-1.9*max(0,f)*max(0,-yy)
  fur=mix(WHITE,AMBER,.88*max(0,min(1,(yy+.50)*2))*max(.75,1-.22*max(0,f)))
  fur=mix(fur,VIOLET,.12*max(0,abs(u)-.6)*max(0,yy))
  return (x,Y,z),fur
 loft(s,'shaped hare skull with tapered muzzle','head',skull,34,40)
 # White muzzle as paired real anatomical upper cheek lobes.
 for sign in (-1,1):
  lr='left' if sign<0 else 'right';crest='crest' if sign<0 else 'crest_right';front='foot_'+lr;hind='hind_'+lr
  ell(s,'soft muzzle cheek '+lr,'head',(sign*6,37,L+17),(8.8,9.5,10.2),WHITE,shade=False,n=18,m=22)
  ell(s,'cheek pink or cyan shading '+lr,'head',(sign*15,38,L+13),(7,5,6),AMBER,shade=False,n=14,m=18)
  # Native eye track, anatomically oval placed on outer cheek,
  # young wide bright eyes, adult more slender and focused.
  ell(s,'ivory orbital eye '+lr,'lid_0',(sign*10,45,L+20),(5.5,6.5 if not adult else 5.0,3.8),WHITE,tilt=sign*10 if adult else 0,shade=False)
  ell(s,'purple iris '+lr,'lid_0',(sign*10.6,45,L+22.5),(4.7,5.8 if not adult else 4.6,3.1),VIOLET,shade=False)
  ell(s,'animated hare pupil '+lr,'focus_0',(sign*10.7,45.1,L+25.05),(2.9,4.7 if not adult else 3.8,1.85),INK,shade=False)
  ell(s,'pupil gleam '+lr,'focus_0',(sign*10.7-.9,46.8,L+26.50),(1,1.3,.58),WHITE,shade=False,n=10,m=14)
  ell(s,'upper iris edge '+lr,'edge_0',(sign*10.2,49.2 if adult else 50.3,L+24),(4.8,1.1,1.4),VIOLET,tilt=sign*12 if adult else 0,shade=False,n=12,m=16)
  # Tapered long ear with actual recessed pink or cyan center and
  # distinctive purple tip, young upright adult wind-swept.
  def ear(t,a):
   f=sin(a);x=cos(a);arch=sin(pi*t);span=arch**.64*(.74+.58*t)
   px=sign*(9+18*t+3*arch)+12*span*x
   py=49+52*t+arch*(8-4*sign*x)
   pz=L+4+t*(end-L-4)+span*(f*6+4*x*x)
   # gently dish the colored anterior interior, raised ivory rim.
   recess=max(0,(f-.48))*arch*max(0,1-abs(x)**3)*1.5
   pz-=recess
   inset=max(0,min(1,(f-.55)*4.5));cap=max(0,min(1,(t-.74)*14+x*.6))
   c=mix(WHITE,AMBER,inset);c=mix(c,VIOLET,cap)
   return (px,py,pz),c
  loft(s,'long dished wind-swept ear '+lr if adult else 'long upright snowshoe ear '+lr,crest,ear,40,38)
  lock('directional nape fur '+lr,'head',(sign*7,54,L+6),(sign*12,45,L-14),6,4,(sign*1,2,0),AMBER,n=20,m=16)
  # Native hind haunches, truly broad sweeping feet with fur-shaped toe
  # groove relief; no separate shoe geometry.
  ell(s,'powerful snowshoe hare hind haunch '+lr,hind,(sign*18,25,-L+10),(15,20,17),AMBER,shade=False,n=26,m=30)
  def paw(t,a):
   q=sin(pi*t)**.79;u=cos(a);v=sin(a);zloc=-25*cos(pi*t);dx=17*q*u
   angle=math.radians(-sign*14);x=dx*cos(angle)+zloc*sin(angle);z=-dx*sin(angle)+zloc*cos(angle)
   notch=max(0,min(1,(t-.68)*5))*(.5+.5*cos(10*u))**5*max(0,v)
   yy=8+8*q*v-.68*notch
   c=mix(WHITE,AMBER,.25*max(0,v)*max(0,(.52-t)*2));c=mix(c,VIOLET,.08*notch)
   return (sign*22+x,yy,-L+15+z),c
  loft(s,'broad snow-sweeping hind paw '+lr,hind,paw,32,36)
  tube(s,'foreleg '+lr,front,[(sign*12,32,L-6,0,0),(sign*13,25,L-3,8,7),(sign*15,7,L+6,6,5),(sign*16,5,L+8,0,0)],WHITE,n=24,m=20)
  ell(s,'wide forepaw '+lr,front,(sign*16,5,L+11),(10,5,14),WHITE,shade=False,n=20,m=26)
  lock('purple hind leg flank marking '+lr,hind,(sign*22,29,9-L),(sign*30,14,5-L),4,3,(sign*1,1,1),VIOLET,n=20,m=16)
  if adult:
   # Drift-shaped mature layered mane and side foot fringes,
   # corresponding original BODY / HIND owner attachments.
   lock('adult swept shoulder frost plume '+lr,'body',(sign*10,46,22),(sign*26,57,-26),11,8,(sign*3,4,1),WHITE)
   lock('overlapping adult flank frost plume '+lr,'body',(sign*13,39,11),(sign*27,45,-22),8,5,(sign*4,3,-2),AMBER)
   lock('swept adult hind paw fur '+lr,hind,(sign*20,9,-L+16),(sign*42,11,-L-13),10,7,(sign*4,2,-2),WHITE)
  for row in (-1,1):
   tube(s,'fine hare cheek whisker '+lr+str(row),'head',[(sign*10,37+row,L+24,0,0),(sign*15,37+row*2,L+23,.9,.8),(sign*22,37+row*4,L+21,.65,.5),(sign*27,37+row*5,L+18,0,0)],AMBER,n=16,m=12)
 # Anatomical triangular nose, actual moving lower jaw, tiny teeth.
 def nose(t,a):
  up=-cos(pi*t);rim=sin(pi*t);f=sin(a);x=cos(a)
  return (4*x*(.92+.34*up)*rim,39+2.8*up,L+27+2.72*rim*f+.32*up),INK
 loft(s,'triangular leather hare nose','head',nose,18,22,True)
 ell(s,'tiny nose gleam','head',(-1.1,40,L+29),(1.1,.65,.55),WHITE,shade=False,n=10,m=14)
 ell(s,'moving lower jaw','jaw',(0,31,L+20),(8,5,8),WHITE,shade=False)
 ell(s,'hare mouth crease','jaw',(0,33,L+27),(7,1,2.1),INK,shade=False)
 for sign in (-1,1):ell(s,'small visible incisor '+str(sign),'jaw',(sign*2,32,L+28),(2,3,2),WHITE,shade=False,n=12,m=16)
for s,adult in [('flurrit',False),('hareskift',True)]:hare(s,adult)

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
 # Native Model::finish normalizes original rest bounds.
with open(os.path.join(OUT,'hare-family.json'),'w')as f:json.dump({'schema':1,'parts':parts},f,separators=(',',':'))
with open(os.path.join(OUT,'validation.json'),'w')as f:json.dump(summary,f,indent=2)
# editable source, same native centerline coordinates; separately isolated collections.
for s,obs in species_objects.items():
 c=bpy.data.collections.new(s);bpy.context.scene.collection.children.link(c)
 for ob in obs:
  for old in list(ob.users_collection):old.objects.unlink(ob)
  c.objects.link(ob)
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT,'hare-family.blend'))
# studio render of EXACT evaluated meshes (no replacement image); camera three-quarter views.
scene=bpy.context.scene;scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=64;scene.cycles.use_denoising=False
scene.render.resolution_x=720;scene.render.resolution_y=584;scene.render.resolution_percentage=100
scene.world.color=(.35,.35,.35);scene.view_settings.view_transform='Standard';scene.view_settings.exposure=-.70
bpy.ops.object.camera_add();cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=1.95
def target(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
for pos,power,size in [((2,-3,4),420,3),((-3,-1,2),225,3),((1,3,3),300,2)]:
 bpy.ops.object.light_add(type='AREA',location=pos);l=bpy.context.object;l.data.energy=power;l.data.shape='DISK';l.data.size=size;target(l,(0,0,.35))
for s,obs in species_objects.items():
 for t,oo in species_objects.items():
  for ob in oo:ob.hide_render=(s!=t)
 cam.data.ortho_scale=1.62 if s=='flurrit' else 1.94
 for label,loc in [('front',(2.3,-3.2,1.8)),('rear',(-2.6,3.4,1.7))]:
  cam.location=loc;target(cam,(0,.03,.53));scene.render.filepath=os.path.join(OUT,s+'-'+label+'.png');bpy.ops.render.render(write_still=True)
print(json.dumps(summary,indent=2))
