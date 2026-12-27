"""Northstar named cast original adaptive textile cages."""
import bpy,bmesh,math,json,sys
from pathlib import Path
from mathutils import Vector
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene
coll=bpy.data.collections.new('Northstar named cast / fitted original uniforms');scene.collection.children.link(coll)
parts=[]
roles={'coat':(.035,.25,.40,1),'lining':(.89,.86,.72,1),'seam':(.11,.38,.52,1),
'edge':(.024,.12,.20,1),'paper':(.90,.86,.73,1),'paper-fold':(.67,.64,.52,1),'clinic-pin':(.80,.60,.20,1),'clinic-pin-face':(1,.84,.36,1),'metal':(.8,.65,.37,1),'belt':(.07,.065,.045,1),'buckle':(.96,.92,.82,1),'pants':(.085,.13,.24,1),'denim-fold':(.045,.075,.15,1)}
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
# Closed sewn shaped fabric. Each panel follows the curved native
# Bodice reference and remains weighted through the skin at runtime.
def panel(group,name,role,rows,side,raise_by=.018,thick=.019,sub=1):
 verts=[];faces=[];nx=10;ny=len(rows)-1
 for outer in [True,False]:
  for y,lo,hi in rows:
   for i in range(nx+1):
    t=i/nx;x=side*(lo+(hi-lo)*t)
    relief=raise_by+(.005+.012*math.sin(math.pi*t)) if outer else raise_by-thick
    verts.append((x,y,front(x,y,relief)))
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
 make(group,name,role,verts,faces,sub)
def button(group,x,y,role,r=.025):
 # Tiny rounded metal disk with actual recessed central face.
 verts=[];faces=[];cols=18
 for z,rad in [(.025,.45),(.036,1),(.056,1),(.066,.77),(.062,.43)]:
  for i in range(cols):
   a=i*math.tau/cols;xx=x+rad*r*math.cos(a);yy=y+rad*r*math.sin(a);verts.append((xx,yy,front(xx,yy,z)))
 for j in range(4):
  for i in range(cols):
   a=j*cols+i;b=j*cols+(i+1)%cols;faces.append((a,b,b+cols,a+cols))
 faces += [tuple(range(cols-1,-1,-1)),tuple(range(4*cols,5*cols))]
 make(group,'cast metal button',role,verts,faces,0)

# Reed: worn red flannel overshirt, open white undershirt and two real
# separate breast pockets; folded collar points and stitched placket.
panel('reed','cotton white tee','lining',[(1.35,-.19,.19),(1.52,-.20,.20),(1.83,-.18,.18),(2.10,-.15,.15),(2.37,-.11,.11),(2.47,-.14,.14)],1,.014,.015)
for side in [-1,1]:
 panel('reed','open flannel front','coat',[(1.34,.185,.37),(1.47,.192,.36),(1.65,.177,.32),(1.87,.157,.365),(2.13,.137,.42),(2.34,.12,.36),(2.45,.151,.26)],side,.025,.025)
 panel('reed','flannel rolled collar','coat',[(2.21,.145,.18),(2.31,.126,.275),(2.40,.12,.31),(2.49,.15,.21)],side,.055,.021)
 panel('reed','sewn breast pocket','coat',[(1.94,.205,.32),(2.001,.19,.34),(2.11,.19,.34),(2.15,.20,.33)],side,.064,.023)
 panel('reed','pocket flap','seam',[(2.11,.19,.34),(2.15,.19,.34),(2.18,.205,.325)],side,.085,.015)
 pts=[(side*x,y,front(side*x,y,.046)) for y,x in [(1.35,.185),(1.65,.177),(1.87,.157),(2.13,.137),(2.34,.12)]]
 tube('reed','open shirt piping','edge',pts,.012,7,0)
 button('reed',side*.259,2.13,'metal',.012)
