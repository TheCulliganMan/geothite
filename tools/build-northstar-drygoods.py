"""Hand-sewn Duluth packs, tartans, stamped post, paraffin lanterns and cedar trunks."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("North Star Goods • Portage")
c=HousePaint()


def rucksack():
    b=Joinery("storePack",c)
    j,g,w=c.juniper,c.gold,c.walnut
    b.cushion((0,0,3.764),9.768,6.992,7.43,j[3],j[2])
    b.cushion((0,0,6.839),10.32,7.502,2.214,j[4],j[5])
    b.front((0,-3.442,6.034),(8.869,.727,3.365),1.172,j[4])
    b.bend([(-1.753,0,7.696),(-1.65,0,8.865),(-1.191,0,9.213),
            (1.191,0,9.213),(1.65,0,8.865),(1.753,0,7.696)],.288,w[4])
    for s in [-1,1]:
        x=s*2.687
        b.eased((s*4.941,-.448,2.68),(2.517,4.64,4.922),.919,j[2])
        b.eased((s*4.976,-.452,4.623),(2.633,4.832,1.431),.973,j[4])
        b.box(s*4.954,-2.882,4.472,.994,.221,1.374,w[4])
        b.knob((s*4.954,-3.019,4.46),.32,g)
        b.front((x,-3.906,5.231),(1.048,.313,4.095),.368,w[4])
        b.bend([(x,-3.961,7.157),(x,-2.757,7.948),(x,2.47,7.918),
                (x,4.494,6.52),(x,4.602,2.368),(x,2.821,1.056)],.404,w[3],8)
        b.front((x,-4.147,4.86),(1.413,.364,1.44),.222,g[4])
        b.box(x,-4.376,4.843,.939,.153,.993,w[3])
        b.knob((x,-4.463,5.114),.172,g)
        for z in [3.781,4.14,6.054,6.441]:
            b.bore((x,-4.019,z),(x,-4.099,z),.088,w[1],6)
    b.front((0,-3.424,2.423),(4.479,1.794,3.738),.747,j[2])
    b.front((0,-4.361,2.799),(4.047,.421,1.874),.433,j[3])
    b.relief([(-.962,3.084),(0,2.043),(.962,3.084),(0,4.008)],-4.55,.267,c.oak[4])
    for x in [-.26,.26]:
        b.box(x,-4.856,3.004,.221,.128,.716,w[3])
    b.finish()


def rolls():
    b=Joinery("storeRolls",c)
    for i,(x,z) in enumerate([(-2.871,2.774),(2.871,2.774),(0,7.489)]):
        a=[c.red,c.iris,c.sky][i]
        p=Vector((x,4.446,z))
        b.lathe(p,[(0,2.369,a[3]),(.282,2.742,a[4]),
                   (8.635,2.742,a[3]),(8.924,2.369,a[5])],16,-Y)
        for y in [-2.758,2.758]:
            b.lathe((x,y+.545,z),[(0,2.741,c.walnut[2]),(.136,2.813,c.walnut[5]),
                    (.925,2.813,c.walnut[3]),(1.034,2.769,c.walnut[5])],16,-Y)
        for y in [1.4,1.054,-1,-1.35]:
            b.hoop((x,y,z),2.747,.094,a[6],Y,16,5)
        # Rolled selvage with a cord loop just inside the end.
        for s in [-1,1]:
            cord=[(x+(.19+.154*t)*cos(t),s*4.49,z+(.19+.154*t)*sin(t))
                   for t in (j*.326 for j in range(43))]
            b.bend(cord,.148,a[1],5)
    b.finish()


def lamp():
    b=Joinery("storeLantern",c)
    j,g=c.red,c.gold
    b.lathe((0,0,0),[(0,3.149,j[1]),(.422,3.303,j[3]),(.818,3.39,j[4]),(1.008,3.087,g[3]),
                      (2.05,2.708,j[3]),(2.307,2.215,j[5]),(2.711,2.075,g[4]),
                      (3.789,2.805,c.lit),(5.013,2.706,c.cream),(7.146,1.922,c.cream),
                      (7.337,3.104,g[2]),(7.939,3.291,j[4]),(8.079,3.144,j[5]),
                      (8.847,1.665,j[4]),(9.563,1.655,j[2]),(9.834,1.988,j[4]),(10.112,1.345,j[5])],20)
    b.bend([(3.89*cos(t),-.937*sin(t),7.996+4.834*sin(t))
            for t in (i*pi/17 for i in range(18))],.148,c.iron[3])
    b.knob((0,-2.901,1.578),.468,g)
    for s in [-1,1]:
        b.bend([(s*x,0,z) for x,z in [(2.542,1.131),(3.584,2.377),(3.538,6.842),
                (3.29,7.914),(1.384,9.147)]],.431,j[4])
        b.knob((3.581*s,-.327,7.675),.38,g)
        for a in [-1,1]:
            wire=[]
            for i in range(13):
                t=i/12
                radius=2.34+.72*sin(t*pi)
                wire.append((s*radius*cos(t*pi),a*radius*sin(t*pi),2.349+5.114*t))
            b.bend(wire,.114,g[4],6)
    b.finish()


def steamer():
    b=Joinery("storeChest",c)
    w,o,g=c.walnut,c.oak,c.gold
    b.eased((0,0,2.578),(12.223,8.364,5.156),.54,w[2])
    for i in range(3):
        b.eased((0,0,1.169+1.493*i),(12.362,8.49,1.428),.545,w[3+i%2])
    b.eased((0,0,5.151),(12.651,8.631,.468),.664,g[5])
    b.eased((0,0,6.312),(12.381,8.564,2.089),.68,o[3])
    for i in range(-2,3):
        b.eased((0,i*1.636,7.269),(12.154,1.546,1.149-i*i*.127),.285,w[4])
    for s in [-1,1]:
        x=s*4.155
        for y in [-4.249,4.249]:
            b.box(x,y,3.749,1.148,.26,7.325,w[1])
            for z in [1.123,4.686,6.757]:
                b.bore((x,y,z),(x,y*1.064,z),.18,g[5],9)
        b.bend([(x,y,z) for y,z in [(-4.213,7.031),(-3.811,7.629),(0,7.96),(3.811,7.629),(4.213,7.031)]],.409,w[1])
        b.bend([(s*x,y,z) for x,y,z in [(6.19,-1.58,3.815),(6.727,-1.563,3.476),
                (6.848,-1.082,2.576),(6.848,1.082,2.576),(6.727,1.563,3.476),(6.19,1.58,3.815)]],.177,g[4])
        for z in [.505,6.816]:
            b.eased((5.492*s,-3.543,z),(1.622,1.758,1.01),.384,g[4])
    b.front((0,-4.441,4.979),(2.813,.534,2.982),.516,g[4])
    b.front((0,-4.737,4.986),(2.247,.253,2.373),.438,g[5])
    b.bore((0,-4.86,5.369),(0,-4.998,5.369),.421,w[1])
    b.box(0,-4.938,4.876,.418,.143,1.197,w[1])
    b.finish()


def post():
    b=Joinery("storeLetters",c)
    # Two angled rows in a slot-top walnut rack.
    o=c.oak
    b.eased((0,0,.398),(12.82,8.156,.796),.523,c.walnut[2])
    b.eased((0,2.037,1.875),(11.938,3.849,2.243),.293,c.walnut[3])
    for i in range(2):
        y=4*i-3.828
        z=1.906+i*2.211
        b.eased((0,y,z),(12.194,.571,3.203+i*.42),.204,o[3])
        for s in [-1,1]:
            b.eased((s*6.044,y+1.915,z),(.495,4.314,3.242+i*.46),.19,o[4])
        for t in range(4):
            ink=[c.red,c.iris,c.juniper,c.sky][(i+t)%4]
            h=z+4.416+t*.169
            base=.795+2.194*i
            b.front((.604*cos(i+t*2),y+.609+t*.649,(h+.365+base)/2),
                    (10.132,.627,h+.365-base),.167,ink[5])
            if t==0:
                b.front((.534*cos(i),y+.257,h-2.184),(9.711,.171,4.759),.151,c.paper[4])
                a=.493*cos(i)
                b.bend([(a+x,y+.069,h+k) for x,k in [(-4.690,0),(0,-2.122),(4.742,0)]],.116,c.paper[1])
                b.lathe((a,y+.17,h-1.814),[(0,.717,c.red[2]),(.304,.663,c.red[4])],11,-Y)
                b.hoop((a,y-.132,h-1.814),.481,.088,c.red[3],Y,10,5)
        b.box(0,y-.309,z+.946,12.067,.14,.248,o[5])
    b.finish()


def flasks():
    b=Joinery("storeFlasks",c)
    for x,y,h,a in [(-3.112,-.178,.92,c.juniper),(2.973,.619,1.02,c.teal)]:
        b.lathe((x,y,0),[(z*h,r,ink) for z,r,ink in
                [(0,2.115,a[1]),(.336,2.492,a[2]),(1.18,2.564,a[3]),(1.521,2.57,c.gold[5]),
                 (4.764,2.57,c.wool[5]),(5.003,2.57,c.gold[5]),(5.643,2.552,a[3]),
                 (6.566,2.083,a[4]),(7.149,1.141,a[3]),(8.601,1.07,a[2]),
                 (8.767,1.422,c.gold[4]),(9.487,1.422,c.gold[5]),(9.649,1.347,a[2]),
                 (10.115,1.091,c.oak[4])]],16)
        b.lathe((x,y-2.445,3.097*h),[(0,1.257,a[1]),(.162,1.152,a[3])],12,-Y)
        b.box(x,y-2.649,3.098*h,.469,.126,1.731,c.ivory[6])
        b.box(x,y-2.651,3.098*h,1.703,.14,.468,c.ivory[6])
        b.hoop((x,y,9.496*h),1.323,.116,c.gold[3])
        b.hoop((x,y,8.81*h),1.422,.104,c.gold[5])
    b.finish()


rucksack()
rolls()
lamp()
steamer()
post()
flasks()
export(MODELS/"northstar_furnishings"/"drygoods.glb")
pieces=[]
for i,node in enumerate(["storePack","storeRolls","storeLantern","storeChest","storeLetters","storeFlasks"]):
    x,y=(i%3-1)*16,(.5-i//3)*16
    pieces.append((node,x,y,0))
room_studio(scene,source,studio,c,"drygoods",pieces,camera=(13,-65,43),focus=(0,0,4.59),lens=46,depth=54,back=21)
