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
              (0x214c40, 0x477643, 0x799f42, 0xb3cd53, 0xeee783), 13089)
MAPLE = Stock("maple", 5.22, (0x392633, 0x835239, 0xae7356, 0x57323b),
              (0x163f37, 0x245f3a, 0x408d3c, 0x78b93f, 0xbdda5d), 82931)
OAK = Stock("oak", 4.86, (0x352938, 0x785039, 0x996444, 0x452c31),
            (0x113c3b, 0x205743, 0x347444, 0x629841, 0x9bc353), 18214)
ASPEN = Stock("aspen", 5.56, (0x34413d, 0xb1bfa4, 0xebe7cd, 0x595446),
              (0x14564b, 0x287851, 0x53a958, 0x95ca5e, 0xd3eb8c), 8851)
ELM = Stock("elm", 5.42, (0x373032, 0x785538, 0xac774d, 0x55393a),
            (0x123d39, 0x1c5e42, 0x337d47, 0x5da346, 0x9dd456), 4372)
CRAB = Stock("crabapple", 4.48, (0x452639, 0x874735, 0xae6741, 0x563038),
             (0x233b3c, 0x345640, 0x528640, 0x82a94c, 0xc4cd74), 6612)
WILLOW = Stock("willow", 4.93, (0x352734, 0x76593b, 0xa97b4c, 0x676331),
               (0x1c5143, 0x346b40, 0x66963d, 0x94bf42, 0xc9dd6d), 82408)
TAMARACK = Stock("tamarack", 6.26, (0x442939, 0x754431, 0xb06939, 0x623432),
                 (0x1c4e48, 0x237654, 0x52a65d, 0x96ce58, 0xe0ed83), 1531)

