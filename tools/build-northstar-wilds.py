"""Native route plants. Run in Blender 4.5 from the repository root.

blender -b --factory-startup --python tools/build-northstar-wilds.py

Each editable mesh has its planting point on Z=0. The game places the actual
exports on level ground. The linked specimens in the studio are for lighting
and silhouette review only.
"""
from math import cos, pi, sin, tau
from pathlib import Path
import random
import sys

import bpy
from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from northstar_art import (
    MODELS, Botanical, Work, aim, bead, begin, blade, export, light, paint, preview, ramp,
    ray, stalk,
)

scene, source, studio = begin("Trail plants")
rng = random.Random(508)
uniform = rng.uniform
up = Vector((0, 0, 1))
zero = Vector((0, 0, 0))

sage = ramp("Prairie sage", "244836 447343 77A447 A9BF50 D7CD67")
fir = ramp("Jack pine shade", "163E38 256350 438657 72AB57 ABC859")
blue = ramp("Blue flag", "34245E 393D9A 5468D6 9392FA BFC9FF")
lemon = ramp("Sundown", "863822 D76A14 F5A522 FFD746 FFEB84")
scarlet = ramp("Vermilion", "712346 AE2641 E44040 FF6933 FFAB4A")
lilac = ramp("Blue hills", "34205B 5D35A1 8056C2 B189F7 D6BDFF")
snow = ramp("First frost", "627E99 A5BCCF D5E6F1 FFFFF4")
cream = ramp("Linen", "DEAE67 F1D78E F6EBC7 FFFEF4")
straw = ramp("Silk", "553929 845334 AB783F CE9745 F3CE77")
paint("Eye", "472130")
paint("Honey", "95512A")


def rosette(b, root, count, size, colors, phase=0):
    for j in range(count):
        a = phase + j * 2.39996
        d = ray(a)
        curl = j / count
        length = size * uniform(.77, 1.07)
        reach = d * length * (.97 - curl * .46)
        leaf = colors[1:4] if j % 3 else colors[:3]
        blade(b, root, reach + up * length * (.17 + .81 * curl),
              ray(a + pi/2) * length * (.24 - .08 * curl), up * length * .27, leaf)


def sunflower():
    b = Botanical("Coneflower")
    rosette(b, zero, 8, .43, sage)
    for i, (a, z, radius) in enumerate([(-.5,.83,.22), (2.84,.59,.15)]):
        d = ray(a)
        n = (up + d * .43).normalized()
        o = d * .19 + up * z
        mid = d * .039 + up * (z * .57)
        stalk(b, [zero, mid, o], [.024,.017,.012], sage[1])
        blade(b, mid, .21 * ray(a + 1) + up * .16, .066 * ray(a + 2.57), up * .055, sage[1:4])
        bead(b, o - n * radius * .23, n * radius * .7, radius * .35, [sage[0], "Eye"], 9)
        bead(b, o + n * radius * .17, n * radius * .37, radius * .305, ["Eye", "Honey"], 9)
        right = ray(a + pi/2)
        side = n.cross(right)
        for j in range(11):
            t = j * tau / 11 + i
            r = (right * cos(t) + side * sin(t))
            tip = o + radius * (r * uniform(.89, 1.09) - n * uniform(.27, .48))
            socket = o + n * radius * .08 + r * radius * .12
            blade(b, socket, tip - socket, n.cross(r) * radius * .206,
                  n * radius * .154, lemon[1:4] if j % 3 else lemon[2:], True)
            if i == 0:
                bead(b, o + (r * .31 + n * .085) * radius, n * .037, .012, lemon[2:4], 4)
    b.finish()


def columbine():
    b = Botanical("Columbine")
    for j in range(4):
        a = j * 2.40
        start = ray(a) * .19 + up * uniform(.16, .26)
        stalk(b, [zero, start], [.012, .008], fir[1], 4)
        for n in [-1, 0, 1]:
            angle = a + .93 * n
            blade(b, start, ray(angle) * .17 + up * (.11 - abs(n)*.07),
                  ray(angle+pi/2)*.084, up*.043, fir[1:4], True)
    mid = up * .55 + ray(1) * .07
    stalk(b, [zero, mid], [.023, .016], scarlet[0])
    for a, z, s in [(-.3,.78,1.), (3.44,.56,.78), (1.68,.69,.56)]:
        d = ray(a)
        center = up * z + d * .229
        high = center + up * .22 * s
        path = []
        for j in range(9):
            t = j / 8
            v = 1 - t
            path.append(mid*v**3 + (high - d*.223)*(3*t*v*v)
                        + (high + d*.045)*(3*t*t*v) + center*t**3)
        stalk(b, path, [.014 - .00063*j for j in range(9)], scarlet[1])
        bead(b, center - up*.07*s, up * .14*s, .084*s, scarlet[1:3])
        for j in range(5):
            t = a + j*tau/5
            r = ray(t)
            side = ray(t + pi/2)
            bulb = center + .053*s*r
            bead(b, bulb, (r*.053 + up*.146)*s, .034*s, scarlet[2:4], 4)
            blade(b, center, (r*.169 - up*.143)*s, side*.067*s,
                  r*.034*s, scarlet[1:4])
            bead(b, bulb-up*.122*s, up*.139*s, .043*s, [lemon[3],scarlet[3]], 5)
            stamen = center + (r*.032 - up*uniform(.18,.236))*s
            stalk(b, [center, stamen], [.006*s,.005*s], cream[1], 3)
            bead(b, stamen, up*.034*s, .015*s, lemon[2:4], 4)
    b.finish()


