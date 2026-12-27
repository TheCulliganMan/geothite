"""Blender lit studio proof of exact runtime battle PBR maps.
blender -b -t 4 --python tools/render-battle-terrain-materials.py -- assets/terrain/battle target/battle-material-proof
"""
import bpy,sys
from pathlib import Path
from mathutils import Vector
from math import sin,cos
a=sys.argv[sys.argv.index("--")+1:];src=Path(a[0]).resolve();out=Path(a[1]).resolve();out.mkdir(parents=True,exist_ok=True)
bpy.ops.object.select_all(action="SELECT");bpy.ops.object.delete(use_global=False)
for i,(kind,pigment) in enumerate([("woodland",(.42,.39,.21,1.)),("shore",(.53,.48,.34,1.)),("ice",(.26,.46,.65,1.)),("slate",(.28,.25,.23,1.))]):
    mat=bpy.data.materials.new(kind);mat.use_nodes=True;nodes=mat.node_tree.nodes;links=mat.node_tree.links;bsdf=nodes.get("Principled BSDF")
    texture=nodes.new("ShaderNodeTexImage");texture.image=bpy.data.images.load(str(src/(kind+"-albedo.png")),check_existing=True)
    mix=nodes.new("ShaderNodeMixRGB");mix.blend_type="MULTIPLY";mix.inputs[0].default_value=1.;mix.inputs[2].default_value=pigment;links.new(texture.outputs["Color"],mix.inputs[1]);links.new(mix.outputs["Color"],bsdf.inputs["Base Color"])
    normal=nodes.new("ShaderNodeTexImage");normal.image=bpy.data.images.load(str(src/(kind+"-normal.png")),check_existing=True);normal.image.colorspace_settings.name="Non-Color"
    nm=nodes.new("ShaderNodeNormalMap");nm.inputs["Strength"].default_value=.8;links.new(normal.outputs["Color"],nm.inputs["Color"]);links.new(nm.outputs["Normal"],bsdf.inputs["Normal"])
    rough=nodes.new("ShaderNodeTexImage");rough.image=bpy.data.images.load(str(src/(kind+"-roughness.png")),check_existing=True);rough.image.colorspace_settings.name="Non-Color"
    sep=nodes.new("ShaderNodeSeparateColor");links.new(rough.outputs["Color"],sep.inputs["Color"]);links.new(sep.outputs["Green"],bsdf.inputs["Roughness"])
    # All four tiles use the same relative pigment and repeated scale that
    # the runtime floor uses, viewed under an oblique key light.
    bpy.ops.mesh.primitive_grid_add(size=2.2,x_subdivisions=33,y_subdivisions=33,location=((i%2-.5)*2.5,(.5-i//2)*2.55,0.))
    obj=bpy.context.object;obj.name=kind
    for v in obj.data.vertices:
        x,y=v.co[:2];v.co.z=.035*sin(x*3.3)*cos(y*2.8)+.016*sin((x+y)*8)
    obj.data.update()
    obj.data.materials.append(mat)
    for f in obj.data.polygons:f.use_smooth=True
scene=bpy.context.scene;scene.render.engine="CYCLES";scene.cycles.samples=48;scene.cycles.use_denoising=True
scene.render.resolution_x=1200;scene.render.resolution_y=1000;scene.render.resolution_percentage=100
scene.world.color=(.18,.18,.18);scene.view_settings.view_transform="AgX"
bpy.ops.mesh.primitive_plane_add(size=100,location=(0,0,-.085));base=bpy.context.object
mat=bpy.data.materials.new("slate backing");mat.diffuse_color=(.068,.085,.10,1.);base.data.materials.append(mat)
for loc,energy,size in [((2,-4,7),1200,5),((-4,2,5),700,4),((3,4,3),900,3)]:
    bpy.ops.object.light_add(type="AREA",location=loc);lamp=bpy.context.object;lamp.data.energy=energy;lamp.data.size=size;lamp.rotation_euler=(-lamp.location).to_track_quat("-Z","Y").to_euler()
bpy.ops.object.camera_add(location=(0,-6.8,7.9));camera=bpy.context.object;camera.rotation_euler=(-camera.location).to_track_quat("-Z","Y").to_euler();camera.data.type="ORTHO";camera.data.ortho_scale=5.8;scene.camera=camera
scene.render.image_settings.file_format="PNG";scene.render.filepath=str(out/"battle-material-proof.png")
bpy.ops.wm.save_as_mainfile(filepath=str(out/"battle-material-proof.blend"))
bpy.ops.render.render(write_still=True)
