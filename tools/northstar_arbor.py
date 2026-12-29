"""Perennial limbs, bark and winter growth for Minnesota hardwoods."""
from dataclasses import dataclass
from math import atan2, cos, sin, tau
import random

from northstar_woodcut import Layer, V, X, Y, Z, clamp, dye, kernel, radial, ramp, sweep


@dataclass(frozen=True)
class Stock:
    name: str
    height: float
    bark: tuple
    foliage: tuple
    seed: int


# Light and shade are painted by tier. The moving sun owns the final value.
BIRCH = Stock("birch", 6.45, (0x53454b, 0xdbd7c9, 0xffefd9, 0x64504b),
              (0x194c42, 0x337246, 0x6a993e, 0x9fc94c, 0xe3e877), 13089)
MAPLE = Stock("maple", 5.22, (0x392633, 0x714432, 0x97604a, 0x57323b),
              (0x163f37, 0x245f3a, 0x408d3c, 0x78b93f, 0xbdda5d), 82931)
OAK = Stock("oak", 4.86, (0x352938, 0x604136, 0x815443, 0x452c31),
            (0x113c3b, 0x205743, 0x347444, 0x629841, 0x9bc353), 18214)
ASPEN = Stock("aspen", 5.56, (0x414144, 0xbfc8ae, 0xe6e3c6, 0x615650),
              (0x175849, 0x30764a, 0x59a355, 0x86c74e, 0xd1e56e), 8851)
ELM = Stock("elm", 5.42, (0x373032, 0x654638, 0x966748, 0x55393a),
            (0x123d39, 0x1c5e42, 0x337d47, 0x5da346, 0x9dd456), 4372)
CRAB = Stock("crabapple", 4.48, (0x452639, 0x75453c, 0x9b593e, 0x563038),
             (0x233b3c, 0x345640, 0x528640, 0x82a94c, 0xc4cd74), 6612)
WILLOW = Stock("willow", 4.93, (0x352734, 0x665039, 0x916f41, 0x676331),
               (0x1c5143, 0x346b40, 0x66963d, 0x94bf42, 0xc9dd6d), 82408)
TAMARACK = Stock("tamarack", 6.26, (0x442939, 0x754431, 0xb06939, 0x623432),
                 (0x144340, 0x166a4a, 0x309452, 0x67bd4d, 0xabdc70), 1531)

ICE = tuple(map(dye, (0x828fb4, 0xb5d1ec, 0xf5f7fd, 0xfffef7)))
BUD = tuple(map(dye, (0x4a2e3c, 0x90463c, 0xd7834e)))
MOSS = tuple(map(dye, (0x354540, 0x637638, 0x91a333)))


def along(line, t):
    t = clamp(t, 0, len(line) - 1)
    i = min(int(t), len(line) - 2)
    return line[i].lerp(line[i+1], t-i)


def spur(layer, start, elbow, tip, width, ink, outline=False):
    """One articulated twig terminating in a single sharp bud."""
    b = layer.patch(outline)
    d = (tip - start).normalized()
    u = d.orthogonal().normalized()
    v = d.cross(u)
    for j, (p, r) in enumerate(((start, width), (elbow, width * .58))):
        row = []
        for i in range(3):
            a = i * tau / 3 + j * .2
            n = u * cos(a) + v * sin(a)
            row.append(b.point(p + n * r, n, ink * (.75 + .32 * i)))
        if j:
            b.join(prev, row)
        prev = row
    b.hem(row, b.point(tip, d, ink * 1.27))


def icing(layer, p, q, width, height, outline):
    """A roll of settled snow along the upward edge of a branch."""
    run = q - p
    d = run.normalized()
    if abs(d.z) > .96:
        return
    n = d.cross(Z).normalized()
    up = n.cross(d)
    b = layer.patch(outline)
    rows = []
    for f, w in ((.02, .30), (.36, 1.), (.84, .88), (.995, .18)):
        row = []
        for x, z, ink in ((-1., -.30, 0), (-.92, .45, 1), (-.26, 1.0, 3), (.76, .77, 2), (1., -.28, 0)):
            pt = p + run * f + n * (width * w * x) + up * (height * w * z)
            row.append(b.point(pt, n * x + up * (z + .02), ICE[ink]))
        if rows:
            b.join(rows[-1], row)
        rows.append(row)
    for j in (0, -1):
        idx = rows[j]
        if j == 0:
            idx = idx[::-1]
        for k in range(1, len(idx) - 1):
            b.tri(idx[0], idx[k], idx[k+1])


