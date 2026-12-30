"""Pine Camp side street, the ranger station and the gym terrace in Brainerd.

Each threshold is 24 source pixels from the west end of its own 64-pixel lot.
The seven door paintings in brainerd_streets are otherwise indistinguishable.
"""

from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_art import bead, blade, ray
from northstar_districts import (
    awning, faces, lake_chair, lamp, log_walls, nameboard, outline, seamed_roof, shingled_pitch,
)
from northstar_duluth import Lot
from northstar_farmstead import brace, star
from northstar_housewares import X, Y, Z
from northstar_navigation import panes, rotate


def camp(name,title):
    return Lot(name, title, 64, 64, door=24, town="Brainerd")


def lodge(m,rect,wall,timber,paint):
    b, cap = m.b, m.cap
    outline(b,cap,rect,0.,3.833,m.ledge[3],over=1.671,r=.483)
    outline(b,cap,rect,3.611,.967,m.ledge[5],over=1.885)
    log_walls(b,m,rect,4.492,wall-4.462,timber,row=3.61)
    outline(b,cap,rect,wall-.573,1.531,paint[2],over=2.17)
    # Keep the windows clear of the rounded outside faces of the logs.
    for i,(a,p,length) in enumerate(faces(rect)[1:]):
        rotate(b,a,p)
        count = 2+i%2
        for j in range(count):
            panes(b,length*(j+.5)/count,-1.771,10.572,10.381,12.75,paint,i==j,False)
        rotate(b)
    m.door_at(rect[1]-1.824,paint=paint,trim=m.milk)


def double_oars(m,p,height,ink,gap):
    """Two varnished paddles with blade shoulders, spines and palm grips."""
    b = m.b
    for s in (-1,1):
        u = Vector((s*gap,0.,height))
        center = Vector(p)
        a = center-u*.5
        q = center+u*.5
        b.bore(a+u*.234,q,.671,m.sand[5],8)
        b.bore(q-X*1.714,q+X*1.714,.763,ink[4],8)
        face = Vector((u.z,0.,-u.x)).normalized()*2.949
        path = [a+u*t+face*w for t,w in
                ((0.,-.594),(.041,-.901),(.167,-1.),(.259,-.62),
                 (.351,0.),(.259,.62),(.167,1.),(.041,.901),(0.,.594))]
        b.relief([(v.x,v.z) for v in path],center.y+.275,.622,ink[4])
        b.bore(a-Y*.352+u*.071,a-Y*.352+u*.347,.315,ink[6],6)
        b.bore(a-Y*.306+u*.093-face*.88,a-Y*.306+u*.093+face*.88,.472,m.milk[6],7)


def dry_rack(m):
    b, cap = m.b, m.cap
    for x in (37.184,56.792):
        b.eased((x,5.997,6.831),(1.998,2.493,13.662),.387,m.jet[3],n=2)
        b.box(x,6.,1.076,3.832,8.763,2.152,m.jet[2])
    for z in (4.783,11.84):
        b.box(47.,5.63,z,22.641,1.373,1.358,m.sand[3])
    double_oars(m,(47.,4.543,13.156),23.216,m.red,9.942)
    b.lathe((57.235,8.937,0.),[(0.,2.093,m.jet[3]),(5.921,2.497,m.jet[5]),
              (6.121,2.61,m.gold[3]),(6.331,2.261,m.red[5])],12)
    b.bore((57.883,8.66,6.219),(59.469,8.511,12.472),.483,m.sand[4],6)
    cap.eased((47.,5.681,12.823),(22.695,1.582,.783),.333,m.snow[6])


def paddle():
    m = camp("twinpaddles","Two red paddles")
    b, cap = m.b, m.cap
    lodge(m,(5.834,14.55,58.192,58.131),27.831,m.c.ash,m.glaze)
    panes(b,10.861,12.664,10.791,5.931,12.767,m.milk,True,False)
    panes(b,46.162,12.672,10.784,17.734,12.931,m.milk,False,False)
    lamp(b,m,34.262,11.966,19.626,m.jet)
    shingled_pitch(b,cap,m,(2.719,7.211,61.282,62.232),29.763,23.372,
                   m.c.ash,m.red,m.sand,seed=12)
    m.port((32.,10.226,37.17),5.471,m.milk,lit=True)
    for side in (-1,1):
        brace(b,(32.+side*7.,10.,30.948),(32.+side*12.781,10.,38.248),
              1.483,1.736,m.sand[4])
    dry_rack(m)
    m.stack(48.561,47.172,30.,52.718,m.ledge,r=3.188)
    m.finish()


