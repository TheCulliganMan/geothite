"""Glass House • Torrout swimming through four blues and the last of the sun."""
from math import cos, pi, sin, tau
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

m = Lot("blueglass", "Four shades of blue • Glass House", 96, 64, 56)
c, b, cap = m.c, m.b, m.cap
navy, rim = m.jet, m.lime


def torrout():
    # Soldered portrait at the glazier's. Four shades of blue for Torrout,
    # then amber at sunset. The strong bow-fin is one continuous membrane.
    x,y,z = 25.15,7.29,25.74
    p = Vector((x,y,z))
    r = 16.853
    b.lathe(p,[(0.,r+1.683,navy[1]),(.776,r+1.772,navy[3]),(1.316,r+1.127,m.gold[3]),
               (1.48,r+.39,navy[1]),(1.586,r,navy[2])],48,-Y)
    b.hoop(p-Y*1.28,r+.742,.463,m.gold[4],Y,n=44)
    def pie(pts,ink,level,stroke=.139,wire=None):
        front = y-1.641-level*.353
        b.relief([(x+u,z+v) for u,v in pts],front+.076,.127,ink)
        if stroke:
            b.bend([(x+u,front-.074,z+v) for u,v in pts+pts[:1]],stroke,wire or navy[1],5)

    def disk(u,v,a,ink,level,wire=navy[1]):
        pie([(u+a*cos(t*tau/24),v+a*sin(t*tau/24)) for t in range(24)],ink,level,.186,wire)
    def pt(a,t=1.):
        return (r*t*cos(a),r*t*sin(a))
    for i in range(28):
        a = i*tau/28
        q = a+tau/28
        sheet = (m.cream,m.warm,c.sun[5]) if i<14 else (m.pane[4],m.glaze[4],m.sea)
        pie([(0.,0.),pt(a),pt(q)],sheet[i%3],0,.163)
        pie([pt(a),pt(q),pt(q,.889),pt(a,.889)],m.glaze[3+i%4],1,.145)
    disk(-5.56,8.67,3.536,c.lit,2,m.gold[4])
    # Squared fork and the raised dorsal, joined to the cobalt back.
    pie([(6.017,4.662),(3.749,9.728),(6.146,13.523),(13.319,7.048),
         (11.136,4.172)],m.pane[2],3,.261,m.gold[4])
    pie([(6.608,6.684),(5.725,10.663),(6.451,12.461),(12.189,7.031),
         (10.026,6.62)],m.pane[4],4)
    pie([(-6.04,3.202),(-1.878,9.173),(2.914,8.097),(1.741,4.027),
         (2.949,1.078)],m.glaze[2],3,.283,m.gold[5])
    pie([(-10.118,-2.975),(-4.467,-5.633),(4.462,-2.413),(9.288,-2.114),
         (8.345,-7.151),(5.313,-11.652),(1.222,-14.48),(-4.254,-13.129),
         (-8.787,-9.426)],m.pane[2],4,.368,m.gold[4])
    pie([(-7.638,-4.215),(6.706,-3.236),(6.056,-7.208),(3.452,-11.117),
         (.941,-12.586),(-4.374,-10.638)],m.sea,5,.211)
    for j in range(3):
        b.bore((x-2.+j*2.,y-3.712,z-4.1),(x-.318+j*1.676,y-3.712,z-12.033+j*.597),
               .196,navy[2],5)
    pie([(-13.716,-.097),(-12.713,3.156),(-9.074,5.624),(-4.216,6.018),
         (1.989,4.23),(5.151,3.414),(6.794,7.511),(11.722,6.304),
         (11.491,1.113),(9.332,-3.166),(4.618,-6.077),(-3.524,-7.576),
         (-10.241,-5.529),(-13.321,-3.063)],m.pane[3],6,.363)
    pie([(-13.326,-1.134),(-8.476,-2.694),(-3.361,-4.096),(5.277,-3.656),
         (9.193,-2.718),(4.624,-6.059),(-3.224,-7.442),(-10.08,-5.486),
         (-12.975,-3.051)],c.ivory[6],7)
    pie([(-4.311,5.962),(-2.546,3.547),(-2.502,-2.261),(-5.638,-5.463),
         (-2.463,-5.85),(.058,-2.131),(-.339,3.166)],m.glaze[6],8)
    for u,v in ((2.577,1.666),(6.664,1.868),(9.447,3.61)):
        pie([(u-1.,v+.446),(u+.294,v+1.291),(u+1.,v-.916),
             (u-.694,v-1.553)],m.cream,8)
    pie([(-3.338,-1.617),(1.099,-1.851),(5.134,-7.561),(1.237,-7.597),
         (-2.527,-4.851)],m.glaze[2],9,.226,m.gold[5])
    disk(-8.71,1.941,2.346,c.ivory[6],8)
    disk(-9.279,1.813,1.388,navy[0],9)
    disk(-9.849,2.549,.396,c.cream,10,c.cream)
    b.bend([(x-13.383,y-4.68,z-1.066),(x-11.284,y-4.68,z-1.646),
            (x-10.004,y-4.68,z-1.274)],.242,navy[1])


