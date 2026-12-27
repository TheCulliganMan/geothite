"""Editable architectural heritage family: seed|archive <glb> <preview.png> <blend>. Native 12x8 x7 entrance."""
import bpy,math,sys
from pathlib import Path
from mathutils import Vector

kind,output,preview,blend=sys.argv[sys.argv.index('--')+1:]
assert kind in ('seed','archive')
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
for m in list(bpy.data.materials):bpy.data.materials.remove(m)
scene=bpy.context.scene
model=bpy.data.collections.new(kind.upper()+' | native 12x8');scene.collection.children.link(model)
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
def foundation():
 box('Dressed stone foundation',.02,11.98,.02,7.98,0,.16,'sandstone',.035)
def door(y=.39,frame='oak warm'):
 c=7
 box('Deep paired entry',c-.94,c+.94,y,y+.28,.18,2.48,frame)
 for a,b in [(c-.85,c-.035),(c+.035,c+.85)]:
  box('Recessed wood leaf',a,b,y-.075,y+.035,.20,2.32,'spruce paint',.012)
  box('Inset upper glazing',a+.08,b-.08,y-.087,y-.041,.94,2.19,'glass blue',.01)
  box('Inset timber lower panel',a+.075,b-.075,y-.105,y-.063,.31,.82,frame,.016)
  for z in [1.3,1.75]:box('Wood sash rail',a+.08,b-.08,y-.12,y-.065,z-.023,z+.023,frame,.009)
  x=b-.12 if a<c else a+.12
  cyl('Brass lock',.065,.08,(x,y-.15,1.02),'brass accent',16,(math.pi/2,0,0))
 for x in [c-.95,c+.95]:box('Deep trim jamb',x-.065,x+.065,y-.13,y+.24,.17,2.48,'woodcream')
 box('Central timber jamb',c-.035,c+.035,y-.14,y+.03,.18,2.34,frame)
 box('Wide lintel',c-1.01,c+1.01,y-.14,y+.25,2.34,2.50,'sandstone')
 box('Stone threshold',c-.98,c+.98,.025,y+.10,.16,.2,'sandstone')
def brick_face(a,b,y,zlo,zhi):
 box('Masonry mortar bed',a,b,y,y+.20,zlo,zhi,'mortar',0)
 height=.27
 for row in range(int((zhi-zlo)/height)):
  z=zlo+row*height
  for j in range(-1,int((b-a)/.62)+1):
   x=max(a,a+j*.62+(row%2)*.31);r=min(b,a+(j+1)*.62+(row%2)*.31-.023)
   if r-x>.05:box('Individual masonry bond',x,r,y-.039,y+.018,z+.015,z+height-.012,['brick terra','brick rose','brick umber'][(row*3+j)%3],.012)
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
def archive():
 foundation()
 box('Archive stone bearing envelope',.24,11.76,.82,7.74,.17,4.39,'brick terra')
 brick_face(.27,11.73,.76,.27,4.27)
 for x in [1.38,3.62,5.18,9.30,10.8]: arch(x,.57,2.6,.65,.78)
 # asymmetric entry tower over actual x7 warp
 box('Portal masonry relief',5.82,8.18,.32,1.12,.17,4.55,'sandstone')
 door(.39)
 arch(7,.24,3.52,.48,2.76)
 box('Portal stringcourse',5.73,8.27,.22,1.21,4.18,4.34,'woodcream')
 # ornament articulated roof and small square lantern
 box('Cornice lower band',.17,11.83,.55,7.89,4.18,4.30,'sandstone')
 box('Cornice cap',.12,11.88,.46,7.95,4.30,4.47,'woodcream')
 gable(.16,11.84,.48,7.91,4.48,6.72,'roof slate','brick terra')
 # cross-gabled entrance projects from wall rather than a skybox
 gable(5.69,8.31,.12,3.10,4.55,6.06,'roof clay','sandstone')
 # tablet uses physical letters and rich copper medallion
 box('Recessed archive name tablet',5.85,8.15,.11,.24,4.41,4.88,'oak warm',.019)
 text('Carved civic lettering','RIVER ARCHIVE',7,.095,4.65,.26,'letter enamel')
 cyl('Brass round crest',.29,.10,(7,.12,5.19),'brass accent',30,(math.pi/2,0,0))
 for j in range(3):
  a=1.45+j*2.05
  box('Side recessed sash',11.75,11.84,a,a+1.05,1.12,3.18,'ironwork')
  box('Side leaded glass',11.84,11.88,a+.08,a+.97,1.20,3.10,'glass blue')
  box('Side stone sill',11.73,11.95,a-.07,a+1.1,1.02,1.13,'sandstone')
  for h in [1.84,2.45]:box('Side sash rail',11.87,11.93,a+.07,a+.98,h-.035,h+.035,'oak warm')
 # side and rear solid purposeful masonry; two roof chimneys
 for x,y in [(1.18,5.9),(10.65,6.25)]:
  box('Brick chimney',x-.29,x+.29,y-.35,y+.35,4.73,6.25,'brick terra')
  box('Sandstone chimney crown',x-.36,x+.36,y-.42,y+.42,6.23,6.37,'sandstone')
  box('Flue dark throat',x-.15,x+.15,y-.18,y+.18,6.37,6.41,'ironwork',0)
