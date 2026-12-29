"""Fit the authored 24 fps performance to the game's four-weight skin.

A carrier follows the original object hierarchy. Relative shape keys become
small, animated translation joints in their carrier's space. For example,
every point along an eyelid can keep its individual closing distance while
sharing the very same timing as the other eyelid and highlights.
"""

from collections import defaultdict
from dataclasses import dataclass

import numpy as np

from northstar_portraits import sculpt
from northstar_portraits.materials import surface

FRAMES = 144
CLIPS = (("idle", 0, 48), ("travel", 48, 80), ("attack", 80, 124), ("hit", 124, 144))
AXES = np.array([[1., 0., 0.], [0., 0., 1.], [0., -1., 0.]])


@dataclass
class Joint:
    role: str
    parent: int
    world: np.ndarray
    local: np.ndarray


@dataclass
class Skin:
    joints: list
    points: np.ndarray
    normals: np.ndarray
    colors: np.ndarray
    finish: np.ndarray
    triangles: np.ndarray
    bones: np.ndarray
    weights: np.ndarray
    bounds: dict


def role(obj):
    name = obj.name.lower().split(".")[0].strip()
    if name in {"head", "face", "neck", "balance"}:
        return name
    if name.endswith("master"):
        return "body"
    return "pivot"


def performance(scene, items):
    """Read the live evaluated controls before changing the mesh topology."""
    scene.frame_set(1)
    parents = [None]
    parent_indices = [-1]
    anchor = {None: 0}
    bind = {}
    values = {}

    def carrier(obj):
        if obj not in anchor:
            parent = carrier(obj.parent)
            if obj.type == 'EMPTY' or obj.animation_data or obj.constraints:
                anchor[obj] = len(parents)
                parents.append(obj)
                parent_indices.append(parent)
            else:
                anchor[obj] = parent
        return anchor[obj]

    for obj in items:
        carrier(obj)
        bind[obj] = np.asarray(obj.matrix_world)
        if obj.type == 'MESH' and obj.data.shape_keys:
            keys = obj.data.shape_keys
            values[keys] = np.empty((FRAMES, len(keys.key_blocks) - 1))
    paths = np.empty((len(parents), FRAMES, 4, 4))
    paths[0] = np.eye(4)
    for frame in range(FRAMES):
        scene.frame_set(frame + 1)
        for i, obj in enumerate(parents[1:], 1):
            paths[i, frame] = obj.matrix_world
        for keys, samples in values.items():
            samples[frame] = [key.value for key in keys.key_blocks[1:]]
    scene.frame_set(1)
    for samples in values.values():
        samples -= samples[0].copy()
    return parents, parent_indices, anchor, bind, paths, values


def simplex(curves, deltas, tolerance):
    """Enclose local motion in a point, segment, triangle, or tetrahedron.

    Work in the span of the key curves. An SVD in this small space gives
    the actual displacement variance over all frames, including coupled
    controls. Barycentric coordinates stay nonnegative for linear skinning.
    """
    u, scale, v = np.linalg.svd(curves, full_matrices=False)
    count = max(1, int(np.sum(scale > 1.e-6)))
    u = u[:, :count]
    samples = np.einsum('ik,nkj->nij', scale[:count, None] * v[:count], deltas)
    samples = samples.reshape(len(samples), 3 * count)
    center = samples.mean(axis=0)
    samples -= center
    _, strength, axes = np.linalg.svd(samples, full_matrices=False)
    keep = min(3, int(np.sum(strength > tolerance * np.sqrt(len(samples) * FRAMES))))
    axes = axes[:keep]
    coordinates = samples @ axes.T
    low = coordinates.min(axis=0)
    span = np.maximum(1.e-12, coordinates.max(axis=0) - low)
    base = center + low @ axes
    coefficients = (coordinates - low) / span
    total = max(1., coefficients.sum(axis=1).max())
    offsets = np.vstack([base, base + (span * total)[:, None] * axes])
    weights = np.zeros((len(samples), 4))
    weights[:, 1:keep+1] = coefficients / total
    weights[:, 0] = np.maximum(0., 1. - weights.sum(axis=1))
    motion = np.einsum('fk,ikj->ifj', u, offsets.reshape(-1, count, 3))
    residual = np.sqrt(np.sum(strength[keep:] ** 2) / (FRAMES * len(samples)))
    return motion, weights, residual


