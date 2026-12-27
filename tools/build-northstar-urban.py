"""Editable architectural heritage family: millstone|capitol <glb> <preview.png> <blend>. Exact native lot profile."""
import bpy,math,sys
from pathlib import Path
from mathutils import Vector

kind,output,preview,blend=sys.argv[sys.argv.index('--')+1:]
assert kind in ('millstone','capitol')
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
def curved_shell(name,center,sections,material,segments=48):
 # Turned volumetric ring courses preserve authored profile slope and smooth normals.
 cx,cy=center;verts=[]
 for h,r in sections:
  for k in range(segments):
   a=k*math.tau/segments;verts.append((cx+r*math.cos(a),cy+r*math.sin(a),h))
 f=[]
 for i in range(len(sections)-1):
  for j in range(segments):
   k=(j+1)%segments;f.append((i*segments+j,i*segments+k,(i+1)*segments+k,(i+1)*segments+j))
 f += [tuple(reversed(range(segments))),tuple((len(sections)-1)*segments+j for j in range(segments))]
 o=surface(name,verts,f,material)
 for p in o.data.polygons:p.use_smooth=len(p.vertices)==4
 return o
def millstone():
 W,D,H=20,16,12.4;c=9
 foot(W,D)
 # A distinctive original Minneapolis exchange building: tall
 # Art Deco central tower and actual flanking grain silo volumes.
 box('Trading exchange load-bearing brick body',.25,19.75,3.28,15.73,.20,9.82,'brick terra')
 wall_bond(.29,19.71,3.18,.25,9.70,.88)
 # Grand street lower arcade on original source entry course.
 box('Stone front retail gallery foundation',.23,19.77,.98,3.61,.20,3.28,'sandstone')
 for x in [1.49,4.1,6.22,11.77,14.38,16.66,18.43]:
  arch(x,.74,1.74,.72,.52)
 paired_entry(c,.56,2.49)
 # Front portico and polished bronze architrave separate grain from road.
 for x in [c-1.45,c+1.45]:stone_pier(x,.29,.20,2.91,.17)
 box('Sculpted arrivals canopy',c-1.64,c+1.64,.18,1.37,2.69,2.88,'roof copper')
 sign('MILLSTONE EXCHANGE',c,.17,3.04,6.22,.53)
 box('Continuous lower-storey bronze sill',.16,19.84,.67,3.67,3.16,3.35,'brass accent')
 # Actual cylindrical grain silos sit on blocked land, not the approach.
 for x,ry,top,r in [(2.27,2.73,6.71,1.51),(5.37,2.88,8.02,1.32),(12.91,2.89,8.02,1.32),(16.08,2.73,6.71,1.51)]:
  curved_shell('Stone circular storage silo',(x,ry),[(3.33,r),(top,r)],'limestone ivory',40)
  for j in range(3):
   z=3.61+j*(top-3.60)/3
   curved_shell('Silo structural metal band',(x,ry),[(z,r+.046),(z+.13,r+.046)],'brushed stainless',40)
  curved_shell('Copper industrial conical silo roof',(x,ry),[(top-.03,r+.10),(top+.10,r+.095),(top+.67,.21),(top+.73,.14)],'roof copper',40)
  cyl('Roof silo vent',.15,.21,(x,ry,top+.76),'brushed stainless')
  box('Stone silo service saddle',x-r*.75,x+r*.75,ry-r-.10,ry-r+.08,3.33,3.64,'sandstone')
 # Tower centered on the actual entry, tall stepped vertical glazed fins.
 for x,w,h,y in [(c,4.86,10.02,1.35),(c,3.76,10.91,1.48),(c,2.85,11.65,1.60)]:
  box('Stepped central Art Deco brick tower',x-w/2,x+w/2,y,4.32,3.30,h,'brick umber',.025)
  box('Tower bronze cornice',x-w/2-.07,x+w/2+.07,y-.07,4.39,h-.19,h+.08,'brass accent')
 for x in [c-1.56,c-.76,c+.05,c+.85,c+1.57]:
  box('Tall bronze Art Deco mullion',x-.067,x+.067,1.04,1.40,3.45,9.61,'brass accent')
 for x in [c-1.16,c-.36,c+.45,c+1.22]:
  box('Recessed vertical trading exchange window',x-.30,x+.30,1.12,1.44,3.56,8.64,'glass dark')
  for z in [4.56,5.68,6.8,7.91]:box('Window inset transom',x-.29,x+.29,1.06,1.15,z,z+.045,'brushed stainless',.006)
 # Source-inspired wheat emblem modeled as individual gilded leaves.
 box('Dark enamel wheat plaque',c-.77,c+.77,1.06,1.55,9.75,11.25,'spruce paint')
 beam('Gilded wheat stalk',(c,1.016,9.86),(c,1.016,11.09),.029,'brass accent')
 for j in range(4):
  z=10.03+j*.23
  for d in [-1,1]:
   beam('Carved gilded wheat seed',(c,1.002,z),(c+d*(.24-.035*j),1.002,z+.22),.044,'brass accent')
 # Roof plaza ancient elevator motor vents and real standing seams.
 box('Roof membrane coping',.15,19.85,3.19,15.88,9.80,10.03,'sandstone')
 box('Roof mineral surface',.37,19.63,3.41,15.66,10.01,10.16,'roof mineral')
 for x in [2.1,5.4,13.6,17.0]:
  box('Industrial skylight base',x-.62,x+.62,6.77,11.98,10.16,10.30,'anodized navy')
  box('Roof glass skylight strip',x-.51,x+.51,6.91,11.83,10.30,10.44,'glass bright')
  for j in range(5):
   y=7.12+j*.99
   box('Roof molded skylight rail',x-.59,x+.59,y-.045,y+.045,10.40,10.48,'brushed stainless')
 for x in [.23,19.77]:
  d=-1 if x<1 else 1
  for y in [4.20,6.71,9.22,11.73,14.24]:
   box('Side vertical exchange window frame',min(x,x+d*.08),max(x,x+d*.08),y,y+1.26,.95,8.99,'anodized navy')
   for z in [1.10,4.04,6.89]:
    box('Side exchange window glass',min(x+d*.08,x+d*.12),max(x+d*.08,x+d*.12),y+.075,y+1.19,z,z+1.88,'glass blue')
 return W,D,H
