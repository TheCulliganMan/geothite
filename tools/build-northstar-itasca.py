"""The two playable Itasca markers. Coordinates use the game's source pixels."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

import bpy
from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_art import MODELS, SOURCE, begin, export, ray
from northstar_districts import District
from northstar_farmstead import casting, star
from northstar_housewares import HousePaint, Joinery, Y, Z

_, source, _ = begin("Itasca | Two readings")
c = HousePaint()
m = District(c)
iron, wood = c.iron, c.oak


def cut_face(b, p, radius):
    # Heartwood grows off-center. Shallow checks break through the last ring.
    b.lathe(p, [(0., radius, wood[4]), (.18, radius*.977, wood[5])], 18)
    for i, fraction in enumerate((.21, .53, .59, .78, .91)):
        center = p+Vector((.056, -.041, 0.))*radius*(1.-fraction)+Z*.183
        b.hoop(center, radius*fraction, radius*.018, wood[3+i%2], n=18, sides=4)
    for i, a in enumerate((.54, 3.68, 5.21)):
        q = p+Z*.215
        b.panel([q+ray(a-.029)*(.95*radius), q+ray(a+.035)*(.96*radius),
                 q+ray(a+.06)*radius*(.51+.14*i)], wood[1])


def headwaters():
    b = Joinery("Headwaters", c)
    cap = Joinery("HeadwatersSnow", c)
    p = Vector((8., 8.72, 0.))
    # The standing cedar sits in a ring of pink granite cobbles.
    b.lathe(p, [(0., 5.961, wood[1]), (3.34, 5.732, wood[2]),
                (5.67, 5.41, wood[3]), (29.978, 5.113, wood[4]),
                (31.018, 5.069, wood[5])], 15, smooth=False)
    for i in range(12):
        a = tau*(i+.17)/12.
        r = 1.444+.377*cos(1.859*i)
        q = p+ray(a)*(5.914+.211*sin(i))
        b.lathe(q, [(.013, r*.813, m.lime[1]), (.992, r, m.lime[2+i%2]),
                    (1.29+r*.526, r*.654, m.lime[4]), (1.54+r*.535, r*.377, m.lime[5])],
                7, smooth=False)
        if i%3:
            cap.bore(q+Z*(1.116+.515*r), q+Z*(1.826+.536*r), r*.764, m.snow[5], 7, r*.516)
    for i in range(15):
        a = tau*i/15.
        k = .109+.048*cos(i*5.041)
        start = 3.41+1.776*(1.+cos(i))
        end = 26.96-4.572*sin(i*1.098)
        b.bore(p+ray(a)*5.321+Z*start, p+ray(a)*5.073+Z*end,
               k, wood[2+i%2], 5, .036)
    for z in (3.33, 28.263):
        r = 5.824 if z < 10. else 5.284
        b.lathe(p+Z*z, [(-.62, r, iron[1]), (-.517, r+.097, c.gold[3]),
                         (.51, r+.097, m.sage[2]), (.656, r, c.gold[4])], 15)
        for i in range(9):
            v = ray(tau*(i+.181)/9.)
            b.bore(p+Z*z+v*(r-.062), p+Z*z+v*(r+.288), .267, c.gold[4], 6)
    cut_face(b, p+Z*31.014, 5.044)
    cap.lathe(p, [(30.786, 5.117, m.snow[4]), (31.676, 5.041, m.snow[5]),
                  (32.287, 4.377, m.snow[6]), (32.931, 1.898, m.snow[6])], 15)

    # The native live inscription occupies x 3..13 and z 10..13. The
    # raised name, compass and bronze river line frame that opening.
    b.front((8., 3.611, 16.21), (13.462, 2.718, 20.128), 1.581, wood[2])
    b.front((8., 2.138, 16.211), (13.584, .613, 20.002), 1.392, c.gold[3])
    b.front((8., 1.769, 16.211), (12.914, .271, 19.301), 1.071, m.sage[1])
    b.front((8., 1.459, 11.513), (11.173, .747, 3.952), .468, c.gold[4])
    b.front((8., 1.061, 11.501), (10.561, .17, 3.427), .351, iron[2])
    b.bore((8., 1.819, 22.014), (8., 1.386, 22.014), 3.282, m.sage[3], 16)
    b.hoop((8., 1.362, 22.014), 3.245, .186, c.gold[4], axis=Y)
    star(b, (8., 1.269, 22.014), 2.839, c.gold)
    casting(b, "ITASCA", lambda u,v: Vector((8.+u*.456, 1.376, 16.357+v*.678)),
            c.ivory[6], r=.214)
    for i in range(2):
        b.bend([(3.568+j*.445, 1.436, 7.467+i*.901+.38*sin(.589*j))
                for j in range(21)], .213, c.teal[5+i], 6)
    for x in (2.774, 13.226):
        b.bore((x, 1.761, 24.52), (x, 1.298, 24.52), .447, c.gold[4], 6)
    cap.eased((8., 3.367, 26.518), (12.547, 3.323, 1.207), .557, m.snow[6], n=2)
    b.finish()
    cap.finish()


def staff():
    b = Joinery("Staff", c)
    cap = Joinery("StaffSnow", c)
    # The foot is sunk into the bank. Keep the staff narrow enough for
    # the adjacent half of this source block to stay open to the water.
    b.eased((0., .241, 11.32), (5.628, 2.427, 28.397), .442, wood[3], n=2)
    b.eased((0., .24, -.43), (6.894, 3.546, 6.947), .472, iron[2], n=2)
    for z in (2.821, 24.333):
        b.eased((0., .24, z), (6.842, 3.578, .892), .392, c.gold[3], n=2)
    b.front((0., -1.173, 13.596), (6.353, .98, 21.428), .551, iron[2])
    b.front((0., -1.734, 13.596), (5.692, .36, 20.565), .441, c.ivory[6])
    # Both brass hex bolts are crossed by the same unbroken red paint
    # as the face plate. Give each washer and head its own raised stripe.
    for z in (5.154, 22.116):
        b.bore((0., -1.81, z), (0., -2.163, z), 1.182, iron[3], 12)
        b.bore((0., -2.098, z), (0., -2.492, z), .846, c.gold[4], 6)
        for depth, length in ((-1.968, 5.745), (-2.242, 2.374), (-2.548, 1.554)):
            b.box(0., depth, z, length, .156, .493, c.red[4])
    for i in range(13):
        z = 7.12+i*1.097
        w = (3.861, 1.223, 1.991, 1.223)[i%4]
        b.box(-2.816+w*.5, -1.977, z, w, .145, .387 if i%4 else .59, iron[1])
        if i in (3, 9):
            b.relief([(2.706, z-.986), (.363, z), (2.706, z+.986)],
                     -1.923, .237, c.red[3])
            b.box(2.991, -.461, z, .452, 3.461, .673, c.red[4])
    b.lathe((0., .211, 25.358), [(0., 2.058, iron[2]), (.51, 2.102, m.sage[3]),
             (1.247, 1.724, m.sage[4]), (1.91, .876, c.gold[5]),
             (2.027, .327, c.gold[6])], 12)
    cap.eased((0., .173, 25.937), (6.821, 3.675, 1.381), .627, m.snow[6], n=3)
    cap.bore((0., .211, 26.312), (0., .211, 27.548), 1.93, m.snow[6], 11, .327)
    b.finish()
    cap.finish()


headwaters()
staff()
export(MODELS/"northstar_furnishings"/"itasca.glb")
for part in source.objects:
    if part.name.startswith("Staff"):
        part.location = (23., 6., 0.)
    part.hide_viewport = part.name.endswith("Snow")
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE/"itasca.blend"), compress=True)
