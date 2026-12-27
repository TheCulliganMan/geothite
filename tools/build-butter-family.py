"""Editable native art authoring: blender -b -t 8 --python-exit-code 1 -P build-butter-family.py."""
import bpy, bmesh, math, json, os, collections
from mathutils import Vector
from math import sin,cos,pi,sqrt
ROOT=os.path.dirname(os.path.abspath(__file__)); OUT=os.path.join(ROOT,'output')
os.makedirs(OUT,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
parts=[]; species_objects={}; material={}
WHITE=(1,0,0); AMBER=(0,1,0); VIOLET=(0,0,1); INK=(0,0,0)
palettes={'chislet':[(255,255,255),(255,230,139),(90,139,189),(0,0,0)],'buttermuse':[(255,255,255),(246,222,123),(65,115,180),(0,0,0)]}
def mix(a,b,t): return tuple(x+(y-x)*max(0,min(1,t)) for x,y in zip(a,b))
def V(p):return Vector((p[0]/100,-p[2]/100,p[1]/100))
def native(p):return [round(p.x*100,6),round(p.z*100,6),round(-p.y*100,6)]
def lin(s):s=s/255;return s/12.92 if s<=.04045 else ((s+.055)/1.055)**2.4
def mat(species,glass):
 key=species,glass
 if key in material:return material[key]
 m=bpy.data.materials.new(species+(' carved butter' if glass else ' frozen butter trim'));m.use_nodes=True
 nt=m.node_tree;n=nt.nodes;link=nt.links.new
 bs=n.get('Principled BSDF');bs.inputs['Roughness'].default_value=.55 if glass else .68
 bs.inputs['Coat Weight'].default_value=.04 if glass else .01
 if glass:
  bs.inputs['Subsurface Weight'].default_value=.10;bs.inputs['Subsurface Radius'].default_value=(.08,.06,.04)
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
 if species=='buttermuse':
  n=max(10,round(n*.87));m=max(12,round(m*.87))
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
def butter(s,queen):
 def sp(x,p=.50):return math.copysign(abs(x)**p,x)
 # Actual carved solid butter skirt/block. Rounded tool-cut facets on
 # early block; solid fluted eight-pleat dress later with blue hem and
 # white diagonal sash cut, not separate human fabric.
 def carving(t,a):
  f=sin(a);x=cos(a);pleat=cos(8*a)
  w=15+(1-t)**2*(44+6*pleat) if queen else 17
  radius=w*max(0,1-(2*t-1)**12)**.39
  sash=min(1,abs(t-.69+.28*x)*14)
  hem=3.4*sqrt(t)*(1-t)*(1+pleat) if queen else 0
  p=(radius*(x if queen else sp(x,.62)),1+53*t+hem,radius*(f if queen else sp(f,.62)))
  if queen:
   color=mix(VIOLET,AMBER,max(0,min(1,(t-.12)*18)))
   color=mix(color,WHITE,(1-sash)*max(0,min(1,(t-.20)*10)))
   color=mix(color,WHITE,.13*max(0,pleat)**4);color=mix(color,VIOLET,.16*max(0,-pleat)**3*(1-t))
  else:
   color=mix(VIOLET,AMBER,min(1,t*1.42));color=mix(color,AMBER,.35*max(0,f)*max(0,t-.1))
  return p,color
 loft(s,'deeply carved pleated solid butter gown' if queen else 'chilled squared butter chip torso','body',carving,38,48,True)
 # Beveled butter block head, softened hand-carved edges and
 # subtle wide pale highlight planes. Avoid a generic human face.
 def head(t,a):
  f=sin(a);u=cos(a);q=max(0,1-(2*t-1)**8)**.24
  x=22*q*sp(u,.57);y=41+38*t;z=6+19*q*sp(f,.57)
  color=mix(AMBER,WHITE,.27*max(0,t-.35)*max(0,f))
  color=mix(color,VIOLET,.22*max(0,abs(u)-.65)*max(0,.3-t))
  return (x,y,z),color
 loft(s,'beveled carved butter face block','head',head,30,36,True)
 for sign in (-1,1):
  lr='left' if sign<0 else 'right'
  # Painted/ carved eye wells, native dynamic eye track, original
  # fairy character expression with tiny gleams, not googly.
  ell(s,'carved blue eye well '+lr,'lid_0',(sign*10,60,24),(5.8,7.3,1.8),VIOLET,tilt=sign*5 if queen else 0,shade=False,n=14,m=18)
  ell(s,'ivory eye inset '+lr,'lid_0',(sign*10,60,25.3),(4.6,6.1,1.5),WHITE,shade=False,n=12,m=18)
  ell(s,'animated oval pupil '+lr,'focus_0',(sign*10,60.4,26.75),(3,4.8,1.1),INK,shade=False,n=12,m=16)
  ell(s,'pupil glint '+lr,'focus_0',(sign*10-.8,62.1,27.6),(.85,1.2,.55),WHITE,shade=False,n=10,m=14)
  ell(s,'moving eyelid edge '+lr,'edge_0',(sign*10,65,26),(4.6,.65,.85),VIOLET,shade=False,n=10,m=14)
 def smile(t,a):
  f=sin(a);x=cos(a);w=sin(pi*t)**.63;ww=6 if queen else 4;b=2.4 if queen else .6
  p=(ww*(2*t-1),52+1.5*(t-.5)-w*(b+2.7*x),23+w*(2.6+2.6*f))
  c=mix(INK,AMBER,.68*max(0,min(1,(x-.3)*2.3))*w)
  return p,c
 loft(s,'articulated little carved smile','jaw',smile,22,22,True)
 def shaving(name,j,base,tip,w,d,bend,c=WHITE,n=22,m=20):
  base=Vector(base);tip=Vector(tip);axis=(tip-base).normalized();U=axis.cross(Vector((0,0,1)))
  if U.length<.01:U=axis.cross(Vector((0,1,0)))
  U.normalize();W=axis.cross(U).normalized();B=Vector(bend);B-=axis*B.dot(axis)
  def f(t,a):
   u=cos(a);v=sin(a);q=sin(pi*t)**.64
   p=base.lerp(tip,t)+B*q+q*(w*u*U+d*v*W)
   return tuple(p),mix(c,AMBER,.18*max(0,-v))
  return loft(s,name,j,f,n,m,True)
 for sign in (-1,1):
  lr='left' if sign<0 else 'right';arm=lr;foot='foot_'+lr
  # Solid butter feet, blue cold shadow, true native bottom contact.
  ell(s,'solid butter shoe '+lr,foot,(sign*14,8,4),(10,8,12),VIOLET,shade=False,n=16,m=20,glass=True)
  if not queen:
   tube(s,'small butter block leg '+lr,foot,[(sign*6,32,0,0,0),(sign*10,20,1,7,6),(sign*14,9,3,0,0)],VIOLET,n=18,m=14)
   tube(s,'small butter carving arm '+lr,arm,[(sign*9,50,2,0,0),(sign*17,45,3,8,7),(sign*26,41,4,0,0)],AMBER,n=18,m=14)
  # Carved sleeve scallops, fluted tool grooves and white cuff ridge.
  def sleeve(t,a):
   f=sin(a);x=cos(a);pleat=sin(6*a+2*t);span=sin(pi*t)**.52;r=span*(13-5*t+1.1*pleat)
   p=(sign*(36-21*t+5*span)+x*r,27+28*t,3+8*(1-t)**2+f*r)
   trim=max(0,1-9*abs(t-.34-.035*pleat))
   return p,mix(AMBER,WHITE,.73*trim)
  loft(s,'fluted carved butter sleeve '+lr,arm,sleeve,28,28,True)
  shaving('curled butter shaving temple '+lr,'crest',(sign*15,67,1),(sign*31,84,4),9,4.2,(sign*2,3,1),mix(AMBER,WHITE,.45))
  if queen:
   shaving('white carved collar rose '+lr,'body',(sign*14,50,7),(sign*33,46,1),9,7,(sign,2,1),WHITE)
   tube(s,'cold blue sash shoulder underline '+lr,'body',[(sign*11,37,8,0,0),(sign*16,39,6,10,8),(sign*21,41,4,0,0)],VIOLET,n=18,m=14)
   def puff(t,a):
    f=sin(a);x=cos(a);flute=cos(8*a+1.3*t);r=sqrt(max(0,sin(pi*t)))*(13+1.4*flute)
    return (sign*32+r*x,37+26*t,7+r*f),mix(AMBER,WHITE,.24*(1+flute))
   loft(s,'scalloped sculpted butter puff sleeve '+lr,arm,puff,28,32,True)
   tube(s,'carved tiara outer point '+lr,'crest',[(sign*12,75,2,0,0),(sign*14,81,2,8,6),(sign*18,95,2,0,0)],AMBER,n=20,m=16)
  elif sign==1:
   # Original Chislet carries a thick wedge of butter cut from itself.
   def chip(t,a):
    f=sin(a);x=cos(a);span=sin(pi*t)**.57*(1.4-.83*t)
    p=(-10-42*t,59-15*t+span*12*sp(x,.66),5+18*t+span*18*sp(f,.62))
    color=mix(AMBER,VIOLET,max(0,min(1,(-x-.48)*4)))
    return p,color
   loft(s,'beveled triangular butter chip carving','head',chip,28,32,True)
  # Curl is a genuine swept shaving closed ribbon, same CREST owner
  # on both sides exactly as original, no detached accessories.
  def curl(t,a):
   f=sin(a);x=cos(a);rise=sin(t*pi*1.68-1.5);reach=cos(t*pi*1.68-1.5)
   span=sin(pi*t)**.43;r=13-9*t+sign*x*span*4
   p=(sign*(13+r*reach),75+r*rise,-2+5.5*f*span)
   return p,mix(AMBER,WHITE,.40+.24*x)
  loft(s,'continuous curled butter shaving '+lr,'crest',curl,36,24,True)
 if queen:
  # True five-point relief cut at the front of the white diagonal sash.
  # Rounded ray corners sculpted into a single closed star, not decal.
  def star(t,a):
   v=sin(a);u=cos(a);r=sqrt(max(0,sin(pi*t)))*(5+5*(.5-.5*sin(5*a))**3)
   return (5+u*r,33-v*r,22+7*t),mix(VIOLET,WHITE,.20)
  loft(s,'raised five-point star relief on sash','body',star,18,60,True)
  tube(s,'carved tiara central pointed crest','crest',[(0,72,0,0,0),(0,80,0,11,8),(0,102,0,0,0)],AMBER,n=24,m=20)
  ell(s,'blue cold tiara stone','crest',(0,86,9),(4,4,4),VIOLET,shade=False,n=14,m=18,glass=True)
for s,queen in [('chislet',False),('buttermuse',True)]:butter(s,queen)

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
 # Source feet rest y=0; authoritative Model::finish unchanged.
with open(os.path.join(OUT,'butter-family.json'),'w')as f:json.dump({'schema':1,'parts':parts},f,separators=(',',':'))
with open(os.path.join(OUT,'validation.json'),'w')as f:json.dump(summary,f,indent=2)
# editable source, same native centerline coordinates; separately isolated collections.
for s,obs in species_objects.items():
 c=bpy.data.collections.new(s);bpy.context.scene.collection.children.link(c)
 for ob in obs:
  for old in list(ob.users_collection):old.objects.unlink(ob)
  c.objects.link(ob)
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT,'butter-family.blend'))
# studio render of EXACT evaluated meshes (no replacement image); camera three-quarter views.
scene=bpy.context.scene;scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=64;scene.cycles.use_denoising=False
scene.render.resolution_x=720;scene.render.resolution_y=584;scene.render.resolution_percentage=100
scene.world.color=(.35,.35,.35);scene.view_settings.view_transform='Standard';scene.view_settings.exposure=-.88
bpy.ops.object.camera_add();cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=1.95
def target(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
for pos,power,size in [((2,-3,4),420,3),((-3,-1,2),225,3),((1,3,3),300,2)]:
 bpy.ops.object.light_add(type='AREA',location=pos);l=bpy.context.object;l.data.energy=power;l.data.shape='DISK';l.data.size=size;target(l,(0,0,.35))
for s,obs in species_objects.items():
 for t,oo in species_objects.items():
  for ob in oo:ob.hide_render=(s!=t)
 cam.data.ortho_scale=1.56 if s=='chislet' else 1.90
 for label,loc in [('front',(2.3,-3.2,1.8)),('rear',(-2.6,3.4,1.7))]:
  cam.location=loc;target(cam,(0,.03,.51));scene.render.filepath=os.path.join(OUT,s+'-'+label+'.png');bpy.ops.render.render(write_still=True)
print(json.dumps(summary,indent=2))
