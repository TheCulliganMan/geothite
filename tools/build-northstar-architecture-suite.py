"""Northstar sculpted architectural elevation, League forge and ICE plant.
Editable Blender/GLB proof and canonical static mesh exports.
"""
from pathlib import Path
source=Path(__file__).with_name('build-northstar-signature-interiors.py').read_text()
clinic=Path(__file__).with_name('build-northstar-clinic-suite.py').read_text()
# Only import the shared modeling helpers. A renamed entry point must
# never run the clinic exports inside another collection's scene.
exec(compile(clinic[:clinic.index('def service():')],str(Path(__file__)),'exec'))
for n,col in {'night_stone':(.105,.17,.24),'slate':(.25,.34,.41),'deep_blue':(.095,.23,.36),'storm_blue':(.24,.43,.57),'mist':(.49,.64,.70),'cold_white':(.79,.86,.86),'bronze':(.53,.31,.12),'gold':(.84,.60,.23),'iron_dark':(.092,.11,.13),'iron_grey':(.34,.40,.42),'iron_blue':(.15,.25,.31),'warm_stone':(.42,.27,.19),'brick':(.48,.23,.15),'fire':(.99,.42,.065),'hot':(1.,.79,.21),'coal':(.10,.075,.06),'ice_teal':(.12,.42,.46),'signal_green':(.22,.84,.62),'copper':(.66,.29,.14)}.items():
 m=bpy.data.materials.new(n);m.diffuse_color=(*col,1.);m.use_nodes=True;p=m.node_tree.nodes.get('Principled BSDF');p.inputs['Base Color'].default_value=(*col,1.);p.inputs['Roughness'].default_value=.35 if n in ('bronze','gold','iron_grey','copper') else .62;p.inputs['Metallic'].default_value=.62 if n in ('bronze','gold','iron_grey','copper') else .0
 if n in ('fire','hot','signal_green'):p.inputs['Emission Color'].default_value=(*col,1.);p.inputs['Emission Strength'].default_value=.35
 materials[n]=m

def relief(name,points,y,depth,mat):
 vs=[(x,y+d,z) for d in [-depth/2,depth/2] for x,z in points];n=len(points)
 fs=[tuple(range(n)),tuple(range(2*n-1,n-1,-1))]+[(j,(j+1)%n,(j+1)%n+n,j+n) for j in range(n)]
 me=bpy.data.meshes.new(name);me.from_pydata(vs,[],fs);me.update();o=bpy.data.objects.new(name,me);active.objects.link(o);me.materials.append(materials[mat]);return o

def champion():
 begin('northstar_champion_elevation')
 cube('Continuous cut stone wall',(0,.23,1.37),(6.4,.62,2.74),'night_stone',.10,4)
 cube('Stepped low marble base',(0,-.04,.18),(6.39,1.02,.36),'slate',.07,3)
 cube('Fine bronze lower cornice',(0,-.44,.38),(6.23,.12,.08),'bronze',.022)
 cube('Recessed blue enamel inset',(0,-.13,1.56),(5.91,.25,2.15),'deep_blue',.16,5)
 # Layered mountain panorama in actual shallow relief, not an image on box.
 for name,points,y,mat in [
 ('Northern sky', [(-2.82,.53),(-2.82,2.42),(2.82,2.42),(2.82,.53)],-.29,'storm_blue'),
 ('Distant ridge',[(-2.82,.56),(-2.82,1.04),(-2.15,1.62),(-1.61,1.28),(-.83,2.17),(-.10,1.31),(.56,1.82),(1.23,1.18),(2.08,1.97),(2.82,1.44),(2.82,.56)],-.37,'mist'),
 ('Near rocky shoreline',[(-2.82,.55),(-2.82,.78),(-2.04,1.06),(-1.26,.84),(-.51,1.45),(.14,.94),(.90,1.24),(1.72,.80),(2.82,1.25),(2.82,.55)],-.43,'night_stone')
 ]:relief(name,points,y,.075,mat)
 for x,z,s in [(-.83,2.17,.22),(.56,1.82,.15),(2.08,1.97,.20)]:
  relief('Ivory high rocky peak',[(x-s,z-s*.8),(x,z),(x+s,z-s*.8),(x+.04,z-s*.55)],-.421,.05,'cold_white')
 disc('Compass moon bezel',0,-.50,1.98,.35,.056,'bronze',40);disc('Compass moon recessed field',0,-.548,1.98,.303,.039,'deep_blue',40);star(0,-.575,1.98,.232,'gold')
 for z in [.49,2.65]:cube('Continuous gold inlay',(0,-.46,z),(6.11,.095,.048),'gold',.015)
 for x in [-3.04,3.04]:cube('Flush vertical edge trim',(x,-.29,1.51),(.10,.17,2.16),'bronze',.020)
 cube('Carved crown cornice',(0,.03,2.77),(6.50,.89,.20),'slate',.06,3)
 cube('Fine crown bevel',(0,-.34,2.80),(6.36,.22,.085),'gold',.025)

