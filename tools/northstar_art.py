"""Shared, editable Northstar Blender mesh and studio tools."""
from math import cos, pi, sin, tau
from pathlib import Path
import os

import bpy
from mathutils import Matrix, Vector

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "art" / "northstar-authored"
MODELS = ROOT / "crates" / "crystal-voxel-view" / "models"
stage = studio = None
swatches = {}


def begin(name):
    global stage, studio
    bpy.ops.wm.read_factory_settings(use_empty=True)
    swatches.clear()
    scene = bpy.context.scene
    stage = bpy.data.collections.new(name)
    scene.collection.children.link(stage)
    studio = bpy.data.collections.new("Review lighting and camera")
    scene.collection.children.link(studio)
    return scene, stage, studio


def linear(hex_rgb):
    channels = bytes.fromhex(hex_rgb)
    return tuple(((c / 255 + 0.055) / 1.055) ** 2.4 if c > 10 else c / 3294.6
                 for c in channels)


def paint(name, hex_rgb, rough=0.68, metal=0, emission=0):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    surface = mat.node_tree.nodes["Principled BSDF"]
    color = (*linear(hex_rgb), 1)
    mat.diffuse_color = color
    surface.inputs["Base Color"].default_value = color
    surface.inputs["Roughness"].default_value = rough
    surface.inputs["Metallic"].default_value = metal
    if emission:
        surface.inputs["Emission Color"].default_value = color
        surface.inputs["Emission Strength"].default_value = emission
    swatches[name] = mat
    return name


def ramp(prefix, colors, rough=0.68, metal=0):
    return [paint(f"{prefix} {i+1}", rgb, rough, metal)
            for i, rgb in enumerate(colors.split())]


class Work:
    """Keep related joinery and rock courses editable as individual assemblies."""
    def __init__(self, name, origin=(0, 0, 0), yaw=0):
        self.name = name
        self.origin = Vector(origin)
        self.rotation = Matrix.Rotation(yaw, 3, "Z")
        self.points, self.polys, self.slots = [], [], []
        self.paint = {}

    def verts(self, points):
        base = len(self.points)
        self.points.extend(self.origin + self.rotation @ Vector(p) for p in points)
        return list(range(base, len(self.points)))

    def face(self, ids, ink):
        self.polys.append(tuple(ids))
        self.slots.append(self.paint.setdefault(ink, len(self.paint)))

    def panel(self, points, ink):
        self.face(self.verts(points), ink)

    def connect(self, low, high, ink):
        for i in range(len(low)):
            j = (i + 1) % len(low)
            self.face([low[i], low[j], high[j], high[i]],
                      ink[i] if isinstance(ink, list) else ink)

    def prism(self, loop, dz, ink):
        a = self.verts(loop)
        b = self.verts(Vector(p) + Vector(dz) for p in loop)
        self.face(a[::-1], ink)
        self.face(b, ink)
        self.connect(a, b, ink)

    def box(self, x, y, z, width, depth, height, ink, yaw=0):
        corner = Vector((x, y, z - height / 2))
        u = Vector((cos(yaw), sin(yaw), 0)) * (0.5 * width)
        v = Vector((-sin(yaw), cos(yaw), 0)) * (0.5 * depth)
        self.prism([corner-u-v, corner+u-v, corner+u+v, corner-u+v],
                   (0, 0, height), ink)

    def bore(self, a, b, radius, ink, sides=10, end_radius=None):
        a, b = Vector(a), Vector(b)
        axis = (b-a).normalized()
        right = axis.orthogonal().normalized()
        up = axis.cross(right)
        rays = [right * cos(i*tau/sides) + up * sin(i*tau/sides) for i in range(sides)]
        low = self.verts(a + d * radius for d in rays)
        high = self.verts(b + d * (radius if end_radius is None else end_radius) for d in rays)
        self.face(low[::-1], ink)
        self.face(high, ink)
        self.connect(low, high, ink)

    def arch(self, x, y, z, radius, width, depth, ink, start=0, end=pi, count=28):
        for i in range(count):
            a = start + i * (end - start) / count
            b = start + (i + 1) * (end - start) / count
            self.prism([(x + r * cos(t), y, z + r * sin(t))
                        for r, t in [(radius, a), (radius, b),
                                     (radius - width, b), (radius - width, a)]],
                       (0, -depth, 0), ink)

    def finish(self, bevel=0, steps=1):
        mesh = bpy.data.meshes.new(self.name)
        mesh.from_pydata(self.points, [], self.polys)
        for name in self.paint:
            mesh.materials.append(swatches[name])
        mesh.polygons.foreach_set("material_index", self.slots)
        mesh.update()
        obj = bpy.data.objects.new(self.name, mesh)
        stage.objects.link(obj)
        if bevel:
            mod = obj.modifiers.new("Eased edges", "BEVEL")
            mod.width = bevel
            mod.segments = steps
            mod.limit_method = "ANGLE"
            mod.angle_limit = 0.62
            mod.harden_normals = True
            weighted = obj.modifiers.new("Highlight planes", "WEIGHTED_NORMAL")
            weighted.keep_sharp = True
        return obj


def ray(a):
    return Vector((cos(a), sin(a), 0))


class Botanical(Work):
    """Leave the folded petal creases sharp against softly rounded stems."""
    def __init__(self, name):
        super().__init__(name)
        self.polished = []

    def finish(self):
        obj = super().finish()
        for i in self.polished:
            obj.data.polygons[i].use_smooth = True
        return obj


