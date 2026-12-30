"""Duluth's west dock. The weigh office, tool shop and training floor."""

from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_districts import awning, faces, lamp, nameboard, outline, seamed_roof
from northstar_docks import barrel_roof, industrial_sash, rope_drum
from northstar_duluth import Lot
from northstar_farmstead import brace, star
from northstar_housewares import X, Y, Z
from northstar_ironrange import girder, louver
from northstar_navigation import rotate


def balance(m,x,y,z):
    # A poise, two concave pans and their three chains, in front of the bonded desk.
    b,g = m.b,m.gold
    p=Vector((x,y,z))
    b.lathe(p,[(0.,5.963,g[1]),(.978,5.831,g[4]),(1.481,3.371,g[3]),
               (2.71,2.118,g[5]),(3.643,1.182,g[4]),(13.976,.716,g[4]),
               (16.371,1.817,g[3]),(17.348,1.778,g[4]),(20.386,.146,g[6])],12)
    b.bend([p+Vector((s,0.,15.778-.136*abs(s))) for s in range(-12,13,4)],
           .673,g[5],7)
    b.bore(p+Z*16.,p+Z*16.-Y*1.971,1.351,m.jet[2],12)
    b.bore(p+Z*16.-Y*1.926,p+Z*16.-Y*2.177,.84,m.cream,10)
    for s in (-1,1):
        q=p+X*(s*11.568)+Z*3.313
        b.lathe(q,[(0.,1.361,g[2]),(.761,3.389,g[4]),(2.276,4.733,g[4]),
            (2.683,4.731,g[6]),(2.777,4.266,g[5]),(.433,1.097,g[3])],16)
        for j in range(3):
            a=tau*j/3.+.211
            b.bore(q+Z*10.79,q+Vector((cos(a)*4.625,sin(a)*4.625,2.549)),.172,g[5],6)
        b.hoop(q+Z*10.783,.653,.218,g[5],Y,10,5)


def dispatch():
    m=Lot("dispatch","Cargo office",96,64)
    b,cap,trim=m.b,m.cap,m.jet
    rect=(5.327,12.977,90.673,57.78)
    m.shell(rect,29.236,m.lime,trim=m.sage,step=10.418,row=3.867)
    m.door_at(rect[1],paint=m.red,trim=trim)
    m.returns(rect,[8.528],trim,w=10.371,h=13.762,spacing=18.312)
    for x in (8.214,28.314,51.686,88.197):
        b.box(x,12.489,14.169,3.316,3.263,28.324,m.sage[3])
        for z in (2.,26.4):
            b.box(x,12.041,z,4.787,4.111,3.542,trim[4])
    industrial_sash(m,18.336,12.567,8.688,12.714,13.96,lit=True)
    for x in (31.112,48.888):
        lamp(b,m,x,10.516,15.9)
    m.shed((27.682,4.039,51.446,13.431),24.471,1.489,m.sage,trim)
    nameboard(b,m,"CARGO",39.561,3.647,26.217,.998,m.sage[1],m.cream)
    # A projecting scale platform. Keep the pans behind the edge of its sunshade.
    b.front((69.883,12.35,14.536),(31.847,2.226,21.813),1.446,m.sage[2])
    for j in range(10):
        b.box(55.871+3.127*j,11.086,14.535,2.754,.666,18.84,m.sage[1+j%2])
    b.eased((69.884,7.22,1.688),(34.813,12.737,3.267),.417,trim[2])
    b.eased((69.884,7.22,3.587),(35.217,12.926,1.04),.473,m.gold[4])
    balance(m,69.884,6.562,4.104)
    awning(b,cap,m,69.827,12.146,28.636,36.471,10.284,3.11,11,m.red,m.milk)
    m.hip((2.787,9.717,93.213,60.577),30.31,14.94,m.sage,ridge=(.669,.387),trim=trim)
    loft = (22.185,24.533,73.815,46.224)
    b.box(48.,35.378,45.328,51.63,21.691,12.973,m.sage[2])
    for a,p,w in faces(loft):
        rotate(b,a,p)
        industrial_sash(m,w*.5,-.38,44.876,w-2.355,6.254,
                        posts=round(w/5.991),rows=2,lit=a in (0.,pi))
        rotate(b)
    m.hip((20.341,22.563,75.659,48.194),53.147,5.89,m.red,trim=trim)
    for i in range(2):
        rope_drum(m,(9.477+i*9.415,6.144,.021),3.924-i*.62)
    m.finish()


