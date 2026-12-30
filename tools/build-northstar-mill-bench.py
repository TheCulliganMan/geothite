"""Cast iron park benches in the four Minneapolis sidewalk recesses."""
from math import cos, pi, sin
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_duluth import Lot
from northstar_farmstead import star
from northstar_housewares import X, Y, Z


m = Lot("millbench", "Mill district seating", 32, 16, door=16, town="Minneapolis")
b, cap = m.b, m.cap
iron, oak = m.jet, m.sand

# A dished seat and raked back. Front faces south, entirely on the curb.
for i, (y, z) in enumerate(((4.37, 7.24), (6.09, 7.026), (7.81, 6.941),
                             (9.53, 7.083), (11.142, 7.387))):
    b.eased((16., y, z), (27.12, 1.617, .927), .232, oak[3+i%2], n=2)
    for x in (4., 28.):
        b.bore((x, y, z+.413), (x, y, z+.533), .207, m.gold[2], 6)
for i in range(4):
    y, z = 11.476+i*.384, 8.944+i*2.051
    b.eased((16., y, z), (27.216, 1.145, 1.941), .248, oak[3+i%2], n=2)
    for x in (4., 28.):
        b.bore((x, y-.682, z), (x, y-.513, z), .225, iron[3], 7)
b.eased((16., 13.019, 16.407), (28.121, 1.774, 1.173), .414, iron[3], n=2)
b.eased((16., 3.774, 6.655), (27.317, 1.053, 1.106), .258, iron[2], n=2)
b.bore((3.363, 9.336, 3.06), (28.637, 9.336, 3.06), .484, iron[2], 8)

# Cast scrolls on both ends and a brass North Star on the center board.
for x, outward in ((2.695, -1), (29.305, 1)):
    for y, sign in ((3.799, 1), (11.765, -1)):
        b.eased((x, y, .415), (2.583, 2.234, .827), .253, iron[2], n=2)
        b.bend([(x, y, .411), (x, y+.477*sign, 2.741),
                (x, y+1.47*sign, 5.454), (x, y+2.1*sign, 6.491)],
               .643, iron[3], 8)
    b.bend([(x, 3.511, 6.71), (x, 7.77, 6.191), (x, 11.513, 6.873),
            (x, 12.454, 11.427), (x, 13.253, 16.65)], .801, iron[3], 8)
    arm = [(x, 5.126+1.687*cos(a), 9.314+1.597*sin(a))
           for a in (pi*(1.083-i*.093) for i in range(8))]
    b.bend([(x, 4.747, 6.487), (x, 3.659, 8.139), *arm, (x, 7.691, 11.119),
            (x, 12.443, 10.766)], .543, iron[4], 8)
    b.bore((x, 5.126, 9.226), (x+outward*.839, 5.126, 9.226), .642, m.gold[4], 9)
    b.bend([(x, 5.126, 9.226), (x, 5.97, 9.151), (x, 6.432, 10.776)],
           .357, iron[3], 7)
    b.bend([(x, 4.33, 2.731), (x, 8.031, 3.177), (x, 11.273, 2.562)],
           .417, iron[3], 7)
    cap.eased((x, 8.334, 11.799), (1.417, 7.989, 1.121), .55, m.snow[6], n=2)
b.bore((16., 11.222, 13.343), (16., 12.047, 13.343), 2.017, iron[3], 12)
star(b, (16., 11.198, 13.343), 1.707, m.gold)
cap.eased((16., 12.974, 17.439), (28.153, 1.842, 1.262), .613, m.snow[6], n=2)
cap.eased((16., 7.967, 7.966), (26.537, 7.832, 1.496), .708, m.snow[5], n=2)
cap.eased((10.822, 9.474, 8.67), (15.914, 4.625, 1.267), .612, m.snow[6], n=2)
m.finish()
