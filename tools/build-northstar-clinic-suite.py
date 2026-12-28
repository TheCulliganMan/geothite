"""Original Northstar clinical and Link Club equipment, authored in Blender.

blender -b --threads 4 --python tools/build-northstar-clinic-suite.py -- target/northstar-clinic-suite
The editable BLEND, GLB review exports and studio contact sheet stay outside
runtime. Canonical static meshes use the same compressed Model catalog.
"""
from pathlib import Path
src=Path(__file__).with_name('build-northstar-signature-interiors.py').read_text()
exec(compile(src.split('organ();clock();chest();sofa();')[0],str(Path(__file__)), 'exec'))
for n,col in {
 'clinic_white':(.84,.89,.87),'porcelain':(.95,.96,.89),'clinic_shadow':(.40,.52,.54),'clinic_red':(.72,.10,.14),
 'clinic_blue':(.13,.33,.60),'clinic_teal':(.08,.36,.40),'glass_blue':(.08,.24,.34),'glow_blue':(.30,.77,.87),
 'shadow':(.045,.076,.093),'rubber':(.09,.14,.15),'steel':(.40,.53,.56),'white_steel':(.72,.78,.77),
 'alert_yellow':(.86,.55,.13),'archive_gold':(.66,.35,.095),'archive_light':(.93,.68,.24),'maroon':(.29,.065,.09),
 'screen':(.065,.16,.22),'screen_glow':(.14,.69,.64),'cyan_line':(.32,.82,.88),'score_blue':(.13,.45,.82),
 'triage_pink':(.81,.29,.33),'soft_green':(.28,.57,.35)
}.items():
 m=bpy.data.materials.new(n);m.diffuse_color=(*col,1.);m.use_nodes=True;p=m.node_tree.nodes.get('Principled BSDF');p.inputs['Base Color'].default_value=(*col,1.);p.inputs['Roughness'].default_value=.24 if n.startswith('glass') else .30 if n in ('steel','archive_gold','archive_light','white_steel') else .42;p.inputs['Metallic'].default_value=.60 if n in ('steel','archive_gold','archive_light','white_steel') else .0;materials[n]=m

def disc(name,x,y,z,r,depth,mat,vert=32):
 bpy.ops.mesh.primitive_cylinder_add(vertices=vert,radius=r,depth=depth,location=(x,y,z),rotation=(math.pi/2,0,0));o=put(bpy.context.object,name,mat);bevel(o,min(depth*.19,r*.07),2)
 for f in o.data.polygons:f.use_smooth=len(f.vertices)==4
 return o

def ring(name,x,y,z,r,t,mat,axis='front'):
 bpy.ops.mesh.primitive_torus_add(location=(x,y,z),rotation=(math.pi/2,0,0) if axis=='front' else (0,0,0),major_segments=32,minor_segments=8,major_radius=r,minor_radius=t)
 o=put(bpy.context.object,name,mat)
 for f in o.data.polygons:f.use_smooth=True
 return o

def star(x,y,z,size,mat):
 # Four-point original Northstar identity, not franchise signage.
 points=[(x,z+size),(x+size*.22,z+size*.22),(x+size,z),(x+size*.22,z-size*.22),(x,z-size),(x-size*.22,z-size*.22),(x-size,z),(x-size*.22,z+size*.22)]
 me=bpy.data.meshes.new('Northstar badge');vs=[(xx,y+d,zz) for d in [-.008,.008] for xx,zz in points];fs=[tuple(range(8)),tuple(range(15,7,-1))]+[(i,(i+1)%8,(i+1)%8+8,i+8) for i in range(8)];me.from_pydata(vs,[],fs);me.update();o=bpy.data.objects.new('Compass star insignia',me);active.objects.link(o);me.materials.append(materials[mat]);return o

def meter(x,y,z,w,h,mat='screen_glow'):
 cube('Angled status screen bezel',(x,y,z),(w,.105,h),'rubber',.045,3)
 cube('Inset luminous display',(x,y-.066,z),(w-.095,.025,h-.095),'screen',.018)
 # Physically inset linework and pulse marks. Original symbols, not text.
 pts=[(x-w*.37,y-.081,z),(x-w*.22,y-.081,z),(x-w*.14,y-.081,z+h*.20),(x-w*.06,y-.081,z-h*.23),(x+w*.05,y-.081,z+h*.17),(x+w*.15,y-.081,z),(x+w*.37,y-.081,z)]
 curve('Diagnostic waveform',pts,.010,mat)
 for i in range(3):cube('Screen signal status',(x-w*.31+i*w*.16,y-.082,z-h*.29),(w*.115,.012,.021),mat,.004)