def deform(joints, parent, curves, chunks, bones, weights, *, refine=True, tolerance=.000012):
    ranges, displacements = zip(*chunks)
    vertices = np.concatenate(ranges)
    displacement = np.concatenate(displacements)
    motion, barycentric, error = simplex(curves, displacement, tolerance)
    if error > .0002 and len(chunks) > 1:
        for chunk in chunks:
            deform(joints, parent, curves, [chunk], bones, weights, refine=refine, tolerance=tolerance)
        return
    if refine and error > .00035 and len(vertices) >= 80 and len(joints) < 190:
        # Split bends with independent tip and base controls along their
        # strongest displacement axis. Shared boundaries use identical keys.
        offsets = displacement.reshape(len(vertices), -1)
        axis = offsets[:, np.argmax(offsets.std(axis=0))]
        mask = axis > np.median(axis)
        if min(mask.sum(), (~mask).sum()) >= 12:
            for take in (mask, ~mask):
                deform(joints, parent, curves, [(vertices[take], displacement[take])],
                       bones, weights, refine=False, tolerance=tolerance)
            return
    weights[vertices] = barycentric
    for column, path in enumerate(motion):
        if np.max(np.abs(path)) < .000005:
            bones[vertices, column] = parent
            continue
        translation = np.tile(np.eye(4), (FRAMES, 1, 1))
        translation[:, :3, 3] = path
        bones[vertices, column] = len(joints)
        joints.append(Joint("flex", parent, joints[parent].world @ translation, translation))


def remove_carriers(joints, bones, weights):
    """Fold a pivot used only by flexible tips into those animated tips.

    Preserve the global location of every control on every frame. This
    removes empty intermediate joints in dense fans and hanging foliage.
    """
    used = set(bones[weights > 0.].tolist())
    for i, joint in enumerate(joints):
        if joint.role != "pivot":
            used.add(i)
    kept = []
    remap = np.zeros(len(joints), dtype=np.int32)
    for i, joint in enumerate(joints):
        if i not in used and joint.role == "pivot":
            continue
        parent = joint.parent
        if parent >= 0 and parent not in used:
            while parent not in used:
                parent = joints[parent].parent
            local = np.linalg.inv(joints[parent].world) @ joint.world
        else:
            local = joint.local
        remap[i] = len(kept)
        kept.append(Joint(joint.role, int(remap[parent]) if parent >= 0 else -1, joint.world, local))
    return kept, remap[bones]


def normalize(parts, bind):
    points = []
    for part in parts:
        world = bind[part.owner]
        points.append((part.points @ world[:3, :3].T + world[:3, 3]) @ AXES.T)
    points = np.concatenate(points)
    low, high = points.min(axis=0), points.max(axis=0)
    height = high[1] - low[1]
    center = (low + high) * .5
    center[1] = low[1]
    basis = np.eye(4)
    basis[:3, :3] = AXES / height
    frame = basis.copy()
    frame[:3, 3] = -center / height
    return basis, frame, (points - center) / height


def ink_width(name, positions):
    """Measure stroke width in millionths of the neutral figure height."""
    if any(word in name.casefold() for word in
           ("eye", "sclera", "kohl", "glint", "iris", "lid", "lash", "pupil",
            "freckle", "mouth", "tooth", "lip", "catchlight", "whisker", "ink")):
        return 0
    narrow, breadth, length = sorted(np.ptp(positions, axis=0))
    width = min(.010, .032 * breadth + .003 * length, .15 * narrow)
    return round(1.e6 * width) if width > .0016 else 0


