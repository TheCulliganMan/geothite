"""Grand Rapids • river reading room and an open book under a cobalt gable."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("River Library • Grand Rapids")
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

from math import atan2, hypot
from northstar_districts import shingled_pitch

b=Joinery("RiverLibrary",c)
cap=Joinery("RiverLibrarySnow",c)
blue=m.blue
stone=m.ledge
brass=c.gold
case=c.walnut
red=m.red


def open_book():
    # Curl the pages around the gutter. Each leaf casts its own shadow over
    # the one below. A vermilion marker hangs just to the right of center.
    x=28.638
    z=41.726
    b.lathe((x,14.174,z),[(0.,7.064,blue[1]),(1.076,7.101,milk[5]),(1.497,6.548,brass[3]),
                           (1.829,5.974,blue[3])],27,-Y)
    for s in (-1,1):
        def leaf(t,lift,fold):
            return Vector((x+s*(8.357*t),11.573-1.769*sin(pi*t)-.437*t-fold,
                           z+1.87*t+.653*sin(pi*t)+lift))
        for k in range(4):
            h=3.236 if k==0 else 2.858
            material=brass[4] if k==0 else milk[3+k]
            low=-h-1.74+k*.293
            high=h-1.56+k*.294
            for i in range(12):
                def page(u,v):
                    return leaf(u,v,.334*k)
                start=i/12
                end=(i+1)/12
                loop=[page(start,low),page(end,low),page(end,high),page(start,high)]
                b.prism(loop[::-1] if s>0 else loop,Y*.314,material)
        for j in range(3):
            b.bend([leaf(.172+i/21,1.037-j*1.198,1.119) for i in range(12 if j!=2 else 7)],
                   .132,brass[3],6)
    b.bore((x,10.358,z-4.327),(x,10.358,z+2.638),.332,brass[4],10)
    b.relief([(x+.814,z-3.126),(x+2.468,z-2.326),(x+2.976,z-6.368),
              (x+2.093,z-5.692),(x+1.168,z-6.756)],9.221,.378,red[4])
    star(b,(x,11.646,z+4.689),2.676,brass)


def bay():
    # The east oriel faces the square. Players approaching from the mill
    # can see the small display of bindings through the lower panes.
    corners=[(52.927,22.289),(60.835,27.531),(60.835,47.736),(52.927,53.717)]
    for j,(z,k,material) in enumerate([(1.764,.83,stone[2]),(5.14,.924,lime[3]),
                                      (7.06,1.036,lime[5]),(9.413,.874,case[3]),
                                      (26.433,.859,blue[2]),(28.132,1.045,milk[4]),
                                      (29.113,1.095,blue[3])]):
        base=Vector((53.,37.762,z))
        points=[base+Vector(((x-53.)*k,(y-base.y)*k,0)) for x,y in corners]
        b.prism(points,Z*(1.918 if j not in (0,2,6) else (4.326 if j==0 else 2.488)),material)
    cap.prism([Vector((x,y,31.15)) for x,y in corners],Z*1.21,snow[6])
    for j,((x,y),(u,v)) in enumerate(zip(corners,corners[1:])):
        w=hypot(u-x,v-y)
        a=atan2(v-y,u-x)
        rotate(b,a,(x,y,0))
        b.box(w*.5,1.361,18.68,w,1.117,17.172,case[2])
        b.box(w*.5,.671,18.732,w-.432,.361,16.321,m.warm)
        for s in (.35,w-.35):
            b.eased((s,0.,18.763),(1.026,1.6,17.589),.227,milk[5],n=2)
        b.box(w*.5,-.175,20.696,w,1.619,.747,blue[3])
        b.box(w*.5,.435,26.882,w+1.143,2.441,1.484,milk[3])
        b.box(w*.5,.132,27.72,w+1.256,2.328,.574,brass[3])
        b.box(w*.5,-.179,12.387,w,1.742,.913,case[4])
        b.box(w*.5,.483,10.176,w+1.,1.634,1.372,blue[3])
        n=10 if j==1 else 4
        for i in range(n):
            h=2.787+i*5.391%3.428
            ink=(red,blue,c.sun,c.juniper,c.plum,c.ash)[(j*4+i)%6]
            b.book((w*(i+.5)/n,-.318,12.859),(.922+(i%2)*.364,1.173,h),ink,.049*(i%3-1))
        for i in range(1+(j==1)*2):
            b.box(w*(i+1)/(2+(j==1)*2),-.862,18.893,.442,.455,16.197,milk[5])
        rotate(b)


def return_box():
    # A tilted brass flap and one last volume waiting for the morning.
    x=8.542
    b.front((x,14.808,10.813),(7.931,4.398,13.529),.637,blue[2])
    b.front((x,12.565,10.297),(6.764,.694,10.865),.57,blue[4])
    b.front((x,11.868,13.241),(6.478,.863,2.134),.443,brass[3])
    b.front((x,11.379,13.067),(5.852,.346,1.34),.209,tin[1])
    b.eased((x,10.976,13.461),(5.874,1.371,.278),.114,brass[4],
            n=2,turn=Matrix.Rotation(.216,3,"X"))
    b.folio((x-.371,11.075,12.593),4.218,2.956,.631,red,.109)
    b.eased((x,14.284,17.267),(8.454,6.214,1.139),.562,blue[3])
    cap.eased((x,14.284,17.996),(8.369,6.211,.917),.597,snow[6])
    for z,k in ((9.338,1),(8.564,-1),(7.79,1)):
        pts=[(x-2.256,12.148,z),(x-.093,12.148,z+.194*k),(x+2.167,12.148,z)]
        b.bend(pts,.139,milk[5],6)


def portico():
    rect=(3.967,16.226,53.116,59.874)
    courses(b,m,rect,.027,5.239,stone,6.912,2.48)
    courses(b,m,rect,5.167,35.551,lime,8.746,3.084)
    outline(b,cap,rect,4.747,1.074,milk[4],.891)
    outline(b,cap,rect,26.099,1.353,milk[5],1.454)
    outline(b,cap,rect,32.456,2.382,blue[2],1.75)
    outline(b,cap,rect,34.347,1.453,milk[5],2.341)
    for j,(a,p,w) in enumerate(faces(rect)[2:]):
        rotate(b,a,p)
        for i in range(3):
            panes(b,(i+.5)*w/3,-.37,7.225,9.784,12.233,milk,(i+j)%2==0)
        rotate(b)
    for x in (4.842,12.961,35.96,52.695):
        b.eased((x,15.876,15.716),(1.875,2.923,22.691),.333,milk[5])
        for z in (5.442,25.206):
            b.eased((x,15.566,z),(2.917,3.461,2.193),.27,milk[3],n=2)
    shopdoor(b,m,24.,13.457,blue,milk,z=1.889)
    for x in (13.246,35.407):
        lamp(b,m,x,14.379,20.724,blue)
    for j in range(3):
        b.eased((24.,10.125-j*2.736,1.343-j*.469),(20.917+j*1.149,4.085,.862),
                .353,lime[5-j],n=2)
    # Smooth stone shelf 8.872px high. Keep the central span clear, including
    # during snow cover, for the Loobit that calls here in the morning.
    x=46.315
    b.eased((x,8.949,3.816),(16.477,13.872,7.553),.671,stone[3])
    b.front((x,1.873,4.501),(12.544,.688,4.844),1.214,milk[4])
    b.front((x,1.419,4.535),(11.718,.333,4.064),1.021,blue[2])
    for j in range(3):
        p=(x-3.46+j*3.36,1.212,4.535)
        star(b,p,1.667 if j==1 else .956,brass)
    b.eased((x,8.069,8.091),(18.251,14.416,1.562),.686,lime[5])
    panes(b,x,15.668,10.213,11.471,9.974,milk,True)
    # A shallow eddy is inlaid in the otherwise bare stone.
    for j,r in enumerate((2.736,3.519,4.887)):
        angle=.5+j*2.25
        p=[(x+cos(angle+i*.249)*r,7.38+sin(angle+i*.249)*r*.829,8.858) for i in range(17)]
        b.bend(p,.097 if j==0 else .083,brass[4] if j==1 else lime[3],6)
    for s in (-1,1):
        cap.eased((x+s*7.365,8.056,9.09),(2.329,13.776,.947),.922,snow[6])
    b.eased((28.546,13.433,30.407),(51.737,5.374,7.031),.587,milk[5],n=2)
    nameboard(b,m,"RIVER LIBRARY",28.631,10.726,30.411,.794,blue[2],milk[5],brass[3])
    shingled_pitch(b,cap,m,(1.461,9.346,55.796,62.357),35.497,19.327,blue,blue,milk,
                   seed=1,thaw=.175)
    for j in range(4):
        x=8.769+j*13.134
        b.eased((x,12.979,34.852),(2.988,5.763,1.414),.314,milk[3])
    bay()
    return_box()
    open_book()


portico()
b.finish()
cap.finish()
export(MODELS/"northstar_furnishings"/"readingroom.glb")
exhibit(scene,source,studio,c,"readingroom",camera=(121.,-129.,99.),focus=(31.,29.,22.341),
        width=1350,height=981,lens=59,samples=18,snow_camera=(13.,-139.,91.))
