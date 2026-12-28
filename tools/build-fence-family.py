"""Editable native art authoring: blender -b -t 8 --python-exit-code 1 -P build-fence-family.py."""
import bpy, bmesh, math, json, os, collections, sys
from mathutils import Vector
from math import sin,cos,pi,sqrt
ROOT=os.path.dirname(os.path.abspath(__file__)); OUT=os.path.abspath(sys.argv[sys.argv.index('--')+1]) if '--' in sys.argv else os.path.join(ROOT,'output')
os.makedirs(OUT,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
parts=[]; species_objects={}; material={}
WHITE=(1,0,0); AMBER=(0,1,0); VIOLET=(0,0,1); INK=(0,0,0)
palettes={'driftpeg':[(255,255,255),(164,213,238),(65,106,148),(0,0,0)],'fencicle':[(255,255,255),(139,197,230),(57,90,139),(0,0,0)],'rimeguard':[(255,255,255),(172,222,246),(41,82,131),(0,0,0)]}
def mix(a,b,t): return tuple(x+(y-x)*max(0,min(1,t)) for x,y in zip(a,b))
def V(p):return Vector((p[0]/100,-p[2]/100,p[1]/100))
def native(p):return [round(p.x*100,6),round(p.z*100,6),round(-p.y*100,6)]
def lin(s):s=s/255;return s/12.92 if s<=.04045 else ((s+.055)/1.055)**2.4
def mat(species,glass):
 key=species,glass
 if key in material:return material[key]
 m=bpy.data.materials.new(species+(' glacial ice' if glass else ' snow'));m.use_nodes=True
 nt=m.node_tree;n=nt.nodes;link=nt.links.new
 bs=n.get('Principled BSDF');bs.inputs['Roughness'].default_value=.28 if glass else .82
 bs.inputs['Coat Weight'].default_value=.18 if glass else .01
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
 if species=='rimeguard':
  n=max(10,round(n*.84));m=max(12,round(m*.84))
 elif species=='fencicle':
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
def driftpeg_posts(s):
 # Original packed Driftpeg is a compact FOUR-legged glacial animal
 # with vertical snow-covered pegs across its back, not a standing
 # humanoid holding an ice slat. Four grown supports and one taller
 # central dorsal peg; all five have physically squared side faces.
 def sp(v,p=.43):return math.copysign(abs(v)**p,v)
 def trunk(t,a):
  r=sin(pi*t)**.44;u,v=cos(a),sin(a)
  return(23*r*sp(u),26+16*r*sp(v),-31+57*t),mix(VIOLET,AMBER,.26+.50*max(0,v))
 loft(s,'compact quadrupedal glacial trunk','body',trunk,30,28,True)
 for side,lr in [(-1,'left'),(1,'right')]:
  for front in [True,False]:
   z=17 if front else -23; x=side*20
   owner=lr if front else 'body'
   foot='foot_'+lr if front else 'hind_'+lr
   height=(49 if front else 57)+(1 if side>0 else -1)
   def peg(t,a,x=x,z=z,height=height):
    r=min(1,t*12,(1-t)*10)**.25
    cap=max(0,min(1,(t-.77)*7.4))
    capfront=1+(.10*cos(4*a+side))*cap
    xx=x+10.5*r*sp(cos(a))*capfront;zz=z+10.8*r*sp(sin(a))*capfront
    yy=15+(height-15)*t+1.5*r*cap*cos(3*a)
    ice=mix(VIOLET,AMBER,max(0,min(1,(cos(a)*side+.85)*1.8)))
    stripe=max(0,min(1,1-abs(cos(a)-.38)*9))*max(0,min(1,(t-.11)*3))*max(0,min(1,(.82-t)*5))
    return(xx,yy,zz),mix(mix(ice,WHITE,.46*stripe),WHITE,cap)
   loft(s,'snow-capped vertical grown ice peg '+lr+(' front' if front else ' hind'),owner,peg,28,28,True)
   # Four individually articulated tapered legs, anchored under each
   # corresponding grown post, ending in big low snowy paws.
   tube(s,'short thick quadrupedal ice leg '+lr+(' front' if front else ' hind'),foot,[(x,31,z,0,0),(x,25,z,10,10),(x,13,z+2,11,11),(x,7,z+3,0,0)],VIOLET,n=22,m=20)
   def paw(t,a,x=x,z=z):
    r=sin(pi*t)**.30;u,v=sp(cos(a),.48),sp(sin(a),.48)
    cap=max(0,min(1,(t-.52)*3.4))
    return(x+13.0*r*u,16*t,z+5+14*r*v),mix(mix(VIOLET,AMBER,.68),WHITE,cap)
   loft(s,'broad planted snowy paw '+lr+(' front' if front else ' hind'),foot,paw,20,24,True)
 def central(t,a):
  r=min(1,t*12,(1-t)*10)**.25;u,v=cos(a),sin(a);cap=max(0,min(1,(t-.77)*8))
  return(10.8*r*sp(u),22+40*t+1.6*cap*r*cos(3*a),-27+10.5*r*sp(v)),mix(mix(VIOLET,AMBER,.35+.48*max(0,u)),WHITE,cap)
 loft(s,'highest central snowy dorsal ice peg','body',central,30,28,True)

def fence(s,rails):
 span=23+8*rails;top=34+22*rails;neck=36+3*rails
 # Squarish glacial cross sections with beveled edges, no generic
 # cylinders. Polar signed power creates softened rectangular faces.
 def sp(x,p=.48):return math.copysign(abs(x)**p,x)
 # Distinct sag, two slats, and adult arched shelter retaining source
 # negative spaces. Layered raised cornice sculpted into each rail.
 if rails==1:driftpeg_posts(s)
 for i in range(0 if rails==1 else rails):
  height=31+23*i
  def rail(t,a):
   x=2*t-1;q=max(0,1-x*x)**.22;back=sin(a);up=cos(a)
   drift=2.3*sin(x*7+i*2)
   bow=4*x*x if rails==1 else 2*(1-x*x) if rails==2 else (8+2*i)*(1-x*x)-3
   fringe=max(0,cos(16*x+i))**4;corn=max(0,min(1,(up-.24)*4))
   yy=height+bow+(10*sp(up)+drift*max(0,up)-fringe*corn*(1-up)*4)*q
   zz=-5*(1-x*x)-(10+4*corn)*sp(back)*q
   color=mix(VIOLET,AMBER,max(0,min(1,(up+.48)*4)))
   color=mix(color,WHITE,max(0,min(1,(up-.43)*7)))
   color=mix(color,WHITE,.14*max(0,abs(back)-.8))
   return ((span+13)*x,yy,zz),color
  loft(s,'arched shelter rail '+str(i) if rails==3 else 'snow-capped ice rail '+str(i),'body',rail,32,28,True)
  # Inherited backside overhang and small tapered hanging icicles.
  for sign in (-1,1):
   x=sign*(span-15-i*4);root=height+(3 if rails==3 else 0)
   ell(s,'wind-packed rail cornice '+str(i)+str(sign),'body',(x,root+8,-12),(11,5,7),WHITE,sign*(6-6*rails),shade=False,n=10,m=14)
   tube(s,'short snowy rail pendant '+str(i)+str(sign),'body',[(x+4*sign,root+8,-15,0,0),(x+4*sign,root+4,-16,4,3),(x+5*sign,root-3-2*i,-18,0,0)],WHITE,n=14,m=12)
   tube(s,'clear rail icicle '+str(i)+str(sign),'body',[(x,root-2,-11,0,0),(x+sign,root-5,-12,4,3),(x+sign*2,root-17-2*i,-13,0,0)],AMBER,n=16,m=12)
 # Ice animal body neck extends forward of shelter as in original.
 tube(s,'dark ice neck connecting rails and face','body',[(0,32,-7,0,0),(0,35,0,16,14),(0,neck,24,14,12),(0,neck,26,0,0)],VIOLET,n=24,m=18)
 ell(s,'solid shoulder ice shell','body',(0,neck+2,14),(18,15,22),AMBER,shade=False,n=18,m=22,glass=True)
 # sloping helmet/face cap; native face geometry coordinates exact.
 width=17+2*rails
 def cap(t,a):
  q=sin(pi*t)**.61;down=sin(a);side=cos(a)
  p=(width*sp(side,.65)*q,neck+9-13*t-17*sp(down,.74)*q,9+41*t)
  snow=max(0,min(1,(.08-down)*5));jaw=max(0,min(1,(down-.38)*2.1));w=mix(AMBER,WHITE,snow);w=mix(w,VIOLET,jaw)
  return p,w
 loft(s,'sloping ice face and sculpted snow cap','head',cap,28,32,True)
 for sign in (-1,1):
  lr='left' if sign<0 else 'right';arm=lr;foot='foot_'+lr;x=sign*span;peak=top+sign*(2+rails)
  if rails>1:ell(s,'rounded snow brow cap '+lr,'head',(sign*8,neck+15,27),(12,8,20),WHITE,shade=False,n=12,m=18)
  if rails==1:
   pass # Packed juvenile has a single smooth snowlid, not ears.
  else:
   tube(s,'swept head ice cheek crest '+lr,'head',[(sign*13,neck+9,24,0,0),(sign*17,neck+12,20,9,7),(sign*(14+5*rails),neck+19+3*rails,11,0,0)],AMBER,n=18,m=14)
  if rails==3:
   tube(s,'mature angular cheek plate '+lr,'head',[(sign*10,neck+1,24,0,0),(sign*20,neck-4,24,11,7),(sign*32,neck-16,24,0,0)],AMBER,n=18,m=14)
   tube(s,'long cheek icicle '+lr,'head',[(sign*14,neck,38,0,0),(sign*16,neck-5,39,6,5),(sign*21,neck-21,42,0,0)],WHITE,n=16,m=12)
  tube(s,'cheek snow fringe '+lr,'head',[(sign*14,neck+6,35,0,0),(sign*14,neck+1,35,5,4),(sign*16,neck-11,34,0,0)],WHITE,n=14,m=12)
  # Eyes are embedded dark and frosty focused, not cartoon bulbous eyes.
  ell(s,'embedded dark ice eye socket '+lr,'lid_0',(sign*11,neck+2,45 if rails==1 else 43),((6,6,2.5) if rails==1 else (8,8,6)),VIOLET,shade=False,n=12,m=18)
  ell(s,'ice blue iris '+lr,'lid_0',(sign*11,neck+2,47.2 if rails==1 else 48),((4.5,5.2,1.5) if rails==1 else (5.8,6.2,2.6)),AMBER,shade=False,n=12,m=16)
  ell(s,'focused gaze '+lr,'focus_0',(sign*11,neck+2.3,48.7 if rails==1 else 50.2),((2.8,3.8,.9) if rails==1 else (3.1,3.5,1.8)),INK,shade=False,n=12,m=16)
  ell(s,'small eye glint '+lr,'focus_0',(sign*11-1,neck+3.8,49.4 if rails==1 else 51.7),((.8,1.0,.4) if rails==1 else (.9,1.1,.6)),WHITE,shade=False,n=10,m=12)
  ell(s,'moving eyelid edge '+lr,'edge_0',(sign*11,neck+6.6,47.9 if rails==1 else 49),((4.0,.8,.8) if rails==1 else (5.0,1,1.5)),VIOLET,shade=False,n=10,m=12)
  ell(s,'articulated stern snow brow '+lr,'brow_'+lr,(sign*11,neck+10,43),(10,4,5),AMBER if rails==3 else WHITE,sign*(11*rails-8),shade=False,n=14,m=18)
  if rails==1:continue
  if rails>1:
   tube(s,'vertical fixed ice mortise '+lr,'body',[(x-sign*5,29,0,0,0),(x-sign*5,38,0,8,7),(x-sign*5,top-21,0,0,0)],VIOLET,n=16,m=14)
   tube(s,'neck brace into snow rail '+lr,'body',[(sign*10,neck-5,14,0,0),(sign*20,neck-7,9,11,9),(x,31,0,0,0)],VIOLET,n=18,m=14)
   ell(s,'shoulder frozen mortise '+lr,arm,(x-sign*4,32,8),(13,15,11),AMBER,-sign*21,True,False,n=14,m=18)
  # Deeply beveled ice post. Cross section near rectangle, facets and
  # pigment glints match snow-covered square pegs, not cylindrical bars.
  def post(t,a):
   q=sin(pi*t)**.19*12;z=sin(a);side=cos(a)
   px=x+q*sp(side,.45)+sign*(t-.45)*4
   py=14+t*(peak-14);pz=q*1.17*sp(z,.45)
   c=mix(VIOLET,AMBER,max(0,min(1,(side*sign+.86)*1.8)));flash=max(0,min(1,abs(side*sign-.5+.4*cos(t*8))*3))
   c=mix(c,WHITE,.51*(1-flash))
   return (px,py,pz),c
  loft(s,'beveled telescoping ice support post '+lr,arm,post,22,24,True)
  ell(s,'post wind packed snow cap '+lr,arm,(x+2*sign,peak-5,0),(14,9,16),WHITE,12*sign,shade=False,n=12,m=20)
  ell(s,'overlapping packed snow cornice '+lr,arm,(x-5*sign,peak-2,-2),(9,8,12),WHITE,-13*sign,shade=False,n=10,m=16)
  if rails==2:
   tube(s,'hooked ice spur '+lr,arm,[(x,peak-8,0,0,0),(x+8*sign,peak+1,-3,9,6),(x+16*sign,peak+15,-8,0,0)],AMBER,n=18,m=14)
   tube(s,'white inner spur '+lr,arm,[(x,peak-3,3,0,0),(x+7*sign,peak+5,1,6,5),(x+13*sign,peak+12,-3,0,0)],WHITE,n=16,m=12)
  if rails==3:
   ell(s,'adult deep ice cross brace '+lr,arm,(x,peak-17,0),(17,10,16),VIOLET,-sign*13,shade=False,n=12,m=18)
   ell(s,'adult giant snow cornice '+lr,arm,(x,peak-10,2),(19,10,18),WHITE,-sign*13,shade=False,n=14,m=20)
   tube(s,'mature hanging ice buttress '+lr,arm,[(x+7*sign,peak-11,9,0,0),(x+8*sign,peak-18,11,6,5),(x+11*sign,peak-35,15,0,0)],AMBER,n=18,m=14)
   tube(s,'mature snow pendant '+lr,arm,[(x-5*sign,peak-8,14,0,0),(x-6*sign,peak-14,15,6,5),(x-7*sign,peak-28,18,0,0)],WHITE,n=16,m=12)
  tube(s,'outer post hanging snow spike '+lr,arm,[(x+7*sign,peak-7,9,0,0),(x+7*sign,peak-10,10,5,4),(x+8*sign,peak-20,11,0,0)],WHITE,n=14,m=12)
  tube(s,'outer post hanging ice spear '+lr,arm,[(x-4*sign,peak-6,11,0,0),(x-4*sign,peak-10,12,4,3),(x-3*sign,peak-24,14,0,0)],AMBER,n=14,m=12)
  # Broad planted ice hooves, square bevel and powder toe cap.
  tube(s,'telescoping planted lower ice leg '+lr,foot,[(x,28+rails*6,0,0,0),(x,20,0,9,10),(x,8,1,11,11),(x,6,1,0,0)],VIOLET,n=18,m=18)
  def hoof(t,a):
   q=sin(pi*t)**.26;u=cos(a);v=sin(a)
   return (x+13*q*sp(u,.48),16*t,3+16*q*sp(v,.48)),mix(VIOLET,AMBER,max(0,min(1,(t-.25)*2)))
  loft(s,'planted faceted ice foot '+lr,foot,hoof,18,24,True)
  ell(s,'snow-covered toe '+lr,foot,(x,10,15),(14,5,11),WHITE,shade=False,n=12,m=18)
  ell(s,'rear snow heel '+lr,foot,(x,10,-8),(11,6,10),WHITE,shade=False,n=10,m=16)
 if rails==1:
  # One snow blanket grown across upper face. No disconnected
  # ear/cap balls obscuring the large friendly ice face.
  def snowlid(t,a):
   r=sin(pi*t)**.41;u,v=cos(a),sin(a)
   return(22*r*sp(u,.58),neck+17-15*t+4.5*r*v,8+42*t),mix(AMBER,WHITE,max(0,min(1,(v+.36)*3.8)))
  loft(s,'single sloping packed snow face blanket','head',snowlid,30,30)
 # Faceted projecting face ledge, not a round animal muzzle.
 def muzzle(t,a):
  q=sin(pi*t)**.34;u=cos(a);v=sin(a)
  return ((10 if rails==1 else 12)*sp(u,.62)*q,neck-5-8*cos(pi*t),43+(5 if rails==1 else 10)*sp(v,.62)*q),mix(AMBER,WHITE,max(0,min(1,(t-.20)*2)))
 loft(s,'angular projecting snow covered face ledge','head',muzzle,18,24)
 def nose(t,a):
  q=sin(pi*t)**.32;u=cos(a);v=sin(a)
  return ((3 if rails==1 else 5)*sp(u,.50)*q,neck-3-3*cos(pi*t),(50.2 if rails==1 else 53.8)+(1.5 if rails==1 else 4)*sp(v,.50)*q),VIOLET
 loft(s,'faceted dark ice nose','head',nose,12,16,True)
 ell(s,'nose glint','head',(-2,neck-2,51.8 if rails==1 else 58),((.65,.65,.45) if rails==1 else (1,1,1)),WHITE,shade=False,n=10,m=12)
 ell(s,'articulated mouth seam','jaw',(0,neck-10,47 if rails==1 else 48),((6,1.2,2) if rails==1 else (9,2,7)),INK,shade=False,n=12,m=16)
 ell(s,'articulated ice chin','jaw',(0,neck-12,44),((10,3,5) if rails==1 else (11,4,10)),AMBER,shade=False,n=12,m=18)
def evolved_fence(s,rails):
 # Evolved packed originals are four-footed shelter creatures. Slats
 # run FRONT to HIND along each flank, not a vertical humanoid ladder.
 mature=rails==3
 side=26 if mature else 23
 zfront=21 if mature else 19
 zback=-59 if mature else -48
 neck=36+3*rails
 def sp(v,p=.43):return math.copysign(abs(v)**p,v)
 def torso(t,a):
  r=sin(pi*t)**.45;u,v=cos(a),sin(a)
  return((side-4)*r*sp(u),23+13*r*sp(v),zback-5+(zfront-zback+12)*t),mix(VIOLET,AMBER,.28+.42*max(0,v))
 loft(s,'low elongated quadrupedal ice trunk','body',torso,30,28,True)
 for sign,lr in [(-1,'left'),(1,'right')]:
  x=sign*side
  for i in range(rails):
   y0=(28+20*i) if mature else (34+25*i)
   rise=(15+2*i) if mature else 1.5
   def slat(t,a,i=i,y0=y0,rise=rise,x=x,sign=sign):
    r=min(1,t*15,(1-t)*15)**.27;u,v=cos(a),sin(a)
    z=zback-1+(zfront-zback+2)*t
    bend=rise*sin(pi*t)
    yy=y0+bend+(7.4 if mature else 6.8)*r*sp(v,.40)
    xx=x+(7.8 if mature else 7.0)*r*sp(u,.38)
    snow=max(0,min(1,(v-.27)*3.1))
    glint=max(0,min(1,(.16-abs(v-.12-.12*sin(7*t)))*6))
    tint=mix(VIOLET,AMBER,.40+.54*max(0,u*sign))
    return(xx,yy,z),mix(mix(tint,WHITE,.35*glint),WHITE,snow)
   loft(s,('longitudinal arched shelter slat ' if mature else 'longitudinal straight ice slat ')+lr+' '+str(i+1),'body',slat,36,24,True)
  for front in [True,False]:
   z=zfront if front else zback
   owner=lr if front else 'body';foot='foot_'+lr if front else 'hind_'+lr
   top=(90 if mature else 75)+(2 if not front else 0)+(1 if sign>0 else -1)
   def peg(t,a,x=x,z=z,top=top):
    r=min(1,t*13,(1-t)*10)**.25;u,v=cos(a),sin(a)
    cap=max(0,min(1,(t-.82)*8.0));outer=1+.035*cos(4*a+sign)*cap
    yy=15+(top-15)*t+1.8*cap*r*cos(3*a)
    xx=x+(11.8 if mature else 10.6)*r*sp(u)*outer;zz=z+(12.6 if mature else 11.5)*r*sp(v)*outer
    ice=mix(VIOLET,AMBER,max(0,min(1,(u*sign+.9)*1.4)))
    bright=max(0,min(1,1-abs(u-.38)*8))*(1-cap)*.47
    return(xx,yy,zz),mix(mix(ice,WHITE,bright),WHITE,cap)
   loft(s,'tall grown corner snow peg '+lr+(' front' if front else ' hind'),owner,peg,32,26,True)
   tube(s,'splayed quadrupedal ice strut '+lr+(' front' if front else ' hind'),foot,[(x,44 if mature else 37,z,0,0),(x,31,z,11,12),(x+sign*3,16,z+1,12,13),(x+sign*3,7,z+4,0,0)],VIOLET,n=24,m=20)
   def paw(t,a,x=x,z=z,sign=sign):
    r=sin(pi*t)**.30;u,v=sp(cos(a),.48),sp(sin(a),.48);snow=max(0,min(1,(t-.43)*3.7))
    return(x+sign*3+(15 if mature else 13)*r*u,17*t,z+5+(16 if mature else 14)*r*v),mix(mix(VIOLET,AMBER,.65),WHITE,snow)
   loft(s,'wide four-footed snowy paw '+lr+(' front' if front else ' hind'),foot,paw,22,24,True)
  if mature:
   def apex(t,a,x=x):
    r=min(1,t*13,(1-t)*10)**.25;u,v=cos(a),sin(a);cap=max(0,min(1,(t-.82)*8))
    return(x-sign*12+10.5*r*sp(u),27+76*t+1.6*cap*r*cos(3*a),-16+11*r*sp(v)),mix(mix(VIOLET,AMBER,.36+.52*max(0,u*sign)),WHITE,cap)
   loft(s,'high central arch support snow peg '+lr,'body',apex,32,26,True)
 # Face remains a genuinely attached ice animal head with native eyes.
 # Ice animal body neck extends forward of shelter as in original.
 tube(s,'dark ice neck connecting rails and face','body',[(0,32,-7,0,0),(0,35,0,16,14),(0,neck,24,14,12),(0,neck,26,0,0)],VIOLET,n=24,m=18)
 ell(s,'solid shoulder ice shell','body',(0,neck+2,14),(18,15,22),AMBER,shade=False,n=18,m=22,glass=True)
 # sloping helmet/face cap; native face geometry coordinates exact.
 width=17+2*rails
 def cap(t,a):
  q=sin(pi*t)**.61;down=sin(a);side=cos(a)
  p=(width*sp(side,.65)*q,neck+9-13*t-17*sp(down,.74)*q,9+41*t)
  snow=max(0,min(1,(.08-down)*5));jaw=max(0,min(1,(down-.38)*2.1));w=mix(AMBER,WHITE,snow);w=mix(w,VIOLET,jaw)
  return p,w
 loft(s,'sloping ice face and sculpted snow cap','head',cap,28,32,True)
 for sign in (-1,1):
  lr='left' if sign<0 else 'right'
  tube(s,'cheek snow fringe '+lr,'head',[(sign*14,neck+6,35,0,0),(sign*14,neck+1,35,5,4),(sign*16,neck-11,34,0,0)],WHITE,n=14,m=12)
  # Eyes are embedded dark and frosty focused, not cartoon bulbous eyes.
  ell(s,'embedded dark ice eye socket '+lr,'lid_0',(sign*11,neck+2,45),(6,6,2.5),VIOLET,shade=False,n=12,m=18)
  ell(s,'ice blue iris '+lr,'lid_0',(sign*11,neck+2,47.2),(4.5,5.2,1.5),AMBER,shade=False,n=12,m=16)
  ell(s,'focused gaze '+lr,'focus_0',(sign*11,neck+2.3,48.7),(2.8,3.8,.9),INK,shade=False,n=12,m=16)
  ell(s,'small eye glint '+lr,'focus_0',(sign*11-1,neck+3.8,49.4),(.8,1.0,.4),WHITE,shade=False,n=10,m=12)
  ell(s,'moving eyelid edge '+lr,'edge_0',(sign*11,neck+6.6,47.9),(4.0,.8,.8),VIOLET,shade=False,n=10,m=12)
  ell(s,'articulated stern snow brow '+lr,'brow_'+lr,(sign*11,neck+10,43),(10,4,5),AMBER if rails==3 else WHITE,sign*(11*rails-8),shade=False,n=14,m=18)
 if rails>=1:
  # One snow blanket grown across upper face. No disconnected
  # ear/cap balls obscuring the large friendly ice face.
  def snowlid(t,a):
   r=sin(pi*t)**.41;u,v=cos(a),sin(a)
   return((22+2*(rails-1))*r*sp(u,.58),neck+17-15*t+4.5*r*v,8+42*t),mix(AMBER,WHITE,max(0,min(1,(v+.36)*3.8)))
  loft(s,'single sloping packed snow face blanket','head',snowlid,30,30)
 # Faceted projecting face ledge, not a round animal muzzle.
 def muzzle(t,a):
  q=sin(pi*t)**.34;u=cos(a);v=sin(a)
  return (10*sp(u,.62)*q,neck-5-8*cos(pi*t),43+5*sp(v,.62)*q),mix(AMBER,WHITE,max(0,min(1,(t-.20)*2)))
 loft(s,'angular projecting snow covered face ledge','head',muzzle,18,24)
 def nose(t,a):
  q=sin(pi*t)**.32;u=cos(a);v=sin(a)
  return (3*sp(u,.50)*q,neck-3-3*cos(pi*t),50.2+1.5*sp(v,.50)*q),VIOLET
 loft(s,'faceted dark ice nose','head',nose,12,16,True)
 ell(s,'nose glint','head',(-2,neck-2,51.8),(.65,.65,.45),WHITE,shade=False,n=10,m=12)
 ell(s,'articulated mouth seam','jaw',(0,neck-10,47),(6,1.2,2),INK,shade=False,n=12,m=16)
 ell(s,'articulated ice chin','jaw',(0,neck-12,44),(10,3,5),AMBER,shade=False,n=12,m=18)

fence('driftpeg',1)
evolved_fence('fencicle',2)
evolved_fence('rimeguard',3)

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
 # Native Model::finish normalizes planted source rest bounds.
with open(os.path.join(OUT,'fence-family.json'),'w')as f:json.dump({'schema':1,'parts':parts},f,separators=(',',':'))
with open(os.path.join(OUT,'validation.json'),'w')as f:json.dump(summary,f,indent=2)
# editable source, same native centerline coordinates; separately isolated collections.
for s,obs in species_objects.items():
 c=bpy.data.collections.new(s);bpy.context.scene.collection.children.link(c)
 for ob in obs:
  for old in list(ob.users_collection):old.objects.unlink(ob)
  c.objects.link(ob)
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT,'fence-family.blend'))
# studio render of EXACT evaluated meshes (no replacement image); camera three-quarter views.
scene=bpy.context.scene;scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=18;scene.cycles.use_denoising=True
scene.render.resolution_x=720;scene.render.resolution_y=584;scene.render.resolution_percentage=100
scene.world.color=(.35,.35,.35);scene.view_settings.view_transform='Standard';scene.view_settings.exposure=-.95
bpy.ops.object.camera_add();cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=1.95
def target(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
for pos,power,size in [((2,-3,4),420,3),((-3,-1,2),225,3),((1,3,3),300,2)]:
 bpy.ops.object.light_add(type='AREA',location=pos);l=bpy.context.object;l.data.energy=power;l.data.shape='DISK';l.data.size=size;target(l,(0,0,.35))
for s,obs in species_objects.items():
 for t,oo in species_objects.items():
  for ob in oo:ob.hide_render=(s!=t)
 cam.data.ortho_scale=1.56 if s=='driftpeg' else 1.86 if s=='fencicle' else 2.1
 for label,loc in [('front',(2.8,-2.8,1.6)),('rear',(-2.6,3.4,1.7)),('side',(4.0,0,1.55))]:
  cam.location=loc;target(cam,(0,.03,.49));scene.render.filepath=os.path.join(OUT,s+'-'+label+'.png');bpy.ops.render.render(write_still=True)
print(json.dumps(summary,indent=2))
