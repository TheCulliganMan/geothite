"""Refine only Cindore's original editable slag plates (Blender CPU script).

Invoke on the original authored Cindore.blend, in a disposable worktree:
  blender -b art/minnesota-studio/iron-range/Cindore.blend --factory-startup \
    --disable-autoexec -t 1 --python-exit-code 1 --python tools/refine-cindore-slag-studio.py
Then export only Cindore with tools/build-northstar-figures.py.
The existing animation controls and sole shape-key deltas remain unchanged.
"""
from pathlib import Path
import json

import bpy
import numpy as np
from mathutils import Vector

EXPECTED = Path(__file__).resolve().parents[1] / "art/minnesota-studio/iron-range/Cindore.blend"
assert Path(bpy.data.filepath).resolve() == EXPECTED, "Refinement is limited to the exact local Cindore source"
assert not bpy.context.scene.get("northstar_cindore_slag_facets"), "Do not repeatedly sculpt the same file"


def rgb(s):
    c = np.array(list(bytes.fromhex(s))) / 255.
    return np.where(c <= .04045, c / 12.92, ((c + .055) / 1.055)**2.4)


def points(data):
    return np.array([tuple(v.co) for v in data], dtype=np.float64)


def link_pigment(material):
    """Follow the artist's existing base pigment, preserving heated seam masks."""
    tree = material.node_tree
    node = tree.nodes.new("ShaderNodeVertexColor")
    node.name = "Iron Range slag facet pigment"
    node.label = "Slag facets from the actual cleavage planes"
    node.layer_name = "Pigment"
    cel = next(n for n in tree.nodes if n.type == "GROUP" and "Pigment" in n.inputs)
    principled = next(n for n in tree.nodes if n.type == "BSDF_PRINCIPLED")
    def bind(input_socket):
        for _ in range(20):
            if not input_socket.is_linked:
                tree.links.new(node.outputs["Color"], input_socket)
                return
            source = input_socket.links[0].from_node
            if source == node:
                return
            if source.type == "RGB":
                for link in tuple(source.outputs[0].links):
                    tree.links.new(node.outputs["Color"], link.to_socket)
                return
            if source.type == "MIX_RGB":
                input_socket = source.inputs[1]
                continue
            raise RuntimeError(f"Unknown pigment chain {material.name}: {source.type}")
        raise RuntimeError("Pigment chain is cyclic")
    bind(cel.inputs["Pigment"])
    bind(principled.inputs["Base Color"])


