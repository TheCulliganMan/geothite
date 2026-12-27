"""Original Cedar Approach coastal timber furniture. Blender 4.5, CPU studio.
blender -b --threads 4 --python tools/build-northstar-cedar-plaza.py -- target/cedar-plaza
"""
import bpy, math, random, json, sys
from pathlib import Path
from mathutils import Vector
out=Path(sys.argv[sys.argv.index('--')+1]).resolve();out.mkdir(parents=True,exist_ok=True)
runtime=Path(__file__).resolve().parents[1]/'crates/crystal-voxel-view/models/northstar_landmarks'
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
colors={'cedar':(.47,.23,.105),'cedar_light':(.67,.37,.15),'cedar_worn':(.56,.28,.12),'end_grain':(.28,.14,.06),'iron':(.085,.13,.135),'bolt':(.48,.48,.39),'soil':(.19,.13,.085),'needles':(.145,.34,.145),'tips':(.34,.48,.16),'shade':(.065,.205,.12),'snow':(.83,.91,.95),'ice_shadow':(.55,.73,.83)}
mats={}
for n,c in colors.items():
 m=bpy.data.materials.new(n);m.diffuse_color=(*c,1);m.use_nodes=True;p=m.node_tree.nodes.get('Principled BSDF');p.inputs['Base Color'].default_value=(*c,1);p.inputs['Roughness'].default_value=.78 if n not in ('iron','bolt') else .46;p.inputs['Metallic'].default_value=.45 if n in ('iron','bolt') else .0;mats[n]=m

def mesh_obj(name,vertices,faces,m):
 me=bpy.data.meshes.new(name);me.from_pydata(vertices,[],faces);me.update();o=bpy.data.objects.new(name,me);bpy.context.collection.objects.link(o);o.data.materials.append(mats[m]);return o

def box(name,loc,dim,m,bev=.015):
 bpy.ops.mesh.primitive_cube_add(size=1,location=loc);o=bpy.context.object;o.name=name;o.data.materials.append(mats[m]);o.dimensions=dim;bpy.ops.object.transform_apply(location=False,rotation=False,scale=True)
 if bev:
  mod=o.modifiers.new('Joinery radius','BEVEL');mod.width=min(bev,min(dim)*.24);mod.segments=2;bpy.ops.object.modifier_apply(modifier=mod.name)
 return o

def beam(name,a,b,w,d,m):
 a,b=Vector(a),Vector(b);o=box(name,(a+b)*.5,(w,d,(b-a).length),m,.009);o.rotation_euler=(b-a).to_track_quat('Z','Y').to_euler();return o

def peg(x,y,z):
 bpy.ops.mesh.primitive_cylinder_add(vertices=10,radius=.023,depth=.009,location=(x,y,z));o=bpy.context.object;o.name='Recessed brass fastener';o.data.materials.append(mats['bolt']);return o

def bench(snow):
 for x in (-.95,.95):
  box('Cast bronze foundation foot',(x,0,.055),(.24,.78,.11),'iron');beam('Flared front leg',(x,-.26,.09),(x,-.24,.46),.11,.12,'iron');beam('Sloped rear leg and back support',(x,.24,.08),(x,.35,1.06),.115,.16,'iron');box('Seat carrier',(x,0,.45),(.15,.73,.09),'iron')
  beam('Armrest front loop',(x,-.29,.52),(x,-.23,.70),.075,.095,'iron');box('Cedar arm rest',(x,.02,.72),(.15,.60,.075),'cedar_light')
 for j in range(5):
  y=-.30+j*.15;box('Separated cedar seat slat',(0,y,.52),(2.22,.133,.085),('cedar','cedar_light','cedar_worn')[j%3]);
  for x in (-.95,.95):peg(x,y,.568)
  if snow:box('Compressed snow on slat',(0,y,.582),(2.16,.116,.032),'snow',.008)
 for j in range(3):
  y=.316+j*.031;z=.72+j*.145;box('Backrest cedar slat',(0,y,z),(2.22,.085,.125),('cedar_worn','cedar','cedar_light')[j]);
  if snow and j==2:box('Backrest snow ridge',(0,y,z+.073),(2.16,.075,.031),'snow',.008)

