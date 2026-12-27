"""CPU studio proof of the actual authored twine-dragon geometry. Native animated facial elements are assembled by Rust at runtime."""
import bpy,sys,math
from pathlib import Path
from mathutils import Vector
out=Path(sys.argv[sys.argv.index('--')+1]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.wm.open_mainfile(filepath=str((out/'twine-dragon-family.blend').resolve()))
scene=bpy.context.scene
words={'knotlet':(11996,5388),'lasserp':(8826,4298),'knotitan':(13054,3309)}
offsets={'knotlet':-1.8,'lasserp':0.,'knotitan':1.9}
def rgb(w):return tuple(((w>>i)&31)/31 for i in (0,5,10))
for ob in list(scene.objects):
 if ob.type!='MESH' or 'native_species' not in ob:continue
 name=ob['native_species'];ob.location.x+=offsets[name]
 weights=[tuple(p.color) for p in ob.data.color_attributes['NativePigmentWeights'].data];c=ob.data.color_attributes.new(name='StudioNativeDisplay',type='FLOAT_COLOR',domain='POINT');light,dark=map(rgb,words[name])
 for i,(w,l,d,_) in enumerate(weights):
  c.data[i].color=tuple(max(0,min(1,w+l*light[k]+d*dark[k]))**2.2 for k in range(3))+(1,)
 mat=bpy.data.materials.new(ob.name+' studio pigment');mat.use_nodes=True
 nodes=mat.node_tree.nodes;links=mat.node_tree.links;attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='StudioNativeDisplay'
 bsdf=nodes.get('Principled BSDF');links.new(attr.outputs['Color'],bsdf.inputs['Base Color']);bsdf.inputs['Roughness'].default_value=.57
 ob.data.materials.clear();ob.data.materials.append(mat)
for ob in list(scene.objects):
 if ob.type=='CAMERA':bpy.data.objects.remove(ob,do_unlink=True)
bpy.ops.object.camera_add(location=(2,-8,2.9));cam=bpy.context.object;cam.data.type='ORTHO';cam.data.ortho_scale=6.1;scene.camera=cam
scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=12
scene.render.threads_mode='FIXED';scene.render.threads=2
scene.world.use_nodes=True;scene.world.node_tree.nodes.get('Background').inputs[0].default_value=(.16,.19,.23,1);scene.world.node_tree.nodes.get('Background').inputs[1].default_value=.7
for location,power,size in [((1,-5,5),460,5),((-4,-3,3),290,4),((2,3,4),500,4)]:
 bpy.ops.object.light_add(type='AREA',location=location);lamp=bpy.context.object;lamp.data.energy=power;lamp.data.shape='DISK';lamp.data.size=size;lamp.rotation_euler=(Vector((0,0,.6))-lamp.location).to_track_quat('-Z','Y').to_euler()
scene.view_settings.view_transform='Standard';scene.render.resolution_x=1200;scene.render.resolution_y=450;scene.render.resolution_percentage=100;scene.render.image_settings.file_format='PNG'
for view,location in [('front',(3,-8,3.5)),('rear',(3,8,3.5))]:
 cam.location=location;cam.rotation_euler=(Vector((0,0,.5))-cam.location).to_track_quat('-Z','Y').to_euler()
 scene.render.filepath=str((out/f'twine-dragon-studio-{view}.png').resolve());bpy.ops.render.render(write_still=True)
