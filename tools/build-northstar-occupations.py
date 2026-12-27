"""Editable architectural heritage family: hardhat|ranger|cook|angler <glb> <preview.png> <blend>. Native person rig bind coordinates."""
import bpy,math,sys
from pathlib import Path
from mathutils import Vector

kind,output,preview,blend=sys.argv[sys.argv.index('--')+1:]
assert kind in ('hardhat','ranger','cook','angler')
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
for m in list(bpy.data.materials):bpy.data.materials.remove(m)
scene=bpy.context.scene
model=bpy.data.collections.new(kind.upper()+' | native body bind');scene.collection.children.link(model)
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
  ('role shell',(.70,.44,.08),.07,.38,0),('role shell edge',(.48,.28,.07),.07,.45,0),('role trim',(.46,.36,.19),0,.82,0),
 ('role accent',(.68,.43,.09),.07,.6,0),('role cloth',(.19,.34,.24),0,.85,0),
 ('rubber black',(.025,.031,.035),.02,.85,0),('nylon charcoal',(.088,.104,.10),0,.84,0),
 ('woven canvas',(.77,.64,.43),0,.91,0),('canvas stitch',(.53,.42,.24),0,.94,0),
 ('lens teal',(.025,.23,.27),.33,.19,0),('lens highlight',(.22,.52,.55),.33,.20,0),
 ('headlamp glass',(.95,.79,.38),.14,.21,.62),('cast iron',(.085,.10,.12),.32,.68,0),
 ('worn iron',(.19,.22,.25),.42,.56,0),('tackle reinforced resin',(.075,.19,.19),0,.63,0),
 ('insulated steel',(.35,.40,.40),.64,.42,0),('tackle ice blue',(.08,.235,.32),.11,.6,0),
 ]:
 M[k]=mat(k,c,m,r,e)
def move(o,c=model):
 for old in list(o.users_collection):old.objects.unlink(o)
 c.objects.link(o)
def finish(o,material,r=0):
 o.data.materials.append(M[material])
 if r:
  b=o.modifiers.new('Machined radius','BEVEL');b.width=r;b.segments=2 if r>.008 else 1
  n=o.modifiers.new('Weighted normals','WEIGHTED_NORMAL');n.keep_sharp=True;n.weight=50
  bpy.context.view_layer.objects.active=o
  for mod in list(o.modifiers):bpy.ops.object.modifier_apply(modifier=mod.name)
 move(o);return o
# Shared mesh primitives: repeated glazing sills, mullions and panels
# use linked Blender data and a single glTF mesh, not hundreds of copies.
CACHE={}
def box(name,x0,x1,y0,y1,z0,z1,material,r=.006):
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
def cyl(name,r,h,p,material,verts=20,rot=None,rim=.004):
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
# Public rig space: x, y (height), z (forward), Blender z up / -y forward.
def b(p):return (p[0],-p[2],p[1])
def native_box(name,a,bx,ya,yb,za,zb,mat,r=.005):
 return box(name,a,bx,-zb,-za,ya,yb,mat,r)
def native_beam(name,a,c,r,mat):return beam(name,b(a),b(c),r,mat)
def native_cyl(name,r,t,p,mat,verts=20,axis='forward'):
 return cyl(name,r,t,b(p),mat,verts,(math.pi/2,0,0) if axis=='forward' else None,rim=.003)
def native_mesh(name,verts,faces,mat):
 o=surface(name,[b(p) for p in verts],faces,mat)
 return o
def ring_skin(name,sections,mat,n=40):
 # continuous 3D piece with ring thickness, smooth shell highlights
 verts=[]
 for height,rx,rz in sections:
  for j in range(n):
   a=j*math.tau/n;verts.append((rx*math.sin(a),height,rz*math.cos(a)))
 faces=[]
 for i in range(len(sections)-1):
  for j in range(n):
   faces.append((i*n+j,i*n+(j+1)%n,(i+1)*n+(j+1)%n,(i+1)*n+j))
 faces += [tuple(reversed(range(n))),tuple((len(sections)-1)*n+j for j in range(n))]
 o=native_mesh(name,verts,faces,mat)
 for f in o.data.polygons:f.use_smooth=len(f.vertices)==4
 return o
