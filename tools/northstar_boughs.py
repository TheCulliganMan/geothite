"""Folded leaf sprays, sunlit shoulders and small flowering spurs."""
from math import atan2, cos, sin, sqrt, tau

from northstar_arbor import ASPEN, BIRCH, CRAB, ELM, MAPLE, OAK, WILLOW, TAMARACK
from northstar_woodcut import V, X, Y, Z, clamp, dye, kernel, radial, ramp

# Outer hems, starting at the near corner of the petiole. Large folded
# leaves and tightly grouped small leaves share the same shading direction.
LOBE = {
    MAPLE: ((-.38, .26), (-.96, .42), (-.54, .51), (-.83, .87), (-.27, .76),
            (.08, 1.04), (.34, .72), (.84, .84), (.63, .51), (.98, .37), (.36, .24)),
    OAK: ((-.5, .18), (-.82, .40), (-.57, .49), (-.94, .66), (-.61, .81),
          (-.27, .77), (-.18, .94), (.29, 1.), (.53, .79), (.95, .66),
          (.60, .46), (.83, .33), (.58, .19)),
    ASPEN: ((-.6, .12), (-1., .4), (-.88, .69), (-.51, .86), (.02, 1.),
            (.67, .79), (.93, .51), (.75, .21), (.36, .12)),
    BIRCH: ((-.80, .21), (-.99, .42), (-.68, .54), (-.79, .69), (-.22, .79),
            (-.08, 1.), (.52, .75), (.49, .55), (.97, .49), (.76, .26)),
    ELM: ((-.52, .25), (-.86, .50), (-.69, .55), (-.62, .78), (.12, 1.),
          (.57, .70), (.76, .43), (.48, .34), (.77, .28), (.35, .12)),
}
FOLD = ((-.76, .26), (-.9, .59), (.07, 1.), (.66, .77), (.9, .32))
SPRAY = ((-.50, .20), (-1.0, .52), (-.60, .77), (-.27, .62), (0., 1.),
         (.37, .72), (.78, .86), (.83, .41), (.36, .17))
PETALS = tuple(map(dye, (0xba405a, 0xff7583, 0xffc0bb, 0xfff0db)))
GOLD = tuple(map(dye, (0xe46439, 0xffba39, 0xffe078)))


def sky(tree, p, jitter=.0):
    h = clamp(p.z / tree.height)
    outward = clamp(p.xy.length / 2.)
    return clamp(.12 + .56 * h + .11 * outward + jitter, .15, .89)


def volume(tree, c, size, angle, large, bias):
    """Fold the outer hem of each shoulder into individual hanging sprays."""
    rng = tree.hand
    drape = tree.stock in (BIRCH, ELM, WILLOW)
    roll = rng.uniform(-.21, .21)
    x = radial(angle)
    y = Z.cross(x)
    n = 7 if large else 5
    tone = sky(tree, c, bias + rng.uniform(-.093, .056))
    ink = lambda f: ramp(tree.greens, tone + f)
    b = tree.leaves.patch(True)
    sag = .22 if drape else .085
    shadow = c + x * (.13 * size.x) - Z * size.z * (.86 if drape else .67)
    bottom = b.point(shadow, (.23 * x - Z), ink(-.52), .18)
    ring, middle, anchors = [], [], []
    phase = rng.uniform(0., tau)
    for i in range(n):
        a = tau * (i + rng.uniform(-.14, .14)) / n + phase
        q = .96 + .082 * sin(3 * a - phase)
        slant = .13 * sin(2 * a + phase) + roll * sin(a)
        protrusion = rng.uniform(-.08, .096)
        for j in range(2):
            t = a + j * rng.uniform(.38, .56) * tau / n
            dx, dy = cos(t), sin(t)
            radial_p = x * (dx * size.x) + y * (dy * size.y)
            outward = x * dx + y * dy
            f = (.81 if j else 1.089) * q + protrusion
            z = (-.46 if j == 0 else -.10) + slant - sag * dx + rng.uniform(-.115, .135)
            p = c + radial_p * f + Z * size.z * z
            normal = outward + Z * (-.49 if j else -.19)
            light = -.16 + .16 * z + .083 * dx - j * .14 + .06 * sin(t * 3.5)
            ring.append(b.point(p, normal, ink(light), .24 if j else .51))
            if j == 0:
                foot = p
                shoulder = c + radial_p * (.85 * q + protrusion) - x * (.045 * size.x)
                shoulder += Z * size.z * (.44 + slant + rng.uniform(-.12, .13))
                middle.append(b.point(shoulder, outward * .83 + Z * .73, ink(.018 + .136 * dx + .13 * slant), .22))
                anchors.append((outward, foot, shoulder))
    pole = c - x * (size.x * .06) + y * (size.y * roll) + Z * size.z * rng.uniform(.99, 1.12)
    top = b.point(pole, Z - x * .08 + y * roll, ink(.153), .12)
    b.hem(ring, bottom, True)
    for i, upper in enumerate(middle):
        k = 2*i
        valley = ring[k+1]
        b.tri(ring[k], valley, upper)
        b.tri(valley, middle[(i+1)%n], upper)
        b.tri(valley, ring[(k+2)%(n*2)], middle[(i+1)%n])
    b.hem(middle, top)
    return anchors, pole, tone


