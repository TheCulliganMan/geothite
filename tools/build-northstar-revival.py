"""Rochester. Bench-mounted instruments and original Minnesota fossil casts.

A worktop is two movement squares across. The counter remains in the room
mesh so separated views into the lab keep a solid edge to every drawer.
"""
from math import cos, pi, sin, tau
from pathlib import Path
from random import Random
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, paint, ray
from northstar_housewares import HousePaint, Joinery, X, Y, Z, room_studio


scene,source,studio=begin("Rochester specimen collection")
c=HousePaint()
violet=paint("Geode chamber","aeabff",.27,0,.97)
glacier=paint("Scan column","6ddacc",.3,0,.611)


def bolt(b,x,y,z,axis=Z,r=.38):
    b.lathe((x,y,z),[(0,r,c.iron[2]),(.123,r,c.iron[5]),(.188,r*.75,c.iron[6]),
                      (.202,r*.377,c.iron[1])],6,axis,smooth=False)


def inscription(b,x,y,z,w,blue=False):
    ink=c.sky if blue else c.walnut
    b.eased((x,y,z+.132),(w,3.674,.261),.303,ink[2],n=2)
    b.eased((x,y,z+.29),(w-.521,3.223,.135),.173,c.ivory[5],n=2)
    b.box(x-w*.223,y+.62,z+.381,.429*w,.317,.071,ink[3])
    for i in range(2):
        b.box(x-w*.114*i,y-.202-i*.617,z+.377,w*(.722-.229*i),.17,.072,ink[4])
    for sign in (-1,1):
        bolt(b,x+sign*w*.457,y,z+.346,r=.189)


def trilume(b,p,r):
    # Gently arched brow, compound lenses and three ridges across the
    # carapace. The cast lies in its cradle with the visor to the front.
    t=Vector(p)
    def q(x,y,z):
        return t+Vector((x,y,z))*r
    for sign in (-1,1):
        for j in range(3):
            a=q((.34+.12*j)*sign,-.232+j*.254,.331)
            bead(b,a,Vector((sign*.329,-.22,-.321))*r,.132*r,[c.ash[2],c.oak[4]],7)
    b.lathe(t,[(.063*r,.287*r,c.iron[1]),(.306*r,.707*r,c.teal[1]),
               (.49*r,.769*r,c.teal[2]),(.699*r,.662*r,c.teal[2]),(.803*r,.516*r,c.ash[2])],14)
    for j in (-1,0,1):
        for i in range(3):
            x=j*(.487-.021*i)
            y=-.192+i*.264
            a=q(x,y+.131,.46+(1-abs(j))*.147-i*.073)
            d=Vector((j*.117,-.526,.419-i*.036))*r
            bead(b,a,d,(.345-i*.024)*r,[c.ash[4],c.oak[4+j%2]],9)
    # Broad visor beneath a shallow ogee crest.
    for sign in (-1,1):
        a=q(.04*sign,-.656,.416)
        bead(b,a,Vector((sign*.767,.225,.059))*r,.281*r,[c.juniper[0],c.teal[2]],10)
        bead(b,q(.326*sign,-.836,.435),Vector((sign*.221,.083,.106))*r,
             .105*r,[c.sky[5],c.ivory[5]],8)
        b.bend([q(sign*.079,-.853,.662),q(sign*.411,-.726,.768),
                q(sign*.652,-.523,.731),q(sign*.784,-.32,.524)],.103*r,c.oak[5])
    bead(b,q(0,-.205,1.149),Vector((0,-.649,-.542))*r,.223*r,[c.sun[4],c.oak[6]],8)


def siphlet(b,p,r):
    q=Vector(p)
    b.lathe(q,[(.108*r,.434*r,c.iron[1]),(.35*r,.489*r,c.iris[2]),
               (.585*r,.473*r,c.sky[2]),(.664*r,.368*r,c.iris[1])],11)
    for s in (-1,1):
        for i in range(2):
            bead(b,q+Vector((s*(.156+i*.25),-.15,.42))*r,
                 Vector((s*(.174+i*.208),-.413+i*.251,-.317))*r,
                 .153*r,[c.ash[4],c.oak[5]],8)
        bead(b,q+Vector((s*.155,-.461,.506))*r,Vector((0,-.022,-.163))*r,
             .084*r,[c.ivory[3],c.ivory[6]],7)
    t=q+Vector((0,0,.539*r))
    profile=[(0,.674,c.ash[2]),(.087,.671,c.oak[5]),(.171,.632,c.oak[4]),
             (.739,.395,c.wool[4]),(.781,.38,c.ash[4]),(.816,.337,c.ash[2]),
             (.914,.371,c.oak[5]),(1.311,.252,c.wool[4]),(1.384,.139,c.wool[5])]
    b.lathe(t,[(z*r,rad*r,ink) for z,rad,ink in profile],13,Vector((.393,.227,1)))


