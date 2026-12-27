"""Original Northstar Lake Superior lift tower. Blender 4.5 source.
blender -b --threads 4 --python tools/build-northstar-lift-tower.py -- target/northstar-lift
The GLB/BLEND are export/studio products; the game's static mesh encoding
preserves evaluated bevel geometry and actual material groups.
"""
import bpy, math, json, sys
from pathlib import Path
from mathutils import Vector
out=Path(sys.argv[sys.argv.index('--')+1]).resolve();out.mkdir(parents=True,exist_ok=True)
runtime=Path(__file__).resolve().parents[1]/'crates/crystal-voxel-view/models/northstar_landmarks'
runtime.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
colors={'galvanized_frame':(.24,.35,.39),'flange':(.43,.52,.54),'gusset':(.19,.25,.28),'bolt':(.48,.49,.45),'rust':(.36,.20,.12),'wire':(.13,.16,.17),'bearing':(.16,.19,.20),'sheave':(.38,.46,.47),'concrete':(.47,.48,.44),'gold':(.81,.48,.10),'beacon':(.78,.10,.045),'navy':(.065,.14,.18)}
mats={}
for n,c in colors.items():
 m=bpy.data.materials.new(n);m.diffuse_color=(*c,1);m.use_nodes=True;p=m.node_tree.nodes.get('Principled BSDF');p.inputs['Base Color'].default_value=(*c,1);p.inputs['Metallic'].default_value=.65 if n not in ('concrete','beacon') else .0;p.inputs['Roughness'].default_value=.34 if n in ('bolt','sheave','flange') else .62
 if n=='beacon':p.inputs['Emission Color'].default_value=(*c,1);p.inputs['Emission Strength'].default_value=.5
 mats[n]=m
def put(o,name,m):
 o.name=name;o.data.materials.append(mats[m]);return o
def box(name,loc,dim,m,bev=.014):
 bpy.ops.mesh.primitive_cube_add(size=1,location=loc);o=put(bpy.context.object,name,m);o.dimensions=dim;bpy.ops.object.transform_apply(location=False,rotation=False,scale=True)
 if bev:
  mod=o.modifiers.new('Edge radius','BEVEL');mod.width=min(bev,min(dim)*.28);mod.segments=2;bpy.ops.object.modifier_apply(modifier=mod.name)
 return o
def beam(name,a,b,w,d,m):
 p,q=Vector(a),Vector(b);o=box(name,(p+q)*.5,(w,d,(q-p).length),m,.010);o.rotation_euler=(q-p).to_track_quat('Z','Y').to_euler();return o
def cylinder(name,a,b,r,m,verts=12):
 p,q=Vector(a),Vector(b);bpy.ops.mesh.primitive_cylinder_add(vertices=verts,radius=r,depth=(q-p).length,location=(p+q)*.5);o=put(bpy.context.object,name,m);o.rotation_euler=(q-p).to_track_quat('Z','Y').to_euler()
 for f in o.data.polygons:f.use_smooth=len(f.vertices)==4
 return o
# Bemidji heritage house: narrow two-storey interpretive Victorian timber
# building. Itasca: side-facing cedar and fieldstone trail gate.
kind=sys.argv[sys.argv.index('--')+2] if len(sys.argv)>sys.argv.index('--')+2 else 'heritage'
snow='snow' in sys.argv[sys.argv.index('--')+3:]
asset=('bemidji_heritage_house' if kind=='heritage' else 'itasca_gatehouse')+('_snow' if snow else '')
for n,c in {'cedar':(.57,.35,.17),'wood':(.34,.17,.075),'timber':(.21,.095,.045),'green':(.18,.35,.26),'green_dark':(.11,.23,.18),'red':(.53,.15,.09),'brick':(.42,.17,.09),'cream':(.87,.77,.55),'stone':(.39,.43,.39),'stone_lite':(.55,.54,.45),'glass':(.075,.27,.34),'glass_lite':(.27,.52,.59),'slate':(.16,.22,.28),'slate_edge':(.29,.36,.41),'steel':(.37,.43,.44),'gold':(.78,.53,.18),'snow':(.88,.94,.96),'snow_edge':(.76,.85,.89)}.items():
 m=bpy.data.materials.new(n);m.diffuse_color=(*c,1);m.use_nodes=True;p=m.node_tree.nodes.get('Principled BSDF');p.inputs['Base Color'].default_value=(*c,1);p.inputs['Metallic'].default_value=.5 if n in ('steel','gold') else .0;p.inputs['Roughness'].default_value=.27 if n.startswith('glass') else .70;mats[n]=m
