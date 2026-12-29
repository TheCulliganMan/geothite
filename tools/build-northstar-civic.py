"""Editable architectural heritage family: depot|foundry|fossil <glb> <preview.png> <blend>. Exact native lot profile."""
import bpy,math,sys
from pathlib import Path
from mathutils import Vector

kind,output,preview,blend=sys.argv[sys.argv.index('--')+1:]
assert kind in ('depot','foundry','fossil')
bpy.context.preferences.filepaths.save_version=0
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
for m in list(bpy.data.materials):bpy.data.materials.remove(m)
scene=bpy.context.scene
model=bpy.data.collections.new(kind.upper()+' | native civic lot');scene.collection.children.link(model)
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
 ('brick terra',(.46,.18,.095),0,.75,0),('brick rose',(.58,.25,.14),0,.78,0),('brick umber',(.34,.13,.085),0,.79,0),
 ('mortar',(.59,.51,.39),0,.9,0),('roof slate',(.12,.20,.22),.1,.62,0),
 ('roof clay',(.34,.105,.052),0,.71,0),('roof copper',(.075,.26,.23),.48,.45,0),
 ('oak warm',(.30,.17,.075),0,.55,0),('woodcream',(.81,.73,.52),0,.62,0),
 ('spruce paint',(.065,.22,.16),0,.58,0),('sandstone',(.65,.48,.29),0,.84,0),
 ('ironwork',(.075,.082,.076),.7,.32,0),('plant leaf',(.11,.29,.09),0,.78,0),
 ('plant second',(.23,.41,.11),0,.74,0),('soil',(.15,.09,.045),0,.92,0),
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
def gable(a,b,front,back,eave,ridge,roof,wall):
 mid=(a+b)/2
 for y,face in [(front,False),(back,True)]:
  v=[(a,y,eave),(b,y,eave),(mid,y,ridge)]
  surface('Gable end',v,[(0,1,2)] if not face else [(2,1,0)],wall)
 for x0,x1,z0,z1 in [(a,mid,eave,ridge),(mid,b,ridge,eave)]:
  v=[(x0,front,z0),(x1,front,z1),(x1,back,z1),(x0,back,z0),(x0,front,z0-.1),(x1,front,z1-.1),(x1,back,z1-.1),(x0,back,z0-.1)]
  surface('Solid pitched roof deck',v,[(0,1,2,3),(7,6,5,4),(0,4,5,1),(1,5,6,2),(2,6,7,3),(3,7,4,0)],roof)
  for j in range(1,8):
   t=j/8;px=x0+(x1-x0)*t;pz=z0+(z1-z0)*t
   beam('Standing seam', (px,front+.05,pz+.035),(px,back-.05,pz+.035),.026,roof)
  for y in [front,back]:beam('Rake fascia',(x0,y,z0),(x1,y,z1),.052,'woodcream')
 beam('Ridge cap',(mid,front,ridge+.045),(mid,back,ridge+.045),.09,roof)
def arch(x,y,z,r,lo):
 box('Deep reading bay masonry',x-r-.05,x+r+.05,y,y+.12,lo,z,'ironwork')
 box('Rectangular glass lower sash',x-r+.09,x+r-.09,y-.04,y+.02,lo+.08,z,'glass blue',.01)
 verts=[(x,y-.04,z)]+[(x+r*math.cos(i*math.pi/18),y-.04,z+r*math.sin(i*math.pi/18)) for i in range(19)]
 surface('Semicircular fanlight glazing',verts,[(0,i+1,i+2) for i in range(18)],'glass bright')
 for i in range(12):
  p=i*math.pi/12+.018;q=(i+1)*math.pi/12-.018
  v=[(x+rad*math.cos(t),yy,z+rad*math.sin(t)) for yy in [y-.145,y+.035] for rad,t in [(r,p),(r+.22,p),(r+.22,q),(r,q)]]
  surface('Voussoir dressed arch stone',v,[(0,1,2,3),(7,6,5,4),(0,4,5,1),(1,5,6,2),(2,6,7,3),(3,7,4,0)],'sandstone')
 for u in [x-r-.07,x+r+.07]:box('Stone arch jamb',u-.11,u+.11,y-.12,y+.08,lo,z+.05,'sandstone')
 for i in range(1,4):
  t=i*math.pi/4;beam('Fanlight radial lead',(x,y-.07,z),(x+r*math.cos(t),y-.07,z+r*math.sin(t)),.025,'ironwork')
 box('Arch sash mullion',x-.039,x+.039,y-.09,y+.015,lo,z,'ironwork')
 box('Sandstone sill',x-r-.18,x+r+.18,y-.21,y+.09,lo-.105,lo,'sandstone')