def seed():
 foundation()
 # Timber/brick seed exchange on the west; market greenhouse on east,
 # actual x7 entrance is framed by dark spruce, real sash and canopy.
 box('Seed store timber bearing wall',.24,5.15,1.03,7.70,.18,3.48,'woodcream')
 brick_face(.28,5.11,.93,.20,1.08)
 for i in range(12):
  x=.30+i*.4
  box('Vertical clapboard seam',x,x+.041,.87,.97,1.08,3.45,'oak warm',.009)
 box('Seed store eave',.17,5.22,.72,7.90,3.42,3.58,'spruce paint')
 gable(.14,5.25,.71,7.91,3.58,5.92,'roof clay','woodcream')
 for a,b in [(0.56,2.1),(2.61,4.74)]:window(a,b,1.25,2.82,.79,1)
 # Dormer shutter actually penetrates the roof pitch.
 box('Gable dormer frame',1.82,3.63,.69,1.21,3.98,5.05,'spruce paint')
 window(2.04,3.40,4.12,4.93,.57,2,False)
 gable(1.71,3.74,.55,1.44,5.05,5.65,'roof copper','woodcream')
 # Greenhouse raised stone foundation and rear brick wall, steel rails
 brick_face(5.19,11.77,.95,.20,.89)
 box('Glasshouse rear wall',5.19,11.76,7.68,7.81,.18,3.13,'brick terra')
 for x in [5.26,8.90,11.69]:
  box('Greenhouse structural post',x-.075,x+.075,.86,7.76,.89,3.26,'spruce paint')
 for a,b in [(5.40,5.92),(8.12,8.75),(9.07,10.24),(10.37,11.55)]:
  window(a,b,1.0,3.09,.79,0)
 for j in range(4):
  a=1.18+j*1.57
  box('Side garden glass pane',11.72,11.80,a,a+1.45,1.0,3.18,'glass dark',.009)
  box('Side sill rail',11.70,11.88,a,a+1.45,.89,1.0,'spruce paint')
  box('Side mullion',11.72,11.89,a,a+.06,1,3.18,'woodcream')
 for a,b in [(5.21,8.9),(8.9,11.84)]:
  m=(a+b)/2;h0=3.22;h1=5.04
  # Each greenhouse section is built from individually glazed inset courses
  for x0,x1,z0,z1 in [(a,m,h0,h1),(m,b,h1,h0)]:
   for j in range(5):
    y=.95+j*1.36
    v=[(x0,y,z0),(x1,y,z1),(x1,y+1.25,z1),(x0,y+1.25,z0)]
    surface('Individual insulated greenhouse roof glazing',v,[(0,1,2,3)],'glass blue' if j%2 else 'glass bright')
    beam('Glazing rafter',(x0,y,z0+.055),(x1,y,z1+.055),.045,'woodcream')
   beam('Longitudinal greenhouse metal rail',(x0,.86,z0+.04),(x0,7.85,z0+.04),.05,'spruce paint')
  beam('Greenhouse ridge',(m,.86,h1+.04),(m,7.85,h1+.04),.07,'roof copper')
  for y in [.87,7.78]:
   surface('Glazed greenhouse fanlight',[(a,y,h0),(b,y,h0),(m,y,h1)],[(0,1,2)] if y<1 else [(2,1,0)],'glass bright')
   for x,z in [(a,h0),(b,h0)]:beam('Gable steel rafters',(x,y,z),(m,y,h1),.055,'woodcream')
 box('Entrance supported porch canopy',5.8,8.20,.16,1.35,2.66,2.82,'roof copper')
 door(.39)
 for x in [5.91,8.09]:box('Timber canopy post',x-.075,x+.075,.23,.38,.17,2.68,'oak warm')
 box('Seed exchange nameboard',.48,4.85,.19,.36,3.12,3.60,'spruce paint')
 text('Carved farm lettering','SEED HOUSE',2.67,.165,3.36,.42,'letter enamel')
 # Store display crates, plants in original frontage, clear door at x7.
 for x in [.62,2.44,4.05,9.28,10.55]:
  box('Cedar seed display planter',x,x+.85,.10,.58,.19,.62,'oak warm')
  box('Soil inset',x+.07,x+.78,.17,.52,.62,.66,'soil')
  for j in range(3):
   xx=x+.19+j*.24
   beam('Leaf stem',(xx,.34,.64),(xx,.34,.91),.027,'plant leaf')
   for k in [-1,1]:
    surface('Folded seedling leaf',[(xx,.34,.75),(xx+k*.17,.29,.87),(xx+k*.10,.44,.96),(xx,.34,.75)],[(0,1,2)],'plant second')
{'seed':seed,'archive':archive}[kind]()
bpy.ops.object.select_all(action='DESELECT')
for o in model.objects:o.select_set(True)
bpy.context.view_layer.objects.active=next(iter(model.objects))
bpy.ops.export_scene.gltf(filepath=output,use_selection=True,export_format='GLB',export_yup=True,
 export_apply=False,export_materials='EXPORT',export_animations=False)
