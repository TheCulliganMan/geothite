"""Low growing rows and late autumn remnants for the prairie road.

blender -b --factory-startup --python tools/build-northstar-harvest.py

A plant origin is the root crown. The linked study beds use the exported
plants at several ages so their silhouettes can be judged together.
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
    MODELS, Botanical, Work, aim, bead, begin, blade, export, light, preview, ramp,
    ray, stalk,
)

scene, source, studio = begin("Prairie fields")
up = Vector((0, 0, 1))
zero = Vector((0, 0, 0))
corn = ramp("Corn silk", "245343 37754D 69A644 9BC546 B4D852 D1E267")
sage = ramp("Trellis", "19483C 28644A 338450 6DAB4B A8C558")
straw = ramp("Husk", "744026 A85E28 CC8733 E1A444 FAD375 FFECBA")
squash = ramp("Buttercup", "9A3717 C04B17 E56818 FC9424 FFC94F")
bloom = ramp("Marrow flower", "B74A15 F68A17 FFC637 FFF28E")
snow = ramp("Drift", "7C9DB6 B9CFDD DEE9F4 FFFDF6")
earth = ramp("Loam", "37242A 4E3229 663F2E 87573A A0744A")
grass = ramp("Ragged edge", "43472C 616534 858035 9D9D4A BCB64D")
rng = random.Random(2310)


def ribbon(b, base, angle, length, arch, drop, width, shade):
    """A long, pliant leaf with a fold and a turned-over tip."""
    d = ray(angle)
    v = ray(angle + pi / 2)
    point = b.verts([base])[0]
    last = None
    underside = []
    for t, z, w, twist in [(.095,.49,.62,-.24),(.24,.80,.91,-.16),(.44,.98,1.,.04),
                           (.66,.995,.86,.34),(.85,.84,.58,.76),(.97,.57,.31,1.19)]:
        p = base + d * (length*t) + up * (arch*z - drop*t*t) + v * (.22*length*t*t)
        span = width * w * (v * cos(twist) + up * sin(twist))
        rib = (up*cos(twist) - v*sin(twist))*width*w
        row = b.verts([p-span, p + rib*.22, p+span])
        lower = b.verts([p - rib*.16])[0]
        underside.append((row[0], lower, row[2]))
        if last is None:
            b.face([point, row[0], row[1]], corn[shade])
            b.face([point, row[1], row[2]], corn[shade-1])
        else:
            for j in range(2):
                b.face([last[j], row[j], row[j+1], last[j+1]], corn[shade+1-j])
        last = row
    tip = base + d * length + up * (.23*arch - drop) + v * (.27*length)
    tip = b.verts([tip])[0]
    for j in range(2):
        b.face([last[j], tip, last[j+1]], corn[shade+1-j])
    # The underside is visible when looking uphill from the shelter belt.
    for j in range(2):
        b.face([point, underside[0][j+1], underside[0][j]], corn[shade-1])
        for a, c in zip(underside, underside[1:]):
            b.face([a[j], a[j+1], c[j+1], c[j]], corn[shade-1])
        b.face([underside[-1][j+1],tip,underside[-1][j]], corn[shade-1])


def maize(seedling):
    b = Work("SweetCorn" if not seedling else "Sprout")
    stem = Vector((.042, -.037, .86 if not seedling else .38))
    b.bore(-.046*up, stem, .036, corn[2], 5, .015)
    count = 4 if seedling else 6
    for j in range(count):
        t = j / (count-1)
        base = stem * (.11 + .77*t)
        angle = j * 2.89 + .28 * sin(3.62*j)
        ribbon(b, base, angle, .46 - .29*t, .23 + .15*t, .072-.18*t*t,
               .08 - .034*t, 2 + (j+1)//3)
    if not seedling:
        ear = stem * .46
        incline = Vector((-.114, -.082, .259))
        bead(b, ear, incline, .074, corn[3:5], 6)
        bead(b, ear + .79*incline, incline*.39, .034, straw[3:5], 4)
        for j in range(4):
            b.bore(stem, stem + ray(j*tau/4)*.077 + up*(.09+.041*j),
                   .012, straw[4], 3, .002)
            p = ear + .94*incline
            b.bore(p, p + incline*.38 + .045*ray(j*tau/4),
                   .009, straw[3+j%2], 3, .004)
    b.finish()


def grain():
    b = Work("GoldenOats")
    for j in range(3):
        axis = ray(.25 + j*2.37)
        root = axis * .09 - .025 * up
        end = root + axis * (.05 + .012*j) + up * (.57 + .18*sin(j*1.71))
        b.bore(root, end, .012, straw[2], 4, .007)
        # A bowed panicle carries pendant grains in alternating groups.
        elbow = end + axis*.074 + up*.173
        tip = elbow + axis*(.121+.032*j) + up*(.042-.039*j)
        b.bore(end, elbow, .013, straw[3], 3, .009)
        b.bore(elbow, tip, .012, straw[4], 3, .006)
        for n in range(5):
            d = ray(n*2.41 + j*.57)
            p = end.lerp(elbow, .24+.25*n) if n < 3 else elbow.lerp(tip,(n-3)*.71+.25)
            delta = d*(.112-.016*n) + up*(.078-.019*n)
            b.bore(p, p+delta, .008, straw[3], 3, .005)
            seed = d*.046 - up*.117
            bead(b, p+delta, seed, .034, straw[3+n%2:5+n%2], 4)
        blade(b, root, axis*.203 + up*.341, ray(j*2.37+1.84)*.03, up*.12, straw[1:4])
        blade(b, root.lerp(end,.34), -axis*.139 + up*.28,
              ray(j*2.37+1.84)*.033, up*.086, straw[2:5])
    b.finish()


def leaf(b, origin, angle, scale):
    # A broad lobed canopy on a hollow stem.
    direction = ray(angle)
    side = ray(angle + pi/2)
    start = origin + (direction*.12 + up*.23)*scale
    stalk(b, [origin, start], [.019*scale, .011*scale], sage[2], 4)
    border = [(-.03,-.07),(.04,-.18),(.165,-.224),(.16,-.166),(.325,-.146),
              (.297,-.072),(.43,.014),(.272,.081),(.32,.164),(.156,.173),
              (.145,.217),(-.016,.176),(-.058,.071),(0.,0.)]
    rim = b.verts(start + scale*(direction*x + side*y + up*(.062*sin(7*x) + y*.21))
                  for x,y in border)
    center = start + scale * (.127*direction + .11*up)
    a, c = b.verts([center, center - scale*.036*up])
    for i, ix in enumerate(rim):
        following = rim[(i+1)%len(rim)]
        b.face([ix, following, a], sage[3 if i in (1,5,7,8,11) else 2])
        b.face([following, ix, c], sage[1])
    b.bore(start, center, .008*scale, sage[4], 3, .004*scale)


def vine(fruit):
    b = Botanical("Pumpkin" if fruit else "BloomingVine")
    vine_root = Vector((.056, .05, .016))
    stalk(b, [vine_root + Vector((-.33,.12,.025)), vine_root, Vector((.22,.07,.052)),
              Vector((.32,.14,.034))], [.009,.022,.014,.004], sage[2], 5)
    for j, angle in enumerate((.12, 1.6, 2.74, 4.82)[:3 if fruit else 4]):
        leaf(b, vine_root, angle, (.82,.98,.94,.68)[j])
    if fruit:
        base = Vector((-.085,-.184,.02))
        last = None
        for r, height in ((.066,.034),(.178,.002),(.24,.067),(.268,.154),
                          (.247,.262),(.184,.325),(.074,.346),(.039,.309)):
            ring = b.verts(base + ray(j*tau/24) * r * (1. if j%2 else .88)
                           + up * height for j in range(24))
            if last:
                for j in range(len(ring)):
                    k = (j+1)%len(ring)
                    b.face([last[j],last[k],ring[k],ring[j]],
                           squash[(1 if height < .1 else 2) + (j%2)])
            else:
                b.face(ring[::-1], squash[0])
            last = ring
        b.face(last, squash[1])
        b.polished.extend(range(len(b.polys)-24*7-1, len(b.polys)-1))
        stalk(b, [base + up*.291, base + up*.408, base+Vector((.047,.024,.466))],
              [.055,.034,.029], sage[0], 6)
    else:
        center = Vector((.126, -.123, .351))
        stalk(b, [vine_root,center], [.017,.009], sage[3], 4)
        for i in range(5):
            d = ray(i*tau/5)
            blade(b,center,d*.135 + up*(.119 + .026*sin(i)),ray(i*tau/5+pi/2)*.079,
                  up*.007,bloom[1:],True)
        bead(b,center,up*.106,.034,bloom[0:2],4)
    b.finish()


def winter():
    b = Work("Stubble")
    for j in range(6):
        d = ray(j*2.4)
        a = .22*d - .034*up
        tip = a + up*(.26+.084*sin(j*2.63)) + d*.036
        b.bore(a, tip, .026, straw[1+j%3], 4, .02)
        blade(b, a.lerp(tip,.53), .175*d, .036*ray(j*2.4+pi/2), up*.094, straw[1:4])
        if j%2 == 0:
            bead(b,tip-up*.037,up*.073,.04,snow[1:3],5)
    b.finish()


maize(False)
maize(True)
grain()
vine(False)
vine(True)
winter()
export(MODELS / "northstar_woodlands" / "harvest.glb")


def display():
    source.hide_render = True
    source.hide_viewport = True
    field = Work("Study • furrows and headland")
    colors = random.Random(1810)
    randomize = colors.uniform

    def base(x,y):
        return .063*cos(tau*(x/1.11)) + .012*sin(2*y+x*.8)

    def place(name,x,y,size,yaw):
        item = source.objects[name].copy()
        item.location = x,y,base(x,y)-.01
        item.rotation_euler.z = yaw
        item.scale = (size, size, size)
        studio.objects.link(item)

    # Linked casts share the exported topology, at the spacing of the field.
    for i in range(-5,6):
        x = i*1.11
        for j in range(-7,9):
            y = j*.686 + randomize(-.04,.04)
            pos = x + randomize(-.039,.039)
            name = ["GoldenOats", "SweetCorn", "SweetCorn", "Sprout", "BloomingVine",
                    "Pumpkin", "GoldenOats", "GoldenOats", "Stubble","Stubble","Sprout"][i+5]
            if i in (-1,0):
                name = ("Pumpkin" if ((3*j+i)%5) in (0,2) else "BloomingVine")
            if j == -3 and i in (-1,1,2) or j == 1 and i == 2:
                continue
            if i > 2 and j < 1:
                name = "GoldenOats"
            place(name,pos,y,randomize(.8,1.22),randomize(-.3,.3)+i*pi+j*2.5)
    for j in range(-24,25):
        for i in range(-45,45):
            x,y = i*1.11/8, j*.224
            points = [(u,v,base(u,v)) for u,v in
                      [(x,y),(x+.13875,y),(x+.13875,y+.224),(x,y+.224)]]
            k = 1 if (i%8) in (3,4) else 2
            field.panel(points, earth[k+colors.randrange(2)])
    for i in range(1680):
        x,y = randomize(-4.,4.), randomize(-3.71,3.91)
        root = Vector((x,y,base(x,y)-.024))
        a = randomize(0,tau)
        if i%3==0:
            blade(field,root,ray(a)*.093+up*.112,ray(a+pi/2)*.016,up*.017,grass[1:4])
        else:
            bead(field,root,up*randomize(.03,.071),randomize(.012,.073),earth[2:4],4)
    bed = field.finish()
    source.objects.unlink(bed)
    studio.objects.link(bed)
    camera = bpy.data.cameras.new("Low across the field")
    cam = bpy.data.objects.new("Headland",camera)
    studio.objects.link(cam)
    scene.camera = cam
    focus = Vector((-.46,-.21,.38))
    cam.location = (2.96,-7.02,3.96)
    camera.lens = 51
    aim(cam,focus)
    camera.dof.use_dof = True
    camera.dof.focus_distance = (cam.location-focus).length
    camera.dof.aperture_fstop = .7
    scene.world = bpy.data.worlds.new("Clear late morning")
    scene.world.color = (.31,.43,.62)
    light("Sun", (-5,-2,7), (0,0,0), (1.,.83,.51), 1150, 1.2)
    light("Rim", (3,5,4), (0,0,.3), (1.,.86,.53), 650, 2.35)
    light("Blue sky", (5,-4,4), (0,0,0), (.61,.84,1.), 404, 6.)
    preview("harvest", 1248, 736, 12)


display()
