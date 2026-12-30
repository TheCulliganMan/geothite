"""Park Point. Five windward lots measured to their actual doors."""

from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))


from northstar_art import bead, blade, ray
from northstar_districts import awning, courses, faces, lamp, nameboard, outline, seamed_roof
from northstar_duluth import Lot
from northstar_farmstead import brace, casting, star
from northstar_housewares import X, Y, Z, cup
from northstar_navigation import panes, rotate
from northstar_docks import helm, industrial_sash, kettle, rope_drum
from northstar_fog import field_chart
from northstar_route_porches import glass_float
from northstar_shipyard import cable, life_ring
from northstar_wintercraft import mitten


def sidelight(m,x,y,z,tint):
    b=m.b
    b.lathe((x,y,z),[(0.,1.751,m.jet[1]),(.681,1.594,m.jet[3]),(4.382,.637,m.jet[3]),
            (4.941,2.232,m.jet[2]),(5.372,2.073,m.gold[4]),(8.271,1.946,tint),
            (8.687,2.093,m.jet[3]),(9.632,.381,m.gold[4])],12)
    for i in range(6):
        p=Vector((x,y,z))+ray(i*tau/6)*1.98
        b.bore(p+Z*5.111,p+Z*8.583,.136,m.jet[3],6)


def pilot():
    m=Lot("soundings","Pilot House",64,64,56)
    b,cap=m.b,m.cap
    base=(4.711,14.782,61.528,57.517)
    m.shell(base,31.327,siding=m.sand,trim=m.jet)
    m.returns(base,[8.679],m.jet,w=10.468,h=13.941)
    # Narrow boarding hatch beside the east lot line. Keep the lock and
    # stair on the original sill, with both jambs inside the native lot.
    first=len(b.points)
    m.door_at(14.377,paint=m.red,trim=m.jet,glass=m.warm)
    for point in b.points[first:]:
        point.x=56.+(point.x-56.)*.69
    lamp(b,m,46.618,13.176,20.267)
    m.shed((46.124,6.797,63.191,14.973),27.491,2.471,m.glaze,m.milk,5)
    field_chart(m,34.286,14.184,14.016,19.116,ink=m.blue)
    m.port((14.447,14.243,15.769),6.715,m.gold,lit=True)
    rope_drum(m,(11.831,7.275,.013),5.141)
    b.eased((32.312,32.418,32.563),(59.914,58.281,3.641),1.317,m.jet[3])
    b.eased((32.312,32.418,34.369),(59.996,58.397,.974),1.076,m.milk[5])
    cap.eased((32.312,32.418,35.184),(59.719,58.274,.957),1.176,m.snow[6])
    for x in (6.214,43.914):
        brace(b,(x,14.315,22.507),(x,4.238,31.181),1.775,2.186,m.jet[4])
    for x in (4.179,60.938):
        m.rail((x,4.973,34.762),(x,58.625,34.762),4.868,m.jet)
    for l,r in ((4.187,18.881),(35.418,60.886)):
        m.rail((l,5.112,34.727),(r,5.112,34.727),4.966,m.jet)
    # The pilothouse has independent angled side lights and a forward rake.
    wheel=(9.081,14.946,48.871,50.329)
    outline(b,cap,wheel,34.566,17.725,m.milk[4],over=.393,r=.453)
    for j,(a,p,w) in enumerate(faces(wheel)):
        rotate(b,a,(*p[:2],34.566))
        first=len(b.points)
        industrial_sash(m,w*.5,-.453,5.471,w-2.45,10.754,posts=5,rows=2,
                        frame=m.jet,lit=j%3==0)
        for point in b.points[first:]:
            point+=Matrix.Rotation(a,3,"Z")@(-Y*((point.z-40.)*.221))
        rotate(b)
    m.hip((5.346,10.992,52.411,54.183),53.316,7.983,m.glaze,ridge=(.397,.181))
    b.box(26.716,7.673,38.931,2.316,3.173,8.532,m.jet[2])
    helm(m,(26.716,5.553,42.223),8.562)
    for x,tone in ((8.621,m.c.berry),(49.287,m.c.cool)):
        sidelight(m,x,12.793,53.561,tone)
    m.stack(55.,40.,34.416,50.197,m.plum)
    nameboard(b,m,"PILOT",26.716,3.762,31.628,.881,m.jet[2],m.cream)
    m.finish()