w=4.;d=6. if kind=='heritage' else 4.
front=-d/2+.52;back=d/2-.14
cx=-.5 if kind=='heritage' else 1.0
h=3.6 if kind=='heritage' else 2.28
roof='snow' if snow else ('slate' if kind=='heritage' else 'green_dark')
trim='snow_edge' if snow else ('slate_edge' if kind=='heritage' else 'green')
def panel(name,pts,m):
 me=bpy.data.meshes.new(name);me.from_pydata(pts,[],[tuple(range(len(pts)))]);me.update();o=bpy.data.objects.new(name,me);bpy.context.collection.objects.link(o);me.materials.append(mats[m]);mod=o.modifiers.new('Sheathing thickness','SOLIDIFY');mod.thickness=.048;bpy.context.view_layer.objects.active=o;bpy.ops.object.modifier_apply(modifier=mod.name);return o
def gable(name,xa,xb,ya,yb,z,rise,axis='y'):
 if axis=='y':xa,xb,ya,yb=ya,yb,xa,xb
 mid=(ya+yb)/2
 def tr(p):return (p[1],p[0],p[2]) if axis=='y' else p
 for pts in [[(xa,ya,z),(xb,ya,z),(xb,mid,z+rise),(xa,mid,z+rise)],[(xa,mid,z+rise),(xb,mid,z+rise),(xb,yb,z),(xa,yb,z)]]:panel(name,[tr(p) for p in pts],roof)
 for xx in (xa,xb):panel('Closed timber triangular gable',[tr((xx,ya,z)),tr((xx,yb,z)),tr((xx,mid,z+rise))],'green' if kind=='heritage' else 'cedar')
 for j in range(int((xb-xa)/.28)+1):
  x=xa+.025+j*.28
  if x>xb-.02:continue
  beam('Standing seam roof rib',tr((x,ya,z+.035)),tr((x,mid,z+rise+.035)),.019,.021,trim)
  beam('Standing seam roof rib',tr((x,mid,z+rise+.035)),tr((x,yb,z+.035)),.019,.021,trim)
 for y in (ya,yb):beam('Craftsman roof fascia',tr((xa,y,z)),tr((xb,y,z)),.08,.09,'wood')
 beam('Ridge flashing',tr((xa,mid,z+rise+.04)),tr((xb,mid,z+rise+.04)),.064,.064,trim)
def sign(label,x,y,z,width):
 box('Raised heritage sign',(x,y,z),(width,.065,.22),'green_dark' if kind=='gate' else 'timber',.018)
 bpy.ops.object.text_add(location=(x,y-.043,z-.047),rotation=(math.pi/2,0,0))
 o=bpy.context.object;o.data.body=label;o.data.align_x='CENTER';o.data.size=min(.14,width/(len(label)*.60));o.data.extrude=.005;o.data.bevel_depth=.001;o.data.materials.append(mats['cream']);bpy.ops.object.convert(target='MESH')