class Tree:
    def __init__(self, stock):
        self.stock = stock
        self.height = stock.height
        self.bark = tuple(map(dye, stock.bark))
        self.greens = tuple(map(dye, stock.foliage))
        self.wood = Layer("Bark and branches")
        self.leaves = Layer("Summer canopy")
        self.winter = Layer("Twigs and lodged snow")
        self.hand = random.Random(stock.seed)
        self.cold = random.Random(stock.seed + 49)
        self.centers = []

    def bole(self, profile):
        path = [V(q[:3]) for q in profile]
        widths = [q[-1] for q in profile]
        t = self.stock
        lite = t in (BIRCH, ASPEN)
        wood = self.bark
        # Branch feet follow the same slope that carries the high crown.
        ink = [wood[0] if j == 0 else wood[1].lerp(wood[0], .59) if j == 1 else
               wood[1].lerp(wood[2], .48 + .28 * sin(j * 1.4))
               for j in range(len(profile))]
        sweep(self.wood, path, widths, ink, 12, True, .066, .18, True)
        for k in range(6):
            a = k * tau / 6 + self.hand.uniform(-.13, .13)
            n, v = radial(a), radial(a + tau / 4)
            toe = self.wood.patch(True)
            mid = along(path, 1.62) + n * widths[1] * .72
            foot = n * self.hand.uniform(.28, .324)
            tip = toe.point(mid + Z * .15, n, wood[1] * .87)
            l = toe.point(foot - v * .063, n - v, wood[0])
            r = toe.point(foot + v * .063, n + v, wood[0] * 1.22)
            spine = toe.point(foot * .92 + Z * .087, n + Z, wood[2] * .76)
            west = toe.point(n * .086 - v * .086, -v, wood[0])
            east = toe.point(n * .086 + v * .086, v, wood[0])
            toe.tri(l, r, spine)
            toe.tri(l, spine, tip)
            toe.tri(r, tip, spine)
            toe.tri(west, l, tip)
            toe.tri(r, east, tip)
            if k % 2 == 0:
                kernel(self.leaves, foot * .89 + Z * .079, V((.089, .053, .05)), MOSS)
            kernel(self.winter, foot * .72 + Z * .092, V((.126, .105, .061)), ICE, Z, 6, True)
        self.striae(path, widths, lite)
        return path

    def striae(self, path, widths, paper):
        rng = self.hand
        for i in range(32 if paper else 17):
            a = 2.39996 * i + rng.uniform(-.27, .27)
            u, v = radial(a), radial(a + tau / 4)
            t = 1.79 + (len(path) - 3.7) * (i + .3) / (32 if paper else 17)
            j = int(t)
            r = widths[j] + (widths[j+1] - widths[j]) * (t-j)
            d = (path[j+1] - path[j]).normalized()
            n = (u - d * u.dot(d)).normalized()
            v = d.cross(n)
            c = along(path, t) + n * r * 1.02
            size = rng.uniform(.46, .94)
            w = r * size * (.82 if paper else .19)
            h = r * rng.uniform(.09, .21) if paper else rng.uniform(.14, .39)
            if paper and i % 7 == 0:
                h *= 2.28
            b = self.wood.patch()
            p = c + n * (.087 * r)
            base = self.bark[0].lerp(self.bark[3], .35)
            shine = self.bark[2] * .86
            l = b.point(c - v * w - n * r * (.34 if paper else .16), n - v, base)
            o = b.point(p + d * h, n, base)
            e = b.point(c + v * w - n * r * (.34 if paper else .16), n + v, base * 1.34)
            q = b.point(p - d * h * .36, n, base * .63)
            g = b.point(p - d * h * 1.35 - n * .004, n, shine)
            b.tri(l, q, o)
            b.tri(o, q, e)
            b.tri(l, g, q)
            b.tri(q, g, e)

    def limb(self, parent, at, radius, *joints, outline=True, sides=5):
        path = [along(parent, at), *map(V, joints)]
        t = self.stock
        spans = len(path) - 1
        pale = t in (BIRCH, ASPEN)
        colors, widths = [], []
        for j in range(spans + 1):
            f = j / spans
            width = radius * (.185 + .815 * (1. - f) ** .78)
            widths.append(width)
            ink = self.bark[1].lerp(self.bark[2], .32 if j % 2 == 0 else .15)
            maturity = clamp((.065 - width) * (21. if pale else 13.))
            colors.append(ink.lerp(self.bark[-1], maturity))
            if j and width > .024:
                a, b = path[j-1], path[j]
                thickness = widths[j-1] * .83
                if (b - a).normalized().z < .82:
                    rise = Z * thickness * .68
                    icing(self.winter, a + rise, b + rise * .75,
                          thickness * 1.24, .044 + thickness * .7, outline and j % 2 == 0)
        sweep(self.wood, path, widths, colors, sides, outline, .093)
        return path

    def buds(self, stem, tip, wide, tall, direction, large):
        # The same perennial twig fits the painted canopy in summer and the
        # spindles that carry dormant terminal buds when the leaves drop.
        mid = stem.lerp(tip, .45) + direction * .065
        spur(self.wood, stem, mid, tip, .037 if large else .027, self.bark[3], large)
        r = self.cold
        scale = clamp(wide * 1.73, .52, 1.4)
        willow = self.stock == WILLOW
        for i, off in enumerate((-.93, .21, 1.11)):
            a = atan2(direction.y, direction.x) + off + r.uniform(-.35, .35)
            reach = radial(a) * wide * r.uniform(.55, 1.08)
            h = tall * r.uniform(.67, 1.2)
            if willow:
                h = -.44 if i != 1 else -.68
            start = mid.lerp(tip, (.23, .95, .59)[i])
            kink = start + reach * .63 + Z * h * (.26 if willow else .36)
            end = start + reach * (.76 if willow else .96) + Z * h
            spur(self.winter, start, kink, end, .022 * scale, self.bark[3], i == 1 or large)
            lateral = kink + radial(a + 1.1) * .16 * scale + Z * h * .63
            if i != 2:
                spur(self.winter, kink, kink.lerp(lateral, .63) + reach * .09,
                     lateral, .013 * scale, self.bark[3])
            if large and i == 0:
                kernel(self.winter, end, V((.026, .026, .055)) * scale, BUD, (end - kink).normalized())
            if i == 1 and large:
                icing(self.winter, start + Z * .015, kink + Z * .012, .049, .045, True)

    def cluster(self, branch, point, size, angle=None, major=True, join=None, grade=0.):
        center = V(point)
        rx, ry, rz = size
        if angle is None:
            angle = atan2(center.y, center.x)
        stem = branch[-1] if join is None else along(branch, join)
        norm = radial(angle)
        self.buds(stem, center, rx, rz, norm, major)
        self.centers.append((center, V(size), angle, major, grade))

    def layers(self):
        return self.wood, self.leaves, self.winter