def foliage(seed,snow):
 rng=random.Random(seed);verts=[];faces=[];shade=[];tips=[]
 for k in range(24):
  x=-.99+(k%8)*.28+rng.uniform(-.07,.07);y=-.24+(k//8)*.23+rng.uniform(-.06,.06)
  for j in range(7):
   a=j*2.39996+rng.random()*.45;l=rng.uniform(.23,.46);h=rng.uniform(.20,.42);w=rng.uniform(.022,.044);dx,dy=math.cos(a),math.sin(a);start=len(verts)
   verts.extend([(x,y,.38),(x+dx*l*.34-dy*w,y+dy*l*.34+dx*w,.38+h*.68),(x+dx*l*.34+dy*w,y+dy*l*.34-dx*w,.38+h*.68),(x+dx*l*.70,y+dy*l*.70,.38+h),(x+dx*l*.95,y+dy*l*.95,.38+h*.82)])
   faces.extend([(start,start+1,start+2),(start+1,start+3,start+2),(start+1,start+4,start+3),(start+3,start+4,start+2)])
 o=mesh_obj('Dwarf cedar needle sprays',verts,faces,'needles');o.data.materials.append(mats['shade']);o.data.materials.append(mats['tips']);o.data.materials.append(mats['snow'])
 for i,f in enumerate(o.data.polygons):f.material_index=3 if snow and i%11==2 else 2 if i%4>=2 else 1 if i%7==0 else 0

def planter(snow):
 box('Basalt paving feet',(0,0,.06),(2.35,.95,.12),'iron',.02)
 for j,z in enumerate((.13,.245,.36)):
  for y in (-.50,.50):box('Weathered cedar long course',(0,y,z),(2.43,.105,.105),('cedar','cedar_worn','cedar_light')[j]);
  for x in (-1.17,1.17):box('Weathered cedar end course',(x,0,z),(.105,.92,.105),('cedar','cedar_worn','cedar_light')[j]);
 for x in (-1.13,1.13):
  for y in (-.46,.46):box('Square cedar corner joint',(x,y,.24),(.13,.13,.43),'end_grain')
 box('Recessed soil',(0,0,.365),(2.20,.84,.05),'snow' if snow else 'soil',.02)
 if snow:
  for y in (-.50,.50):box('Snow on planter rim',(0,y,.425),(2.35,.09,.035),'snow',.009)
 foliage(169,snow)

def export(name,objects):
 bpy.context.view_layer.update();groups={}
 for obj in objects:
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
 points=[tuple(g['positions'][i:i+3]) for g in primitives for i in range(0,len(g['positions']),3)];bounds={'min':[min(v[i] for v in points) for i in range(3)],'max':[max(v[i] for v in points) for i in range(3)]}
 data={'name':name,'coordinate_system':'right-handed; +Y up; front +Z','origin':'floor-center','bounds':bounds,'triangle_count':sum(len(g['indices'])//3 for g in primitives),'primitives':primitives}
 (runtime/(name+'.mesh.json')).write_text(json.dumps(data,separators=(',',':'))+'\n');print(name,data['triangle_count'],bounds,flush=True)
 bpy.ops.object.select_all(action='DESELECT')
 for o in objects:o.select_set(True)
 bpy.ops.export_scene.gltf(filepath=str(out/(name+'.glb')),export_format='GLB',use_selection=True,export_apply=True)

for i,(name,make,snow) in enumerate([('cedar_plaza_bench',bench,False),('cedar_plaza_planter',planter,False),('cedar_plaza_bench_snow',bench,True),('cedar_plaza_planter_snow',planter,True)]):
 old=set(bpy.context.scene.objects);make(snow);objects=sorted(set(bpy.context.scene.objects)-old,key=lambda o:o.name);export(name,objects)
 for o in objects:o.location.x+=(i%2)*3.2-1.6;o.location.y+=(i//2)*2.4-1.2
box('Studio plaza',(0,0,-.10),(8,6,.18),'ice_shadow',.04)
scene=bpy.context.scene;scene.world.color=(.26,.26,.26)
for loc,power,size,col in [((-4,-8,12),1600,5,(1,.90,.76)),((5,-1,7),850,4,(.74,.87,1)),((0,5,8),1100,4,(.9,.95,1))]:
 bpy.ops.object.light_add(type='AREA',location=loc);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;o.data.color=col;o.rotation_euler=(Vector((0,0,.6))-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add(location=(6,-10,8));o=bpy.context.object;o.rotation_euler=(Vector((0,0,.3))-o.location).to_track_quat('-Z','Y').to_euler();o.data.type='ORTHO';o.data.ortho_scale=8.5;scene.camera=o
scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=16;scene.cycles.use_denoising=True;scene.render.resolution_x=1100;scene.render.resolution_y=850;scene.render.resolution_percentage=100;scene.render.image_settings.file_format='PNG';scene.render.filepath=str(out/'cedar-plaza.png')
bpy.ops.wm.save_as_mainfile(filepath=str(out/'cedar-plaza.blend'),compress=True);bpy.ops.render.render(write_still=True)
