"""Original compact switchyard apparatus. Export canonical mesh assets via Blender CPU."""
from pathlib import Path
source=Path(__file__).with_name('build-northstar-signature-interiors.py').read_text()
arch=Path(__file__).with_name('build-northstar-architecture-suite.py').read_text()
exec(compile(arch.split('def champion():')[0],str(Path(__file__)),'exec'))
for n,col in {'sub_steel':(.25,.33,.41),'sub_enamel':(.14,.20,.31),'sub_dark':(.039,.065,.09),'sub_copper':(.73,.32,.14),'sub_ivory':(.80,.79,.66),'sub_teal':(.17,.70,.74),'sub_warning':(.90,.60,.12)}.items():
 m=bpy.data.materials.new(n);m.diffuse_color=(*col,1);m.use_nodes=True;p=m.node_tree.nodes.get('Principled BSDF')
 p.inputs['Base Color'].default_value=(*col,1.);p.inputs['Roughness'].default_value=.43;p.inputs['Metallic'].default_value=.62 if n in ('sub_steel','sub_copper')else .0
 materials[n]=m

def transformer():
 begin('northstar_gym_substation_transformer')
 cube('Cast skid',(0,0,.11),(3.8,3.8,.22),'sub_dark',.07,2)
 cube('Single oil-filled transformer housing',(0,.25,.90),(3.0,2.43,1.38),'sub_enamel',.13,3)
 cube('Flanged top cover',(0,.25,1.64),(3.16,2.57,.17),'sub_steel',.06,2)
 for x in [-1.58,1.58]:
  for j in range(7):
   cube('Cooling fin',(x,-.76+j*.31,.90),(.46,.11,1.22),'sub_steel',.025)
 for x in [-.95,0,.95]:
  lathe('Glazed porcelain bushing',(x,.48,1.73),[(.19,0),(.23,.09),(.17,.17),(.24,.22),(.17,.29),(.24,.34),(.17,.41),(.24,.46),(.16,.54),(.15,.70),(0,.70)],'sub_ivory',16)
  rod('Copper terminal',(x,.48,2.42),(x,.48,2.60),.12,'sub_copper',12)
 # Pole to pole horizontal conductors, all wholly over blocked core.
 rod('Copper bus bar',(-1.1,.48,2.6),(1.1,.48,2.6),.085,'sub_copper',12)
 cube('Front inspection panel',(0,-1.02,.91),(2.24,.10,.84),'sub_dark',.065,3)
 for x in [-.54,.54]:
  cube('Flush status slot',(x,-1.09,1.12),(.66,.06,.20),'sub_teal',.045)
 cube('Cable duct',(0,-1.49,.33),(3.4,.65,.40),'sub_steel',.055,2)
 for x in [-1.25,-.42,.42,1.25]:
  cube('Duct quick release cover',(x,-1.49,.555),(.76,.54,.05),'sub_dark',.018)
  cube('Marker',(x,-1.49,.59),(.29,.045,.022),'sub_warning',.006)
def exhaust():
 begin('northstar_gym_substation_exhaust')
 cube('Recess surround',(0,0,.18),(3.82,3.82,.36),'sub_steel',.08,3)
 cube('Fan well dark interior',(0,0,.37),(3.28,3.28,.09),'sub_dark',.035)
 for x in [-.81,.81]:
  lathe('Ring around rotor',(x,0,.43),[(.71,0),(.73,.07),(.62,.12),(.56,.12),(.56,0)],'sub_steel',20)
  for j in range(6):
   a=j*math.tau/6
   obj=cube('Guarded rotor blade',(x+.29*math.cos(a),.29*math.sin(a),.48),(.49,.20,.055),'sub_enamel',.011)
   obj.rotation_euler.z=a+.68
  lathe('Rotor hub',(x,0,.55),[(.19,0),(.18,.08),(.12,.14),(0,.15)],'sub_steel',16)
 for j in range(9):
  rod('Load-bearing guard railing',(-1.60,-1.40+j*.35,.75),(1.60,-1.40+j*.35,.75),.053,'sub_steel',10)
 for x in [-1.60,1.60]:
  rod('Crossbar',(x,-1.60,.77),(x,1.60,.77),.066,'sub_warning',10)
transformer();exhaust();bpy.context.view_layer.update()
export_source=source.split('# Existing repository static furniture mesh encoding, split by true material.')[1].split('stats={name:export(name,col)')[0]
exec(compile(export_source,'static_furniture_export','exec'))
stats={name:export(name,col) for name,col in assets.items()};print('SUBSTATION_HARDWARE',json.dumps(stats),flush=True)
for name,col in assets.items():
 bpy.ops.object.select_all(action='DESELECT')
 for obj in col.objects:obj.select_set(True)
 bpy.ops.export_scene.gltf(filepath=str(out/f'{name}.glb'),export_format='GLB',use_selection=True,export_apply=True)
bpy.ops.wm.save_as_mainfile(filepath=str(out/'northstar-gym-substation.blend'),compress=True)
