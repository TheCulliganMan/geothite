"""Reusable authored architecture for Minneapolis medical campus.
Run Blender 4.5 with -- pulse|device <glb> <preview.png> <editable.blend>.
Linked, bevelled component meshes share material-aware primitive data.
"""
import bpy,math,sys,os
from pathlib import Path
from mathutils import Vector

kind,output,preview,blend=sys.argv[sys.argv.index('--')+1:]
assert kind in ('pulse','device')
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
for m in list(bpy.data.materials):bpy.data.materials.remove(m)
scene=bpy.context.scene
model=bpy.data.collections.new(kind.upper()+' | native 16x8');scene.collection.children.link(model)
stage=bpy.data.collections.new('Studio | excluded from model');scene.collection.children.link(stage)
def mat(name,c,metal=0,rough=.5,em=0):
 m=bpy.data.materials.new(name);m.diffuse_color=(*c,1);m.use_nodes=True
 p=m.node_tree.nodes.get('Principled BSDF');p.inputs['Base Color'].default_value=(*c,1)
 p.inputs['Metallic'].default_value=metal;p.inputs['Roughness'].default_value=rough
 if em:p.inputs['Emission Color'].default_value=(*c,1);p.inputs['Emission Strength'].default_value=em
 return m
M={}
for k,c,m,r,e in [
 ('limestone ivory',(.73,.70,.59),0,.71,0),('limestone shadow',(.45,.43,.33),0,.77,0),
 ('plinth basalt',(.14,.18,.20),.05,.65,0),('anodized navy',(.03,.095,.15),.65,.27,0),
 ('brushed stainless',(.48,.55,.56),.87,.26,0),('copper enamel',(.045,.30,.25),.48,.34,0),
 ('copper lighter',(.085,.39,.32),.55,.32,0),('glass blue',(.028,.135,.19),.38,.13,0),
 ('glass bright',(.09,.27,.34),.29,.16,0),('glass dark',(.018,.075,.102),.36,.15,0),
 ('rubber gasket',(.018,.024,.026),0,.84,0),('roof mineral',(.12,.15,.16),.02,.86,0),
 ('perforated louver',(.23,.28,.29),.67,.44,0),('letter enamel',(.88,.91,.86),.05,.37,0),
 ('light warm',(.96,.73,.36),.03,.32,2.6),('light cool',(.70,.87,.89),.05,.26,1.5),
 ('brass accent',(.78,.44,.13),.68,.27,0),('cleanroom steel',(.52,.60,.60),.35,.36,0),
 ('cleanroom porcelain',(.78,.81,.77),.1,.52,0),('safety teal',(.024,.43,.36),.08,.48,0),
 ('industrial siding',(.26,.34,.38),.48,.51,0),('circuit blue',(.04,.22,.36),.48,.26,0),
]:
 M[k]=mat(k,c,m,r,e)
def move(o,c=model):
 for old in list(o.users_collection):old.objects.unlink(o)
 c.objects.link(o)
def finish(o,material,r=0):
 o.data.materials.append(M[material])
 if r:
  b=o.modifiers.new('Machined radius','BEVEL');b.width=r;b.segments=2 if r>.022 else 1
  n=o.modifiers.new('Weighted normals','WEIGHTED_NORMAL');n.keep_sharp=True;n.weight=50
  bpy.context.view_layer.objects.active=o
  for mod in list(o.modifiers):bpy.ops.object.modifier_apply(modifier=mod.name)
 move(o);return o
# Shared mesh primitives: repeated glazing sills, mullions and panels
# use linked Blender data and a single glTF mesh, not hundreds of copies.
CACHE={}
def box(name,x0,x1,y0,y1,z0,z1,material,r=.022):
 p=((x0+x1)/2,(y0+y1)/2,(z0+z1)/2)
 dim=tuple(round(v,5) for v in (x1-x0,y1-y0,z1-z0))
 assert min(dim)>0,(name,dim)
 r=round(min(r,min(dim)*.24),5);key=(dim,material,r)
 if key in CACHE:
  o=bpy.data.objects.new(name,CACHE[key]);o.location=p;model.objects.link(o);return o
 bpy.ops.mesh.primitive_cube_add(size=1,location=p)
 o=bpy.context.object;o.name=name;o.dimensions=dim
 bpy.ops.object.transform_apply(location=False,rotation=False,scale=True);finish(o,material,r);CACHE[key]=o.data
 return o
