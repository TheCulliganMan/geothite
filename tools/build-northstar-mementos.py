"""Lakeview Flat, History House and Harbor House. Objects kept by three neighbors."""

from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_agate import specimen
from northstar_art import bead, ray
from northstar_canoe import canoe
from northstar_districts import lamp, nameboard, outline, seamed_roof
from northstar_docks import industrial_sash
from northstar_duluth import Lot
from northstar_farmstead import star
from northstar_housewares import X, Y, Z
from northstar_navigation import panes, rotate
from northstar_southslope import bay
from northstar_winona import flowers


def lakeview():
    m=Lot("banded","Lakeview Flat",64,64,24)
    b,cap,stone=m.b,m.cap,m.lime
    rect=(5.012,16.637,58.988,57.783)
    m.shell(rect,42.481,m.plum,trim=m.sage)
    for z in (24.841,41.161):
        outline(b,cap,rect,z,1.997,stone[4],over=1.118)
        outline(b,cap,rect,z+1.893,.769,m.sage[3],over=1.646,snow=m.snow[5])
    m.returns(rect,[8.928,28.779],stone,w=9.444,h=11.218,spacing=15.556)
    panes(b,9.881,16.214,8.829,5.381,10.391,stone,True,True)
    bay(m,24.,16.298,28.175,27.119,11.642,m.sage,stone,depth=6.613,light=True)
    panes(b,47.149,16.072,29.317,12.416,9.675,stone,False,False)
    m.door_at(16.041,paint=m.sage,trim=stone,glass=m.cream)
    lamp(b,m,12.796,13.833,16.946)
    lamp(b,m,35.214,13.827,16.946)
    m.shed((12.217,6.216,35.783,17.541),26.672,2.688,m.sage,trim=stone)
    m.cornice(rect,43.357,stone)
    # A recessed roof terrace and a small, angled stairhead.
    outline(b,cap,rect,43.297,1.311,m.jet[3],over=2.383,snow=m.snow[6])
    for a,q in (((5.127,16.796),(58.873,16.796)),((58.873,16.796),(58.873,57.716)),
                ((58.873,57.716),(5.127,57.716)),((5.127,57.716),(5.127,16.796))):
        m.rail((*a,44.513),(*q,44.513),4.616)
    b.box(22.526,42.748,49.877,24.381,17.531,10.721,m.plum[3])
    m.hip((8.317,32.416,36.739,53.781),55.846,3.648,m.sage,trim=stone)
    industrial_sash(m,22.526,33.833,46.772,16.531,4.494,posts=4,lit=False,frame=m.sage)
    m.stack(49.,41.,43.91,57.367,m.plum,2.719)
    flowers(b,cap,m.garden,m,24.,8.111,28.254,13.142,m.sage,41)
    # The tag tied to the striped one. Two ties, a round hole and ink lines.
    industrial_sash(m,47.614,15.985,8.161,18.761,14.573,posts=4,rows=3,frame=m.sage)
    b.eased((47.644,10.862,7.364),(23.442,13.538,1.613),.627,stone[4])
    for x in (40.149,55.139):
        b.box(x,14.497,3.688,2.412,2.414,7.375,stone[3])
        b.bore((x,13.633,3.367),(x,5.233,7.127),.767,stone[4],8)
    b.eased((46.436,10.568,8.575),(14.911,7.381,.943),.652,m.c.walnut[2])
    b.eased((46.436,10.568,9.146),(14.417,7.161,.421),.537,m.gold[3])
    rotate(b,.084,(46.446,10.811,7.591))
    b.rotation=b.rotation @ Matrix.Scale(1.677,3)
    specimen(b)
    rotate(b)
    b.bend([(50.414,8.758,19.831),(53.748,8.341,18.463),(55.732,6.417,14.489),
            (54.635,5.316,12.311)],.184,m.sand[4],7)
    b.front((54.437,5.271,10.854),(4.869,.521,5.423),.841,m.milk[5])
    b.bore((54.528,5.474,12.449),(54.528,4.847,12.449),.547,m.c.walnut[3],9)
    for z,w in ((10.871,2.526),(9.637,3.538)):
        b.box(54.437,4.931,z,w,.227,.466,m.plum[3])
    flowers(b,cap,m.garden,m,8.692,10.472,2.227,8.374,m.plum,241)
    m.finish()