def hardhat():
 # Native head shape is .62x.59 at brim, 3.34-3.9 crown.
 # Closed molded ABS shell with outward rolled flange and fitted liner.
 ring_skin('HEAD molded occupational safety shell',[(3.41,.639,.607),(3.48,.655,.62),(3.58,.637,.602),(3.69,.565,.542),(3.79,.453,.432),(3.86,.305,.293),(3.895,.14,.141),(3.901,.035,.041)],'role shell',48)
 ring_skin('HEAD reinforced rolled brim',[(3.376,.614,.576),(3.384,.735,.718),(3.403,.746,.743),(3.432,.728,.731),(3.441,.627,.59)],'role shell edge',48)
 ring_skin('HEAD shock isolator rim',[(3.353,.598,.554),(3.366,.646,.610),(3.383,.648,.613),(3.394,.609,.572)],'rubber black',40)
 # Raised dome ridge traces the shell profile, not a square slab.
 p=[(0,3.474,.632),(0,3.588,.615),(0,3.706,.555),(0,3.812,.457),(0,3.879,.324),(0,3.914,.155),(0,3.918,0),(0,3.914,-.155),(0,3.879,-.324),(0,3.812,-.457),(0,3.706,-.555),(0,3.588,-.615)]
 for a,c in zip(p,p[1:]):native_beam('HEAD molded shell reinforcement',a,c,.029,'role shell edge')
 # Side ventilation ribs and suspension attachment clips
 for sign in [-1,1]:
  for j in range(3):
   z=-.38+j*.21
   native_box('HEAD enclosed side ventilation grille',sign*.605-.023,sign*.605+.023,3.51,3.57,z-.045,z+.045,'rubber black',.008)
   native_box('HEAD shell vent overhang',sign*.623-.018,sign*.623+.018,3.56,3.59,z-.052,z+.052,'role shell edge',.004)
  native_box('HEAD side suspension latch',sign*.636-.023,sign*.636+.023,3.40,3.46,.21,.30,'insulated steel')
 # Detachable headlamp assembly; non-lamp roles omit these named nodes.
 native_box('HEAD_LAMP curved mounting bracket',-.17,.17,3.47,3.72,.565,.657,'rubber black',.016)
 native_cyl('HEAD_LAMP galvanized lamp body',.157,.14,(0,3.59,.669),'cast iron',32)
 native_cyl('HEAD_LAMP brushed bezel',.156,.055,(0,3.59,.746),'brushed stainless',32)
 native_cyl('HEAD_LAMP lens',.122,.038,(0,3.59,.783),'headlamp glass',32)
 native_cyl('HEAD_LAMP embedded LED optic',.040,.013,(0,3.59,.805),'letter enamel',16)
 native_box('HEAD_LAMP sealed switch',-.09,.09,3.735,3.771,.624,.701,'role shell edge')
def ranger():
 # Chest-mounted professional field kit. Actual optics and shoulder-
 # to-chest webbing weighted to the torso; clear wrists and face.
 for side in [-1,1]:
  # Webbing hugs the real shoulders before descending to binoculars.
  for a,c in [((side*.20,2.46,.23),(side*.19,2.34,.35)),((side*.19,2.34,.35),(side*.115,2.06,.53))]:
   native_beam('SOFT ranger woven binocular harness',a,c,.024,'nylon charcoal')
  native_box('SOFT ranger clip buckle',side*.19-.034,side*.19+.034,2.25,2.31,.365,.405,'insulated steel')
  native_box('SOFT buckle slot',side*.19-.018,side*.19+.018,2.264,2.291,.399,.410,'rubber black',.003)
  x=side*.105
  native_cyl('CHEST binocular contoured rubber barrel',.077,.18,(x,2.02,.55),'rubber black',20)
  native_cyl('CHEST binocular front lens compression ring',.081,.065,(x,2.02,.658),'insulated steel',20)
  native_cyl('CHEST binocular lens glass recess',.059,.021,(x,2.02,.692),'lens teal',24)
  native_cyl('CHEST thin lens reflection',.021,.004,(x-.018,2.04,.705),'lens highlight',14)
  for k in range(6):
   z=.482+k*.022
   native_cyl('CHEST rubber grip reinforcing rib',.080,.009,(x,2.02,z),'nylon charcoal',16)
 native_box('CHEST binocular bridge',-.070,.070,1.986,2.051,.482,.585,'rubber black')
 native_cyl('CHEST central focus wheel',.048,.058,(0,2.069,.533),'insulated steel',16,'up')
 # Functional chest pockets distinguish ranger/warden from ordinary hiker.
 for side in [-1,1]:
  x=side*.255
  native_box('SOFT radio and field-notebook utility pocket',x-.105,x+.105,1.63,1.87,.315,.441,'role cloth',.018)
  native_box('SOFT field pocket rolled canvas flap',x-.109,x+.109,1.815,1.884,.401,.454,'role trim',.009)
  native_box('SOFT mechanical snap',x-.027,x+.027,1.83,1.865,.450,.467,'insulated steel',.004)
 native_box('CHEST compact signed ranger radio',-.335,-.205,2.12,2.32,.34,.425,'rubber black',.009)
 native_box('CHEST small radio display',-.31,-.23,2.237,2.286,.422,.435,'lens teal',.003)
 native_beam('CHEST flexible short radio aerial',(-.31,2.316,.36),(-.32,2.46,.34),.013,'rubber black')
