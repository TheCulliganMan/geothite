"""Mesh drawing for Minnesota's seasonal trees, in 8-pixel tile units.

A piece is a complete patch of bark, a bud spray, a branch or a snow cap.
All permanent pieces form a prefix of a layer. At the distant scale the
artist's outline remains, plus any finer piece that actually extends it.
"""
from dataclasses import dataclass
from math import cos, sin, tau

from mathutils import Vector

V = Vector
X = V((1, 0, 0))
Y = V((0, 1, 0))
Z = V((0, 0, 1))


def radial(a):
    return V((cos(a), sin(a), 0))


def clamp(t, a=0., b=1.):
    return min(b, max(a, t))


def dye(hex_rgb):
    def channel(x):
        x /= 255.
        return x / 12.92 if x <= .04045 else ((x + .055) / 1.055) ** 2.4
    return V(tuple(channel((hex_rgb >> shift) & 255) for shift in (16, 8, 0)))


def ramp(colors, t):
    t = clamp(t) * (len(colors) - 1)
    slot = min(int(t), len(colors) - 2)
    return colors[slot].lerp(colors[slot + 1], t - slot)


@dataclass
class Piece:
    outline: bool
    vertices: list
    triangles: list
    seasonal: bool
    follows: bool = False

    def point(self, pos, normal, paint, flex=0.):
        self.vertices.append((pos.copy(), normal.normalized(), paint, flex))
        return len(self.vertices) - 1

    def tri(self, a, b, c):
        self.triangles.append((a, b, c))

    def hem(self, ring, tip, lower=False):
        for a, b in zip(ring, ring[1:] + ring[:1]):
            self.tri(tip, b, a) if lower else self.tri(a, b, tip)

    def join(self, bottom, top):
        for i, a in enumerate(bottom):
            j = (i + 1) % len(bottom)
            b = bottom[j]
            self.tri(a, b, top[i])
            self.tri(top[i], b, top[j])


class Layer:
    def __init__(self, name):
        self.name = name
        self.pieces = []

    def patch(self, outline=False, seasonal=True):
        result = Piece(outline, [], [], seasonal)
        self.pieces.append(result)
        return result

    def tie(self, start):
        """Keep a stalk and all its dependent pieces together at a distance."""
        group = self.pieces[start:]
        if any(p.outline for p in group):
            for p in group:
                p.outline = True
        for p in group[1:]:
            p.follows = True

    def parts(self, outline=False):
        for part in self.pieces:
            if part.outline and part.triangles:
                yield part
        if not outline:
            for part in self.pieces:
                if not part.outline and part.triangles:
                    yield part

    def coords(self):
        for part in self.pieces:
            for p, _, _, _ in part.vertices:
                yield p

    def count(self, outline=False):
        return sum(len(a.triangles) for a in self.parts(outline))

    def source(self):
        pts, indices, breaks = [], [], []
        for part in self.parts():
            if not part.outline and not part.follows:
                breaks.append([len(pts), len(indices)])
            first = len(pts)
            for p, n, color, flex in part.vertices:
                # The runtime is Y-up. Bend is measured from a leaflet's
                # attachment, so shared branch junctions do not come apart.
                pts.append([round(x, 6) for x in
                            (p.x, p.z, -p.y, n.x, n.z, -n.y,
                             *(clamp(c) for c in color), flex if part.seasonal else -1.)])
            indices.extend(first + k for tri in part.triangles for k in tri)
        breaks.append([len(pts), len(indices)])
        return dict(vertices=pts, indices=indices, cuts=breaks)


def sweep(layer, path, widths, pigments, sides=5, outline=False, turn=.0,
          phase=.0, flare=False, seasonal=False):
    """Transport the local bark frame through a crook without twisting the rings."""
    part = layer.patch(outline, seasonal)
    side = radial(phase)
    rings, last = [], []
    for j, (p, width, pigment) in enumerate(zip(path, widths, pigments)):
        pole = (path[min(len(path) - 1, j + 1)] - path[max(j - 1, 0)]).normalized()
        if flare and j < 2:
            pole = Z
        side = (side - pole * pole.dot(side)).normalized()
        cross = pole.cross(side)
        ring = []
        for i in range(sides):
            phi = tau * i / sides
            a = phi + j * turn
            normal = side * cos(a) + cross * sin(a)
            strip = .50 * sin(3 * phi + phase) + .25 * cos(5 * phi - phase) + .25 * cos(2 * phi)
            ridge = (1. - .07 * cos(4 * phi + phase) + .047 * strip)
            if flare and j == 0:
                ridge = 1. if i % 4 == 0 else .77 if i % 2 else .65
            intensity = (1. + .28 * strip + .11 * sin(1.24 * j + 3 * phi))
            ink = pigment * intensity
            ring.append(part.point(p + normal * (width * ridge), normal + pole * .055, ink))
        if last:
            part.join(last, ring)
        rings.append([part.vertices[k][:2] for k in ring])
        last = ring
    cap = part.point(path[-1] + pole * widths[-1] * .62, pole, pigments[-1] * 1.04)
    part.hem(last, cap)
    return rings


def kernel(layer, p, radius, colors, axis=Z, sides=5, outline=False, flex=0.):
    """A raised bud or scale with the shadow painted under its shell."""
    u = axis.orthogonal().normalized()
    v = axis.cross(u)
    part = layer.patch(outline, seasonal=False)
    a = part.point(p - axis * radius.z, -axis, colors[0], flex)
    ring = []
    for i in range(sides):
        s = tau * i / sides
        point = p + u * (cos(s) * radius.x) + v * (sin(s) * radius.y)
        normal = (u * cos(s) + v * sin(s)) * .9 + axis * .24
        ring.append(part.point(point, normal, colors[1], flex))
    tip = part.point(p + axis * radius.z, axis, colors[-1], flex)
    part.hem(ring, a, lower=True)
    part.hem(ring, tip)
