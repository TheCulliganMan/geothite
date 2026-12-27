"""Original compact alloy wind-tunnel turbine for St Cloud Airworks gym."""
from pathlib import Path
source=Path(__file__).with_name('build-northstar-signature-interiors.py').read_text()
arch=Path(__file__).with_name('build-northstar-architecture-suite.py').read_text()
exec(compile(arch.split('def champion():')[0],str(Path(__file__)),'exec'))
for n,col in {'air_alloy':(.37,.49,.57),'air_blue':(.12,.23,.34),'air_dark':(.045,.075,.12),'air_blade':(.56,.68,.72),'air_copper':(.68,.32,.15),'air_warning':(.89,.59,.18),'air_glass':(.10,.58,.66)}.items():
 m=bpy.data.materials.new(n);m.diffuse_color=(*col,1);m.use_nodes=True;p=m.node_tree.nodes.get('Principled BSDF')
 p.inputs['Base Color'].default_value=(*col,1.);p.inputs['Roughness'].default_value=.36;p.inputs['Metallic'].default_value=.72 if n in ('air_alloy','air_blade','air_copper')else .0
 materials[n]=m
begin('northstar_gym_airworks_turbine')
cube('Bolted mounting skid',(0,0,.13),(3.85,3.76,.26),'air_dark',.07,2)
cube('Single twin-channel turbine casing',(0,.27,.94),(3.56,2.71,1.40),'air_blue',.15,3)
cube('Steel service collar',(0,.27,1.70),(3.68,2.81,.25),'air_alloy',.09,3)
for x in [-.86,.86]:
 # Twin round, ducted wind heads high enough to be visible from directly overhead.
 lathe('Machined intake rim',(x,.43,1.86),[(.76,0),(.78,.07),(.78,.12),(.65,.16),(.59,.10),(.59,0)],'air_alloy',24)
 lathe('Recessed deep fan throat',(x,.43,1.84),[(.59,0),(.59,.025),(0,.025)],'air_dark',24)
 for j in range(7):
  a=j*math.tau/7
  obj=cube('Swept impeller blade',(x+.31*math.cos(a),.43+.31*math.sin(a),1.91),(.51,.20,.065),'air_blade',.025,2)
  obj.rotation_euler.z=a-.54
 lathe('Machined rotor hub',(x,.43,1.94),[(.16,0),(.21,.05),(.20,.12),(.12,.20),(0,.21)],'air_copper',20)
 for j in range(4):
  a=j*math.tau/4
  rod('Protective cable guard',(x+.62*math.cos(a),.43+.62*math.sin(a),2.08),(x+.21*math.cos(a),.43+.21*math.sin(a),2.08),.036,'air_alloy',10)
 # Each front outlet has realistic louver geometry.
 cube('Outlet aperture',(x,-1.12,.85),(1.47,.055,1.02),'air_dark',.06)
 for j in range(6):cube('Outlet louver',(x,-1.17,.43+j*.15),(1.34,.13,.055),'air_alloy',.012)
cube('Independently serviceable control raceway',(0,-1.48,.28),(3.50,.64,.45),'air_alloy',.05,2)
cube('Control raceway screen carrier',(0,-1.48,.36),(3.24,.56,.13),'air_dark',.035)
for x in [-1.20,-.4,.4,1.2]:
 cube('Individual service hatch',(x,-1.48,.46),(.57,.49,.09),'air_blue',.03,2)
 cube('Airworks warning stripe',(x,-1.48,.52),(.32,.045,.022),'air_warning',.005)
for x in [-1.65,1.65]:
 rod('Copper service line',(x,.89,.30),(x,.89,1.48),.055,'air_copper',12)
bpy.context.view_layer.update()
export_source=source.split('# Existing repository static furniture mesh encoding, split by true material.')[1].split('stats={name:export(name,col)')[0]
exec(compile(export_source,'static_furniture_export','exec'))
stats={name:export(name,col) for name,col in assets.items()};print('AIRWORKS_TURBINE',json.dumps(stats),flush=True)
for name,col in assets.items():
 bpy.ops.object.select_all(action='DESELECT')
 for obj in col.objects:obj.select_set(True)
 bpy.ops.export_scene.gltf(filepath=str(out/f'{name}.glb'),export_format='GLB',use_selection=True,export_apply=True)
bpy.ops.wm.save_as_mainfile(filepath=str(out/'northstar-gym-airworks.blend'),compress=True)