# Paper is tucked inside the left sewn pocket, below its raised flap; only
# the folded top edge protrudes above the lip. It shares the same torso fit.
panel('reed','pocket folded chart','paper',[(2.145,.213,.307),(2.188,.208,.311),(2.232,.209,.311),(2.246,.221,.299)],-1,.061,.012,0)
pts=[(-.261,y,front(-.261,y,.080)) for y in (2.186,2.207,2.232)]
tube('reed','chart fold crease','paper-fold',pts,.0035,6,0)


# Voss: directly shaped double-breasted winter peacoat, high structured
# collar, prominent layered lapels, four brass buttons and dark belt.
for side in [-1,1]:
 panel('voss','tailored winter coat front','coat',[(1.32,.004,.37),(1.48,.001,.375),(1.72,.006,.335),(1.98,.012,.38),(2.22,.035,.42),(2.42,.10,.31)],side,.024,.031)
 panel('voss','folded heavy lapel','edge',[(1.83,.032,.065),(1.97,.058,.17),(2.17,.10,.30),(2.36,.085,.35),(2.45,.16,.30)],side,.064,.027)
 panel('voss','welt seam','seam',[(1.45,.225,.337),(1.49,.215,.34),(1.53,.215,.337)],side,.055,.014)
 for yy in (1.74,1.96):button('voss',side*.135,yy,'metal',.044)
ring_mesh('voss','raised stand collar','coat',[(2.40,.268,.218,-.028,0),(2.47,.257,.209,-.028,0),(2.55,.235,.194,-.022,0),(2.58,.23,.185,-.020,0)],28,.86,1)
ring_mesh('voss','dark leather waist belt','belt',[(1.46,.37,.295,.024,0),(1.49,.383,.307,.024,0),(1.55,.365,.309,.024,0),(1.58,.35,.298,.021,0)],28,.86,1)
panel('voss','rectangular pale belt buckle','buckle',[(1.485,-.053,.053),(1.49,-.058,.058),(1.55,-.058,.058),(1.555,-.053,.053)],1,.045,.022,0)

# Ivy: tapered scarlet clinic blouse, broad pointed white collar and
# pressed waist. The portrait-specific clasp is sewn to the collar, not a necklace.
for side in [-1,1]:
 panel('ivy','fitted scarlet blouse front','coat',[(1.565,.01,.307),(1.62,.008,.31),(1.67,.004,.30),(1.89,.015,.36),(2.18,.018,.40),(2.39,.09,.315),(2.47,.13,.22)],side,.022,.020)
 panel('ivy','pointed white clinic collar','lining',[(2.155,.133,.148),(2.21,.096,.195),(2.29,.044,.245),(2.37,.032,.273),(2.44,.095,.264),(2.50,.130,.192)],side,.050,.024)
 pts=[(side*.018,y,front(side*.018,y,.032)) for y in [1.58,1.70,1.88,2.13,2.29]]
 tube('ivy','central sewn placket','edge',pts,.008,7,0)
for yy in (1.84,2.03):button('ivy',0,yy,'metal',.012)
# A small straight-edged gold clasp joins the two collar points. Keep it
# almost flush with the garment, with a narrow darker setting and flat face.
panel('ivy','gold clinic clasp setting','clinic-pin',[(2.223,-.043,.043),(2.232,-.052,.052),(2.300,-.052,.052),(2.309,-.043,.043)],1,.055,.014,0)
panel('ivy','gold clinic clasp face','clinic-pin-face',[(2.239,-.036,.036),(2.294,-.036,.036)],1,.072,.008,0)
ring_mesh('ivy','fitted waist band','pants',[(1.508,.399,.346,.025,0),(1.53,.402,.346,.025,0),(1.60,.394,.343,.021,0),(1.64,.370,.332,.019,0)],28,.86,1)
scene['source']='Native adaptive authored tailoring for actual named Northstar characters'
(out/'major-tailoring.json').write_text(json.dumps(dict(schema=1,parts=parts),separators=(',',':'))+'\n',encoding='utf8')
bpy.ops.wm.save_as_mainfile(filepath=str((out/'major-tailoring.blend').resolve()),compress=True)
print('parts',len(parts),'vertices',sum(len(p['positions'])for p in parts))