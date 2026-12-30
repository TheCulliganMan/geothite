"""The open, upturned tamarack and the bankside willow."""
from math import cos, sin, tau

from northstar_arbor import Tree, WILLOW, TAMARACK, along, BUD, icing, powder, spur
from northstar_woodcut import V, Z, clamp, dye, kernel, radial, ramp, sweep


def willow():
    t = Tree(WILLOW)
    stem = t.bole([(0., 0., 0., .304), (0., 0., .31, .253), (-.065, .02, .70, .222),
                   (-.216, .018, 1.27, .201), (-.148, .046, 1.79, .192),
                   (.063, -.06, 2.26, .162), (.14, -.17, 2.88, .114),
                   (.22, -.22, 3.46, .092), (.27, .05, 4.01, .069),
                   (.06, .07, 4.46, .035)])
    t.whips = []
    for j, (anchor, heading, span, top, drop) in enumerate((
            (3.41, 3.07, 1.68, 3.28, 1.81), (4.25, 1.42, 1.44, 3.14, 2.06),
            (4.33, -.68, 1.67, 3.21, 2.19), (4.81, .53, 1.69, 3.52, 1.92),
            (4.62, -2.104, 1.45, 3.316, .924), (5.26, 2.14, 1.41, 3.85, 1.68),
            (5.62, -2.62, 1.37, 3.94, 1.65), (5.43, .058, 1.19, 4.21, 1.73),
            (6.12, -1.18, 1.23, 4.13, 1.40), (6.78, 1.31, 1.04, 4.31, 1.24),
            (7.07, 2.86, .97, 4.58, 1.29))):
        d = radial(heading)
        side = Z.cross(d) * (-1. if j % 2 else 1.)
        base = along(stem, anchor)
        apex = d * span * .69 + side * .13 + Z * top
        end = d * span + Z * (top - .29)
        elbow = base.lerp(apex, .58) + Z * .21 - side * .14
        arm = t.limb(stem, anchor, .133 - j * .0068, elbow, apex, end)
        t.cluster(arm, apex + Z * .05, (.66, .73, .46), heading, True, 1.76, -.11 + j * .012)
        t.cluster(arm, end + side * .22, (.49, .58, .46), heading + .3, False, 2.83, -.086)
        for index, amount in enumerate((-.75, -.24, .15, .64)):
            p = end.lerp(apex, .31 + .23 * abs(amount)) + side * amount * .56
            rod = end.lerp(apex, .62) if index in (0, 3) else end
            arc = p + d * .23 + Z * .09
            grip = arc + d * .16 - Z * .33
            length = min(drop * t.hand.uniform(.75, 1.25), grip.z - .33)
            sway = .121 * sin(j * 4.73 + amount * 2.557)
            tail = grip + d * (.136 + amount * .084) + side * (amount * .294 + sway) - Z * length
            soft = grip.lerp(tail, .45) + d * (.131 + sway * .6) + side * (.056 - sway * .4)
            t.whips.append(([rod, arc, grip, soft, tail], d, index, amount))
            if index != 2:
                # Usher the twig over the heavy shoulder in an arch. The
                # peeled winter silhouette shows the entire bend.
                crest = rod.lerp(arc, .66) + Z * .061
                bend = arc.lerp(grip, .23) + Z * .062
                tip = tail.lerp(grip, .16)
                path = [rod, crest, bend, grip, soft, tip]
                sweep(t.winter, path, [.026, .022, .017, .014, .009, .003],
                      [t.bark[-1]] * 6, 3, index == 1)
                if index == 0:
                    branch = grip.lerp(soft, .67)
                    spur(t.winter, branch, soft + side * .12,
                         soft.lerp(tip, .68) + side * .15, .012, t.bark[2])
    leader = t.limb(stem, 8.41, .048, (-.12, .04, 4.54), (-.52, .15, 4.76),
                    (-.86, .22, 4.62), sides=4)
    for i, x in enumerate((-.31, .08, .37)):
        start = along(leader, 1.68 + .34 * i)
        tip = start + V((-.35, x, -.43))
        spur(t.winter, start, tip.lerp(start, .45) + Z * .26, tip, .02, t.bark[-1], True)
    t.cluster(stem, (.05, .09, 4.57), (.68, .81, .51), .21, True, 8.9, .04)
    return t


