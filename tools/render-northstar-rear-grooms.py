"""CPU studio before/after of actual editable original Northstar hair meshes.
Fitting heads are neutral studio-only forms; native renderer supplies actual faces.
Usage: blender -b --threads 4 --python tools/render-northstar-rear-grooms.py -- BEFORE_EVERYDAY BEFORE_MAJOR OUTPUT_DIR
"""
import bpy,sys,math
from pathlib import Path
from mathutils import Vector
before_every,before_major,out=map(Path,sys.argv[sys.argv.index('--')+1:]);out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
scene=bpy.context.scene
base=Path('crates/crystal-voxel-view/models/northstar_wardrobe')
looks=[('boy-copper',0xa75528,0xe59c71),('boy-sky',0xd9aa51,0xdf9a7c),('scientist-gray',0xaca8a0,0xc79370),('scientist-teal',0x2b2333,0x855039),('voss',0x232222,0xd5ac83),('ivy',0x9c4d32,0xe6b480)]
loc={g:((i-2.5)*1.75,h,s) for i,(g,h,s) in enumerate(looks)}
def rgb(c):return tuple(((c>>k)&255)/255 for k in (16,8,0))
def linear(x):return x/12.92 if x<=.04045 else ((x+.055)/1.055)**2.4
def material(name,c,tone=False):
 m=bpy.data.materials.new(name);m.use_nodes=True;ns=m.node_tree.nodes;bs=ns.get('Principled BSDF');bs.inputs['Roughness'].default_value=.69;bs.inputs['Base Color'].default_value=(*map(linear,c),1)
 if tone:
  a=ns.new('ShaderNodeVertexColor');a.layer_name='NativeHairTone';mul=ns.new('ShaderNodeMixRGB');mul.blend_type='MULTIPLY';mul.inputs[0].default_value=1;mul.inputs[1].default_value=(*map(linear,c),1);m.node_tree.links.new(a.outputs['Color'],mul.inputs[2]);m.node_tree.links.new(mul.outputs[0],bs.inputs['Base Color'])
 return m
def import_asset(path,z,major):
 with bpy.data.libraries.load(str(path.resolve()),link=False) as (src,dst):dst.objects=src.objects
 for ob in dst.objects:
  if ob is None or ob.type!='MESH' or ob.get('native_group') not in loc:continue
  g=ob['native_group'];role=ob['semantic_material'];x,h,s=loc[g]
  c=rgb(h)
  if role=='hair-light':c=tuple(min(1,v*1.16+.008) for v in c)
  if role=='hair-shadow':c=tuple(v*.70 for v in c)
  if role=='gold':c=(.99,.8,.25)
  if role=='silver':c=(.53,.63,.73)
  ob.location.x+=x;ob.location.z+=z;scene.collection.objects.link(ob)
  ob.data.materials.clear();ob.data.materials.append(material(g+role,c,'NativeHairTone' in ob.data.color_attributes))
for path,z,major in [(before_every,1.72,False),(before_major,1.72,True),(base/'everyday-portraits.blend',0,False),(base/'major-portraits.blend',0,True)]:import_asset(path,z,major)
for g,(x,h,s) in loc.items():
 for z in (0,1.72):
  bpy.ops.mesh.primitive_uv_sphere_add(segments=48,ring_count=32,location=(x,0,3.14+z));ob=bpy.context.object;ob.name=g+' neutral fitting form';ob.scale=(.50,.465,.51);ob.data.materials.append(material(g+' skin',rgb(s)))
  for p in ob.data.polygons:p.use_smooth=True
scene.render.engine='CYCLES';scene.cycles.device='CPU';scene.cycles.samples=14;scene.cycles.use_denoising=True;scene.render.threads_mode='FIXED';scene.render.threads=4
scene.world.use_nodes=True;scene.world.node_tree.nodes['Background'].inputs[0].default_value=(.13,.13,.13,1);scene.world.node_tree.nodes['Background'].inputs[1].default_value=.6
scene.view_settings.view_transform='Standard'
scene.render.resolution_x=1900;scene.render.resolution_y=760;scene.render.resolution_percentage=100
bpy.ops.object.camera_add(location=(0,14,4.32));cam=bpy.context.object;scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=10.8
for pos,power,size in [((1,7,8),1300,6),((-6,4,4),850,5),((4,-6,7),950,5)]:
 bpy.ops.object.light_add(type='AREA',location=pos);ob=bpy.context.object;ob.data.energy=power;ob.data.shape='DISK';ob.data.size=size;ob.rotation_euler=(Vector((0,0,4))-ob.location).to_track_quat('-Z','Y').to_euler()
for name,position in [('rear',(0,14,4.32)),('three-quarter',(3.3,13,4.6))]:
 cam.location=position;cam.rotation_euler=(Vector((0,0,4.01))-cam.location).to_track_quat('-Z','Y').to_euler();scene.render.filepath=str(out/(name+'-before-after.png'));bpy.ops.render.render(write_still=True)
