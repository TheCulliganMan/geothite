"""Original Minnesota clinical research, precision manufacturing and river
heritage fixtures. Real Blender models calibrated to inspected native rooms."""
from pathlib import Path
source=Path(__file__).with_name('build-northstar-signature-interiors.py').read_text()
clinic=Path(__file__).with_name('build-northstar-clinic-suite.py').read_text()
# Only import the shared modeling helpers. A renamed entry point must
# never run the clinic exports inside another collection's scene.
exec(compile(clinic[:clinic.index('def service():')],str(Path(__file__)),'exec'))
for n,col in {'steel_dark':(.13,.23,.27),'clinical_linen':(.74,.83,.84),'cot_teal':(.10,.45,.47),'test_grey':(.46,.57,.60),'manufacture_cyan':(.15,.53,.60),'polymer':(.73,.83,.81),'warning_gold':(.91,.62,.13),'copper_wire':(.61,.29,.12),'wood_dark':(.21,.095,.042),'wood_honey':(.55,.31,.13),'wood_lite':(.75,.51,.25),'museum_glass':(.14,.38,.40),'heritage_paper':(.89,.79,.60),'map_water':(.15,.47,.60),'map_green':(.36,.52,.25),'iron_old':(.24,.28,.28),'bark':(.34,.18,.08),'log_end':(.70,.43,.19)}.items():
 m=bpy.data.materials.new(n);m.diffuse_color=(*col,1.);m.use_nodes=True;p=m.node_tree.nodes.get('Principled BSDF');p.inputs['Base Color'].default_value=(*col,1.);p.inputs['Roughness'].default_value=.33 if n in ('steel_dark','test_grey','iron_old','museum_glass') else .56;p.inputs['Metallic'].default_value=.50 if n in ('steel_dark','test_grey','iron_old') else 0;materials[n]=m

def worktop(w=3.0,d=1.0):
 for x in [-w*.43,w*.43]:
  for y in [-d*.36,d*.36]:cube('Steel tube bench leg',(x,y,.45),(.12,.12,.90),'steel_dark',.028,3)
 cube('Bench steel lower brace',(0,.28,.27),(w*.88,.10,.11),'test_grey',.02)
 cube('Solid antistatic worktop',(0,0,.94),(w,d,.17),'porcelain',.06,4)
 cube('Teal instrument fascia',(0,-d*.44,.81),(w*.94,.11,.15),'clinic_teal',.035)
def ecg():
 begin('minnesota_ecg_research_bench');worktop(3.2,1.08)
 cube('Monitor tilt base',(-.74,.15,1.12),(.56,.43,.11),'test_grey',.05,3)
 cube('Monitor support',(-.74,.22,1.38),(.13,.16,.46),'steel_dark',.025)
 meter(-.74,.16,1.71,1.25,.66)
 # Independent low-amplitude test generator, electrode terminals and leads.
 cube('Portable clinical signal instrument',(.55,.12,1.16),(1.1,.58,.27),'clinic_white',.07,4)
 meter(.55,-.20,1.19,.82,.20)
 for j,col in enumerate(['clinic_red','clinic_blue','alert_yellow','screen_glow']):
  x=.17+j*.24;disc('Electrode lead jack',x,-.245,1.10,.043,.030,col,16)
  pts=[(x,-.267,1.10),(x,-.39,1.10),(x+.11,-.50,1.04),(x+.17,-.28,1.035)]
  curve('Color-coded test lead',pts,.014,col)
  ball('Electrode suction contact',(x+.17,-.28,1.045),(.065,.042,.018),'white_steel')
 cube('Flat test paperwork',(-1.15,-.27,1.045),(.52,.31,.028),'paper',.012)
 for j in range(4):cube('Printed trace on paper',(-1.14,-.36+j*.05,1.061),(.38,.011,.004),'ink',.001)