ICE = tuple(map(dye, (0x8594b8, 0xc2d9f1, 0xf5f7fd, 0xfffef7)))
COPPER = tuple(map(dye, (0x4a2934, 0x8f4732, 0xb96737, 0xd59456)))
CATKIN = tuple(map(dye, (0x623038, 0x9e5631, 0xd88d45)))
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
    for f, w in ((-.04, .42), (.22, 1.09), (.72, .78), (1.017, .18)):
        row = []
        for x, z, ink in ((-1., -.30, 0), (-.92, .45, 1), (-.26, 1.0, 3), (.76, .77, 2), (1., -.28, 0)):
            drift = .2 * sin(4. * f + 2.7 * p.z + .43 * p.x)
            pt = p + run * f + n * (width * w * (x + drift)) + up * (height * w * (z + drift * .55))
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
        self.winter = Layer("Dormant buds and twigs")
        self.snow = Layer("Lodged snow")
        self.flowers = Layer("May blossom")
        self.fruit = Layer("Summer fruit")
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
        if t == ASPEN:
            ink[1] = dye(0x536955)
            ink[2] = dye(0x90a886)
            ink[3] = dye(0xc0cca7)
        surface = sweep(self.wood, path, widths, ink, 12, True, .066, .18, True)
        for k in range(6):
            a = k * tau / 6 + self.hand.uniform(-.13, .13)
            n, v = radial(a), radial(a + tau / 4)
            reach = self.hand.uniform(.28, .324)
            # A root ridge rides up the grain and fans out close to the
            # ground. Keep the entire foot on the source tree plot at any yaw.
            w = min(.341, reach * ((1., .86, 1.04) if lite else (1.105, 1.021, 1.14))[k % 3])
            side = .072 if lite else .089
            bend = sin(4.31 * k + t.seed)
            root = self.wood.patch(True, False)
            toe = n * w
            left = root.point(toe - v * (side * .62), n - v, wood[0])
            right = root.point(toe + v * (side * .62), n + v, wood[0] * 1.22)
            keel = root.point(toe * .946 + Z * .064, n + Z, wood[1] * .53)
            root.tri(left, right, keel)
            west = root.point(n * .103 - v * side, -v, wood[0])
            east = root.point(n * .103 + v * side, v, wood[0])
            last = [west, left, keel, right, east]
            for j, (anchor, radius, r, offset) in enumerate([
                    (along(path, .67), min(.339, widths[1] * 1.19 + .032), side * 1.12, .18),
                    (along(path, 1.26 + .16 * bend), widths[1] * 1.066, side * .74, .58)]):
                paint = wood[1].lerp(wood[0], .43 - j * .18)
                points = []
                for a, depth, lum in [(-1., .51, .64), (-.63, .882, .84), (0., 1., 1.28),
                                      (.63, .882, .96), (1., .51, .66)]:
                    p = anchor + n * (radius * depth) + v * (r * a + offset * bend * .074)
                    points.append(root.point(p, n + v * (a * 1.8) + Z * (.24 - .142 * j), paint * lum))
                for d in range(4):
                    root.tri(last[d], last[d + 1], points[d])
                    root.tri(points[d], last[d + 1], points[d + 1])
                last = points
            tip = root.point(along(path, 2.132 + .199 * bend) + n * widths[2] * .853, n, wood[1])
            for d in range(4):
                root.tri(last[d], last[d + 1], tip)
            if k % 2 == 0:
                kernel(self.leaves, toe * .79 + Z * .077, V((.143, .129, .068)), MOSS)
        collar(self.snow, widths[1])
        self.striae(surface, lite)
        return path

    def striae(self, rings, paper, limb=False):
        """Wrap seams over the actual triangles of a curving trunk."""
        rng = random.Random(self.stock.seed + len(rings) * 61)
        sides = len(rings[0])
        def point(patch, i, j, ink, height):
            j = clamp(j, 0., len(rings) - 1.001)
            i %= sides
            x, y = int(i), int(j)
            a, b = i - x, j - y
            nx = (x + 1) % sides
            if a + b <= 1.:
                pts = ((rings[y][x], 1.-a-b), (rings[y][nx], a), (rings[y+1][x], b))
            else:
                pts = ((rings[y+1][nx], a+b-1.), (rings[y][nx], 1.-b), (rings[y+1][x], 1.-a))
            n = sum((n * f for (_, n), f in pts), V()).normalized()
            p = sum((p * f for (p, _), f in pts), V())
            return patch.point(p + n * height, n, ink)

        light, dark = self.bark[2], self.bark[0]
        if not limb:
            self.surface_marks(point, paper)
        count = 14 if limb else 42 if paper else 24
        for i in range(count):
            t = (.18 if limb else 1.37) + (len(rings) - (1.82 if limb else 3.02)) * (i + .54) / count
            x = i * .381966 * sides + rng.uniform(-.34, .34)
            b = self.wood.patch()
            if paper:
                eye = i % 5 == 0 or self.stock == ASPEN and i % 4 == 1
                w = rng.uniform(.63, 1.57) * (.45 if limb else 1.)
                if self.stock == ASPEN:
                    w *= .95 if eye else .59
                h = rng.uniform(.025, .058) * (2.24 if eye else 1.) * (.75 if limb else 1.)
                if self.stock == ASPEN and eye:
                    h *= 1.52
                line = dark.lerp(self.bark[-1], rng.uniform(.14, .59))
                lip = light * 1.08
                for k in range(5):
                    c = k / 2 - 1.
                    s = x + w * c
                    y = t - h * (.24 * c + (.69 if eye else .24) * c * c)
                    r = 1. - .83 * abs(c)
                    row = [point(b, s, y + r * h * m, col, dz)
                           for m, col, dz in ((-1., lip, .003), (-.39, line * .77, .008), (.54, line, .006))]
                    if k:
                        for j in range(2):
                            b.tri(prev[j], row[j], row[j+1])
                            b.tri(row[j+1], prev[j+1], prev[j])
                    prev = row
            else:
                w = rng.uniform(.28, .61)
                h = rng.uniform(.49, 1.1)
                line = self.bark[1].lerp(dark, rng.uniform(.62, .94))
                glint = self.bark[1].lerp(light, .82) * 1.13
                # Long, slightly lifted plates. The tips meet the facets they grow on.
                for k in range(4):
                    q = k / 1.5 - 1.
                    z = t + h * q
                    x0 = x + .235 * q + sin(2.4 * z + x) * .18
                    r = w * (1. - .88 * abs(q))
                    row = [point(b, x0 + f * r, z, color, dz * (1. - .72 * abs(q)))
                           for f, color, dz in ((-.77, line, .003), (.10, glint, .024), (1., line, .004))]
                    if k:
                        for j in range(2):
                            b.tri(prev[j], prev[j+1], row[j])
                            b.tri(row[j], prev[j+1], row[j+1])
                    prev = row

    def surface_marks(self, point, paper):
        # The centers, raised lips, and broken rings conform to the actual
        # bark strip, even when a knot wraps around its silhouette.
        rng = random.Random(self.stock.seed ^ 415)
        ink = self.bark
        patina = [dye(v) for v in ((0x3c5a4e, 0x718654, 0x98a267) if not paper else
                                    (0x51614a, 0x819d72, 0xb1bf86))]
        for i, (u, v, w, h) in enumerate(((9.437, 3.417, .954, .293), (3.622, 2.624, .635, .249))):
            curl = self.wood.patch(False, False)
            u += rng.uniform(-1.23, 1.417)
            v += rng.uniform(-.414, .517)
            w *= rng.uniform(.63, .895)
            h *= rng.uniform(.69, 1.2)
            dark = ink[0].lerp(ink[-1], .864)
            if paper:
                h *= .533
                w *= 1.126
            for j, (scale, r) in enumerate(((1., .005), (.781, .027), (.452, .017))):
                row = []
                for k in range(9):
                    a = tau * k / 9
                    x = cos(a)
                    y = sin(a)
                    c = [ink[3], ink[2] if y < .029 else ink[1], dark][j]
                    warp = sin(3 * a + i + self.stock.seed) * .091
                    q = u + w * scale * (x + .124 * y + warp)
                    z = v + h * scale * (y + .09 * x + warp - .297 * x*x)
                    row.append(point(curl, q, z, c, r))
                if j:
                    curl.join(last, row)
                last = row
            curl.hem(last, point(curl, u, v, dark * .783, .01))
        # Small scalloped lichens catch cool light close to the buttress.
        center = rng.uniform(5.73, 11.3)
        level = rng.uniform(1.331, 2.184)
        for u, v, r in ((center, level, .594), (center + .733, level + .224, .224),
                        (center + .418, level - .263, .386), (center - 4.816, 2.532, .379)):
            b = self.wood.patch(False, False)
            ring = []
            for k in range(11):
                a = tau*k/11 + .124
                spread = r * (.82 + .204 * sin(a*2.463) + rng.uniform(-.186, .232))
                ring.append(point(b, u + spread * cos(a), v + .317 * spread * sin(a),
                                  patina[1 if k%2 else 0], .012))
            b.hem(ring, point(b, u, v, patina[2], .026))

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
                if (b - a).normalized().z < .87:
                    rise = Z * thickness * .68
                    snow = self.cold.uniform(.93, 1.48)
                    top = .048 + thickness * snow
                    icing(self.snow, a + rise, b + rise * .70,
                          thickness * (1.02 + .32 * snow), top, outline and j % 2 == 0)
                    drift = a.lerp(b, self.cold.uniform(.13, .41)) + rise
                    if thickness > .054:
                        powder(self.snow, drift + Z * top * .67,
                               V((top * 1.17, top * .93, top * .65)))
                    if j == 1:
                        powder(self.snow, a + Z * thickness * 1.1,
                               V((top * 1.46, top * 1.20, top * 1.05)), True)
        rings = sweep(self.wood, path, widths, colors, sides, outline, .093)
        if pale and radius > .09:
            self.striae(rings, True, True)
        return path

    def buds(self, stem, tip, wide, tall, direction, large):
        # The same perennial twig fits the painted canopy in summer and the
        # spindles that carry dormant terminal buds when the leaves drop.
        mid = stem.lerp(tip, .45) + direction * .065
        spur(self.wood, stem, mid, tip, .037 if large else .027, self.bark[3], True)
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
            if i == 1 or (large and i == 0):
                icing(self.snow, start + Z * .015, kink + Z * .012, .047 * scale, .051 * scale, False)
            if not large and i == 1:
                self.seed_heads(kink, end, a)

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
        return self.wood, self.leaves, self.winter, self.snow


    def seed_heads(self, kink, end, a):
        r = self.cold
        side = radial(a)
        transverse = Z.cross(side)
        if self.stock in (BIRCH, ASPEN):
            if r.random() > .73:
                return
            for i in range(r.choice((2, 3))):
                start = kink.lerp(end, .62 + .13 * i)
                axis = (side * (i - 1) * .46 - Z).normalized()
                length = r.uniform(.118, .238)
                shoulder = start + axis * length * .26
                sweep(self.winter, [start, shoulder, start + axis * length],
                      [.007, .032, .017], CATKIN, 4)
        elif self.stock == OAK:
            from northstar_boughs import leaf, SPRAY
            if r.random() < .52:
                return
            for j in range(3):
                d = (side + transverse * (j-1) - Z * r.uniform(.67, 1.75)).normalized()
                leaf(self.winter, COPPER, kink.lerp(end, .64 + .13 * j), d, Z.cross(d),
                     r.uniform(.137, .268), .078, .5 + j * .12, False, SPRAY, .57, .49, .36)
        elif self.stock == MAPLE and r.random() < .49:
            for j in (-1., 1.):
                axis = (-Z + side * .78 * j).normalized()
                sweep(self.winter, [end, end + axis * .075, end + axis * .142],
                      [.013, .038, .021], COPPER[1:], 4)
        elif self.stock == CRAB and r.random() < .8:
            for j in range(3):
                pedicel = len(self.winter.pieces)
                tip = kink.lerp(end, .64 + .11 * j) - Z * .12 + transverse * .056 * (j-1)
                spur(self.winter, kink.lerp(end, .64 + .11 * j), tip + Z * .053,
                     tip, .011, self.bark[-1])
                apple(self.winter, tip, .062, j == 1)
                self.winter.tie(pedicel)


