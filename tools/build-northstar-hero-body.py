"""Northstar body tailoring: original native-quality hero body cages.

Blender 4.5:
 blender -b -t 2 --python tools/build-northstar-hero-body.py -- OUTPUT
All pieces use the native bind pose. The evaluated JSON is mapped through
the live Bodice profile and original torso/leg blend joints in Rust, so
player body size, skin, outfit color and movement stay authoritative.
"""
import bpy,bmesh,math,json,sys
from pathlib import Path
from mathutils import Vector
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene
coll=bpy.data.collections.new('Hero / fitted layered outerwear and trousers');scene.collection.children.link(coll)
parts=[]
roles={'coat':(.035,.25,.40,1),'lining':(.89,.86,.72,1),'seam':(.11,.38,.52,1),
'edge':(.024,.12,.20,1),'metal':(.8,.65,.37,1),'pants':(.085,.13,.24,1),'denim-fold':(.045,.075,.15,1)}
mat={}
for r,c in roles.items():
 m=bpy.data.materials.new(r);m.diffuse_color=c;m.use_nodes=True
 b=m.node_tree.nodes.get('Principled BSDF');b.inputs['Base Color'].default_value=c;b.inputs['Roughness'].default_value=.70 if r!='metal' else .37
 mat[r]=m
def bl(p):x,y,z=p;return(x,-z,y)
def nt(p):return[round(p.x,6),round(p.z,6),round(-p.y,6)]
def make(group,name,role,verts,faces,sub=1):
 me=bpy.data.meshes.new(name);me.from_pydata([bl(v)for v in verts],[],faces);me.update()
 bm=bmesh.new();bm.from_mesh(me);bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces));bm.to_mesh(me);bm.free()
 ob=bpy.data.objects.new(name,me);coll.objects.link(ob);me.materials.append(mat[role])
 ob['native_group']=group;ob['semantic_material']=role
 for p in me.polygons:p.use_smooth=True
 if sub:
  mod=ob.modifiers.new('Tailored sculpt smooth','SUBSURF');mod.levels=sub;mod.render_levels=sub
 bpy.context.view_layer.update();g=bpy.context.evaluated_depsgraph_get();ev=ob.evaluated_get(g)
 m=ev.to_mesh(preserve_all_data_layers=True,depsgraph=g);m.calc_loop_triangles()
 parts.append(dict(group=group,name=name,role=role,positions=[nt(v.co)for v in m.vertices],normals=[nt(v.normal)for v in m.vertices],indices=[i for t in m.loop_triangles for i in t.vertices]));ev.to_mesh_clear()
# Default medium parka shape mirrors the native Bodice measured sections.
# Coordinates are transformed via actual user's BodyProfile at runtime.
REF=[(1.32,.382,.277,.017),(1.372,.398,.304,.022),(1.508,.351,.295,.025),
(1.62,.342,.295,.019),(1.83,.38665,.295,.011),(1.969,.419,.307,.013),
(2.132,.437,.326,.010),(2.261,.445,.309,.008),(2.364,.430,.279,.004),
(2.445,.356,.211,-.001),(2.514,.191,.157,-.013)]
def at(y):
 for i in range(1,len(REF)):
  if y<=REF[i][0]:
   y0,*a=REF[i-1];y1,*b=REF[i];t=max(0,min(1,(y-y0)/(y1-y0)));return[a[k]*(1-t)+b[k]*t for k in range(3)]
 return REF[-1][1:]
def front(x,y,h=0):
 w,z,c=at(y);return c+z*max(.0001,1-min(.993,abs(x/w))**2.36)**.424+h
def ring_mesh(group,name,role,rows,cols=24,power=.847,sub=1):
 verts=[];faces=[]
 for y,x,z,zc,xc in rows:
  for i in range(cols):
   a=i*math.tau/cols;u=math.sin(a);v=math.cos(a)
   verts.append((xc+x*math.copysign(abs(u)**power,u),y,zc+z*math.copysign(abs(v)**power,v)))
 for j in range(len(rows)-1):
  for i in range(cols):
   a=j*cols+i;b=j*cols+(i+1)%cols;faces.append((a,b,b+cols,a+cols))
 faces.extend([tuple(range(cols-1,-1,-1)),tuple(range((len(rows)-1)*cols,len(rows)*cols))])
 make(group,name,role,verts,faces,sub)
def tube(group,name,role,pts,r,cols=7,sub=1):
 verts=[];faces=[]
 for j,p in enumerate(pts):
  p=Vector(p);d=(Vector(pts[min(j+1,len(pts)-1)])-Vector(pts[max(0,j-1)])).normalized()
  guide=Vector((0,1,0)) if abs(d.y)<.85 else Vector((0,0,1))
  a=d.cross(guide).normalized();b=d.cross(a).normalized()
  for k in range(cols):
   f=k/cols*math.tau;verts.append(tuple(p+r*(math.cos(f)*a+math.sin(f)*b)))
 for j in range(len(pts)-1):
  for k in range(cols):
   i=j*cols+k;n=j*cols+(k+1)%cols;faces.append((i,n,n+cols,i+cols))
 faces += [tuple(range(cols-1,-1,-1)),tuple(range((len(pts)-1)*cols,len(pts)*cols))]
 make(group,name,role,verts,faces,sub)