def sling(m,x,y,z,w):
    """A seine drying under tension. All diagonal strands share their knots."""
    b=m.b
    def point(i,j):
        u=i/12.
        v=j/8.
        sag=4*u*(1.-u)
        return Vector((x+w*(u-.5),y-(.62+1.461*v)*sag,z-v*12.426-sag*(3.871+.82*v)))
    for j in range(9):
        pts=[point(i,j) for i in range(j%2,13,2)]
        if j in (0,8):
            b.bend(pts,.313,m.c.ash[4],7)
        for i in range(j%2,13,2):
            q=point(i,j)
            if j<8:
                for k in (i-1,i+1):
                    if 0<=k<=12:
                        b.bore(q,point(k,j+1),.111,m.c.oak[5],5)
            if j==0:
                b.bore(q,q+Z*1.531,.622,m.milk[5] if i%4 else m.red[5],8)
            if j==8:
                b.bore(q,q-Z*.894,.337,m.jet[3],6)


def slip():
    m=Lot("slipline","The Work Pier",64,32,24)
    b,cap=m.b,m.cap
    rect=(5.973,11.747,59.481,28.422)
    m.shell(rect,29.876,siding=m.glaze,trim=m.sand)
    m.returns(rect,[10.462],m.jet,w=8.116,h=10.763)
    m.door_at(11.264,paint=m.wheat,trim=m.jet,glass=m.warm)
    lamp(b,m,11.847,10.143,20.311)
    industrial_sash(m,47.191,11.542,9.815,17.664,11.383,frame=m.sand,lit=True)
    for x in (35.366,59.476):
        b.bore((x,4.792,.034),(x,4.792,26.652),1.128,m.c.ash[3],10)
        b.bore((x,4.792,24.313),(x,4.792,26.748),1.276,m.jet[3],10)
        b.bore((x,4.792,23.735),(x,11.617,25.121),.764,m.c.ash[2],8)
        for j in range(3):
            b.hoop((x,4.792,2.439+j*.717),1.212,.334,m.milk[4],n=10,sides=6)
    sling(m,47.414,4.543,22.132,23.976)
    for j,x in enumerate((40.421,46.161,52.219)):
        glass_float(b,(x,6.611,2.579),2.164,(m.red,m.glaze,m.wheat)[j])
    life_ring(b,m,(9.631,7.263,10.427),5.53)
    seamed_roof(b,cap,m,(2.881,7.116,61.783,30.271),30.756,13.067,m.blue,m.sand,5)
    b.bore((32.332,8.13,34.671),(32.332,4.24,34.671),4.943,m.sand[2],20)
    m.port((32.332,4.236,34.671),4.688,m.gold,lit=True)
    m.shed((4.611,1.626,61.349,12.217),29.891,2.882,m.red,m.milk)
    m.finish()