def stalk(b, points, radii, ink, sides=5):
    # Parallel-transport the frame around a curved stem, including the
    # return of the pedicel over the downward-facing columbine.
    first = len(b.polys)
    last = None
    for i, p in enumerate(points):
        direction = (points[min(i + 1, len(points) - 1)] - points[max(0, i - 1)]).normalized()
        if i == 0:
            face = direction.orthogonal().normalized()
        cross = direction.cross(face).normalized()
        face = cross.cross(direction)
        ring = b.verts(p + (face * cos(tau * j / sides) + cross * sin(tau * j / sides))
                       * radii[i] for j in range(sides))
        if i == 0:
            b.face(ring[::-1], ink)
        else:
            b.connect(last, ring, ink)
        last = ring
    b.face(last, ink)
    b.polished.extend(range(first + 1, len(b.polys) - 1))


def bead(b, base, axis, width, ink, sides=6):
    # A flattened calyx, berry or grain, with one off-center glint plane.
    normal = axis.normalized()
    u = normal.orthogonal().normalized()
    v = normal.cross(u)
    first = len(b.polys)
    rays = [(u*cos(j*tau/sides) + v*sin(j*tau/sides)) for j in range(sides)]
    glossy = isinstance(b, Botanical)
    ring = b.verts(base + axis * .37 + width * r for r in rays)
    high = ring
    if glossy:
        high = b.verts(base + axis * .76 + width * r * .82 for r in rays)
        b.connect(ring, high, ink[1])
    a, c = b.verts([base, base + axis])
    for j in range(sides):
        k = (j + 1) % sides
        b.face([a, ring[k], ring[j]], ink[0])
        b.face([c, high[j], high[k]], ink[1])
    if glossy:
        b.polished.extend(range(first, len(b.polys)))


def blade(b, root, delta, side, lift, color, broad=False):
    # A solid with a raised midrib and turned-down rim. Its upper facets
    # meet at a continuous vein from the socket to the very tip.
    normal = delta.cross(side).normalized()
    if normal.z < 0:
        normal = -normal
        side = -side
    crest = root + delta * (.56 if broad else .43) + lift
    points = [root, crest - side]
    if broad:
        points.append(root + delta * .88 - side * .64 + lift * .52)
    points.append(root + delta)
    if broad:
        points.append(root + delta * .91 + side * .53 + lift * .39)
    points.append(crest + side)
    rim = b.verts(points)
    ridge, bottom = b.verts([crest + normal * side.length * .38,
                            crest - normal * side.length * .11])
    for j, a in enumerate(rim):
        c = rim[(j + 1) % len(rim)]
        b.face([a, c, ridge], color[1] if j < len(rim) // 2 else color[2])
        b.face([a, bottom, c], color[0])


def aim(obj, target):
    obj.rotation_euler = (Vector(target) - obj.location).to_track_quat("-Z", "Y").to_euler()


def light(name, position, target, color, power, width):
    data = bpy.data.lights.new(name, "AREA")
    data.shape = "DISK"
    data.color = color
    data.energy = power
    data.size = width
    obj = bpy.data.objects.new(name, data)
    studio.objects.link(obj)
    obj.location = position
    aim(obj, target)


def reference_meshes(filename, names):
    """Load already-authored scenery for the studio only, linked by relative path."""
    with bpy.data.libraries.load(str(SOURCE / (filename + ".blend")), link=True) as (_, data):
        data.objects = list(names)
    return {original.name:original.data for original in data.objects}


def link_studio_libraries():
    """Resolve local references against the final authoring scene.

    Loading a subsequent library in an untitled document can remove the
    leading double slash of an earlier relative link. Keep paths absolute
    while assembling, then make all direct links relative together.
    """
    changed = []
    for library in bpy.data.libraries:
        if library.parent:
            continue
        name = library.name
        if Path(name).name != name or not name.endswith(".blend"):
            continue
        for directory in (SOURCE, MODELS / "northstar_species"):
            path = directory / name
            relative = Path(os.path.relpath(path, SOURCE))
            if Path(library.filepath) in (relative, path) and path.is_file():
                library.filepath = "//" + relative.as_posix()
                changed.append(name)
                break
    return changed


def export(path):
    path.parent.mkdir(exist_ok=True)
    bpy.ops.object.select_all(action="DESELECT")
    for part in stage.objects:
        part.select_set(True)
    bpy.context.view_layer.objects.active = next(iter(stage.objects))
    bpy.ops.export_scene.gltf(
        filepath=str(path), use_selection=True,
        export_format="GLB", export_yup=True, export_apply=True, export_normals=True,
        export_animations=False, export_materials="EXPORT", export_texcoords=False,
    )


def preview(name, width=1344, height=756, samples=12):
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.samples = samples
    scene.cycles.use_denoising = True
    scene.cycles.max_bounces = 5
    scene.render.resolution_x = width
    scene.render.resolution_y = height
    scene.render.resolution_percentage = 100
    scene.view_settings.view_transform = "AgX"
    scene.view_settings.look = "AgX - Medium High Contrast"
    scene.render.image_settings.file_format = "PNG"
    scene.render.filepath = "//" + name + "-preview.png"
    bpy.context.preferences.filepaths.save_version = 0
    link_studio_libraries()
    bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE / (name + ".blend")), compress=True,
                               relative_remap=False)
    scene.render.filepath = str(SOURCE / (name + "-preview.png"))
    bpy.ops.render.render(write_still=True)
