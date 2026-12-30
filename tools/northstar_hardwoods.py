"""Hand-drawn leaders, scaffold branches and crown tiers for Minnesota."""
from math import atan2, cos, sin, tau

from northstar_arbor import (Tree, ASPEN, BIRCH, CRAB, ELM, MAPLE, OAK, TAMARACK,
                             WILLOW, along)
from northstar_woodcut import V, Z, radial
from northstar_wetwoods import tamarack, willow


def spread(tree, branch, width, depth, height, bias=0., hand=1., heading=None):
    """A main shoulder, a passing side shoot and a lifted terminal tuft."""
    end = branch[-1]
    a = atan2(end.y, end.x) if heading is None else heading
    x = radial(a)
    y = Z.cross(x) * hand
    size = V((width, depth, height))
    run = tree.hand.uniform(.54, .88)
    center = end + Z * height * .34 + x * width * .06
    # Give each scaffold its own silhouette. The bur oak carries low
    # horizontal shelves, the elm curls over a high arch and the maple
    # sends its upper shoots straight into the light.
    if tree.stock == OAK:
        size.z *= .887 + .103 * sin(3.43 * a)
        size.y *= 1.065
        center += y * (.11 * depth) - Z * (.068 * height)
    elif tree.stock == MAPLE:
        size.z *= 1.075
        center += x * (.13 * width)
    elif tree.stock == ELM:
        center -= Z * height * .22
        size.z *= .903
    tree.cluster(branch, center, size, a, grade=bias)
    passing = end - x * (.28 * width) + y * depth * .90 + Z * (height * tree.hand.uniform(-.44, .36))
    tip = end - y * depth * .61 + x * width * tree.hand.uniform(-.35, .53) + Z * height * run
    left, right = size * .68, size * .72
    if tree.stock == OAK:
        passing += y * (.13 * depth) + Z * (.18 * height)
        tip -= Z * (.17 * height) + x * (.27 * width)
        right.x *= 1.18
        left.z *= .86
    elif tree.stock == MAPLE:
        passing += x * (.31 * width) - Z * (.24 * height)
        tip += Z * (.36 * height)
        right.z *= 1.14
        right.y *= .85
    elif tree.stock == ELM:
        passing += x * (.44 * width) - Z * (.47 * height)
        left.z *= 1.34
        tip -= x * (.38 * width)
    tree.cluster(branch, passing, left, a + hand * .79, False,
                 len(branch) - 1.43, bias - .054)
    tree.cluster(branch, tip, right, a - hand * .68, False, grade=bias + .07)


def birch():
    t = Tree(BIRCH)
    # The tall paper leader bows west. A second white stem reaches over
    # the lower clearing, leaving light between the two trunks.
    stem = t.bole([(0, 0, 0, .26), (0, 0, .19, .207), (.025, .01, .6, .164),
                   (.08, -.015, 1.22, .143), (.07, .013, 1.92, .127),
                   (-.03, .06, 2.63, .102), (-.18, .15, 3.35, .083),
                   (-.19, .13, 4.02, .068), (-.28, .11, 4.69, .044),
                   (-.32, .032, 5.38, .023)])
    east = t.limb(stem, 2.48, .127, (.25, -.04, 1.28), (.38, -.09, 1.87),
                  (.64, -.23, 2.46), (.66, -.25, 3.19), (.79, -.28, 3.87),
                  (.91, -.25, 4.51), sides=7)
    w = t.limb(stem, 4.3, .081, (-.24, -.08, 2.41), (-.64, -.15, 2.80),
               (-.84, -.14, 3.34))
    spread(t, w, .48, .55, .48, -.12)
    back = t.limb(stem, 4.85, .076, (-.15, .42, 2.96), (-.18, .82, 3.17),
                  (-.18, 1.02, 3.72))
    spread(t, back, .49, .62, .54, -.08, -1)
    right = t.limb(east, 2.45, .065, (.86, -.09, 2.65), (1.17, .08, 3.08))
    spread(t, right, .39, .46, .49, -.135)
    spread(t, t.limb(east, 3.9, .047, (.87, -.65, 3.52), (.91, -.77, 3.87)),
           .45, .52, .49, .01, -1.)
    spread(t, east, .50, .59, .65, .03)
    spread(t, t.limb(stem, 5.37, .073, (-.22, -.38, 3.23), (-.37, -.72, 3.52),
                     (-.24, -.94, 4.04)), .52, .61, .59, -.034)
    spread(t, t.limb(stem, 5.91, .076, (-.48, .22, 3.74), (-.74, .32, 4.03),
                     (-1.05, .34, 4.51)), .49, .60, .64, .02, -1.)
    spread(t, t.limb(stem, 6.27, .065, (.17, .42, 3.98), (.43, .77, 4.31),
                     (.39, .80, 4.84)), .51, .59, .63, .006)
    spread(t, t.limb(stem, 7.04, .053, (-.38, -.07, 4.43), (-.72, -.36, 4.93)),
           .51, .57, .64, .03)
    spread(t, t.limb(stem, 7.31, .052, (.06, -.09, 4.64), (.27, -.13, 5.33)),
           .46, .53, .59, .06, -1.)
    spread(t, stem, .55, .62, .78, .05)
    return t


