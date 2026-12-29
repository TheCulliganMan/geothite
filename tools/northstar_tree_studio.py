"""Editable Minnesota woodland in Blender with the two in-game growth states."""
import json
from math import cos, radians, sin, tau
from pathlib import Path
import sys

import bpy

from northstar_woodcut import V, Z, clamp, dye, ramp
from northstar_boughs import foliage
from northstar_hardwoods import TREES

ROOT = Path(__file__).resolve().parents[1]
STUDIO = ROOT / "art/northstar-authored"
OUTPUT = ROOT / "crates/crystal-voxel-view/models/northstar_woodlands"
DRAFT = ROOT / "target/northstar-model-art-1228"


def grow(name):
    tree = TREES[name]()
    foliage(tree)
    tree.tip = max(p.z for p in tree.leaves.coords())
    a, b, c = tree.layers()
    print(f"{name} • wood {a.count()} leaves {b.count()} winter {c.count()}"
          f" • silhouette {a.count(True)+b.count(True)} / {a.count(True)+c.count(True)}", flush=True)
    return tree


def save(tree):
    content = dict(name=tree.stock.name, height=round(tree.tip, 6),
                   stem=tree.wood.source(), leaves=tree.leaves.source(), winter=tree.winter.source())
    path = OUTPUT / (tree.stock.name + ".mesh.json")
    path.write_text(json.dumps(content, separators=(",", ":")) + "\n", encoding="utf8")


def look(obj, target):
    obj.rotation_euler = (V(target) - obj.location).to_track_quat("-Z", "Y").to_euler()


def pigment():
    mat = bpy.data.materials.new("Northstar • painted wood and leaves")
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes.get("Principled BSDF")
    v = mat.node_tree.nodes.new("ShaderNodeVertexColor")
    v.layer_name = "Paint"
    mat.node_tree.links.new(v.outputs["Color"], bsdf.inputs["Base Color"])
    bsdf.inputs["Roughness"].default_value = .79
    bsdf.inputs["Specular IOR Level"].default_value = .15
    return mat


def shape(layer, title, ink, outline=False):
    pos, normal, color, flex, faces = [], [], [], [], []
    for patch in layer.parts(outline):
        start = len(pos)
        for p, n, rgb, motion in patch.vertices:
            pos.append(p)
            normal.append(n)
            color.append((*rgb, 1.))
            flex.append(motion)
        faces += [(start+i, start+j, start+k) for i, j, k in patch.triangles]
    mesh = bpy.data.meshes.new(title)
    mesh.from_pydata(pos, [], faces)
    mesh.update()
    for face in mesh.polygons:
        face.use_smooth = True
    mesh.normals_split_custom_set_from_vertices(normal)
    attr = mesh.color_attributes.new(name="Paint", type="FLOAT_COLOR", domain="POINT")
    attr.data.foreach_set("color", [v for c in color for v in c])
    bend = mesh.attributes.new(name="Leaf motion", type="FLOAT", domain="POINT")
    bend.data.foreach_set("value", flex)
    mesh.materials.append(ink)
    return bpy.data.objects.new(title, mesh)


def setup(snow=False):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 12
    scene.cycles.use_denoising = True
    scene.cycles.max_bounces = 3
    scene.view_settings.view_transform = "Khronos PBR Neutral"
    scene.render.resolution_percentage = 100
    scene.world = bpy.data.worlds.new("Clear sky")
    scene.world.color = (.46, .604, .86)
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGB"
    studio = bpy.data.collections.new("Studio • removable")
    scene.collection.children.link(studio)

    def add(obj):
        studio.objects.link(obj)
        bpy.context.collection.objects.unlink(obj)
        return obj
    bpy.ops.mesh.primitive_plane_add(size=340, location=(0, 0, -.012))
    floor = add(bpy.context.object)
    mat = bpy.data.materials.new("Snow" if snow else "Meadow")
    mat.diffuse_color = (*(dye(0xc2d9ed) if snow else dye(0x809669)), 1.)
    mat.roughness = 1.
    floor.data.materials.append(mat)
    bpy.ops.object.light_add(type="SUN", location=(-3.4, -1.7, 5.))
    sun = add(bpy.context.object)
    sun.data.energy = 3.04
    sun.data.angle = .125
    sun.data.color = (1., .875, .735)
    look(sun, (0, 0, 0))
    bpy.ops.object.light_add(type="AREA", location=(2., 5., 8.))
    rim = add(bpy.context.object)
    rim.data.energy = 530.
    rim.data.color = (1., .89, .72)
    rim.data.shape = 'DISK'
    rim.data.size = 8.
    look(rim, (0, 0, 3))
    bpy.ops.object.camera_add(location=(0, -18, 8))
    scene.camera = add(bpy.context.object)
    scene.camera.data.type = 'ORTHO'
    return scene


def portrait(trees, name, tilt=16, snow=False, outline=False, final=False):
    scene = setup(snow)
    ink = pigment()
    width = sum((3.98 if t.stock.name == "birch" else 5.13) for t in trees)
    scene.render.resolution_x = int(465 * len(trees))
    scene.render.resolution_y = 728
    center = 2.89
    scene.camera.location = (0., -35. * cos(radians(tilt)), center + 35. * sin(radians(tilt)))
    look(scene.camera, (0., 0., center))
    scene.camera.data.ortho_scale = width + .08
    cursor = -.5 * width
    for t in trees:
        code = t.stock.name
        cell = 3.98 if code == "birch" else 5.13
        g = bpy.data.collections.new(code.capitalize())
        scene.collection.children.link(g)
        for layer in t.layers():
            obj = shape(layer, code.capitalize() + " • " + layer.name, ink, outline)
            g.objects.link(obj)
            obj.location.x = cursor + cell * .5
            obj.rotation_euler.z = .234
            obj.scale.z = t.height / t.tip
            hidden = layer == (t.leaves if snow else t.winter)
            obj.hide_render = hidden
            obj.hide_set(hidden)
        cursor += cell
    path = STUDIO if final else DRAFT
    if final and not snow and not outline:
        bpy.context.preferences.filepaths.save_version = 0
        bpy.ops.wm.save_as_mainfile(filepath=str(path / (name + ".blend")), compress=True)
    suffix = ("-snow" if snow else "") + ("-far" if outline else "") + ("-preview" if final else "")
    scene.render.filepath = str(path / (name + suffix + ".png"))
    bpy.ops.render.render(write_still=True)


def study(args):
    batch = [grow(code) for code in args[2:]]
    mode = args[1]
    portrait(batch, args[0], tilt=34 if mode == "high" else 14,
             snow=mode == "snow", outline=mode == "far")
