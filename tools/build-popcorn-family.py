"""Editable native art authoring: blender -b -t 8 --python-exit-code 1 -P build-popcorn-family.py."""
import bpy, bmesh, math, json, os, collections
from mathutils import Vector
from math import sin,cos,pi,sqrt
ROOT=os.path.dirname(os.path.abspath(__file__)); OUT=os.path.join(ROOT,'output')
os.makedirs(OUT,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
parts=[]; species_objects={}; material={}
WHITE=(1,0,0); AMBER=(0,1,0); VIOLET=(0,0,1); INK=(0,0,0)
palettes={'pipcorn':[(255,255,255),(255,205,82),(164,74,41),(0,0,0)],'pufflare':[(255,255,255),(246,222,131),(156,57,57),(0,0,0)],'popummel':[(255,255,255),(255,230,148),(172,65,49),(0,0,0)]}
def mix(a,b,t): return tuple(x+(y-x)*max(0,min(1,t)) for x,y in zip(a,b))
def V(p):return Vector((p[0]/100,-p[2]/100,p[1]/100))
def native(p):return [round(p.x*100,6),round(p.z*100,6),round(-p.y*100,6)]
def lin(s):s=s/255;return s/12.92 if s<=.04045 else ((s+.055)/1.055)**2.4
def mat(species,glass):
 key=species,glass
 if key in material:return material[key]
 m=bpy.data.materials.new(species+(' seed hull' if glass else ' popped kernel'));m.use_nodes=True
 nt=m.node_tree;n=nt.nodes;link=nt.links.new
 bs=n.get('Principled BSDF');bs.inputs['Roughness'].default_value=.42 if glass else .79
 bs.inputs['Coat Weight'].default_value=.08 if glass else .01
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
 if species=='popummel':
  n=max(10,round(n*.83));m=max(12,round(m*.83))
 elif species=='pufflare':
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
def popcorn(s,stage):
 # Kernel body and head. Early hard asymmetrical polished kernel with
 # visible germ shadow, late white airy starch lobes with split seams.
 def kernel(t,a):
  f=sin(a);x=cos(a);lobes=cos(5*a+3*t)
  # asymmetric pop expansion forms genuine irregular large lobes,
  # fine compressed corrugation along the edge remains native.
  q=sin(pi*t)**.65
  wrinkle=.46*cos(13*a+8*t)*cos(9*pi*t) if stage else 0
  w=q*(30-13*t+stage*(2.5*lobes+wrinkle))
  p=(9*t*t+x*w,23+60*t,3+w*f)
  if stage==0:
   shine=max(0,1-((x+.5)*4)**2-((t-.7)*8)**2)*max(0,f)
   c=mix(AMBER,WHITE,.91*shine)
   c=mix(c,VIOLET,.62*max(0,min(1,(abs(x)-.60)*3))*max(0,min(1,(.65-t)*2)))
  else:
   seam=max(0,1-8*abs(t-.48+.18*abs(x)));color=.17+.16*lobes+.46*seam
   c=mix(WHITE,AMBER,color);c=mix(c,VIOLET,.14*max(0,(.15-t)*4))
  return p,c
 loft(s,'hard polished corn seed hull' if stage==0 else 'expanded popcorn starch kernel','head',kernel,40,42,stage==0)
 tube(s,'kernel stem and torso','body',[(0,14,0,0,0),(0,22,0,10,10),(0,43,0,21,17),(0,46,0,0,0)],VIOLET if stage==0 else WHITE,n=24,m=20)
 # Friendly early surprised eyes, confident middle, mature severe brow.
 # Exact native original dynamic eye and jaw pivots.
 for sign in (-1,1):
  lr='left' if sign<0 else 'right';arm=lr;tip='tip_'+lr;foot='foot_'+lr
  ell(s,'small carved eye socket '+lr,'lid_0',(sign*11,49,25+(1.65 if stage else 0)),(6.4,7.1,3.0),WHITE,shade=False,n=14,m=18)
  ell(s,'polished iris '+lr,'lid_0',(sign*11,49,27.3+(1.65 if stage else 0)),(5.1,6.1,2.2),VIOLET,shade=False,n=14,m=18)
  ell(s,'moving dark pupil '+lr,'focus_0',(sign*11,49.25,29+(1.65 if stage else 0)),(3.4,4.9 if stage<2 else 4.1,1.7),INK,shade=False,n=12,m=18)
  ell(s,'small eye glint '+lr,'focus_0',(sign*11-.9,51,30.4+(1.65 if stage else 0)),(1,1.25,.65),WHITE,shade=False,n=10,m=14)
  ell(s,'moving eye edge '+lr,'edge_0',(sign*11,54.2,27.8+(1.65 if stage else 0)),(5.2,.8,1.1),VIOLET,tilt=sign*16 if stage==2 else 0,shade=False,n=12,m=16)
  if stage==2:
   ell(s,'stern animated mature brow '+lr,'brow_'+lr,(sign*11,57.5,26.0),(8,2,3.1),VIOLET,sign*32,shade=False,n=14,m=18)
  spread=18+stage*6
  # Angular solid seed hull feet, expanding into stronger wide stance.
  tube(s,'solid seed stem leg '+lr,foot,[(sign*8,36,1,0,0),(sign*(spread-7),25,3,7,6),(sign*spread,9,5,0,0)],VIOLET,n=20,m=16)
  def huskfoot(t,a):
   f=sin(a);x=cos(a);q=sin(pi*t)**.65
   p=(sign*(spread-7+(23)*t)+q*10*x,15-15*t+q*5*abs(f),1+15*t+q*11*f)
   color=mix(VIOLET,AMBER,.42*max(0,f)*max(0,1-abs(x)*2))
   return p,color
  loft(s,'broad angular hard husk foot '+lr,foot,huskfoot,24,24,True)
  if stage==0:
   tube(s,'small folded hard husk arm '+lr,arm,[(sign*9,35,1,0,0),(sign*17,30,4,8,6),(sign*26,25,8,0,0)],VIOLET,n=18,m=14)
  else:
   # Forelimb spring is fluffy expanded starch, fist is tough seed hull.
   def puff(t,a):
    q=sin(pi*t)**.72;u=cos(a);v=sin(a);lobes=cos(5*a+4*t)
    r=1+.14*lobes+.045*cos(13*a)*cos(t*pi*9)
    px=sign*25+14*q*u*r;py=45-18*cos(pi*t);pz=3+15*q*v*r
    c=mix(WHITE,AMBER,.22+.15*lobes)
    return (px,py,pz),c
   loft(s,'expanded springing popcorn upper arm '+lr,arm,puff,30,34)
   def hull(t,a):
    f=sin(a);x=cos(a);q=sin(pi*t)**.48
    coarse=cos(9*x-2*t)
    p=(sign*(29+16*t)+17*x*q,26+35*t+sign*4,12+q*(17*f+2.6*coarse))
    stripe=max(0,1-5*abs(x-.3*sign));crack=max(0,1-14*abs(t-.36-.15*abs(x)))
    if sign<0 and stage==1:c=mix(WHITE,AMBER,.20+.15*max(0,coarse))
    else:c=mix(VIOLET,AMBER,.8*max(stripe,crack*.62))
    return p,c
   loft(s,'early white popcorn punch' if sign<0 and stage==1 else 'tough articulated split-hull knuckle '+lr,tip,hull,34,36,not(sign<0 and stage==1))
 # Actual original face(m,49,25,...) mouth geometry.
 def mouth(t,a):
  f=sin(a);x=cos(a);w=sin(pi*t)**.63
  p=((5+stage)*(2*t-1),41+1.5*(t-.5)-w*((2-stage*1.55)+2.7*x),23+w*(2.6+2.6*f))
  return p,mix(INK,AMBER,.68*max(0,min(1,(x-.3)*2.3))*w)
 loft(s,'moving smile or mature determined mouth crease','jaw',mouth,20,20)
 if stage==0:
  # Solid grain top cap/germ ridge, not an extra unrelated plant leaf.
  tube(s,'raised corn germ crown kernel','crest',[(0,59,2,0,0),(8,69,0,12,10),(18,89,-4,0,0)],AMBER,n=24,m=20)
 else:
  # Genuine irregular popped starch florets: each closed, attached to
  # same original crown owner, rich furrowed exploded seed texture.
  for i in range(-stage,stage+1):
   def pop(t,a):
    f=sin(a);x=cos(a);seam=cos(3*a+1.5*t);q=sqrt(max(0,sin(pi*t)))
    wrinkle=cos(a*11+5*t)*cos(9*pi*t)
    w=q*(15+4.7*seam+1.05*wrinkle)
    p=((14 if stage==2 else 12)*i+x*w,56+34*t-3.8*i*i,-6+w*f-7*t*(1-.25*i*i))
    c=mix(WHITE,AMBER,.20+.24*max(0,-seam)+.13*max(0,seam));c=mix(c,VIOLET,.06*max(0,-seam)**4)
    return p,c
   loft(s,'irregular exploded popcorn crown floret '+str(i),'crest',pop,30,34)
for s,stage in [('pipcorn',0),('pufflare',1),('popummel',2)]:popcorn(s,stage)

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
 # Native Model::finish rest normalization unchanged.
with open(os.path.join(OUT,'popcorn-family.json'),'w')as f:json.dump({'schema':1,'parts':parts},f,separators=(',',':'))
with open(os.path.join(OUT,'validation.json'),'w')as f:json.dump(summary,f,indent=2)
# editable source, same native centerline coordinates; separately isolated collections.
for s,obs in species_objects.items():
 c=bpy.data.collections.new(s);bpy.context.scene.collection.children.link(c)
 for ob in obs:
  for old in list(ob.users_collection):old.objects.unlink(ob)
  c.objects.link(ob)
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT,'popcorn-family.blend'))
# studio render of EXACT evaluated meshes (no replacement image); camera three-quarter views.
scene=bpy.context.scene;scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=64;scene.cycles.use_denoising=False
scene.render.resolution_x=720;scene.render.resolution_y=584;scene.render.resolution_percentage=100
scene.world.color=(.35,.35,.35);scene.view_settings.view_transform='Standard';scene.view_settings.exposure=-1.25
bpy.ops.object.camera_add();cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=1.95
def target(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
for pos,power,size in [((2,-3,4),420,3),((-3,-1,2),225,3),((1,3,3),300,2)]:
 bpy.ops.object.light_add(type='AREA',location=pos);l=bpy.context.object;l.data.energy=power;l.data.shape='DISK';l.data.size=size;target(l,(0,0,.35))
for s,obs in species_objects.items():
 for t,oo in species_objects.items():
  for ob in oo:ob.hide_render=(s!=t)
 cam.data.ortho_scale=1.40 if s=='pipcorn' else 1.64 if s=='pufflare' else 1.88
 for label,loc in [('front',(2.3,-3.2,1.8)),('rear',(-2.6,3.4,1.7))]:
  cam.location=loc;target(cam,(0,.02,.47));scene.render.filepath=os.path.join(OUT,s+'-'+label+'.png');bpy.ops.render.render(write_still=True)
print(json.dumps(summary,indent=2))