def maple():
    t = Tree(MAPLE)
    stem = t.bole([(0, 0, 0, .294), (0, 0, .17, .24), (-.037, .007, .41, .201),
                   (-.071, .004, .95, .182), (-.036, .034, 1.49, .162),
                   (.041, -.07, 2.02, .138), (.10, -.04, 2.68, .109),
                   (.22, .04, 3.18, .084), (.13, .16, 3.69, .057),
                   (-.14, .34, 4.64, .037)])
    west = t.limb(stem, 3.81, .132, (-.36, .11, 1.75), (-.71, .13, 2.16),
                  (-1.15, .10, 2.36), (-1.39, .12, 2.52), sides=6)
    spread(t, west, .64, .77, .59, -.12)
    spread(t, t.limb(west, 1.8, .079, (-.82, -.21, 2.53), (-1.12, -.58, 3.02)),
           .64, .75, .59, -.085, -1.)
    ne = t.limb(stem, 4.29, .123, (.36, .36, 1.99), (.62, .81, 2.32),
                (.72, 1.09, 2.51), sides=6)
    spread(t, ne, .63, .77, .56, -.10)
    spread(t, t.limb(ne, 1.76, .07, (.52, .89, 2.83), (.32, 1.16, 3.36)),
           .67, .77, .63, -.013)
    se = t.limb(stem, 4.62, .113, (.31, -.30, 2.17), (.74, -.62, 2.30),
                (.94, -.96, 2.96), sides=6)
    spread(t, se, .66, .77, .59, -.063, -1.)
    spread(t, t.limb(se, 1.44, .075, (.88, -.45, 2.83), (1.29, -.18, 3.46)),
           .63, .74, .63, .01)
    spread(t, t.limb(stem, 4.96, .082, (-.20, -.39, 2.44), (-.43, -.96, 2.70),
                     (-.37, -1.35, 3.34)), .57, .73, .58, -.02)
    spread(t, t.limb(stem, 5.81, .110, (-.36, .37, 2.82), (-.65, .74, 2.96),
                     (-.86, .94, 3.44)), .66, .76, .66, .01)
    spread(t, t.limb(stem, 6.12, .07, (.72, .18, 3.19), (1.05, .40, 3.62)),
           .66, .78, .59, .012, -1.)
    spread(t, t.limb(stem, 6.48, .089, (-.19, -.16, 3.33), (-.51, -.50, 4.02)),
           .69, .76, .66, .04, -1.)
    spread(t, t.limb(stem, 6.98, .079, (.45, -.25, 3.57), (.71, -.79, 3.76)),
           .67, .72, .68, .046)
    spread(t, t.limb(stem, 7.19, .057, (-.28, .30, 3.76), (-.69, .72, 4.24)),
           .65, .74, .64, .048, -1.)
    spread(t, stem, .61, .72, .73, .053, -1.)
    return t


