"""Model-space edits to the Minnesota figures, before their motion envelopes.

Use the painted objects from the artist's collection. Positions are in standing
heights with Y up and the nose pointing down +Z. The carriers, shape keys and
all four sampled takes stay with their original vertices.
"""

import re

import numpy as np


def pigment(hex_color):
    srgb = np.array(list(bytes.fromhex(hex_color))) / 255.
    return np.where(srgb < .04045, srgb / 12.92, ((srgb + .055) / 1.055) ** 2.4)


def part_name(name):
    """Use a slash between an artist's object and its painted subpart."""
    return re.sub(r"\.\d+$", "", name).replace("  •  ", "/").strip()


class Form:
    def __init__(self, name, points, normals, colors, sections):
        self.name = name
        self.p = points
        self.n = normals
        self.c = colors
        self.parts = [(part_name(label), span) for label, span in sections]

    def select(self, labels):
        """Select named pieces including their numbered and painted variants."""
        wanted = labels.split("|")
        spans = [s for name, s in self.parts if any(
            name.startswith(key[:-1]) if key.endswith("*") else
            name == key or name.startswith(key + "/") for key in wanted)]
        if not spans:
            raise ValueError(f"{self.name} has no {labels}")
        return spans

    def indices(self, labels, where=None):
        """Select vertices by part and optionally by the part's center."""
        spans = self.select(labels)
        if where is not None:
            spans = [s for s in spans if where(self.p[s].mean(axis=0))]
            if not spans:
                raise ValueError(f"No {labels} in the requested region of {self.name}")
        return np.concatenate([np.arange(s.start, s.stop) for s in spans])

    def _stretch(self, ids, scale, pivot, move):
        p = self.p[ids]
        low, high = p.min(axis=0), p.max(axis=0)
        center = (low + high) / 2.
        if pivot == "floor":
            center[1] = low[1]
        elif pivot == "top":
            center[1] = high[1]
        elif pivot is not None:
            center = np.asarray(pivot)
        self.p[ids] = (p - center) * scale + center + move
        normal = self.n[ids] / scale
        self.n[ids] = normal / np.maximum(1.e-8, np.linalg.norm(normal, axis=1, keepdims=True))

    def shape(self, labels, scale, pivot=None, move=(0., 0., 0.)):
        """Sculpt each part at its own center or a shared explicit socket."""
        for span in self.select(labels):
            self._stretch(span, scale, pivot, move)

    def join(self, labels, scale, pivot=None, move=(0., 0., 0.), *, where=None):
        """Keep attached details and the object underneath them together."""
        self._stretch(self.indices(labels, where), scale, pivot, move)

    def pair(self, labels, scale, pivot=None, move=(0., 0., 0.)):
        """Use a separate center on each side of a bilateral feature."""
        left, right = [], []
        for s in self.select(labels):
            side = left if self.p[s, 0].mean() < 0. else right
            side.append(np.arange(s.start, s.stop))
        for sign, side in ((-1, left), (1, right)):
            if side:
                offset = (move[0] * sign, *move[1:])
                self._stretch(np.concatenate(side), scale, pivot, offset)

    def sweep(self, labels, axis, start, end, delta, *, where=None):
        """Bend a tip with a smooth falloff back to the unmodified root."""
        ids = self.indices(labels, where)
        u = np.clip((self.p[ids, axis] - start) / (end - start), 0., 1.)
        self.p[ids] += np.outer(u * u * (3. - 2. * u), delta)
        # Inverse transpose of the position derivative, including shear.
        gradient = 6. * u * (1. - u) / (end - start)
        normal = self.n[ids]
        normal[:, axis] -= (normal @ delta) * gradient / (1. + gradient * delta[axis])
        self.n[ids] = normal / np.maximum(1.e-8, np.linalg.norm(normal, axis=1, keepdims=True))

    def turn(self, labels, center, yaw=0., pitch=0.):
        """Turn a complete feature about its socket in the resting pose."""
        ids = self.indices(labels)
        y, x = np.radians([yaw, pitch])
        cy, cx = np.cos([y, x])
        sy, sx = np.sin([y, x])
        rotation = np.array([[cy, sy * sx, sy * cx], [0., cx, -sx], [-sy, cy * sx, cy * cx]])
        self.p[ids] = (self.p[ids] - center) @ rotation.T + center
        self.n[ids] = self.n[ids] @ rotation.T

    def tint(self, labels, color, amount, source=None, radius=.32):
        """Glaze one pigment in a painted object without flattening its values."""
        ids = self.indices(labels)
        old = np.sqrt(self.c[ids])
        target = np.sqrt(pigment(color))
        if source is not None:
            reference = np.sqrt(pigment(source))
            distance = np.linalg.norm(old - reference, axis=1) / radius
            weight = np.clip(1. - distance ** 2, 0., 1.)[:, None]
            new = old + amount * weight * (target - reference)
        else:
            # Keep variations in the artist's shadows and reflected light.
            value = old.max(axis=1, keepdims=True)
            new = old + amount * (target * (.45 + .55 * value) - old)
        self.c[ids] = np.clip(new, 0., 1.) ** 2