def plates(obj):
    idx = int(obj.name.split(".")[1]) if "." in obj.name else 0
    # The mirrored side rocks share the same geology, not unrelated random
    # polygons. They still turn with Curl L/R and existing body controls.
    mirror = 10 <= idx <= 17
    seed = idx - 8 if mirror else idx
    rng = np.random.default_rng(1908 + seed)
    mesh = obj.data
    keys = mesh.shape_keys.key_blocks if mesh.shape_keys else None
    original = points(keys[0].data if keys else mesh.vertices)
    low, high = original.min(axis=0), original.max(axis=0)
    center, half = (low + high) / 2., (high - low) / 2.
    q = (original - center) / half
    if mirror:
        q[:, 0] *= -1
    # Tilt broad cleavage faces independently and truncate only the slag's
    # corners. Most of the old boulder remains volume-bearing. Small bevel
    # faces prevent a perfect Lego cube or a sphere of tiny random facets.
    normals, offsets = [], []
    for axis in range(3):
        for sign in (-1, 1):
            v = rng.uniform(-.14, .14, 3)
            v[axis] = sign
            normals.append(v)
            offsets.append(1. + rng.uniform(-.025, .025))
    for a,b in [(0,1),(0,2),(1,2)]:
        for sa in (-1,1):
            for sb in (-1,1):
                v = np.zeros(3);v[a]=sa;v[b]=sb
                normals.append(v)
                offsets.append(rng.uniform(1.60,1.78))
    for a in (-1,1):
        for b in (-1,1):
            for c in (-1,1):
                normals.append(np.array([a,b,c],float))
                offsets.append(rng.uniform(2.08,2.26))
    normals=np.array(normals);offsets=np.array(offsets)
    # Actual support-plane intersections create broad slabs and chipped
    # bevels; no floating pieces or changes in topology are introduced.
    plane = q @ (normals / offsets[:,None]).T
    radial = q / np.maximum(.00001,plane.max(axis=1))[:,None]
    feet = idx in (8,16)
    amount = .66 if feet else .91
    shaped = (1.-amount)*q + amount*radial
    if mirror:
        shaped[:,0] *= -1
    # Preserve the original local AABB exactly, hence the authored rock
    # seating and foot extremes. Change contours within that envelope only.
    a,b=shaped.min(axis=0),shaped.max(axis=0)
    final = low + (shaped-a)/(b-a)*(high-low)
    if feet:
        # Full original sole-bearing vertices keep their exact position;
        # the upper rock tapers into a short, chisel-shaped bearing foot.
        height=np.clip((original[:,2]-low[2])/(high[2]-low[2]),0.,1.)
        floor = np.clip(height/.22,0.,1.)
        strength=floor*floor*(3.-2.*floor)
        final[:, :2] = center[:2]+(final[:,:2]-center[:2])*(1.-.14*height[:,None])
        final=original+strength[:,None]*(final-original)
    # The real reverse sprite climbs like a slag heap to its central flame.
    # Narrow only the old horizontal cap stones and upper core; the original
    # arm pivots, face, living flare and foot-bearing region remain in place.
    if idx == 0:
        u=np.clip((original[:,2]-center[2])/(high[2]-center[2]),0.,1.)
        final[:,0]=center[0]+(final[:,0]-center[0])*(1.-.22*u*u)
    elif idx in (2,10):
        final[:,0]=center[0]+(final[:,0]-center[0])*.76
        obj.location.x *= .67
    elif idx in (3,11,18):
        final[:,0]=center[0]+(final[:,0]-center[0])*.90
        obj.location.x *= .88
    elif idx == 19:
        final[:,0]=center[0]+(final[:,0]-center[0])*.84
    delta = final-original
    if keys:
        old=[points(k.data) for k in keys]
        for k,values in zip(keys,old):
            for dst,p in zip(k.data,values+delta):dst.co=p
        for k,values in zip(keys[1:],old[1:]):
            assert np.max(np.abs((points(k.data)-points(keys[0].data))-(values-old[0])))<5.e-7
    for dst,p in zip(mesh.vertices,final):dst.co=p
    if idx == 0:
        # Retain the original named hot material and narrow its actual
        # signed paint mask, instead of piling a second painted stripe over
        # the old broad one in the exported runtime model.
        seam_attr=mesh.attributes['Seam 1']
        world=np.array([tuple(obj.matrix_world @ Vector(p)) for p in final])
        x,y,z=world.T
        seam=np.interp(z,[.12,.30,.49,.67,.88,1.10,1.34,1.60],[-.06,.09,-.08,.04,-.07,.07,-.045,.01])
        signed=np.minimum.reduce([.086-np.abs(x-seam), y-.11, z-.10])
        for dst,value in zip(seam_attr.data,signed):dst.value=float(value)
    # A local face shade follows the actual cleavage orientation. Broad
    # ground-shadow faces are charcoal, mineral fracture faces cooler gray.
    # No arbitrary new color, UV, or noisy tiny patches.
    facing=normals/np.linalg.norm(normals,axis=1,keepdims=True)
    light=np.clip(.50+.38*facing[:,2]+.09*facing[:,0]-.06*facing[:,1],0.,1.)
    shades=np.array([rgb("2a2430")+(rgb("847b83")-rgb("2a2430"))*v for v in light])
    # On an exact facet boundary share the two planes, so the cut material
    # does not sparkle. Deep inside a plate a single true facet determines it.
    top=plane.max(axis=1,keepdims=True)
    weight=np.exp(np.clip((plane-top)/.045,-30.,0.))
    color=(weight@shades)/weight.sum(axis=1,keepdims=True)
    attr=mesh.color_attributes['Pigment']
    for dst,c in zip(attr.data,color):dst.color=(float(c[0]),float(c[1]),float(c[2]),1.)
    for mod in obj.modifiers:
        if mod.type=='SUBSURF':
            # Keep the editable modifier, but not the old pillowy silhouette.
            mod.levels=0;mod.render_levels=0
    for poly in mesh.polygons:poly.use_smooth=False
    link_pigment(mesh.materials[0]);mesh.update()
    return dict(object=obj.name,vertices=len(original),mean_shift=float(np.linalg.norm(delta,axis=1).mean()),max_shift=float(np.linalg.norm(delta,axis=1).max()),keys=len(keys) if keys else 0)


scene=bpy.context.scene
scene.frame_set(1)
collection=next(c for c in scene.collection.children if c.name.casefold()=="cindore")
rocks=[o for o in collection.all_objects if o.type=="MESH" and o.name.split(".")[0]=="Ore"]
assert len(rocks)==20, "Only the original twenty ore surfaces are sculpted"
assert len(set(o.data for o in rocks))==20, "No shared mesh may be rewritten twice"
receipt=[plates(o) for o in rocks]
scene["northstar_cindore_slag_facets"]="fractured original ore, preserves sole and original animation"
bpy.context.preferences.filepaths.save_version=0
bpy.ops.wm.save_as_mainfile(filepath=str(EXPECTED),compress=True)
print(json.dumps(receipt,indent=2))
