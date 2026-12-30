"""Gunflint field bench and the low banded islands of Northstar's springs.

One unit is a source pixel. The bench occupies two blocked movement squares.
Each shoal sits inside the cluster of four wall cells it replaces.
"""
from math import cos, sin, tau
from pathlib import Path
from random import Random
import sys

import bpy

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from northstar_art import MODELS, SOURCE, Work, begin, export, paint, ramp
from northstar_karst import crag

_, parts, _ = begin("Gunflint spring ledge")
gray = ramp("Siltstone", "17182c 232139 343149 48475e 65637b 858393 9c9dad")
pale = ramp("Calcite", "333447 47465f 565b76 7e90a4 99b4be c6d8dc dce5e0")
moss = ramp("Wet moss", "113231 105052 17605d 247365 509173 7aae88 8ec095")
blue = ramp("Spring quartz", "126575 25798b 329aba 6dbcbc a3eef1 ddfff1")
purple = ramp("Border amethyst", "543983 68439b 9059c6 be89db e0b2ef f2ddff")
wood = ramp("Ash", "341e27 552e29 79402d 9d5c38 c48249 e2ac65 f3ce90")
iron = ramp("Steel", "112438 1a3749 285067 41626b 83969c d4d7cb")
wool = ramp("Madder", "571829 801f2d ac2c33 c94538 f47748 f7d6a4")
sun = paint("Thermos enamel", "ffc455", .25, .1)


def island(name, phase, crystal):
    rng = Random(11277 + phase)
    ledge = Work(name)
    angle = .24 + .64 * phase
    # A wet, low tide mark wraps the fractured upper table. Scattered
    # aprons hug the pool surface without forming a square lower plinth.
    for k in range(12):
        a = k*tau/12. + .12*phase
        x, y = 12.4*cos(a), 12.3*sin(a)
        wide = rng.uniform(2.26, 3.39)
        crag(ledge, rng, (x, y, -.94), (wide, wide*.86, rng.uniform(2.1, 4.7)),
             moss if (k+phase)%4 == 0 else gray, angle=a, sides=6, rough=.087)
    for tier, (r, z, height, ink) in enumerate([
            (14., -1.37, 4.52, gray), (13.09, 2.18, 2.11, moss),
            (12.3, 3.28, 3.32, gray), (11.58, 5.84, 1.55, pale),
            (11.76, 6.78, 3.16, gray)]):
        crag(ledge, rng, (.24*tier, .01, z), (r, r*.916, height), ink,
             angle=angle, sides=10, tilt=(.048, -.027), rough=.091, cut=.101)
    for k, (x, y, r) in enumerate([(-5., -1., 5.2), (3.4, 2.36, 5.6), (5., -4.6, 3.)]):
        crag(ledge, rng, (x, y, 8.16), (r, r*.826, 2.8 + (k+phase)%3),
             gray, angle=angle+.69*k, rough=.11, sides=7, tilt=(.088, -.112))
    for j, (x, y, r) in enumerate([(-3.1, 4.1, 1.4), (.3, 4., 1.9), (-.2, 6.1, 1.37),
                                    (2.64, 4.56, 1.31), (-2.47, 1.62, 1.06)]):
        tip = (x*1.47+.13, y*1.33, 15.17+(3*j+phase)%5)
        ledge.bore((x, y, 7.8), tip, r, crystal[2+j%2], 5, r*.81)
        ledge.bore(tip, (tip[0]*1.12, tip[1]*1.092, tip[2]+r*1.77), r*.82,
                   crystal[4+j%2], 5, .037)
    for k in range(9):
        a = angle + .38*k
        x, y = 9.42*cos(a), 8.78*sin(a)
        crag(ledge, rng, (x, y, 8.27), (1.46, .916, rng.uniform(1.14, 2.34)),
             moss, angle=a+.95, sides=6, rough=.054)
    ledge.finish()


def shelter():
    b = Work("RestBench")
    for i in (-1, 1):
        x = 11.48*i
        for j in (-1, 1):
            b.bore((x, -4.5*j, .09), (x, 3.33*j, 6.34), .69, iron[2], 8)
            b.bore((x, 4.26*j, .18), (x, 4.26*j, .73), 1.09, iron[1], 8)
        b.bore((x-.96, 0., 3.8), (x+.96, 0., 3.8), .58, iron[4], 7)
        b.box(x, 0., 5.89, 2.21, 10., .93, wood[2])
    b.bore((-11.48, 0., 3.8), (11.48, 0., 3.8), .49, iron[3], 8)
    for i in range(4):
        y = -4.26+2.84*i
        b.box(0., y, 6.73, 29.58, 2.7, 1.036, wood[3+i%2])
        for x in (-11.55, 11.55):
            b.bore((x, y, 7.2), (x, y, 7.34), .27, iron[3], 6)
        b.box(-.63, y-.63, 7.27, 7.61, .113, .058, wood[2])
    # Wool blanket draped over the seat, narrow cream bands at each end.
    b.box(-7.46, -.21, 7.54, 9.77, 11.61, .526, wool[3])
    b.box(-7.46, -5.97, 5.77, 9.77, .538, 3.82, wool[2])
    for i in (-1, 1):
        x = -7.46 + 3.42*i
        b.box(x, -.184, 7.829, .524, 11.59, .11, wool[5])
        b.box(x, -6.274, 5.79, .524, .119, 3.798, wool[5])
    for i in range(10):
        x = -11.8+.964*i
        b.bore((x, -6.012, 4.), (x-.092, -6.18, 3.164+.13*(i%3)), .146, wool[5], 5)
    b.bore((-12.22, 2.21, 10.1), (-2.46, 2.21, 10.1), 2.32, moss[4], 12)
    for x in (-10.69, -4.39):
        b.bore((x, 2.21, 10.1), (x+.66, 2.21, 10.1), 2.46, wood[1], 12)
        b.box(x+.33, -.27, 10.34, 1., .39, 1.07, sun)
    for z, h, radius, ink in [(7.25, .58, 1.58, iron[1]), (7.8, 5.98, 1.49, sun),
                              (13.76, .51, 1.54, iron[3]), (14.18, 1.07, 1.17, iron[4])]:
        b.bore((10.95, .18, z), (10.95, .18, z+h), radius, ink, 10)
    b.bore((6.72, -1., 7.27), (6.72, -1., 9.41), 1.37, iron[4], 10, 1.72)
    b.bore((6.72, -1., 9.42), (6.72, -1., 9.54), 1.426, wood[0], 10)
    b.finish()


island("SpringQuartz", 0, blue)
island("RainyVein", 1, purple)
shelter()
export(MODELS / "northstar_geology" / "spring_ledge.glb")
parts.objects["RainyVein"].hide_set(True)
parts.objects["RestBench"].hide_set(True)
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE / "spring_ledge.blend"), compress=True)
