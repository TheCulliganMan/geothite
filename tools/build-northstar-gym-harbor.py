"""Original frozen harbor walls and recessed chute grilles for Duluth Gym."""
from pathlib import Path
source=Path(__file__).with_name('build-northstar-signature-interiors.py').read_text()
arch=Path(__file__).with_name('build-northstar-architecture-suite.py').read_text()
exec(compile(arch.split('def champion():')[0],str(Path(__file__)),'exec'))
for n,col in {'harbor_basalt':(.10,.19,.27),'harbor_strata':(.21,.32,.42),'harbor_ice':(.24,.55,.72),'harbor_blue':(.10,.35,.56),'harbor_frost':(.68,.87,.94),'harbor_steel':(.30,.47,.60),'harbor_dark':(.035,.075,.12),'harbor_brass':(.86,.56,.18)}.items():
 m=bpy.data.materials.new(n);m.diffuse_color=(*col,1.);m.use_nodes=True;p=m.node_tree.nodes.get('Principled BSDF')
 p.inputs['Base Color'].default_value=(*col,1.);p.inputs['Roughness'].default_value=.31 if n in ('harbor_ice','harbor_blue') else .70
 p.inputs['Metallic'].default_value=.55 if n=='harbor_steel' else 0.
 materials[n]=m

def faceted(name,cx,cy,z,rx,ry,h,phase,mat):
 rings=[]
 for j,(alt,scale,shift) in enumerate([(0,.92,0),(.20,1.,.02),(.72,.80,.12),(1.,.57,.19)]):
  for k in range(7):
   a=math.tau*k/7+phase
   r=1.+.13*math.sin(k*2.4+j*1.6+phase)
   rings.append((cx+rx*math.cos(a)*scale*r+shift*rx,cy+ry*math.sin(a)*scale*r,z+h*alt))
 faces=[]
 for j in range(3):
  for k in range(7):faces.append((j*7+k,j*7+(k+1)%7,(j+1)*7+(k+1)%7,(j+1)*7+k))
 faces.append(tuple(reversed(range(7))));faces.append(tuple(range(21,28)))
 data=bpy.data.meshes.new(name);data.from_pydata(rings,[],faces);data.update()
 obj=bpy.data.objects.new(name,data);active.objects.link(obj)
 obj.data.materials.append(materials[mat])
 # Distinct outer facets give real form and cold highlights instead of flat decals.
 obj.data.materials.append(materials['harbor_frost' if mat=='harbor_ice' else 'harbor_strata'])
 for face in data.polygons:
  face.material_index=1 if face.index%5==2 or face.index==len(data.polygons)-1 else 0
 return obj

begin('northstar_gym_ice_basalt_bank')
cube('Continuous bedrock footing',(0,0,.18),(3.9,3.9,.36),'harbor_basalt',.065,2)
for x,y,h,rx,ry,p in [(-1.08,-.77,.86,.66,.77,.13),(-.05,-.40,1.18,.76,.86,.59),(1.10,-.72,.94,.65,.79,1.20),(-.95,.69,1.46,.81,.77,2.1),(.28,.76,1.81,.87,.80,.53),(1.24,.65,1.25,.59,.79,1.32)]:
 faceted('Fractured basalt shoulder',x,y,.27,rx,ry,h,p,'harbor_basalt')
for x,y,h,rx,ry,p in [(-1.13,-.69,.61,.60,.69,.15),(-.09,-.44,.93,.73,.76,.21),(1.11,-.70,.69,.58,.66,.72),(-1.02,.61,1.08,.73,.69,1.21),(.22,.69,1.24,.80,.73,.53),(1.23,.63,.91,.52,.63,.19)]:
 faceted('Angled translucent-looking ice rind',x,y,.70,rx,ry,h,p,'harbor_ice')
for x,y,h in [(-.96,.35,1.77),(.20,.45,1.93),(1.22,.45,1.57)]:
 faceted('Crystalline frost cap',x,y,h,.38,.44,.18,.20,'harbor_ice')
begin('northstar_gym_ice_chute_grille')
cube('Recessed cold-channel surround',(0,0,.12),(3.86,3.86,.24),'harbor_dark',.07,2)
cube('Structural inset frame',(0,0,.25),(3.69,3.69,.18),'harbor_steel',.05,2)
cube('Deep grate inlet',(0,0,.36),(3.30,3.25,.08),'harbor_blue',.035)
for j in range(11):
 rod('Cold-channel drain bar',(-1.63,-1.49+j*.30,.46),(1.63,-1.49+j*.30,.46),.061,'harbor_steel',10)
for x in [-1.54,1.54]:
 rod('Grille longitudinal cross brace',(x,-1.62,.50),(x,1.62,.50),.084,'harbor_steel',12)
for x in [-1.52,1.52]:
 for y in [-1.52,1.52]:
  lathe('Recessed bronze bolt',(x,y,.50),[(.105,0),(.105,.07),(.07,.09),(0,.09)],'harbor_brass',8)
bpy.context.view_layer.update()
export_source=source.split('# Existing repository static furniture mesh encoding, split by true material.')[1].split('stats={name:export(name,col)')[0]
exec(compile(export_source,'static_furniture_export','exec'))
stats={name:export(name,col) for name,col in assets.items()};print('DULUTH_HARBOR',json.dumps(stats),flush=True)
for name,col in assets.items():
 bpy.ops.object.select_all(action='DESELECT')
 for obj in col.objects:obj.select_set(True)
 bpy.ops.export_scene.gltf(filepath=str(out/f'{name}.glb'),export_format='GLB',use_selection=True,export_apply=True)
bpy.ops.wm.save_as_mainfile(filepath=str(out/'northstar-gym-harbor.blend'),compress=True)

