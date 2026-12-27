"""Original Northstar operations hardware. Authored with Blender, CPU export only.
Editable .blend and .glb are retained outside runtime; native JSON is fitted
into the exact source cabinet/evidence footprints by the room renderer.
"""
from pathlib import Path
source=Path(__file__).with_name('build-northstar-signature-interiors.py').read_text()
arch=Path(__file__).with_name('build-northstar-architecture-suite.py').read_text()
exec(compile(arch.split('def champion():')[0],str(Path(__file__)),'exec'))
for n,col in {'plant_steel':(.30,.38,.41),'plant_enamel':(.12,.29,.31),'plant_dark':(.052,.092,.115),'plant_glass':(.055,.17,.19),'plant_lamp':(.16,.72,.66),'plant_orange':(.90,.49,.14),'plant_copper':(.57,.26,.11),'plant_cream':(.78,.79,.69),'plant_rubber':(.07,.09,.10)}.items():
 m=bpy.data.materials.new(n);m.diffuse_color=(*col,1);m.use_nodes=True;p=m.node_tree.nodes.get('Principled BSDF')
 p.inputs['Base Color'].default_value=(*col,1.);p.inputs['Roughness'].default_value=.40 if n in ('plant_steel','plant_copper')else .61
 p.inputs['Metallic'].default_value=.66 if n in ('plant_steel','plant_copper')else .0
 if n=='plant_lamp':p.inputs['Emission Color'].default_value=(*col,1.);p.inputs['Emission Strength'].default_value=.38
 materials[n]=m

def panel_meter(x,y,z,w,h,variant):
 cube('Machined instrument bezel',(x,y,z),(w,.15,h),'plant_rubber',.055,3)
 cube('Recessed glass',(x,y-.089,z),(w-.12,.024,h-.12),'plant_glass',.025)
 if variant==0:
  points=[(x+w*t,y-.104,z+h*v) for t,v in [(-.40,0),(-.27,0),(-.20,.23),(-.12,-.16),(-.03,.12),(.05,-.18),(.16,.18),(.25,0),(.40,0)]]
  curve('Data trace',points,.012,'plant_lamp')
 else:
  for i,v in enumerate([.32,.58,.44,.77,.62]):
   cube('Actual raised monitor bar',(x+w*(-.29+i*.145),y-.105,z-h*.30+h*v/2),(w*.09,.018,h*v*.62),'plant_lamp',.007)
 for i in range(3):cube('Status dot',(x-w*.32+i*w*.18,y-.107,z-h*.34),(w*.09,.018,.024),'plant_orange' if i==1 else 'plant_lamp',.005)

def workbench():
 begin('northstar_operations_control_desk')
 cube('Skirted load-bearing steel frame',(0,0,.12),(4.1,1.6,.24),'plant_dark',.07,3)
 for x in [-1.64,1.64]:
  cube('Steel pedestal',(x,.04,.67),(.71,1.40,1.1),'plant_enamel',.06,3)
  for j in range(3):
   cube('Recessed drawer face',(x,-.686,.34+j*.27),(.61,.065,.21),'plant_steel',.03,3)
   rod('Drawer pull',(x-.16,-.735,.34+j*.27),(x+.16,-.735,.34+j*.27),.021,'plant_rubber')
 cube('Integrated bevel steel console worktop',(0,0,1.24),(4.05,1.65,.20),'plant_steel',.065,4)
 cube('Recessed dark control deck',(0,-.05,1.356),(3.75,1.36,.045),'plant_dark',.040)
 for x in [-1.02,.78]:
  cube('Angled independent console housing',(x,.24,1.68),(1.39,.91,.65),'plant_enamel',.095,4)
  cube('Beveled monitor assembly',(x,.12,2.10),(1.19,.50,.79),'plant_dark',.085,4)
  panel_meter(x,-.16,2.10,1.02,.65,int(x>0))
  cube('Keyboard recessed into console',(x,-.43,1.402),(1.04,.53,.075),'plant_rubber',.04)
  for i in range(10):
   for j in range(3):cube('Individual key',(x-.43+i*.095,-.58+j*.14,1.454),(.075,.10,.025),'plant_cream',.006)
 for x in [-.2,.0,.2]:
  lathe('Machined switch',(x,-.55,1.38),[(.075,0),(.075,.06),(.04,.065),(.04,.12),(0,.12)],'plant_orange' if x==0 else 'plant_lamp',16)
 cube('Removable document tray',(1.72,-.23,1.39),(.48,.71,.075),'plant_steel',.03)
 cube('Paper work order',(1.72,-.25,1.446),(.37,.53,.016),'plant_cream',.006)
 for j in range(5):cube('Fine record rule',(1.72,-.43+j*.076,1.46),(.25,.009,.006),'plant_rubber',0)
 # Paired cable conduits under the desk, separated from knees.
 for x in [-1.0,.94]:rod('Conductors below console',(x,.51,.32),(x,.51,1.18),.085,'plant_copper',20)
 cube('Rear cable trough',(0,.60,.62),(2.5,.31,.26),'plant_dark',.04)

