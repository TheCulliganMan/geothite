"""Editable architectural heritage family: bungalow|store|lodge <glb> <preview.png> <blend>. Native 8x8 x3 entrance."""
import bpy,math,sys
from pathlib import Path
from mathutils import Vector

kind,output,preview,blend=sys.argv[sys.argv.index('--')+1:]
assert kind in ('bungalow','store','lodge')
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
for m in list(bpy.data.materials):bpy.data.materials.remove(m)
scene=bpy.context.scene
model=bpy.data.collections.new(kind.upper()+' | native 8x8');scene.collection.children.link(model)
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
def base():
 box('Solid fieldstone footing',.035,7.965,.035,7.965,.0,.16,'sandstone')
def steps(c=3):
 for i in range(3):
  box('Welcoming stone threshold step',c-.83,c+.83,.06+i*.14,1.23,.16,.24+i*.12,'sandstone',.015)
def entry(y=1.01):
 c=3
 box('Recessed entry door frame',c-.76,c+.76,y,y+.22,.38,2.43,'oak warm')
 box('Real solid wooden entry',c-.64,c+.64,y-.09,y+.04,.42,2.33,'spruce paint')
 box('Glass door upper light',c-.52,c+.52,y-.12,y-.06,1.41,2.20,'glass bright')
 for u in [c-.19,c+.19]:box('Vertical light sash',u-.022,u+.022,y-.14,y-.07,1.43,2.20,'woodcream',.008)
 for z in [1.67,1.96]:box('Horizontal divided light',c-.52,c+.52,y-.14,y-.07,z-.025,z+.025,'woodcream',.008)
 for a,b in [(c-.50,c-.065),(c+.065,c+.50)]:
  box('Raised door panel',a,b,y-.11,y-.085,.58,1.32,'oak warm',.015)
 cyl('Brass lock set',.058,.08,(c+.48,y-.16,1.17),'brass accent',16,(math.pi/2,0,0))
 for x in [c-.75,c+.75]:box('Entry jamb',x-.047,x+.047,y-.15,y+.13,.40,2.42,'woodcream')
 box('Trim door lintel',c-.81,c+.81,y-.16,y+.17,2.34,2.48,'woodcream')
 steps(c)
def horizontal_siding(a,b,y,lo,hi,material):
 for i in range(int((hi-lo)/.25)):
  z=lo+i*.25
  box('Painted lap siding',a,b,y+(i%2)*.012,y+.07,z,z+.238,material,.015)
def side_siding(material,lo,hi):
 for i in range(int((hi-lo)/.27)):
  z=lo+i*.27
  for x in [.18,7.82]:
   box('Side lap siding',x-.035,x+.035,1.20,7.72,z,z+.255,material,.01)
 for a in [2.23,5.12]:
  for x in [.14,7.86]:
   side=1 if x>4 else -1
   box('Side window jamb',min(x,x+side*.055),max(x,x+side*.055),a,a+1.18,1.03,2.50,'woodcream')
   box('Side window glass',min(x+side*.06,x+side*.09),max(x+side*.06,x+side*.09),a+.10,a+1.08,1.12,2.41,'glass blue')
   box('Side window Sill',min(x,x+side*.11),max(x,x+side*.11),a-.05,a+1.23,.98,1.10,'oak warm')
   box('Side sash rail',min(x+side*.08,x+side*.11),max(x+side*.08,x+side*.11),a+.09,a+1.09,1.72,1.80,'woodcream')
def planter(a,b,y=.29):
 box('Cedar window box',a,b,y,y+.44,.28,.68,'oak warm')
 box('Planter soil',a+.065,b-.065,y+.06,y+.37,.68,.71,'soil')
 n=max(2,int((b-a)/.29))
 for i in range(n):
  x=a+(i+.5)*(b-a)/n
  beam('Perennial stem',(x,y+.19,.71),(x,y+.19,.96),.021,'plant leaf')
  for q in [-1,1]:surface('Folded leaf',[(x,y+.19,.77),(x+q*.13,y+.12,.88),(x+q*.06,y+.30,.93)],[(0,1,2)],'plant second')
def porch(a,b):
 box('Timber roof of covered porch',a,b,.20,1.59,2.60,2.76,'roof copper')
 for x in [a+.11,b-.11]:
  box('Tapered craftsman porch post base',x-.12,x+.12,.20,.45,.39,.72,'sandstone')
  box('Craftsman porch post',x-.075,x+.075,.23,.41,.70,2.58,'woodcream')
 box('Porch fascia',a,b,.15,.28,2.50,2.73,'oak warm')
