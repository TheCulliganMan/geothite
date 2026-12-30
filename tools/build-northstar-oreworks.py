"""Duluth's ore scale. A raised clamshell over the empty car, the full one on the scale."""

from math import pi
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_districts import faces, lamp, nameboard, outline, seamed_roof
from northstar_docks import industrial_sash
from northstar_duluth import Lot
from northstar_farmstead import brace, star
from northstar_housewares import X, Y, Z
from northstar_ironrange import girder, hopper, louver, round_stack, tracks
from northstar_marine import dial
from northstar_navigation import rotate
from northstar_shipyard import cable


def sheave(m,x,y,z,r):
    b, iron, gold = m.b, m.jet, m.wheat
    b.lathe((x,y,z),[(-.93,r,iron[2]),(-.73,r,iron[5]),
            (-.483,r*.761,iron[2]),(.496,r*.761,iron[2]),(.626,r,gold[3]),
            (.963,r,gold[5]),(1.104,r*.74,iron[2]),(1.237,r*.434,iron[5]),
            (1.511,r*.279,gold[5])],16,-Y)


def grab(m,x,y,z):
    # Tines and two moving jaws hang from the lower block.
    b, iron, ochre = m.b, m.jet, m.wheat
    p = Vector((x,y,z))
    b.bore(p-Y*3.682,p+Y*3.682,1.054,iron[3],9)
    for s in (-1,1):
        center = p+X*(s*3.621)-Z*5.117
        b.bore(center-Y*3.896,center+Y*3.896,.892,iron[3],8)
        for t in (-1,1):
            h = Y*(3.349*t)
            brace(b,p+h,center+h,1.459,.789,ochre[4])
            for q in (center,p):
                b.bore(q+h,q+h*1.226,.568,ochre[5],7)
        path = [(x+s*u,z-v) for u,v in [(2.81,5.312),(4.261,4.714),(7.34,8.355),
                (6.512,10.911),(1.216,12.674),(1.767,11.417),(5.414,9.721),(5.818,8.327)]]
        b.relief(path,y+3.356,6.712,iron[4])
        for u in (-3.233,2.798):
            b.relief([path[j] for j in (0,1,2,3,4)],y+u+.364,.626,ochre[3])
        for j in range(-2,3):
            b.bore((x+s*2.91,y+j*1.318,z-11.851),(x+s*.63,y+j*1.318,z-13.014),
                   .541,iron[5],5,.198)