def foot(W,D):
 box('Solid dressed foundation',.025,W-.025,.025,D-.025,0,.20,'sandstone',.04)
def paired_entry(c,y=.55,hi=2.62):
 box('Deep genuine entrance portal',c-1.06,c+1.06,y,y+.25,.20,hi+.32,'oak warm')
 for a,b in [(c-.92,c-.045),(c+.045,c+.92)]:
  box('Stained timber paired leaf',a,b,y-.055,y+.06,.22,hi,'spruce paint')
  box('Insulated safety glass door',a+.075,b-.075,y-.086,y-.04,.61,hi-.14,'glass blue')
  box('Deep kick board',a+.065,b-.065,y-.095,y-.035,.31,.56,'oak warm')
  for z in [1.15,1.82]:box('Divided light crossrail',a+.075,b-.075,y-.12,y-.054,z-.025,z+.025,'woodcream')
  d=b-.14 if a<c else a+.14
  beam('Bronze vertical pull handle',(d,y-.18,1.06),(d,y-.18,1.52),.037,'brass accent')
 box('Center portal mullion',c-.035,c+.035,y-.10,y+.02,.22,hi,'woodcream')
 for x in [c-1.03,c+1.03]:box('Carved stone door jamb',x-.10,x+.10,y-.12,y+.34,.22,hi+.12,'sandstone')
 box('Carved stone portal lintel',c-1.13,c+1.13,y-.14,y+.3,hi+.12,hi+.32,'sandstone')
 box('Native portal threshold',c-1.02,c+1.02,.04,y+.07,.20,.28,'sandstone')
def sign(label,c,y,z,w,size=.48):
 box('Deep enamel sign plaque',c-w/2,c+w/2,y-.04,y+.14,z-.35,z+.35,'anodized navy',.028)
 for a in [-.35,.31]:box('Brass plaque rule',c-w/2,c+w/2,y-.06,y+.03,z+a,z+a+.045,'brass accent',.007)
 text('Raised fine architectural lettering',label,c,y-.071,z,size,'letter enamel')
def wall_bond(a,b,y,lo,hi,brick=.64):
 box('Deep mortar backing',a,b,y,y+.14,lo,hi,'mortar',0)
 for row in range(int((hi-lo)/.28)):
  z=lo+row*.28
  for j in range(-1,int((b-a)/brick)+1):
   x=max(a,a+j*brick+(row%2)*brick/2);r=min(b,a+(j+1)*brick+(row%2)*brick/2-.023)
   if r-x>.04:box('Individually struck masonry course',x,r,y-.017,y+.04,z+.014,z+.264,['brick terra','brick rose','brick umber'][(row*3+j)%3],.01 if (row+j)%5==0 else 0)
def clock(c,y,z,r):
 cyl('Round brass clock rim',r,.14,(c,y,z),'brass accent',48,(math.pi/2,0,0))
 cyl('Ivory enamel clock face',r*.87,.17,(c,y-.027,z),'letter enamel',48,(math.pi/2,0,0))
 for i in range(12):
  a=i*math.tau/12
  beam('Carved clock hour mark',(c+math.sin(a)*r*.70,y-.12,z+math.cos(a)*r*.70),(c+math.sin(a)*r*.84,y-.12,z+math.cos(a)*r*.84),.027,'ironwork')
 beam('Clock hour hand',(c,y-.13,z),(c+.27*r,y-.13,z+.36*r),.038,'ironwork')
 beam('Clock minute hand',(c,y-.14,z),(c-.42*r,y-.14,z+.42*r),.028,'ironwork')
 cyl('Clock cap',.07,.035,(c,y-.16,z),'brass accent',16,(math.pi/2,0,0))