def cot():
 begin('minnesota_adjustable_patient_cot')
 cube('Rolling low chassis',(0,0,.22),(2.68,.85,.14),'steel_dark',.055,3)
 for x in [-1.22,1.22]:
  for y in [-.36,.36]:
   rod('Metal castor support',(x,y,.10),(x,y,.24),.045,'white_steel')
   bpy.ops.mesh.primitive_cylinder_add(vertices=24,radius=.105,depth=.075,location=(x,y,.11),rotation=(math.pi/2,0,0));o=put(bpy.context.object,'Rubber castor wheel','rubber');bevel(o,.013,2)
 for x in [-.72,.72]:
  rod('Powered lift scissor strut',(x-.30,-.33,.28),(x+.24,-.33,.67),.064,'white_steel')
  rod('Powered lift scissor strut',(x+.30,.33,.28),(x-.24,.33,.67),.064,'white_steel')
 cube('Independent bed support platform',(0,0,.72),(2.84,.98,.18),'clinic_teal',.08,4)
 cube('Wipe-clean clinical mattress',(0,0,.89),(2.72,.91,.23),'cot_teal',.10,5)
 cube('Clean folded sheet',(.38,0,1.02),(1.64,.79,.095),'clinical_linen',.05,4)
 cube('Raised head pillow',(-.98,0,1.05),(.49,.73,.15),'porcelain',.08,4)
 for x in [-1.38,1.38]:
  for y in [-.40,.40]:rod('Patient safety board stem',(x,y,.48),(x,y,1.23),.039,'white_steel')
  cube('Rounded patient head/foot safety board',(x,0,1.14),(.11,.88,.33),'clinic_white',.065,4)
 for y in [-.48,.48]:
  for x in [-.42,.46]:rod('Folded side safety rail',(x,y,.84),(x,y,1.08),.035,'white_steel')
  rod('Continuous patient guard rail',(-.42,y,1.08),(.46,y,1.08),.04,'white_steel')
def tester():
 begin('minnesota_precision_test_bench');worktop(3.2,1.14)
 cube('Bench dielectric enclosure',(-.66,.10,1.47),(1.31,.77,.86),'clinic_white',.08,4)
 cube('Recessed dark fixture chamber',(-.66,-.31,1.47),(1.07,.08,.61),'glass_blue',.065,3)
 cube('Fixture clamp bed',(-.66,-.38,1.24),(.88,.18,.10),'steel_dark',.04)
 for x in [-1.0,-.34]:rod('Fixture screw spindle',(x,-.40,1.25),(x,-.40,1.61),.044,'white_steel')
 cube('Test controller housing',(.71,.15,1.47),(1.24,.77,.86),'test_grey',.075,4)
 meter(.71,-.25,1.63,1.03,.42)
 for j in range(4):disc('Physical instrument selector',.34+j*.24,-.31,1.27,.073,.055,'white_steel' if j%2 else 'clinic_blue',20)
 cube('Small test component tray',(.61,-.42,1.045),(.83,.25,.05),'rubber',.025)
 for x in [.33,.56,.79]:cube('Small unbranded diagnostic component',(x,-.42,1.09),(.16,.15,.055),'polymer',.013)
def fab():
 begin('minnesota_cleanroom_assembly_line')
 cube('Cleanroom machine raised frame',(0,0,.12),(4.64,1.11,.24),'steel_dark',.06,4)
 cube('Sealed precision assembly cabinet',(-1.17,.04,.72),(2.23,1.03,1.07),'clinic_white',.11,4)
 cube('Machine glazed front aperture',(-1.17,-.51,1.20),(1.89,.13,1.01),'glass_blue',.10,4)
 # Real gantry/spindles behind an open dark access reveal; no fake glued icon.
 cube('Linear gantry bar',(-1.17,-.61,1.54),(1.56,.08,.13),'white_steel',.022)
 for x in [-1.77,-.57]:cube('Gantry support column',(x,-.60,1.20),(.12,.10,.72),'white_steel',.025)
 cube('Robot tool carriage',(-1.17,-.68,1.43),(.35,.25,.17),'manufacture_cyan',.04)
 rod('Precision tool axis',(-1.17,-.73,1.42),(-1.17,-.73,1.08),.044,'white_steel')
 cube('Component assembly nest',(-1.17,-.65,.98),(1.31,.32,.13),'steel_dark',.04)
 cube('Control mast',(-2.05,.13,1.73),(.31,.45,.59),'clinic_teal',.045)
 meter(-2.05,-.11,1.84,.51,.32)
 for x in [-2.20,-.14]:
  cube('Machine crown structural return',(x,.09,1.49),(.16,.88,.53),'clinic_white',.05,3)
 cube('Machine rear panel',(-1.17,.49,1.50),(1.97,.14,.55),'clinic_white',.045)
 cube('Machine crown hood',(-1.17,.06,1.86),(2.31,1.09,.24),'clinic_white',.10,4)
 cube('Integrated stainless conveyor carrier',(1.15,0,.67),(2.34,.85,.23),'test_grey',.055,3)
 for y in [-.43,.43]:
  cube('Conveyor side guard',(1.15,y,.82),(2.35,.12,.20),'clinic_teal',.035)
 for j in range(11):
  x=.14+j*.21;rod('Conveyor roller',(x,-.33,.81),(x,.33,.81),.061,'white_steel',14)
 for x in [.46,1.22,1.96]:
  cube('Medical component pallet',(x,0,.90),(.32,.47,.08),'polymer',.045)
  cube('Sterile part shell',(x,0,.98),(.23,.34,.09),'clinic_white',.035)
  cube('Tiny traceability identification',(x,-.16,1.03),(.14,.075,.012),'clinic_teal',.007)
 for x in [.22,2.08]:
  for y in [-.33,.33]:cube('Machine conveyor support',(x,y,.37),(.16,.16,.60),'steel_dark',.03)
 cube('Stack light base',(-.24,.32,2.02),(.18,.18,.14),'rubber',.03)
 for z,col in [(2.12,'screen_glow'),(2.23,'alert_yellow'),(2.34,'clinic_red')]:
  lathe('Stack light lens',(-.24,.32,z),[(.065,0),(.075,.015),(.075,.09),(.065,.10)],col,16)
