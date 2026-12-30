"""Three adjoining blocks of weathered Winona limestone beside the Field Station."""
from math import sin
from pathlib import Path
import sys

import bpy
from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_art import MODELS, SOURCE, begin, export
from northstar_housewares import HousePaint, Joinery, Z
from northstar_limestone import Ledge, bank

_, source, _ = begin("Winona | Low water mark")
c = HousePaint()
m = Ledge(c, 579013)
b = Joinery("Canal", c)
s = Joinery("CanalSnow", c)
v = Joinery("CanalVerge", c)

# One broken face runs the length of the cut, placing the beds across
# source joints. Low, damp terraces meet the navigation channel on the east.
beds = ((0., .918, 0), (.11, .961, 1), (.176, .986, 2), (.239, .979, 1),
        (.385, .993, 3), (.441, .97, 4), (.482, .943, 1), (.512, .94, 2),
        (.57, .972, 4), (.831, 1., 5), (.91, .965, 4), (1., .868, 6))
for j, (x, y, w, d, h) in enumerate(((15.9, 12.736, 15.38, 12.21, 5.24),
                                    (16.26, 32.535, 14.98, 14.327, 8.861),
                                    (16.14, 57.238, 15.514, 15.231, 6.535),
                                    (15.73, 81.204, 15.446, 14.167, 7.884))):
    m.bed(b, s, (x, y), (w, d), .027, h, n=19, band=2, wear=.052, rings=beds,
          cleft=(0, 3, 5, 10, 14), tilt=(.016, .039), power=.347, drift=.575)

# Wide tilted shelves just inside the boardwalk. Fracture points do not
# line up with the outline of the source grid.
for i, (x, y, w, d, z, h, a) in enumerate((
        (11.42, 9.31, 9.366, 7.835, 2.927, 4.211, -.213),
        (15.612, 23.631, 12.619, 10.962, 4.213, 7.813, .163),
        (11.123, 37.734, 10.32, 12.273, 5.245, 9.351, -.131),
        (13.862, 51.316, 10.783, 10.038, 4.187, 7.927, .22),
        (9.933, 66.083, 8.849, 12.521, 4.477, 5.786, .097),
        (14.58, 77.361, 12.32, 12.087, 3.873, 10.068, -.024),
        (10.468, 89.317, 8.771, 5.426, 4.381, 5.447, -.235))):
    seat = m.bed(b, s, (x, y), (w, d), z, h, n=16, angle=a, band=(i+2)%3,
                 lean=(.733*sin(i*1.44), -.481), cleft=(0, 4, 8, 13), rings=beds,
                 tilt=(-.094, .064*sin(i*2.672)), power=.426, drift=1.177)
    m.patches(b, seat, w*.87, 6)
    for j in range(3):
        at = seat[0]+seat[1](Vector(((j-1)*w*.344, 1.949*sin(i+j), 0.)))
        m.saxifrage(v, at-Z*.223, 1.142+.921*(j==1), j*2.4+i, j==2)
    if i in (1, 3, 5):
        at = seat[0]+seat[1](Vector((w*.762, 0., 0.)))
        m.cascade(v, at, (1., .143), 4.91, 4.657)
    if i in (2, 5):
        seat = m.bed(b, s, (x-.472, y-1.42), (w*.653, d*.601), z+h-1.722,
                     5.21, n=14, band=i%3, cleft=(1, 7, 10), angle=-a*.541, drift=1.118)
        m.patches(b, seat, w*.491, 4)
        m.saxifrage(v, seat[0], 1.738, i*2.76)

for i in range(17):
    y = 4.676+i*5.361
    x = 26.317+1.431*sin(i*2.726)
    h = 6.51+2.931*sin(i*.721)**2
    seat = m.bed(b, s, (x, y), (3.792, 3.51), .045, h, n=11, angle=.748*sin(i),
                 cleft=(2, 7), band=(1+i)%3, tilt=(-.175, .049), drift=.472)
    m.patches(b, seat, 2.718, 4)
    if i%4 == 1:
        m.saxifrage(v, seat[0], 1.327, i)
    for j in range(3):
        r = m.rng.uniform(.697, 1.614)
        m.bed(b, s, (29.736-r*.24, y-1.67+j*1.36), (r, r*.77), .062,
              1.98+2.21*r, n=8, tilt=(.042, .168), band=(j+2)%3, drift=.346)

# White and red depth marks face the river. The staff rests in a bolted
# shoe on the southern boulder, entirely within the native WALL footprint.
p = Vector((23.077, 9.086, .113))
b.eased(p+Z*4.491, (4.107, 4.011, 8.973), .413, c.iron[2], n=2)
b.eased(p+Z*13.21, (2.971, 2.971, 17.863), .241, c.ivory[5], n=1)
for j in range(13):
    h = 8.477+1.06*j
    w = 2.873 if j%5 == 0 else 1.004
    ink = c.red[4] if j%5 == 0 else c.iron[3]
    b.box(p.x+1.472-w*.5, p.y-1.518, h, w, .197, .424, ink)
    b.box(p.x+1.518, p.y-1.472+w*.5, h, .197, w, .424, ink)
b.eased(p+Z*21.851, (3.551, 3.551, 1.218), .332, c.red[4], n=2)
s.eased(p+Z*22.653, (3.423, 3.423, 1.121), .471, m.snow[6], n=2)
bank((b, s, v), 32., 96., 24.)

# At the north turn the shelf shares each block with one standing tree.
# Keep the stone entirely east of the trees and off the lower towpath.
b = Joinery("Narrows", c)
s = Joinery("NarrowsSnow", c)
v = Joinery("NarrowsVerge", c)
for i, (x, y, w, d, h) in enumerate((
        (7.91, 7.83, 7.42, 7.34, 3.95), (8.26, 21.17, 7.52, 8.937, 5.56),
        (7.96, 38.31, 7.63, 11.88, 6.31), (7.86, 54.85, 7.71, 8.81, 4.73))):
    m.bed(b, s, (x, y), (w, d), .05, h, n=15, band=i%3, rings=beds,
          cleft=(0, 3, 9, 11), power=.345, drift=.384, wear=.034, tilt=(-.113, .026))
    seat = m.bed(b, s, (6.615, y+sin(i)*.81), (5.874, d*.844), h*.636, 3.42+i*.57,
                 n=13, angle=.082*(-1)**i, cleft=(2, 10), power=.398, drift=.418,
                 band=(i+1)%3, tilt=(-.071, .056), rings=beds)
    m.patches(b, seat, 4.79, 5)
    for j in range(2):
        p = seat[0]+seat[1](Vector((1.884*(-1)**i, (-1)**j*d*.384, 0.)))
        m.saxifrage(v, p-Z*.22, 1.23+.31*j, i+.95*j, j == 1)
    if i in (1, 2):
        m.cascade(v, seat[0]+Vector((4.05, -.771, 0.)), (1., -.264), 4.08, 2.833)
for i in range(12):
    y = 2.81+i*5.292
    m.bed(b, s, (13.296+.356*sin(i), y), (2.23, 2.693), .071,
          2.53+2.364*sin(.711*i)**2, n=10, band=i%3,
          angle=.44*sin(i), cleft=(2, 6), drift=.253, tilt=(-.19, .07))
bank((b, s, v), 16., 64., 12.)
export(MODELS/"northstar_geology"/"canalbend.glb")
for part in source.objects:
    part.hide_viewport = part.name.endswith("Snow")
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE/"canalbend.blend"), compress=True)
