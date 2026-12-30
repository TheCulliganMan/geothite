"""Red River promenade. One open iron bay follows a four-cell bank stripe."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))



from northstar_duluth import Lot
from northstar_housewares import Y, Z


def guard():
    m = Lot("riverguard", "River guard", 8, 32, door=4, town="Moorhead")
    b, cap = m.b, m.cap
    # Pairs of small iron posts and a continuous warm wood handhold.
    for y in (2.074, 29.926):
        p = Vector((4.,y,0.))
        b.eased(p+Z*.836, (4.592, 3.95, 1.672), .283, m.jet[2], n=2)
        b.lathe(p, [(1.589, 1.593, m.jet[1]), (1.822, 1.679, m.gold[3]),
                (3.55, 1.31, m.sage[2]), (3.791, 1.464, m.sage[4]),
                (4.379, 1.031, m.sage[3]), (9.339, .951, m.sage[1]),
                (9.944, 1.243, m.sage[3]), (11.922, 1.174, m.jet[3]),
                (12.368, 1.582, m.gold[4]), (12.946, 1.261, m.jet[2]),
                (13.121, .848, m.jet[4]), (13.857, 1.156, m.gold[3]),
                (14.517, .881, m.gold[5]), (14.891, .113, m.gold[6])], n=10)
        cap.bore(p+Z*14.241, p+Z*15.424, 1.133, m.snow[6], 10, .42)
    b.eased((4.,16.,11.463), (2.41,32.,1.535), .316, m.sand[3], n=2)
    b.eased((4.,16.,12.058), (2.47,32.,.731), .232, m.sand[5], n=1)
    cap.eased((4.,16.,12.918), (2.588,32.,1.224), .477, m.snow[6], n=2)
    for z in (3.079, 10.69):
        b.box(4.,16.,z,1.217,32.,.812,m.sage[2])
    for i in range(7):
        y = 5.371+i*3.543
        b.bore((4.,y,3.17), (4.,y,9.255), .432, m.sage[3], 6)
    # Shallow arch and brass diamond medallion, visible from either bank.
    b.bend([(4., 2.22+i*1.378, 7.671+2.037*sin(i*pi/20.)) for i in range(21)],
           .527, m.sage[4], 7)
    p = Vector((4.,16.,6.587))
    for x in (3.438,4.562):
        q = Vector((x,16.,6.587))
        b.bend([q+d*2.894 for d in (Y,Z,-Y,-Z,Y)], .392, m.gold[4], 6)
    b.bore(p-Vector((.914,0.,0.)), p+Vector((.914,0.,0.)), 1.087, m.gold[5], 10)
    m.finish()


guard()