def case_base():
 cube('Museum solid oak plinth',(0,0,.17),(2.80,1.23,.33),'wood_dark',.065,3)
 cube('Museum ochre display cabinet',(0,0,.48),(2.68,1.15,.40),'wood_honey',.060,3)
 cube('Display upper shelf',(0,0,.72),(2.81,1.28,.13),'wood_lite',.045,3)
 # Glazed display represented by real brass/slender mullions and an open
 # clear top silhouette; mesh runtime has no transparent glass blending.
 for x in [-1.30,1.30]:
  for y in [-.57,.57]:rod('Thin display frame upright',(x,y,.78),(x,y,1.48),.028,'antique_brass',12)
 for y in [-.57,.57]:rod('Display top frame',(-1.3,y,1.48),(1.3,y,1.48),.030,'antique_brass')
 for x in [-1.30,1.30]:rod('Display top frame',(x,-.57,1.48),(x,.57,1.48),.03,'antique_brass')
 cube('Small object provenance label',(0,-.59,.53),(.94,.055,.17),'heritage_paper',.013)
 for j in range(2):cube('Printed accession catalogue entry',(0,-.622,.56-j*.055),(.70,.008,.013),'ink',.002)
def logging():
 begin('minnesota_logging_heritage_exhibit');case_base()
 for x in [-.58,.58]:
  for y in [-.21,.21]:
   rod('Northwoods cut timber demonstrator',(x-.37,y,.86),(x+.37,y,.86),.14,'bark',18)
   bpy.ops.mesh.primitive_cylinder_add(vertices=20,radius=.127,depth=.020,location=(x+.376,y,.86),rotation=(0,math.pi/2,0));put(bpy.context.object,'Actual cut timber endgrain','log_end')
   bpy.ops.mesh.primitive_torus_add(major_segments=20,minor_segments=6,major_radius=.079,minor_radius=.008,location=(x+.389,y,.86),rotation=(0,math.pi/2,0));put(bpy.context.object,'End grain annual ring','bark')
 # Original museum hand tools as display objects, not usable real weapon plans.
 rod('Historic tool handle',(-.85,.34,.84),(.40,.34,1.10),.045,'wood_honey')
 cube('Museum tool head',(.43,.34,1.09),(.25,.10,.20),'iron_old',.04)
 for x in [-.63,.63]:
  cube('Object caption panel',(x,-.32,.805),(.55,.23,.026),'heritage_paper',.015)
  for j in range(3):cube('Caption line',(x,-.39+j*.05,.821),(.41,.009,.004),'ink',.001)
def mill():
 begin('minnesota_mill_heritage_exhibit');case_base()
 for x in [-.89,.89]:
  cube('Scale mill timber base',(x,.04,.84),(.52,.76,.10),'wood_honey',.025)
  cube('Timber scale frame',(x,.33,1.11),(.51,.21,.49),'wood_dark',.030)
 # A scale historic mill wheel and shaft mounted behind a label.
 rod('Scale mill axle',(-.72,.00,1.09),(.72,.00,1.09),.06,'iron_old')
 ring('Historic scale mill rim',0,-.06,1.14,.29,.046,'wood_honey')
 for j in range(8):
  a=math.tau*j/8;rod('Wheel spoke',(0,-.06,1.14),(.27*math.cos(a),-.06,1.14+.27*math.sin(a)),.029,'wood_dark')
 for x in [-.58,.58]:cube('Mill model caption panel',(x,-.33,.81),(.56,.25,.035),'heritage_paper',.02)