def sash(x,y,z,ww,hh,side=False):
 n=Vector(((-1 if x<0 else 1),0,0)) if side else Vector((0,-1,0));along=Vector((0,1,0)) if side else Vector((1,0,0));origin=Vector((x,y,z));rot=math.pi/2 if side else 0
 def part(name,off,across,zz,dim,m,be=.014):
  o=box(name,origin+n*off+along*across+Vector((0,0,zz)),dim,m,be);o.rotation_euler.z=rot
 part('Decorative thick window casing',.035,0,0,(ww+.14,.09,hh+.14),'cream')
 part('Inset window pane',.095,0,0,(ww,.042,hh),'glass')
 part('Projected stone sill',.125,0,-hh/2,(ww+.20,.16,.085),'stone_lite')
 for q in (-ww/3,0,ww/3):part('Small window mullion',.13,q,0,(.034,.033,hh),'cream',.005)
 for q in (-hh*.18,hh*.18):part('Horizontal sash',.13,0,q,(ww,.035,.039),'cream',.005)
 part('Glass reflected sky',.125,-ww*.20,hh*.32,(ww*.19,.013,.032),'glass_lite',.004)
def entrance():
 # Native original doorstep, actual x ratio explicitly honored.
 box('Door entrance casing',(cx,front-.075,.96),(.93,.16,1.58),'cream',.023)
 box('Recessed heritage painted door',(cx,front-.178,.96),(.75,.05,1.40),'red' if kind=='heritage' else 'green_dark',.018)
 box('Upper glazed door pane',(cx,front-.21,1.20),(.57,.022,.58),'glass',.012)
 box('Door pane mullion',(cx,front-.23,1.20),(.036,.024,.58),'cream',.005)
 box('Inset cedar door panel',(cx,front-.214,.51),(.57,.026,.46),'cedar',.017)
 cylinder('Brass entry handle',(cx+.26,front-.255,.79),(cx+.26,front-.255,1.03),.028,'gold',10)
 box('Granite threshold',(cx,front-.17,.095),(1.01,.37,.19),'stone_lite',.018)
box('Fieldstone base',(0,(front+back)/2,.18),(3.76,back-front,.36),'stone',.045)
box('Body shell',(0,(front+back)/2,(h+.36)/2),(3.65,back-front-.02,h-.36),'green' if kind=='heritage' else 'cedar',.025)
if kind=='heritage':
 # Authentic double-storey upper fish-scale shingle pattern, lower
 # horizontal cedar clapboard, contrasting vertical timber bays.
 for i in range(8):
  z=.48+i*.24
  for y in (front,back):box('Lower clapboard course',(0,y,z),(3.66,.065,.22),'cedar',.012)
  for x in (-1.84,1.84):box('Side clapboard course',(x,(front+back)/2,z),(.065,back-front,.22),'cedar',.012)
 box('Projecting second-storey belt',(0,(front+back)/2,2.28),(3.81,back-front+.14,.15),'cream',.024)
 for i in range(5):
  for j in range(15):
   x=-1.72+(j+(i%2)*.5)*.245
   if x>1.72:continue
   for y in (front,back):
    # Individually staggered rounded shake edges, not a texture decal.
    box('Staggered timber shingle',(x,y,2.43+i*.225),(.225,.080,.21),'green_dark' if (i+j)%4==0 else 'green',.032)
 for side in (-1,1):
  for i in range(5):
   for j in range(19):
    y=front+.12+(j+(i%2)*.5)*(back-front-.24)/18
    if y>back-.04:continue
    box('Return timber shingle',(side*1.84,y,2.43+i*.225),(.080,.225,.21),'green',.025)
 for x in (-1.78,1.78):
  for y in (front,back):box('Tall structural timber corner',(x,y,1.96),(.14,.15,3.15),'wood',.018)
 gable('Steep Victorian main roof',-1.97,1.97,front-.18,back+.12,h+.06,1.55)
 # Distinct asymmetrical side dormer with original roof at full volume.
 gable('Heritage dormer',.32,1.53,front+.26,front+1.49,4.98,.36,'y')
 box('Timbered dormer face',(.925,front+.26,4.77),(1.13,.10,.43),'cedar',.012)
 sash(.925,front+.20,4.77,.69,.35)
 sash(-.98,front-.06,2.93,.91,.98);sash(.89,front-.06,2.93,.91,.98)
 sash(.87,front-.06,1.40,1.13,1.28)
 entrance()
 # Lower wrap-independent porch at the native entrance. Carved lintel,
 # knee braces, and original giant wooden axe and ring insignia.
 for x in (cx-.57,cx+.57):
  box('Stone column plinth',(x,front-.31,.34),(.23,.27,.37),'stone_lite',.024)
  box('Turned square porch upright',(x,front-.31,1.08),(.13,.15,1.19),'wood',.018)
  beam('Porch knee brace',(x,front-.31,1.52),(cx,front-.31,1.78),.072,.068,'cedar')
 gable('Heritage entrance roof',cx-.76,cx+.76,front-.50,front+.64,1.92,.57,'y')
 sign('HERITAGE',cx,front-.545,2.08,1.32)
 # Historical crosscut axe emblem high in the front gable, modelled blade.
 e=(0,front-.25,4.37);cylinder('Carved axe handle',(-.43,e[1],e[2]-.34),(.32,e[1],e[2]+.36),.065,'cedar',12)
 panel('Carved iron axe head',[(.17,e[1]-.025,e[2]+.31),(.59,e[1]-.025,e[2]+.43),(.62,e[1]-.025,e[2]+.15),(.29,e[1]-.025,e[2]+.14)],'steel')
 for x in (-1.85,1.85):
  sash(x,0,1.42,1.3,1.2,True);sash(x,0,2.95,1.20,.92,True)
 for j in range(7):box('Brick chimney course',(-1.12,back-.61,3.96+j*.18),(.35,.38,.16),'brick',.015)
 box('Heritage chimney cap',(-1.12,back-.61,5.19),(.45,.48,.10),'stone_lite',.018)