def leaf(layer, palette, start, axis, side, length, width, tone, outline, shape,
         curl=.29, fold=.2, motion=1.):
    """All perimeter vertices meet a raised midrib and a shaded back."""
    axis = axis.normalized()
    side = (side - axis * axis.dot(side)).normalized()
    up = axis.cross(side)
    def at(x, f, dz):
        return (start + side * (width * x) + axis * (length * f)
                + up * (dz * width - curl * length * f * f))
    b = layer.patch(outline)
    edge = [b.point(start, up - axis * .9, ramp(palette, tone - .39))]
    # Counterclockwise seen from above (axis, side, up).
    for x, f in shape:
        dz = fold * (-abs(x) * .62 + .16 + .32 * x)
        n = up * .77 + axis * (1.29 * f - .46 + curl * f) + side * (x * .46)
        shade = tone + .32 * (f - .47) + .07 * x
        edge.append(b.point(at(x, f, dz), n, ramp(palette, shade), motion * f))
    a = b.point(at(-.08, .49, .29), up + axis * .28, ramp(palette, tone + .105), .38 * motion)
    d = b.point(at(.02, .43, -.31), -up + axis * .32, ramp(palette, tone - .31), .34 * motion)
    b.hem(edge, a)
    b.hem(edge, d, True)


def brushes(tree, record, geometry, j):
    c, size, angle, major, bias = record
    rng = tree.hand
    anchors, top, tone = geometry
    n = len(anchors)
    i = (j * 3 + int(abs(angle) * 4.41)) % n
    d, foot, shoulder = anchors[i]
    tangent = Z.cross(d)
    direction = d + tangent * rng.uniform(-.33, .33)
    stock = tree.stock
    if j < 2:
        # Extend along a tilted facet from a point on the actual canopy.
        p = top.lerp(shoulder, rng.uniform(.21, .45))
        grade = .125
        lift = rng.uniform(-.36, .07)
    else:
        p = shoulder.lerp(foot, rng.uniform(.03, .33))
        grade = -.065
        lift = rng.uniform(-1.06, -.23)
    p = p.lerp(c, .044)
    if stock in (BIRCH, WILLOW):
        lift -= .44
    if stock == ELM:
        lift -= .21
    axis = direction + Z * lift
    scale = clamp(size.x, .34, .78)
    length = scale * rng.uniform(.67, .98)
    width = length * rng.uniform(.41, .62)
    light = clamp(tone + rng.uniform(-.117, .085) + grade, .26, .858)
    shape = LOBE.get(stock, SPRAY) if j in (0, 3) else SPRAY if j % 2 else FOLD
    twist = rng.uniform(-.56, .56)
    leaf(tree.leaves, tree.greens, p, axis, tangent + Z * twist, length, width, light,
         major and j == 0, shape, rng.uniform(.18, .46), .32)
    if j == 1 or (major and j in (0, 2, 4)):
        side = direction + tangent * (.94 if j % 2 else -1.12)
        leaf(tree.leaves, tree.greens, p, side + Z * (lift + .17),
             Z.cross(side) - Z * twist, length * .83, width * .68,
             light + rng.uniform(-.102, .079), False, FOLD)


def foliage(tree):
    pods = [(info, volume(tree, *info)) for info in tree.centers]
    tree.hand.shuffle(pods)
    budget = 7910 - tree.wood.count()
    cost = tree.leaves.count()
    for j in range(7):
        for info, geometry in pods:
            if cost + 45 > budget:
                return
            if not info[3] and j > 4:
                continue
            start = len(tree.leaves.pieces)
            brushes(tree, info, geometry, j)
            cost += sum(len(p.triangles) for p in tree.leaves.pieces[start:])
