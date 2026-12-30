"""Young hardwoods and tamaracks under the Minnesota canopy.

Run blender -b --factory-startup --python tools/build-northstar-saplings.py.
Each species has one root and three linked parts. The same twigs remain
visible after leaf drop and under the winter caps.
"""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

import bpy
from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from northstar_art import (
    MODELS, SOURCE, Botanical, bead, begin, blade, export, ramp, ray, stalk,
)


_, source, _ = begin("Minnesota saplings")
X, Y, Z = (Vector(v) for v in ((1, 0, 0), (0, 1, 0), (0, 0, 1)))
wood = ramp("Sapwood", "382033 51302A 70432B 9A6638 C48C56 E0B485 F3D6A6")
bud = ramp("Leaf scales", "602038 8C2E36 BF4837 E57535 F4B74E")
silver = ramp("Pearl bark", "382639 64383A 95564A BA947B CCC19F E4DBB7 F3ECCE")
snow = ramp("Frost", "6494AC A0BBCD BAD5E2 E6F8FF FFFFF7")
bark = ramp("Winter stems", "411C25 813537 B95239 C27D3B E5BA56")
spring = ramp("Bud husks", "463630 63572B 838A29 ABC040 D5D552")
leaf = {
    "Maple": ramp("Sugar", "14382D 185139 2B8033 69AD33 9DCC33 C4E650"),
    "Birch": ramp("Paper", "1A4538 226035 439039 76B22C A9D839 CDE85D"),
    "Oak": ramp("Bur", "153329 164731 226346 448539 88AA37 A9CF43"),
    "Aspen": ramp("Poplar", "124632 216742 489933 89C335 B9E453 E0F576"),
    "Elm": ramp("Elm", "0A3433 13533D 24784A 46A345 89C63D BBDF52"),
    "Crabapple": ramp("Apple", "273538 284D35 3E7035 6C9937 A6B930 D6CB4C"),
    "Willow": ramp("Willow", "12483B 267039 519934 7BB33C AEC841 D5E465"),
    "Tamarack": ramp("Larch", "0D3C37 0D6046 237F43 53A23C 87C740 B7E456"),
}

# Distance along the midrib and width of each lobe. The root and pointed
# tip close separately, leaving the folds on the tips free of long fans.
margins = {
    "Maple": (.55, [(.14,.43),(.19,.84),(.28,.53),(.50,1.),(.52,.62),(.63,.35),
                    (.75,.45),(.78,.23)]),
    "Oak": (.32, [(.10,.43),(.27,.68),(.32,.65),(.38,.47),(.47,.86),(.55,.88),
                  (.56,.56),(.68,.99),(.80,.84),(.88,.57),(.93,.51)]),
    "Birch": (.45, [(.12,.79),(.28,1.),(.33,.79),(.48,.87),(.53,.61),
                    (.69,.61),(.71,.42)]),
    "Aspen": (.53, [(.03,.39),(.16,.84),(.39,1.),(.59,.92),(.78,.57),(.84,.36)]),
    "Elm": (.38, [(.04,.50),(.23,.83),(.37,1.),(.39,.83),(.54,.99),
                   (.57,.78),(.72,.75),(.73,.53)]),
    "Crabapple": (.388, [(.19,.68),(.36,.97),(.59,.98),(.79,.68)]),
    "Willow": (.148, [(.19,.67),(.46,1.),(.69,.79)]),
}