def unloader(m):
    """A riveted level-luffing jib with a winding drum inside the counterweight."""
    b, iron, g = m.b, m.jet, m.wheat
    for s in (-1,1):
        y=10.531+s*7.678
        for t in (-1,1):
            a = Vector((161+t*10.141,y,.173))
            q = Vector((161+t*6.117,y,28.774))
            b.box(a.x,y,1.112,5.381,4.216,2.224,m.ledge[3])
            girder(m,a+Z*.91,q,1.626,iron)
            girder(m, a.lerp(q,.413), (161,y,28.437), .936, g)
        girder(m,(153.119,y,26.417),(168.881,y,26.417),1.247,g)
    b.eased((161,10.531,29.171),(23.468,19.864,2.527),.542,iron[3])
    b.lathe((161,10.531,30.308),[(0,8.967,iron[1]),(1.,8.967,g[4]),
            (1.411,8.011,iron[2]),(2.573,7.789,iron[4])],18)
    b.eased((164.713,10.531,33.514),(31.125,16.864,2.153),.45,g[4])
    # A glass lookout and a louvred motor cabinet. The ballast rides on the tail.
    b.box(164.317,10.531,40.972,13.093,13.217,13.115,m.red[4])
    industrial_sash(m,164.317,3.799,39.762,11.17,5.961,lit=True)
    for i in (-1,1):
        rotate(b,pi*.5*i,(164.317+6.577*i,10.531,39.762))
        industrial_sash(m,0.,-.262,0.,10.16,5.961,posts=2,lit=i>0)
        rotate(b)
    outline(b,m.cap,(157.583,3.447,171.633,17.317),47.166,1.335,iron[3],snow=m.snow[6])
    for i in range(4):
        b.box(176.456,10.531,35.594+1.917*i,10.57,16.369,1.786,iron[3+i%2])
    louver(m,176.718,2.469,38.61,6.997,5.431,g)
    b.lathe((164.,11.,48.331),[(0.,1.583,iron[2]),(1.227,1.559,iron[4]),
            (1.299,1.003,iron[2]),(2.967,.911,m.c.berry),(3.541,.429,m.c.berry)],9)
    # The boom tapers toward its end pulley. The separate return line passes over the kingpost.
    for s in (-1,1):
        y=10.531+s*4.227
        a = Vector((153.648,y,34.041))
        q = Vector((111.146,y,59.289))
        v = a+Vector((.73,0.,8.611))
        u = q+Vector((.616,0.,3.143))
        for t,w in ((a,q),(v,u)):
            girder(m,t,w,1.015,g)
        for j in range(10):
            p = (a if j%2==0 else v).lerp(q if j%2==0 else u,j/10.)
            w = (v if j%2==0 else a).lerp(u if j%2==0 else q,(j+1)/10.)
            brace(b,p,w,1.213,1.016,g[4])
            if s<0 and j%2==1:
                b.bore(p,p+Y*8.454,.622,g[3],7)
        pivot = Vector((157.671,y,63.979))
        girder(m,(155.814,y,34.461),pivot,1.212,g)
        girder(m,(176.781,y,41.479),pivot,.956,g)
        b.bore(u,pivot,.343,iron[3],6)
        cable(b,q+Z*4.222,pivot+Z*1.284,1.309,.316,iron[1],n=9)
        sheave(m,pivot.x,y,pivot.z,2.435)
        sheave(m,q.x,y,61.01,2.873)
    b.bore((157.671,5.833,63.979),(157.671,15.229,63.979),1.136,g[5],10)
    b.bore((111.146,5.832,61.01),(111.146,15.23,61.01),1.182,g[4],10)
    for s in (-1,1):
        b.bore((111.146+2.073*s,10.531,61.01),(111.146+1.881*s,10.531,36.792),.241,iron[2],7)
    sheave(m,111.146,10.531,61.01,2.639)
    sheave(m,111.146,10.531,36.792,2.409)
    b.bore((111.146,10.531,36.792),(111.146,10.531,34.996),1.314,g[4],7)
    grab(m,111.146,10.531,35.182)


def scale_house(m):
    b,cap,iron=m.b,m.cap,m.jet
    rect = (4.693,10.276,75.371,88.463)
    m.shell(rect,48.761,m.brick,step=8.133,row=3.031)
    for x in (6.67,27.218,52.782,73.39):
        b.box(x,9.968,24.728,3.286,2.761,47.627,m.brick[3])
        for h in (1.54,25.968,45.977):
            b.eased((x,9.412,h),(4.294,3.614,2.466),.181,m.lime[4],n=1)
        b.box(x,8.371,12.548,.984,1.071,19.938,m.brick[5])
    for x in (16.837,63.163):
        for h in (6.731,29.271):
            industrial_sash(m,x,9.746,h,14.462,14.341,posts=4,rows=3,lit=h<18. or x>40.)
    for side,(a,p,span) in enumerate(faces(rect)[1:]):
        rotate(b,a,p)
        for i in range(4):
            if side==0 and i>0:continue
            x = span*(i+.5)/4
            for h in (7.114,28.181):
                industrial_sash(m,x,-.284,h,11.631,13.119,lit=i%2==1)
        rotate(b)
    m.door_at(rect[1],paint=m.sage,trim=m.lime,glass=m.warm)
    for x in (30.572,49.428):
        lamp(b,m,x,8.52,14.294)
    m.shed((26.216,2.113,53.784,11.247),22.181,2.461,m.sage,iron)
    girder(m,(4.1,8.189,24.419),(75.917,8.189,24.419),1.369)
    nameboard(b,m,"ORE SCALE",40.,6.391,26.917,1.227,iron[1],m.cream)
    dial(b,(40.,8.981,39.492),8.163,.944)
    for x in (28.,52.):
        star(b,(x,8.394,39.484),2.296,m.gold)
    seamed_roof(b,cap,m,(2.49,7.476,77.418,90.893),48.684,14.876,m.sage,iron,bays=11)
    louver(m,40.,8.155,54.311,19.743,6.738)
    round_stack(m,21.,67.,47.36,84.47,5.524)
    round_stack(m,21.,46.,47.36,75.47,4.461)