def cyl(name,r,h,p,material,verts=20,rot=None,rim=.012):
 key=(round(r,5),round(h,5),material,verts,round(rim,5))
 if key in CACHE:
  o=bpy.data.objects.new(name,CACHE[key]);o.location=p;model.objects.link(o)
 else:
  bpy.ops.mesh.primitive_cylinder_add(vertices=verts,radius=r,depth=h,location=p)
  o=bpy.context.object;o.name=name;finish(o,material,rim);CACHE[key]=o.data
 if rot:o.rotation_euler=rot
 return o
def beam(name,a,b,r,material):
 a,b=Vector(a),Vector(b);v=b-a
 o=cyl(name,r,v.length,(a+b)*.5,material,12,rim=0)
 o.rotation_mode='QUATERNION';o.rotation_quaternion=v.to_track_quat('Z','Y');return o
def surface(name,vertices,faces,material):
 data=bpy.data.meshes.new(name);data.from_pydata(vertices,[],faces);data.update()
 o=bpy.data.objects.new(name,data);model.objects.link(o);o.data.materials.append(M[material]);return o
def text(name,label,x,y,z,size,material):
 bpy.ops.object.select_all(action='DESELECT')
 c=bpy.data.curves.new(name,'FONT');c.body=label;c.align_x='CENTER';c.align_y='CENTER'
 c.size=size;c.extrude=.008;c.bevel_depth=.002;c.resolution_u=4
 o=bpy.data.objects.new(name,c);model.objects.link(o);o.location=(x,y,z);o.rotation_euler=(math.pi/2,0,0);c.materials.append(M[material])
 bpy.context.view_layer.objects.active=o;o.select_set(True);bpy.ops.object.convert(target='MESH');o.select_set(False)
def window(a,b,lo,hi,y,idx,transom=True):
 box('Recessed window frame',a,b,y,y+.16,lo,hi,'anodized navy')
 box('Glazing rubber gasket',a+.045,b-.045,y-.025,y+.02,lo+.045,hi-.045,'rubber gasket',.009)
 mid=(a+b)/2;h=lo+(hi-lo)*.69
 for j,(l,r) in enumerate([(a+.066,mid-.033),(mid+.033,b-.066)]):
  if transom:
   box('Insulated pane',l,r,y-.046,y-.016,lo+.065,h-.034,'glass blue' if (idx+j)%3 else 'glass dark',.006)
   box('Reflective transom',l,r,y-.047,y-.016,h+.034,hi-.065,'glass bright',.006)
  else:box('Cleanroom glazing',l,r,y-.047,y-.016,lo+.065,hi-.065,'glass blue' if (idx+j)%3 else 'glass bright',.006)
  box('Satin mullion',mid-.025,mid+.025,y-.077,y+.015,lo+.035,hi-.035,'brushed stainless',.007)
  box('Narrow reflection',l+.075,l+.095,y-.051,y-.046,lo+.12,(h if transom else hi)-.11,'glass bright',0)
 if transom:box('Transom rail',a+.052,b-.052,y-.081,y+.015,h-.026,h+.026,'brushed stainless',.007)
 box('Recessed sill',a-.035,b+.035,y-.13,y+.08,lo-.07,lo-.012,'cleanroom steel',.018)
