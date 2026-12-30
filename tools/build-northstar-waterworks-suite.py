"""Waterworks plant and North Shore basalt, original authored Blender data.
Models appear only on existing authored stationary industrial/rock cells."""
from pathlib import Path
source=Path(__file__).with_name('build-northstar-signature-interiors.py').read_text()
arch=Path(__file__).with_name('build-northstar-architecture-suite.py').read_text()
exec(compile(arch.split('def champion():')[0],str(Path(__file__)),'exec'))
for n,col in {'wet_iron':(.18,.26,.28),'cast_iron':(.11,.16,.18),'steel_rust':(.43,.25,.17),'old_copper':(.61,.32,.15),'brass_worn':(.60,.43,.22),'water_blue':(.12,.38,.42),'stone_base':(.22,.25,.28),'wet_basalt':(.072,.097,.127),'basalt_mid':(.122,.154,.192),'basalt_edge':(.173,.202,.222),'mineral_vein':(.255,.265,.239),'lichen':(.221,.261,.129),'oxide':(.62,.28,.12)}.items():
 m=bpy.data.materials.new(n);m.diffuse_color=(*col,1.);m.use_nodes=True;p=m.node_tree.nodes.get('Principled BSDF');p.inputs['Base Color'].default_value=(*col,1.);p.inputs['Roughness'].default_value=.40 if n in ('old_copper','brass_worn','wet_iron') else .79;p.inputs['Metallic'].default_value=.55 if n in ('old_copper','brass_worn','wet_iron','cast_iron') else 0;materials[n]=m

def barrel(name,a,b,r,mat):
 return rod(name,a,b,r,mat,24)
def flange(x,y,z,r,axis='front'):
 if axis=='front':
  disc('Heavy bolted flange',x,y,z,r,.105,'wet_iron',28)
  ring('Machined gasket rim',x,y-.066,z,r*.78,.025,'steel_rust')
  for j in range(8):
   a=math.tau*j/8;disc('Exposed flange fastener',x+r*.83*math.cos(a),y-.071,z+r*.83*math.sin(a),r*.093,.037,'brass_worn',8)
 else:
  lathe('Horizontal bolted flange',(x,y,z-.05),[(r,0),(r,.10),(r*.80,.12),(r*.80,0),(r,0)],'wet_iron',20)
  for j in range(8):
   a=math.tau*j/8;lathe('Flange fastener',(x+r*.84*math.cos(a),y+r*.84*math.sin(a),z+.055),[(r*.075,0),(r*.075,.035),(0,.035)],'brass_worn',8)
def wheel(x,y,z,r):
 ring('Handwheel cast bronze rim',x,y,z,r,.055,'brass_worn')
 disc('Handwheel hub',x,y,z,.105,.10,'cast_iron',20)
 for j in range(5):
  a=math.tau*j/5;barrel('Handwheel spokes',(x,y,z),(x+r*.90*math.cos(a),y,z+r*.90*math.sin(a)),.027,'steel_rust')
def gauge(x,y,z):
 disc('Pressure gauge housing',x,y,z,.18,.10,'wet_iron',26);disc('Ivory pressure dial',x,y-.064,z,.144,.031,'ivory',26)
 for j in range(7):
  a=math.pi*.22+j*math.pi*1.56/6;rod('Pressure tick',(x+.11*math.cos(a),y-.086,z+.11*math.sin(a)),(x+.13*math.cos(a),y-.086,z+.13*math.sin(a)),.006,'ink',8)
 rod('Pressure pointer',(x,y-.088,z),(x+.082,y-.088,z+.071),.011,'oxide',10)
def exchanger():
 begin('boundary_waterworks_heat_exchanger')
 cube('Anchored concrete skid',(0,0,.13),(4.25,1.42,.25),'stone_base',.06,3)
 for y in [-.31,.31]:
  barrel('Large cylindrical heat exchange vessel',(-1.70,y,.70),(1.70,y,.70),.34,'old_copper')
  for x in [-1.50,-.70,.70,1.50]:
   barrel('Raised steel band support',(x-.055,y,.70),(x+.055,y,.70),.37,'wet_iron')
  for x in [-1.25,1.25]:cube('Vessel support saddle',(x,y,.32),(.27,.50,.30),'cast_iron',.045)
 for x in [-1.78,1.78]:
  cube('Common exchanger pipe head',(x,0,.70),(.37,1.18,.86),'wet_iron',.09,4)
  for z in [.45,.94]:barrel('Cast connecting branch',(x,-.57,z),(x,-.75,z),.14,'steel_rust')
  flange(x,-.76,.70,.31)
  wheel(x,-.93,.70,.23)
 # A maintenance bypass runs over both vessels with genuine elbows.
 curve('Overhead copper bypass', [(-1.2,.31,.98),(-1.2,.31,1.23),(-1.2,.08,1.38),(1.2,.08,1.38),(1.2,.31,1.23),(1.2,.31,.98)],.073,'old_copper')
 for x in [-.44,.44]:gauge(x,-.24,1.33)
