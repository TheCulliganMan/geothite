"""The player’s first front door. Two knocks, a warm kitchen and two unequal red roofs."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Winona • Home before supper")
c=HousePaint()

from northstar_districts import District, courses, faces, lamp, nameboard, outline, seamed_roof, shopdoor
from northstar_farmstead import brace, casting, star
from northstar_navigation import panes, rotate
from northstar_yard import exhibit

m=District(c)
tin=m.tin
snow=m.snow
lime=m.lime
milk=m.milk

from northstar_art import blade, ramp
from northstar_pitched import hip, pitch, ridge
from northstar_winona import FRONT, ROOF, WALL, dormer, fanlight, flowers, flue, porch

from northstar_districts import clapboards
from northstar_carving import oval

b=Joinery("Home",c)
s=Joinery("HomeSnow",c)
v=Joinery("HomeBloom",c)
red=ramp("Clay shingle","41182a 6c1d27 912528 b8312f c4422f dd5441 f57654",.893)
cedar=ramp("Cedar siding","53272a 764034 94503a ae6042 c8794f dc8e5f eea572",.913)
sill=(2.535,6.781,61.482,60.167)
courses(b,m,sill,.016,3.013,lime,row=1.48,step=6.151,seed=99)
outline(b,s,sill,2.243,.829,m.ledge[5],over=.48)
clapboards(b,m,(2.937,9.073,39.898,59.537),3.036,22.263,milk,c.walnut,2.393)
clapboards(b,m,(39.913,11.928,60.874,59.529),3.036,21.18,cedar,c.walnut,2.499)
# The low wing joins into a copper valley under the main gable.
b.eased((39.756,32.1,24.086),(2.387,52.716,2.138),.427,c.walnut[2])
b.bore((39.586,5.72,24.782),(39.586,62.484,24.362),.701,c.gold[3],10)
for j,(l,r,y,edge,high,wood) in enumerate((
        (.96,40.64,1.772,26.,40.96,milk),(39.04,63.04,5.806,24.64,34.,cedar))):
    x=.5*(l+r)
    front=y+2.862
    back=60.041
    peak=Vector((x,y,high))
    run=Y*(62.08-y)
    def height(at):
        return high-(high-edge)*abs(at-x)/(x-l)
    b.relief([(l+.351,edge-1.891),(r-.351,edge-1.891),(x,high-.193)],back,back-front,wood[4])
    for k in range(1,16):
        u=l+k*(r-l)/16.
        h=height(u)-edge
        if h>1.463:b.box(u,front-.062,edge+(h-1.)*.5,.218,.361,h-.137,wood[5])
    b.eased((x,front+.438,edge-1.12),(r-l-1.383,8.113,1.941),.173,c.walnut[3])
    b.eased((x,front-.723,edge-.142),(r-l-1.121,2.862,.651),.221,m.wheat[5])
    # Fresh snow follows every shingle, including the narrow valley.
    for sign in (-1,1):
        e=Vector((l if sign<0 else r,y,edge))
        corners=(e+run,e,peak+run,peak) if sign<0 else (e,e+run,peak,peak+run)
        pitch(b,s,m,*corners,red,c.walnut,w=4.561,h=3.337,seed=39+j+sign*3)
        for q in (Vector((0,.142,-.633)),run+Z*(-.655)):
            brace(b,e+q,peak+q,1.653,1.266,c.walnut[3])
            brace(b,e+q+Z*.44-Y*.382,peak+q+Z*.44-Y*.382,.599,.774,m.wheat[5])
        # Two short knee braces beneath each rake.
        u=x+sign*(x-l-.991)
        brace(b,(u,front-.753,edge-1.),(u-sign*3.721,front-.753,edge+.843),
              1.144,1.352,c.walnut[3])
        # The timber eaves have recessed purlin tails at both ends.
        for k in range(1,4):
            u=x+sign*(x-l)*k*.233
            z=height(u)-1.462
            b.box(u,front-1.003,z,1.074,2.56,.856,c.walnut[2])
    ridge(b,s,m,peak,peak+run,red,.681)
# Flashed chimney and the outside return at the kitchen.
flue(b,s,m,31.663,45.541,31.331,41.737,m.brick)
for side,x,y,length in [(1,60.951,12.,47.),(-1,2.959,59.537,50.386)]:
    rotate(b,side*pi/2,(x,y,0.))
    for i in range(3):
        panes(b,(i+.524)*length/3,0.,7.458,8.838,10.86,milk,i==1,False)
    rotate(b)
rotate(b,pi,(60.81,59.621,0.))
for i,x in enumerate((9.33,29.75,46.642)):
    panes(b,x,0.,7.312,9.638,11.437,milk,i==0,False)
rotate(b)

# Faceted eight-ray sun, carved into a round cherrywood escutcheon.
p=Vector((20.8,3.291,32.))
b.lathe(p,[(-1.637,5.537,c.walnut[1]),(-.246,5.616,c.walnut[3]),(-.11,5.441,m.wheat[4]),
           (.074,5.176,c.walnut[2]),(.123,4.982,red[2]),(.176,4.858,red[3])],32,axis=-Y)
for i in range(8):
    a=i*pi*.25
    v0=X*cos(a)+Z*sin(a)
    t=X*(-sin(a))+Z*cos(a)
    tip=p+v0*4.794-Y*.29
    high=p+v0*1.661-Y*1.322
    for sign in (-1,1):
        q=p+(v0*cos(pi/8)+t*sin(pi/8)*sign)*2.48-Y*.457
        loop=[high,tip,q]
        b.panel(loop if sign>0 else loop[::-1],c.gold[5 if sign>0 else 3])
        b.bore(q,tip,.113,c.gold[4],5)
b.lathe(p-Y*.418,[(0.,2.041,c.gold[4]),(.667,2.086,c.gold[5]),(1.201,1.831,c.gold[6]),
                  (1.433,1.311,m.wheat[5]),(1.541,.434,m.wheat[6])],24,axis=-Y)

# Cream gingerbread vents beneath the shorter gable.
for k,w in enumerate((6.973,5.217,3.011)):
    b.front((51.041,8.397,26.118+k*1.215),(w,.651,.941),.275,c.walnut[1])
    b.eased((51.041,7.969,26.228+k*1.215),(w+.312,1.044,.364),.14,milk[4])
# An inset red front door with leaded panes, kick plate and a two-piece knocker.
x=24.
b.front((x,8.775,12.57),(15.717,2.576,21.694),.772,milk[5])
b.front((x,7.292,12.311),(13.162,1.142,20.136),.516,c.walnut[2])
b.front((x,6.67,12.041),(11.985,.783,18.957),.301,c.walnut[0])
b.front((x,6.344,12.008),(11.263,.632,18.522),.162,m.red[3])
b.front((x,5.992,15.862),(8.726,.271,7.932),.351,c.walnut[2])
for sign in (-1,1):
    for i in range(2):
        b.box(x+sign*1.931,5.821,14.168+i*3.441,3.559,.279,3.107,
              m.pane[3+i] if sign>0 else m.pane[4+i])
    b.front((x+sign*2.69,5.93,6.347),(4.142,.464,5.268),.307,m.red[2])
    b.front((x+sign*2.69,5.723,6.347),(3.547,.258,4.511),.181,m.red[4])
    b.box(x+sign*7.291,7.465,12.967,1.177,2.415,20.277,c.walnut[4])
    b.box(x+sign*7.318,7.286,3.829,1.714,2.459,3.19,milk[4])
b.eased((x,7.05,22.52),(16.572,3.331,1.262),.38,m.wheat[5])
b.front((x,5.863,3.396),(10.772,.374,.812),.172,c.gold[4])
b.front((x+4.521,5.835,9.197),(1.461,.384,3.733),.423,c.walnut[2])
b.knob((x+4.526,5.41,9.586),.584,c.gold)
b.front((x,5.711,10.608),(2.461,.565,3.296),1.111,c.gold[3])
b.hoop((x,5.157,10.298),1.018,.208,c.gold[5],axis=Y,n=16)
b.bore((x-.533,5.139,11.343),(x+.533,5.139,11.343),.358,c.gold[4],10)
b.bore((x,5.694,9.263),(x,5.217,9.263),.366,c.gold[2],12,.272)
for i in range(3):
    b.eased((x,2.482+1.341*i,.447+.839*i),(16.442-i,4.542,.894),.319,m.ledge[4+i])
for x in (17.049,30.959):
    brace(b,(x,5.116,23.014),(x,6.941,19.311),.729,1.186,c.walnut[3])
lamp(b,m,34.49,8.573,15.96)
# Café curtains and kitchen plants at the two lit windows.
for j,(x,y,w,z) in enumerate(((9.636,8.512,8.404,8.319),(50.454,11.232,13.398,7.54))):
    panes(b,x,y,z,w,11.358,milk,True,False)
    b.eased((x,y-1.309,z+11.934),(w+2.572,2.183,1.147),.31,c.walnut[4])
    for i in range(10):
        a=x-.5*w+(i+.5)*w/10.
        h=1.673+.771*abs(i-4.5)/4.5
        b.front((a,y-1.492,z+11.511-.5*h),(w*.101,.387,h),.311,
                milk[5] if i%2 else red[4],2)
    flowers(b,s,v,m,x,y-4.706,z-4.482,w+2.87,c.walnut,94+j)
    for k in (-1,1):
        u=x+k*(w+2.87)*.342
        b.box(u,y-2.985,z-5.387,1.042,4.859,.93,c.walnut[2])
        b.bore((u,y-4.662,z-6.058),(u,y-1.149,z-7.147),.387,c.walnut[2],6)
    if j:
        for k in (-1,1):
            for i in range(2):
                u=x+k*(w*.5+1.556+1.112*i)
                b.box(u,y-.381,z+5.699,.922,1.032,11.869,red[3+i])
            for dz in (1.742,9.279):
                b.box(x+k*(w*.5+2.086),y-.931,z+dz,2.416,.343,.657,red[2])
# Copper spout at the joint empties into the little rain barrel.
b.bend([(39.586,6.106,24.785),(39.584,6.104,22.641),(39.551,7.242,20.282),
        (39.51,7.242,11.169),(38.651,5.167,9.177)],.561,c.gold[3],9)
for z in (13.461,18.077):
    b.bore((39.513,7.242,z),(39.513,7.242,z+.613),.729,c.walnut[3],9)
    b.box(39.514,8.305,z+.293,.754,1.979,.414,c.walnut[2])
b.lathe((38.113,4.947,.075),[(0.,2.744,c.oak[3]),(.481,2.883,c.iron[3]),
        (.898,3.047,c.oak[4]),(3.427,3.356,c.oak[3]),(5.887,3.221,c.oak[4]),
        (6.376,3.187,c.iron[2]),(7.118,3.051,c.oak[3]),(7.305,2.843,c.oak[5]),
        (7.314,2.635,c.walnut[2]),(6.807,2.651,m.pane[3])],16,smooth=False)
for j in range(16):
    d=ray(tau*(j+.5)/16)
    root=Vector((38.113,4.947,.075))
    b.bend([root+d*r+Z*z for z,r in ((.932,2.982),(3.421,3.281),(5.881,3.174))],
           .058,c.walnut[2],5)
s.eased((38.114,4.949,7.347),(6.211,6.211,1.008),2.973,snow[5],n=5)

for piece in (b,s,v):piece.finish()
export(MODELS/"northstar_furnishings"/"sunporch.glb")
exhibit(scene,source,studio,c,"sunporch",camera=(78.,-111.,61.),focus=(32.,23.,18.861),
        width=1320,height=993,lens=59,samples=18,snow_camera=(-30.,-104.,87.),
        summer_only=("HomeBloom",))