def winter_bell(m,x,y,z):
    b,g=m.b,m.gold
    p=Vector((x,y,z))
    b.bore(p+Z*.184,p+Z*13.431,.379,m.jet[2],9)
    bead(b,p,Z*2.821,1.417,g[3:5],10)
    # Lip of the bell has a shallow dent on the southwest face.
    last=None
    for h,r,ink in ((9.674,1.47,g[2]),(8.638,2.813,g[2]),(6.318,3.512,g[1]),
                    (4.517,4.194,g[2]),(3.023,5.476,g[3]),(2.826,6.018,g[5]),
                    (3.364,6.237,g[4]),(3.982,5.756,g[5]),(4.324,5.131,g[3]),
                    (5.513,4.537,g[4]),(8.837,3.63,g[4]),(9.691,3.229,g[5]),
                    (10.542,1.311,g[4])):
        ring=[]
        for i in range(28):
            dent=max(0.,1.-abs(i-19)*.518)*max(0.,1.-abs(h-3.618)*.221)
            ring.append(p+ray(i*tau/28)*(r-dent*.773)+Z*(h+dent*.496))
        top=b.verts(ring)
        if last:b.connect(last,top,ink)
        else:b.face(top[::-1],ink)
        last=top
    b.face(last,g[3])
    b.hoop(p+Z*11.724,1.686,.543,m.jet[3],Y,12,6)
    b.bore(p-X*10.481+Z*12.618,p+X*10.481+Z*12.618,.927,m.c.ash[2],10)
    b.bend([p+Vector((u,-.661,h)) for u,h in
            ((-7.67,12.62),(-7.66,5.113),(-6.687,1.423),(-6.808,-.971))],
           .264,m.sand[4],7)


def print_frame(m,x,y,z):
    """A sepia three-person portrait of the ore crew. Alma is smiling."""
    b,sepia=m.b,m.c.ash
    rotate(b,0.,(x,y,z))
    b.front((0.,0.,0.),(19.117,2.331,14.811),.713,m.c.walnut[1],3)
    b.front((0.,-1.154,0.),(18.421,.636,13.724),.42,m.gold[4],2)
    b.box(0.,-1.511,0.,17.279,.381,12.831,m.c.paper[5])
    b.box(0.,-1.799,.739,15.88,.266,9.984,sepia[4])
    for j,x in enumerate((-5.113,0.,5.113)):
        h=1.72+(0.,.867,.376)[j]
        b.front((x,-2.113,-2.261),(5.103,.611,4.137),1.616,sepia[1+j%2])
        b.front((x,-2.472,h-.668),(3.687,.719,4.121),1.539,sepia[5-j%2])
        b.arch(x,-2.486,h+.671,2.031,2.018,.661,sepia[2+j],count=12)
        b.front((x,-3.044,h+.624),(4.824,.478,.572),.226,sepia[1])
        for k in (-1,1):
            b.bore((x+k*.677,-2.761,h-.39),(x+k*.677,-3.123,h-.39),.237,sepia[1],7)
        if j==1:
            b.arch(x,-2.786,h-1.021,.834,.226,.237,sepia[1],
                   start=1.063*pi,end=1.937*pi,count=10)
        else:
            b.box(x,-2.922,h-1.482,1.187,.263,.232,sepia[1])
        b.box(x,-1.814,-5.411,3.539,.431,.417,sepia[3])
    rotate(b)


def history():
    m=Lot("crossingbell","History House",64,32,24)
    b,cap=m.b,m.cap
    rect=(4.284,12.491,59.716,26.749)
    m.shell(rect,28.761,m.jet,trim=m.lime)
    m.returns(rect,[8.347],m.lime,w=7.276,h=10.454,arch=True,spacing=13.221)
    m.door_at(12.019,paint=m.c.ash,trim=m.lime,glass=m.warm)
    m.cornice(rect,28.861,trim=m.lime)
    m.hip((2.117,9.939,61.883,29.634),30.175,8.117,m.plum,trim=m.lime,ridge=(.791,.144))
    lamp(b,m,10.481,11.416,15.661)
    print_frame(m,46.814,11.792,14.238)
    for z in (6.118,21.574):
        b.eased((46.814,10.174,z),(20.673,5.217,1.172),.486,m.lime[4])
    flowers(b,cap,m.garden,m,46.814,6.641,5.767,15.351,m.plum,306)
    for x in (12.927,35.073):
        for y in (6.211,14.313):
            b.box(x,y,36.419,2.29,2.287,26.117,m.c.ash[2])
            b.box(x,y,46.319,2.992,2.951,3.147,m.c.ash[3])
        b.box(x,6.201,12.161,2.762,2.833,24.319,m.ledge[3])
        b.box(x,6.201,2.465,3.811,3.949,4.93,m.lime[4])
    for z in (24.773,30.617,48.164):
        outline(b,cap,(10.614,4.792,37.386,16.791),z,1.771,m.c.walnut[3],
                over=.931,snow=m.snow[6] if z==30.617 else None)
    b.box(24.,10.782,28.721,24.197,10.466,5.332,m.c.ash[3])
    nameboard(b,m,"HISTORY",24.,4.349,27.143,.792,m.jet[2],m.cream)
    winter_bell(m,24.,9.173,34.347)
    seamed_roof(b,cap,m,(8.916,2.743,39.084,19.884),50.421,8.953,m.plum,m.lime,5)
    star(b,(24.,3.438,53.694),2.929,m.gold)
    m.finish()