def heal():
 begin('northstar_healing_station')
 cube('Recessed rubber toe kick',(0,0,.10),(2.82,.95,.18),'rubber',.055,3)
 cube('Curved white molded healing cabinet',(0,.04,.80),(2.95,1.04,1.43),'clinic_white',.145,5)
 cube('Crimson enamel wrap lower apron',(0,-.51,.34),(2.83,.10,.32),'clinic_red',.06,4)
 cube('Darkly recessed docking opening',(0,-.516,.91),(1.74,.12,1.00),'shadow',.13,4)
 # Six genuine empty sterile docking cups; the animation can draw its own
 # spheres above these, rather than a permanently baked-in team.
 for z in [.73,1.09]:
  for x in [-.51,0,.51]:
   disc('Recess cup shadow',x,-.595,z,.194,.064,'rubber',24)
   ring('Stainless docking cup rim',x,-.644,z,.145,.031,'white_steel')
   disc('Recessed sterile bed',x,-.620,z,.122,.024,'glass_blue',20)
   cube('Dock status diode',(x,-.653,z-.205),(.092,.022,.025),'screen_glow',.006)
 for x in [-1.14,1.14]:
  cube('Rounded care module upright',(x,-.512,.94),(.42,.18,.95),'clinic_teal',.075,4)
  for j in range(4):cube('Vertical cooling vent',(x,-.618,.70+j*.13),(.24,.035,.035),'steel',.008)
 cube('Independent diagnostic head',(0,.02,1.64),(2.70,.88,.30),'porcelain',.105,4)
 meter(0,-.472,1.65,1.30,.27)
 for x in [-.96,.96]:star(x,-.477,1.65,.088,'clinic_red')

def service():
 begin('northstar_care_service_counter')
 cube('Recessed toe base',(0,0,.085),(3.06,.90,.16),'rubber',.055,3)
 cube('Shaped warm enamel case',(0,0,.49),(3.16,.96,.74),'clinic_white',.12,4)
 cube('Continuous crimson fascia',(0,-.48,.36),(3.02,.12,.33),'clinic_red',.075,4)
 cube('Slim brushed service edge',(0,-.53,.56),(2.88,.037,.075),'white_steel',.018)
 cube('Rounded white worktop',(0,0,.91),(3.30,1.12,.19),'porcelain',.08,4)
 # Low-profile hardware avoids hiding the nurse standing at the original
 # counter. These are small actual registration controls at the worktop.
 cube('Integrated card-reader pedestal',(-.92,.12,1.035),(.51,.34,.067),'clinic_shadow',.026,3)
 cube('Card-reader glass',(-.92,.10,1.087),(.36,.21,.040),'screen',.014)
 for i in range(3):cube('Reader status dots',(-1.04+i*.10,-.015,1.113),(.041,.025,.013),'screen_glow',.006)
 cube('Service paper tray',(.70,.14,1.018),(.64,.36,.044),'clinic_shadow',.020)
 cube('Slim clean note pad',(.70,.14,1.047),(.54,.28,.020),'porcelain',.007)
 star(0,-.554,.37,.112,'porcelain')

def capsule(x,color):
 cube('Exchange capsule base',(x,0,.25),(.95,.87,.41),'clinic_white',.13,4)
 cube('Vertical colored pod housing',(x,.11,.86),(.82,.68,1.00),color,.17,5)
 cube('Recessed exchange dock',(x,-.24,.80),(.61,.21,.67),'shadow',.14,4)
 disc('Capsule docking recess',x,-.365,.82,.245,.048,'rubber',32)
 ring('Raised transfer bezel',x,-.408,.82,.236,.046,'white_steel')
 disc('Unoccupied transfer surface',x,-.394,.82,.177,.035,'glass_blue',28)
 # The native 2D exchange chambers have distinct red/blue and ivory
 # spherical docking emblems. Model the device's recessed physical badge,
 # not a permanent Pokemon or ball asset in the actual trade queue.
 for upper,paint in [(True,color),(False,'porcelain')]:
  a0=0 if upper else math.pi
  pts=[(x,-.429,.82)]+[(x+.155*math.cos(a0+math.pi*i/20),-.429,.82+.155*math.sin(a0+math.pi*i/20)) for i in range(21)]
  verts=[(xx,yy+off,zz) for off in [0.,-.014] for xx,yy,zz in pts];n=len(pts)
  fs=[tuple(range(n-1,-1,-1)),tuple(range(n,2*n))]+[(i,(i+1)%n,(i+1)%n+n,i+n) for i in range(n)]
  me=bpy.data.meshes.new('Dimensional exchange hatch status enamel');me.from_pydata(verts,[],fs);me.update();obj=bpy.data.objects.new('Status emblem '+color+(' upper' if upper else ' lower'),me);active.objects.link(obj);me.materials.append(materials[paint])
 cube('Badge dark equatorial rail',(x,-.449,.82),(.308,.017,.029),'rubber',.003,2)
 disc('Badge inset switch rim',x,-.464,.82,.047,.020,'rubber',24)
 disc('Badge center white status switch',x,-.483,.82,.032,.018,'porcelain',24)
 cube('Under capsule status bar',(x,-.381,.49),(.49,.039,.067),'porcelain',.018)
 cube('Capsule miniature readiness lamp',(x,-.407,.49),(.27,.010,.027),'screen_glow',.007)
 cube('Capsule molded top hood',(x,.08,1.30),(.90,.72,.23),'porcelain',.10,4)