def oak():
    t = Tree(OAK)
    stem = t.bole([(0, 0, 0, .316), (0, 0, .16, .31), (.048, 0, .46, .292),
                   (.087, -.02, .89, .256), (.031, .03, 1.33, .278),
                   (-.11, .10, 1.78, .215), (-.16, .29, 2.22, .175),
                   (.14, .30, 2.70, .128), (.02, .36, 3.14, .101),
                   (-.03, .21, 3.48, .073), (-.51, .13, 3.97, .046)])
    west = t.limb(stem, 4.43, .178, (-.48, .01, 1.87), (-.89, .06, 1.88),
                  (-1.37, -.04, 1.97), (-1.68, -.05, 2.29), sides=7)
    spread(t, west, .63, .83, .51, -.135)
    spread(t, t.limb(west, 1.97, .098, (-1.01, -.32, 2.19), (-1.35, -.64, 2.21),
                     (-1.25, -.99, 2.72)), .62, .76, .57, -.066, -1.)
    north = t.limb(stem, 4.84, .146, (-.36, .61, 1.98), (-.67, 1.07, 2.14),
                   (-.61, 1.32, 2.71), sides=6)
    spread(t, north, .72, .87, .53, -.064)
    spread(t, t.limb(north, 1.10, .097, (-.65, .77, 2.51), (-1.03, .85, 2.81),
                     (-1.25, .78, 3.24)), .67, .82, .53, -.023)
    east = t.limb(stem, 4.03, .184, (.47, -.15, 1.78), (.87, -.18, 1.97),
                  (1.12, -.06, 2.42), (1.57, -.22, 2.61), sides=7)
    spread(t, east, .68, .76, .43, -.102)
    spread(t, t.limb(east, 1.83, .103, (1.05, -.55, 2.23), (1.03, -1.11, 2.34)),
           .62, .83, .49, -.087, -1.)
    spread(t, t.limb(east, 2.68, .095, (1.12, .19, 2.60), (1.26, .33, 3.18)),
           .73, .79, .53, -.026)
    spread(t, t.limb(stem, 5.69, .121, (-.33, -.29, 2.43), (-.41, -.93, 2.63),
                     (-.14, -1.39, 3.05)), .64, .83, .65, -.07)
    spread(t, t.limb(stem, 6.03, .118, (.32, .71, 2.49), (.84, 1.07, 2.68),
                     (.86, 1.29, 3.16)), .68, .79, .58, .01)
    spread(t, t.limb(stem, 6.63, .099, (.24, -.31, 2.85), (.58, -.59, 3.31),
                     (.79, -.61, 3.24)), .76, .85, .66, .025, -1.)
    spread(t, t.limb(stem, 7.16, .104, (-.38, .14, 2.99), (-.55, -.22, 3.38),
                     (-1.03, -.39, 3.72)), .72, .78, .59, .042)
    spread(t, t.limb(stem, 8.14, .084, (.42, .55, 3.51), (.65, .53, 3.66)),
           .77, .89, .61, .014, -1.)
    spread(t, stem, .83, .88, .63, .035, -1.)
    return t




def aspen():
    t = Tree(ASPEN)
    stem = t.bole([(0, 0, 0, .261), (0, 0, .18, .214), (-.012, .037, .43, .172),
                   (-.03, .07, .93, .15), (-.089, .11, 1.52, .132),
                   (-.08, .08, 2.18, .105), (-.04, .03, 2.76, .081),
                   (.07, -.017, 3.41, .063), (.08, -.1, 4.03, .041),
                   (.23, -.04, 4.71, .028)])
    # An upright oval with a break on the lee side of the pale shaft.
    for i, (at, mid, leader, dims) in enumerate((
        (4.22, (-.44, -.06, 1.97), (-.58, -.37, 2.57), (.41, .54, .51)),
        (4.81, (.24, .12, 2.41), (.62, .40, 2.70), (.43, .59, .51)),
        (4.71, (.08, -.48, 2.36), (.34, -.76, 2.99), (.47, .56, .54)),
        (5.18, (-.23, .49, 2.56), (-.56, .75, 3.10), (.45, .62, .61)),
        (5.40, (-.56, .18, 2.75), (-.93, -.06, 3.37), (.50, .52, .61)),
        (5.63, (.54, -.13, 2.95), (.93, -.25, 3.42), (.50, .52, .65)),
        (6.22, (.28, .52, 3.29), (.38, .73, 3.81), (.57, .63, .63)),
        (6.40, (-.25, -.46, 3.45), (-.42, -.68, 3.95), (.51, .64, .55)),
        (6.95, (-.26, .16, 3.98), (-.62, .31, 4.37), (.53, .61, .67)),
        (7.20, (.41, -.21, 3.92), (.52, -.36, 4.42), (.53, .56, .52)),
    )):
        b = t.limb(stem, at, .067 - .0031 * i, mid, leader)
        spread(t, b, *dims, -.103 + i * .017, (-1.) ** i)
    spread(t, stem, .53, .58, .63, .061)
    return t