def bungalow():
 base()
 box('Warm craftsman bearing walls',.21,7.79,1.30,7.76,.18,3.17,'woodcream')
 horizontal_siding(.22,7.78,1.15,.28,3.17,'woodcream')
 side_siding('woodcream',.45,3.10)
 gable(.14,7.86,1.02,7.86,3.24,5.10,'roof clay','woodcream')
 # front gable dormer with bracketed porch and split casements
 box('Wide eave with projecting craftsman brackets',.13,7.87,.85,1.40,3.15,3.31,'oak warm')
 for x in [.50,1.72,4.45,6.12,7.50]:
  beam('Diagonal knee bracket',(x,1.20,2.82),(x,.90,3.13),.045,'oak warm')
 porch(1.94,4.06);entry(1.03)
 window(.36,1.68,1.05,2.66,1.03,1,False)
 window(4.51,7.54,1.06,2.66,1.03,2,True)
 planter(4.7,7.36)
 box('Dormer front wall',2.98,5.89,1.0,2.0,3.42,4.33,'spruce paint')
 window(3.20,5.67,3.60,4.24,.84,3,False)
 gable(2.90,5.96,.75,2.10,4.33,5.08,'roof copper','woodcream')
 box('Brick chimney',6.55,7.07,5.92,6.51,3.84,5.07,'brick terra')
 box('Chimney limestone cap',6.47,7.15,5.84,6.59,5.06,5.16,'sandstone')
def store():
 base()
 box('Street shop masonry body',.16,7.84,.82,7.82,.18,4.22,'brick terra')
 for row in range(15):
  z=.21+row*.265
  for j in range(-1,13):
   a=max(.17,.17+j*.60+(row%2)*.3);b=min(7.83,.17+(j+1)*.60+(row%2)*.3-.027)
   if b-a>.04:box('Civic brick bond with rounded edges',a,b,.76,.84,z+.014,z+.249,['brick terra','brick rose','brick umber'][(row+j*2)%3],.012)
 box('Roof parapet base',.10,7.90,.65,7.90,4.12,4.36,'sandstone')
 box('Roof membrane',.33,7.67,1.0,7.68,4.33,4.45,'roof mineral')
 # Real roof mechanical assembly and the old shop's daylight lantern.
 box('Raised skylight stone curb',2.72,5.38,3.10,5.42,4.45,4.64,'sandstone')
 box('Copper lantern frame',2.83,5.27,3.21,5.31,4.62,4.80,'roof copper')
 for i in range(4):
  x=2.90+i*.56
  box('Individual skylight glass',x,x+.48,3.30,5.22,4.80,4.86,'glass bright',.014)
 box('Skylight steel crossbar',2.85,5.25,4.20,4.29,4.83,4.90,'brushed stainless')
 for x,y in [(1.24,6.31),(6.74,2.07)]:
  cyl('Copper rain exhaust pipe',.12,.57,(x,y,4.73),'brushed stainless',16)
  cyl('Exhaust rain cap',.20,.08,(x,y,5.04),'roof copper',20)
 for i in range(3):
  y=1.50+i*1.83
  box('Membrane expansion seam',.47,7.53,y,y+.035,4.449,4.471,'ironwork',.003)

 for x in [.17,7.83]:
  box('Stone parapet side return',x-.09,x+.09,.62,7.87,4.36,4.78,'brick terra')
  box('Coping',x-.12,x+.12,.57,7.90,4.77,4.91,'sandstone')
 for y in [.74,7.79]:
  box('Stone parapet facing',.16,7.84,y-.11,y+.11,4.36,4.78,'brick terra')
  box('Projecting stone coping',.10,7.90,y-.15,y+.15,4.78,4.91,'sandstone')
 # Decorative stepped crest, enamel band, wall cornice, separate sash
 box('Stepped central pediment',2.1,5.9,.66,1.01,4.78,5.05,'brick rose')
 box('Stone crest coping',2.00,6.0,.55,1.12,5.05,5.15,'sandstone')
 for x in [1.18,3.0,4.82,6.62]:
  window(x-.64,x+.64,2.92,4.04,.64,1,False)
 box('Continuous limestone sill course',.14,7.86,.50,.85,2.78,2.88,'sandstone')
 box('Enamel storefront fascia',.32,7.68,.36,.62,2.40,2.69,'spruce paint')
 # Neutral panel: operational native sign retained as part of native lot.
 for i in range(8):box('Inset enamel shop sign edging',.46+i*.91,.51+i*.91,.30,.39,2.46,2.62,'brass accent',.008)
 for a,b in [(.37,1.86),(4.02,7.62)]:
  window(a,b,.54,2.29,.62,2,True)
  box('Raised paneled kickboard',a,b,.56,.72,.20,.49,'oak warm')
 entry(.56)
 for x in [2.09,3.93]:box('Storefront fluted jamb',x-.075,x+.075,.38,.83,.19,2.40,'sandstone')
 # fixed metal canopy, deliberate striped shade band
 box('Copper awning ridge',.25,7.75,.23,.61,2.39,2.50,'roof copper')
 for i in range(10):box('Handsome awning valance',.28+i*.75,.97+i*.75,.16,.27,2.18,2.40,'woodcream' if i%2==0 else 'spruce paint')
 for x in [.16,7.84]:
  for a in [2.08,5.37]:
   sign=1 if x>4 else -1
   box('Side storefront sash',min(x,x+sign*.055),max(x,x+sign*.055),a,a+1.32,2.86,4.0,'ironwork')
   box('Side glazing',min(x+sign*.055,x+sign*.085),max(x+sign*.055,x+sign*.085),a+.09,a+1.23,2.94,3.92,'glass blue')
