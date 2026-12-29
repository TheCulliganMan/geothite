"""Editable native art authoring: blender -b -t 8 --python-exit-code 1 -P build-ant-family.py."""
import bpy, bmesh, math, json, os, collections, sys
from mathutils import Vector
from math import sin,cos,pi,sqrt
ROOT=os.path.dirname(os.path.abspath(__file__)); OUT=sys.argv[sys.argv.index('--')+1] if '--' in sys.argv else os.path.join(ROOT,'output')
os.makedirs(OUT,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
parts=[]; species_objects={}; material={}
WHITE=(1,0,0); AMBER=(0,1,0); VIOLET=(0,0,1); INK=(0,0,0)
palettes={'dewdant':[(255,255,255),(238,180,90),(115,57,123),(0,0,0)],'barricant':[(255,255,255),(246,189,106),(98,49,131),(0,0,0)]}
def mix(a,b,t): return tuple(x+(y-x)*max(0,min(1,t)) for x,y in zip(a,b))
def V(p):return Vector((p[0]/100,-p[2]/100,p[1]/100))
def native(p):return [round(p.x*100,6),round(p.z*100,6),round(-p.y*100,6)]
def lin(s):s=s/255;return s/12.92 if s<=.04045 else ((s+.055)/1.055)**2.4
def mat(species,glass):
 key=species,glass
 if key in material:return material[key]
 m=bpy.data.materials.new(species+(' resin' if glass else ' chitin'));m.use_nodes=True
 nt=m.node_tree;n=nt.nodes;link=nt.links.new
 bs=n.get('Principled BSDF');bs.inputs['Roughness'].default_value=.25 if glass else .39
 bs.inputs['Coat Weight'].default_value=.38 if glass else .22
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
  if s=='dewdant':
   if name=='faceted rounded cranium':
    # Real slightly squared ant chitin cheek and original gold
    # perimeter flecks, not an unmarked purple toy head.
    shaped=math.copysign(abs(x/r[0])**.78,x)*r[0]
    x+=(shaped-x)*max(0,min(1,(.55-sin(a))*3))
    rim=max(0,min(1,(abs(cos(a))-.64)*3))*max(0,min(1,(dy/r[1]+.22)*2.4))
    fleck=max(0,1-4.0*abs(sin(3.4*a+2*pi*t)))
    w=mix(w,AMBER,.88*rim*fleck)
   if name=='tapered thoracic shell':
    # Angular dorsal and lateral gold chitin seam with a narrow
    # petiole, while the exact leg-root envelope remains.
    band=max(0,1-5*abs(sin(2.4*pi*t+1.1*cos(a))))*max(0,min(1,(dy/r[1]+.65)*2))
    w=mix(w,AMBER,.88*band)
   if name.startswith('amber antenna sensory club'):
    # Shaped dew-drop sensory cap, pale specular facet and dark
    # attachment base on authentic golden sensing tips.
    x*=1-.17*max(0,dy/r[1])
    dz*=1-.15*max(0,dy/r[1])
    white=max(0,min(1,(dy/r[1]-.24)*1.9))*max(0,min(1,(sin(a)+.25)*1.5))
    dark=max(0,min(1,(-dy/r[1]-.55)*3))
    w=mix(mix(AMBER,WHITE,.94*white),VIOLET,.82*dark)
   if 'gripping tarsus' in name:
    # Angular dark chitin pads with the original amber distal
    # claw tips, exact old sole and maximum lateral footprint.
    x=math.copysign(abs(x/r[0])**.64,x)*r[0]
    cap=max(0,min(1,(sin(a)-.06)*2.5))*max(0,min(1,(dy/r[1]+.48)*2.2))
    w=mix(w,AMBER,.98*cap)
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
  if s=='dewdant':
   if name.startswith('curved honey scoop'):
    # Flat hooked juvenile mandibles, tapered at the distal side.
    # Keep their exact forward profile and existing closed mouth root.
    q.y=p.y+(q.y-p.y)*(1-.36*max(0,min(1,(t-.24)*3)))
    edge=max(0,min(1,(abs(cos(a))-.42)*2.8))
    w=mix(AMBER,VIOLET,.74*edge*max(0,min(1,(t-.22)*4)))
    w=mix(w,WHITE,.27*max(0,sin(a))*max(0,1-5*abs(t-.60)))
   if 'jointed chitin leg' in name:
    # Real thin articulated ant tibiae: joint-width rings taper
    # along the shaft but leave the actual rooted feet untouched.
    gate=max(0,min(1,(t-.18)*4))*max(0,min(1,(.86-t)*5))
    narrow=gate*(.12+.10*(.5+.5*cos(4*pi*t)))
    q=p+(q-p)*(1-narrow)
    gold=max(0,1-6*abs(t-.34))*max(0,cos(a))*.87
    gold=max(gold,max(0,1-7*abs(t-.75))*max(0,cos(a))*.83)
    w=mix(w,AMBER,gold)
  return tuple(q),w
 return loft(s,name,j,f,n,m)
def abdomen(s,g):
 r=31 if g else 20
 def f(t,a):
  x=cos(a);up=sin(a);rad=r*sqrt(max(0,sin(pi*t)))*(1.24-.33*t-.77*t**5)
  y=31+(18+r)*t+4*(-6 if g else -2)*t*(1-t)
  z=-7+(-37-r)*t
  w=mix(VIOLET,AMBER,max(0,min(1,(t-.12)*13))*max(0,min(1,(up+.86)*7)))
  if g:
   # Preserve native length and pivot, but round the rear of the adult
   # honey abdomen into the actual original drop of translucent resin.
   bulge=3.2*math.exp(-((t-.74)/.19)**2)*sin(pi*t)
   # The source sprite has a curved dark underside, not a triangular
   # violet stripe abruptly cutting the honey reservoir into two halves.
   boundary=-.38+.16*sin(pi*t)-.07*x*x
   w=mix(VIOLET,AMBER,max(0,min(1,(t-.10)*9))*max(0,min(1,(up-boundary)*4+.5)))
  if not g:
   # A rounded tilted honey drop, broad gold upper coat and deep
   # purple lower edge, as on the original little ant. Keep the
   # exact root and rear endpoint; broaden the distal drop and
   # lower only its centerline into a more natural abdomen.
   rad+=3.8*math.exp(-((t-.63)/.21)**2)*sin(pi*t)
   y-=8.4*t*t
   boundary=-.33+.13*sin(pi*t)-.08*x*x
   w=mix(VIOLET,AMBER,max(0,min(1,(t-.10)*10))*max(0,min(1,(up-boundary)*4+.5)))
  # controlled broad highlights as source art, not white disconnected objects
  shine=math.exp(-((t-.51)/.105)**4-((x+.41)/.22)**4)*max(0,min(1,up*4))
  reflected=math.exp(-((t-.745)/.09)**4-((x-.79)/.14)**4)*max(0,min(1,-up*4))
  if not g:
   shine=max(shine,math.exp(-((t-.44)/.16)**4-((x+.31)/.33)**4)*max(0,min(1,up*3)))
  w=mix(w,WHITE,.91*max(shine,reflected*.72))
  return ((rad+bulge if g else rad)*x,y+rad*up,z),w
 loft(s,'continuous glossy honey reservoir','body',f,36,32,True)
def ant(s,g):
 abdomen(s,g)
 # waist and thoracic articulated shell stay original overall envelope.
 ell(s,'tapered thoracic shell','body',(0,32,1),(18,17,26))
 ell(s,'waist petiole','body',(0,33,-17),(10,11,11),INK,shade=False)
 ell(s,'faceted rounded cranium','head',(0,41,28),(19,18,20))
 ell(s,'mouth cavity','jaw',(0,31,42),(9,5,7),INK,shade=False)
 ell(s,'lower lip chitin','jaw',(0,28,42),(9,4,8))
 for side in (-1,1):
  lr='left' if side<0 else 'right';crest='crest' if side<0 else 'crest_right'
  # Sclera and mobile iris have original runtime track alignment.
  ell(s,'white expressive sclera '+lr,'lid_0',(side*11,42,43),(7,8,5),WHITE,shade=False)
  ell(s,'dark oval pupil '+lr,'focus_0',(side*11,42,48),(4.5,6,2.6),INK,shade=False)
  ell(s,'pupil catchlight '+lr,'focus_0',(side*11-1.1,44,50.1),(1.05,1.55,.8),WHITE,shade=False,n=12,m=16)
  ell(s,'upper eyelid edge '+lr,'edge_0',(side*11,47.1,47.8),(5.2,.85,1.2),INK,shade=False,n=10,m=16)
  ell(s,'upper brow '+lr,'brow_'+lr,(side*11,50,42),(10,3,5),AMBER if g else VIOLET,side*(21 if g else -6))
  if not g and side<0:
   # Original juvenile's nearer antenna bends forward and down;
   # rear one remains upright. Both retain their crest rig root.
   tube(s,'bent sensory feeler '+lr,crest,[(side*6,47,25,0,0),(side*7,53,25,3.4,3.2),(side*12,68,29,2.5,2.4),(side*19,68,39,2.7,2.7),(side*21,66,40,0,0)])
   ell(s,'amber antenna sensory club '+lr,crest,(side*19,68,39),(4.7,5,4.8),AMBER,glass=True,shade=False)
  else:
   tube(s,'bent sensory feeler '+lr,crest,[(side*6,47,25,0,0),(side*7,53,25,3.4,3.2),(side*12,68,28,2.5,2.4),(side*19,71,34,2.7,2.7),(side*21,72,34,0,0)])
   ell(s,'amber antenna sensory club '+lr,crest,(side*19,71,34),(4.7,5,4.8),AMBER,glass=True,shade=False)
  tooth=74 if g else 58
  scoop=[(side*10,32,38,0,0),(side*12,30,40,6.5,5.5),(side*15,26,tooth-8,8,6.5),(side*11,28,tooth-3,6.5,5),(side*4,33,tooth,0,0)]
  if g:
   # Wide thin hooked chitin blades wrap toward one another, retaining
   # the jaw hinge and tip position instead of the old rounded sausages.
   scoop=[(side*10,32,38,0,0),(side*12,30,40,6.5,4.1),(side*15,27,tooth-8,8,3.8),(side*11,29,tooth-3,6.5,2.4),(side*4,33,tooth,0,0)]
  tube(s,'curved honey scoop mandible '+lr,'jaw',scoop,AMBER,n=28,m=20)
  ell(s,'gold mouth cheek '+lr,'head',(side*15,33,38),(4,3,5),AMBER,shade=False)
  if g:
   tube(s,'adult protective cheek flange '+lr,'head',[(side*14,41,32,0,0),(side*18,45,28,7,6),(side*23,51,23,5,4),(side*25,55,21,0,0)],VIOLET)
   ell(s,'mandible protective shell '+lr,'jaw',(side*15,30,58),(5,3,11))
  for z in (-1,0,1):
   role='hind' if z==-1 else 'fore' if z==1 else 'middle'
   joint=('hind_'+lr) if z==-1 else 'foot_'+(lr if z==1 else ('right' if lr=='left' else 'left'))
   span=44+6*z if g else 29;rr=6 if g else 4;k=(side*(span-9),28+4*z,z*22);toe=(side*span,4,z*31+3)
   tube(s,role+' jointed chitin leg '+lr,joint,[(side*8,30,z*12,0,0),(side*13,30,z*15,rr+1,rr),(k[0],k[1],k[2],rr,rr),(k[0]+side*3,k[1]-6,k[2]+z*2,rr*.77,rr*.8),(toe[0],toe[1]+1,toe[2],3,3),(toe[0],toe[1],toe[2],0,0)],ridge=.06 if g else .02)
   # contact exact original floor y=0.
   ell(s,role+' gripping tarsus '+lr,joint,toe,(6,4,8),AMBER if role=='fore' and g else VIOLET)
   if g:
    ell(s,role+' dorsal joint armor '+lr,joint,(k[0],k[1],k[2]),(rr+1,rr+1,rr+1))
for s,g in [('dewdant',False),('barricant',True)]:ant(s,g)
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
with open(os.path.join(OUT,'ant-family.json'),'w')as f:json.dump({'schema':1,'parts':parts},f,separators=(',',':'))
with open(os.path.join(OUT,'validation.json'),'w')as f:json.dump(summary,f,indent=2)
# editable source, same native centerline coordinates; separately isolated collections.
for s,obs in species_objects.items():
 c=bpy.data.collections.new(s);bpy.context.scene.collection.children.link(c)
 for ob in obs:
  for old in list(ob.users_collection):old.objects.unlink(ob)
  c.objects.link(ob)
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT,'ant-family.blend'))
if '--no-preview' in sys.argv:
 print(json.dumps(summary,indent=2));sys.exit(0)