# Actual authoring preview follows the same camera/stage as Mobility Lab.
ground=mat('Studio backdrop',(.34,.39,.42),0,.9)
bpy.ops.mesh.primitive_plane_add(size=100,location=(6,4,-.02))
o=bpy.context.object;move(o,stage);o.data.materials.append(ground)
def point_at(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add(location=(21,-29,17))
cam=bpy.context.object;move(cam,stage);point_at(cam,(6,3.35,2.95));cam.data.type='ORTHO';cam.data.ortho_scale=17.8;scene.camera=cam
for pos,power,size,col in [((5,-11,17),2500,10,(1,.82,.63)),((20,8,14),1900,11,(.70,.83,1)),((-8,3,11),1400,10,(.88,.96,1))]:
 bpy.ops.object.light_add(type='AREA',location=pos);l=bpy.context.object;move(l,stage)
 l.data.energy=power;l.data.shape='DISK';l.data.size=size;l.data.color=col;point_at(l,(6,4,2))
scene.world.color=(.26,.30,.37);scene.render.engine='BLENDER_EEVEE_NEXT'
scene.render.resolution_x=1152;scene.render.resolution_y=900;scene.render.resolution_percentage=100
scene.view_settings.view_transform='AgX';scene.render.image_settings.file_format='PNG';scene.render.filepath=preview
bpy.ops.wm.save_as_mainfile(filepath=blend,compress=True);bpy.ops.render.render(write_still=True)
print("AUTHORED_HERITAGE",kind,len(model.objects),len(CACHE),output,preview,blend)