def waterfall(skin, sections):
    """Chart Kettlurk's currents and attach each spray root to a real point."""
    sockets = {}
    for name, section in sections:
        p = skin.points[section]
        x, y, z = p.T
        label = name.split(".")[0]
        if label in {"Sloping helm", "Undercurl", "Stream horn", "Upper lid"} or "Eye" in label:
            skin.finish[section] = (0., .015)
            continue
        across = .5 + .5 * np.sin(11. * x + 8. * z)
        flow = (1. - y) * 2.6 + .12 * z
        if label in {"Sweeping arm", "Hooked torrent"}:
            flow += .87 * np.abs(x)
        if label in {"Braced surge", "Receding water", "Stream spur"}:
            flow += .75 * z
        foam = label in {"Breaking wave", "Central crest", "Stream spur", "Braced surge"}
        skin.finish[section, 0] = flow
        skin.finish[section, 1] = .76 + .16 * across if foam else .14 + .44 * across
        if label in {"Breaking wave", "Stream spur"}:
            sockets[name] = section.start + int(np.argmax(y))
        if label == "Sweeping arm":
            sockets[name] = section.start + int(np.argmax(np.abs(x) - 2.2 * np.abs(y - .48)))
        if label == "Cresting collar":
            sockets[name] = section.start + int(np.argmax(z - .48 * np.abs(x)))
    skin.bounds["spray"] = [sockets[k] for k in ("Breaking wave", "Stream spur", "Stream spur.001",
                            "Sweeping arm", "Sweeping arm.001", "Cresting collar")]


def fit(name, parts, controls):
    parents, indices, anchor, bind, paths, values = controls
    basis, frame, points = normalize(parts, bind)
    world = frame @ paths @ np.linalg.inv(basis)
    world[0] = np.eye(4)
    joints = [Joint("root", -1, world[0], world[0])]
    for i, obj in enumerate(parents[1:], 1):
        parent = indices[i]
        local = np.linalg.inv(world[parent]) @ world[i]
        joints.append(Joint(role(obj), parent, world[i], local))

    groups = defaultdict(list)
    bones = np.zeros((len(points), 4), np.int32)
    weights = np.zeros((len(points), 4))
    weights[:, 0] = 1.
    normals = []
    finish = []
    sections = []
    faces = []
    offset = 0
    for part in parts:
        owner = part.owner
        pivot = anchor[owner]
        section = np.arange(offset, offset + len(part.points))
        bones[section, 0] = pivot
        matrix = frame @ bind[owner]
        normal = part.normals @ np.linalg.pinv(matrix[:3, :3])
        length = np.linalg.norm(normal, axis=1)
        normal[length < 1.e-8] = (0., 1., 0.)
        normals.append(normal / np.linalg.norm(normal, axis=1)[:, None])
        finish.append(np.tile([part.gloss, 0.], (len(section), 1)))
        sections.append((owner.name, slice(offset, offset + len(section))))
        reverse = np.linalg.det(matrix[:3, :3]) < 0.
        faces.append((part.triangles[:, ::-1] if reverse else part.triangles) + offset)
        offset += len(part.points)
        if part.deltas.shape[1]:
            curves = values[owner.data.shape_keys]
            transform = np.linalg.inv(world[pivot, 0]) @ matrix
            delta = part.deltas @ transform[:3, :3].T
            if np.max(np.abs(curves)) > 1.e-6 and np.max(np.abs(delta)) > 1.e-7:
                groups[pivot, curves.tobytes()].append((section, delta))
    # Dense canopies sometimes have over a hundred independently swaying
    # elements. Only increase the displacement threshold if the complete
    # controls would overrun the renderer's 256-joint palette.
    carriers = joints
    rigid = bones.copy()
    for tolerance in (.000012, .00008, .00016, .00028):
        joints = carriers.copy()
        bones = rigid.copy()
        weights.fill(0.)
        weights[:, 0] = 1.
        for (pivot, samples), chunks in groups.items():
            curves = np.frombuffer(samples).reshape(FRAMES, -1)
            deform(joints, pivot, curves, chunks, bones, weights,
                   refine=len(parents) + 4 * len(groups) < 165 and tolerance == .000012,
                   tolerance=tolerance)
        if len(joints) > 256:
            joints, bones = remove_carriers(joints, bones, weights)
        if len(joints) <= 256:
            break
    else:
        raise ValueError(f"Skin requires {len(joints)} joints")
    # Correct the dominant weight after quantization so even a tiny joint
    # contribution cannot become negative. The final integer sum is exact.
    fixed = np.rint(weights * 65535.).astype(np.int32)
    fixed[np.arange(len(points)), weights.argmax(axis=1)] += 65535 - fixed.sum(axis=1)
    skin = Skin(joints, points, np.concatenate(normals),
                np.concatenate([p.colors for p in parts]), np.concatenate(finish),
                np.concatenate(faces), bones, fixed, {})
    return finish_figure(name, skin, sections)