def brass(m,x,y,z):
    """Slide trombone hung on the practice balcony. The open bell faces the pier."""
    b,g=m.b,m.gold
    # In side view, the long outer slide folds back under the bell section.
    rotate(b,-.171,(x,y,z))
    b.rotation=b.rotation @ Matrix.Rotation(-.194,3,"Y")
    b.lathe((0.,0.,0.),[(-12.673,.424,g[2]),(-10.519,.493,g[4]),(-8.713,.47,g[5]),
            (4.141,.772,g[4]),(6.819,1.024,g[5]),(9.413,1.726,g[4]),
            (10.917,2.641,g[5]),(12.282,4.286,g[4]),(12.721,5.693,g[5]),
            (12.972,5.831,g[5]),(13.018,5.317,g[4]),(12.271,3.826,g[3]),
            (11.216,2.516,g[2]),(9.281,1.481,g[2]),(7.112,.696,m.jet[1])],24,X)
    b.hoop((12.872,0.,0.),5.689,.274,g[5],X,n=24,sides=6)
    # Offset the slide beside the bell. The slide can clear its lip fully.
    b.bend([(-12.541-3.169*sin(i*pi/12.),-2.302*(1.-cos(i*pi/12.)),
             -2.279*(1.-cos(i*pi/12.))) for i in range(13)],.469,g[3],9)
    b.bore((-12.539,-4.604,-4.558),(15.153,-4.604,-4.558),.414,g[3],9)
    b.bend([(15.113+1.436*sin(i*pi/12.),-4.604,-5.994+1.436*cos(i*pi/12.))
            for i in range(13)],.373,g[4],9)
    b.lathe((-5.881,-4.604,-7.43),[(0.,.926,g[4]),(.593,.918,g[5]),
            (1.274,.425,m.zinc[4]),(6.074,.374,m.zinc[5]),
            (6.376,.592,g[2]),(6.842,.583,g[5]),(21.019,.357,g[4])],10,X)
    for j in (-8.477,-3.446,1.491,7.516):
        b.bore((j,-4.604,-4.558),(j,0.,0.),.227,g[4],7)
        if j>-5.:
            b.bore((j,-4.604,-7.43),(j,-4.604,-4.558),.227,g[4],7)
    rotate(b)


def harbor():
    m=Lot("lowbrass","Harbor House",64,64,24)
    b,cap=m.b,m.cap
    rect=(5.549,16.264,58.451,57.743)
    m.shell(rect,46.814,siding=m.blue,trim=m.milk)
    m.returns(rect,[7.189,29.863],m.milk,w=9.928,h=12.011,spacing=16.343)
    m.door_at(15.638,paint=m.red,trim=m.milk,glass=m.warm)
    lamp(b,m,12.287,14.249,15.572)
    for i,x in enumerate((13.381,25.761,38.191,50.571)):
        panes(b,x,15.441,30.941,9.749,11.128,m.milk,i%3==0,False)
    panes(b,46.883,15.537,9.311,16.664,12.916,m.milk,False,False)
    outline(b,cap,(6.417,3.463,57.583,17.721),24.613,2.323,m.sand[3],snow=m.snow[5])
    for x in (8.736,34.487,57.106):
        b.box(x,4.297,12.531,1.978,2.057,25.041,m.sand[2])
        b.box(x,4.297,2.176,2.416,2.514,4.327,m.ledge[4])
    m.rail((6.519,3.681,26.713),(57.481,3.681,26.713),6.422)
    for x in (6.519,57.481):
        m.rail((x,3.681,26.713),(x,16.834,26.713),6.422)
    for x,y,z in ((24.715,12.541,36.491),(36.926,10.358,38.761)):
        b.bore((x,y,26.832),(x,y,z),.611,m.jet[4],7)
    brass(m,31.411,11.374,37.641)
    # A cedar canoe stands ready for the apprentice at the side of the stoop.
    for x in (39.081,54.919):
        b.eased((x,8.913,3.786),(2.241,10.511,1.532),.361,m.c.ash[2])
        for s in (-1,1):
            b.box(x,8.913+s*3.784,2.134,1.643,1.667,4.226,m.c.ash[3])
    rotate(b,0.,(47.381,9.652,4.348))
    b.rotation=Matrix.Rotation(.154,3,"X")@Matrix.Scale(.852,3)
    canoe(b,m.red)
    rotate(b)
    m.hip((2.71,11.414,61.29,60.833),47.891,11.634,m.jet,ridge=(.439,.203))
    m.stack(46.,41.,49.517,64.147,m.plum,3.12)
    m.finish()


{"banded":lakeview,"crossingbell":history,"lowbrass":harbor}[sys.argv[sys.argv.index("--")+1]]()