def stone_pier(x,y,lo,hi,r=.23):
 box('Pilaster plinth',x-r*1.55,x+r*1.55,y-.16,y+.66,lo,lo+.24,'sandstone',.025)
 box('Limestone square pier core',x-r,x+r,y,y+.47,lo+.23,hi-.26,'limestone ivory',.017)
 for i in [-1,0,1]:box('Pilaster fluted relief',x+i*r*.55-.03,x+i*r*.55+.03,y-.038,y+.035,lo+.32,hi-.36,'limestone shadow',.009)
 box('Stone capital torus',x-r*1.4,x+r*1.4,y-.11,y+.62,hi-.27,hi-.12,'sandstone')
 box('Molded abacus',x-r*1.6,x+r*1.6,y-.15,y+.69,hi-.13,hi,'limestone ivory')
def depot():
 W,D,H=28,12,10.4;c=13
 foot(W,D)
 box('Central railway concourse body',.38,27.62,1.82,11.72,.20,7.42,'limestone ivory',.045)
 for x in [.65,5.0,22.75,27.35]:
  box('Stone outer risalit',x-.37,x+.37,.64,2.09,.22,7.48,'limestone shadow')
 # Tiered civic base, upper panes and tall pilasters follow source
 # Union Depot's giant order rather than repeating little houses.
 for a,b in [(0.42,4.62),(5.22,11.68),(14.32,22.45),(23.05,27.58)]:
  for z in [.42,.72,3.04]:
   box('Continuous dressed stringcourse',a,b,.88,2.0,z,z+.14,'sandstone')
  n=max(1,round((b-a)/2.1))
  for j in range(n):
   x=a+(j+.5)*(b-a)/n
   arch(x,.94,1.92,.68,.62)
   window(x-.70,x+.70,3.28,6.77,1.08,j)
   stone_pier(x-.86,.50,2.87,7.36,.18)
 # Source-centered off-center threshold x13; real grand entry
 paired_entry(c,.55,2.75)
 box('Deep glazed central arrival bay',c-1.35,c+1.35,.91,1.6,3.07,7.19,'anodized navy')
 for j in range(3):
  z=3.22+j*1.22
  window(c-1.20,c+1.20,z,z+1.15,.69,j,False)
 for x in [c-1.60,c+1.60]:stone_pier(x,.38,.22,7.41,.29)
 box('Wide cantilever arrivals hood',c-1.45,c+1.45,.14,1.24,3.02,3.22,'roof copper')
 sign('UNION DEPOT',c,.19,3.57,5.28,.67)
 # Monumental dentil cornice and central gabled pediment
 box('Stone entablature',.23,27.77,.38,11.84,7.37,7.68,'sandstone')
 box('Dark under-cornice shadow',.17,27.83,.23,11.89,7.68,7.81,'anodized navy')
 box('Wide limestone coping',.12,27.88,.17,11.94,7.80,8.02,'limestone ivory')
 for x in [.6+i*.88 for i in range(31)]:
  box('Individual stone cornice dentil',x-.13,x+.13,.19,.50,7.46,7.65,'limestone ivory')
 gable(5.03,22.97,.21,2.18,8.04,10.02,'roof copper','sandstone')
 clock(c,.25,9.05,.83)
 # Original raised glazing strip across station roof, accessible atrium
 box('Continuous roof deck',.42,27.58,1.0,11.70,8.02,8.17,'roof mineral')
 for a,b in [(.64,4.81),(5.10,22.87),(23.19,27.36)]:
  box('Roof skylight curb',a,b,2.20,10.98,8.16,8.35,'anodized navy')
  box('Roof clerestory glazing',a+.12,b-.12,2.32,10.86,8.34,8.50,'glass blue')
  for i in range(int((b-a)/.66)):
   x=a+.18+i*.66
   box('Real rooftop sash mullions',x,x+.054,2.27,10.89,8.48,8.56,'brushed stainless',.008)
  for y in [4.42,6.55,8.68]:box('Real crossbar',a+.08,b-.08,y,y+.055,8.48,8.56,'brushed stainless',.008)
 for x in [1.35,26.65]:
  box('Railway end pavilion',x-.95,x+.95,2.02,5.69,8.16,9.02,'limestone ivory')
  gable(x-1.04,x+1.04,1.92,5.79,9.04,9.8,'roof copper','sandstone')
  for y in [2.36,4.38]:box('End tower window',x-.55,x+.55,y,y+.06,8.33,8.86,'glass blue')
 # Side vertical bays are architecture too, not a blank box.
 for x in [.32,27.68]:
  d=-1 if x<1 else 1
  for y in [3.1,5.48,7.86,10.24]:
   box('Deep side glazing trim',min(x,x+d*.10),max(x,x+d*.10),y,y+1.19,.91,6.80,'anodized navy')
   for lo,hi in [(1.03,2.78),(3.34,6.66)]:
    box('Tall side real window',min(x+d*.10,x+d*.14),max(x+d*.10,x+d*.14),y+.08,y+1.11,lo,hi,'glass blue')
   box('Side stone sill',min(x,x+d*.20),max(x,x+d*.20),y-.06,y+1.25,.80,.91,'sandstone')
 return W,D,H