def display():
    b=Joinery("Fossils",c)
    b.eased((0,0,.412),(30.222,29.414,.824),.891,c.walnut[2])
    b.eased((0,0,1.086),(29.98,29.243,.718),.871,c.ash[4])
    b.eased((0,0,1.544),(28.258,27.321,.406),.72,c.juniper[1])
    for x in (-6.713,6.713):
        b.eased((x,.114,1.944),(12.865,25.844,.433),.603,c.juniper[3])
        b.eased((x,2.231,2.584),(12.284,18.66,1.043),1.268,c.juniper[2])
        b.lathe((x,1.62,3.081),[(0,5.421,c.ash[2]),(.483,5.606,c.ash[4]),
                (.771,5.449,c.gold[4]),(.836,5.019,c.oak[5]),(.922,4.839,c.ash[2])])
        inscription(b,x,-9.92,2.167,10.599)
        for y in (-5.631,9.929):
            for s in (-1,1):
                bolt(b,x+s*4.97,y,3.149)
    trilume(b,(-6.713,1.62,3.788),5.728)
    siphlet(b,(6.713,1.62,3.557),5.568)
    for x in (-14.27,14.27):
        for y in (-13.728,13.728):
            b.lathe((x,y,1.273),[(0,.742,c.gold[2]),(.874,.761,c.gold[4]),
                     (1.022,.529,c.gold[5]),(12.527,.519,c.gold[3]),(12.98,.763,c.gold[4]),
                     (13.538,.791,c.gold[5]),(13.879,.449,c.gold[6])],10)
        b.box(x,0,14.444,.571,27.621,.66,c.gold[4])
        b.box(x,0,13.927,.595,26.85,.232,c.cream)
    for y in (-13.728,13.728):
        h=14.444 if y>0 else 2.39
        b.box(0,y,h,28.422,.64,.66,c.gold[4])
        b.box(0,y,h+.358,27.432,.398,.113,c.gold[6])
    b.finish()


def strata():
    b=Joinery("Strata",c)
    rng=Random(912)
    b.eased((0,0,.63),(30.375,28.964,1.23),.731,c.ash[2])
    for j in range(4):
        x=(j-1.5)*7.251
        b.eased((x,0,1.641),(7.212,28.132,1.217),.486,c.ash[4])
        b.eased((x,0,2.313),(6.413,27.154,.437),.496,c.paper[4])
        ink=(c.walnut,c.sky,c.ash,c.iris)[j]
        for i in range(4):
            p=Vector((x,10.086-5.125*i,2.498))
            old=None
            for level in range(5):
                radius=(.83,1.,1.,.921,.676)[level]
                z=(0,.761,1.632,2.113,2.682)[level]
                loop=b.verts(p+Vector((u*radius,v*radius,z+rng.random()*.338))
                             for u,v in [(-2.587,-1.512),(-1.821,-2.21),(1.234,-2.221),
                                         (2.711,-1.331),(2.796,1.531),(1.421,2.278),
                                         (-1.388,2.301),(-2.708,.728)])
                if old:
                    b.connect(old,loop,c.wool[4] if level==i+1 else ink[2+level%3])
                else:
                    b.face(loop[::-1],ink[1])
                old=loop
            b.face(loop,ink[4])
        inscription(b,x,-10.234,2.542,5.748)
    for x in (-14.415,14.415):
        for y in (-13.278,13.278):
            bolt(b,x,y,2.351,r=.597)
    b.finish()


