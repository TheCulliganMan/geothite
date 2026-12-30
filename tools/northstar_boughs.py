"""Folded leaf sprays, sunlit shoulders and small flowering spurs."""
from math import atan2, cos, sin, sqrt, tau

from northstar_arbor import ASPEN, BIRCH, CATKIN, CRAB, ELM, MAPLE, OAK, WILLOW, TAMARACK, along, apple
from northstar_woodcut import V, Z, clamp, dye, kernel, radial, ramp, sweep

# Outer hems, starting at the near corner of the petiole. Large folded
# leaves and tightly grouped small leaves share the same shading direction.
LOBE = {
    MAPLE: ((-.51, .15), (-.98, .36), (-.48, .43), (-.81, .87), (-.25, .66),
            (.04, 1.09), (.31, .65), (.84, .84), (.55, .44), (1., .32), (.45, .18)),
    OAK: ((-.67, .17), (-.84, .31), (-.71, .41), (-.37, .46), (-.94, .57),
          (-.99, .72), (-.73, .81), (-.34, .73), (-.43, .92), (.04, 1.),
          (.37, .93), (.34, .75), (.74, .79), (.95, .66), (.89, .56),
          (.46, .48), (.85, .33), (.78, .19), (.38, .15)),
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
    roll = rng.uniform(-.265, .265)
    if tree.stock == BIRCH:
        size = V((size.x * 1.06, size.y, size.z * .86))
    x = radial(angle)
    y = Z.cross(x)
    n = 7 if large else 4 if tree.stock == MAPLE else 5
    tone = sky(tree, c, bias + rng.uniform(-.093, .056))
    canopy = tree.stock in (OAK, MAPLE, ELM)
    def ink(f):
        return ramp(tree.greens, tone + f)
    b = tree.leaves.patch(True)
    sag = .30 if tree.stock == BIRCH else .21 if drape else .085
    shadow = c + x * (.13 * size.x) - Z * size.z * (.86 if drape else .67)
    bottom = b.point(shadow, (.23 * x - Z), ink(-.52), .18)
    ring, middle, anchors, folds = [], [], [], []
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
            f = (.79 if j else 1.035) * q + protrusion
            z = (-.395 if j == 0 else -.165) + slant - sag * dx + rng.uniform(-.115, .135)
            if canopy:
                z += .24 * sin(4.71 * t + phase)
                f += .087 * cos(3.1 * t - phase)
            p = c + radial_p * f + Z * size.z * z
            normal = outward + Z * (-.49 if j else -.19)
            light = -.16 + .16 * z + .083 * dx - j * .14 + .06 * sin(t * 3.5)
            ring.append(b.point(p, normal, ink(light), .24 if j else .51))
            if j == 0:
                foot = p
                shoulder = c + radial_p * (.885 * q + protrusion) - x * (.045 * size.x)
                shoulder += Z * size.z * (.37 + slant + rng.uniform(-.12, .13))
                middle.append(b.point(shoulder, outward + Z * .57, ink(-.067 + .114 * dx + .12 * slant), .33))
                anchors.append((outward, foot, shoulder))
            else:
                # Staggered little ridges overhang the valleys between
                # hanging sprays, breaking the uninterrupted dome of the crown.
                q0 = sin(3.77 * t - phase)
                lip = c + radial_p * (1.02 + .09 * q0 + protrusion)
                lip += Z * size.z * (.062 + .12 * q0 - .13 * dx + slant)
                bent = outward * .9 + Z * (.22 + .33 * q0)
                low = b.point(lip, bent, ink(-.046 + .124 * dx + .12 * q0), .68)
                high_p = c + radial_p * (.60 + .118 * q0) + Z * size.z * (.788 + slant * .43)
                if canopy:
                    high_p += Z * size.z * (.151 * q0 - .053) + radial_p * (q0 * .093)
                high_n = outward * .55 + Z * .86
                high = b.point(high_p, high_n, ink(.124 + .094 * dx + .082 * q0), .29)
                folds.append((low, high, outward, lip, high_p))
    pole = c - x * (size.x * .097) + y * (size.y * roll) + Z * size.z * rng.uniform(.90, 1.05)
    top = b.point(pole, Z - x * .08 + y * roll, ink(.153), .12)
    b.hem(ring, bottom, True)
    for i, upper in enumerate(middle):
        k = 2*i
        valley = ring[k+1]
        low, high, outward, lip, high_p = folds[i]
        right = middle[(i+1)%n]
        b.tri(ring[k], valley, upper)
        b.tri(valley, low, upper)
        b.tri(valley, right, low)
        b.tri(valley, ring[(k+2)%(n*2)], right)
        b.tri(upper, low, high)
        b.tri(low, right, high)
        b.tri(upper, high, top)
        b.tri(high, right, top)
        anchors.append((outward, lip, high_p))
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


def flutter(layer, start, direction, cross, width, ink, motion, *, anchor=0., outline=False):
    """Small folded blade with a ridge shared by its lit and shaded faces."""
    b = layer.patch(outline)
    up = direction.cross(cross).normalized()
    d = direction.normalized()
    n = (up + Z * .38).normalized()
    root = b.point(start, n - d * .32, ink[0], anchor)
    warp = motion - anchor
    a = b.point(start + direction * .47 - cross * width, n - cross * .75, ink[1], anchor + .42 * warp)
    mid = b.point(start + direction * .56 + up * width * .43, n + d * .46, ink[2], anchor + .56 * warp)
    c = b.point(start + direction * .42 + cross * width, n + cross * .75, ink[1] * 1.04, anchor + .42 * warp)
    tip = b.point(start + direction - up * width * .50, n + d * .51, ink[-1], motion)
    b.tri(root, a, mid)
    b.tri(mid, a, tip)
    b.tri(mid, tip, c)
    b.tri(root, mid, c)
    b.tri(root, c, a)
    b.tri(a, c, tip)


def brushes(tree, record, geometry, j):
    c, size, angle, major, bias = record
    rng = tree.hand
    anchors, top, tone = geometry
    n = len(anchors)
    i = (j * 5 + j // 3 + int(abs(angle) * 4.41)) % n
    d, foot, shoulder = anchors[i]
    tangent = Z.cross(d)
    direction = d + tangent * rng.uniform(-.43, .43)
    stock = tree.stock
    # Grow from the folds themselves, including the cool lower course.
    if j in (0, 2, 5, 7):
        p = top.lerp(shoulder, rng.uniform(.19, .84))
        grade = .076
        lift = rng.uniform(-.32, .11)
    else:
        p = shoulder.lerp(foot, rng.uniform(.22, .82))
        grade = -.099
        lift = rng.uniform(-1.19, -.13)
    p = p.lerp(c, .039)
    if stock in (MAPLE, ELM, OAK) and j in (0, 2):
        # Anchor the blade at the actual vertex of a light-catching fold.
        # A chord across the upper course can bury a whole leaf.
        p = shoulder.lerp(c, .055)
        lift = rng.uniform(-.61, -.12)
        if j == 2:
            p = top.lerp(c, .044)
            lift += .47
    if stock in (BIRCH, WILLOW):
        lift -= .43
    if stock == ELM:
        lift -= .36
    if stock == OAK:
        lift *= .72
    axis = direction + Z * lift
    scale = clamp(size.x, .34, .76)
    length = scale * rng.uniform(.75, 1.03)
    width = length * rng.uniform(.36, .49)
    if stock == ASPEN:
        width *= 1.08
    elif stock == MAPLE:
        width *= 1.12
        length *= 1.13
    elif stock == ELM:
        length *= 1.19
        width *= .77
    if j == 3 and not major:
        length *= .71
        width *= .71
    light = clamp(tone + rng.uniform(-.138, .078) + grade, .22, .895)
    twist = rng.uniform(-.44, .44)
    if (j == 0 and major) or (j == 3 and stock != BIRCH) or (major and j == 2 and stock == MAPLE):
        if stock == ASPEN:
            light += .065
            twist *= 1.63
        leaf(tree.leaves, tree.greens, p, axis, tangent + Z * twist, length,
             width, light, j == 0, LOBE.get(stock, SPRAY), rng.uniform(.16, .44), .39)
    else:
        count = 4 if stock == BIRCH else 3
        for k in range(count):
            q = (k / (count - 1) - .5) * 2.
            vein = axis + tangent * (q * .91) + Z * rng.uniform(-.39, .43)
            run = length * rng.uniform(.47, .88) * (1. - abs(q) * .23)
            if stock == BIRCH:
                run *= .86
            center = p.lerp(c, .033 * abs(q))
            across = (Z.cross(vein) + Z * twist).normalized()
            shine = light + rng.uniform(-.14, .093)
            pigment = tuple(ramp(tree.greens, shine + f) for f in (-.29, -.05, .124, .16))
            flutter(tree.leaves, center, vein.normalized() * run, across, run * rng.uniform(.29, .44),
                    pigment, rng.uniform(.73, 1.))


def foliage(tree):
    if tree.stock in (WILLOW, TAMARACK):
        from northstar_wetwoods import fringe, needles
        return fringe(tree) if tree.stock == WILLOW else needles(tree)
    pods = [(info, volume(tree, *info)) for info in tree.centers]
    tree.hand.shuffle(pods)
    if tree.stock == CRAB:
        blossoms(tree, pods)
    if tree.stock == BIRCH:
        catkins(tree, pods)
    if tree.stock == ASPEN:
        coins(tree, pods)
    if tree.stock in (OAK, MAPLE, ELM):
        sunward(tree, pods)
    budget = 7910 - tree.wood.count() - max(tree.flowers.count(), tree.fruit.count())
    cost = tree.leaves.count()
    for j in range(9):
        for info, geometry in pods:
            if cost + 45 > budget:
                return
            if not info[3] and j > 5:
                continue
            start = len(tree.leaves.pieces)
            brushes(tree, info, geometry, j)
            cost += sum(len(p.triangles) for p in tree.leaves.pieces[start:])



def flower(tree, p, axis, w, phase, open_bud):
    b = tree.flowers.patch(open_bud, seasonal=False)
    u = axis.orthogonal().normalized()
    v = axis.cross(u)
    rim = []
    for i in range(15):
        s = i / 15 * tau + phase
        d = u * cos(s) + v * sin(s)
        r = w * (1.08 if i % 3 else .57)
        z = w * (.093 + .13 * sin(3 * s) + (.27 if i % 3 else .14))
        c = PETALS[3 if i % 3 else 1]
        rim.append(b.point(p + d * r + axis * z, axis + d * .39, c, .21))
    b.hem(rim, b.point(p - axis * (w * .24), axis, PETALS[1], .18))
    b.hem(rim, b.point(p - axis * (w * .55), -axis, PETALS[0], .18), True)
    kernel(tree.flowers, p + axis * (w * .11), V((.315, .315, .366)) * w,
           GOLD, axis, 5, False, .18)


def blossoms(tree, pods):
    rng = tree.hand
    for i, (info, (anchors, top, tone)) in enumerate(pods):
        c, size, a, major, bias = info
        for j in range(3 if major else 2):
            direction, low, shoulder = anchors[(i + 2 * j) % len(anchors)]
            side = Z.cross(direction)
            if j == 1:
                base = shoulder.lerp(low, .43)
                axis = direction + Z * .43
            else:
                base = shoulder.lerp(top, rng.uniform(.13, .56))
                axis = direction * .71 + Z
            normal = axis.normalized()
            phase = rng.uniform(0., tau)
            w = rng.uniform(.126, .205)
            p = base + normal * (w * .28)
            floret = len(tree.flowers.pieces)
            flower(tree, p, normal, w, phase, major and j != 2)
            tree.flowers.tie(floret)
            # Follow the same spur back to the branch, even for fruit set
            # below the lower lip of a canopy. The petiole is fixed in place.
            if j in (0, 1):
                stem = base.lerp(shoulder, .14)
                joint = stem + normal * (.74 * w) + direction * (.28 * w)
                tip = joint + direction * (.33 * w) - Z * (w * .92)
                pedicel = len(tree.fruit.pieces)
                sweep(tree.fruit, [stem, joint, tip], [.016, .014, .01],
                      [tree.bark[3]] * 3, 3, major and j == 1)
                apple(tree.fruit, tip, w * .74, major and j == 1, .13 * sin(phase))
                tree.fruit.tie(pedicel)
            if j == 1:
                kernel(tree.flowers, p + side * w, V((.47, .53, .75)) * w,
                       PETALS[:3], (normal + side * .52).normalized(), 5, False, .23)


def catkins(t, pods):
    """Paper birch has copper pendants and supple, descending branchlets."""
    r = t.hand
    for j, (info, (anchors, top, tone)) in enumerate(pods):
        c, size, a, major, bias = info
        if not major and j % 3:
            continue
        outward = radial(a)
        d, base, shoulder = max(anchors, key=lambda q: (q[1]-c).dot(outward))
        side = Z.cross(d)
        start = base.lerp(shoulder, .32)
        elbow = base + .119 * d - .062 * Z
        span = r.uniform(.41, .81)
        end = elbow + d * r.uniform(.07, .17) + side * r.uniform(-.14, .14) - Z * span
        path = [start, elbow, end]
        twig = len(t.leaves.pieces)
        sweep(t.leaves, path, [.019, .014, .006], [t.bark[3]] * 3, 3)
        for i in range(5):
            p = along(path, .78 + i * .29)
            n = (d * .64 + side * (.91 if i % 2 else -.86) - Z * (.68 + .18 * i)).normalized()
            w = r.uniform(.177, .308)
            pigment = tuple(ramp(t.greens, tone + f + .031 * i)
                            for f in (-.29, -.16, .054, -.036))
            flutter(t.leaves, p, n * w, Z.cross(n).normalized(), .37 * w, pigment, 1.)
        if j % 2 == 0:
            axis = (-Z + d * .24).normalized()
            kernel(t.leaves, elbow + .11 * axis, V((.034, .034, .12)), CATKIN, axis, 4)
        t.leaves.tie(twig)


def coins(t, pods):
    """Loose, round aspen leaves, including glimpses of their pale undersides."""
    r = t.hand
    silver = tuple(map(dye, (0x225451, 0x538e73, 0x8eae75, 0xc2d984, 0xe1efad)))
    for j, (info, (anchors, top, tone)) in enumerate(pods):
        d, foot, shoulder = max(anchors, key=lambda q: q[1].xy.length)
        side = Z.cross(d)
        p = shoulder.lerp(foot, .27 if j % 2 else .65)
        tilt = r.uniform(-.84, .34)
        axis = d + Z * tilt + side * r.uniform(-.43, .43)
        size = r.uniform(.20, .34)
        leaf(t.leaves, silver if j % 3 == 1 else t.greens, p, axis,
             side + Z * r.uniform(-1.34, 1.34), size, .52 * size, tone + .054,
             False, LOBE[ASPEN], .07, .11)


def sunward(tree, pods):
    """Graduated leaves over the crown and a few distinctive exposed spurs."""
    rng = tree.hand
    gold = tuple(map(dye, (0x63362b, 0xbd743b, 0xfdc462)))
    chestnut = tuple(map(dye, (0x462937, 0x794234, 0xab6535)))
    keys = tuple(map(dye, (0x995034, 0xc6883d, 0xead56a, 0xfbf2a2)))
    for j, (info, (anchors, pole, tone)) in enumerate((p for p in pods if p[0][3])):
        c, size, a, _, _ = info
        d, foot, shoulder = max(anchors, key=lambda q: q[1].xy.length)
        side = Z.cross(d)
        # A short fan reaches across the exposed shoulder. Flick the outer
        # pair out of the apex normal so the sun catches just one edge.
        for k in (-1, 0, 1):
            axis = d * .81 + side * (.83 * k) + Z * rng.uniform(-.48, -.07)
            span = size.x * rng.uniform(.52, .87)
            p = pole.lerp(c, .041) + side * (k * .022)
            colors = tuple(ramp(tree.greens, tone + i + k * .064)
                           for i in (-.13, .014, .19, .21))
            flutter(tree.leaves, p, axis.normalized() * span, Z.cross(axis).normalized(),
                    span * (.25 if tree.stock == ELM else .40), colors, .97)
        if tree.stock == ELM:
            # A free spray curls over the lip of the branch like the larger
            # trunk bending over from the top of the vase.
            for k in (-1, 0, 1):
                start = foot.lerp(shoulder, .11 + .19 * abs(k))
                axis = .33 * d + side * (.37 * k) - Z * (.91 - .22 * abs(k))
                span = rng.uniform(.54, .84) * (1. - abs(k) * .29)
                leaf(tree.leaves, tree.greens, start, axis, side + Z * .29 * k,
                     span, span * .249, tone - .023 + k * .068, k == 0,
                     SPRAY if k == 0 else FOLD, .17, .51)
        elif tree.stock == OAK and j % 3 == 1:
            for k in (-1, 1):
                axis = (Z - d * .37 + side * (k * .57)).normalized()
                start = len(tree.leaves.pieces)
                base = foot.lerp(shoulder, .045) - axis * .071
                sweep(tree.leaves, [foot.lerp(shoulder, .24), base + axis * .023],
                      [.016, .012], chestnut[:2], 3)
                kernel(tree.leaves, base - axis * .076, V((.064, .064, .104)), gold, axis, 6)
                kernel(tree.leaves, base, V((.078, .078, .066)), chestnut, axis, 6)
                tree.leaves.tie(start)
        elif tree.stock == MAPLE and j % 3 != 1:
            # Paired keys have a warm seed and a translucent chartreuse wing.
            key = len(tree.leaves.pieces)
            seed = foot.lerp(shoulder, .03) + d * .013
            kernel(tree.leaves, seed, V((.047, .045, .05)), gold, Z, 4)
            for k in (-1., 1.):
                axis = (-Z + d * .26 + side * k * .81).normalized()
                start = seed + axis * .026
                flutter(tree.leaves, start, axis * rng.uniform(.21, .31),
                        d.cross(axis).normalized(), .082, keys, .94)
            tree.leaves.tie(key)