def trade():
 begin('northstar_trade_exchange')
 cube('Shared exchange raised base',(0,0,.12),(3.72,1.22,.23),'rubber',.08,3)
 cube('Sculpted service platform',(0,0,.29),(3.63,1.16,.19),'clinic_shadow',.082,4)
 capsule(-1.12,'clinic_red');capsule(1.12,'clinic_blue')
 cube('Recessed exchange bridge casing',(0,.15,.72),(1.20,.66,.69),'clinic_teal',.09,4)
 # The actual source center station shows a green circular readiness
 # marker, not the clinical ECG waveform used by the medtech equipment.
 cube('Exchange readiness bezel',(0,-.23,.90),(1.04,.105,.49),'rubber',.045,3)
 cube('Exchange readiness screen',(0,-.296,.90),(.945,.025,.395),'screen',.018)
 disc('Neutral green readiness ring',0,-.322,.94,.12,.018,'screen_glow',32)
 disc('Readiness center',0,-.335,.94,.075,.015,'screen',32)
 cube('Readiness center horizontal',(0,-.349,.94),(.126,.008,.018),'screen_glow',.002,2)
 for yy,w in [(0.735,.44),(0.77,.65)]:cube('Exchange readiness status line',(0,-.324,yy),(w,.012,.014),'screen_glow',.003,2)
 cube('Metal connector track',(0,-.38,.48),(1.28,.39,.12),'steel',.035)
 for x,col in [(-.25,'clinic_red'),(.25,'clinic_blue')]:
  cube('Partner confirmation control',(x,-.44,.567),(.32,.21,.05),col,.03,3)
  cube('Confirmation status edge',(x,-.551,.575),(.21,.018,.018),'porcelain',.005)
 for x in [-.52,.52]:rod('Exchange bridge connection',(x,.27,.62),(x*1.55,.25,.62),.059,'white_steel',12)

def battle():
 begin('northstar_battle_score_gallery')
 cube('Arena console weighted base',(0,0,.105),(3.90,.88,.21),'shadow',.055,3)
 for x in [-1.55,1.55]:cube('Media rail supporting leg',(x,.12,.66),(.23,.58,1.15),'clinic_blue',.045)
 cube('Unified scoreboard armored frame',(0,.13,1.24),(3.85,.68,1.15),'clinic_blue',.15,5)
 # Actual native BATTLE GALLERY has three different instruments: left
 # pulse/wave screen, blue match scoreboard, right paired pale analog dials.
 # No invented participant/score, and no reused medical or trade art.
 meter(-1.29,-.255,1.25,1.08,.78,'cyan_line')
 cube('Central neutral scoreboard bezel',(0,-.255,1.25),(1.37,.16,.83),'shadow',.065,4)
 cube('Central blue scoreboard display',(0,-.354,1.25),(1.23,.034,.69),'score_blue',.025,3)
 for z in [1.10,1.24,1.47]:cube('Empty illuminated scoreboard rail',(0,-.381,z),(1.07,.012,.022),'white_steel',.003,2)
 star(0,-.393,1.34,.087,'porcelain')
 for x in [-.36,.36]:cube('Neutral status panel',(x,-.391,1.05),(.25,.012,.064),'screen_glow',.006)
 cube('Analog timer pale face',(1.35,-.255,1.25),(1.08,.16,.79),'porcelain',.055,4)
 for x in [1.12,1.58]:
  disc('Recessed timer dial frame',x,-.351,1.34,.183,.030,'clinic_blue',32)
  disc('Ivory timer dial',x,-.375,1.34,.152,.022,'clinic_white',32)
  for i in range(8):
   ang=i*math.tau/8;cube('Timer index',(x+.121*math.cos(ang),-.390,1.34+.121*math.sin(ang)),(.017,.012,.017),'clinic_blue',.002,2)
  cube('Timer pointer',(x,-.407,1.39),(.023,.012,.103),'clinic_blue',.003,2)
  cube('Timer hour pointer',(x+.036,-.407,1.34),(.072,.012,.020),'clinic_blue',.003,2)
 for x in [1.12,1.58]:cube('Analog timer label',(x,-.354,1.02),(.26,.012,.041),'steel',.004,2)
 cube('Staff operation narrow ledge',(0,-.32,.58),(3.65,.40,.17),'clinic_white',.075,4)
 for x in [-1.3,-.87,.87,1.3]:cube('Score controller key',(x,-.37,.692),(.25,.22,.04),'clinic_blue',.028)