else:
 # Itasca gate: side-facing woodland interpretive checkpoint, with a
 # directional native door at 75% of the rotated frontage.
 for i in range(7):
  z=.48+i*.25
  for y in (front,back):box('Hewn cedar log course',(0,y,z),(3.67,.12,.23),'cedar' if i%3 else 'wood',.040)
  for x in (-1.84,1.84):box('Return hewn cedar course',(x,(front+back)/2,z),(.12,back-front,.23),'cedar',.035)
 for x in (-1.76,1.76):
  for y in (front,back):box('Exposed sawn corner timber',(x,y,1.3),(.22,.23,1.86),'wood',.029)
 gable('Itasca cedar shelter roof',-1.98,1.98,front-.36,back+.11,h+.04,1.08,'x')
 # Historic public entrance, broad trail information glazing and shelter.
 sash(-.78,front-.07,1.29,1.57,1.1);entrance()
 for x in (.38,1.62):
  box('Fieldstone porch pier',(x,front-.28,.35),(.25,.29,.43),'stone_lite',.024)
  box('Heavy interpretive porch post',(x,front-.28,1.12),(.16,.17,1.40),'wood',.02)
  beam('Porch timber brace',(x,front-.28,1.59),(cx,front-.28,1.91),.07,.08,'wood')
 gable('Gate entry awning',.22,1.78,front-.48,front+.68,2.00,.59,'y')
 sign('HEADWATERS',cx,front-.50,2.17,1.40)
 # Native local source-water medallion, carved river line and pine crest.
 cylinder('Headwater enamel icon',(-.75,front-.11,2.10),(-.75,front-.15,2.10),.22,'green_dark',32)
 for zz in (2.04,2.12):
  for j in range(3):
   x=-.91+j*.10;beam('Raised water icon segment',(x,front-.168,zz),(x+.10,front-.168,zz+(.033 if j%2==0 else -.033)),.023,.023,'cream')
 for x in (-1.85,1.85):sash(x,.48,1.30,1.20,1.02,True)
 # Rear interpretation boards and bench remain inside the building area.
 box('Cedar bench',(-.72,front-.25,.47),(1.35,.40,.12),'wood',.026)
 for x in (-1.15,-.29):box('Bench leg',(x,front-.25,.30),(.13,.30,.30),'wood',.017)
 box('Copper shelter lantern',(cx+.55,front-.20,1.82),(.15,.19,.28),'wood',.018)
 box('Warm lantern pane',(cx+.55,front-.31,1.82),(.10,.022,.20),'gold',.009)