def foundry():
 W,D,H=20,16,12.4;c=9
 foot(W,D)
 box('Brick industrial museum bearing core',.26,19.74,1.19,15.73,.20,9.61,'brick terra')
 wall_bond(.30,19.70,1.10,.25,9.54,.73)
 # Genuine early mill floor arcades and three rows in original drawing
 for z in [2.74,5.48,8.17]:
  box('Heavy sandstone horizontal storey beam',.19,19.81,.79,1.33,z,z+.15,'sandstone')
 for x in [1.44,3.99,6.56,11.64,14.18,16.72,18.51]:
  for z in [.74,3.41,6.14]:
   arch(x,.92,z+1.15,.56,z)
 paired_entry(c,.55,2.66)
 for x in [c-1.37,c+1.37]:stone_pier(x,.66,.23,8.11,.19)
 box('Recessed central tall factory gallery',c-1.09,c+1.09,.94,1.31,3.06,8.08,'ironwork')
 window(c-.95,c+.95,3.17,7.98,.74,1)
 sign('FOUNDRY MUSEUM',c,.22,3.05,5.23,.39)
 # Monumental physical gear above the native central atrium
 box('Deep industrial gear housing',c-2.12,c+2.12,.59,1.2,8.31,10.63,'oak warm')
 cyl('Antique foundry gear hub back',1.78,.25,(c,.43,9.47),'ironwork',48,(math.pi/2,0,0))
 cyl('Brass raised gear hub',1.53,.29,(c,.25,9.47),'brass accent',48,(math.pi/2,0,0))
 cyl('Deep contrasting inner gear',1.20,.31,(c,.28,9.47),'anodized navy',48,(math.pi/2,0,0))
 for j in range(14):
  a=j*math.tau/14;x=c+math.sin(a)*1.62;z=9.47+math.cos(a)*1.62
  o=box('Physical interlocking tooth',x-.16,x+.16,.13,.55,z-.20,z+.20,'brass accent',.022)
  o.rotation_euler.y=a
 for k in range(8):
  a=k*math.tau/8
  beam('Gear spoke',(c,.12,9.47),(c+math.sin(a)*1.14,.12,9.47+math.cos(a)*1.14),.09,'brass accent')
 cyl('Bronze axle center',.27,.35,(c,.23,9.47),'brass accent',28,(math.pi/2,0,0))
 # Real sawtooth steel roof bays behind cream stone cornice
 box('Parapet roof cap',.13,19.87,.56,15.91,9.57,9.85,'sandstone')
 for i in range(4):
  a=.36+i*4.82;b=a+4.68;lo=9.85;hi=11.21
  v=[(a,1.12,lo),(b,1.12,hi),(b,15.72,hi),(a,15.72,lo),(a,1.12,lo-.09),(b,1.12,hi-.09),(b,15.72,hi-.09),(a,15.72,lo-.09)]
  surface('Closed folded standing seam industrial roof',v,[(0,1,2,3),(7,6,5,4),(0,4,5,1),(1,5,6,2),(2,6,7,3),(3,7,4,0)],'roof copper')
  box('Factory north light frame',b-.115,b-.028,1.16,15.68,lo,hi,'anodized navy')
  box('Large factory north light glazing',b-.02,b+.026,1.27,15.56,lo+.13,hi-.15,'glass bright')
  for j in range(9):
   y=1.55+j*1.55
   box('North light metal rafters',b-.07,b+.06,y-.033,y+.033,lo+.10,hi-.05,'brushed stainless')
  for y in [1.13,15.70]:
   surface('Sawtooth triangular end masonry',[(a,y,lo),(b,y,lo),(b,y,hi)],[(0,1,2)] if y<2 else [(2,1,0)],'brick rose')
 for x in [1.65,18.37]:
  box('Old brick foundry chimney',x-.53,x+.53,4.00,5.24,9.8,12.1,'brick terra')
  box('Stone chimney flared crown',x-.62,x+.62,3.91,5.33,12.08,12.26,'sandstone')
 for x in [.24,19.76]:
  d=-1 if x<1 else 1
  for j in range(5):
   y=1.99+j*2.65
   box('Industrial side timber sash',min(x,x+d*.07),max(x,x+d*.07),y,y+1.60,.72,8.48,'ironwork')
   for z in [.88,3.54,6.24]:
    box('Three-storey side glazing',min(x+d*.07,x+d*.12),max(x+d*.07,x+d*.12),y+.09,y+1.51,z,z+1.91,'glass blue')
 return W,D,H
