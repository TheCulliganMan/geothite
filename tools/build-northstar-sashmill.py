"""Grand Rapids • sawtooth lumber hall with a bell visible across the millpond."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Millwright Hall • Grand Rapids")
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
from northstar_art import ramp

b=Joinery("Millwright",c)
cap=Joinery("MillwrightSnow",c)
wood=c.walnut
brass=c.gold
oxide=m.brick
enamel=m.sage
red=m.red
stone=m.ledge
scales=ramp("Copper verdigris","102b38 143f47 145357 1d706c 28857d 469d8c 74b19c a1ccb1",.513,.382)


def northlights():
    # Four north light bays. The shorter pitch is glazed individually.
    pitch=30.562
    for i in range(4):
        left=2.827+pitch*i
        high=left+6.709
        right=left+pitch
        z=41.233
        top=53.114
        b.relief([(left,z-.673),(high,top),(right,z-.673)],92.442,68.893,oxide[2])
        for yy in (22.373,92.892):
            b.relief([(left+.624,z-.512),(high,top-.432),(right-.913,z-.512)],
                     yy+.189,1.781,red[3])
            brace(b,(left+.016,yy,z),(high,yy,top),1.815,3.276,wood[3])
            brace(b,(right,yy,z),(high,yy,top),1.794,3.416,wood[3])
            x=high+2.661
            b.front((x,yy-1.326,z+2.874),(8.323,1.426,4.886),.345,tin[1],2)
            for j in range(3):
                b.box(x+(j-1)*2.574,yy-2.126,z+2.859,2.076,.417,3.748,
                      m.warm if (j+i)%3==1 else m.pane[3])
            brace(b,(high+8.261,yy-1.355,z+.438),(high+8.261,yy-1.355,z+6.954),
                  1.716,1.387,wood[3])
            brace(b,(right-1.449,yy-1.561,z),(high+8.661,yy-1.561,z+5.78),
                  .877,.938,milk[4])
        roof=Matrix.Rotation(atan2(top-z,right-high),3,'Y')
        pane=Matrix.Rotation(-atan2(top-z,high-left),3,'Y')
        span=hypot(right-high,top-z)
        light=hypot(high-left,top-z)
        center=Vector(((high+right)*.5,57.768,(top+z)*.5))
        window=Vector(((left+high)*.5,57.768,(top+z)*.5))
        b.eased(center,(span+1.586,73.89,1.678),.184,tin[3],turn=roof,n=2)
        b.eased(window,(light+.737,73.967,1.419),.223,tin[2],turn=pane,n=2)
        bays=10
        for j in range(bays):
            u=Y*((j-4.5)*7.364)
            b.eased(center+u+roof@Z*.918,(span+.73,7.339,.476),.132,
                    tin[3+(j*i+2*j+1)%3],turn=roof,n=1)
            b.eased(center+u+Y*3.493+roof@Z*1.272,(span+.657,.423,.561),.144,
                    tin[6],turn=roof,n=1)
            b.eased(window+u+pane@Z*.78,(light-.62,6.787,.393),
                    .133,m.pane[2+(3*i+j)%3],turn=pane,n=1)
        b.eased(window+pane@Z*1.017,(.485,73.965,.465),.134,tin[6],turn=pane,n=1)
        for y in (21.046,94.485):
            brace(b,(left,y,z+.309),(high,y,top+.345),1.382,1.16,milk[5])
            brace(b,(right,y,z+.411),(high,y,top+.345),1.393,1.16,milk[5])
        b.bore((high,19.958,top+.632),(high,95.458,top+.632),1.141,tin[4],10)
        cap.eased(center+roof@Z*1.943,(span+.761,74.483,2.039),.966,snow[6],turn=roof)
        cap.bore((high,21.024,top+1.824),(high,94.633,top+1.824),.891,snow[6],9)


def main_hall():
    rect=(4.122,24.328,123.48,91.869)
    courses(b,m,rect,.192,5.152,stone,7.923,2.492,seed=18)
    courses(b,m,rect,5.134,40.714,oxide,7.631,2.618,seed=82)
    for h,dh,over,material in [(4.439,1.165,1.014,lime[4]),(25.224,1.335,.932,lime[4]),
                               (38.273,2.237,1.416,wood[2]),(40.241,1.047,1.524,milk[4])]:
        outline(b,cap,rect,h,dh,material,over)
    for f,(a,p,w) in enumerate(faces(rect)):
        if f==0:continue
        rotate(b,a,p)
        n=7 if f==2 else 4
        for j in range(n):
            x=w*(j+.5)/n
            panes(b,x,-.189,7.716,10.251,11.931,lime,(f+j)%4==0)
            panes(b,x,-.26,28.443,10.131,7.715,lime,(f+j)%3==0,False)
        for j in range(n+1):
            x=w*j/n
            b.eased((x,-.094,21.723),(2.257,1.674,33.869),.182,oxide[3],n=2)
            for z in (6.013,24.928,37.527):
                b.eased((x,-.135,z),(2.877,2.239,1.761),.218,lime[4],n=2)
        rotate(b)
    for j,x in enumerate((12.911,27.005,82.851,98.684,114.568)):
        panes(b,x,23.669,27.814,9.665,8.972,lime,j in (0,2,3),False)
        if j>=2:panes(b,x,23.621,7.136,8.719,12.169,lime,False)
    for x in (4.676,35.268,76.579,91.035,107.142):
        b.box(x,23.367,21.652,2.439,2.338,34.043,oxide[4])
        b.box(x,23.127,36.827,3.258,2.776,2.682,lime[5])
    northlights()


def entrance():
    rect=(36.931,11.822,75.063,32.886)
    courses(b,m,rect,.013,48.218,oxide,6.416,2.212,seed=89)
    for z,w,h,mat in [(.012,1.245,4.176,stone[3]),(4.159,1.528,1.357,lime[4]),
                      (39.348,1.353,1.739,lime[4]),(44.61,1.638,1.614,lime[3]),
                      (46.176,2.232,1.752,lime[5]),(47.941,2.884,1.323,tin[4])]:
        outline(b,cap,rect,z,h,mat,w,.391)
    for i in range(8):
        x=38.897+4.861*i
        b.eased((x,10.714,43.054),(2.668,2.231,3.197),.226,oxide[4+i%2],n=1)
    for x in (38.294,73.836):
        b.box(x,10.826,22.511,2.736,2.346,34.079,oxide[3])
        for z in (6.16,39.117):
            b.eased((x,10.554,z),(3.398,2.518,1.845),.213,lime[4],n=2)
        lamp(b,m,x,9.565,20.776)
    shopdoor(b,m,56.,10.366,enamel,lime,z=1.582,double=True)
    # Wrought-iron fan under a segmental stone arch.
    origin=Vector((56.,9.905,23.128))
    b.relief([(56.+10.427*cos(i*pi/21),22.967+7.323*sin(i*pi/21))
              for i in range(22)],11.927,2.334,tin[1])
    for j in range(10):
        a=(j+.5)*pi/10
        def trim(u,v,y):
            return origin+Vector((u*cos(a+v),y,7.*u/10.*sin(a+v)))
        arc=[trim(9.681,-.15,-.628),trim(11.664,-.15,-.628),trim(11.664,.15,-.628),
             trim(9.681,.15,-.628)]
        b.prism(arc[::-1],Y*2.535,lime[4+j%2])
        b.panel([origin-Y*.586,trim(9.738,-.114,-.586),trim(9.738,.113,-.586)],m.warm)
    b.front((56,8.981,24.117),(20.583,2.397,.864),.231,lime[5])
    nameboard(b,m,"MILLWRIGHT",56.,9.769,35.359,.849,tin[2],milk[5],brass[3])
    for x in (42.311,69.678):
        b.front((x,11.084,15.478),(3.949,1.786,22.863),.624,lime[4])
        b.front((x,10.185,15.781),(2.252,.698,20.411),.241,oxide[2])
    cap.eased((56.,22.281,50.016),(43.213,25.396,1.871),.946,snow[6])


def belfry():
    # Open on four sides. The pull exits behind the arch against the jamb.
    center=Vector((56.,19.,0.))
    rect=(46.417,9.417,65.583,28.583)
    outline(b,cap,rect,49.077,2.454,oxide[3],.418)
    outline(b,cap,rect,51.139,1.133,milk[5],1.212)
    for i,(a,p,w) in enumerate(faces(rect)):
        rotate(b,a,p)
        b.eased((1.583,1.583,59.873),(2.497,2.497,15.621),.198,wood[3])
        for z in (53.115,65.397):
            b.eased((1.583,1.583,z),(2.921,2.921,1.494),.219,brass[3],n=2)
        brace(b,(1.567,1.61,61.546),(6.932,1.61,67.379),1.246,1.832,wood[4])
        brace(b,(w-1.567,1.61,61.546),(w-6.932,1.61,67.379),1.246,1.832,wood[4])
        b.box(w*.5,1.617,67.03,w-.832,2.496,2.308,wood[2])
        rotate(b)
    b.bore((47.761,19,64.748),(64.046,19,64.748),.876,tin[3],12)
    b.eased((56,19,64.493),(10.291,2.676,1.952),.384,c.ash[4])
    b.lathe(center+Z*55.486,[(0.,5.913,brass[2]),(.561,6.295,brass[4]),
                    (1.048,6.131,brass[5]),(1.335,5.457,brass[3]),(2.295,4.686,brass[4]),
                    (4.087,4.026,brass[4]),(6.381,3.586,brass[3]),(7.511,2.426,brass[4]),
                    (7.867,1.351,brass[3]),(8.275,1.061,brass[2])],n=24)
    b.hoop((56,19,57.154),5.216,.184,brass[6],n=24)
    b.bore((56,19,54.725),(56,19,56.361),.386,tin[3],10)
    b.lathe((56,19,53.667),[(0,.515,tin[1]),(.447,1.068,tin[2]),(1.334,.928,tin[3]),
                          (1.587,.528,tin[4])],n=12)
    b.bend([(62.222,19,64.836),(62.222,18.838,61.131),(61.621,15.106,54.234),
            (61.621,15.106,51.148)],.223,c.ash[4],7)
    outline(b,cap,rect,67.19,1.497,milk[5],1.527)
    outline(b,cap,rect,68.418,1.471,scales[2],2.378)
    # A flared copper cap with standing ribs and four overlapping hips.
    def square(r,z):
        return [center+Vector((u*r,v*r,z)) for u,v in [(-1,-1),(1,-1),(1,1),(-1,1)]]
    base=square(11.972,69.82)
    knee=square(7.422,71.311)
    roof=square(.588,79.068)
    for j in range(4):
        k=(j+1)%4
        b.panel([base[j],base[k],knee[k],knee[j]],scales[3+j%2])
        b.panel([knee[j],knee[k],roof[k],roof[j]],scales[4+j%2])
        for step in range(4):
            t=step/4
            b.bend([a[j].lerp(a[k],t) for a in (base,knee,roof)],
                   .296 if not step else .187,scales[6],7)
        l=base[j]+Z*.493
        r=base[k]+Z*.493
        p=roof[j]+Z*.864
        q=roof[k]+Z*.864
        cap.prism([l,r,knee[k]+Z*.619,knee[j]+Z*.619],Z*.652,snow[6])
        cap.prism([knee[j]+Z*.577,knee[k]+Z*.577,q,p],Z*.604,snow[6])
    b.lathe(center+Z*78.468,[(0,1.451,scales[2]),(.823,1.247,scales[5]),
                 (1.592,.563,brass[2]),(2.158,1.2,brass[4]),(3.293,1.018,brass[5]),
                 (3.867,.275,brass[4]),(5.314,.106,brass[3])],12)


def kiln_stack():
    p=Vector((17.116,77.265,40.12))
    b.lathe(p,[(0.,6.667,oxide[2]),(26.219,5.007,oxide[2]),(27.363,3.445,tin[0])],18)
    for i in range(14):
        r=6.779-.124*i
        for j in range(8):
            a=tau*(j+.5*(i%2))/8
            def q(u,v,z):
                return p+Vector((u*cos(a+v),u*sin(a+v),z+1.857*i))
            side=.372
            b.prism([q(r-.841,-side,0),q(r+.432,-side,0),q(r+.432,side,0),q(r-.841,side,0)],
                    Z*1.768,oxide[3+(i*7+j)%3])
        if i in (7,10,13):
            b.hoop(p+Z*(1.857*i),r+.278,.483,tin[2],n=16)
    b.lathe(p+Z*25.663,[(0.,5.873,oxide[3]),(1.985,6.321,lime[4]),
                    (2.439,5.863,lime[5]),(2.442,4.389,tin[0]),(2.443,.001,tin[0])],18)
    cap.hoop(p+Z*28.292,5.206,.791,snow[6],n=18)


def lumber():
    # Sliding plank doors and steel rail. Timber cut for the apprentice tests
    # is stored under the lower awning clear of the actual entrance.
    b.eased((20.178,22.879,12.296),(27.118,1.67,21.188),.371,wood[1])
    for i in range(10):
        x=8.765+2.531*i
        b.box(x,21.934,12.08,2.386,1.132,19.947,c.ash[2+i%2])
    for s in (-1,1):
        x=20.123+s*6.508
        b.box(x,21.221,19.98,12.397,1.249,1.386,wood[3])
        brace(b,(x-s*5.991,21.217,3.247),(x+s*5.786,21.217,19.45),1.782,1.209,wood[3])
        b.box(x,21.287,3.599,12.488,1.182,1.639,wood[2])
        for k in (-1,1):
            a=x+k*4.106
            b.box(a,21.375,21.539,1.261,1.671,4.226,tin[2])
            b.bore((a,22.148,23.696),(a,20.441,23.696),.955,tin[4],8)
    b.eased((20.212,20.867,23.839),(32.868,.622,.842),.127,tin[1],n=1)
    for j in range(4):
        p=Vector((4.638,6.883+(j%2)*6.389+j//2*1.064,3.289+(j//2)*5.054))
        size=2.982-j*.129
        length=26.785+j*.913
        b.bore(p,p+X*length,size,c.walnut[2+j%2],10,size*.952)
        for side in (-1,1):
            q=p+(X*length if side==1 else Vector())
            b.lathe(q,[(0.,size*.883,c.ash[4]),(.279,size*.746,c.ash[5]),
                        (.291,size*.469,c.ash[4]),(.315,size*.155,c.ash[5])],n=11,axis=X*side)
        for k in range(6):
            a=k*tau/6+.164*j
            t=Vector((0,cos(a),sin(a)))
            b.bore(p+t*size*.954+X*.813,p+t*size*.911+X*(length-.727),.179,c.ash[2+k%2],5)
        if j>1:
            cap.eased((p.x+length*.5,p.y,p.z+size-.065),(length-.618,4.24,1.316),.671,snow[6])
    for x in (10.7,28.4):
        for y in (4.227,16.282):
            b.eased((x,y,3.142),(1.683,1.486,6.223),.278,wood[3],n=2)
            b.box(x,y,5.614,1.749,1.577,.526,tin[4])


main_hall()
entrance()
belfry()
kiln_stack()
lumber()
b.finish()
cap.finish()
export(MODELS/"northstar_furnishings"/"sashmill.glb")
exhibit(scene,source,studio,c,"sashmill",camera=(152.,-225.,137.),focus=(64.,46.,29.43),
        width=1558,height=1036,lens=58,samples=17,snow_camera=(-44.,-189.,185.),
        references={"waterwheel":[(name,0.,0.,0.) for name in
                                  ("Wheel","Flume","FlumeSnow","Spray","Tailwater")]})