def kiln():
 begin('northstar_league_forge')
 cube('Load-bearing stone kiln podium',(0,0,.23),(3.6,1.93,.46),'warm_stone',.09,4)
 cube('Cast iron ash lip',(0,-.20,.50),(3.45,1.70,.14),'iron_grey',.045)
 # arch profile in individual mortar joints, visible masonry backs.
 cube('Masonry rear wall',(0,.55,1.33),(3.38,.48,1.56),'brick',.08)
 for x in [-1.43,1.43]:
  for j in range(4):cube('Individual fire brick',(x,-.18,.69+j*.32),(.52,1.35,.30),'brick' if j%2 else 'warm_stone',.042)
 for j in range(11):
  a=math.pi*j/10
  pts=[(r*math.cos(b),1.64+r*math.sin(b)) for r,b in [(1.16,a-.133),(1.43,a-.133),(1.43,a+.133),(1.16,a+.133)]]
  relief('Jointed arch voussoir',pts,-.34,.70,'brick' if j%2 else 'warm_stone')
 cube('Hearth fire bed',(0,-.26,.57),(2.58,1.04,.18),'coal',.045)
 for j in range(8):
  x=-1.03+j*.295;rod('Grate iron bar',(x,-.74,.69),(x,.36,.69),.044,'iron_grey')
  for k in range(2):
   y=-.43+k*.52;h=.42+((j*5+k*3)%7)*.067
   relief('Sculpted hearth flame',[(x-.13,.70),(x-.11,.89),(x+.02,.97+h),(x+.10,.96),(x+.16,.74)],y,.11,'fire')
   relief('Glowing inner flame',[(x-.075,.71),(x,.92+h*.56),(x+.075,.72)],y-.075,.05,'hot')
 cube('Continuous masonry crown backing',(0,.42,2.91),(3.38,.81,.60),'warm_stone',.075,3)
 cube('Industrial dark crown',(0,.25,3.19),(3.43,1.21,.20),'iron_dark',.07,3)
 for x in [-1.07,0,1.07]:cube('Flue cover',(x,.32,3.32),(.82,.82,.15),'iron_grey',.045)

def switchgear():
 begin('northstar_ice_switchgear')
 cube('Steel plant footing',(0,0,.12),(2.28,1.40,.24),'iron_dark',.075,3)
 cube('Enclosed high voltage gear',(0,.12,1.21),(2.14,1.20,2.05),'iron_blue',.10,4)
 cube('Pale top cable shroud',(0,.15,2.34),(2.26,1.28,.25),'iron_grey',.08,4)
 for x in [-.63,.63]:
  cube('Independent hinged switchboard door',(x,-.51,1.31),(.97,.14,1.84),'slate',.055,3)
  cube('Inset dark control panel',(x,-.60,1.68),(.77,.07,.63),'iron_dark',.035)
  meter(x,-.68,1.70,.58,.44,'signal_green')
  for j in range(3):
   cube('Switch input status',(x-.22+j*.22,-.664,1.23),(.12,.065,.09),'signal_green' if j!=1 else 'alert_yellow',.014)
  for j in range(6):cube('Bottom vent louver',(x,-.62,.48+j*.083),(.70,.065,.035),'iron_dark',.010)
  rod('Door latch',(x+.32,-.68,.80),(x+.32,-.68,1.08),.047,'iron_grey')
 for x in [-.77,-.30,.30,.77]:
  rod('Copper feed conductor',(x,.43,2.42),(x,.43,2.72),.105,'copper')
  ring('Conduit compression collar',x,.43,2.51,.124,.025,'iron_grey',axis='up')
 cube('Amber hazard stripe',(0,-.61,2.15),(2.02,.07,.09),'alert_yellow',.012)

champion();kiln();switchgear();bpy.context.view_layer.update()
export_source=source.split('# Existing repository static furniture mesh encoding, split by true material.')[1].split('stats={name:export(name,col)')[0]
exec(compile(export_source,'static_furniture_export','exec'))
stats={name:export(name,col) for name,col in assets.items()};print('ARCHITECTURAL_SUITE',json.dumps(stats),flush=True)
for name,col in assets.items():
 bpy.ops.object.select_all(action='DESELECT')
 for obj in col.objects:obj.select_set(True)
 bpy.ops.export_scene.gltf(filepath=str(out/f'{name}.glb'),export_format='GLB',use_selection=True,export_apply=True)
for name,offset in [('northstar_champion_elevation',(0,1.4,0)),('northstar_league_forge',(-2.1,-1.95,0)),('northstar_ice_switchgear',(2.0,-1.75,0))]:
 for obj in assets[name].objects:obj.location+=Vector(offset)
begin('Review studio only');cube('Studio platform',(0,0,-.17),(24,24,.28),'night_stone',.025)
scene=bpy.context.scene;scene.world.color=(.16,.22,.26)
for loc,energy,size,col in [((-7,-8,10),1950,6,(1,.88,.76)),((5,-2,9),1450,6,(.68,.84,1)),((2,7,8),1950,6,(1,.96,.83))]:
 bpy.ops.object.light_add(type='AREA',location=loc);o=bpy.context.object;o.data.energy=energy;o.data.shape='DISK';o.data.size=size;o.data.color=col;o.rotation_euler=(Vector((0,0,1))-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add(location=(8,-15,9));o=bpy.context.object;o.rotation_euler=(Vector((0,-.1,1.2))-o.location).to_track_quat('-Z','Y').to_euler();o.data.type='ORTHO';o.data.ortho_scale=10.5;scene.camera=o
scene.render.engine='CYCLES';scene.cycles.samples=24;scene.cycles.use_denoising=True;scene.render.resolution_x=1500;scene.render.resolution_y=1150;scene.render.resolution_percentage=100;scene.render.image_settings.file_format='PNG';scene.render.filepath=str(out/'northstar-architecture-suite.png');scene.view_settings.view_transform='AgX'
bpy.ops.wm.save_as_mainfile(filepath=str(out/'northstar-architecture-suite.blend'),compress=True)
if '--skip-preview'not in args:bpy.ops.render.render(write_still=True)
