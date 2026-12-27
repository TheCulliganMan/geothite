"""Compare exact old Atlas elm and new authored near/distant mesh. CPU only."""
import bpy,sys,json
from pathlib import Path
from mathutils import Vector
old,new,out=(Path(a).resolve()for a in sys.argv[sys.argv.index('--')+1:]);out.mkdir(parents=True,exist_ok=True)
data=json.loads(new.read_text())
def look(o,p):o.rotation_euler=(Vector(p)-o.location).to_track_quat('-Z','Y').to_euler()
def material(name,attribute):
 m=bpy.data.materials.new(name);m.use_nodes=True;n=m.node_tree.nodes.new('ShaderNodeVertexColor');n.layer_name=attribute;b=m.node_tree.nodes.get('Principled BSDF');m.node_tree.links.new(n.outputs['Color'],b.inputs['Base Color']);b.inputs['Roughness'].default_value=.88;return m
for label in ['old-atlas','new-near','new-far']:
 bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
 if label=='old-atlas':
  bpy.ops.import_scene.gltf(filepath=str(old))
  for o in list(bpy.context.scene.objects):
   if o.type=='MESH':
    o.scale=(.96,.96,4./4.14)
    o.location.z=.04/4.14
    attr=o.data.color_attributes[0].name
    o.data.materials.clear();o.data.materials.append(material('old pigment',attr))
 else:
  p=[(a,-c,b)for a,b,c in data['positions']];n=data['far_vertices'] if label=='new-far' else len(p);idx=data['far_indices' if label=='new-far' else 'indices']
  mesh=bpy.data.meshes.new(label);mesh.from_pydata(p[:n],[],list(zip(idx[::3],idx[1::3],idx[2::3])));mesh.update()
  obj=bpy.data.objects.new(label,mesh);bpy.context.collection.objects.link(obj);obj.scale=(1.46,1.46,4.)
  attr=mesh.color_attributes.new(name='Paint',type='FLOAT_COLOR',domain='POINT')
  for i,c in enumerate(data['colors'][:n]):attr.data[i].color=c
  for poly in mesh.polygons:poly.use_smooth=True
  mesh.materials.append(material('new native paint','Paint'))
 scene=bpy.context.scene;scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=20;scene.cycles.use_denoising=True;scene.render.threads_mode='FIXED';scene.render.threads=4
 scene.world.use_nodes=True;scene.world.node_tree.nodes['Background'].inputs[0].default_value=(.13,.15,.17,1);scene.world.node_tree.nodes['Background'].inputs[1].default_value=.62;scene.view_settings.view_transform='AgX'
 for at,power,size in [((2,-3,4),100,3),((-3,1,3),75,3),((2,2,2),55,3)]:
  bpy.ops.object.light_add(type='AREA',location=at);o=bpy.context.object;o.data.energy=power;o.data.shape='DISK';o.data.size=size;look(o,(0,0,2.))
 bpy.ops.object.camera_add(location=(4,-8,6.2));cam=bpy.context.object;look(cam,(0,0,2.));scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=6.6
 scene.render.resolution_x=760;scene.render.resolution_y=620;scene.render.resolution_percentage=100
 scene.render.filepath=str(out/(label+'.png'));bpy.ops.render.render(write_still=True)