def shelter():
    m=Lot("darn","Park Point Warming Shelter",64,64,24)
    b,cap=m.b,m.cap
    rect=(6.351,16.977,58.618,57.692)
    m.shell(rect,32.273,siding=m.c.juniper,trim=m.milk)
    m.returns(rect,[9.621],m.milk,w=10.987,h=12.819,arch=True)
    m.door_at(16.126,paint=m.red,trim=m.milk,glass=m.warm)
    lamp(b,m,11.453,15.016,21.711)
    panes(b,47.116,16.261,8.124,14.373,15.279,m.milk,True,True)
    seamed_roof(b,cap,m,(2.762,10.783,61.621,60.272),33.539,22.042,m.red,m.milk,8)
    m.stack(47.,42.,37.183,54.176,m.brick)
    # The lost mitten has a blue darn right across the thumb.
    p=Vector((32.161,8.776,41.157))
    b.lathe(p,[(0.,10.716,m.jet[1]),(1.977,10.541,m.jet[2]),
               (2.341,9.824,m.gold[5]),(2.743,9.271,m.jet[3])],26,-Y)
    mitten(b,(30.312,4.562,35.123),m.c.red,scale=1.653,tilt=.261,thumb=m.c.sky)
    for j in range(3):
        b.bore((35.324+j*.496,3.014,39.41+j*.619),(36.143+j*.471,3.014,38.852+j*.626),
               .174,m.c.sky[6],5)
    m.shed((4.621,2.878,59.784,17.182),31.836,4.371,m.jet,m.sand)
    for x in (7.446,57.211):
        b.box(x,6.126,13.747,2.387,2.214,27.472,m.sand[3])
        b.eased((x,6.126,2.722),(3.184,3.254,5.436),.293,m.jet[3])
        brace(b,(x,5.911,20.436),(x+(6.619 if x<10. else -6.619),5.911,28.444),
              1.346,1.465,m.sand[3])
    nameboard(b,m,"REST",24.361,2.136,26.143,.934,m.red[3],m.cream)
    kettle(m,45.,11.)
    for j in range(3):
        b.eased((24.,14.386-4.418*j,.371),(22.221-j*.728,4.713,.718),.873,m.ledge[4+j%2])
    m.finish()


def sand_grass(m,x,y,t):
    p=Vector((x,y,.236))
    b=m.b
    b.eased(p,(6.487,5.357,.491),2.326,m.sand[5])
    for j in range(13):
        axis=ray(j*2.396+t)
        base=p+axis*1.269
        reach=axis*(1.697+.81*sin(j))+Z*(4.723+2.634*cos(3.614*j+t))-X*.776
        blade(b,base,reach,Z.cross(axis)*.416,Z*1.231,m.c.leaf[1+j%3:4+j%3])
        if j%4==2:
            tip=p+Z*(7.563+.723*j)-X*2.334+axis*1.767
            b.bend([base,base+Z*4.811,tip],.137,m.c.leaf[4],5)
            bead(b,tip-Z*.43,Z*2.517-X*1.057,.52,m.wheat[4:6])
    m.cap.eased(p+Z*1.317,(7.083,5.937,3.027),2.426,m.snow[6])


def windward():
    m=Lot("dunewalk","Windward · The Moving Path",64,32,24)
    b,cap=m.b,m.cap
    rect=(6.812,14.262,58.171,27.423)
    m.shell(rect,29.243,siding=m.sand,trim=m.blue)
    m.returns(rect,[9.114],m.blue,w=8.363,h=10.344)
    m.door_at(13.676,paint=m.glaze,trim=m.blue,glass=m.warm)
    panes(b,46.613,13.722,9.416,13.673,12.66,m.blue,True,True)
    lamp(b,m,11.138,13.197,19.433)
    m.hip((2.421,8.316,61.384,30.618),30.645,9.711,m.blue,ridge=(.591,.081))
    awning(b,cap,m,23.611,12.849,28.496,22.844,8.163,3.636,7,m.red,m.milk)
    for j in range(4):
        p=Vector((23.814+2.159*sin(j*1.746),9.397-2.47*j,.363))
        yaw=.174*sin(j*2.51)
        b.eased(p,(14.613-j*.919,2.311,.624),.273,m.c.ash[4+j%2],n=2,
                turn=Matrix.Rotation(yaw,3,"Z"))
    # Split silvered timber on the leeward side, where the footpath bends.
    wood=m.c.ash
    trunk=[Vector(q) for q in [(30.442,4.298,1.279),(35.187,4.844,1.241),
           (40.43,7.223,1.783),(46.911,6.614,3.221),(51.432,8.342,4.727)]]
    for j,(a,q) in enumerate(zip(trunk,trunk[1:])):
        b.bore(a,q,.719+j*.168,wood[5+j%2],8,end_radius=1.26)
        b.bore(a+Z*.627,q+Z*1.089,.247,wood[7],5)
        cap.bore(a+Z*1.054,q+Z*1.262,.677,m.snow[6],6)
    for j,(i,q) in enumerate(((3,(46.613,4.677,7.49)),(4,(54.196,7.462,7.019)),
                               (2,(38.867,9.682,4.116)),(1,(34.689,3.729,3.326)))):
        b.bore(trunk[i],q,.922,wood[5+j%2],7,end_radius=.339)
    for j,(x,y) in enumerate(((7.124,8.143),(12.438,3.444),(39.138,8.792),
                               (50.527,5.186),(57.462,7.431))):
        sand_grass(m,x,y,j*1.761)
    m.finish()