def apple(layer, center, radius, outline, sun=0.):
    """Pair the shadow round a short calyx with a light-catching shoulder."""
    ink = tuple(map(dye, (0x68253b, 0xc52635, 0xff5740, 0xffb553)))
    fruit = layer.patch(outline, seasonal=False)
    for half in (-1, 1):
        ring = []
        for i in range(6):
            d = radial(i * tau / 6)
            w = radius * (.925 + .076 * half)
            light = .4 + half * .23 + .139 * d.x + sun
            p = center + d * w + Z * (.444 * radius * half)
            ring.append(fruit.point(p, d + Z * (.57 * half), ramp(ink, light)))
        if half == -1:
            low = ring
            fruit.hem(ring, fruit.point(center - Z * radius, -Z, ink[0]), True)
        else:
            fruit.join(low, ring)
            fruit.hem(ring, fruit.point(center + Z * radius * .87, Z, ink[3]))




def collar(layer, r):
    b = layer.patch(True)
    for j in range(3):
        ring = []
        for i in range(20):
            a = tau * i / 20
            d = radial(a)
            lobe = (.5 + .29 * sin(3. * a) + .21 * cos(5. * a))
            h = (0., .075 + .06 * lobe, .098 + .25 * lobe)[j]
            width = (.324 + .019 * lobe, .312, r * .55)[j]
            ring.append(b.point(d * width + Z * h, d + Z * (.15 + j), ICE[j]))
        if j:
            b.join(prev, ring)
        prev = ring


def powder(layer, p, r, outline=False):
    b = layer.patch(outline)
    for j in range(2):
        ring = []
        for i in range(6):
            d = radial(i * tau / 6 + .31 * j)
            n = d * (1. - .52 * j) + Z * (.04 + .85 * j)
            w = 1. - .25 * j + .15 * sin(4 * i + p.x)
            q = p + r * (d * w + Z * (j * .67 - .11 + .16 * d.x))
            ring.append(b.point(q, n, ICE[1 + j]))
        if j:
            b.join(prev, ring)
        prev = ring
    b.hem(list(range(6)), b.point(p - Z * r.z * .66, -Z, ICE[0]), True)
    b.hem(ring, b.point(p + r * V((.24, -.05, .93)), Z, ICE[3]))