def finish_figure(name, skin, sections):
    """Fit linework, motion bounds and surface details to the final sculpture."""
    portrait = sculpt(name, skin.points, skin.normals, skin.colors, sections)
    skin.bounds = envelopes(skin)
    skin.bounds["portrait"] = portrait
    skin.bounds["parts"] = [
        {"vertices": s.stop - s.start,
         "ink": ink_width(label, skin.points[s]),
         "surface": surface(name, label)}
        for label, s in sections
    ]
    # Studio convention puts the load-bearing trunk first. These
    # compound bodies also carry the rider on a separate upper surface.
    supports = {
        "mudnip": {"Mantle", "Fluted shield", "Fluted shield.001"},
        "bankmaw": {"Mantle", "Fluted shield", "Fluted shield.001"},
        "contrakett": {"Mantle"},
        "tugget": {"Boiler"},
        "lakernaut": {"Boiler"},
        "kettlurk": {"East fork  •  undertow", "Cresting collar", "Return over the shoulders"},
    }.get(name.casefold(), set())
    if supports:
        skin.bounds["supports"] = [i for i, (label, _) in enumerate(sections) if label in supports]
    if name.casefold() == "kettlurk":
        waterfall(skin, sections)
    return skin


def envelopes(skin):
    """Sweep 27 rest-space regions through each take at the authoring rate."""
    poses = np.array([joint.world for joint in skin.joints])
    matrices = (poses @ np.linalg.inv(poses[:, :1]))[:, :, :3].astype(np.float32)
    low = skin.points.min(axis=0)
    span = np.maximum(.00001, skin.points.max(axis=0) - low)
    regions = np.clip((3. * (skin.points - low) / span).astype(int), 0, 2) @ [1, 3, 9]
    points = np.column_stack([skin.points, np.ones(len(regions))]).astype(np.float32)
    frames = np.zeros((FRAMES, len(points), 3), np.float32)
    for i, matrix in enumerate(matrices):
        vertices, columns = np.where((skin.bones == i) & (skin.weights > 0))
        if len(vertices) == 0:
            continue
        w = skin.weights[vertices, columns, None].astype(np.float32) / 65535.
        frames[:, vertices] += (points[vertices] * w) @ matrix.transpose(0, 2, 1)
    result = {}
    for name, start, end in CLIPS:
        take = frames[start:end]
        # A small margin accounts for the arc between quaternion samples.
        margin = .014 if name == "idle" else .022
        def box(data):
            return np.round([data.min(axis=(0, 1)) - margin,
                             data.max(axis=(0, 1)) + margin], 6).tolist()
        result[name] = box(take)
        if name == "idle":
            result["regions"] = [box(take[:, regions == cell]) for cell in np.unique(regions)]
    return result
