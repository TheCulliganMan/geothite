"""Canal Park suppliers • riveted brass gauges, freight trunk and rope locker."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Lake Superior • Dock supplies")
c=HousePaint()


def platform(b):
    o,w=c.oak,c.walnut
    b.eased((0,0,.879),(30.742,12.434,1.741),.617,w[2])
    b.eased((0,0,3.897),(30.183,11.79,5.213),.59,w[3])
    for i in range(4):
        b.drawer((i-1.5)*7.363,-5.974,3.898,7.079,4.388,c.juniper if i%2 else c.sky)
    for z,d,h,ink in [(1.256,13.312,.451,c.gold[4]),(6.164,13.12,.548,w[2]),
                      (6.833,13.656,.836,o[3]),(7.311,13.419,.268,o[5])]:
        b.eased((0,0,z),(31.517,d,h),.618,ink)


def cargo():
    b=Joinery("Cargo",c)
    platform(b)
    w,g=c.walnut,c.gold
    b.eased((0,0,12.588),(27.89,11.168,10.274),.269,w[1])
    for i in range(5):
        b.eased((0,0,8.604+i*2.01),(28.031,11.41,1.967),.372,c.ash[3+i%2])
    for h in [7.997,14.638,17.174]:
        b.eased((0,0,h),(28.67,11.936,1.213),.413,w[4])
        b.box(0,-5.962,h+.321,27.874,.153,.162,c.oak[4])
    for s in [-1,1]:
        x=s*10.773
        b.eased((x,0,12.741),(2.055,12.451,10.635),.321,c.iron[2])
        b.eased((x,0,17.478),(2.277,12.517,1.316),.244,g[4])
        for h in [8.517,10.714,13.258,15.924]:
            b.knob((x,-6.236,h),.309,g)
        for z in [8.372,16.91]:
            b.eased((s*13.241,-4.821,z),(2.545,2.608,1.992),.345,g[3])
        b.box(s*13.934,0,13.147,.571,5.363,2.953,w[2])
        b.bend([(s*x,y,z) for x,y,z in [(14.241,-1.892,13.732),(15.228,-1.661,13.416),
                (15.287,-1.207,12.116),(15.287,1.207,12.116),(15.228,1.661,13.416),
                (14.241,1.892,13.732)]],.244,g[4])
    b.front((0,-6.063,12.41),(10.383,.449,7.712),.327,c.paper[4])
    b.front((0,-6.337,14.701),(9.664,.173,1.665),.326,c.red[3])
    b.front((-2.655,-6.339,11.216),(3.189,.163,3.495),.231,c.teal[3])
    b.relief([(-3.971,10.751),(-2.471,12.287),(-1.439,10.751)],-6.457,.173,c.ivory[5])
    for j in range(3):
        b.box(1.829-.38*(j%2),-6.434,12.014-j*.767,4.151-.652*(j%2),.209,.381,c.iron[3])
    for j in range(4):
        y=(j-1.5)*2.516
        b.box(0,y,17.826,19.439,2.432,.482,c.ash[5-j%2])
    b.finish()


def gauges():
    b=Joinery("Gauges",c)
    platform(b)
    j,g=c.juniper,c.gold
    b.front((0,3.077,14.949),(30.428,4.098,15.003),1.857,j[1])
    b.front((0,1.007,14.869),(29.334,.643,13.941),1.353,j[3])
    for s in [-1,1]:
        x=s*7.31
        p=Vector((x,1.019,14.828))
        u=Vector((0,-1,.24)).normalized()
        b.lathe(p,[(0,5.94,c.iron[1]),(2.88,6.266,c.iron[2]),(3.218,6.614,g[3]),
                    (4.094,6.519,g[4]),(4.386,6.12,g[5]),(4.49,5.772,c.iron[2]),
                    (4.287,5.564,c.ivory[5])],32,u)
        v=u.cross(X)
        f=p+u*4.319
        def radial(angle):
            return sin(angle)*X+cos(angle)*v
        for i in range(25):
            a=(i-12)*.186
            r=radial(a)
            b.bore(f+r*5.176,f+r*(4.032 if i%4==0 else 4.617),
                   .168 if i%4==0 else .092,c.red[4] if i>19 else j[1],6)
        b.bend([f+radial(a*.186)*5.257 for a in range(8,13)],.151,c.red[4])
        r=radial(s*-.909+.231)
        b.bore(f+u*.12-r*1.258,f+u*.12+r*4.214,.476,c.red[3],7,.067)
        b.lathe(f+u*.27,[(0,.904,g[1]),(.38,.919,g[4]),(.632,.614,g[5])],14,u)
        b.eased((x,-4.478,7.823),(7.164,2.361,.746),.184,c.iron[2])
        for k in range(4):
            b.eased((x+(k-1.5)*1.525,-4.478,8.338),(1.098,1.312,.397),
                    .198,[c.sun[4],c.cool,c.red[3],c.cream][k])
    b.finish()


def locker():
    b=Joinery("Locker",c)
    platform(b)
    j,g=c.sky,c.gold
    b.eased((0,2.321,14.985),(30.196,7.988,15.074),.828,j[1])
    b.eased((0,.68,22.369),(31.717,12.604,1.029),.531,j[3])
    b.eased((0,.68,22.916),(31.676,12.398,.345),.528,c.oak[5])
    for k in range(3):
        x=-7.288
        z=10.031+4.719*k
        b.front((x,-1.796,z),(13.441,1.466,4.297),.387,j[3])
        b.front((x,-2.654,z),(12.611,.399,3.471),.318,j[4])
        b.front((x-3.751,-2.906,z),(3.422,.321,1.802),.218,g[4])
        b.box(x-3.751,-3.082,z,2.942,.113,1.298,c.paper[4])
        b.box(x-3.814,-3.176,z,2.377,.126,.433,j[2])
        b.bend([(x+u,v,z) for u,v in [(-.839,-2.893),(-.78,-3.927),(-.53,-4.123),
                 (3.744,-4.123),(4.175,-3.961),(4.211,-2.894)]],.316,g[4])
    b.front((7.254,-1.717,14.884),(13.734,.747,13.965),.378,c.teal[3])
    b.front((7.254,-2.173,14.886),(12.645,.381,12.99),.372,c.teal[2])
    for k in range(4):
        b.hoop((7.212,-2.998-k*.838,14.942),4.016+.476*(k%2),.516,c.oak[4+k%2],Y,25,8)
    for s in [-1,1]:
        b.eased((7.227,-4.342,14.93+s*4.27),(2.046,4.692,2.081),.471,c.red[3])
        b.knob((7.227,-6.712,14.93+s*4.27),.463)
    b.bend([(11.256,-5.522,13.085),(10.331,-6.461,10.299),(11.577,-6.343,8.167)],
           .447,c.oak[5],7)
    b.finish()


cargo()
gauges()
locker()
export(MODELS/"northstar_furnishings"/"ports.glb")
room_studio(scene,source,studio,c,"ports",[("Cargo",-32,0,0),("Gauges",0,0,0),("Locker",32,0,0)],
            camera=(18,-119,66),focus=(0,0,11.177),lens=44,depth=72,back=16,wall=52)
