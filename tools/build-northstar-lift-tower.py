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
# Four I-section steel columns with exposed fastener groups and tapered bases.
for x in (-.55,.55):
 for y in (-.55,.55):
  box('Base steel soleplate',(x,y,.10),(.29,.29,.20),'gusset')
  for xx in (-.085,.085):
   for yy in (-.085,.085):cylinder('Anchor bolt',(x+xx,y+yy,.20),(x+xx,y+yy,.25),.03,'bolt',8)
  box('Rolled I girder web',(x,y,4.39),(.087,.18,8.38),'galvanized_frame')
  for yy in (-.103,.103):box('Continuous I girder flange',(x,y+yy,4.39),(.25,.042,8.38),'flange',.008)
  for z in (.55,1.7,2.85,4.,5.15,6.30,7.45,8.60):
   box('Riveted splice plate',(x,y-.132,z),(.23,.035,.25),'gusset',.006)
   for xx in (-.072,.072):
    for zz in (-.078,.078):cylinder('Hot rivet',(x+xx,y-.15,z+zz),(x+xx,y-.174,z+zz),.025,'bolt',8)
# Open lattice face panels; outer flange and lapped gussets relieve silhouette.
for i in range(7):
 z=.55+i*1.15
 for y in (-.55,.55):
  beam('Lattice horizontal strut',(-.55,y,z),(.55,y,z),.11,.14,'galvanized_frame')
  beam('Lattice diagonal',(-.55,y,z),(.55,y,z+1.15),.069,.08,'flange')
  beam('Lattice counter diagonal',(.55,y,z),(-.55,y,z+1.15),.062,.07,'galvanized_frame')
 for x in (-.55,.55):
  beam('Cross face tie',(x,-.55,z),(x,.55,z),.10,.12,'gusset')
  beam('Cross diagonal',(x,-.55,z),(x,.55,z+1.15),.066,.073,'flange')
  beam('Cross counter diagonal',(x,.55,z),(x,-.55,z+1.15),.062,.073,'galvanized_frame')
# Fixed side ladder. It is inside the tower outline, not a gameplay ladder.
for x in (-.22,.22):beam('Maintenance ladder stringer',(x,.69,.2),(x,.69,8.5),.046,.046,'flange')
for i in range(31):
 z=.35+i*.255;beam('Ladder rung',(-.22,.69,z),(.22,.69,z),.035,.037,'flange')
# Counterweight, guide rods, engraved slab bands, and paired hoist ropes.
box('Cast concrete counterweight',(0,0,2.37),(.65,.65,1.15),'concrete',.06)
for z in (1.92,2.24,2.56,2.83):box('Counterweight keeper band',(0,0,z),(.70,.70,.08),'gusset')
for x in (-.41,.41):cylinder('Vertical guide',(x,0,.2),(x,0,8.48),.036,'flange',10)
# Top steel maintenance deck, rails, and real two-groove pulley wheels.
box('Engine deck',(0,0,8.67),(1.49,1.50,.17),'gusset',.026)
for x in (-.67,.67):
 for y in (-.67,.67):beam('Top safety rail post',(x,y,8.75),(x,y,9.15),.047,.047,'gold')
for y in (-.67,.67):beam('Top safety rail',(-.67,y,9.15),(.67,y,9.15),.042,.042,'gold')
for x in (-.67,.67):beam('Cross safety rail',(x,-.67,9.15),(x,.67,9.15),.042,.042,'gold')
for y in (-.24,.24):
 cylinder('Bearing shaft',(0,y-.10,9.32),(0,y+.10,9.32),.13,'bearing',20)
 for yy in (y-.064,y+.064):
  bpy.ops.mesh.primitive_torus_add(major_segments=40,minor_segments=8,location=(0,yy,9.32),major_radius=.43,minor_radius=.046,rotation=(math.pi/2,0,0));put(bpy.context.object,'Grooved sheave rim','sheave')
  for j in range(7):
   a=j*math.tau/7;beam('Radial sheave spoke',(math.cos(a)*.105,yy,9.32+math.sin(a)*.105),(math.cos(a)*.405,yy,9.32+math.sin(a)*.405),.06,.055,'flange')
 for x in (-.43,.43):cylinder('Suspension rope',(x,y,3.0 if x<0 else 5.25),(x,y,9.32),.015,'wire',8)
box('Beveled beacon pedestal',(.55,-.55,9.29),(.16,.16,.32),'navy',.025)
cylinder('Red obstruction lens',(.55,-.55,9.45),(.55,-.55,9.63),.09,'beacon',20)
cylinder('Beacon cap',(.55,-.55,9.63),(.55,-.55,9.68),.105,'navy',16)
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
data={'name':'duluth_lift_tower','coordinate_system':'right-handed; +Y up; front +Z','origin':'floor-center','bounds':bounds,'triangle_count':sum(len(g['indices'])//3 for g in primitives),'primitives':primitives}
(runtime/'duluth_lift_tower.mesh.json').write_text(json.dumps(data,separators=(',',':'))+'\n')
print('NATIVE TOWER',data['triangle_count'],bounds,flush=True)
bpy.ops.object.select_all(action='SELECT')
bpy.ops.export_scene.gltf(filepath=str(out/'duluth_lift_tower.glb'),export_format='GLB',use_selection=True,export_apply=True)
# Studio render uses same evaluated objects, with a neutral pedestal for scale.
box('Review stage',(0,0,-.16),(8,8,.30),'navy',.03)
scene=bpy.context.scene;scene.world.color=(.22,.22,.22)
for loc,power,size,col in [((-5,-8,12),2000,5,(1,.85,.68)),((5,-3,9),1600,5,(.66,.83,1)),((1,5,12),2200,6,(.91,.95,1))]:
 bpy.ops.object.light_add(type='AREA',location=loc);o=bpy.context.object;o.data.energy=power;o.data.size=size;o.data.color=col;o.rotation_euler=(Vector((0,0,5))-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add(location=(8,-12,12));o=bpy.context.object;o.rotation_euler=(Vector((0,0,4.8))-o.location).to_track_quat('-Z','Y').to_euler();o.data.type='ORTHO';o.data.ortho_scale=11.6;scene.camera=o
scene.render.engine='CYCLES';scene.cycles.samples=14;scene.cycles.use_denoising=True;scene.render.resolution_x=900;scene.render.resolution_y=1200;scene.render.resolution_percentage=100;scene.render.image_settings.file_format='PNG';scene.render.filepath=str(out/'duluth_lift_tower.png')
bpy.ops.wm.save_as_mainfile(filepath=str(out/'duluth_lift_tower.blend'),compress=True)
bpy.ops.render.render(write_still=True)