def wrench(m,p,v,l,r):
    b,metal=m.b,m.zinc
    q=p+v*l
    top = Y.cross(v)
    b.bore(p,q,.422*r,metal[3],9)
    b.hoop(p,r*.721,.314*r,metal[5],Y,16,6)
    def at(a,t):
        h=q+v*t*r+top*a*r
        return h.x,h.z
    jaw=[(-1.,.081),(-.933,-.439),(-.374,-.887),(.364,-.919),(.993,-.426),
         (1.031,.317),(.62,.906),(.47,.761),(.514,.057),(.054,-.352),
         (-.559,.021),(-.53,.806),(-.762,.918)]
    b.relief([at(a,t) for a,t in jaw],q.y+r*.332,.664*r,metal[5])


def tools():
    m=Lot("toolbench","Tool exchange",96,64)
    b,cap,iron=m.b,m.cap,m.jet
    rect=(5.079,11.116,90.921,57.781)
    m.shell(rect,31.177,m.brick,trim=m.plum,step=7.181)
    outline(b,cap,rect,29.531,1.576,m.lime[4],over=1.73)
    m.returns(rect,[8.173],iron,w=10.,h=13.561,spacing=15.319,arch=True)
    m.door_at(rect[1],paint=m.wheat,trim=iron,glass=m.sea)
    for x in (30.417,49.583):
        lamp(b,m,x,9.961,14.218)
    industrial_sash(m,17.,10.845,7.147,17.833,16.611,rows=3,lit=True)
    industrial_sash(m,69.54,10.845,8.364,30.116,16.863,posts=6,rows=3)
    girder(m,(5.,9.136,26.341),(91.,9.136,26.341))
    m.shed((4.136,3.981,51.688,11.579),24.431,2.386,iron,m.lime,11)
    nameboard(b,m,"TOOLS",40.,8.271,28.267,1.031,iron[1],m.cream)
    # A cut gable at the bench end. The spare handles in the rack are for the
    # customer who's back for a third shovel handle.
    seamed_roof(b,cap,m,(48.,7.752,93.287,60.278),31.941,15.882,
                m.plum,m.lime,8)
    m.hip((2.719,7.748,51.627,60.276),32.23,12.437,m.jet,ridge=(.116,.622))
    m.stack(18.,43.,35.718,55.691,m.brick)
    q=Vector((70.628,7.945,37.469))
    b.bore(q,q+Y*3.296,7.731,iron[1],20)
    b.lathe(q,[(0.,10.984,iron[2]),(1.139,10.981,m.gold[4]),(1.362,9.661,iron[2]),
               (2.647,9.336,iron[3])],24,-Y)
    v=Vector((.624,0.,.782))
    wrench(m,q-v*7.796-Y*3.811,v,15.331,3.019)
    u=Vector((-.668,0.,.744))
    p=q-u*8.461-Y*5.413
    b.bore(p,p+u*16.828,.987,m.sand[5],9)
    b.bore(p,p+u*5.613,1.229,m.red[5],9)
    for s in (-1,1):
        v=Y.cross(u)*s
        b.bore(p+u*15.866,p+u*15.866+v*4.531,1.661,iron[6],7,1.51 if s==1 else .526)
    b.box(68.,5.893,1.064,30.642,5.73,2.128,iron[3])
    for x in (53.784,82.215):
        b.box(x,6.111,6.384,1.331,3.175,12.729,m.sand[3])
    for z in (4.317,10.963):
        b.box(68.,4.818,z,29.479,1.614,1.683,m.sand[3])
    for i in range(6):
        x=56.315+i*4.664
        p=Vector((x,6.017,1.188))
        q=Vector((x+1.076,7.036,14.581+2.842*cos(i)))
        b.bore(p,q,.656,m.sand[4+i%2],7)
        if i in (0,1,5):
            b.hoop(q+Z*1.803,1.739,.455,iron[4],Y,12,6)
            b.bore(q-X*1.763+Z*1.973,q+X*1.763+Z*1.973,.583,m.red[5],7)
            b.relief([(x-2.168,6.184),(x+2.168,6.184),(x+1.833,2.874),
                      (x,1.747),(x-1.837,2.866)],6.731,1.096,m.zinc[4])
    m.finish()



def striking_bag(m,x,y,h):
    b,red = m.b,m.red
    for i in range(4):
        a=tau*i/4+.631
        b.bore((x,y,h),(x+3.046*cos(a),y+3.046*sin(a),h-5.297),.183,m.jet[5],6)
    b.lathe((x,y,h),[(-20.126,2.171,red[1]),(-19.764,3.374,red[3]),
            (-18.761,3.734,red[4]),(-17.376,3.736,m.jet[2]),(-16.641,3.808,red[4]),
            (-11.,3.763,red[5]),(-10.768,3.763,red[4]),(-8.921,3.762,m.milk[5]),
            (-7.766,3.634,red[4]),(-6.143,3.616,m.jet[2]),(-5.228,2.865,m.jet[4])],14)
    for j in range(4):
        a = j*pi/2
        q=Vector((x+3.781*cos(a),y+3.781*sin(a),h-15.99))
        b.bore(q,q+Z*4.337,.091,red[2],5)
    star(b,(x,y-3.735,h-13.491),2.082,m.gold)