def fossil():
 W,D,H=8,8,7.15;c=3
 foot(W,D)
 box('Small regional science masonry',.23,7.77,.94,7.73,.20,3.75,'limestone ivory')
 for j in range(10):
  z=.37+j*.31
  box('Dressed limestone cut masonry courses',.25,7.75,.87,1.03,z,z+.28,'sandstone',.013)
 box('Copper base of rooftop gallery',.17,7.83,.65,7.88,3.68,3.92,'roof copper')
 # Compact distinctive stepped pale laboratory with rooftop gallery
 box('Raised archaeology gallery',.54,7.46,1.42,5.87,3.92,5.25,'limestone ivory')
 for x in [1.0,7.0]:stone_pier(x,.77,3.93,5.27,.18)
 for x in [1.0,6.75]:window(x-.40,x+.4,4.05,5.11,.59,1,False)
 box('Rooftop gallery masonry coping',.43,7.57,1.23,6.04,5.22,5.45,'sandstone')
 box('Copper pressed gallery roof',.36,7.64,1.13,6.14,5.42,5.62,'roof copper')
 for j in range(10):
  x=.52+j*.76
  beam('Continuous copper standing seam',(x,1.22,5.635),(x,6.05,5.635),.028,'copper lighter')
 box('Shallow gallery roof exhaust base',5.06,6.49,3.65,4.59,5.62,5.76,'anodized navy')
 box('Recessed copper vent enclosure',5.14,6.41,3.73,4.51,5.76,6.0,'roof copper')
 for j in range(4):box('Louver vent rib',5.22,6.33,3.67,3.74,5.78+j*.048,5.81+j*.048,'brushed stainless',.004)
 paired_entry(c,.56,2.48)
 arch(1.05,.72,1.91,.60,.62)
 arch(6.08,.72,2.01,1.12,.62)
 box('Upper facade compact limestone trim',.17,7.83,.63,1.17,3.27,3.51,'limestone ivory')
 sign('FOSSIL LAB',4.0,.27,3.49,3.7,.44)
 # The Lens and Spire choices flank the centre line over the main door.
 box('Recessed fossil medallion mount',2.06,5.94,.56,1.05,4.17,5.95,'anodized navy')
 cyl('Brass bezelled gallery disc',1.308,.16,(4,.49,5.02),'brass accent',48,(math.pi/2,0,0))
 cyl('Marine ceramic ground',1.212,.066,(4,.385,5.02),'glass dark',48,(math.pi/2,0,0))
 def cameo(name,points,y,metal):
  n=len(points)
  coords=[(4+x,t,5.02+z) for t in (y,y+.05) for x,z in points]
  faces=[list(range(n)),list(reversed(range(n,2*n)))]
  faces.extend((i,i+n,(i+1)%n+n,(i+1)%n) for i in range(n))
  surface(name,coords,faces,metal)
 cameo('Trilume visor',[(-1.08,-.16),(-.872,-.413),(-.327,-.447),(-.036,-.169),
        (-.26,.191),(-.571,.365),(-.952,.245)],.317,'copper lighter')
 cameo('Trilume outer lobe',[(-1.095,-.089),(-.772,-.012),(-.301,.325),(-.686,.364),
        (-.949,.193)],.274,'sandstone')
 cameo('Trilume ridged shell',[(-.819,-.172),(-.19,.387),(-.292,.454),(-.493,.448),
        (-.737,.217),(-.889,-.028)],.219,'woodcream')
 cameo('Trilume inner lobe',[(-.689,-.107),(-.143,.049),(-.059,-.025),(-.1,.197),
        (-.196,.314),(-.416,.171)],.28,'sandstone')
 for i in range(3):
  beam('Trilume front plates',(3.334+i*.231,.275,4.646),(3.252+i*.237,.275,4.468),.056,'brass accent')
 for x in (3.082,3.699):
  beam('Trilume lens',(x,.251,4.816),(x+.053,.251,4.924),.061,'light cool')
 cameo('Siphlet mantle',[(.112,.022),(.162,-.259),(.463,-.396),(.802,-.37),(.845,-.065),
        (.318,.161)],.318,'glass bright')
 cameo('Siphlet hood',[(.043,.039),(.382,.109),(.926,-.236),(.948,.117),(.696,.451),
        (.427,.545),(.216,.296)],.274,'sandstone')
 cameo('Siphlet upper chamber',[(.456,.563),(.725,.469),(.859,.336),(.968,.557),
        (.881,.763),(.711,.787)],.31,'woodcream')
 beam('Spire seam',(4.362,.222,5.217),(4.826,.222,5.043),.026,'woodcream')
 for x in (4.256,4.507):
  beam('Siphlet eyes',(x,.242,4.94-(x-4.263)*.493),(x,.242,4.861-(x-4.263)*.493),.044,'light cool')
 for i in range(3):
  x=4.311+i*.17
  beam('Siphlet fins',(x,.239,4.74),(x-.145+i*.144,.25,4.361+i*.04),.072,'woodcream')
 for i in range(5):
  x=3.552+i*.224
  beam('Collection mark',(x,.287,4.211),(x,.287,4.127),.038,'brass accent')
 # Two roof observation skylights and little copper roof edging
 box('Rear observation bay',1.16,6.84,6.16,7.52,3.97,4.24,'roof copper')
 box('Glazed geological roof monitoring skylight',1.26,6.74,6.24,7.44,4.24,4.34,'glass bright')
 for x in [2.1,3.4,4.7,6.0]:box('Skylight metallic ribs',x-.03,x+.03,6.20,7.47,4.34,4.39,'brushed stainless')
 for x in [.23,7.77]:
  d=-1 if x<1 else 1
  def side(name,a,b,y0,y1,z0,z1,material,r=.012):
   lo,hi=sorted([x+d*a,x+d*b])
   box(name,lo,hi,y0,y1,z0,z1,material,r)
  side('Wraparound stone plinth',-.045,.086,1,7.6,.24,.47,'limestone shadow')
  side('Cast brass drip lip',-.027,.092,1,7.6,.47,.517,'brass accent')
  for j in range(9):
   z=.63+.329*j
   for y0,y1 in [(1.06,1.902),(3.619,4.692),(6.36,7.642)]:
    side('Dressed quoins',-.03,.059 if j%2 else .041,y0,y1,z,z+.299,'sandstone',.009)
  for y in [2.09,4.81]:
   side('Window reveal',-.045,.092,y-.091,y+1.441,.86,2.898,'limestone shadow')
   side('Sash',.065,.147,y,y+1.35,.94,2.81,'anodized navy')
   for i in range(2):
    ye=y+.077+i*.631
    side('Deep blue glazing',.146,.16,ye,ye+.562,1.02,2.298,'glass blue',.002)
    side('Reflected sky',.146,.16,ye,ye+.562,2.371,2.74,'glass bright',.002)
   side('Window stile',.15,.182,y+.635,y+.707,1,2.768,'copper lighter')
   side('Window rail',.15,.185,y,y+1.35,2.297,2.371,'copper lighter')
   for z in [.829,2.851]:
    side('Cut window lintel',-.044,.202,y-.187,y+1.537,z,z+.141,'limestone ivory')
    side('Weathering copper',.007,.216,y-.192,y+1.542,z+.126,z+.178,'roof copper')
   for j in range(7):
    side('Sunshade blade',.125,.196,y-.019,y+1.376,2.58+.035*j,2.603+.035*j,'brushed stainless',.004)
  # Upper gallery glazing faces east and west, below the roof fascia.
  for j in range(4):
   y=1.849+j*.937
   side('Clerestory surround',-.361,-.222,y,y+.843,4.173,5.092,'copper enamel')
   side('Clerestory glass',-.226,-.212,y+.067,y+.776,4.24,5.025,'glass blue',.005)
   side('Clerestory vent',-.216,-.201,y+.067,y+.776,4.843,5.025,'glass bright',.003)
  side('Gallery sill',-.389,-.171,1.72,5.627,4.111,4.206,'sandstone')
  for y in (1.777,6.682):
   beam('Rain leader',(x+d*.096,y,.512),(x+d*.096,y,3.683),.061,'copper enamel')
   for z in (.644,2.022,3.456):
    beam('Pipe clamp',(x+d*.096,y,z),(x+d*.096,y,z+.071),.077,'brass accent')
 return W,D,H