def iris():
    b = Botanical("Iris")
    n = ray(.37)
    for j in range(10):
        sign = 1 if j % 2 else -1
        d = ray(.37 + .25 * sin(j)) * sign
        length = .73 - .039 * j
        blade(b, n * .015 * j * sign, up * length + d * .031 * j,
              n * .042, d * -.071, fir[1:4] if j % 3 else sage[1:4])
    for side, z, s in [(1,.77,1), (-1,.58,.78)]:
        o = up * z + n * .204 * side
        stalk(b, [zero, o * .59 - n * .068 * side, o], [.021,.019,.015], fir[2])
        bead(b, o - up*.105, up*.12, .037, fir[1:3])
        for j in range(3):
            a = .26 + j*tau/3
            d = ray(a)
            right = ray(a + pi/2)
            blade(b, o, (d * .219 - up * .14) * s, right * .11 * s,
                  up * .12 * s, blue[1:4], True)
            blade(b, o + up * .008, (d * .15 + up * .056) * s, right * .031 * s,
                  up * .046 * s, lemon[2:5])
            d = ray(a + 1.05)
            blade(b, o, (d * .067 + up * .199) * s, ray(a + 2.62) * .078 * s,
                  d * .067 * s, blue[2:], True)
            blade(b, o, (d * .144 + up * .073) * s, ray(a + 2.62) * .056 * s,
                  up * .048 * s, blue[1:4])
    b.finish()


def trillium():
    b = Botanical("Trillium")
    for a, s in [(.27, 1), (3.48, .69)]:
        o = ray(a) * .155
        p = o + up * s * .29
        bud = o + up * s * .48
        stalk(b, [o,p,bud], [.022,.018,.013], fir[1])
        for j in range(3):
            t = a + j * tau/3
            d, right = ray(t), ray(t + pi/2)
            blade(b, p, (d * .34 - up * .12) * s, right * .177 * s, up * .146 * s, fir[1:4], True)
            blade(b, bud - up * .022, d * .174 * s, right * .037 * s, up * .013 * s, sage[1:4])
            t += pi/3
            blade(b, bud, (ray(t) * .198 + up * .101) * s,
                  ray(t + pi/2) * .119 * s, up * .021 * s, cream[1:], True)
        bead(b, bud, up * .079 * s, .044 * s, lemon[2:4], 7)
    b.finish()


def lupine():
    b = Botanical("Lupine")
    for a in range(4):
        o = ray(a * 1.75) * .204 + up * uniform(.112, .255)
        stalk(b, [zero,o], [.011,.006], fir[1], 4)
        for j in range(7):
            d = a + j*tau/7
            blade(b, o, ray(d) * .181 + up * .052, ray(d + pi/2) * .044,
                  up * .02, fir[1:4])
    for direction, h in [(.14,1.05), (3.8,.73), (2.5,.64)]:
        d = ray(direction)
        origin = d * .113 + up * .376 * h
        top = d * .167 + up * h
        stalk(b, [zero, origin, top], [.022, .015, .008], sage[1])
        for j in range(18 if h>1 else 13):
            t = j / (18 if h>1 else 13)
            a = 2.40 * j + direction
            base = origin.lerp(top, t)
            length = (.143 - .094 * (t**1.7)) * (.74 + .26*h)
            v = ray(a)
            hue = lilac[2:4] if t < .57 else lilac[3:]
            bead(b, base, (v*.68 + up*.73)*length, length*.324, hue, 5)
            bead(b, base, (v + up*.235)*length, length*.277,
                 lilac[0:2] if t < .5 else lilac[1:3], 4)
    b.finish()