def vault():
    # Glazed barrel roof over the window workshop.
    def section(i,t):
        a = pi*(1.-i/20)
        return Vector((25.15+cos(a)*(21.67+t),0.,26.17+sin(a)*(21.67+t)))
    profile = [(4.229,4.621),(46.071,4.621)]
    profile += [(p.x,p.z) for p in [section(i,-.767) for i in range(20,-1,-1)]]
    b.relief(profile,58.782,51.254,navy[2])
    for i in range(20):
        p,q = section(i,0.),section(i+1,0.)
        path = [p+Y*5.865, q+Y*5.865, q+Y*60.836, p+Y*60.836]
        b.prism(path,((q-p).cross(Y)).normalized()*.516,m.pane[2+i%2])
        if 4<=i<16:
            cap.prism([h+Z*.688 for h in path],Z*1.168,m.snow[6])
        if i%2==0:
            b.bore(p+Y*5.86,p+Y*60.867,.636,navy[4],7)
    for j in range(8):
        y = 5.938+j*7.825
        b.bend([section(i,.474)+Y*y for i in range(21)],
               .938 if j in (0,7) else .528, rim[5] if not j else navy[5],7)
    for x in (3.432,46.868):
        b.eased((x,6.799,16.934),(2.704,2.818,23.437),.352,rim[4])
        b.eased((x,6.799,26.781),(3.477,3.395,2.471),.293,rim[5],n=2)
    for z,h in ((.038,4.961),(4.789,1.847)):
        b.eased((25.15,32.957,z+h*.5),(46.831,55.36,h),.73,rim[2 if not int(z) else 5])
    for y in (15.,27.,39.,51.):
        rotate(b,-pi/2,(4.229,y,0.))
        panes(b,0.,-.052,8.1,8.752,13.73,rim,True,False)
        rotate(b)
    torrout()


def kiln():
    for x,y in ((72.,44.),(81.795,44.)):
        p = Vector((x,y,37.817))
        b.lathe(p,[(0.,3.719,navy[1]),(4.7,3.721,navy[3]),(5.185,2.458,m.gold[3]),
                   (14.264,2.321,navy[4]),(14.625,2.881,m.gold[4]),(15.67,2.771,navy[3]),
                   (15.771,1.816,navy[1]),(15.521,1.726,navy[0])],14)
        for i in range(3):
            b.hoop(p+Z*(7.88+i*2.135),2.319,.23,navy[5],n=14,sides=6)


body = (39.434,12.47,90.131,58.621)
m.shell(body,34.691,m.sand,trim=navy)
m.returns(body,[8.063],navy,spacing=13.,h=14.316,w=8.62,arch=True)
m.hip((36.79,10.159,92.824,61.36),35.5,8.614,m.glaze,trim=navy)
m.door_at(12.371,paint=m.blue,trim=navy,glass=m.sea)
m.shed((45.6,4.118,66.574,12.62),28.656,3.912,m.glaze)
for x in (71.,78.59,86.18):
    panes(b,x,11.944,7.841,5.534,13.161,navy,False,True)
    for j,glass in enumerate((m.sea,m.warm,m.glaze[6])):
        b.relief([(x,9.94+j*3.913),(x+1.161,11.944+j*3.913),
                  (x,13.89+j*3.913),(x-1.161,11.944+j*3.913)],10.414,.271,glass)
for x in (65.919,89.789):
    lamp(b,m,x,11.513,19.621)
nameboard(b,m,"GLASS",77.48,10.343,30.162,.988,navy[2])
vault()
kiln()
m.finish()