def shoot(t, path, d, offset):
    """A light-catching strand with room for daylight between the leaves."""
    side = Z.cross(d)
    # Three facets wide. Carry the petiole weight continuously down the
    # bend, from the sheltered knuckle all the way to the last leaflet.
    b = t.leaves.patch(True)
    root = b.point(path[0], Z, t.bark[-1])
    for j, (radius, flex) in enumerate(((.045, .04), (.031, .19), (.021, .56))):
        ring = []
        for i in range(3):
            a = tau * i / 3 + offset * .49
            n = d * cos(a) - side * sin(a)
            ink = ramp(t.greens, .47 - .085 * j + .105 * cos(a))
            ring.append(b.point(path[j+1] + n * radius, n, ink, flex))
        if j:
            b.join(prev, ring)
        else:
            b.hem(ring, root, True)
        prev = ring
    b.hem(ring, b.point(path[-1], d - Z * .54, t.greens[1], 1.))


def fringe(t):
    from northstar_boughs import flutter, brushes, volume
    pods = [(info, volume(t, *info)) for info in t.centers]
    t.hand.shuffle(pods)
    for record, geo in pods:
        brushes(t, record, geo, 0)
        if record[3]:
            brushes(t, record, geo, 2)
    for path, d, _, offset in t.whips:
        shoot(t, path, d, offset)

    rng = t.hand
    budget = (7900 - t.wood.count() - t.leaves.count()) // 6
    total = sum((path[2] - path[-1]).length + .73 for path, *_ in t.whips)
    left = budget
    for path, d, index, offset in t.whips:
        side = Z.cross(d)
        span = (path[2] - path[-1]).length + .73
        count = min(left, round(budget * span / total))
        left -= count
        tone = .634 + .098 * (path[1].z - 3.379) + rng.uniform(-.135, .098)
        reach = rng.uniform(.884, 1.124)
        for j in range(count):
            f = (j + rng.uniform(.19, .71)) / count
            u = 1.192 + 2.796 * f
            start = along(path, u)
            # Individual lancelets wrap the shoot. The longest are near its
            # shoulder. At the trailing end they narrow and follow the water.
            s = 1 if j%2 else -1
            cross = side * (s * (.663 - f * .293)) + d * (.93 - f * .873)
            axis = (cross * rng.uniform(.62, 1.23) - Z).normalized()
            length = min((.782 - f * .396) * reach * rng.uniform(.83, 1.237), max(.121, start.z - .177))
            across = (side + d * (offset * .713 - s * .414) + Z * (.238*s)).normalized()
            ink = clamp(tone - .216*f + rng.uniform(-.117, .196), .21, .868)
            pigment = tuple(ramp(t.greens, ink + q) for q in (-.267, -.061, .153, .086))
            anchor = .04 + (u-1.)*.15 if u < 2. else .19 + (u-2.)*.37 if u < 3. else .56 + (u-3.)*.44
            flutter(t.leaves, start, axis * length, across, length * rng.uniform(.134, .224),
                    pigment, min(1., anchor + .263), anchor=anchor,
                    outline=j % 3 == 0 or j == count-1)




def tamarack():
    t = Tree(TAMARACK)
    stem = t.bole([(0., 0., 0., .276), (0., 0., .21, .23), (.02, .014, .61, .177),
                   (.04, -.016, 1.25, .146), (.08, -.04, 1.89, .132),
                   (.03, -.081, 2.55, .116), (-.076, -.07, 3.17, .101),
                   (-.063, -.029, 3.83, .090), (-.04, .023, 4.49, .068),
                   (-.01, .08, 5.12, .048), (-.11, .11, 5.78, .035),
                   (-.19, .08, 6.21, .018)])
    for j in range(6):
        d = radial(j * 2.39996)
        p = along(stem, 10.2 + .124 * j)
        q = p + d * (.23 - .021 * j) + Z * .16
        spur(t.winter, p, q - Z * .112, q + d * .068 + Z * .19,
             .021 - .0019 * j, t.bark[1], True)
    t.laterals = []
    for j in range(28):
        age = j / 27.
        d = radial(j * 2.39996 + t.hand.uniform(-.24, .24))
        side = Z.cross(d)
        i = 3.02 + age * 7.23
        start = along(stem, i)
        length = (1.64 - age * 1.33) * t.hand.uniform(.77, 1.05)
        elbow = start + d * length * .58 + Z * (age * .13 - .096)
        tip = start + d * length + Z * (.24 + age * .058)
        twig = t.limb(stem, i, .062 - .039 * age, elbow, tip, sides=4)
        t.laterals.append((twig, d, side, age))
        for s in (-1., 1.):
            foot = along(twig, t.hand.uniform(.86, 1.24))
            end = foot + side * s * length * .32 + d * length * .23 + Z * .21
            kink = foot.lerp(end, .57) - Z * .065
            spur(t.winter, foot, kink, end, .024, t.bark[-1], j % 2 == 0)
            if age > .61 and s == 1.:
                icing(t.snow, start + Z * .034, elbow + Z * .026, .038, .056, j % 2 == 0)
            for joint in (foot.lerp(kink, .86), kink.lerp(end, .41)):
                rise = (.92 - age * .35) * t.cold.uniform(.157, .288)
                fork = joint + d * length * .16 + Z * rise
                spur(t.winter, joint, fork - Z * .083, fork + side * s * .038, .0173, t.bark[1])
            if s == 1. and j % 3 != 0:
                powder(t.snow, elbow + Z * .07, V((.089, .108, .066)))
                icing(t.snow, foot + Z * .016, kink + Z * .018, .052, .054, False)
            if j % 3 == 1:
                kernel(t.wood, foot + Z * .056, V((.053, .055, .078)), BUD, (d + Z * 2.).normalized())
    return t