def fabric_patch(name,rows,mat):
 # Curved packed apron rather than stacked boxes. Explicit cloth surface
 # follows bind-space chest/waist with a narrow woven edge.
 verts=[];n=12
 for height,half,center_depth in rows:
  for i in range(n+1):
   u=i/n*2-1
   z=center_depth-.062*u*u+.008*math.sin(i*.73+height*10)
   x=half*u
   verts.append((x,height,z))
 faces=[]
 for j in range(len(rows)-1):
  for i in range(n):
   a=j*(n+1)+i;c=a+n+1;faces.append((a,a+1,c+1,c))
 o=native_mesh(name,verts,faces,mat)
 # Real two-sided thin canvas, weighted to body not the hand.
 solid=o.modifiers.new('Woven cloth thickness','SOLIDIFY');solid.thickness=.009;solid.offset=-1
 bpy.context.view_layer.objects.active=o;bpy.ops.object.modifier_apply(modifier=solid.name)
 return o
def cook():
 rows=[(1.105,.298,.318),(1.20,.319,.325),(1.38,.324,.364),(1.57,.328,.392),(1.69,.295,.405),(1.87,.234,.411),(2.08,.226,.409),(2.17,.192,.383)]
 fabric_patch('SOFT shaped curved canvas work apron',rows,'woven canvas')
 for side in [-1,1]:
  native_beam('SOFT heavy apron neck webbing',(side*.18,2.17,.366),(side*.20,2.35,.302),.025,'canvas stitch')
  native_beam('SOFT harness shoulder tie',(side*.20,2.35,.302),(side*.14,2.46,.202),.023,'woven canvas')
  native_beam('HIPS waist apron side tie',(side*.30,1.67,.35),(side*.34,1.67,-.03),.023,'canvas stitch')
  native_beam('HIPS tied apron rear belt',(side*.34,1.67,-.03),(0,1.67,-.34),.020,'canvas stitch')
 for (y,x,z),(yy,xx,zz) in zip(rows,rows[1:]):
  for side in [-1,1]:
   native_beam('SOFT raised sewn apron edge',(side*x,y,z-.062),(side*xx,yy,zz-.062),.012,'canvas stitch')
 native_beam('HIPS apron rolled bottom hem',(-.296,1.11,.27),(.296,1.11,.27),.014,'canvas stitch')
 fabric_patch('HIPS curved deep working pocket',[(1.31,.135,.390),(1.42,.137,.412),(1.52,.137,.421)],'canvas stitch')
 native_box('HIPS pocket folded opening',-.138,.138,1.51,1.54,.410,.436,'woven canvas',.007)
 # Actual concave cast-iron camp skillet and rounded closed handle.
 # Oriented to the character hip, unlike the former disk.
 cx,cy,cz=-.415,1.30,.26;n=28;v=[];faces=[]
 for radius,depth in [(0.015,.002),(.092,-.001),(.158,.011),(.181,.042),(.177,.065),(.156,.067),(.132,.038),(.080,.026),(.015,.021)]:
  for j in range(n):
   a=j*math.tau/n
   v.append((cx+radius*math.cos(a),cy+radius*math.sin(a),cz+depth))
 for i in range(8):
  for j in range(n):faces.append((i*n+j,i*n+(j+1)%n,(i+1)*n+(j+1)%n,(i+1)*n+j))
 faces += [tuple(reversed(range(n))),tuple(8*n+j for j in range(n))]
 o=native_mesh('HIPS concave skillet with rolled rim',v,faces,'cast iron')
 for f in o.data.polygons:f.use_smooth=len(f.vertices)==4
 native_beam('HIPS skillet rounded curved handle',(-.46,1.46,.306),(-.53,1.72,.28),.029,'worn iron')
 native_box('HIPS skillet insulated grip',-.56,-.50,1.62,1.754,.269,.316,'role accent')