def capitol():
 W,D,H=16,8,11.25;c=5;dome=8
 foot(W,D)
 # White limestone/cream stone classical hall; actual source entrance
 # deliberately off-centre, while dome remains centered on the lot.
 box('Classical limestone state hall body',.35,15.65,1.28,7.70,.20,3.95,'limestone ivory')
 box('Deep raised stone plinth',.23,15.77,.79,7.82,.20,.48,'sandstone')
 for x in [1.22,3.06,7.68,9.66,11.76,13.82,15.01]:
  arch(x,.94,1.86,.61,.52)
 paired_entry(c,.50,2.51)
 # Real open portico with classic columns aligned to actual door.
 for x in [c-1.44,c+1.44]:
  box('Classical column stone square footing',x-.34,x+.34,.14,.77,.23,.48,'sandstone')
  cyl('Turned plinth torus',.28,.14,(x,.47,.53),'limestone ivory',28)
  curved_shell('Tapered classical column shaft',(x,.47),[(.60,.20),(2.67,.16)],'limestone ivory',32)
  for j in range(10):
   a=j*math.tau/10
   beam('Carved fluted column relief',(x+.202*math.cos(a),.47+.202*math.sin(a),.61),(x+.161*math.cos(a),.47+.161*math.sin(a),2.67),.018,'limestone shadow')
  cyl('Molded column capital',.26,.13,(x,.47,2.74),'sandstone',28)
  box('Stone capital square abacus',x-.31,x+.31,.15,.78,2.77,2.90,'limestone ivory')
 box('Portico entablature',c-1.86,c+1.86,.13,1.26,2.88,3.11,'sandstone')
 gable(c-1.96,c+1.96,.06,1.91,3.11,3.86,'roof copper','limestone ivory')
 sign('CAPITOL HALL',c,.16,2.83,2.60,.34)
 # Physically carved classical ground cornice with end corner projections.
 for x in [.53,15.47]:
  stone_pier(x,.60,.43,3.84,.25)
 for j in range(8):
  x=7.55+j*1.00
  if x<15.3:stone_pier(x,.67,2.45,3.83,.14)
 box('Rich entablature under the dome',.19,15.81,.52,7.87,3.83,4.13,'sandstone')
 box('Marble upper cornice',.13,15.87,.44,7.94,4.11,4.27,'limestone ivory')
 # Low flanking roofs and real inset lanterns, not a huge painted crown.
 for a,b in [(.27,4.34),(11.66,15.73)]:
  box('Side pavilion roof curb',a,b,1.4,7.76,4.27,4.44,'anodized navy')
  gable(a,b,1.38,7.79,4.45,5.62,'roof copper','limestone ivory')
 # Central drum sits entirely inside the 8-cell depth and raised tower.
 center=(dome,4.13)
 curved_shell('Circular masonry rotunda base',center,[(4.22,3.34),(4.42,3.34),(4.60,3.12),(6.02,3.12)],'limestone ivory',64)
 curved_shell('Bronze cornice at the dome base',center,[(5.92,3.18),(6.10,3.21),(6.18,3.09)],'sandstone',64)
 for j in range(20):
  a=j*math.tau/20
  x=dome+3.13*math.cos(a);y=4.13+3.13*math.sin(a)
  # Intrinsically rotated drum windows and narrow sculpture trim.
  o=box('Tall drum inset leaded window',x-.33,x+.33,y-.06,y+.06,4.76,5.84,'glass blue',.012)
  o.rotation_euler.z=a-math.pi/2
  ox=dome+3.15*math.cos(a+math.pi/20);oy=4.13+3.15*math.sin(a+math.pi/20)
  beam('Rotunda stone pilaster',(ox,oy,4.64),(ox,oy,5.94),.09,'limestone shadow')
 # Wide graceful curved dome traced by physically distinct ribs. Use
 # the old blue-gray source dome personality in a true rounded shell.
 profile=[(6.14,3.05),(6.31,3.09),(6.59,3.0),(7.03,2.82),(7.46,2.52),(7.87,2.11),(8.22,1.66),(8.51,1.18),(8.70,.75),(8.79,.40)]
 curved_shell('Smooth domed weathered white stone roof',center,profile,'roof slate',96)
 for j in range(20):
  a=j*math.tau/20
  for (z,r),(zz,rr) in zip(profile,profile[1:]):
   beam('Dome raised cast bronze rib',(dome+(r+.042)*math.cos(a),4.13+(r+.042)*math.sin(a),z),(dome+(rr+.042)*math.cos(a),4.13+(rr+.042)*math.sin(a),zz),.054,'limestone ivory')
 curved_shell('Rotunda small lantern plinth',center,[(8.78,.58),(8.97,.58),(9.04,.48)],'sandstone',32)
 for j in range(8):
  a=j*math.tau/8;x=dome+.41*math.cos(a);y=4.13+.41*math.sin(a)
  beam('Lantern miniature columns',(x,y,9.04),(x,y,9.78),.050,'limestone ivory')
 cyl('Central lantern blue glazing',.36,.73,(dome,4.13,9.40),'glass blue',32)
 curved_shell('Lantern roof ornate cap',center,[(9.75,.57),(9.91,.61),(10.16,.29),(10.25,.16)],'roof copper',40)
 cyl('Small gilded roof finial',.10,.36,(dome,4.13,10.41),'brass accent',18)
 # Low bronze sculptural crest atop the street entablature, original motif,
 # with wing-like leaves balancing around the state star.
 for q in [-1,1]:
  beam('Bronze crest wings',(dome,.70,4.65),(dome+q*.69,.70,4.97),.072,'brass accent')
 for j in range(8):
  a=j*math.tau/8
  beam('Northstar roof crest',(dome,.68,4.91),(dome+.37*math.sin(a),.68,4.91+.37*math.cos(a)),.056,'brass accent')
 return W,D,H
W,D,H={'millstone':millstone,'capitol':capitol}[kind]()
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
print("AUTHORED_URBAN",kind,len(model.objects),len(CACHE),output,preview,blend)