W,D,H={'depot':depot,'foundry':foundry,'fossil':fossil}[kind]()
bpy.ops.object.select_all(action='DESELECT')
for o in model.objects:o.select_set(True)
bpy.context.view_layer.objects.active=next(iter(model.objects))
bpy.ops.export_scene.gltf(filepath=output,use_selection=True,export_format='GLB',export_yup=True,
 export_apply=False,export_materials='EXPORT',export_animations=False)
# Actual authoring preview follows the same camera/stage as Mobility Lab.
ground=mat('Studio backdrop',(.34,.39,.42),0,.9)
bpy.ops.mesh.primitive_plane_add(size=100,location=(W/2,D/2,-.02))
o=bpy.context.object;move(o,stage);o.data.materials.append(ground)
def point_at(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add(location=(W*.5+W*.72,-W*1.36,W*.7+6))
cam=bpy.context.object;move(cam,stage);point_at(cam,(W/2,D*.43,H*.46));cam.data.type='ORTHO';cam.data.ortho_scale=W*1.38+2.4;scene.camera=cam
for pos,power,size,col in [((W*.35,-W*.65,W*.7+6),W*260, max(7,W*.45),(1,.82,.63)),((W*1.25,D+4,W*.7+4),W*210,max(8,W*.5),(.70,.83,1)),((-W*.6,D*.5,W*.6+3),W*170,max(8,W*.45),(.88,.96,1))]:
 bpy.ops.object.light_add(type='AREA',location=pos);l=bpy.context.object;move(l,stage)
 l.data.energy=power;l.data.shape='DISK';l.data.size=size;l.data.color=col;point_at(l,(W/2,D/2,H*.35))
scene.world.color=(.26,.30,.37);scene.render.engine='BLENDER_EEVEE_NEXT'
scene.render.resolution_x=1152;scene.render.resolution_y=900;scene.render.resolution_percentage=100
scene.view_settings.view_transform='AgX';scene.render.image_settings.file_format='PNG';scene.render.filepath=preview
bpy.ops.wm.save_as_mainfile(filepath=blend,compress=True);bpy.ops.render.render(write_still=True)
print("AUTHORED_CIVIC",kind,len(model.objects),len(CACHE),output,preview,blend)
