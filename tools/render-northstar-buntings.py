"""Inspect the actual original Blender bunting sculptures. Eyes remain native runtime geometry."""
import bpy,sys
from pathlib import Path
from mathutils import Vector
bpy.ops.wm.open_mainfile(filepath=str(Path('crates/crystal-voxel-view/models/northstar_species/bunting-family.blend').resolve()))
scene=bpy.context.scene
pals={'snowpip':((.353,.871,1),(.161,.353,.808)),'squallfin':((.224,.906,.906),(.161,.322,.808)),'whitewhirl':((.259,.871,1),(.192,.259,.776))}
offsets={'snowpip':-1.65,'squallfin':0,'whitewhirl':1.8}
for ob in list(scene.objects):
 if ob.type!='MESH' or 'native_species' not in ob:continue
 name=ob['native_species'];ob.location.x+=offsets[name]
 weights=[tuple(p.color) for p in ob.data.color_attributes['NativePigmentWeights'].data];c=ob.data.color_attributes.new(name='StudioNativeDisplay',type='FLOAT_COLOR',domain='POINT');light,dark=pals[name]
 for i,(w,l,d,_) in enumerate(weights):
  c.data[i].color=tuple(max(0,min(1,w+l*light[k]+d*dark[k]))**2.2 for k in range(3))+(1,)
 ob.data.color_attributes.active_color=c;ob.data.color_attributes.active_color_index=len(ob.data.color_attributes)-1;ob.data.color_attributes.render_color_index=len(ob.data.color_attributes)-1
for ob in list(bpy.data.objects):
 if ob.type=='CAMERA':bpy.data.objects.remove(ob,do_unlink=True)
bpy.ops.object.camera_add(location=(3,-9,3.6))
cam=bpy.context.object;cam.rotation_euler=(Vector((0,0,.6))-cam.location).to_track_quat('-Z','Y').to_euler();cam.data.type='ORTHO';cam.data.ortho_scale=5.1;scene.camera=cam
scene.render.engine='BLENDER_EEVEE_NEXT'
scene.world.use_nodes=True
scene.world.node_tree.nodes.get('Background').inputs[0].default_value=(.04,.05,.065,1)
scene.world.node_tree.nodes.get('Background').inputs[1].default_value=.6
for ob in list(scene.objects):
 if ob.type=='MESH' and 'native_species' in ob:
  mat=bpy.data.materials.new(ob.name+' studio pigment');mat.use_nodes=True
  nodes=mat.node_tree.nodes;links=mat.node_tree.links
  attr=nodes.new('ShaderNodeVertexColor');attr.layer_name='StudioNativeDisplay'
  bsdf=nodes.get('Principled BSDF');links.new(attr.outputs['Color'],bsdf.inputs['Base Color'])
  bsdf.inputs['Roughness'].default_value=.66
  ob.data.materials.clear();ob.data.materials.append(mat)
for location,power,size in [((1,-5,5),400,5),((-4,-3,3),230,4),((2,3,4),450,4)]:
 bpy.ops.object.light_add(type='AREA',location=location)
 lamp=bpy.context.object;lamp.data.energy=power;lamp.data.shape='DISK';lamp.data.size=size
 lamp.rotation_euler=(Vector((0,0,.6))-lamp.location).to_track_quat('-Z','Y').to_euler()
scene.view_settings.view_transform='Standard'
scene.render.resolution_x=1600;scene.render.resolution_y=650;scene.render.resolution_percentage=100;scene.render.image_settings.file_format='PNG'
Path('target/bunting-family').mkdir(parents=True,exist_ok=True);scene.render.filepath=str(Path('target/bunting-family/bunting-family-studio.png').resolve())
bpy.ops.render.render(write_still=True)
