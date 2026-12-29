"""Make the painted studio surfaces practical for a live skinned mesh.

Work on the open, disposable copy of the individual artist file. Only the
collection belonging to the Pokémon is used. Cameras, lights and the ground
plane are deliberately outside that collection.
"""

from dataclasses import dataclass

import bpy
from mathutils.bvhtree import BVHTree
import numpy as np


def field(items, key, width=1, dtype=np.float32):
    result = np.empty(len(items) * width, dtype=dtype)
    items.foreach_get(key, result)
    return result.reshape(len(items), width)


def objects(scene, name):
    group = next((c for c in scene.collection.children
                  if c.name.casefold() == name.casefold()), None)
    if not group:
        raise ValueError(f"Missing {name} collection in {scene.name}")
    return [o for o in group.all_objects if o.type in {"MESH", "CURVE", "SURFACE"}
            and not o.hide_render]


@dataclass
class Surface:
    owner: object
    points: np.ndarray
    normals: np.ndarray
    colors: np.ndarray
    triangles: np.ndarray
    deltas: np.ndarray
    gloss: float


def vector(attribute):
    return np.array(attribute.default_value[:3], dtype=np.float32)


def pigment(mesh, material):
    """Read the flat pigment at the entrance to the cel paint node.

    A painted spot is a signed scalar attribute, not a UV texture. Preserve
    its contour before the game applies its own light and surface finish.
    """
    tree = material.node_tree if material and material.use_nodes else None
    target = next((n for n in tree.nodes if n.type == "GROUP" and
                   "Pigment" in n.inputs), None) if tree else None
    bands = []
    output = target.inputs["Pigment"] if target else None
    gloss = target.inputs["Gloss"].default_value if target and "Gloss" in target.inputs else 0.
    colors = None
    while output and output.is_linked:
        node = output.links[0].from_node
        if node.type == "VERTEX_COLOR":
            layer = mesh.color_attributes.get(node.layer_name)
            if layer and layer.domain == "POINT":
                colors = field(layer.data, "color", 4)[:, :3]
            break
        if node.type == "RGB":
            colors = vector(node.outputs[0])
            break
        if node.type != "MIX_RGB" or node.blend_type != "MIX":
            break
        if node.inputs[0].is_linked:
            ramp = node.inputs[0].links[0].from_node
            if ramp.type == "MAP_RANGE" and ramp.inputs[0].is_linked:
                source = ramp.inputs[0].links[0].from_node
                layer = mesh.attributes.get(getattr(source, "attribute_name", ""))
                if layer and layer.data_type == "FLOAT" and layer.domain == "POINT":
                    a, b = [i.default_value for i in ramp.inputs[1:3]]
                    sign = 1. if a < b else -1.
                    edge = sign * (field(layer.data, "value") - .5 * (a + b))
                    bands.append((edge, vector(node.inputs[2])))
        output = node.inputs[1]
    if colors is None and output and not output.is_linked:
        colors = vector(output)
    if colors is None:
        layer = mesh.color_attributes.get("Pigment")
        if layer and layer.domain == "POINT":
            colors = field(layer.data, "color", 4)[:, :3]
        elif material:
            colors = np.array(material.diffuse_color[:3], dtype=np.float32)
        else:
            colors = np.full(3, .5, np.float32)
    # The last paint on an edge wins. Several sculpts have repeated coats,
    # or use two precisely complementary masks for a cuff. Cutting through
    # an already split boundary creates slivers and frayed dark outlines.
    layers = []
    for edge, color in bands:
        if any(np.array_equal(edge, seen) for seen, _ in layers):
            continue
        if any(np.array_equal(edge, -seen) for seen, _ in layers):
            colors = color
            break
        layers.append((edge, color))
    return np.broadcast_to(colors, (len(mesh.vertices), 3)), layers[::-1], gloss