def paired_door(y=.52,z=.19):
 c=11.
 box('Deep real entrance recess',c-1.02,c+1.02,y,y+.68,z,3.0,'anodized navy',.036)
 for a,b in [(c-.84,c-.045),(c+.045,c+.84)]:
  box('Genuine paired satin access door',a,b,y-.06,y+.11,z+.02,2.51,'anodized navy')
  box('Door leaf glass',a+.056,b-.056,y-.092,y-.052,z+.36,2.30,'glass blue',.01)
  box('Brushed steel kick plate',a+.047,b-.047,y-.103,y-.051,z+.08,z+.34,'brushed stainless',.013)
  box('Door sash top rail',a+.045,b-.045,y-.104,y-.045,2.33,2.45,'brushed stainless',.009)
  x=b-.13 if a<c else a+.13
  for h in [1.08,1.72]:beam('Stainless handle mount',(x,y-.08,h),(x,y-.23,h),.042,'brushed stainless')
  beam('Pull handle',(x,y-.23,1.08),(x,y-.23,1.72),.042,'brushed stainless')
 for x in [c-.94,c+.94]:box('Structural entrance jamb',x-.065,x+.065,y-.10,y+.55,z,3.01,'brushed stainless')
 box('Center door mullion',c-.035,c+.035,y-.09,y+.03,z,2.50,'brushed stainless')
 box('Real transom',c-.84,c+.84,y-.04,y+.10,2.57,2.89,'glass bright')
 box('Door lintel',c-.98,c+.98,y-.11,y+.22,2.90,3.03,'anodized navy')
 box('Thin threshold',c-.94,c+.94,.045,y+.10,.17,.21,'brushed stainless',.013)
def base():
 box('Foundation',.02,15.98,.02,7.98,0,.16,'plinth basalt',.045)
 box('Perimeter plinth',.12,15.88,.20,7.85,.16,.39,'limestone shadow',.024)
def side_windows(height,material='cleanroom porcelain'):
 for side in [False,True]:
  x=15.79 if side else .21;d=1 if side else -1
  box('Continuous side envelope',min(x,x-d*.14),max(x,x-d*.14),.73,7.72,.39,height,material)
  for j in range(3):
   a=1.55+j*1.91;b=a+1.4
   box('Side glass inset',min(x,x+d*.14),max(x,x+d*.14),a,b,.88,height-.83,'anodized navy')
   box('Side glass leaf',min(x+d*.16,x+d*.10),max(x+d*.16,x+d*.10),a+.07,b-.07,.97,height-.95,'glass blue')
   for y in [a+.12,(a+b)*.5,b-.12]:
    box('Side mullion',min(x+d*.185,x+d*.12),max(x+d*.185,x+d*.12),y-.027,y+.027,.95,height-.92,'brushed stainless',.008)
   box('Side sill',min(x+d*.20,x),max(x+d*.20,x),a-.03,b+.03,.81,.91,'cleanroom steel')
def hvac(x,y,w=1.6):
 box('Mechanical skid',x,x+w,y,y+2.26,4.20,4.31,'plinth basalt')
 box('Mechanical cabinet',x+.05,x+w-.05,y+.08,y+2.18,4.30,5.00,'perforated louver',.035)
 for j in range(6):
  z=4.38+j*.085
  box('Intake dark grille',x+.13,x+w-.13,y+.028,y+.088,z,z+.034,'rubber gasket',.009)
 for d in [y+.58,y+1.70]:
  cyl('Fan shroud',.37,.045,(x+w/2,d,5.02),'rubber gasket')
  cyl('Fan hub',.09,.07,(x+w/2,d,5.065),'brushed stainless')
  for k in range(6):
   a=k*math.tau/6
   beam('Radial guard',(x+w/2+.08*math.cos(a),d+.08*math.sin(a),5.065),(x+w/2+.33*math.cos(a),d+.33*math.sin(a),5.065),.015,'brushed stainless')
def sign(label,left,right,y,z,material='anodized navy',size=.46):
 box('Enamel identity backing',left,right,y,y+.17,z-.33,z+.33,material,.035)
 box('Metal sign baseline',left+.03,right-.03,y-.04,y+.01,z-.34,z-.29,'brass accent',.009)
 text('Dimensional site name',label,(left+right)/2,y-.025,z,size,'letter enamel')
def ring(name,cx,cy,r,z,material,width=.035,segments=24):
 for i in range(segments):
  t=math.tau*i/segments;u=math.tau*(i+1)/segments
  beam(name,(cx+r*math.cos(t),cy+r*math.sin(t),z),(cx+r*math.cos(u),cy+r*math.sin(u),z),width,material)