class Shoot:
    def __init__(self, name, stem, tip, paths):
        self.name = name
        self.wood = Botanical(name + "Wood")
        self.leaves = Botanical(name + "Leaves")
        self.frost = Botanical(name + "Snow")
        self.stem = stem
        self.tip = tip
        self.paths = [[Vector(p) for p in path] for path in paths]
        for i, points in enumerate(self.paths):
            width = .057 if i == 0 else .032
            radii = [width * (1 - .77 * j/(len(points)-1)) for j in range(len(points))]
            stalk(self.wood, points, radii, stem, 6 if not i else 5)
            self.bud(points[-1], (points[-1]-points[-2]).normalized(), .93)
        # The short toes end in the soil. Powder fills the crook of each.
        for j in range(3):
            d = ray(j * tau / 3 + len(name))
            stalk(self.wood, [Z*.142, d*.064+Z*.054, d*.21], [.034,.040,.011], stem, 4)
            bead(self.frost, d*.103-Z*.028, Z*.165, .148, snow[1:3])
        # Compact scale bracts ring the root collar of the new shoot.
        for i in range(5):
            v = ray(i*2.399 + len(name))
            blade(self.wood, Z*.019, v*(.103+.042*cos(i))+Z*(.047+.047*sin(i)),
                  Z.cross(v)*.033, Z*.042, wood[1:4])
        for j in range(2):
            bead(self.frost, ray(j*pi+.81)*.295-Z*.019, Z*.085, .092, snow[2:4])

    def bud(self, p, axis, scale):
        bead(self.wood, p-axis*.019, axis*(.089*scale), .029*scale, self.tip, 4)

    def twig(self, p, v, rise, reach, thick=.021, snow_cap=False):
        q = p + v*reach + Z*rise
        elbow = p + v*reach*.67 + Z*rise*.34
        stalk(self.wood, [p, elbow, q], [thick, thick*.84, .010], self.stem, 4)
        self.bud(q, (q-elbow).normalized(), .79)
        if snow_cap:
            bead(self.frost, p + Z*thick, elbow-p+Z*.018, .042, snow[1:3], 5)
            bead(self.frost, elbow - v*.049 + Z*thick, v*.114 + Z*.007,
                 .046, snow[2:4], 5)
        return q

    def fan(self, p, angle, rise, length, tint, roll=0., droop=0.):
        # Plant a thin petiole lifted out of the crotch. Its far end is
        # also the common vertex of the two sides of the folded blade.
        v = ray(angle)
        cross = Z.cross(v)
        axis = (v + Z*rise).normalized()
        normal = axis.cross(cross)
        side = cross*cos(roll) + normal*sin(roll)
        normal = axis.cross(side)
        width, margin = margins[self.name]
        ink = leaf[self.name]
        b = self.leaves
        root = p + (v*.181 + Z*.133)*length
        stem = ray(angle+pi/2)*.011
        b.panel([p-stem, root-stem*.58, root+stem*.58, p+stem], ink[tint+1])

        def vein(t):
            bow = .147*sin(pi*t) - droop*t*t
            return root + (axis*t + normal*bow)*length

        # Each side can carry a staggered series of teeth. The inner rib
        # and tips are shared along the whole length, even on elm leaves.
        mid = b.verts([root] + [vein(t) for t, _ in margin] + [vein(1.)])
        for s in (-1, 1):
            rim = [mid[0]]
            for j, (t, w) in enumerate(margin):
                skew = (.054 if self.name == "Elm" else .013) * s * (1.-t)
                ridge = .23 + .09*sin(j * 1.71 + s*1.31)
                q = vein(t+skew) + (side*s - normal*ridge) * (width*w*length)
                rim.extend(b.verts([q]))
            rim.append(mid[-1])
            for j in range(len(mid)-1):
                ids = [mid[j], mid[j+1]]
                if j+1 < len(mid)-1:
                    ids.append(rim[j+1])
                if j:
                    ids.append(rim[j])
                color = tint + (1 if s == 1 else 0) + (1 if j > len(margin)*.55 else 0)
                b.face(ids if s == 1 else ids[::-1], ink[color])
        # A knife of reflected light catches a short section of the ridge.
        if width > .29 and tint == 2:
            a, c = vein(.28), vein(.55)
            b.panel([root, a-side*.019+normal*.006, c+normal*.006,
                     a+side*.019+normal*.006], ink[5])

    def finish(self):
        for part in (self.wood, self.leaves, self.frost):
            part.finish()


