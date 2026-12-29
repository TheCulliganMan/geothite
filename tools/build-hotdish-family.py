"""Editable native art authoring: blender -b -t 8 --python-exit-code 1 -P build-hotdish-family.py."""
import bpy, bmesh, math, json, os, collections, sys
from mathutils import Vector
from math import sin,cos,pi,sqrt
ROOT=os.path.dirname(os.path.abspath(__file__)); OUT=sys.argv[sys.argv.index('--')+1] if '--' in sys.argv else os.path.join(ROOT,'output')
os.makedirs(OUT,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
parts=[]; species_objects={}; material={}
WHITE=(1,0,0); AMBER=(0,1,0); VIOLET=(0,0,1); INK=(0,0,0)
palettes={'totlit':[(255,255,255),(238,172,74),(139,82,32),(0,0,0)],'casserogre':[(255,255,255),(255,189,65),(156,49,24),(0,0,0)]}
def mix(a,b,t): return tuple(x+(y-x)*max(0,min(1,t)) for x,y in zip(a,b))
def V(p):return Vector((p[0]/100,-p[2]/100,p[1]/100))
def native(p):return [round(p.x*100,6),round(p.z*100,6),round(-p.y*100,6)]
def lin(s):s=s/255;return s/12.92 if s<=.04045 else ((s+.055)/1.055)**2.4
def mat(species,glass):
 key=species,glass
 if key in material:return material[key]
 m=bpy.data.materials.new(species+(' melted golden filling' if glass else ' crispy potato crust'));m.use_nodes=True
 nt=m.node_tree;n=nt.nodes;link=nt.links.new
 bs=n.get('Principled BSDF');bs.inputs['Roughness'].default_value=.42 if glass else .88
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
 if species=='casserogre':
  n=max(10,round(n*.78));m=max(12,round(m*.78))
 elif species=='totlit':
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
  if s=='casserogre' and name.startswith('pointed pale ogre tooth'):
   q.z-=4*max(0,1-t/.36)**2
   q.y-=1.3*max(0,(t-.65)/.35)**2
  w=color
  if color==VIOLET:w=mix(VIOLET,INK,.32*max(0,-sin(a))+.18*max(0,cos(t*pi*8))**7)
  elif color==AMBER:w=mix(AMBER,VIOLET,.22*max(0,-sin(a)))
  return tuple(q),w
 return loft(s,name,j,f,n,m)
def hotdish(s,large):
 w=32 if large else 21;span=w-4
 # True coarsely lumpy crisp potato surface. Rooted baked flecks
 # geometric relief, dark toasted valleys and golden ridges.
 def cracks(t,a):
  seam=cos(8*a+9*t)*sin(5*a-16*t)
  fleck=(.5+.5*cos(17*a+7*t))**3*(.5+.5*cos(39*t-4*a))**3
  grit=cos(21*a+11*t)*cos(32*t+3*a)
  return seam,fleck,grit
 def crust(t,a):
  f=sin(a);x=cos(a);seam,fleck,grit=cracks(t,a)
  q=sin(pi*t)**.52*(w+6+3*seam+3.5*fleck+.65*grit)
  p=(q*x,8+66*t,q*f)
  c=mix(VIOLET,AMBER,max(0,min(1,t+.21*seam+.55*fleck)))
  c=mix(c,VIOLET,.40*max(0,-grit)**4)
  if large:
   # Golden casserole crust with coarse irregular connected burnt
   # patches around the baked shell, not a smooth monochrome boulder.
   # Native rear portrait's large connected toasted masses. Keep the
   # actual deepest crust point but cut out the popcorn-frequency ripple.
   radius=sin(pi*t)**.52*(w+6+1.35*cos(3*a+2*t)*sin(3*pi*t))
   candidate=(radius*math.copysign(abs(x)**.82,x),p[1],radius*math.copysign(abs(f)**.82,f))
   keep=max(0,min(1,(-p[2]-35)*.24))
   p=tuple(a0*(1-keep)+b0*keep for a0,b0 in zip(candidate,p))
   tile=cos(3*a+2*t)*sin(3*a-6*t)+.18*cos(7*a-4*t)
   toast=max(0,min(1,2.0*(.52-t)+1.15*tile))
   c=mix(AMBER,VIOLET,.97*toast)
   gild=max(0,min(1,(t-.45)*2.6))*max(0,cos(a+.65))**3
   c=mix(c,WHITE,.43*gild*(1-toast))
  return p,c
 loft(s,'coarse irregular baked potato crust body','body',crust,44,48)
 # Integrated head shape: crisp rind and softened golden molten
 # central face. Forehead and outer cheeks remain baked with texture,
 # eye plane has smaller texture to preserve readable expression.
 def head(t,a):
  f=sin(a);x=cos(a);q=sin(pi*t)**.73;seam,fleck,grit=cracks(t,a)
  amp=(.65 if large else .82)*(1-.75*max(0,f)**6)
  xx=(w+1)*q*x*(1+.055*amp*seam+.025*amp*grit);yy=-27*cos(pi*t)
  zz=w*q*f*(1+.04*amp*seam)+6
  angle=math.radians(0 if large else 14);px=xx*cos(angle)-yy*sin(angle);py=54+xx*sin(angle)+yy*cos(angle)
  toast=max(0,min(1,(cos(4*a+7*t)*sin(6*a-9*t)-.08)*1.75));c=mix(AMBER,VIOLET,.30*max(0,-seam)**3+.17*max(0,grit)**4);c=mix(c,VIOLET,(.82 if large else .55)*toast)
  c=mix(c,WHITE,.24*fleck*max(0,f))
  if large:
   # Jagged toasted ridges along broad square cheek surfaces; face
   # itself remains clear of noisy eye and jaw sockets.
   side=max(0,min(1,(abs(x)-.40)*2.6))
   px*=1+.06*side*seam
   zz+=2.0*side*max(0,seam)*q
   patch=max(0,min(1,(.42-t)*1.5+1.12*cos(3*a+1.5*t)*sin(3*a-5*t)))
   c=mix(AMBER,VIOLET,.91*patch*max(.35,side))
   c=mix(c,WHITE,.42*max(0,min(1,(t-.5)*3))*max(0,f)**2*(1-patch))
  return (px,py,zz),c
 loft(s,'sculpted crisp tot face' if not large else 'molten casserole ogre head','head',head,42,44)
 # Distinct age expression and original dynamic eye/jaw tracks.
 for sign in (-1,1):
  lr='left' if sign<0 else 'right';arm=lr;tip='tip_'+lr;foot='foot_'+lr
  z=w+5
  ell(s,'carved golden eye socket '+lr,'lid_0',(sign*11,56,z+1.5),(6.8,8.2,3.1),WHITE,shade=False,n=14,m=18)
  ell(s,'deep caramel iris '+lr,'lid_0',(sign*11,56,z+3.7),(5.4,6.6,2),VIOLET,shade=False,n=12,m=18)
  ell(s,'animated focused eye pupil '+lr,'focus_0',(sign*11,56.2,z+5.4),(3.5,5.1 if not large else 4.2,1.6),INK,shade=False,n=12,m=18)
  ell(s,'eye gleam '+lr,'focus_0',(sign*11-1,58,z+6.7),(1,1.3,.60),WHITE,shade=False,n=10,m=14)
  ell(s,'moving eyelid '+lr,'edge_0',(sign*11,62,z+4.4),(5.4,.8,1.1),VIOLET,tilt=sign*17 if large else 0,shade=False,n=12,m=16)
  if large:
   ell(s,'angry ogre articulated brow '+lr,'brow_'+lr,(sign*12,64.5,37),(10,3,4),VIOLET,sign*27,shade=False,n=14,m=20)
  # Source stance. Wide flared toe and planted foot, true fried crisp
  # potato ridges and underside shadow, no rubber shoe or costume.
  tube(s,'small stout toasted leg '+lr,foot,[(sign*span/2,30,0,0,0),(sign*span*.75,20,3,9,8),(sign*span,8,5,0,0)],VIOLET,n=20,m=18)
  def toe(t,a):
   f=sin(a);u=cos(a);r=sin(pi*t)**.46*(1.16-.36*t);dx=11.8*u*r*(1+.22*f);dz=17*f*r+8-10*t
   p=(sign*span+.92*dx+.39*sign*dz,t*(17-4*f*r),8+.92*dz-.39*sign*dx)
   c=mix(AMBER,VIOLET,.44*max(0,1-4*t));c=mix(c,VIOLET,.18*max(0,cos(10*a+8*t))**3)
   return p,c
  loft(s,'flared crisp tot toe '+lr,foot,toe,24,28)
  if large:
   # massive breaded arms, dark toasted knuckles on original TIP.
   def armshape(t,a,hand=False):
    f=sin(a);x=cos(a);q=sin(pi*t)**.76;seam,fleck,grit=cracks(t,a)
    rx=14 if hand else 16;ry=17 if hand else 25;rz=15 if hand else 17
    c=(sign*(w+9),30,11) if hand else (sign*w,43,0)
    turn=math.radians(-23*sign if hand else 31*sign)
    dx=rx*q*x*(1+.035*seam+.035*grit);dy=-ry*cos(pi*t);dz=rz*q*f*(1+.03*grit)
    # Actual broken potato facets on the motion-owned arm skin,
    # widen relief locally without modifying the outer extent or pivot.
    zz=dz
    dz+=q*(1.4*seam+.8*grit)*(1-abs(f))
    px=dx*cos(turn)-dy*sin(turn);py=dx*sin(turn)+dy*cos(turn)
    py-=4.5*max(0,1-2*t)**2
    shade=mix(VIOLET,AMBER,.26+.35*t+.28*max(0,seam)+.12*fleck if hand else .65+.23*max(0,seam));toast=max(0,min(1,(cos(5*a+8*t)*sin(5*a-13*t)-.12)*2));shade=mix(shade,VIOLET,.76*toast)
    # Broad baked shoulder/hand planes, not hundreds of tiny dark
    # speckles. Keep original physical limb surfaces and stance.
    patch=max(0,min(1,(.55-t)*1.65+.95*cos(3*a+2*t)*sin(3*a-4*t)))
    shade=mix(AMBER,VIOLET,.97*patch)
    gild=max(0,min(1,(t-.43)*3))*max(0,cos(a-.25*sign))**2
    shade=mix(shade,WHITE,.38*gild*(1-patch))
    return (c[0]+px,c[1]+py,c[2]+dz),shade
   loft(s,'broad baked casserole arm '+lr,arm,lambda t,a:armshape(t,a),32,34)
   loft(s,'toasted articulated ogre knuckle '+lr,tip,lambda t,a:armshape(t,a,True),30,32)
  else:
   tube(s,'little crispy tot arm '+lr,arm,[(sign*11,39,-3,0,0),(sign*19,35,5,9,8),(sign*30,32,13,0,0)],AMBER,n=22,m=18)
   ell(s,'little dark toasted hand '+lr,tip,(sign*26,35,6),(5,7,6),VIOLET,-16*sign,shade=False,n=14,m=18)
  # Structural intact crisp potato ridges, individual real solid lumps
  # at exact native positions; mature additional 6 CREST tots.
  for i in range(3):
   def crisp(t,a):
    f=sin(a);u=cos(a);cut=cos(6*a+3*t+i);r=sqrt(max(0,1-(2*t-1)**4))*(9+1.6*cut+.65*cos(15*a+18*t))
    p=(sign*(w-6*t-3)+r*u,34+12*i+21*t,-12+r*f+3*sign*i)
    c=mix(AMBER,VIOLET,.23*(1-cut));c=mix(c,WHITE,.13*max(0,cut)**4)
    if large:
     # Rind is not round smooth nuggets: distinct flattened facets
     # along each chunky edge, same original support and top limits.
     # These three small side crust roots merge into the main shell.
     # Leave the largest upper shoulder visible; the lower two are
     # retained actual head-owned flesh, rather than floating nuggets.
     previous=p
     wide=10.8+1.2*cos(3*a+2*t+i)
     q=sqrt(max(0,1-(2*t-1)**4))*wide
     p=(sign*(17+3*i-4*t)+q*math.copysign(abs(u)**.73,u),
        34+12*i+21*t,-8-3*i+q*math.copysign(abs(f)**.72,f))
     # Keep the authored physical head envelope at the narrow old
     # lateral and rear extreme; the rest of the mass stays embedded.
     keep=max(0,min(1,max((abs(previous[0])-36)*.65,(-previous[2]-26)*.40)))
     p=tuple(a0*(1-keep)+b0*keep for a0,b0 in zip(p,previous))
     toast=max(0,min(1,(.58-t)*1.8+.78*cos(2*a+2*t+i)))
     c=mix(AMBER,VIOLET,.97*toast)
     c=mix(c,WHITE,.35*max(0,t-.35)*max(0,u*sign)*(1-toast))
    return p,c
   loft(s,'irregular intact crisp potato ridge '+lr+str(i),'head',crisp,26,28)
   if large:
    def tot(t,a):
     f=sin(a);x=cos(a);ridge=sin(6*a+13*t+i);crumb=cos(13*a+17*t)*cos(19*t-3*a)
     # Six real original crest bones/parts become three connected
     # paired broad casserole masses with large faceted upper planes:
     # central top, middle rear shoulders and low rear crust.
     q=max(0,1-(2*t-1)**4)**.42*(14.9+1.65*cos(3*a+4*t+i)+.45*cos(7*a+3*t))
     cx=sign*(7+4*i+2*t)
     cy=67-6*i+27*t
     cz=1-10*i
     p=(cx+q*math.copysign(abs(x)**.63,x),cy,cz+q*math.copysign(abs(f)**.65,f))
     patch=max(0,min(1,(.61-t)*1.85+.84*cos(2*a+2*t+i)*sin(2*a-3*t)))
     c=mix(AMBER,VIOLET,.96*patch)
     gild=max(0,min(1,(t-.41)*2.7))*max(0,cos(a+.5))**2
     c=mix(c,WHITE,.46*gild*(1-patch))
     return p,c
    loft(s,'baked tater tot crown/back ridge '+lr+str(i),'crest',tot,26,28)
    ell(s,'golden crunchy knuckle segment '+lr+str(i),tip,(sign*(w+2+6*i),26,24),(5,9,5),AMBER,shade=False,n=12,m=18)
 if large:
  # Broad actual rectangular mouth with dark depth and four attached
  # exposed sharp white teeth, same original head owner and jaw pivot.
  def opening(t,a):
   q=sin(pi*t)**.28;u=cos(a);v=sin(a)
   return (20*q*math.copysign(abs(u)**.44,u),43-8*cos(pi*t)+2.5*q*abs(u),36.7+4.3*q*math.copysign(abs(v)**.5,v)),INK
  loft(s,'moving dark casserole ogre mouth','jaw',opening,20,24)
  for xx in (-12,-4,4,12):
   tube(s,'pointed pale ogre tooth '+str(xx),'head',[(xx,51,41,0,0),(xx,49,41,4,3),(xx,44,41,0,0)],WHITE,n=14,m=14)
 else:
  def smile(t,a):
   f=sin(a);x=cos(a);q=sin(pi*t)**.63
   p=(7*(2*t-1),48+1.5*(t-.5)-q*(2.5+2.7*x),24+q*(2.6+2.6*f))
   return p,mix(INK,AMBER,.68*max(0,min(1,(x-.3)*2.3))*q)
  loft(s,'moving small crisp tot smile','jaw',smile,22,22)
for s,large in [('totlit',False),('casserogre',True)]:hotdish(s,large)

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
 # Rest floor y=0 remains native.
with open(os.path.join(OUT,'hotdish-family.json'),'w')as f:json.dump({'schema':1,'parts':parts},f,separators=(',',':'))
with open(os.path.join(OUT,'validation.json'),'w')as f:json.dump(summary,f,indent=2)
# editable source, same native centerline coordinates; separately isolated collections.
for s,obs in species_objects.items():
 c=bpy.data.collections.new(s);bpy.context.scene.collection.children.link(c)
 for ob in obs:
  for old in list(ob.users_collection):old.objects.unlink(ob)
  c.objects.link(ob)
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT,'hotdish-family.blend'))
if '--mesh-only' in sys.argv:raise SystemExit(0)
# studio render of EXACT evaluated meshes (no replacement image); camera three-quarter views.
scene=bpy.context.scene;scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=64;scene.cycles.use_denoising=False
scene.render.resolution_x=720;scene.render.resolution_y=584;scene.render.resolution_percentage=100
scene.world.color=(.35,.35,.35);scene.view_settings.view_transform='Standard';scene.view_settings.exposure=-.85
bpy.ops.object.camera_add();cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=1.95
def target(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
for pos,power,size in [((2,-3,4),420,3),((-3,-1,2),225,3),((1,3,3),300,2)]:
 bpy.ops.object.light_add(type='AREA',location=pos);l=bpy.context.object;l.data.energy=power;l.data.shape='DISK';l.data.size=size;target(l,(0,0,.35))
for s,obs in species_objects.items():
 for t,oo in species_objects.items():
  for ob in oo:ob.hide_render=(s!=t)
 cam.data.ortho_scale=1.54 if s=='totlit' else 1.84
 for label,loc in [('front',(2.3,-3.2,1.8)),('rear',(-2.6,3.4,1.7))]:
  cam.location=loc;target(cam,(0,.02,.51));scene.render.filepath=os.path.join(OUT,s+'-'+label+'.png');bpy.ops.render.render(write_still=True)
print(json.dumps(summary,indent=2))