# Short shoots bear an upturned fan of fine, soft needles. Each fan
# has its own shaded underside, serrated rim and tips catching the sky.
def rosette(t, stem, axis, side, size, tone, count):
    rng = t.hand
    up = axis.cross(side).normalized()
    b = t.leaves.patch(True)
    root = b.point(stem, -axis + Z * .371, ramp(t.greens, tone - .343))
    crown = b.point(stem + axis * size * .827, axis + Z * .467, ramp(t.greens, tone + .121), .429)
    rim = []
    for j in range(2*count):
        a = (j + rng.uniform(-.291, .291)) * tau / (2*count)
        s = cos(a)
        v = sin(a)
        out = side * s + up * v
        w = rng.uniform(.298, .479)
        if j%2 == 0:
            f = rng.uniform(.741, 1.152)
            flex = .935
            ink = tone + .101 + v * .117
        else:
            f = rng.uniform(.431, .697)
            flex = .379
            ink = tone - .032 + v * .139
        p = stem + size * (f * axis + w * side * s + w * up * .624 * v)
        p.z += size * (.082 + .088 * f)
        rim.append(b.point(p, out + Z * .436 + axis * (f - .542), ramp(t.greens, ink), flex))
    b.hem(rim, root, True)
    b.hem(rim, crown)


def needles(t):
    from northstar_boughs import flutter
    rng = t.hand
    cones = [dye(v) for v in (0x612c36, 0x964033, 0xc66b40, 0xf4ba75)]
    for index, (path, d, side, f) in enumerate(t.laterals):
        if index % 3 == 0:
            axis = (Z + d * .36 + side * .389).normalized()
            center = along(path, 1.57)
            kernel(t.wood, center + axis * .144, V((.114,.114,.153)), cones[:3], axis, 7)
            kernel(t.wood, center + axis * .256, V((.089,.092,.128)), cones[1:], axis, 6)
        for j, (s, u) in enumerate(((-.446,.367), (.814,.763), (-.881,1.047), (.513,1.392), (-.133,1.829))):
            p = along(path, u)
            axis = (d + side * s + Z * (.16 + j*.067 + .761*f)).normalized()
            run = (.852 - f*.442) * rng.uniform(.77, 1.035) * (1. - .019*j)
            tone = .31 + .225*f + .067*j + rng.uniform(-.089, .067)
            rosette(t, p, axis, Z.cross(axis).normalized(), run, tone, 5 if j in (1,2,4) else 4)
    for j in range(8):
        d = radial(2.39996*j)
        axis = (d * .796 + Z * (1.47 + .176*j)).normalized()
        rosette(t, V((-.141,.099,5.789 + j*.048)), axis, Z.cross(axis).normalized(),
                .476, .627 + .023*j, 5)
    limit = (7860 - t.wood.count() - t.leaves.count()) // 6
    for i in range(32):
        for path, d, side, f in t.laterals:
            if limit <= 0:
                return
            u = ((i * 13) % 19 + rng.uniform(.25, .92)) / 19 * 1.86 + .13
            p = along(path, u)
            cross = side if i % 2 else -side
            run = (.819 - .321 * f) * rng.uniform(.714, 1.032)
            yaw = .24 + .81 * sin(u * 1.54)
            axis = (d * rng.uniform(.31, .82) + cross * yaw + Z * rng.uniform(.04, .89)).normalized()
            light = clamp(.336 + .247 * f + .163 * u + rng.uniform(-.09, .14), .1, .88)
            paint = tuple(ramp(t.greens, light + k) for k in (-.22, .021, .146, .169))
            flutter(t.leaves, p, axis * run, Z.cross(axis).normalized(), run * .126, paint, .86)
            limit -= 1