def pipe():
 begin('boundary_waterworks_intake_pipe')
 cube('Foundational steel channel',(0,0,.09),(1.32,2.58,.18),'cast_iron',.045,3)
 for x in [-.34,.34]:
  barrel('Main long intake pipe',(x,-1.27,.52),(x,1.27,.52),.255,'wet_iron')
  for y in [-1.07,0,1.07]:barrel('Pipe collar',(x,y-.07,.52),(x,y+.07,.52),.292,'steel_rust')
  for y in [-.88,.88]:cube('Cast bearing support',(x,y,.23),(.54,.26,.32),'cast_iron',.04)
 # Manifold and capped inspection access, not live game switches.
 barrel('Cross-connected inspection trunk',(-.39,-.16,.69),(.39,-.16,.69),.15,'old_copper')
 for x in [-.34,.34]:
  barrel('Raised inspection neck',(x,-.16,.68),(x,-.16,.89),.12,'steel_rust');flange(x,-.16,.91,.15,'up')
def capacitor():
 begin('boundary_waterworks_condenser')
 cube('Heavy bolted foundation',(0,0,.12),(1.49,1.40,.22),'stone_base',.065,3)
 cube('Cast cooling transformer housing',(0,.04,.73),(1.37,1.20,1.05),'wet_iron',.09,4)
 for x in [-.57,.57]:
  for j in range(8):
   y=-.49+j*.14;cube('Heat dissipation cooling fin',(x,y,.77),(.25,.055,.73),'cast_iron',.018)
 cube('Copper central oil tank',(0,-.04,.78),(.75,1.19,.83),'old_copper',.10,4)
 cube('Sculpted cooling head',(0,.02,1.34),(1.43,1.25,.20),'wet_iron',.06,3)
 for x in [-.44,0,.44]:
  lathe('Stacked porcelain insulator',(x,.02,1.44),[(.11,0),(.15,.035),(.10,.075),(.16,.11),(.10,.15),(.15,.19),(.08,.24)],'ivory',20)
  barrel('Insulator copper terminal',(x,.02,1.68),(x,.02,1.78),.055,'old_copper')
 gauge(0,-.66,.91)
def pump():
 begin('saint_paul_depot_rotary_distributor')
 cube('Bolted pump foundation',(0,0,.11),(1.48,1.48,.20),'stone_base',.05,3)
 for dx,dy in [(-1,0),(1,0),(0,-1),(0,1)]:
  barrel('Pneumatic branch pipe',(0,0,.40),(dx*.76,dy*.76,.40),.17,'old_copper')
  barrel('Bolted branch flange',(dx*.55,dy*.55,.40),(dx*.63,dy*.63,.40),.22,'wet_iron')
 lathe('Cast central distributor',(0,0,.12),[(.55,0),(.61,.13),(.58,.38),(.52,.54),(.42,.64),(.27,.70),(0,.70)],'wet_iron',32)
 for j in range(8):
  a=math.tau*j/8;lathe('Exposed rotor bolt',(.46*math.cos(a),.46*math.sin(a),.68),[(.044,0),(.045,.09),(0,.09)],'brass_worn',10)
 gauge(0,-.49,.81)
 barrel('Pump valve spindle',(0,0,.66),(0,0,.93),.077,'old_copper')
 # Handwheel is horizontal above the round pump and does not govern a game trigger.
 ring('Maintenance handwheel',0,0,.98,.28,.035,'brass_worn',axis='up')
 for j in range(4):
  a=math.tau*j/4;barrel('Handwheel spoke',(0,0,.98),(.26*math.cos(a),.26*math.sin(a),.98),.022,'brass_worn')
