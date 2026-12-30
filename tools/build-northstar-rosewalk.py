"""One panel of the scalloped rose fence beside the River Park picnic lawn."""
from math import cos, pi, sin
from pathlib import Path
import sys

import bpy

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from northstar_art import MODELS, SOURCE, begin, export, ramp
from northstar_districts import District
from northstar_housewares import HousePaint, Joinery

scene, parts, studio = begin("Mississippi River Park • garden ironwork")
c = HousePaint()
p = District(c)
iron = ramp("Blue spruce enamel", "142224 20363b 265452 376d66 5c9281 88bea0", .47, .25)
patina = ramp("Lake Superior bronze", "472921 79472a ad7041 ce8f4b e9ab59 fdd184", .42, .49)
rose = ramp("Wild rose", "653145 972446 b63548 e95063 f47c71 ffbbb0", .86)
b = Joinery("Petal", c)
ice = Joinery("PetalSnow", c)

# One cut block and a cast panel. The post in the middle of each
# movement square sits at the low point between the paired scallops.
b.eased((0, 0, .52), (4.37, 15.93, 1.48), .247, p.lime[3], n=1)
b.eased((0, 0, 1.28), (4.49, 15.95, .56), .135, p.lime[5], n=1)
b.eased((0, 0, 2.41), (1.11, 16., .77), .115, iron[1], n=1)
b.eased((0, 0, 6.73), (1.26, 16., .68), .128, iron[3], n=1)
b.box(0, 0, 7.13, 1.26, 16., .31, patina[4])
ice.eased((0, 0, 7.39), (1.51, 16., .52), .159, p.snow[5], n=1)
for sign in (-1, 1):
    b.bend([(0, sign*(4.7+3.12*cos(pi*i/10)), 2.55+3.87*sin(pi*i/10))
            for i in range(11)], .332, iron[2], 6)
    b.hoop((0, sign*4.7, 4.49), 1.54, .235, patina[3], (1, 0, 0), 12, 5)
    for k in range(5):
        t = (2*k+.5)*pi/5
        y, z = sign*(4.7+.624*cos(t)), 4.49+.624*sin(t)
        b.bore((-.537, y, z), (.537, y, z), .509, rose[2+k%3], 6)
    b.bore((-.655, sign*4.7, 4.49), (.655, sign*4.7, 4.49), .487, patina[5], 7)
b.eased((0, 0, 4.25), (2.41, 2.29, 5.9), .276, iron[2], n=1)
for z, r, h, mat in [(1.953, 3.36, .851, iron[1]), (2.52, 2.88, .379, patina[4]),
                     (6.518, 2.94, .48, patina[4]), (7.35, 3.36, .98, iron[3])]:
    b.eased((0, 0, z), (r, r, h), .126, mat, n=1)
b.lathe((0, 0, 7.84), [(0., 1.31, iron[4]), (.74, .72, iron[3]),
                      (.829, .828, patina[4]), (1.512, .22, patina[5])], 8, smooth=False)
ice.lathe((0, 0, 7.78), [(0., 1.74, p.snow[3]), (.58, 1.31, p.snow[5]),
                         (1.084, .63, p.snow[6])], 8, smooth=False)
b.finish()
ice.finish()
export(MODELS / "northstar_furnishings" / "rosewalk.glb")
for part in parts.objects:
    if part.name.endswith("Snow"):
        part.hide_set(True)
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE / "rosewalk.blend"), compress=True)
