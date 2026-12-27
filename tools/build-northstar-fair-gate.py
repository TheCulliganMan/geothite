"""Editable architectural heritage family: gate <glb> <preview.png> <blend>. Native 12x4 clear x4..8 passage."""
import bpy,math,sys
from pathlib import Path
from mathutils import Vector

kind,output,preview,blend=sys.argv[sys.argv.index('--')+1:]
assert kind in ('gate',)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
for m in list(bpy.data.materials):bpy.data.materials.remove(m)
scene=bpy.context.scene
model=bpy.data.collections.new(kind.upper()+' | native 12x4');scene.collection.children.link(model)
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
# Model stays inside the original two sign blocks and their overhead span.
# Native center x4..8 remains entirely passable below y=3.65 world units.
for a,b,c in [(.04,3.70,1.85),(8.30,11.96,10.15)]:
 box('Dressed entry pier foundation',a,b,.05,3.95,0,.24,'sandstone',.035)
 box('Brick pier masonry core',a+.22,b-.22,.34,3.68,.23,3.68,'brick terra')
 for j in range(12):
  z=.28+j*.27
  for i in range(6):
   x=a+.24+i*.55;right=min(b-.23,x+.52)
   if right-x<.06:continue
   for y in [.29,3.63]:
    box('Rounded structural brick joint',x,right,y,y+.075,z,z+.25,['brick terra','brick rose','brick umber'][(i+j)%3],.012)
 box('Sandstone pier plinth',a+.10,b-.10,.14,3.84,.19,.40,'sandstone')
 box('Sandstone pier intermediate coping',a+.14,b-.14,.19,3.78,3.55,3.72,'sandstone')
 box('Projecting stone pier cap',a+.06,b-.06,.12,3.87,3.70,3.91,'sandstone',.045)
 box('Copper hipped cap base',a+.15,b-.15,.31,3.69,3.90,4.13,'roof copper')
 # Physical raised paired gate number and warm lanterns on both sides.
 for y in [.22,3.70]:
  box('Small numbered enamel panel',c-.56,c+.56,y-.07,y+.08,2.0,2.89,'anodized navy')
  box('Brass enamel frame',c-.64,c+.64,y-.04,y+.05,1.94,2.0,'brass accent')
  box('Warm lantern backplate',c-.18,c+.18,y-.07,y+.08,1.25,1.67,'ironwork')
  box('Warm amber field light',c-.13,c+.13,y-.09,y+.10,1.30,1.61,'light warm',.017)
  if y<1:text('Dimensional Gate Number','5',c,y-.081,2.44,.67,'letter enamel')
  else:
   text('Dimensional reverse Gate Number','5',c,y+.082,2.44,.67,'letter enamel')
   o=bpy.context.view_layer.objects.active;o.rotation_euler.z=math.pi
 # Short half-hip roof canopy leaves no sharp pillar/crown corners.
 roof=[(a+.10,.18,4.14),(b-.10,.18,4.14),(b-.10,3.82,4.14),(a+.10,3.82,4.14),(c,1.00,4.52),(c,3.00,4.52)]
 surface('Standing seam copper pier crown',roof,[(0,1,4),(1,2,5,4),(2,3,5),(3,0,4,5)],'roof copper')
# Arched twin parabolic trusses, actual crossing above the clear path.
for y in [.92,3.08]:
 for i in range(24):
  xa=2.76+i*(6.48/24);xb=2.76+(i+1)*(6.48/24)
  za=4.0+1.56*(1-((xa-6)/3.24)**2);zb=4.0+1.56*(1-((xb-6)/3.24)**2)
  beam('Structural curved bronze iron arch',(xa,y,za),(xb,y,zb),.090,'ironwork')
  beam('Arch gilded relief',(xa,y,za+.13),(xb,y,zb+.13),.035,'brass accent')
 for j in range(8):
  x=3.10+j*.83;z=4.0+1.56*(1-((x-6)/3.24)**2)
  beam('Arch purlin',(x,.91,z),(x,3.09,z),.058,'roof copper')
# Bold dimensional labels ensure legibility from arrival and return routes.
for y,front,label in [(.70,True,'STATE FAIR'),(3.30,False,'ST PAUL')]:
 box('Arched gate identity enamel slab',3.22,8.78,y-.11,y+.11,4.14,4.96,'anodized navy',.035)
 for z in [4.12,4.95]:box('Brass sign border',3.19,8.81,y-.13,y+.13,z,z+.06,'brass accent')
 if front:
  text('Original northbound fair lettering',label,6,y-.125,4.56,.65,'letter enamel')
 else:
  text('Original southbound city lettering',label,6,y+.125,4.56,.65,'letter enamel')
  o=bpy.context.view_layer.objects.active;o.rotation_euler.z=math.pi
# A large crest centered on the arch, keeps the actual gate number obvious.
for y,front in [(.79,True),(3.21,False)]:
 cyl('Blue and brass Gate 5 crest',.67,.13,(6,y,5.57),'brass accent',40,(math.pi/2,0,0))
 cyl('Inset enamel gate crest',.57,.15,(6,y,5.57),'anodized navy',40,(math.pi/2,0,0))
 text('Gate numeral','5',6,y+(-.088 if front else .088),5.56,.77,'letter enamel')
 if not front:
  o=bpy.context.view_layer.objects.active;o.rotation_euler.z=math.pi
bpy.ops.object.select_all(action='DESELECT')
for o in model.objects:o.select_set(True)
bpy.context.view_layer.objects.active=next(iter(model.objects))
bpy.ops.export_scene.gltf(filepath=output,use_selection=True,export_format='GLB',export_yup=True,
 export_apply=False,export_materials='EXPORT',export_animations=False)
# Actual authoring preview follows the same camera/stage as Mobility Lab.
ground=mat('Studio backdrop',(.34,.39,.42),0,.9)
bpy.ops.mesh.primitive_plane_add(size=100,location=(6,2,-.02))
o=bpy.context.object;move(o,stage);o.data.materials.append(ground)
def point_at(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add(location=(19,-27,14))
cam=bpy.context.object;move(cam,stage);point_at(cam,(6,2,3));cam.data.type='ORTHO';cam.data.ortho_scale=15.2;scene.camera=cam
for pos,power,size,col in [((5,-11,17),2500,10,(1,.82,.63)),((20,8,14),1900,11,(.70,.83,1)),((-8,3,11),1400,10,(.88,.96,1))]:
 bpy.ops.object.light_add(type='AREA',location=pos);l=bpy.context.object;move(l,stage)
 l.data.energy=power;l.data.shape='DISK';l.data.size=size;l.data.color=col;point_at(l,(6,2,3))
scene.world.color=(.26,.30,.37);scene.render.engine='BLENDER_EEVEE_NEXT'
scene.render.resolution_x=1152;scene.render.resolution_y=900;scene.render.resolution_percentage=100
scene.view_settings.view_transform='AgX';scene.render.image_settings.file_format='PNG';scene.render.filepath=preview
bpy.ops.wm.save_as_mainfile(filepath=blend,compress=True);bpy.ops.render.render(write_still=True)
print("AUTHORED_GATE",kind,len(model.objects),len(CACHE),output,preview,blend)