def lodge():
 base()
 box('Northwoods lodge timber core',.28,7.72,1.34,7.73,.19,3.32,'oak warm')
 # Round horizontal timber logs retain chinking and real end grain.
 for i in range(9):
  z=.36+i*.32
  beam('Hand-hewn log front',(.32,1.25,z),(7.68,1.25,z),.138,'oak warm')
  box('Front lime chinking',.32,7.68,1.19,1.25,z+.139,z+.17,'woodcream',0)
  for x in [.31,7.69]:
   beam('Hand-hewn side log',(x,1.32,z),(x,7.70,z),.138,'oak warm')
   cyl('Visible end grain',.14,.045,(x,1.10,z),'sandstone',16,(math.pi/2,0,0))
 gable(.13,7.87,.96,7.88,3.46,5.72,'roof slate','oak warm')
 # broad deep porch, posts and brace framing without occupying the path
 box('Raised lodge porch decking',.32,7.68,.11,1.39,.17,.42,'oak warm')
 porch(.47,7.53);entry(1.10)
 for x in [.62,7.40]:
  beam('Porch curved-looking brace',(x,.30,2.06),(x+.34 if x<4 else x-.34,.30,2.55),.060,'oak warm')
 for a,b in [(.67,1.91),(4.24,7.36)]:window(a,b,1.07,2.35,1.08,1,False)
 for x0 in [1.12,6.97]:
  box('Porch lantern housing',x0-.095,x0+.095,.16,.36,1.87,2.11,'ironwork')
  box('Warm lodge lantern',x0-.075,x0+.075,.13,.21,1.90,2.06,'light warm',.006)
 # Distinct side windows set over the log wall, protected by deep
 # sill and carved shutters. The reverse is no longer a blank log box.
 for x in [.13,7.87]:
  side=1 if x>4 else -1
  for a in [2.37,5.13]:
   box('Side cabin carved timber jamb',min(x,x+side*.045),max(x,x+side*.045),a,a+1.19,1.15,2.49,'woodcream')
   box('Cabin side glazing',min(x+side*.05,x+side*.085),max(x+side*.05,x+side*.085),a+.075,a+1.115,1.24,2.40,'glass blue')
   box('Side sash cross rail',min(x+side*.084,x+side*.115),max(x+side*.084,x+side*.115),a+.075,a+1.115,1.80,1.87,'woodcream',.007)
 # Loft glazing and genuine stone chimney
 window(3.03,4.75,3.64,4.42,.88,2,False)
 box('Rough fieldstone fireplace chimney',6.05,6.82,5.25,6.08,3.95,5.56,'sandstone')
 for i in range(6):
  z=4.01+i*.25
  box('Chimney mortar relief',6.06,6.81,5.21,5.27,z,z+.03,'mortar',0)
 box('Stone rain cap',5.98,6.89,5.19,6.14,5.53,5.67,'sandstone')
{'bungalow':bungalow,'store':store,'lodge':lodge}[kind]()
bpy.ops.object.select_all(action='DESELECT')
for o in model.objects:o.select_set(True)
bpy.context.view_layer.objects.active=next(iter(model.objects))
bpy.ops.export_scene.gltf(filepath=output,use_selection=True,export_format='GLB',export_yup=True,
 export_apply=False,export_materials='EXPORT',export_animations=False)
# Actual authoring preview follows the same camera/stage as Mobility Lab.
ground=mat('Studio backdrop',(.34,.39,.42),0,.9)
bpy.ops.mesh.primitive_plane_add(size=100,location=(4,4,-.02))
o=bpy.context.object;move(o,stage);o.data.materials.append(ground)
def point_at(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add(location=(16,-24,15))
cam=bpy.context.object;move(cam,stage);point_at(cam,(4,3.5,2.4));cam.data.type='ORTHO';cam.data.ortho_scale=13.6;scene.camera=cam
for pos,power,size,col in [((5,-11,17),2500,10,(1,.82,.63)),((20,8,14),1900,11,(.70,.83,1)),((-8,3,11),1400,10,(.88,.96,1))]:
 bpy.ops.object.light_add(type='AREA',location=pos);l=bpy.context.object;move(l,stage)
 l.data.energy=power;l.data.shape='DISK';l.data.size=size;l.data.color=col;point_at(l,(4,4,2))
scene.world.color=(.26,.30,.37);scene.render.engine='BLENDER_EEVEE_NEXT'
scene.render.resolution_x=1152;scene.render.resolution_y=900;scene.render.resolution_percentage=100
scene.view_settings.view_transform='AgX';scene.render.image_settings.file_format='PNG';scene.render.filepath=preview
bpy.ops.wm.save_as_mainfile(filepath=blend,compress=True);bpy.ops.render.render(write_still=True)
print("AUTHORED_NEIGHBORHOOD",kind,len(model.objects),len(CACHE),output,preview,blend)