def rock_column(name,loc,sx,sy,h,phase):
 # A joint continues up one side of a column. Keep the wet foot dark
 # and expose a pale mineral seam only on the broken side of the joint.
 rings=[]
 levels=[(0,1.),(.17,.95),(.41,.88),(.431,.884),(.72,.82),(.88,.74),(.96,.62),(1.,.45)]
 for j,(z,rad) in enumerate(levels):
  for i in range(7):
   a=math.tau*i/7+phase
   chip=.5+.5*math.sin(i*3.87+phase*2.34)
   ridge=.91+.094*math.sin(i*2.17+phase*2)
   k=rad*(ridge+.032*math.cos(a+z*9.2)-.115*chip*max(0.,(z-.72)/.28))
   vein=(.093*math.cos(a-.45)+.047*math.sin(phase*2)) if j in (2,3) else 0.
   tilt=.09*math.sin(a+phase*.23)+.034*math.cos(2*a)
   cap=z*(1.+tilt)+vein
   rings.append((loc[0]+sx*(k*math.cos(a)+.14*z),loc[1]+sy*(k*math.sin(a)-.095*z),loc[2]+h*cap))
 fs=[];mats=[]
 for j in range(len(levels)-1):
  for i in range(7):
   a=j*7+i;b=j*7+(i+1)%7;c=b+7;d=a+7
   strike=math.cos(math.tau*(i+.5)/7+phase-.65)
   shade=1 if strike>-.69 else 0
   if j==0 or (j==1 and strike<.1):shade=0
   if j==2 and strike>.49 and math.cos(phase*1.74)>-.4:shade=3
   if j>=5 and strike>-.46:shade=2
   fs.append((a,b,c,d));mats.append(shade)
 top=(len(levels)-1)*7
 fs.append(tuple(range(top,top+7)));mats.append(2);fs.append(tuple(range(6,-1,-1)));mats.append(0)
 me=bpy.data.meshes.new(name);me.from_pydata(rings,[],fs);me.update();o=bpy.data.objects.new(name,me);active.objects.link(o)
 for mat in ['wet_basalt','basalt_mid','basalt_edge','mineral_vein']:me.materials.append(materials[mat])
 for f,m in zip(me.polygons,mats):f.material_index=m
def basalt():
 begin('devils_kettle_jointed_basalt')
 # Stagger the higher columns along the natural crest.
 for j,(x,y,w,d,h) in enumerate([(-.62,-.55,.67,.55,1.46),(.49,-.50,.61,.58,1.16),(-.44,.53,.77,.69,1.80),(.52,.61,.65,.60,1.36),(.02,-.08,.56,.61,2.10),(-.86,.12,.40,.34,.86),(.94,.04,.33,.36,.83)]):
  rock_column('Fractured North Shore basalt course',(x,y,-.03),w,d,h,j*.81)
 for j,(x,y,z) in enumerate([(-.88,-.36,.23),(.74,-.62,.26),(-.54,.89,.30),(.75,.85,.26)]):
  ball('Weathered lichen patch',(x,y,z),(.16,.12,.05),'lichen')
exchanger();pipe();capacitor();pump();basalt();bpy.context.view_layer.update()
export_source=source.split('# Existing repository static furniture mesh encoding, split by true material.')[1].split('stats={name:export(name,col)')[0]
exec(compile(export_source,'static_furniture_export','exec'))
stats={name:export(name,col) for name,col in assets.items()};print('WATERWORKS_SUITE',json.dumps(stats),flush=True)
for name,col in assets.items():
 bpy.ops.object.select_all(action='DESELECT')
 for obj in col.objects:obj.select_set(True)
 bpy.ops.export_scene.gltf(filepath=str(out/f'{name}.glb'),export_format='GLB',use_selection=True,export_apply=True)
for name,offset in [('boundary_waterworks_heat_exchanger',(-2.4,1.8,0)),('boundary_waterworks_intake_pipe',(1.7,1.6,0)),('boundary_waterworks_condenser',(-2.5,-1.1,0)),('saint_paul_depot_rotary_distributor',(-.1,-1.25,0)),('devils_kettle_jointed_basalt',(2.6,-1.05,0))]:
 for obj in assets[name].objects:obj.location+=Vector(offset)
begin('Review studio only');cube('Studio platform',(0,0,-.17),(24,24,.28),'night_stone',.025)
scene=bpy.context.scene;scene.world.color=(.17,.20,.22)
for loc,energy,size,col in [((-7,-8,10),1950,6,(1,.87,.73)),((5,-2,9),1450,6,(.78,.88,1)),((2,7,8),1950,6,(1,.96,.83))]:
 bpy.ops.object.light_add(type='AREA',location=loc);o=bpy.context.object;o.data.energy=energy;o.data.shape='DISK';o.data.size=size;o.data.color=col;o.rotation_euler=(Vector((0,0,1))-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add(location=(9,-16,14));o=bpy.context.object;o.rotation_euler=(Vector((0,0,1.0))-o.location).to_track_quat('-Z','Y').to_euler();o.data.type='ORTHO';o.data.ortho_scale=11.1;scene.camera=o
scene.render.engine='CYCLES';scene.cycles.samples=24;scene.cycles.use_denoising=True;scene.render.resolution_x=1500;scene.render.resolution_y=1150;scene.render.resolution_percentage=100;scene.render.image_settings.file_format='PNG';scene.render.filepath=str(out/'northstar-waterworks-suite.png');scene.view_settings.view_transform='AgX'
bpy.ops.wm.save_as_mainfile(filepath=str(out/'northstar-waterworks-suite.blend'),compress=True)
if '--skip-preview'not in args:bpy.ops.render.render(write_still=True)