def angler():
 # Ice-angling box, authentic compact winter tackle case, welded latches.
 # Stowed at hips so native walk and battle throw stay unobstructed.
 cx=-.337
 native_box('HIPS insulated reinforced fishing tackle body',cx-.17,cx+.17,1.105,1.414,.085,.380,'tackle ice blue',.025)
 native_box('HIPS gasket sealing rail',cx-.175,cx+.175,1.36,1.405,.075,.389,'rubber black',.007)
 native_box('HIPS waterproof lid',cx-.181,cx+.181,1.405,1.476,.067,.391,'role trim',.016)
 for j in range(3):
  x=cx-.111+j*.111
  native_box('HIPS protective tackle molded rib',x-.018,x+.018,1.17,1.34,.373,.402,'tackle reinforced resin',.006)
 for x in [cx-.10,cx+.10]:
  native_box('HIPS snow-proof lid latch',x-.039,x+.039,1.359,1.438,.389,.425,'insulated steel',.006)
  native_box('HIPS latch rubber grip',x-.025,x+.025,1.379,1.416,.419,.436,'rubber black',.003)
 # Low folding carry handle and strap, never tied to a moving hand.
 native_beam('HIPS folding carry handle left',(cx-.105,1.477,.23),(cx-.105,1.543,.23),.019,'rubber black')
 native_beam('HIPS folding carry handle right',(cx+.105,1.477,.23),(cx+.105,1.543,.23),.019,'rubber black')
 native_beam('HIPS folding hinged carry handle',(cx-.105,1.543,.23),(cx+.105,1.543,.23),.025,'rubber black')
 native_box('HIPS reflective safety tape',cx-.108,cx+.108,1.218,1.251,.396,.409,'role accent',.004)
 # Thermos attached to right hip; soft shoulder straps remain distinct.
 native_cyl('HIPS insulated steel winter flask',.088,.304,(.34,1.394,.24),'insulated steel',24,'up')
 native_cyl('HIPS flask lid',.096,.075,(.34,1.575,.24),'role cloth',24,'up')
 native_cyl('HIPS thermos finger grip band',.093,.067,(.34,1.445,.24),'rubber black',24,'up')
 native_box('HIPS thermos belt loop',.285,.389,1.423,1.494,.13,.208,'nylon charcoal')
{'hardhat':hardhat,'ranger':ranger,'cook':cook,'angler':angler}[kind]()
bpy.ops.object.select_all(action='DESELECT')
for o in model.objects:o.select_set(True)
bpy.context.view_layer.objects.active=next(iter(model.objects))
bpy.ops.export_scene.gltf(filepath=output,use_selection=True,export_format='GLB',export_yup=True,
 export_apply=False,export_materials='EXPORT',export_animations=False)
# Actual close-up authored asset studio, not claimed as a live game image.
ground=mat('Studio backdrop',(.34,.39,.42),0,.9)
height={'hardhat':3.65,'ranger':2.05,'cook':1.69,'angler':1.34}[kind]
bpy.ops.mesh.primitive_plane_add(size=20,location=(0,0,height-.75))
o=bpy.context.object;move(o,stage);o.data.materials.append(ground)
def point_at(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add(location=(1.85,-4.1,height+1.6))
cam=bpy.context.object;move(cam,stage);point_at(cam,(0,-.12,height));cam.data.type='ORTHO';cam.data.ortho_scale=2.1 if kind=='hardhat' else 1.65;scene.camera=cam
for p,e,c in [((-.7,-2.2,height+2.1),70,(1,.86,.73)),((2,1.25,height+1.4),65,(.72,.88,1)),((-2,.4,height+.8),46,(1,1,.93))]:
 bpy.ops.object.light_add(type='AREA',location=p);o=bpy.context.object;move(o,stage);o.data.energy=e;o.data.size=1.7;o.data.color=c;point_at(o,(0,0,height))
scene.world.color=(.26,.30,.37);scene.render.engine='BLENDER_EEVEE_NEXT';scene.render.resolution_x=960;scene.render.resolution_y=900;scene.render.resolution_percentage=100
scene.view_settings.view_transform='AgX';scene.render.image_settings.file_format='PNG';scene.render.filepath=preview
bpy.ops.wm.save_as_mainfile(filepath=blend,compress=True);bpy.ops.render.render(write_still=True)
print('AUTHORED_OCCUPATION',kind,len(model.objects),len(CACHE))