def time_archive():
 begin('northstar_time_archive_portal')
 cube('Time archive plinth',(0,0,.105),(3.6,1.18,.20),'shadow',.068,3)
 cube('Gold-lined stepped base',(0,0,.28),(3.5,1.10,.20),'archive_gold',.065,3)
 for x in [-1.38,1.38]:cube('Archive machined upright',(x,.10,.91),(.34,.80,1.29),'clinic_teal',.095,4)
 cube('Rear archive chamber',(0,.17,1.06),(2.31,.63,1.68),'clinic_shadow',.14,5)
 # Physical circular archive port assembled from nested rings and keyed bezel.
 disc('Portal core recessed blue glass',0,-.19,1.08,.71,.070,'glass_blue',48)
 ring('Outer stepped gold bezel',0,-.31,1.08,.80,.092,'archive_gold')
 ring('Inner polished gold bezel',0,-.401,1.08,.68,.055,'archive_light')
 ring('Recessed annular data edge',0,-.397,1.08,.54,.023,'score_blue')
 for j in range(12):
  a=math.tau*j/12;x=.66*math.cos(a);z=1.08+.66*math.sin(a)
  disc('Archive phase marker',x,-.454,z,.034,.022,'porcelain' if j%3==0 else 'cyan_line',10)
 star(0,-.243,1.08,.26,'screen_glow')
 for x in [-1.30,1.30]:
  meter(x,-.37,.86,.48,.40,'alert_yellow')
  disc('Archive calibration dial',x,-.39,.49,.103,.046,'archive_light',20)
 cube('Archive base indicator rail',(0,-.51,.35),(1.75,.15,.15),'clinic_teal',.035)
 for j in range(7):cube('Gold readiness lamp',(-.63+j*.21,-.595,.35),(.12,.022,.051),'alert_yellow',.010)

if '--only-trade' in args:
 trade();bpy.context.view_layer.update()
elif '--only-battle' in args:
 battle();bpy.context.view_layer.update()
else:
 heal();service();trade();battle();time_archive();bpy.context.view_layer.update()
# Share the checked static mesh exporter with the signature furniture library.
export_source=src.split('# Existing repository static furniture mesh encoding, split by true material.')[1].split('stats={name:export(name,col)')[0]
exec(compile(export_source,'static_furniture_export','exec'))
stats={name:export(name,col) for name,col in assets.items()};print('CLINIC_SUITE',json.dumps(stats),flush=True)
if '--only-trade' in args or '--only-battle' in args:sys.exit(0)
for name,col in assets.items():
 bpy.ops.object.select_all(action='DESELECT')
 for obj in col.objects:obj.select_set(True)
 bpy.ops.export_scene.gltf(filepath=str(out/f'{name}.glb'),export_format='GLB',use_selection=True,export_apply=True)
for name,offset in [('northstar_healing_station',(-3.1,1.7,0)),('northstar_care_service_counter',(-3.2,-.9,0)),('northstar_trade_exchange',(1.45,1.6,0)),('northstar_battle_score_gallery',(1.45,-1.05,0)),('northstar_time_archive_portal',(-.7,-3.7,0))]:
 for obj in assets[name].objects:obj.location+=Vector(offset)
begin('Preview studio only');cube('Studio platform',(0,0,-.17),(24,24,.28),'clinic_teal',.025)
scene=bpy.context.scene;scene.world.color=(.16,.22,.26)
for loc,energy,size,col in [((-7,-8,10),1950,6,(1,.88,.76)),((5,-2,9),1450,6,(.68,.84,1)),((2,7,8),1950,6,(1,.96,.83))]:
 bpy.ops.object.light_add(type='AREA',location=loc);o=bpy.context.object;o.data.energy=energy;o.data.shape='DISK';o.data.size=size;o.data.color=col;o.rotation_euler=(Vector((0,0,1))-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add(location=(9,-15,13));o=bpy.context.object;o.rotation_euler=(Vector((-.5,-.8,1.0))-o.location).to_track_quat('-Z','Y').to_euler();o.data.type='ORTHO';o.data.ortho_scale=13.7;scene.camera=o
scene.render.engine='CYCLES';scene.cycles.samples=24;scene.cycles.use_denoising=True;scene.render.resolution_x=1550;scene.render.resolution_y=1350;scene.render.resolution_percentage=100;scene.render.image_settings.file_format='PNG';scene.render.filepath=str(out/'northstar-clinic-suite.png');scene.view_settings.view_transform='AgX'
bpy.ops.wm.save_as_mainfile(filepath=str(out/'northstar-clinic-suite.blend'),compress=True)
if '--skip-preview'not in args:bpy.ops.render.render(write_still=True)