def pulse():
 base()
 # Actual two-level engineering wing with a set-back upper glass lab.
 # The front facade is no longer a low rectangular slab and rooftop tank.
 box('Research wing lower envelope',.22,8.67,1.20,7.72,.39,3.89,'limestone ivory',.03)
 box('Lab east lower envelope',13.08,15.78,1.20,7.72,.39,3.89,'limestone ivory',.03)
 box('Teaching laboratory rear spine',8.67,13.08,4.96,7.72,.39,4.05,'cleanroom porcelain')
 for i in range(6):
  a=.50+i*1.31
  window(a,a+1.19,.64,2.90,.73,i)
  box('Pale engineered stone pier',a+1.19,a+1.31,.78,1.14,.40,3.70,'limestone ivory',.012)
 for i in range(2):
  a=13.19+i*1.18;window(a,a+1.05,.70,2.87,.73,i+10)
 side_windows(3.86,'cleanroom porcelain')
 for a,b in [(.10,8.67),(13.08,15.90)]:
  box('Low wing aluminum fascia',a,b,.53,7.92,3.67,3.87,'brushed stainless',.025)
  box('Low wing teal fascia band',a,b,.52,7.93,3.86,4.02,'copper enamel',.02)
  box('Low roof top',a+.07,b-.07,.64,7.77,4.02,4.14,'roof mineral',.024)
 # Recessed upper laboratory has a full structural glass ribbon and steel
 # sun fins; it reads as a functional lab, not a cabin or painted facade.
 box('Set-back upper engineering laboratory',.62,8.49,2.58,7.60,4.14,6.05,'cleanroom porcelain',.028)
 box('Upper lab window shadow recess',.67,8.44,2.37,2.70,4.28,5.86,'rubber gasket')
 for i in range(6):
  a=.78+i*1.24
  window(a,a+1.14,4.32,5.80,2.31,i+30,False)
  box('Upper lab aluminum fin',a+.06,a+.16,2.18,2.34,4.26,5.91,'brushed stainless',.012)
 for i in range(3):
  box('Upper canopy support',.82+i*2.51,1.02+i*2.51,2.28,2.57,5.81,6.10,'brushed stainless')
 box('Upper glass ribbon hood',.57,8.56,2.14,2.72,5.98,6.14,'anodized navy',.025)
 box('Upper roof pale coping',.46,8.65,2.37,7.77,6.10,6.25,'cleanroom porcelain',.035)
 box('Upper lab roof finish',.62,8.49,2.54,7.61,6.25,6.32,'roof mineral')
 # Medical research atrium is a ground-connected curved three-tier glass
 # drum, not a dark cylinder placed on the roof. South sector opens at the
 # original x=11 native door; all structure fits x0..16/y0..8.
 cx,cy,r=11.,2.63,2.34
 for tier,z0,z1 in [(0,.41,2.63),(1,2.72,4.38),(2,4.48,6.53)]:
  for i in range(24):
   t0=math.tau*i/24;t1=math.tau*(i+1)/24;mid=(t0+t1)/2
   # Exact south recess between the two native entrance jambs.
   if tier==0 and math.sin(mid)<-.89 and abs(r*math.cos(mid))<1.05:continue
   a=Vector((cx+r*math.cos(t0),cy+r*math.sin(t0),z0))
   b=Vector((cx+r*math.cos(t1),cy+r*math.sin(t1),z0))
   d=Vector((cx+r*math.cos(t1),cy+r*math.sin(t1),z1))
   e=Vector((cx+r*math.cos(t0),cy+r*math.sin(t0),z1))
   surface('Ground connected full-height atrium glazing',[a,b,d,e],[(0,1,2,3)],'glass bright' if (i+tier)%4!=0 else 'glass blue')
   beam('Atrium vertical structural mullion',a,e,.042,'brushed stainless')
   if (i+tier)%5==0:
    a1=a.lerp(b,.17);e1=e.lerp(d,.17);beam('Narrow glazing reflection',a1,e1,.012,'glass bright')
 for z0 in [2.68,4.43,6.59]:ring('Continuous aluminum atrium ring',cx,cy,r+.018,z0,'brushed stainless',.058)
 cyl('Circular copper atrium crown',r+.04,.13,(cx,cy,6.66),'copper enamel',32,None,.024)
 cyl('Glazed rotunda roof',r-.065,.10,(cx,cy,6.77),'glass dark',32,None,.022)
 for i in range(12):
  t=math.tau*i/12
  beam('Radial roof structure',(cx,cy,6.83),(cx+r*.95*math.cos(t),cy+r*.95*math.sin(t),6.83),.026,'brushed stainless')
 cyl('Atrium roof central node',.15,.065,(cx,cy,6.86),'brushed stainless')
 paired_door(.53)
 # Clear weather-protected entry canopy, supported by the exact atrium.
 box('Atrium entrance head',9.33,12.67,.44,2.01,2.94,3.10,'cleanroom porcelain')
 points=[(11,1.45,3.18)]
 for j in range(17):
  t=math.pi*j/16;points.append((11+1.94*math.cos(t),1.45-1.32*math.sin(t),3.18))
 surface('Curved glass canopy',[*points],[(0,j+1,j+2) for j in range(16)],'glass bright')
 for j in range(16):
  t=math.pi*j/16;u=math.pi*(j+1)/16
  beam('Curved canopy stainless perimeter',(11+1.94*math.cos(t),1.45-1.32*math.sin(t),3.18),
       (11+1.94*math.cos(u),1.45-1.32*math.sin(u),3.18),.054,'brushed stainless')
 for a in [10.12,11,11.88]:
  cyl('Recessed arrival lighting',.09,.025,(a,.43,2.94),'light cool')
 sign('PULSE LAB',.66,8.40,.51,3.36,size=.61)
 text('Upper research identity','CARDIAC SYSTEMS',4.53,2.17,5.53,.35,'letter enamel')
 # Two-level research roof screened mechanical service and narrow skylight.
 for x in [1.14,3.27,5.40]:
  box('Upper screened plant case',x,x+1.56,5.74,7.30,6.31,6.72,'perforated louver')
  for j in range(4):box('Upper plant intake slat',x+.09,x+1.47,5.72,5.75,6.37+j*.067,6.40+j*.067,'rubber gasket',.004)
 for x in [13.25,14.42]:
  box('East wing glazed monitor',x,x+1.0,3.94,6.9,4.12,4.31,'glass dark')
  for y in [4.67,5.40,6.13]:box('Service skylight mullion',x,x+1.,y-.026,y+.026,4.30,4.34,'brushed stainless',.004)
 # Small geometric ECG on a dedicated blue plaque, readable from the street.
 box('Native Pulse mark plaque',13.12,15.53,.40,.61,2.99,3.52,'anodized navy')
 for a,b in zip([(13.27,3.25),(13.65,3.25),(13.82,3.46),(14.08,3.07),(14.34,3.25)],
                [(13.65,3.25),(13.82,3.46),(14.08,3.07),(14.34,3.25),(15.30,3.25)]):
  beam('Luminous ECG inlay',(a[0],.375,a[1]),(b[0],.375,b[1]),.035,'light cool')

