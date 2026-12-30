"""Carved south thresholds inside the Driftless caves and the waterline stone.

Units are native map pixels. The origin of the arch is the south edge of the
exit square. Positive Y runs into the mountain, away from the walking lane.
"""
from pathlib import Path
import random
import sys

import bpy

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from northstar_art import MODELS, SOURCE, Work, begin, export, paint, ramp
from northstar_karst import crag

scene, parts, _ = begin("Driftless thresholds and river strata")
rng = random.Random(32505)
shale = ramp("Bedded shale", "302735 433546 544252 685461 806b77 958087 aa929a")
limestone = ramp("Limestone", "4b3945 694f54 926f63 b58f7d c9aa8a e1c59f e3c9af")
oxide = ramp("Iron strap", "121b29 243044 385365 516e76 829795 c4ceba")
patina = ramp("Copper", "533828 854635 a76641 c08b49 dfa854 f6d58d")
amber = paint("Warm glass", "ffcf68", .36, 0, 1.3)
frosted = paint("Glass belly", "fff0ae", .39, 0, 1.4)

def threshold():
    ledge = Work("CutBank")
    apron = Work("Footstones")
    brackets = Work("HurricaneLights")
    # Layered rock cheeks lap into the split shell. Relative to the opening
    # all the deep stone remains on the solid, south side of the landing.
    for side in (-1, 1):
        for column, (x, y, wide, tall, depth) in enumerate([
            (10.35, 5.1, 3.87, 21.4, 7.7),
            (15.26, 7.97, 3.15, 15.4, 7.42),
            (19.46, 9.12, 3.34, 11.72, 5.9),
            (23.46, 11.23, 2.87, 8.31, 4.96),
        ]):
            top = tall + rng.uniform(-1.28, 2.4)
            z = -.86
            for j in range(5):
                h = (top - z) / (5 - j) * (rng.uniform(.81, 1.18) if j != 4 else 1.)
                overhang = rng.uniform(.952, 1.061)
                crag(ledge, rng, (side * (x + .14*j), y + .1*j, z),
                     (wide * overhang, depth * overhang, h + .64),
                     limestone if (j == 1 and column == 3) else shale,
                     angle=rng.uniform(-.09, .09), sides=8,
                     tilt=(side * -.084, .062), rough=.062, cut=.067)
                z += h
        for i in range(14):
            x = 7.5 + i*1.072
            y = .29 + .25*i + rng.uniform(-1.01, .75)
            crag(ledge, rng, (side*x, y, -.19),
                 (1.65, 2.19, rng.uniform(1.38, 4.45)), shale, angle=.116,
                 rough=.161, sides=6)
        # A hanging lamp on each cheek throws light across the worn lip.
        x = side * 10.31
        brackets.box(x, -1.72, 12.67, .74, 2.85, 5.71, oxide[2])
        brackets.box(x, -3.6, 14.36, .818, 4.83, .72, oxide[1])
        brackets.bore((x, -2.32, 11.72), (x, -5.58, 14.21), .285, oxide[3], 7)
        brackets.bore((x, -5.12, 14.25), (x, -5.12, 12.68), .142, patina[3], 7)
        for z, h, a, b, ink in [
            (8.89, .38, .72, 1.34, oxide[1]),
            (9.27, .37, 1.35, 1.10, patina[3]),
            (9.64, 1.76, 1.002, 1.097, frosted),
            (11.40, .51, 1.097, 1.096, amber),
            (11.91, .30, 1.31, 1.44, oxide[2]),
            (12.21, .83, 1.48, .469, patina[3]),
        ]:
            brackets.bore((x, -5.12, z), (x, -5.12, z+h), a, ink, 8, b)
        for dx, dy in [(1, 0), (0, 1), (-1, 0), (0, -1)]:
            brackets.bore((x+dx, -5.12+dy, 9.43),
                          (x+1.09*dx, -5.12+1.09*dy, 12.17), .089, oxide[1], 5)
    # A low stone landing with worn brass inlays, two courses below the vault.
    for j in range(6):
        y = -13.83 + 3.92*j
        w = 7.04 - .302*j
        z = .22 + .147*j
        split = [-1.327, 1.912, -.564][j % 3]
        for k, (left, right) in enumerate([(-w, split), (split + .137, w)]):
            apron.prism([
                (left+.21, y-1.91, -.13), (right-.24, y-1.91, -.13),
                (right, y-1.66, -.13), (right, y+1.814, -.13),
                (left+.05, y+1.851, -.13), (left-.072, y-1.62, -.13),
            ], (0., 0., z + .13), limestone[2 + (j+k)%2])
            apron.box((left+right)/2, y-1.72, z+.025, right-left-.54, .183, .059,
                      limestone[4])
        if j < 2:
            for s in (-1., 1.):
                apron.bore((s*2.56, y-.7, z+.118), (0, y+.691, z+.118),
                           .311, patina[5], 7)
    ledge.finish()
    apron.finish()
    brackets.finish()

def trace():
    # The lower trace is etched into its own shallow bed below the datum
    # plaque. The two walking squares east of the fault stay open.
    rock = Work("FloodTrace")
    wave = paint("Iron stain", "98674c")
    quartz = paint("Bright quartz", "e9ca91")
    for i, (x, y, w, d, h) in enumerate([
        (-.5, .2, 7.52, 7.79, 4.62),
        (.05, .68, 6.86, 6.93, 5.69),
        (.46, 1.02, 6.24, 5.74, 6.84),
    ]):
        base = .5*i
        crag(rock, rng, (x, y, base - .67), (w, d, h-base), shale,
             sides=9, rough=.062, tilt=(0., 0.))
    for j in range(3):
        z = 6.327 + .047*j
        for i in range(5):
            a = (i*1.56-3.74, j*1.53-.58+.43*(i%2), z)
            b = ((i+1)*1.56-3.74, j*1.53-.58+.43*((i+1)%2), z)
            rock.bore(a, b, .297, wave, 7)
            rock.bore((a[0], a[1], z+.158), (b[0], b[1], z+.158), .174, quartz, 6)
    rock.finish()

threshold()
trace()
export(MODELS / "northstar_geology" / "adits.glb")
parts.objects["FloodTrace"].hide_set(True)
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE / "adits.blend"), compress=True)