def library():
 begin('minnesota_river_archive_desk')
 for x in [-.95,.95]:
  for y in [-.36,.36]:
   lathe('Turned oak archive desk leg',(x,y,0),[(.065,0),(.073,.10),(.047,.19),(.065,.40),(.060,.62),(.085,.85)],'wood_dark',12)
 cube('Warm oak archival apron',(0,0,.86),(2.04,.89,.24),'wood_honey',.035,3)
 for x in [-.52,.52]:
  cube('Inset archive drawer',(x,-.46,.86),(.87,.10,.17),'wood_dark',.026)
  rod('Archive drawer brass pull',(x-.10,-.53,.86),(x+.10,-.53,.86),.022,'antique_brass')
 # Warm oak veneer on an archival reader rather than the clinical finish.
 cube('Oak archival reading top',(0,0,1.05),(2.28,1.05,.12),'wood_honey',.05,3)
 cube('Raised sloping atlas board',(0,.05,1.18),(1.68,.83,.16),'wood_dark',.045,3)
 cube('Unfolded parchment survey map',(0,.03,1.275),(1.52,.69,.033),'heritage_paper',.012)
 pts=[(-.63,-.23,1.295),(-.40,-.10,1.295),(-.10,-.17,1.295),(.06,.02,1.295),(.25,.07,1.295),(.41,-.03,1.295),(.67,.21,1.295)]
 curve('Raised winding river route',pts,.025,'map_water')
 for x,y in [(-.51,.16),(-.26,.20),(.36,.17),(.51,-.20),(.05,-.24)]:
  ball('Forest survey symbol',(x,y,1.295),(.045,.04,.010),'map_green')
 cube('Archived folio book',(.88,.10,1.14),(.26,.59,.10),'book_red',.025)
ecg();cot();tester();fab();logging();mill();library();bpy.context.view_layer.update()
export_source=source.split('# Existing repository static furniture mesh encoding, split by true material.')[1].split('stats={name:export(name,col)')[0]
exec(compile(export_source,'static_furniture_export','exec'))
stats={name:export(name,col) for name,col in assets.items()};print('MINNESOTA_FIELD_SUITE',json.dumps(stats),flush=True)
for name,col in assets.items():
 bpy.ops.object.select_all(action='DESELECT')
 for obj in col.objects:obj.select_set(True)
 bpy.ops.export_scene.gltf(filepath=str(out/f'{name}.glb'),export_format='GLB',use_selection=True,export_apply=True)
for name,offset in [('minnesota_ecg_research_bench',(-4.0,2.8,0)),('minnesota_adjustable_patient_cot',(0,2.8,0)),('minnesota_precision_test_bench',(4.0,2.8,0)),('minnesota_cleanroom_assembly_line',(-2,0,0)),('minnesota_logging_heritage_exhibit',(3,0,0)),('minnesota_mill_heritage_exhibit',(-2.2,-2.7,0)),('minnesota_river_archive_desk',(2.2,-2.7,0))]:
 for obj in assets[name].objects:obj.location+=Vector(offset)
begin('Review studio only');cube('Studio platform',(0,0,-.17),(24,24,.28),'clinic_teal',.025)
scene=bpy.context.scene;scene.world.color=(.17,.20,.22)
for loc,energy,size,col in [((-7,-8,10),1950,6,(1,.87,.73)),((5,-2,9),1450,6,(.78,.88,1)),((2,7,8),1950,6,(1,.96,.83))]:
 bpy.ops.object.light_add(type='AREA',location=loc);o=bpy.context.object;o.data.energy=energy;o.data.shape='DISK';o.data.size=size;o.data.color=col;o.rotation_euler=(Vector((0,0,1))-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add(location=(9,-16,14));o=bpy.context.object;o.rotation_euler=(Vector((0,0,1.0))-o.location).to_track_quat('-Z','Y').to_euler();o.data.type='ORTHO';o.data.ortho_scale=14.3;scene.camera=o
scene.render.engine='CYCLES';scene.cycles.samples=24;scene.cycles.use_denoising=True;scene.render.resolution_x=1700;scene.render.resolution_y=1350;scene.render.resolution_percentage=100;scene.render.image_settings.file_format='PNG';scene.render.filepath=str(out/'minnesota-medical-heritage-suite.png');scene.view_settings.view_transform='AgX'
bpy.ops.wm.save_as_mainfile(filepath=str(out/'minnesota-medical-heritage-suite.blend'),compress=True)
if '--skip-preview'not in args:bpy.ops.render.render(write_still=True)