# studio render of EXACT evaluated meshes (no replacement image); camera three-quarter views.
scene=bpy.context.scene;scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=96;scene.cycles.use_denoising=False
scene.render.resolution_x=720;scene.render.resolution_y=584;scene.render.resolution_percentage=100
scene.world.color=(.35,.35,.35);scene.view_settings.view_transform='Standard'
bpy.ops.object.camera_add();cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=1.95
def target(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
for pos,power,size in [((2,-3,4),420,3),((-3,-1,2),225,3),((1,3,3),300,2)]:
 bpy.ops.object.light_add(type='AREA',location=pos);l=bpy.context.object;l.data.energy=power;l.data.shape='DISK';l.data.size=size;target(l,(0,0,.35))
for s,obs in species_objects.items():
 for t,oo in species_objects.items():
  for ob in oo:ob.hide_render=(s!=t)
 cam.data.ortho_scale=1.65 if s=='dewdant' else 1.98
 for label,loc in [('front',(2.3,-3.2,1.8)),('rear',(-2.6,3.4,1.7))]:
  cam.location=loc;target(cam,(0,.03,.43));scene.render.filepath=os.path.join(OUT,s+'-'+label+'.png');bpy.ops.render.render(write_still=True)
print(json.dumps(summary,indent=2))