def elm():
    t = Tree(ELM)
    stem = t.bole([(0, 0, 0, .305), (0, 0, .15, .251), (-.019, .04, .48, .193),
                   (-.01, .04, 1.06, .167), (.033, .07, 1.78, .171),
                   (.08, .025, 2.29, .156), (.21, -.04, 2.85, .118),
                   (.23, -.13, 3.51, .078), (.03, -.15, 4.12, .061),
                   (-.27, -.07, 4.67, .043)])
    # Tall central vase. The weight of the free tip turns back down.
    for i, (at, a, w, height) in enumerate(((4.12, -.19, 1.67, 4.17),
          (4.7, 2.89, 1.59, 3.97), (4.14, -1.35, 1.34, 3.86),
          (4.42, 1.37, 1.51, 4.06), (5.11, -2.34, 1.62, 4.39),
          (5.32, .66, 1.34, 4.28), (5.95, 2.2, 1.12, 4.49))):
        d, side = radial(a), radial(a + tau / 4)
        b = t.limb(stem, at, .117 - i * .007,
                   d * .37 + Z * (height - 1.15),
                   d * w * .47 + Z * (height - .39),
                   d * w * .83 + side * .028 + Z * height,
                   d * w + Z * (height - .39))
        spread(t, b, .62, .79, .52, -.115 + .013 * i, (-1.) ** i)
        if i in (0, 1, 2, 3):
            v = t.limb(b, 1.70, .064, d * (w * .58) - side * .29 + Z * (height + .21),
                       d * (w * .64) - side * .54 + Z * (height + .49))
            spread(t, v, .65, .72, .58, .037, -1)
    spread(t, t.limb(stem, 6.71, .067, (.61, -.33, 4.22), (.66, -.43, 4.63)),
           .62, .71, .54, .03, -1)
    spread(t, stem, .81, .85, .53, .065)
    return t


def crabapple():
    t = Tree(CRAB)
    stem = t.bole([(0, 0, 0, .28), (0, 0, .18, .23), (.055, -.02, .43, .17),
                   (.083, -.057, .83, .149), (-.044, -.02, 1.17, .138),
                   (-.26, .004, 1.55, .115), (-.31, -.075, 2.16, .095),
                   (-.17, -.23, 2.56, .071), (-.26, -.14, 3.17, .049),
                   (-.51, -.08, 3.53, .026)])
    right = t.limb(stem, 3.40, .128, (.36, .13, 1.31), (.51, .15, 1.85),
                   (.88, .04, 2.21), (1.43, -.11, 2.31), sides=6)
    spread(t, right, .51, .70, .46, -.08, -1.)
    spread(t, t.limb(right, 1.81, .089, (.53, .50, 2.29), (.76, .85, 2.71)),
           .56, .68, .56, -.059)
    spread(t, t.limb(right, 2.23, .072, (.62, -.44, 2.20), (.63, -.98, 2.34)),
           .52, .65, .53, -.04)
    spread(t, t.limb(right, 2.51, .064, (.79, .02, 2.64), (.84, .07, 3.21)),
           .65, .68, .53, .042, -1.)
    west = t.limb(stem, 4.70, .095, (-.58, .14, 1.84), (-.75, .42, 2.02), (-1.23, .48, 2.14))
    spread(t, west, .54, .65, .55, -.11)
    spread(t, t.limb(west, 1.13, .066, (-.79, .01, 2.29), (-1.23, -.23, 2.57)),
           .49, .58, .46, -.055)
    spread(t, t.limb(stem, 5.15, .074, (-.13, .57, 2.21), (-.23, .99, 2.56)),
           .64, .76, .59, -.03, -1.)
    spread(t, t.limb(stem, 6.06, .081, (-.51, -.52, 2.39), (-.56, -.93, 2.89)),
           .59, .65, .51, -.012)
    spread(t, t.limb(stem, 6.61, .063, (.03, .22, 2.87), (.26, .49, 3.28)),
           .61, .70, .53, .03)
    spread(t, t.limb(stem, 6.74, .067, (.11, -.63, 3.04), (.34, -.71, 3.42)),
           .57, .64, .53, .024)
    spread(t, stem, .61, .67, .65, .04)
    return t


TREES = {
    "birch": birch, "maple": maple, "oak": oak, "aspen": aspen, "elm": elm,
    "crabapple": crabapple, "willow": willow, "tamarack": tamarack,
}