def maple():
    t = Shoot("Maple", bark[1], bud[2:4], [
        [(0,0,0), (.033,-.029,.284), (-.042,.016,.579),
         (-.148,.039,.947), (-.212,.061,1.262)]
    ])
    for i, (p, a) in enumerate(zip(t.paths[0][1:], [.51,2.02,-.15,1.37])):
        for side in (0,1):
            angle = a + pi*side
            q = t.twig(p, ray(angle), .093+i*.036, .231-i*.04, snow_cap=i==1)
            size = .43 + .039*cos(angle*2.68) - i*.029
            t.fan(q, angle, .15+i*.36, size, 1+i//2, .34*cos(angle), .21)
            if i == 0 or i == 2:
                t.fan(q, angle-.996, .48+i*.19, size*.71, 1+i//2, -.35)
    t.finish()


def silver_shoot(aspen):
    if aspen:
        t = Shoot("Aspen", silver[4], wood[2:4], [
            [(0,0,0),(.07,-.03,.36),(.081,.015,.71),(.044,.075,1.05),
             (.14,.149,1.31), (.172,.16,1.52)],
            [(-.266,-.031,0),(-.289,.014,.39),(-.432,.117,.716)]
        ])
    else:
        t = Shoot("Birch", silver[3], bark[1:3], [
            [(0,0,0),(.02,-.033,.314),(.074,-.017,.657),(.211,.143,.914),
             (.168,.239,1.166),(.277,.231,1.304)],
            [(-.041,0,.01),(-.216,.011,.384),(-.286,.108,.691),(-.32,.153,.939)]
        ])
    for j, path in enumerate(t.paths):
        for i, p in enumerate(path[1:]):
            angle = i*2.41 + j*2.6 - .23
            v = ray(angle)
            size = .326 + .055*sin(i*1.72+j) - j*.062
            q = t.twig(p, v, .173, .128 + .092*cos(angle), .018, snow_cap=i==1)
            t.fan(q, angle+.57, .44, size, 2, .53*cos(angle), .091)
            t.fan(q, angle-.757, -.177, size, 1, -.631*sin(angle), .218)
            if i == 2 or i == 0:
                t.fan(q, angle+1.56, .67, size*.72, 2, .38)
            # Young lenticels on the sunny side of each stem.
            center = p.lerp(path[i], .55)
            r = (.055 if not j else .029) * (1.-.74*i/len(path))
            bead(t.wood, center-X*r-Y*r*.64, X*1.84*r+Z*.008,
                 .011, silver[0:2], 4)
        t.fan(path[-1], 1.624, 1.644, .333, 3)
    t.finish()


def oak():
    t = Shoot("Oak", wood[2], wood[3:5], [
        [(0,0,0),(-.082,.003,.252),(.021,.018,.554),(.081,-.039,.805),
         (.074,.008,1.057)]
    ])
    for i, a in enumerate((.456,3.74,1.219,2.338)):
        p = t.paths[0][i+1]
        q = t.twig(p, ray(a), .126, .284-i*.062, .026, snow_cap=not i%2)
        for j, (delta, climb) in enumerate([(-1.12,.11),(.06,.42),(1.24,.73)]):
            angle = a + delta
            length = .479 + .069*cos(i+angle) - .023*i
            t.fan(q, angle, climb+.103*i, length, 1+i//2,
                  .487*cos(angle*1.87), .166 if j else .302)
    # Last year's shell beside the new leader.
    cap = -Y*.298 + X*.122 + Z*.083
    bead(t.wood, cap-X*.056, X*.174+Z*.022, .072, wood[3:5], 7)
    bead(t.wood, cap-X*.09, X*.098+Z*.017, .09, wood[0:2], 8)
    t.finish()


def elm():
    t = Shoot("Elm", wood[1], bud[:2], [
        [(0,0,0), (.013,.055,.292), (-.096,.11,.621),
         (-.281,.048,.919),(-.341,.063,1.283)],
        [(-.079,.107,.583),(.218,-.008,.811),(.392,.047,1.097)]
    ])
    for j, path in enumerate(t.paths):
        for i, p in enumerate(path[1:]):
            a = i*2.45+j*3.64+.763
            q = t.twig(p, ray(a), .124, .215, .022, snow_cap=i==1)
            for side in (-1,1):
                t.fan(q, a+side*.83, .21+side*.469, .421-j*.105,
                      1+(i>0), side*.48, .224)
        t.fan(path[-1], 2.91-j*3.14, .909, .428, 3, -.59)
    t.finish()


def crabapple():
    t = Shoot("Crabapple", bark[1], bud[1:3], [
        [(0,0,0),(-.041,-.049,.21),(.003,.022,.432),(.18,.065,.626),
         (.218,.105,.896), (.231,.16,.985)],
        [(-.041,-.049,.21),(-.32,-.081,.368),(-.432,-.02,.598)]
    ])
    for j, path in enumerate(t.paths):
        for i, p in enumerate(path[1:]):
            a = i*2.52-j*2.43+1.04
            q = t.twig(p, ray(a), .112, .169, .019, snow_cap=not i)
            for k, delta in enumerate([-.97,.66,2.91]):
                t.fan(q, a+delta, .025+k*.461, .29+.069*sin(i+k+j),
                      1+(k!=0)+int(i==4), .413*sin(k), .197)
            if i > 0:
                t.bud(q-Z*.072, (ray(a+1.73)*.72+Z).normalized(), .79)
    t.finish()


def willow():
    t = Shoot("Willow", bark[3], spring[1:3], [
        [(0,0,0),(.091,.103,.362),(.016,.092,.807),(-.309,.027,1.188),
         (-.52,-.068,1.206)],
        [(-.021,-.031,0),(-.16,-.135,.311),(-.182,-.131,.575)],
        [(.044,0,0),(.237,-.115,.48),(.499,-.007,.817)]
    ])
    for j, path in enumerate(t.paths):
        for i,p in enumerate(path[1:]):
            a = i*2.19 + j*2.55 - .32
            q = t.twig(p, ray(a), .104, .142, .018, snow_cap=not i)
            for k in range(5):
                turn = a + (k-2)*.81
                size = .326 + .087*cos(turn) + .024*i
                t.fan(q, turn, .54-k*.191, size, 1+k%3, sin(turn)*.61, .731)
    t.finish()


def tamarack():
    t = Shoot("Tamarack", bark[2], bark[1:3], [
        [(0,0,0),(.036,-.024,.317),(-.006,.013,.684),
         (-.049,.011,1.014),(-.013,.051,1.326)]
    ])
    for j, p in enumerate(t.paths[0][1:]):
        for i in range(5 if j < 3 else 1):
            a = j*2.218 + i*tau/5+.11
            u = ray(a)
            q = t.twig(p, u, .119, .411-j*.122, .019, snow_cap=i==1)
            for k in range(5):
                f = (k+1)/5
                elbow = p + u*(.411-j*.122)*.67 + Z*.119*.34
                r = p.lerp(elbow, f*2.) if f <= .5 else elbow.lerp(q, (f-.5)*2.)
                curl = a + tau*k/4
                ink = leaf["Tamarack"]
                for turn in (-.96, .791, 2.89):
                    v = ray(curl+turn)
                    length = .141 + .055*sin(a+k+turn)
                    blade(t.leaves, r, v*length+Z*.178, Z.cross(v)*.061, Z*.018, ink[k//2+1:k//2+4])
    t.finish()


maple()
silver_shoot(False)
silver_shoot(True)
oak()
elm()
crabapple()
willow()
tamarack()
export(MODELS / "northstar_woodlands" / "saplings.glb")
for part in source.objects:
    part.hide_viewport = part.name.endswith("Snow")
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE / "saplings.blend"), compress=True)