def cabinet():
 begin('northstar_operations_relay_column')
 cube('Foundation skid',(0,0,.11),(2.14,1.47,.22),'plant_dark',.06,3)
 cube('Cold rolled steel housing',(0,.045,1.53),(2.0,1.34,2.67),'plant_enamel',.105,4)
 cube('Top fan service cover',(0,.05,2.91),(2.08,1.41,.16),'plant_steel',.055,3)
 for x in [-.53,.53]:
  cube('Hinged front relay door',(x,-.662,1.59),(.91,.11,2.50),'plant_dark',.04,3)
  cube('Inset removable panel',(x,-.73,1.87),(.80,.045,1.47),'plant_steel',.035)
  panel_meter(x,-.769,2.07,.66,.55,int(x>0))
  for j in range(4):
   cube('Individual insulated fuse socket',(x-.24+j*.16,-.775,1.51),(.115,.07,.19),'plant_rubber',.016)
   cube('Relay state indicator',(x-.24+j*.16,-.821,1.56),(.055,.025,.055),'plant_lamp' if j!=2 else 'plant_orange',.006)
  for j in range(7):cube('Vent louver',(x,-.741,.48+j*.083),(.72,.065,.036),'plant_steel',.009)
  rod('Quarter-turn latch',(x+.28,-.82,1.14),(x+.28,-.82,1.39),.035,'plant_steel',16)
 for x in [-.62,0,.62]:
  rod('Top cable feed',(x,.42,2.92),(x,.42,3.19),.080,'plant_copper',20)
  ring('Cable gland',x,.42,3.00,.11,.025,'plant_steel',axis='up')
 for x in [-.73,.73]:
  cube('Numbered top rail',(x,-.67,2.80),(.42,.045,.10),'plant_orange',.009)
def isolator():
 begin('northstar_operations_isolator')
 cube('Bolted skid',(0,0,.10),(2.0,1.72,.20),'plant_dark',.065,3)
 cube('Sealed pressure body',(0,.05,.84),(1.85,1.51,1.28),'plant_enamel',.095,4)
 cube('Beveled inspection top',(0,.05,1.52),(1.97,1.62,.16),'plant_steel',.06,3)
 for x in [-.61,.0,.61]:
  lathe('Ceramic isolation stack',(x,.24,1.60),[(.12,0),(.16,.06),(.16,.13),(.09,.16),(.15,.19),(.15,.26),(.09,.30),(.11,.33),(0,.34)],'plant_cream',24)
  lathe('Copper terminal',(x,.24,1.93),[(.10,0),(.10,.07),(.075,.10),(0,.10)],'plant_copper',20)
 for x in [-.55,.55]:
  cube('Recessed hinged service face',(x,-.72,.83),(.76,.09,.98),'plant_dark',.045)
  for j in range(5):cube('Vertical grille slat',(x-.27+j*.135,-.784,.83),(.045,.05,.64),'plant_steel',.007)
 cube('Safety rail inset',(0,-.77,1.38),(1.38,.06,.09),'plant_orange',.012)
 for x in [-.81,.81]:
  for y in [-.65,.70]:lathe('Foot bolt',(x,y,.20),[(.08,0),(.08,.06),(0,.07)],'plant_steel',8)

workbench();cabinet();isolator();bpy.context.view_layer.update()
export_source=source.split('# Existing repository static furniture mesh encoding, split by true material.')[1].split('stats={name:export(name,col)')[0]
exec(compile(export_source,'static_furniture_export','exec'))
stats={name:export(name,col) for name,col in assets.items()};print('OPERATIONS_HARDWARE',json.dumps(stats),flush=True)
for name,col in assets.items():
 bpy.ops.object.select_all(action='DESELECT')
 for obj in col.objects:obj.select_set(True)
 bpy.ops.export_scene.gltf(filepath=str(out/f'{name}.glb'),export_format='GLB',use_selection=True,export_apply=True)
bpy.ops.wm.save_as_mainfile(filepath=str(out/'northstar-operations-hardware.blend'),compress=True)