def shed(m):
    b, cap, iron = m.b, m.cap, m.jet
    rect = (74.912,23.716,186.231,88.721)
    m.shell(rect,37.941,m.plum,trim=iron,step=10.716,row=3.239)
    for i in range(5):
        x = 85.878+22.23*i
        industrial_sash(m,x,23.154,21.894,17.163,12.962,posts=4,rows=3,lit=i in (1,2,4))
        louver(m,x,23.315,11.641,13.331,8.271)
    for i in range(6):
        x = 75.648+21.932*i
        girder(m,(x,22.324,.316),(x,22.324,38.123),1.362)
        b.box(x,22.238,1.071,3.751,3.716,2.142,m.ledge[4])
    for a,p,n in ((pi/2,(186.231,23.716,0),3),(pi,(186.231,88.721,0),5)):
        rotate(b,a,p)
        for j in range(n):
            industrial_sash(m,11.11+21.536*j,-.317,11.731,14.65,18.4,rows=4,lit=j%2==0)
        rotate(b)
    girder(m,(74.231,22.22,18.334),(186.274,22.22,18.334),1.389)
    # Sawtooth roof with vertical lights, faced away from the haze on the lake.
    for i in range(3):
        front = 23.241+22.197*i
        rear = front+22.197
        z = 49.047
        for a,p in ((pi*.5,(186.017,front,0)),(-pi*.5,(75.331,rear,0))):
            rotate(b,a,p)
            edge = 0. if a>0. else 22.197
            b.relief([(0.,37.533),(22.197,37.533),(edge,z)],1.832,2.327,iron[3])
            brace(b,(edge,-.652,z-.763),(22.197-edge,-.652,37.22),1.041,.923,m.lime[5])
            rotate(b)
        for j in range(6):
            x = 84.463+j*18.371
            industrial_sash(m,x,front,38.407,17.607,9.347,posts=4,lit=i==1 and j%2==0)
        b.prism([(74.798,front-1.177,z),(187.336,front-1.177,z),
                 (187.336,rear,37.624),(74.798,rear,37.624)],Z*1.29,m.tin[4])
        cap.prism([(74.917,front-.921,z+1.136),(187.137,front-.921,z+1.136),
                   (187.137,rear,38.76),(74.917,rear,38.76)],Z*1.827,m.snow[6])
        for j in range(17):
            x = 75.482+6.959*j
            b.bore((x,front-1.177,z+1.287),(x,rear,38.911),.393,iron[6],6)
    tracks(m,136.348,10.531,0.,107.216)
    hopper(m,111.146,10.531,0.,m.sage,False)
    hopper(m,140.675,10.531,0.)
    for x in (82.382,185.704):
        for s in (-1,1):
            p=Vector((x,10.531+s*3.875,1.358))
            b.bore(p,p+Z*3.86,1.029,iron[3],7)
            b.bore(p+Z*3.831,p+Z*5.17,1.133,m.wheat[5],7)
    # Counterbalanced rail signal. The switch and marked drawing-up point
    # sit in front of the scale, fully inside the warehouse apron.
    for x in (125.793,155.556):
        b.bore((x,3.217,.02),(x,3.217,5.538),.477,iron[2],7)
        b.front((x,3.181,5.018),(2.799,.957,2.779),.631,m.wheat[5],2)
        b.box(x,2.644,5.018,1.836,.126,.548,iron[1])
    b.lathe((87.,4.201,0.),[(0.,2.036,iron[2]),(2.917,1.423,iron[3]),
          (3.981,1.069,iron[5]),(12.862,.611,m.milk[5]),(13.62,.934,iron[2])],8)
    b.front((87.,4.133,14.569),(4.108,3.133,8.612),1.222,iron[1],3)
    for i,ink in enumerate((m.sea,m.cream,m.c.berry)):
        p=Vector((87.,2.674,11.975+2.59*i))
        b.bore(p,p-Y*.674,1.157,iron[4],9)
        b.bore(p-Y*.624,p-Y*.849,.879,ink if i else m.glaze[1],10)
    for h in (11.,32.581):
        b.bend([(186.031,24.731,h),(188.216,24.731,h),(188.216,86.316,h),
                (186.031,86.316,h)],.536,m.brick[4],8)
        for y in (26.232,45.131,66.663,84.747):
            b.box(187.004,y,h,2.484,.82,.792,iron[3])
            b.bore((188.216,y-.471,h),(188.216,y+.471,h),.897,iron[5],8)
    unloader(m)


m = Lot("oreworks","Ore scale",192,96)
scale_house(m)
shed(m)
m.finish()
