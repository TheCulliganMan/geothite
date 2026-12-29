"""Write a single editable glTF skin with four independently playable takes."""

import json
from struct import pack

from mathutils import Matrix
import numpy as np

from northstar_performance import CLIPS


def transforms(matrices):
    rows = []
    last = None
    for matrix in matrices:
        position, rotation, scale = Matrix(matrix.tolist()).decompose()
        if last is not None and last.dot(rotation) < 0.:
            rotation.negate()
        last = rotation
        rows.append((*position, rotation.x, rotation.y, rotation.z, rotation.w, *scale))
    data = np.array(rows, dtype=np.float32)
    return {"translation": data[:, :3], "rotation": data[:, 3:7], "scale": data[:, 7:]}


def pad(data, char=b'\x00'):
    return data + char * (-len(data) % 4)


class Document:
    def __init__(self, name, skin):
        self.data = bytearray()
        self.views = []
        self.accessors = []
        self.name = name
        self.skin = skin

    def accessor(self, items, fmt='f', shape=None, normalized=False, limits=False, target=0):
        items = np.ascontiguousarray(items, dtype='<' + fmt).reshape(len(items), -1)
        view = dict(buffer=0, byteOffset=len(self.data), byteLength=items.nbytes)
        if target:
            view["target"] = target
        self.data.extend(pad(items.tobytes()))
        record = dict(bufferView=len(self.views), componentType={"B": 5121, "H": 5123,
                      "I": 5125, "f": 5126}[fmt], count=len(items),
                      type=shape or {1: "SCALAR", 2: "VEC2", 3: "VEC3", 4: "VEC4"}[items.shape[1]])
        if limits:
            record.update(min=items.min(axis=0).tolist(), max=items.max(axis=0).tolist())
        if normalized:
            record["normalized"] = True
        self.accessors.append(record)
        self.views.append(view)
        return len(self.accessors) - 1

    def mesh(self):
        model = self.skin
        count = len(model.points)
        color = np.column_stack([model.colors, np.ones(count)])
        # The finish chart is chosen by the renderer for each regional coat.
        # Keep the original studio specular strength in the first UV channel.
        if self.name.casefold() == "kettlurk":
            finish = self.accessor(model.finish, target=34962)
        else:
            uv = np.rint(np.clip(model.finish, 0., 1.) * 65535)
            finish = self.accessor(uv, "H", normalized=True, target=34962)
        attrs = dict(
            POSITION=self.accessor(model.points, limits=True, target=34962),
            NORMAL=self.accessor(np.round(model.normals, 6), target=34962),
            COLOR_0=self.accessor(np.rint(color * 65535), "H", normalized=True, target=34962),
            TEXCOORD_0=finish,
            JOINTS_0=self.accessor(model.bones, "B", target=34962),
            WEIGHTS_0=self.accessor(model.weights, "H", normalized=True, target=34962))
        indices = self.accessor(model.triangles.ravel(), 'H' if count < 65535 else 'I', target=34963)
        return dict(name=self.name, primitives=[dict(attributes=attrs, indices=indices, material=0)])

    def animation(self, tracks, name, start, end):
        channels = []
        samplers = []
        clock = self.accessor(np.arange(end - start + 1) / 24., limits=True)
        # Travel starts in stride. Close a loop on its own first sample so
        # ordinary glTF players also keep the foot or wing moving at wrap.
        closing = start if name in {"idle", "travel"} else 0
        for i, joint in enumerate(tracks):
            for path, samples in joint.items():
                keys = np.concatenate((samples[start:end], samples[closing:closing + 1]))
                if np.max(np.abs(keys - samples[0])) < 1.e-6:
                    continue
                if path == "rotation" and keys[-2].dot(keys[-1]) < 0.:
                    keys[-1] *= -1.
                channels.append(dict(sampler=len(samplers), target=dict(node=i, path=path)))
                samplers.append(dict(input=clock, output=self.accessor(keys)))
        return dict(name=name, channels=channels, samplers=samplers)

    def encode(self):
        joints = self.skin.joints
        count = len(joints)
        tracks = [transforms(j.local) for j in joints]
        nodes = []
        for i, (joint, samples) in enumerate(zip(joints, tracks)):
            node = dict(name=f"{self.name}/{joint.role}/{i}")
            for key, data in samples.items():
                node[key] = data[0].tolist()
            if joint.parent >= 0:
                nodes[joint.parent].setdefault("children", []).append(i)
            nodes.append(node)
        nodes.append(dict(name=self.name, mesh=0, skin=0))
        matrices = np.array([np.linalg.inv(j.world[0]).T for j in joints])
        bind = self.accessor(matrices, shape="MAT4")
        rig = dict(name=self.name, joints=list(range(count)), inverseBindMatrices=bind,
                   skeleton=0, extras=self.skin.bounds)
        paint = dict(name="Paint", pbrMetallicRoughness=dict(metallicFactor=0., roughnessFactor=.71))
        geometry = self.mesh()
        clips = [self.animation(tracks, *clip) for clip in CLIPS]
        document = dict(asset=dict(version="2.0", generator="Geothite / Minnesota"),
                        scene=0, scenes=[dict(name=self.name, nodes=[0, count])], nodes=nodes,
                        materials=[paint], meshes=[geometry], skins=[rig], animations=clips,
                        buffers=[dict(byteLength=len(self.data))], bufferViews=self.views,
                        accessors=self.accessors)
        body = pad(json.dumps(document, allow_nan=False, separators=(",", ":")).encode(), b" ")
        header = pack("<4sII", b"glTF", 2, 28 + len(body) + len(self.data))
        return (header + pack("<I4s", len(body), b"JSON") + body
                + pack("<I4s", len(self.data), b"BIN\x00") + self.data)
