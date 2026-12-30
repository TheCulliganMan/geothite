"""Editable Minnesota woodland in Blender across the in-game seasons."""
import json
from pathlib import Path
import bpy

from northstar_boughs import foliage
from northstar_hardwoods import TREES

ROOT = Path(__file__).resolve().parents[1]
STUDIO = ROOT / "art/northstar-authored"
OUTPUT = ROOT / "crates/crystal-voxel-view/models/northstar_woodlands"


def grow(name):
    tree = TREES[name]()
    foliage(tree)
    tree.tip = max(p.z for layer in (tree.leaves, tree.flowers, tree.fruit) for p in layer.coords())
    a, b, c, d = tree.layers()
    crop = max(tree.flowers.count(), tree.fruit.count())
    rim = max(tree.flowers.count(True), tree.fruit.count(True))
    print(f"{name} • wood {a.count()} leaves {b.count()} winter {c.count()} snow {d.count()}"
          f" • summer {a.count()+b.count()+crop} winter {a.count()+c.count()+d.count()}"
          f" • silhouette {a.count(True)+b.count(True)+rim} / {a.count(True)+c.count(True)+d.count(True)}", flush=True)
    return tree


def save(tree):
    content = dict(name=tree.stock.name, height=round(tree.tip, 6),
                   stem=tree.wood.source(), leaves=tree.leaves.source(),
                   winter=tree.winter.source(), snow=tree.snow.source())
    if tree.flowers.pieces:
        content["orchard"] = dict(flowers=tree.flowers.source(), fruit=tree.fruit.source())
    path = OUTPUT / (tree.stock.name + ".mesh.json")
    path.write_text(json.dumps(content, separators=(",", ":")) + "\n", encoding="utf8")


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


def shape(layer, title, ink):
    pos, normal, color, flex, faces = [], [], [], [], []
    for patch in layer.parts(False):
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


def save_group(trees, name):
    """Organize the editable model by species and seasonal layer."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    ink = pigment()
    pitch = [3.98 if tree.stock.name == "birch" else 5.13 for tree in trees]
    cursor = -.5 * sum(pitch)
    for tree, span in zip(trees, pitch):
        label = tree.stock.name.capitalize()
        group = bpy.data.collections.new(label)
        scene.collection.children.link(group)
        orchard = (tree.flowers, tree.fruit) if tree.flowers.pieces else ()
        for layer in (*tree.layers(), *orchard):
            obj = shape(layer, label + " • " + layer.name, ink)
            group.objects.link(obj)
            obj.location.x = cursor + span * .5
            obj.scale.z = tree.height / tree.tip
            off = layer in (tree.winter, tree.snow, tree.fruit)
            obj.hide_render = off
            obj.hide_set(off)
        cursor += span
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=str(STUDIO / (name + ".blend")), compress=True)