def device():
 base()
 # Genuine lower production hall on west side and a set-back, two-storey
 # glass engineering office at the existing reception point.
 box('Lower cleanroom structural core',.22,9.18,1.24,7.73,.39,4.30,'industrial siding',.025)
 box('Independent reception and test office',9.18,15.78,1.24,7.72,.39,5.75,'cleanroom porcelain',.028)
 box('West facade black recess',.26,9.12,1.04,1.29,.39,4.22,'rubber gasket')
 # Closed calibration/service bay sits on original blocked west cells.
 # Do not add a new accessible warp or loading path.
 box('Recessed calibration roll-up frame',.59,3.83,.70,1.13,.41,3.02,'anodized navy')
 box('Sealed metal roll-up panel',.73,3.69,.66,.75,.52,2.87,'cleanroom steel')
 for i in range(10):
  z=.64+i*.21
  box('Calibration interlocked door slat',.79,3.63,.61,.68,z,z+.045,'perforated louver',.004)
 box('Calibration safety nosing',.73,3.69,.57,.70,.45,.60,'brass accent',.012)
 box('West door identity',.62,3.84,.52,.69,3.06,3.40,'anodized navy')
 text('Closed calibration bay label','CALIBRATION',2.23,.505,3.24,.28,'letter enamel')
 # Long continuous raised view into metrology/assembly, actual metal
 # cassette courses below and a controlled insulated glazing ribbon above.
 for i in range(7):
  a=4.03+i*.71
  box('Production steel lower cassette',a,a+.66,.68,1.08,.42,1.75,'cleanroom steel',.014)
  box('Production cassette join',a+.66,a+.71,.65,.73,.43,1.74,'anodized navy',.004)
 for i in range(3):
  a=4.06+i*1.68;window(a,a+1.51,1.91,3.44,.70,i,False)
 sign('DEVICE WORKS',.39,8.92,.51,3.94,size=.60)
 # Light grey office stone and vivid blue two-level glass curtain wall.
 for a,b in [(9.28,10.04),(12.00,13.11),(13.26,14.41),(14.57,15.65)]:
  window(a,b,.70,3.02,.69,3)
 paired_door(.52)
 box('Steel reception blade canopy',9.42,12.61,.08,1.53,2.98,3.17,'anodized navy',.036)
 box('Reception canopy cool underside',9.47,12.56,.13,1.53,2.91,2.99,'cleanroom porcelain')
 for x in [10.14,11.,11.86]:cyl('Arrival ceiling light',.085,.025,(x,.43,2.91),'light cool')
 box('Office upper story glazing recess',9.32,15.67,.89,1.33,3.37,5.54,'anodized navy',.03)
 for i in range(4):
  a=9.43+i*1.51;window(a,a+1.36,3.48,5.41,.81,i+40)
  box('Office curtain wall external vertical fin',a+.03,a+.12,.63,.82,3.36,5.52,'brushed stainless',.01)
 box('Upper office eave light rail',9.21,15.87,.62,1.31,5.54,5.71,'brushed stainless')
 box('Upper glass office parapet',9.10,15.90,.55,7.91,5.74,5.95,'anodized navy',.03)
 box('Office roof deck',9.34,15.66,.73,7.76,5.95,6.02,'roof mineral')
 for x in [10.0,12.4,14.8]:
  box('Office roof equipment screening',x,x+.69,5.25,7.28,6.02,6.56,'perforated louver')
  for j in range(5):
   box('Screen louver slat',x+.07,x+.62,5.22,5.26,6.06+j*.09,6.10+j*.09,'rubber gasket',.004)
 box('Cleanroom office rail',9.25,15.72,.56,.73,3.14,3.43,'copper enamel')
 text('Cleanroom entry identity','CLEANROOM',11.,.535,3.30,.34,'letter enamel')
 for a,b in [((14.55,3.24),(15.17,3.24)),((15.17,3.24),(15.42,3.42))]:
  beam('Circuit identity relief',(a[0],.52,a[1]),(b[0],.52,b[1]),.028,'light cool')
 # Two production halls admit daylight via northlight roof monitors;
 # the office is a real separate volume, not a third identical sawtooth.
 for i in range(2):
  a=.23+i*4.42;b=a+4.29;h0=4.26;h1=6.48
  vertices=[(a,.78,h0),(b,.78,h1),(b,7.75,h1),(a,7.75,h0),
            (a,.78,h0-.10),(b,.78,h1-.10),(b,7.75,h1-.10),(a,7.75,h0-.10)]
  surface('Closed folded northlight roof',vertices,[(0,1,2,3),(7,6,5,4),(0,4,5,1),(1,5,6,2),(2,6,7,3),(3,7,4,0)],'roof mineral')
  box('Northlight glazing structural back',b-.15,b-.025,.78,7.75,h0,h1,'anodized navy')
  box('Vertical northlight insulated glazing',b-.015,b+.018,.94,7.60,h0+.23,h1-.13,'glass bright')
  for j in range(5):
   y=1.04+j*1.52;box('Northlight aluminum strut',b-.06,b+.06,y-.035,y+.035,h0+.16,h1-.07,'brushed stainless')
  for y in [.79,7.75]:
   surface('Folded northlight steel fascia',[(a,y,h0),(b,y,h0),(b,y,h1)],[(0,1,2)] if y<1 else [(2,1,0)],'copper enamel')
   beam('Folded fascia steel trim',(a,y,h0+.02),(b,y,h1+.02),.055,'brushed stainless')
  for j in range(6):
   x=a+.22+j*.64;top=h0+(h1-h0)*(x-a)/(b-a)
   beam('Continuous roof steel rib',(x,.89,top+.03),(x,7.62,top+.03),.022,'perforated louver')
  for y in [3.05,5.8]:
   x=b-.57;z=h0+(h1-h0)*(x-a)/(b-a)
   cyl('Filtered manufacturing exhaust stack',.11,.43,(x,y,z+.22),'brushed stainless')
   cyl('Rain-protected filtered exhaust cap',.17,.085,(x,y,z+.46),'copper enamel')
 # Fully clad side wall and dielectric upper windows; ventilation on blocked
 # wall surfaces only. This reads as a cleanroom plant in side-camera views.
 side_windows(4.18,'cleanroom steel')
 for i in range(6):
  a=.58+i*1.37
  box('Rear production filter enclosure',a,a+1.17,7.62,7.84,2.0,3.37,'perforated louver')
  for j in range(5):box('Rear clean-air grille',a+.08,a+1.09,7.84,7.91,2.15+j*.2,2.22+j*.2,'rubber gasket',.004)
 for y in [1.9,3.55,5.20]:
  box('East office upper glazed bay',15.77,15.89,y,y+1.23,4.08,5.45,'glass blue',.016)
  for t in [y,y+1.23]:box('Side office stainless window jamb',15.88,15.97,t-.035,t+.035,4.02,5.50,'brushed stainless',.006)