def microscope():
    b=Joinery("Optics",c)
    g,s=c.iron,c.ivory
    for x in (-9.841,5.792):
        for y in (-7.631,8.181):
            b.bore((x,y,0),(x,y,.913),1.261,g[1],9)
    b.eased((-2,.4,1.44),(19.745,20.198,2.11),1.821,c.juniper[2])
    b.eased((-2,.4,2.416),(19.02,19.607,1.256),1.936,s[4])
    b.lathe((-4.72,-2.852,3.021),[(0,4.197,g[2]),(.715,3.744,g[3]),
            (1.081,2.746,g[4]),(1.317,2.37,c.cool),(1.513,1.959,c.cream)])
    b.bend([(2,5.513,3.03),(2.851,6.213,5.108),(3.226,6.419,12.213),
            (2.49,6.275,15.783),(.837,4.963,18.178),(-2.784,1.164,18.321),
            (-4.923,-.949,17.638)],2.614,c.juniper[4],11)
    b.bend([(1.771,7.19,4.129),(2.941,8.784,6.546),(3.022,8.969,12.572),
            (2.837,8.839,14.87),(-.816,5.871,20.012),(-3.76,1.843,20.084)],
           .449,c.iron[4],8)
    for sign in (-1,1):
        b.lathe((2.27,5.573,10.479),[(.213,1.467,g[1]),(2.531,1.622,g[4]),
               (2.917,2.023,g[1]),(4.416,2.024,g[2]),(4.598,1.598,g[4]),
               (4.686,1.244,g[1]),(5.134,.857,c.gold[4])],14,sign*X)
    b.eased((-2.571,-1.183,7.964),(15.793,11.362,1.361),.638,g[1])
    b.eased((-4.627,-2.38,8.752),(7.355,3.442,.274),.186,c.sky[6])
    b.lathe((-4.924,-2.745,8.87),[(0,1.119,c.teal[2]),(.157,1.088,c.teal[5])],10)
    for x in (-8.127,-1.366):
        b.bend([(x,3.661,8.917),(x,1.513,9.176),(x,-2.752,9.184)],.169,g[6])
        bolt(b,x,3.633,8.617,r=.583)
    # Revolving nosepiece, three objectives, and sloping ocular barrel.
    head=Vector((-4.888,-2.835,16.836))
    b.lathe(head,[(-2.578,3.477,g[2]),(-2.033,3.619,g[4]),(-1.798,3.486,c.gold[4]),
            (-1.383,2.285,g[3]),(.822,2.556,s[4]),(2.668,1.854,s[5])],14)
    for i in range(3):
        d=ray(2.591+i*tau/3)
        b.lathe(head+d*1.754-Z*2.394,[(0,.831,g[1]),(.504,.911,g[3]),
                (2.396,.818,g[5]),(2.758,.823,(c.red,c.teal,c.sun)[i][4]),
                (3.28-i*.227,.696,g[6]),(3.564-i*.253,.447,g[0])],11,-Z+d*.191)
    b.lathe(head+Z*1.577,[(0,2.212,s[4]),(3.46,2.03,s[5]),(4.545,1.811,g[3]),
            (7.112,1.72,g[5]),(7.669,1.889,g[1]),(8.531,1.953,g[2]),
            (8.948,1.61,g[1]),(8.961,1.272,c.teal[2])],15,Vector((-.499,-.418,1)))
    b.eased((11.26,2.112,.675),(6.413,15.722,1.349),.773,c.juniper[2])
    for i in range(4):
        y=7.448-3.441*i
        b.eased((11.262,y,1.436),(5.676,2.796,.192),.334,c.ivory[4])
        b.box(9.371,y,1.573,1.39,2.535,.113,c.teal[i+2])
        b.bore((11.762,y,1.427),(11.762,y,1.702),.671,(c.plum,c.ash,c.gold,c.iris)[i][4],8)
    inscription(b,-2.443,-12.395,0,12.212,True)
    b.finish()


