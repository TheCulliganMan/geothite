"""Music House • a lyre in the gable and a keyboard under the recital windows."""
from math import atan2, cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))


from northstar_art import bead, blade, ray
from northstar_districts import awning, courses, faces, lamp, nameboard, outline, seamed_roof
from northstar_duluth import Lot
from northstar_farmstead import brace, casting, star
from northstar_housewares import Joinery, X, Y, Z
from northstar_navigation import panes, rotate

m = Lot("pianohouse", "The duet on the hill", 96, 64, 56)
b, cap, c = m.b, m.cap, m.c
cream, black, ox, brass = m.milk, m.jet, m.plum, m.gold


def keyboard():
    # Two octaves. The shaded keys reach from the wall over the light ones.
    x0 = 11.666
    y, z = 5.138, 26.015
    key = 2.321
    b.eased((x0+7*key,10.133,z-.179),(14*key+2.391,10.579,1.941),.514,black[1])
    b.front((x0+7*key,y+.181,z-.496),(14*key+3.169,.984,1.449),.446,brass[4])
    for i in range(14):
        x = x0+key*(i+.5)
        b.eased((x,9.696,z+.793),(key-.151,9.347,.97),.165,c.ivory[6],n=2)
        if i%7 not in (2,6):
            b.eased((x+key*.5,11.36,z+1.547),(key*.637,6.191,1.075),.187,black[0],n=2)
    cap.eased((x0+7*key,12.317,z+2.223),(14*key+1.211,6.328,1.263),.576,m.snow[5])
    for x in (x0-.713,x0+14*key+.713):
        b.front((x,9.582,z+.513),(1.347,10.137,2.971),.381,ox[2])
        b.bend([(x,5.474,z-.591),(x,7.524,z-2.554),(x,11.252,z-3.153),
                (x,13.437,z-7.011)],.477,brass[4])


def lyre(x,y,z):
    b.lathe((x,y,z),[(0,8.732,cream[2]),(1.42,8.798,brass[4]),
              (1.736,7.919,brass[5]),(1.896,7.661,ox[2])],32,-Y)
    b.hoop((x,y-2.024,z),7.312,.217,brass[4],axis=Y,n=28)
    for d in (-1,1):
        path=[(x+d*u,y-2.817,z+v) for u,v in (
             (0.,-4.457),(2.477,-4.141),(4.144,-2.786),(4.564,-1.017),
             (3.993,1.327),(4.152,3.218),(5.051,3.84),(5.108,3.095))]
        b.bend(path,.68,brass[4],9)
        b.bend([Vector(r)-Y*.59+Z*.155 for r in path],.175,brass[6],6)
        b.hoop(path[-1],.538,.291,brass[5],axis=Y,n=12)
    for j in range(-2,3):
        xj=x+j*1.113
        b.bore((xj,y-2.561,z-4.357),(xj,y-2.561,z+3.665),.128,m.cream,6)
        b.bore((xj,y-2.35,z+3.665),(xj,y-3.322,z+3.665),.308,brass[4],7)
    b.bore((x-4.323,y-2.596,z+3.151),(x+4.323,y-2.596,z+3.151),.466,brass[4],9)
    b.eased((x,y-2.607,z-5.171),(5.975,1.343,1.247),.311,brass[5])


def bay():
    # Oriel supported by two scrolled console brackets.
    lower = [(68.233,14.17),(72.217,7.737),(84.134,7.737),(88.162,14.17)]
    for z,h,paint in ((4.683,1.63,cream[3]),(6.047,18.849,ox[2]),
                      (23.88,1.38,cream[5]),(25.122,1.579,black[3])):
        b.prism([(x,y,z) for x,y in lower],Z*h,paint)
    for j,(a,q) in enumerate(zip(lower,lower[1:])):
        dx,dy = q[0]-a[0],q[1]-a[1]
        rotate(b,atan2(dy,dx),(*a,0.))
        w = (dx*dx+dy*dy)**.5
        panes(b,w*.5,-.019,8.272,w-2.295,12.623,cream,j!=0,False)
    rotate(b)
    m.shed((67.531,5.933,89.113,17.394),29.728,3.12,black,cream)
    for x in (71.237,84.736):
        b.bend([(x,8.113,5.366),(x,8.859,3.626),(x,11.019,3.24),(x,14.111,1.05)],
               .734,ox[2],8)


rect = (6.,14.,90.5,58.248)
m.shell(rect,37.915,m.brick,trim=cream)
m.returns(rect,[8.317],cream,spacing=13.16,h=16.142,w=9.25,arch=True)
m.hip((3.236,10.27,93.068,61.19),38.925,15.271,black,ridge=(.5,.081),trim=cream)
m.stack(80.,41.,42.,57.,m.plum)
m.cornice(rect,37.68,cream)
m.door_at(13.626,paint=ox,trim=cream,glass=m.warm)
for x in (46.223,65.782):
    lamp(b,m,x,13.538,19.184,brass)
for x in (17.811,27.837,37.864):
    panes(b,x,13.667,7.453,7.617,11.513,cream,True,True)
    b.front((x,13.682,31.27),(8.628,1.856,6.594),.838,cream[3])
    for s in (-1,1):
        b.front((x+s*1.964,12.641,31.27),(3.458,.853,5.622),.439,m.pane[4])
keyboard()
bay()
seamed_roof(b,cap,m,(3.238,7.569,53.312,49.268),39.677,22.314,ox,cream,bays=9)
lyre(28.275,8.347,48.163)
for x in (11.951,44.599):
    star(b,(x,8.338,42.572),2.761,brass)
m.shed((45.824,4.,66.322,14.485),29.19,3.161,ox,cream)
outline(b,cap,(47.872,13.688,89.8,15.167),30.572,.913,cream[5],.26)
for j in range(12):
    b.box(49.+j*3.497,13.418,33.111,2.917,1.399,3.343,cream[3+j%2])
for x in (49.623,62.631):
    b.bore((x,5.144,25.845),(x,13.798,21.174),.339,brass[5],7)
m.finish()