def cut_band(vertices, triangles, column, color):
    """Cut only triangles crossed by a painted edge.

    Adjacent faces share both intersections. Coincident vertices on opposite
    sides have distinct pigments and identical normals and motion channels.
    """
    height = vertices[:, column]
    inside = height > 0.
    flags = inside[triangles]
    split = flags.any(axis=1) & ~flags.all(axis=1)
    if not split.any():
        vertices[inside, 6:9] = color
        return vertices, triangles
    mixed = triangles[split]
    sides = flags[split]
    # Rotate each triangle to put the lone vertex first, keeping its winding.
    tip = np.argmax(sides == (sides.sum(axis=1) == 1)[:, None], axis=1)
    row = np.arange(len(tip))
    a, b, c = [mixed[row, (tip + k) % 3] for k in range(3)]
    endpoints = np.stack([np.tile(a, 2), np.concatenate((b, c))], axis=1)
    edges, lookup = np.unique(np.sort(endpoints, axis=1), axis=0, return_inverse=True)
    left, right = edges.T
    t = (height[left] / (height[left] - height[right]))[:, None]
    # Avoid zero-width triangles where an original vertex is on the boundary.
    t = np.clip(t, .0005, .9995)
    seam = vertices[left] + (vertices[right] - vertices[left]) * t
    seam[:, column] = 0.
    n = len(seam)
    start = len(vertices)
    vertices = np.concatenate([vertices, seam, seam])
    vertices[:start, 6:9][inside] = color
    vertices[start+n:, 6:9] = color
    s1, s2 = np.split(start + lookup.reshape(-1), 2)
    near, far = n * inside[a], n * ~inside[a]
    tip = np.stack((a, s1 + near, s2 + near), axis=1)
    outer = np.stack((s1 + far, b, c), axis=1)
    inner = np.stack((s1 + far, c, s2 + far), axis=1)
    triangles = np.concatenate((triangles[~split], tip, outer, inner))
    return vertices, triangles


def write_shapes(obj):
    """Interpolate each local deformation through the same subdivision and
    collapse operations as the rest shape. Never decimate poses separately.
    """
    if obj.type != "MESH" or not obj.data.shape_keys:
        return []
    mesh = obj.data
    names = []
    for index, key in enumerate(mesh.shape_keys.key_blocks[1:]):
        name = f"Figure displacement {index}"
        layer = mesh.attributes.new(name, "FLOAT_VECTOR", "POINT")
        delta = field(key.data, "co", 3) - field(key.relative_key.data, "co", 3)
        layer.data.foreach_set("vector", delta.reshape(-1))
        names.append(layer.name)
    return names


def transfer_sculpt(mesh, names):
    """Sample the original sculpt again at the positions chosen by collapse.

    Interpolating attributes through arbitrary edge collapses drags the
    paint and the closing edges of eyes out of alignment. Sample all of
    them, including deformation vectors, on the same source triangles.
    """
    positions = field(mesh.vertices, "co", 3)
    mesh.calc_loop_triangles()
    triangles = field(mesh.loop_triangles, "vertices", 3, np.int32)
    tree = BVHTree.FromPolygons(positions.tolist(), triangles.tolist(), all_triangles=True)
    normals = field(mesh.vertices, "normal", 3)
    colors, bands, gloss = pigment(mesh, mesh.materials[0] if mesh.materials else None)
    motion = [field(mesh.attributes[name].data, "vector", 3) for name in names]
    attrs = np.concatenate([normals, colors, *motion, *(edge for edge, _ in bands)], axis=1)
    paints = [color for _, color in bands]

    def project(target):
        hits = [tree.find_nearest(p) for p in target.tolist()]
        points = np.array([list(hit[0]) for hit in hits])
        corners = triangles[[hit[2] for hit in hits]]
        a, b, c = positions[corners].transpose(1, 0, 2)
        e, f, d = b-a, c-a, points-a
        def dot(x, y):
            return np.einsum("ij,ij->i", x, y)
        u, v, w = dot(e, e), dot(e, f), dot(f, f)
        inverse = 1. / np.maximum(1.e-24, u*w - v*v)
        x = np.clip((dot(d, e)*w - dot(d, f)*v) * inverse, 0., 1.)
        y = np.clip((dot(d, f)*u - dot(d, e)*v) * inverse, 0., 1.-x)
        values = np.einsum("ni,nij->nj", np.column_stack([1.-x-y, x, y]), attrs[corners])
        return np.column_stack([target, values]), paints, gloss
    return project


