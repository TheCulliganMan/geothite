"""Inspect the actual native everyday grooming geometry (neutral scalp fitting forms only)."""
import bpy,sys
from mathutils import Vector
from pathlib import Path
bpy.ops.wm.open_mainfile(filepath=str(Path('crates/crystal-voxel-view/models/northstar_wardrobe/everyday-portraits.blend').resolve()))
scene=bpy.context.scene
groups=[
 ('boy-copper',0xa75528,0xe59c71),('boy-moss',0x62503f,0xaa6948),
 ('boy-sky',0xd9aa51,0xdf9a7c),('boy-maroon',0x77544d,0x9f6150),
 ('boy-teal',0x987346,0xc98154),('boy-sand',0x895341,0xc18b60),
 ('scientist-gray',0xaca8a0,0xc79370),('scientist-teal',0x2b2333,0x855039),
 ('nurse-blue',0x875e3e,0xf3c6a6),('nurse-deep',0x2d2332,0x68402e),
 ('gentleman-bronze',0x6b4b34,0xe6b480),('ranger-deep',0x2c2831,0x784331)]
def rgb(c):return tuple(((c>>k)&255)/255 for k in (16,8,0))
def mat(name,c):
 m=bpy.data.materials.new(name);m.diffuse_color=(*c,1);return m
lookup={g:((i%6-2.5)*1.68,1.65 if i<6 else -.13,rgb(h),rgb(s))for i,(g,h,s)in enumerate(groups)}
for ob in list(scene.objects):
 if ob.type!='MESH' or 'native_group' not in ob:continue
 group=ob['native_group'];role=ob['semantic_material'];x,z,c,skin=lookup[group]
 ob.location.x+=x;ob.location.z+=z
 if role=='hair-light':c=tuple(min(1,x*1.16+.008)for x in c)
 if role=='hair-shadow':c=tuple(x*.70 for x in c)
 ob.data.materials.clear();ob.data.materials.append(mat(group+role,c))
for group,(x,z,c,skin) in lookup.items():
 bpy.ops.mesh.primitive_uv_sphere_add(segments=48,ring_count=32,location=(x,0,3.14+z))
 ob=bpy.context.object;ob.name=group+' fitting sphere';ob.scale=(.50,.465,.51)
 ob.data.materials.append(mat(group+' neutral scale fit',skin))
 for p in ob.data.polygons:p.use_smooth=True
for ob in list(bpy.data.objects):
 if ob.type=='CAMERA':bpy.data.objects.remove(ob,do_unlink=True)
bpy.ops.object.camera_add(location=(3,-12,5.8))
cam=bpy.context.object;cam.rotation_euler=(Vector((0,0,4.1))-cam.location).to_track_quat('-Z','Y').to_euler();cam.data.type='ORTHO';cam.data.ortho_scale=10.6;scene.camera=cam
scene.render.engine='BLENDER_WORKBENCH';scene.display.shading.light='STUDIO';scene.display.shading.studio_light='paint.sl'
scene.display.shading.color_type='MATERIAL';scene.display.shading.show_shadows=True;scene.display.shading.show_cavity=True;scene.display.shading.cavity_type='BOTH';scene.display.shading.show_specular_highlight=True;scene.display.shading.background_type='WORLD';scene.world.color=(.035,.035,.035)
scene.render.resolution_x=1800;scene.render.resolution_y=710;scene.render.resolution_percentage=100;scene.render.image_settings.file_format='PNG'
Path('target/everyday-portraits').mkdir(parents=True,exist_ok=True);scene.render.filepath=str(Path('target/everyday-portraits/everyday-portraits-studio.png').resolve())
bpy.ops.render.render(write_still=True)