def seedling(m,point,size,salt):
    b = m.b
    root = Vector(point)
    b.lathe(root,[(0.,size*.581,m.plum[2]),(size*1.117,size*.816,m.brick[4]),
                  (size*1.126,size*.936,m.brick[2]),(size*1.313,size*.937,m.brick[6]),
                  (size*1.314,size*.777,m.c.walnut[1])],n=9)
    for j in range(7):
        a = j*2.37+salt
        leaf = ray(a)
        blade(b,root+Z*size*1.3,leaf*size*(.477+j*.167)+Z*size*(1.751-.232*j),
              ray(a+pi/2)*size*.479,Z*size*.621,
              (m.sage[2],m.sage[4+j%2],m.glaze[5+j%3]),broad=True)
    for j in range(3):
        a = ray(j*2.36)*size*.581
        bead(b,root+a+Z*size*2.363,Z*size*.763,size*.443,(m.red[4],m.red[6]),7)


def cold_frame(m):
    """A half-round lean-to greenhouse with brass vents and seed flats."""
    b, cap = m.b, m.cap
    low, high = 7.713, 53.666
    cx, z, r = 48.631, 15.587, 12.18
    length = high-low
    center = Vector((cx,low,z))
    def arch(k,y=0.,lift=0.):
        a = k*pi/10
        return center+Y*y+Vector((cos(a),0.,sin(a)))*(r+lift)
    b.box(cx,low+length*.5,z*.5,r*2,length,z,m.sage[2])
    for i in range(10):
        shade = m.pane[3+i%3]
        b.panel([center,arch(i),arch(i+1)],shade)
        b.panel([center+Y*length,arch(i+1,length),arch(i,length)],m.pane[3])
        b.bore(center,arch(i),.379,m.sage[1],5)
        b.prism([arch(i),arch(i,length),arch(i+1,length),arch(i+1)],
                -Z*.36,m.pane[5-(i//2)%3])
        b.bore(arch(i),arch(i,length),.278,m.glaze[2],6)
        if 2 <= i < 8:
            cap.prism([arch(i,0.,.4),arch(i,length,.4),arch(i+1,length,.4),arch(i+1,0.,.4)],
                      Z*.937,m.snow[6-i%2])
    for i in range(6):
        p = length*i/5
        b.bend([arch(j,p,.125) for j in range(11)],.521,m.sage[2],6)
        b.bore(arch(0,p)-Z*15.,arch(0,p),.61,m.sage[3],6)
        if i < 5:
            b.box(cx+r+.036,low+p+length*.10,9.087,.231,length*.191,12.482,
                  m.warm if i==2 else m.pane[4])
    for y in (low,high):
        b.box(cx,y,9.498,2*r-.636,.424,11.81,m.pane[4])
        for j in (-1,0,1):
            b.box(cx+6*j,y-.325,9.372,.834,.813,12.319,m.sage[1])
        for h in (4.035,15.323):
            b.box(cx,y-.194,h,r*2+.564,1.141,1.266,m.milk[3])
    for i in range(3):
        seedling(m,(40.871+i*7.577,4.329,0.),2.211+.534*(i%2),i)


def garden():
    m = camp("berryglass","Pine Camp growing room")
    b, cap = m.b, m.cap
    lot = (4.271,11.785,36.761,59.531)
    m.shell(lot,33.341,siding=m.sage,trim=m.milk,row=2.438)
    m.door_at(11.725,paint=m.sand,trim=m.milk)
    for i in range(3):
        rotate(b,-pi/2,(4.271,59.531,0.))
        panes(b,8.113+15.51*i,-.271,9.342,9.368,14.124,m.lime,i==2,True)
        rotate(b)
    panes(b,10.,11.563,10.242,6.381,12.384,m.milk,True,False)
    rotate(b,pi,(36.761,59.531,0.))
    for x in (8.125,24.375):
        panes(b,x,-.234,10.872,9.219,13.679,m.lime,False,False)
    rotate(b)
    m.hip((1.864,9.316,39.57,61.875),35.565,16.532,m.glaze,ridge=(.092,.532))
    m.shed((12.512,4.465,35.628,11.743),27.727,3.553,m.blue,m.milk,count=5)
    lamp(b,m,13.662,10.37,18.551,m.gold)
    m.stack(12.328,47.473,38.631,56.123,m.brick)
    cold_frame(m)
    seedling(m,(7.849,6.13,0.),3.971,4)
    m.finish()


def fountain_jug(m):
    b = m.b
    # Two cherries hanging over the lip of the lemonade crock.
    p = Vector((44.371,7.874,9.212))
    b.lathe(p,[(0.,2.912,m.sage[1]),(1.721,3.373,m.sage[4]),(2.216,2.739,m.gold[3]),
                (3.249,3.483,m.sand[3]),(8.496,3.323,m.wheat[5]),(9.643,2.851,m.wheat[6]),
                (10.371,3.167,m.milk[6]),(10.648,2.653,m.sand[5])],n=16)
    b.knob(p-Y*3.32+Z*3.654,.781)
    b.bore(p+Z*9.631,p+Z*13.792+X*2.41,.288,m.red[4],7)
    for i in (-1,1):
        q = p+Vector((i*1.621,-3.421,8.732))
        b.bend([q+Z*1.831,p-Y*2.666+Z*12.,p+Z*10.12],.164,m.sage[2],6)
        bead(b,q,Z*2.554,1.38,(m.red[3],m.red[5]),10)
    for j in range(2):
        b.lathe((50.983+j*3.862,6.269,9.224),[(0.,1.313,m.glaze[2]),
                (3.917,1.764,m.milk[6]),(4.141,1.713,m.glaze[5]),
                (4.145,1.547,m.wheat[5])],n=10)


def cafe():
    m = camp("trailcafe","Trail Café")
    b, cap = m.b, m.cap
    lot = (4.231,13.721,59.935,59.436)
    m.shell(lot,29.791,siding=m.wheat,trim=m.red,row=2.079)
    m.returns(lot,[8.863],m.milk,w=9.577,h=14.572,arch=True)
    m.door_at(13.551,paint=m.red,trim=m.milk)
    panes(b,9.72,13.388,10.,6.189,12.791,m.milk,True,False)
    panes(b,46.515,13.399,9.523,18.347,11.922,m.milk,True,False)
    for x in (37.464,55.472):
        for y in (5.714,10.721):
            b.box(x,y,4.,1.443,1.446,8.,m.sage[3])
    b.eased((46.741,8.571,8.368),(23.968,10.383,1.682),.785,m.sand[2])
    b.eased((46.735,8.622,8.937),(24.117,10.447,.632),.453,m.milk[5])
    fountain_jug(m)
    m.hip((2.275,10.718,61.685,61.441),31.173,11.369,m.red,ridge=(.784,.572),trim=m.milk)
    m.hip((10.171,23.741,53.312,51.127),44.912,5.763,m.red,ridge=(.361,.03),trim=m.milk)
    b.box(31.74,37.378,42.651,40.842,24.391,5.324,m.jet[2])
    for i in range(6):
        b.box(15.177+i*6.541,24.993,42.467,5.526,.611,3.582,m.warm)
    awning(b,cap,m,32.,13.583,26.319,56.892,10.831,3.716,13,m.red,m.milk)
    nameboard(b,m,"CAFE",31.9,10.583,32.16,1.376,m.sage[2],m.milk[6])
    m.stack(45.162,44.291,40.338,55.486,m.brick)
    m.finish()


def watch():
    """The SURF ranger's lookout. Keep the lower porch clear of the doorway."""
    m = camp("pinetower","Pine Camp ranger station")
    b, cap = m.b, m.cap
    lodge(m,(5.794,15.853,58.113,58.183),30.783,m.sand,m.sage)
    for x,w in ((10.932,5.527),(45.154,16.743)):
        panes(b,x,13.943,9.827,w,14.872,m.milk,True,False)
    m.shed((3.491,5.391,60.342,15.396),30.57,4.831,m.sage,m.sand,count=9)
    for x in (6.,35.729,57.85):
        b.lathe((x,6.271,0.),[(0.,1.631,m.ledge[2]),(6.785,1.63,m.ledge[4]),
                  (7.152,1.79,m.ledge[5]),(7.66,1.212,m.c.walnut[2]),
                  (26.113,1.183,m.c.walnut[4])],n=8,smooth=False)
    nameboard(b,m,"RANGER",24.,5.353,28.297,1.137,m.sage[1],m.milk[6])
    lamp(b,m,13.991,13.359,18.423,m.jet)
    m.hip((2.472,11.738,61.525,61.472),32.783,12.712,m.sage,ridge=(.662,.531))
    deck = (24.615,18.982,58.732,53.369)
    room = (29.258,24.312,54.477,48.863)
    for x in (28.77,54.378):
        for y in (23.23,49.181):
            b.box(x,y,41.88,2.261,2.276,15.633,m.c.ash[2])
    outline(b,cap,deck,45.764,2.567,m.c.ash[2])
    outline(b,cap,deck,48.096,.817,m.sand[4],snow=m.snow[6])
    b.box(41.867,36.587,57.351,25.22,24.55,17.36,m.sage[3])
    for i,(a,p,length) in enumerate(faces(room)):
        rotate(b,a,p)
        for j in range(3):
            b.box(length*(j+.5)/3,-.157,59.167,length/3-.831,.743,9.123,
                  m.warm if (j+i)%3==0 else m.pane[4+j%2])
        for z in (54.536,63.783):
            b.box(length*.5,-.617,z,length+.871,1.64,1.27,m.milk[4])
        rotate(b)
    l,f,r,v = deck
    for y in (f,v):
        m.rail((l,y,48.531),(r,y,48.531),5.353,m.jet)
    for x in (l,r):
        m.rail((x,f,48.531),(x,v,48.531),5.353,m.jet)
    m.hip((26.721,21.767,57.042,51.431),66.194,10.693,m.sage,ridge=(.115,.114),trim=m.sand)
    b.bore((41.85,36.67,75.),(41.85,36.67,91.),.526,m.gold[5],7)
    # Wind pennant folded over the lower grommet.
    b.relief([(41.72,90.57),(31.241,87.724),(25.411,83.962),
              (32.891,84.245),(41.72,82.737)],36.894,.708,m.red[4])
    m.stack(13.624,43.181,36.442,52.731,m.ledge,r=3.16)
    lake_chair(b,47.541,7.36,.004,-.158,m.sage,.82)
    m.finish()


def running():
    m = camp("finishline","Gym terrace coach")
    b, cap = m.b, m.cap
    lot = (4.721,12.33,59.132,59.613)
    m.shell(lot,32.,siding=m.blue,trim=m.milk,row=2.171)
    m.returns(lot,[9.471],m.milk,arch=False,h=13.976)
    m.door_at(12.257,paint=m.sand,trim=m.milk)
    panes(b,10.729,12.122,10.369,6.623,13.193,m.milk,True,False)
    panes(b,46.719,12.127,10.369,17.275,13.193,m.milk,False,False)
    m.hip((2.372,8.664,61.811,62.12),33.443,14.168,m.jet,trim=m.sand,ridge=(.262,.187))
    m.shed((12.42,5.846,35.617,12.163),26.697,3.142,m.sand,m.milk,count=5)
    lamp(b,m,34.248,11.768,19.542)
    for x in (36.,57.292):
        b.box(x,6.,11.428,1.382,1.562,22.856,m.red[3])
        b.box(x,6.,1.321,4.726,4.53,2.642,m.ledge[4])
        b.bore((x,6.,22.651),(x,11.964,22.631),.437,m.jet[2],6)
        bead(b,Vector((x,6.,22.462)),Z*2.964,1.386,(m.gold[3],m.gold[5]),8)
    for j in range(7):
        # Checkered ribbon between the two upright hurdles.
        x = 36.+j*3.042
        for k in (0,1):
            z = 17.47+k*2.681
            b.box(x+1.521,6.163,z,3.042,.724,2.681,m.milk[6] if (k+j)%2 else m.jet[1])
    for j in range(2):
        b.box(46.657,6.,4.854+j*3.,19.948,.72,1.314,m.sand[3])
    # A silver second-place medal with a pair of folded tails.
    for s in (-1,1):
        brace(b,(45.531+s,10.577,34.12),(45.531+s*5.384,10.577,27.837),
              3.781,.744,m.red[4])
    m.port((45.531,10.252,35.862),4.397,m.zinc,lit=False,bars=False)
    star(b,(45.531,9.352,35.862),3.371,m.gold)
    m.stack(15.485,36.291,36.212,52.248,m.ledge)
    m.finish()


def sample_quilt(m,p,n=5):
    """Two-color triangular strip pieced around a small blue lake."""
    b = m.b
    w = 4.158
    x,y,z = p
    b.front(p,(n*w+1.143,.827,n*w+1.143),.734,m.red[3],2)
    for j in range(n):
        for i in range(n):
            x0,z0 = x+(i-.5*n)*w,z+(j-.5*n)*w
            points = [(x0,z0),(x0+w,z0),(x0+w,z0+w),(x0,z0+w)]
            if (i+j)%2:
                points = points[1:]+points[:1]
            ink = m.glaze[4] if 1 <= i < n-1 and 1 <= j < n-1 else m.sand[5]
            b.relief(points[:3],y-.369,.217,m.milk[6])
            b.relief([points[0],points[2],points[3]],y-.372,.217,ink)
    star(b,(x,y-.65,z),w*1.361,m.gold)


def quilting():
    m = camp("southquilt","Water tower quilt house")
    b, cap = m.b, m.cap
    lot = (4.412,14.358,59.482,59.529)
    m.shell(lot,31.651,siding=m.plum,trim=m.milk,row=2.763)
    m.returns(lot,[8.878],m.milk,arch=True,h=13.19)
    m.door_at(14.17,paint=m.glaze,trim=m.milk)
    panes(b,9.77,14.3,9.781,6.254,13.716,m.milk,True,True)
    panes(b,46.683,14.131,10.747,14.983,12.352,m.lime,False,False)
    seamed_roof(b,cap,m,(1.986,9.116,61.74,61.891),32.954,17.427,m.plum,m.milk)
    m.port((31.874,9.582,38.893),4.538,m.milk,lit=True)
    m.shed((3.318,4.238,60.72,14.327),29.127,4.322,m.blue,m.milk,count=10)
    lamp(b,m,13.451,13.124,18.937,m.gold)
    for x in (5.141,34.116,58.958):
        b.box(x,5.648,12.385,1.568,1.565,24.77,m.milk[5])
        b.box(x,5.648,2.771,2.651,2.623,5.542,m.plum[3])
    b.bore((34.116,5.648,22.776),(58.958,5.648,22.776),.547,m.sand[3],8)
    sample_quilt(m,(46.535,5.271,12.022))
    for x in (38.643,54.217):
        b.box(x,5.151,22.34,.953,1.621,2.391,m.sand[5])
    seedling(m,(9.721,6.378,0.),2.95,5)
    m.stack(18.78,44.339,37.713,54.967,m.brick)
    m.finish()


def creel(m,p,r):
    b = m.b
    b.lathe(p,[(0.,r*.76,m.sand[1]),(r*.79,r,m.sand[3]),
               (r*1.31,r*.971,m.sand[4]),(r*1.49,r*.79,m.sand[2]),
               (r*1.522,r*.731,m.c.walnut[1])],n=14)
    for j in range(4):
        b.hoop(p+Z*r*(.246+.326*j),r*(.863+j*.114 if j<2 else 1.),.381,m.wheat[4],n=14,sides=5)
    for i in range(12):
        v = ray(i*tau/12)
        b.bend([p+v*r*.76,p+v*r+Z*r*.731,p+v*r+Z*r*1.26,p+v*r*.839+Z*r*1.442],
               .237,m.sand[2],5)
    b.bend([p+Vector((r*cos(i*pi/12),0.,r*(1.196+sin(i*pi/12)))) for i in range(13)],
           .483,m.c.walnut[4],6)


def tackle():
    m = camp("willowcreel","Creel maker")
    b, cap = m.b, m.cap
    lodge(m,(5.778,16.542,58.091,58.121),26.421,m.c.walnut,m.sand)
    panes(b,10.987,14.638,8.815,6.356,13.143,m.milk,True,False)
    panes(b,45.714,14.636,8.815,16.714,12.619,m.sand,True,False)
    shingled_pitch(b,cap,m,(2.848,8.839,61.474,62.16),28.472,14.883,
                   m.c.ash,m.jet,m.glaze,seed=8)
    m.port((32.,11.383,33.926),3.934,m.sand,lit=False)
    lamp(b,m,34.491,13.742,19.127)
    creel(m,Vector((42.451,7.351,0.)),5.492)
    creel(m,Vector((52.584,6.425,0.)),4.116)
    # Three spare rods behind the woven handles.
    for j in range(3):
        p = Vector((41.37+j*4.33,12.416,.293))
        axis = Vector((3.216+j*2.237,-2.882,22.451+j*1.827))
        b.bore(p,p+axis,.619,m.sand[5],7,.213)
        b.bore(p,p+axis*.334,.827,m.jet[3],7)
        b.hoop(p+axis*.347,1.328,.491,m.red[4],axis=Y,n=11,sides=6)
    m.stack(17.153,44.431,31.763,47.991,m.ledge)
    m.finish()


paddle()
garden()
cafe()
watch()
running()
quilting()
tackle()