# Sculpt the whole torso as a continuous curved garment. Slightly recessed
# base keeps dynamic under-shirt/medallions above the actual textile.
ring_mesh('torso','fitted torso cage','coat',[(y,x*.976,z*.966,p,0)for y,x,z,p in REF],28,.847,1)
# Each parka front is a thick, tailored sewn panel with a curved inner zip
# opening and a shoulder taper. Faces are joined on all edges and curved
# around the existing torso, not flat objects pinned on its chest.
rows=[(1.36,.148,.36),(1.42,.15,.37),(1.56,.143,.337),(1.71,.131,.35),
 (1.88,.12,.374),(2.07,.102,.40),(2.23,.118,.407),(2.37,.16,.354),
 (2.455,.145,.29)]
def panel(side):
 group='parka';nx=7;ny=len(rows)-1;verts=[];faces=[]
 def point(i,j,outer):
  y,l,r=rows[j];t=i/nx;x=side*(l+(r-l)*t)
  p=front(x,y)
  swell=.024*math.sin(math.pi*t)*(.7+.3*math.cos((y-1.8)*5))
  thickness=.026+.018*math.sin(math.pi*t)+swell
  return(x,y,p+thickness if outer else p-.004)
 for side2 in [True,False]:
  for j in range(ny+1):
   for i in range(nx+1):verts.append(point(i,j,side2))
 n=(nx+1)*(ny+1)
 for k in range(2):
  for j in range(ny):
   for i in range(nx):
    a=k*n+j*(nx+1)+i;faces.append((a,a+1,a+nx+2,a+nx+1))
 for j in [0,ny]:
  for i in range(nx):
   a=j*(nx+1)+i;faces.append((a,a+1,a+1+n,a+n))
 for i in [0,nx]:
  for j in range(ny):
   a=j*(nx+1)+i;faces.append((a,a+nx+1,a+nx+1+n,a+n))
 make(group,'left sewn jacket panel'if side<0 else 'right sewn jacket panel','coat',verts,faces,1)
 # Two real raised hems follow the tailored free edge and side.
 for i,role in [(0,'edge'),(nx-1,'seam')]:
  pts=[point(i,j,True) for j in range(ny+1)]
  tube(group,'front facing seam'if i==0 else 'side topstitch',role,pts,.013 if i==0 else .008,7,1)
 # Angular, unbuttoned collar faces, broad enough to read at field scale.
 pts=[(side*.142,2.462,front(side*.142,2.462,.057)),
      (side*.209,2.366,front(side*.209,2.366,.05)),
      (side*.155,2.267,front(side*.155,2.267,.05)),
      (side*.111,2.177,front(side*.111,2.177,.042))]
 tube(group,'rolled quilted collar','lining',pts,.045,10,1)
 # Slanted, inset front pocket rim with an actual zipper pull and hem.
 pts=[(side*.19,1.68,front(side*.19,1.68,.052)),
      (side*.24,1.73,front(side*.24,1.73,.052)),
      (side*.32,1.78,front(side*.32,1.78,.052))]
 tube(group,'pocket opening','edge',pts,.022,8,1)
 tube(group,'pocket zipper pull','metal',[(pts[0][0],pts[0][1],pts[0][2]+.011),(side*.18,1.63,front(side*.18,1.63,.061))],.016,8,1)
for s in [-1,1]:panel(s)

# Full trouser legs, sculpted from the knee-to-ankle and hip profile.
# Subtle continuous cloth taper and folds stay in the original bind space
# and never alter foot contacts or bone positions.
for side in [-1,1]:
 # Comparable native garment radii and centerline; runtime retargets these
 # to actual calf/thigh width and waistband.
 prof=[(.176,.139,-.145,.303),(.30,.173,-.117,.297),(.39,.190,-.096,.291),
 (.51,.207,-.061,.287),(.61,.208,-.035,.282),(.69,.193,-.013,.277),
 (.76,.172,.004,.274),(.80,.174,.012,.271),(.885,.186,.014,.257),
 (1.007,.206,.018,.242),(1.14,.229,.024,.225),(1.27,.236,.030,.207),(1.39,.216,.037,.189)]
 # Depth is bodily rather than cylindrical; the knee has two short
 # asymmetric compression folds and looser denim around the calf.
 verts=[];faces=[];cols=32
 for j,(y,r,z,x) in enumerate(prof):
  crease=math.exp(-((y-.78)/.115)**2)
  for k in range(cols):
   a=k*math.tau/cols;u=math.sin(a);v=math.cos(a)
   ripple=.012*crease*math.cos(3*a+1.7*y*side)
   rx=r+ripple;rz=(r+ripple)*1.085
   verts.append((side*x+rx*math.copysign(abs(u)**.89,u),y,z+rz*math.copysign(abs(v)**.89,v)))
 for j in range(len(prof)-1):
  for k in range(cols):
   a=j*cols+k;b=j*cols+(k+1)%cols;faces.append((a,b,b+cols,a+cols))
 faces += [tuple(range(cols-1,-1,-1)),tuple(range((len(prof)-1)*cols,len(prof)*cols))]
 group='leg_left'if side>0 else 'leg_right'
 make(group,'tailored full denim leg','pants',verts,faces,0)
 pts=[(side*(x+r*.96),y,z+.019)for y,r,z,x in prof[1:-1]]
 tube(group,'outer denim sewn seam','denim-fold',pts,.010,7,1)

scene['authoring']='Northstar hero body / authored bind-space layers'
(out/'hero-body.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'hero-body.blend').resolve()),compress=True)
print('parts:',len(parts),'vertices:',sum(len(p['positions'])for p in parts),'triangles:',sum(len(p['indices'])//3 for p in parts))