def spectrometer():
    b=Joinery("Spectrometer",c)
    g=c.iron
    b.eased((0,1.101,.756),(28.54,24.767,1.513),1.09,g[1])
    b.eased((0,5.14,9.471),(27.974,16.71,16.237),1.844,c.sky[2])
    b.front((0,-2.882,9.696),(27.761,3.248,16.083),1.826,c.ivory[4])
    b.front((-3.226,-4.511,10.213),(18.184,2.044,12.561),1.401,c.sky[3])
    b.front((-3.226,-5.531,10.213),(16.933,.573,11.39),1.483,g[1])
    b.front((-3.226,-5.883,10.213),(15.783,.436,10.271),1.457,c.teal[1])
    for j in range(-3,4):
        b.box(-3.226+j*2.12,-6.118,10.213,.072,.064,9.576,c.juniper[4])
    for j in range(-2,3):
        b.box(-3.226,-6.122,10.213+j*1.748,14.993,.065,.083,c.juniper[5])
    b.bend([(-3.226+x,-6.221,10.213+y) for x,y in
            [(-7.417,-2.219),(-5.876,-2.19),(-5.511,-1.024),(-4.132,-1.486),
             (-2.875,2.957),(-1.423,-2.714),(.234,-1.658),(1.584,-2.371),
             (3.221,3.877),(4.238,-1.638),(5.911,.568),(6.497,-.684),(7.216,-.645)]],
           .187,c.cool)
    for j in range(2):
        x=9.326
        z=13.639-j*5.358
        b.lathe((x,-4.382,z),[(0,2.26,g[2]),(.437,2.194,g[5]),
               (.56,1.957,g[1]),(2.115,1.886,g[2]),(2.268,1.51,g[4])],18,-Y)
        for i in range(-5,6):
            a=pi/2+i*.418
            p=Vector((x,-4.592,z))
            u=X*cos(a)+Z*sin(a)
            b.bore(p+u*2.343,p+u*2.771,.099,g[3],5)
        a=.911+j*1.431
        b.bore((x,-6.716,z),(x+1.38*cos(a),-6.738,z+1.38*sin(a)),.139,c.ivory[5],6)
    for x,m in ((7.873,c.cool),(9.479,c.berry),(11.1,c.lit)):
        b.bore((x,-4.419,4.296),(x,-4.827,4.296),.419,m,10)
    b.eased((0,-8.061,2.016),(27.474,8.685,1.432),.805,c.juniper[3])
    for j in range(2):
        for i in range(9):
            x=-11.393+2.556*i
            b.eased((x,-8.137-j*2.577,3.074),(2.108,1.992,.793),.334,
                    c.ivory[5-j] if i<7 else (c.red,c.sun)[j][4],n=2)
    for j in range(14):
        b.eased(((j-6.5)*1.391,6.368,17.615),(.58,8.374,.238),.237,g[1],n=2)
    b.finish()


def chamber():
    b=Joinery("Revival",c)
    s=c.ivory
    g=c.iron
    b.eased((0,0,.856),(29.657,26.516,1.701),1.726,g[2])
    b.eased((0,0,2.673),(29.44,26.256,2.908),1.649,c.juniper[4])
    b.eased((0,0,4.183),(29.332,26.039,.968),1.173,s[4])
    for side in (-1,1):
        x=side*7.077
        p=Vector((x,2.316,4.661))
        indicator=c.cool if side<0 else violet
        color=c.juniper if side<0 else c.iris
        b.lathe(p,[(0,6.424,g[2]),(.811,6.42,g[3]),(1.037,6.127,indicator),
                (1.591,6.121,indicator),(1.862,6.418,g[1]),(2.769,6.417,s[4]),
                (3.177,6.109,s[5]),(3.289,5.592,g[2]),(3.32,4.962,color[3]),
                (3.164,4.349,indicator),(3.341,3.729,g[4]),(3.529,3.271,s[4])],22)
        # Open viewing arc. Lit edges suggest a cylinder but neither
        # material sorting nor a transparent pass obscures the sample.
        for i in range(5):
            a=.055+i*(pi-.11)/4
            u=ray(a)
            b.bore(p+u*5.629+Z*3.077,p+u*5.629+Z*16.547,.472,g[3],10)
            b.bore(p+u*5.629+Z*3.967,p+u*5.629+Z*15.347,.558,indicator if i%2==0 else s[4])
        for i in range(2):
            a=-.544 if not i else pi+.544
            b.bore(p+ray(a)*5.612+Z*2.999,p+ray(a)*5.612+Z*16.462,.147,s[6],7)
        for j in (0,1,2):
            b.bend([p+Z*(4.417+j*4.762)+ray(i*pi/15+.05)*5.817 for i in range(16)],
                   .181,color[4])
        b.lathe(p,[(15.468,4.337,indicator),(15.609,5.884,s[5]),(16.02,6.332,s[4]),
            (17.64,6.317,s[5]),(17.972,6.14,color[3]),(18.343,6.184,indicator),
            (18.626,6.249,color[2]),(19.67,6.047,color[4]),(20.937,4.856,color[5]),
            (21.177,3.014,color[3]),(21.344,2.974,g[1]),(21.507,2.313,indicator),
            (21.616,1.266,s[4])],22)
        if side<0:
            trilume(b,p+Z*3.491,4.218)
        else:
            siphlet(b,p+Z*3.173,4.516)
        b.bend([(x,9.263,4.359),(x,10.493,11.233),(x,10.568,22.126),
                (x,9.792,23.723),(x,7.353,24.046)],.788,g[2],9)
        b.front((x,-13.242,2.746),(9.617,.482,1.591),.328,g[1])
        for i in range(6):
            b.box(x-3.187+i*1.273,-13.506,2.754,.822,.17,1.016,
                  indicator if i<4+(side<0) else color[2])
    b.bend([(-6.94,9.88,13.537),(-4.521,10.674,13.618),(-1.313,11.633,16.773),
            (1.313,11.633,16.773),(4.521,10.674,13.618),(6.94,9.88,13.537)],.571,c.gold[4])
    b.eased((0,-8.421,5.182),(24.89,7.146,1.194),.994,g[3])
    for i in range(4):
        p=(-9.718+6.487*i,-8.421,5.761)
        b.lathe(p,[(0,2.415,g[1]),(.361,2.064,g[2]),(.841,1.786,(c.cool,s[4],s[4],violet)[i]),
                   (1.037,1.588,(c.teal,c.sun,c.plum,c.iris)[i][4])],14)
    b.finish()


