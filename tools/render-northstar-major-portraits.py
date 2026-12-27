"""Blender studio inspection of the actual native grooming geometry, neutral fitting forms only."""
import bpy, math,sys
from mathutils import Vector
from pathlib import Path
bpy.ops.wm.open_mainfile(filepath=str(Path('crates/crystal-voxel-view/models/northstar_wardrobe/major-portraits.blend').resolve()))
scene=bpy.context.scene
cols={'reed':(-1.7,(.54,.095,.075)), 'voss':(0,(.12,.14,.19)), 'ivy':(1.7,(.52,.20,.13))}
def mat(name,c):
 m=bpy.data.materials.new(name);m.diffuse_color=(*c,1);return m
for ob in list(scene.objects):
 if ob.type!='MESH' or 'native_group' not in ob:continue
 group=ob['native_group'];role=ob['semantic_material'];offset,color=cols[group]
 ob.location.x+=offset
 if role=='hair-light': color=tuple(min(1,x*1.28+.015)for x in color)
 if role=='hair-shadow':color=tuple(x*.62 for x in color)
 if role=='silver':color=(.53,.62,.70)
 if role=='gold':color=(.95,.64,.20)
 ob.data.materials.clear();ob.data.materials.append(mat(group+role,color))
# Neutral non-exported fitting forms approximate the native forehead,
# cheek and ear silhouette; proof is the actual groomed hair meshes only.
for group,(x,col) in cols.items():
 bpy.ops.mesh.primitive_uv_sphere_add(segments=48,ring_count=32,location=(x,0,3.14))
 ob=bpy.context.object;ob.name=group+' fitting form';ob.scale=(.50,.465,.51)
 ob.data.materials.append(mat(group+' neutral fit',(.86,.69,.56)))
 for p in ob.data.polygons:p.use_smooth=True
for ob in list(bpy.data.objects):
 if ob.type=='CAMERA':bpy.data.objects.remove(ob,do_unlink=True)
bpy.ops.object.camera_add(location=(3.8,-8,5.15))
cam=bpy.context.object;cam.rotation_euler=(Vector((0,0,3.35))-cam.location).to_track_quat('-Z','Y').to_euler();cam.data.type='ORTHO';cam.data.ortho_scale=5.25;scene.camera=cam
scene.render.engine='BLENDER_WORKBENCH';scene.display.shading.light='STUDIO';scene.display.shading.studio_light='paint.sl'
scene.display.shading.color_type='MATERIAL';scene.display.shading.show_shadows=True;scene.display.shading.show_cavity=True;scene.display.shading.cavity_type='BOTH';scene.display.shading.show_specular_highlight=True;scene.display.shading.background_type='WORLD';scene.world.color=(.04,.04,.04)
scene.render.resolution_x=1500;scene.render.resolution_y=560;scene.render.resolution_percentage=100;scene.render.image_settings.file_format='PNG';Path('target/major-portraits').mkdir(parents=True,exist_ok=True);scene.render.filepath=str(Path('target/major-portraits/major-portraits-studio.png').resolve())
bpy.ops.render.render(write_still=True)