objs=list(bpy.context.scene.objects);bpy.context.view_layer.update()
# Export native model format from evaluated Blender geometry using same
# right-handed coordinate convention as the repository's furniture kit.
groups={}
for obj in objs:
 if obj.type!='MESH':continue
 me=obj.data;me.calc_loop_triangles();nm=obj.matrix_world.to_3x3().inverted().transposed()
 for tri in me.loop_triangles:
  if tri.area<1e-9:continue
  mat=me.materials[tri.material_index];d=groups.setdefault(mat.name,{'positions':[],'normals':[],'indices':[],'base_color':[round(v,6) for v in mat.diffuse_color],'material':mat.name,'lookup':{}})
  for vi,li in zip(tri.vertices,tri.loops):
   v=obj.matrix_world@me.vertices[vi].co;n=(nm@me.corner_normals[li].vector).normalized();p=(round(v.x,6),round(v.z,6),round(-v.y,6));q=(round(n.x,6),round(n.z,6),round(-n.y,6));key=p+q
   if key not in d['lookup']:d['lookup'][key]=len(d['positions'])//3;d['positions'].extend(p);d['normals'].extend(q)
   d['indices'].append(d['lookup'][key])
primitives=[]
for _,d in sorted(groups.items()):del d['lookup'];primitives.append(d)
points=[tuple(g['positions'][i:i+3]) for g in primitives for i in range(0,len(g['positions']),3)]
bounds={'min':[min(v[i] for v in points) for i in range(3)],'max':[max(v[i] for v in points) for i in range(3)]}
data={'name':asset,'coordinate_system':'right-handed; +Y up; front +Z','origin':'floor-center','bounds':bounds,'triangle_count':sum(len(g['indices'])//3 for g in primitives),'primitives':primitives}
(runtime/f'{asset}.mesh.json').write_text(json.dumps(data,separators=(',',':'))+'\n')
print('NATIVE TOWER',data['triangle_count'],bounds,flush=True)
bpy.ops.object.select_all(action='SELECT')
bpy.ops.export_scene.gltf(filepath=str(out/f'{asset}.glb'),export_format='GLB',use_selection=True,export_apply=True)
# Studio render uses same evaluated objects, with a neutral pedestal for scale.
box('Review stage',(0,0,-.16),(12,12,.30),'navy',.03)
scene=bpy.context.scene;scene.world.color=(.22,.22,.22)
for loc,power,size,col in [((-5,-8,12),2000,5,(1,.85,.68)),((5,-3,9),1600,5,(.66,.83,1)),((1,5,12),2200,6,(.91,.95,1))]:
 bpy.ops.object.light_add(type='AREA',location=loc);o=bpy.context.object;o.data.energy=power;o.data.size=size;o.data.color=col;o.rotation_euler=(Vector((0,0,5))-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add(location=(8,-13,10));o=bpy.context.object;o.rotation_euler=(Vector((0,0,2.4))-o.location).to_track_quat('-Z','Y').to_euler();o.data.type='ORTHO';o.data.ortho_scale=9.2 if kind=="heritage" else 7.0;scene.camera=o
scene.render.engine='CYCLES';scene.cycles.samples=14;scene.cycles.use_denoising=True;scene.render.resolution_x=1100;scene.render.resolution_y=1000;scene.render.resolution_percentage=100;scene.render.image_settings.file_format='PNG';scene.render.filepath=str(out/f'{asset}.png')
bpy.ops.wm.save_as_mainfile(filepath=str(out/f'{asset}.blend'),compress=True)
if not snow:bpy.ops.render.render(write_still=True)