def fronds():
    b = Botanical("Fiddlehead")
    for j in range(6):
        a = 2.4 * j
        d = ray(a)
        cross = ray(a + pi/2)
        h = .29 + j * .049
        length = .50 - j * .038

        def path(t):
            return d * length * t**1.43 + up * h * (1 - (1 - 1.36*t)**2)

        stalk(b, [path(t) for t in (0, .32, .57, .76, 1)], [.015,.014,.013,.01,.004], sage[3], 4)
        for k in range(5):
            t = .27 + k * .154
            width = .118 - .069 * k / 4
            for sign in (-1,1):
                blade(b, path(t+.02*sign), (d*.68 + cross*sign - up*.34) * width,
                      d * .049, up * .021, fir[1:4] if k < 2 else sage[1:4])
    for j in range(2):
        a = ray(1.6 + j)
        p = a*.107 + up*(.68-j*.09)
        path = [zero, p*.47 + a*.04, p*.75 + a*.05]
        for k in range(9):
            angle = k*.70
            path.append(p + (a*cos(angle) + up*sin(angle)) * (.097 - .0067*k))
        stalk(b, path, [.022] * len(path), sage[3], 5)
    b.finish()


def berries(frozen):
    b = Botanical("Frostfruit" if frozen else "Bunchberry")
    for j in range(3):
        a = 2.4*j + .46
        d = ray(a)
        p = d*.139 + up*(.31 + .114*j)
        stalk(b, [zero, p*.51 - d*.063, p], [.025, .018, .014], straw[1])
        for k in range(6):
            t = a + k*tau/6
            leaf = p - up*(.063 + k*.019)
            if frozen:
                if k%2:
                    continue
                q = leaf + ray(t)*.136 + up*.15
                stalk(b, [leaf,q], [.013,.005], straw[1], 4)
                bead(b, q-up*.014, up*.058, .024, straw[2:4], 4)
                continue
            blade(b, leaf, ray(t)*.243 - up*.108, ray(t+pi/2)*.104, up*.089, fir[:3], True)
        for k in range(7):
            q = p if k==0 else p+ray(a+k*tau/6)*.073-up*.044
            bead(b, q, up*.108, .059, scarlet[1:3])
            if frozen and k in (0, 1, 2, 3):
                bead(b, q + up*.068, up*.067, .058, snow[1:3])
            else:
                bead(b, q + up*.091, up*.016, .022, ["Eye", "Honey"], 5)
    if frozen:
        for j in range(5):
            p = ray(j*tau/5) * .136
            bead(b, p - up*.064, up*.204, .213, snow[1:3], 8)
    b.finish()


def oats():
    b = Botanical("Switchgrass")
    for j in range(6):
        d = ray(j*2.4)
        p = d * uniform(.11, .27) + up * uniform(.57, .93)
        stalk(b, [zero, p*.54 - d*.057, p], [.012,.008,.004], straw[2], 4)
        for k in range(9):
            a = j * 2.4 + k * 2.52
            base = p * (.68 + k * .036) - d * (.027 - .003*k)
            tip = base + up*.092 + ray(a)*(.112 - k*.009)
            stalk(b, [base, tip], [.005, .003], straw[3], 3)
            bead(b, tip, up*.101 + ray(a)*.027, .021 - .001*k,
                 straw[2:4] if k < 5 else straw[3:], 4)
        blade(b, zero, d*.41 + up*.16, ray(j*2.4+pi/2)*.046, up*.197, straw[1:4])
    b.finish()


def seedheads(name):
    """The sparse upper canopy in encounter grass. Keep stems independent."""
    b = Botanical(name)
    for j, (a, h, reach) in enumerate(((.15, .88, .125), (2.26, .76, .139),
                                      (4.69, .824, .092))):
        d, side = ray(a), ray(a+pi/2)
        p = d * reach + up * h
        joint = d * (reach*.32) + up * (h*.60)
        stalk(b, [d*.014, joint, p], [.009, .007, .005], sage[2], 3)
        blade(b, joint, up*.235 + side*.118, d*.024, up*.071, sage[2:])
        axis = up + d * (.37 if j == 1 else .185)
        if name == "Sedge":
            for k in (-1, 1):
                base = p - axis*(.075 if k == 1 else .048)
                tip = side*(.037*k) + axis*.105
                bead(b, base, tip, .024, (straw[1], straw[3]), 5)
                blade(b, base, tip*1.52, d*.011, up*.018, sage[2:])
            bead(b, p, axis*.084, .014, straw[3:], 4)
        elif name == "Bluestem":
            # Fine three-branched seed spikes open like the ribs of a fan.
            for k in (-1, 0, 1):
                tip = side*(.045*k) + axis*(.139-.033*abs(k))
                bead(b, p, tip, .013, (straw[2], cream[0]), 4)
                bead(b, p+tip*.69, tip*.57, .009, cream[0:2], 3)
        else:
            for k in range(6):
                base = p + axis*(.022*k-.046)
                lean = ray(k*2.40+a)*(.048-.0063*k)
                bead(b, base, axis*.094+lean, .018, (sage[4], cream[2]), 4)
    b.finish()