def reduce_geometry(items, keys, budget):
    # Preserve small expressive parts and allocate the balance by surface
    # area and sculpt complexity. A painted body receives a larger share.
    graph = bpy.context.evaluated_depsgraph_get()
    plans = []
    for obj in items:
        mesh = obj.evaluated_get(graph).data
        if obj.type != "MESH":
            plans.append((obj, 0., 0, 0))
            continue
        count = len(mesh.vertices)
        dx, dy, dz = obj.dimensions
        area = max(.0001, dx * dy + dy * dz + dz * dx)
        detail = 1. + .17 * min(5, sum(a.data_type == "FLOAT" and
                        a.domain == "POINT" for a in mesh.attributes))
        mass = min(count, 60000) ** .39 * area ** .36 * detail
        plans.append((obj, mass, count, len(mesh.loops) - 2 * len(mesh.polygons)))
    available = max(budget * .68, budget - 29 * len(items))
    per_unit = available / max(.001, sum(p[1] for p in plans))
    transfer = {}
    reductions = []
    for (obj, mass, count, faces), names in zip(plans, keys):
        target = min(count, round(29 + mass * per_unit))
        if faces <= 2 * target or not count:
            continue
        mesh = obj.evaluated_get(graph).data
        if len(mesh.materials) <= 1 and (names or any(a.data_type == "FLOAT"
                                                        for a in mesh.attributes)):
            transfer[obj] = transfer_sculpt(mesh, names)
    for obj, mass, count, faces in plans:
        target = min(count, round(29 + mass * per_unit))
        if faces <= 2 * target or not count:
            continue
        modifier = obj.modifiers.new("Field silhouette", "DECIMATE")
        modifier.decimate_type = "COLLAPSE"
        modifier.ratio = max(.0001, (2 * target - 4) / faces)
        modifier.use_collapse_triangulate = True
        reductions.append(modifier)
    return transfer, reductions


def attributes(mesh, points, faces, keys):
    normals = field(mesh.vertices, "normal", 3)
    material = mesh.materials[0] if mesh.materials else None
    colors, bands, gloss = pigment(mesh, material)
    if len(mesh.materials) > 1:
        colors = colors.copy()
        indices = field(mesh.loop_triangles, "material_index", 1, np.int32).ravel()
        for i, m in enumerate(mesh.materials[1:], 1):
            selected = np.unique(faces[indices == i])
            if selected.size:
                other, _, _ = pigment(mesh, m)
                colors[selected] = other[selected]
    motion = [field(mesh.attributes[name].data, "vector", 3) for name in keys]
    attrs = np.concatenate([points, normals, colors, *motion, *(edge for edge, _ in bands)], axis=1)
    return attrs, [color for _, color in bands], gloss


def part(obj, mesh, keys, project):
    mesh.calc_loop_triangles()
    if not len(mesh.loop_triangles):
        return None
    faces = field(mesh.loop_triangles, "vertices", 3, np.int32)
    points = field(mesh.vertices, "co", 3)
    attrs, paints, gloss = project(points) if project else attributes(mesh, points, faces, keys)
    for j, color in enumerate(paints):
        attrs, faces = cut_band(attrs, faces, 9 + 3*len(keys) + j, color)
    # Loose controls are not part of the drawable silhouette.
    used, mapping = np.unique(faces, return_inverse=True)
    attrs = attrs[used]
    normals = attrs[:, 3:6]
    normals /= np.maximum(.00001, np.linalg.norm(normals, axis=1))[:, None]
    deltas = attrs[:, 9:9+3*len(keys)].reshape(len(attrs), len(keys), 3)
    return Surface(obj, attrs[:, :3], normals, np.clip(attrs[:, 6:9], 0., 1.),
                   mapping.reshape(-1, 3), deltas, gloss)


def surfaces(scene, items, budget=13200):
    scene.frame_set(1)
    channels = {}
    keys = []
    for x in items:
        if x.type == "MESH" and x.data not in channels:
            channels[x.data] = write_shapes(x)
        keys.append(channels.get(x.data, []))
    transfer, reductions = reduce_geometry(items, keys, budget)
    # Painted edges add vertices after simplification. A patterned figure
    # needs more of its allocation there than a single-color sculpture.
    for _ in range(6):
        graph = bpy.context.evaluated_depsgraph_get()
        result = []
        for x, names in zip(items, keys):
            owner = x.evaluated_get(graph)
            mesh = owner.to_mesh(preserve_all_data_layers=True, depsgraph=graph)
            try:
                entry = part(x, mesh, names, transfer.get(x))
                if entry is not None:
                    result.append(entry)
            finally:
                owner.to_mesh_clear()
        size = sum(len(part.points) for part in result)
        if size <= 20000:
            return result
        ratio = min(.92, (18700. / size) ** 1.28)
        for modifier in reductions:
            modifier.ratio = max(.0001, modifier.ratio * ratio)
    raise ValueError(f"Painted surfaces need {size} vertices")