def gong(m,x,y,z):
    b,metal = m.b,m.gold
    p = Vector((x,y,z))
    b.lathe(p,[(0.,10.,m.jet[2]),(1.174,10.,m.jet[4]),(1.335,9.516,m.jet[2]),
               (2.236,8.616,m.red[2]),(2.614,8.337,metal[3]),(3.105,8.108,metal[5]),
               (3.146,7.853,metal[3]),(3.159,7.34,metal[4]),(4.316,5.677,metal[3]),
               (5.351,2.357,metal[4]),(5.374,1.833,metal[1]),(6.491,1.118,m.red[4])],26,-Y)
    b.hoop(p-Y*3.853,6.322,.231,metal[5],Y,20,5)
    b.bore(p+Vector((6.318,-.924,-9.186)),p+Vector((11.736,-2.243,-4.216)),.536,m.jet[3],8)
    b.bore(p+Vector((11.736,-2.243,-4.216)),p+Vector((10.293,-3.061,.551)),.427,m.jet[4],7)
    b.lathe(p+Vector((10.293,-3.061,.551)),[(-1.485,1.137,m.red[2]),
            (-.681,1.911,m.red[4]),(.623,1.914,m.red[4]),(1.548,1.231,m.red[5])],11)


def practice():
    m = Lot("workout","Training annex",128,64)
    b,cap,steel=m.b,m.cap,m.jet
    rect=(4.991,13.91,123.009,57.621)
    m.shell(rect,31.121,m.plum,trim=steel,step=9.238,row=3.686)
    m.door_at(rect[1],paint=m.red,trim=m.lime,double=True)
    m.returns(rect,[7.238],m.lime,w=10.832,h=14.192,spacing=15.149,arch=True)
    for x in (17.698,62.302):
        industrial_sash(m,x,13.112,6.274,15.314,15.882,posts=3,rows=3,lit=x>40.)
    for x in (28.727,51.273):
        lamp(b,m,x,11.857,14.737)
    barrel_roof(m,(2.81,11.323,77.19,60.161),31.804,16.693,steel,10,glass=True)
    # A board of painted rays beneath the bell. No clock on practice day.
    for i in range(12):
        def ray(j,r):
            a=j*pi/12.
            return 40.+r*33.867*cos(a),31.948+r*14.283*sin(a)
        b.relief([(40.,31.948),ray(i,.991),ray(i+1,.991)],12.174,.471,
                 m.sage[2+i%2])
    b.box(40.,12.23,31.827,73.634,2.162,2.227,m.lime[5])
    gong(m,40.,11.754,37.824)
    m.shed((7.186,3.457,72.81,14.172),25.881,2.357,m.red,m.lime,12)
    nameboard(b,m,"PRACTICE",40.,3.619,25.772,1.025,steel[1],m.cream)
    ring=(77.316,12.779,123.629,58.489)
    outline(b,cap,ring,30.185,2.324,m.sage[3],over=1.194,snow=m.snow[6])
    m.hip((75.921,10.557,125.471,60.877),33.442,8.142,m.sage,ridge=(.549,.331))
    industrial_sash(m,99.516,13.111,14.567,38.241,14.292,posts=7,rows=3,lit=True)
    for x in (77.183,121.849):
        girder(m,(x,6.719,.319),(x,6.719,28.219),1.418)
        brace(b,(x,6.718,17.728),((83.224 if x<100 else 115.804),6.718,25.988),1.871,2.,m.sage[4])
    girder(m,(75.434,6.719,26.751),(123.601,6.719,26.751),1.616)
    for i,x in enumerate((85.411,99.517,113.623)):
        b.bore((x,13.241,26.751),(x,5.716,26.751),.711,steel[5],7)
        b.hoop((x,6.719,24.876),.897,.243,m.gold[4],Y,10,5)
        striking_bag(m,x,6.719,24.141)
    b.eased((99.517,7.543,1.733),(46.453,12.522,3.339),.742,steel[2])
    b.box(99.517,7.543,3.414,44.312,11.381,.462,m.red[3])
    m.finish()


{"dispatch":dispatch,"toolbench":tools,"workout":practice}[sys.argv[sys.argv.index("--")+1]]()