def charts():
    b=Joinery("FieldChart",c)
    b.eased((0,0,1.014),(29.284,25.997,2.029),.955,c.walnut[2])
    b.eased((0,0,2.186),(28.564,25.491,.648),.446,c.ash[4])
    b.eased((0,0,2.617),(26.412,23.411,.363),.436,c.paper[4])
    for x in (-13.,13.):
        b.bore((x,-12.314,3.529),(x,12.314,3.529),1.226,c.paper[3],14)
        for y in (-10.759,10.759):
            b.bore((x,y-.705,3.529),(x,y+.705,3.529),1.314,c.gold[4],14)
    for j,h in enumerate([1.811,2.207,.96,2.362,1.161,1.565,1.235]):
        y=8-j*2.492
        ink=(c.ash,c.juniper,c.teal,c.oak,c.iron,c.plum,c.sky)[j]
        b.box(-6.781,y,2.86,7.819,h,.133,ink[3])
        for i in range(2):
            w=7.457-i*2.472+sin(j*3.541)
            b.box(2.346+w*.5,y+.296-i*.711,2.839,w,.267,.105,c.ash[3])
        b.bore((-1.311,y,2.816),(-1.311,y,2.969),.412,ink[3],8)
    for y in (9.953,-8.391):
        b.box(0,y,2.869,21.711,.133,.151,c.ash[2])
    # A bench loupe sits over the coloured core strips.
    p=Vector((-5.044,-3.603,3.171))
    b.lathe(p,[(0,4.911,c.walnut[2]),(.737,4.891,c.gold[3]),(.941,4.65,c.gold[5]),
               (.985,4.242,c.gold[6]),(.156,4.179,c.iron[3]),(.004,4.163,c.paper[5])],23)
    for j in range(3):
        b.box(-5.171,-3.792-j*2+2,3.342,5.655,1.556,.191,(c.oak,c.iron,c.plum)[j][4])
    d=ray(-.375)
    b.bore(p+Z*.508+d*4.628,p+Z*.508+d*7.018,.661,c.gold[4])
    b.bore(p+Z*.513+d*6.964,p+Z*.513+d*14.157,.807,c.walnut[3],10,1.042)
    b.finish()


display()
strata()
charts()
microscope()
spectrometer()
chamber()
export(MODELS/"northstar_furnishings"/"revival.glb")
room_studio(scene,source,studio,c,"revival",
            [("Optics",-32,0,0),("Spectrometer",0,0,0),("Revival",32,0,0),
             ("Fossils",-32,-33,0),("FieldChart",0,-33,0),("Strata",32,-33,0)],
            camera=(21,-136,104),focus=(-1.9,-16,9.1),lens=43.5,depth=96,wall=72,
            back=18,width=1456,height=965,samples=16)