def plinth():
    # Linked models project through a softly uneven, densely grassed berm.
    # A different planting density and camera size are controlled in Rust.
    mat = ramp("Grassland", "223E30 365A32 4B753B 81A145 9BB14C C4C45C")
    rock = ramp("Coarse gravel", "585247 7E6D58 98836A AF9F83 C6B591 D7C89F")
    ground = Work("Bank | studio")
    ground.box(0, .7, -.219, 24, 15, .29, mat[1])
    for j in range(1700):
        x, y = uniform(-6,6), uniform(-2.75,5.6)
        z = -.039 + sin(y*1.3+x*.81)*.024
        size = uniform(.073,.53)
        gravel = y + .42 * cos(x*1.3) < -1.3 + uniform(-.24,.26)
        palette = rock if gravel else mat
        k = rng.randrange(1,4) if gravel else rng.randrange(0,2)
        bead(ground, Vector((x, y, z-.112)), up*uniform(.092,.181), size, palette[k:k+2], 7)
        if gravel:
            continue
        for i in range(5):
            a = uniform(0,tau)
            h = uniform(.065, .243)
            blade(ground, Vector((x,y,z)), ray(a)*.129 + up*h, ray(a+pi/2)*.037,
                  up*h*.27, mat[k+1:k+4])
    obj = ground.finish()
    source.objects.unlink(obj)
    studio.objects.link(obj)


def place(name, x, y, rotate=0., size=1.):
    item = source.objects[name].copy()
    item.location = (x, y, .012)
    item.rotation_euler.z = rotate
    item.scale = (size, size, size)
    studio.objects.link(item)


def compose():
    source.hide_render = True
    source.hide_viewport = True
    plinth()
    for row in [
        ("Coneflower", -.42, -.52, -.38, 1.23),
        ("Coneflower", -.92, -.28, 1.33, .83),
        ("Trillium", -1.45, -.79, -.1, .95),
        ("Trillium", -1.95, -.53, 2., .8),
        ("Columbine", 1.12, -.16, .73, 1.25),
        ("Columbine", 1.66, -.27, 2.14, .86),
        ("Bunchberry", .47, -.72, -.34, .83),
        ("Fiddlehead", -2.49, -.32, -.4, 1.24),
        ("Fiddlehead", 2.43, -.37, .75, .81),
        ("Lupine", -1.7, .63, 1.41, 1.22),
        ("Lupine", -2.17, 1.04, -.84, 1.45),
        ("Lupine", -2.33, .35, .67, .89),
        ("Iris", 2.19, .82, -.63, 1.35),
        ("Iris", 2.67, .42, .87, .93),
        ("Iris", 1.8, 1.08, .84, .95),
        ("Switchgrass", .11, .8, 0., 1.55),
        ("Switchgrass", -.35, 1.01, 2., 1.27),
        ("Switchgrass", -.84, .76, .7, .94),
        ("Bluestem", -2.78, -.27, 2.35, .94),
        ("Sedge", 2.06, -.43, .95, .77),
        ("Bluejoint", .73, -.17, 3.57, .85),
        ("Fiddlehead", .5, .27, -.93, 1.04),
    ]:
        place(*row)
    for i in range(60):
        x, y = uniform(-5., 5.), uniform(1.7,5.1)
        name = "Fiddlehead" if i%4 else "Switchgrass"
        place(name, x, y, uniform(0, tau), uniform(1, 2.5))
    data = bpy.data.cameras.new("June")
    cam = bpy.data.objects.new("June", data)
    studio.objects.link(cam)
    scene.camera = cam
    cam.location = (1.44, -8.6, 4.9)
    aim(cam, (0, .04, .56))
    data.lens = 57
    data.dof.use_dof = True
    data.dof.focus_distance = (cam.location - Vector((0, -.25, .46))).length
    data.dof.aperture_fstop = .74
    scene.world = bpy.data.worlds.new("Cool sky")
    scene.world.color = (.19,.27,.39)
    light("High meadow", (-3.5, -3.25, 6.2), (0,0,0), (1,.88,.66), 460, 4.)
    light("Late sun", (2.4, 3.3, 4.2), (0,0,.45), (1,.79,.48), 740, 2.)
    light("Sky", (3.3, -4.1, 2.44), (0,0,.4), (.48,.66,1), 225, 4.2)
    preview("trail-plants", 1392, 765, 16)


sunflower()
columbine()
iris()
trillium()
lupine()
fronds()
berries(False)
berries(True)
oats()
for name in ("Sedge", "Bluestem", "Bluejoint"):
    seedheads(name)
export(MODELS / "northstar_woodlands" / "trail-plants.glb")
compose()