def breakfast():
    m=Lot("firstlight","First Light Cottage",64,64,24)
    b,cap=m.b,m.cap
    rect=(6.248,12.756,57.714,57.238)
    m.shell(rect,33.667,siding=m.blue,trim=m.sand)
    m.returns(rect,[9.464],m.milk,w=8.716,h=12.923)
    m.door_at(11.376,paint=m.red,trim=m.sand)
    lamp(b,m,11.522,11.674,20.841)
    m.hip((2.327,7.673,61.472,60.922),35.067,15.274,m.jet,ridge=(.167,.53))
    m.stack(13.,43.,34.821,50.617,m.brick)
    m.shed((10.618,2.548,35.819,13.281),29.417,4.287,m.sand)
    # Small morning sun and a cup in the kitchen's projecting window.
    front=(35.116,6.944,55.584,12.949)
    outline(b,cap,front,7.312,15.476,m.sand[2],over=.182)
    industrial_sash(m,45.391,6.861,9.624,18.162,11.724,posts=3,lit=True,frame=m.milk)
    m.hip((33.522,4.872,57.136,13.492),24.418,3.716,m.red)
    b.eased((45.468,6.872,8.324),(21.061,8.727,1.281),.523,m.sand[4])

    cup(b,50.971,4.076,9.062,m.c.sky,1.067)
    for j in range(2):
        toast=Vector((39.337+j*3.843,4.611,10.66))
        b.front(toast,(3.619,.929,3.344),.851,m.sand[1])
        b.front(toast-Y*.489,(2.876,.278,2.666),.627,m.sand[5])
        b.front(toast-Y*.672,(1.377,.234,1.068),.342,m.c.sun[5])
    b.arch(31.671,6.126,34.912,8.912,1.311,1.351,m.sand[4],count=18)
    b.bore((31.671,13.991,35.167),(31.671,5.617,35.167),7.431,m.jet[2],24)
    b.bore((31.671,5.635,35.167),(31.671,4.177,35.167),4.197,m.c.lit,24)
    for j in range(12):
        a=j*pi/6
        d=X*cos(a)+Z*sin(a)
        p=Vector((31.671,4.44,35.167))
        b.bore(p+d*4.973,p+d*6.831,.434,m.gold[4],6)
    life_ring(b,m,(9.417,6.183,10.842),4.962)
    glass_float(b,(58.744,8.186,4.674),3.757,m.red)
    for x in (15.741,32.156):
        b.bore((x,2.614,.162),(x,2.614,2.419),1.494,m.c.ash[2],8)
    for k in range(3):
        b.box(24.,2.084+k*2.211,1.834,19.716,1.974,.719,m.c.ash[k+3])
    m.finish()


{"soundings":pilot,"slipline":slip,"darn":shelter,"dunewalk":windward,"firstlight":breakfast}[sys.argv[sys.argv.index("--")+1]]()