for name in (pulse,device):
 if name.__name__==kind:name()
bpy.ops.object.select_all(action='DESELECT')
for o in model.objects:o.select_set(True)
bpy.context.view_layer.objects.active=next(iter(model.objects))
bpy.ops.export_scene.gltf(filepath=output,use_selection=True,export_format='GLB',export_yup=True,
 export_apply=False,export_materials='EXPORT',export_animations=False)
# Actual authoring preview follows the same camera/stage as Mobility Lab.
ground=mat('Studio backdrop',(.34,.39,.42),0,.9)
bpy.ops.mesh.primitive_plane_add(size=100,location=(8,4,-.02))
o=bpy.context.object;move(o,stage);o.data.materials.append(ground)
def point_at(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add(location=(28,-31,19))
cam=bpy.context.object;move(cam,stage);point_at(cam,(8,3.35,2.95));cam.data.type='ORTHO';cam.data.ortho_scale=22.5;scene.camera=cam
for pos,power,size,col in [((5,-11,17),2500,10,(1,.82,.63)),((20,8,14),1900,11,(.70,.83,1)),((-8,3,11),1400,10,(.88,.96,1))]:
 bpy.ops.object.light_add(type='AREA',location=pos);l=bpy.context.object;move(l,stage)
 l.data.energy=power;l.data.shape='DISK';l.data.size=size;l.data.color=col;point_at(l,(8,4,2))
scene.world.color=(.26,.30,.37);scene.render.engine='BLENDER_EEVEE_NEXT'
scene.render.resolution_x=1152;scene.render.resolution_y=900;scene.render.resolution_percentage=100
scene.view_settings.view_transform='AgX';scene.render.image_settings.file_format='PNG';scene.render.filepath=preview
# Optional deterministic CPU authoring receipt does not contend with native QA.
if os.getenv('NORTHSTAR_CPU_PREVIEW')=='1':
 scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=16;scene.cycles.use_denoising=True
 scene.render.threads_mode='FIXED';scene.render.threads=4;scene.render.resolution_percentage=75
bpy.ops.wm.save_as_mainfile(filepath=blend,compress=True);bpy.ops.render.render(write_still=True)
print("AUTHORED_CAMPUS",kind,len(model.objects),len(CACHE),output,preview,blend)
