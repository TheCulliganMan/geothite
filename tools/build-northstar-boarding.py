"""Glacier Line concourse ironwork, glazed ticket readers and bent ash seats."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Glacier Line • platform ironwork")
c=HousePaint()


from northstar_rail import compass, enamel, studio_view


enamel(c)
t=c.tin
a=c.gold
i=c.iron


def railing():
    b=Joinery("Rail",c)
    for z,w,h,m in [(1.676,.82,.976,t[2]),(2.201,.63,.258,a[3]),
                    (10.311,.983,.557,t[1]),(10.691,.848,.38,t[4])]:
        b.box(0,0,z,15.999,w,h,m)
    b.bore((-8,0,11.249),(8,0,11.249),.577,a[4],10)
    x=-7.213
    b.eased((x,0,.432),(1.552,2.66,.864),.284,t[1])
    b.lathe((x,0,0),[(.623,.771,t[2]),(1.347,.739,t[3]),(1.627,.562,t[2]),
                      (9.264,.521,t[3]),(9.394,.726,a[4]),(9.738,.611,t[1]),
                      (10.916,.722,t[2]),(11.564,.719,a[4])],n=10)
    b.lathe((x,0,11.543),[(0,.418,a[2]),(.511,.641,a[3]),(.87,.582,a[4]),
                          (1.134,.124,a[5])],n=9)
    for x in [-4.677,-2.1,3.681,6.225]:
        b.bore((x,0,2.161),(x,0,10.277),.224,t[3],7)
    # Cast-iron wave scrolls repeat on the 16-pixel paving joints.
    for s in (-1,1):
        b.bend([(.751+s*u,.039,h) for u,h in [
            (0,9.597),(1.414,8.371),(2.538,7.465),(2.866,6.068),(2.452,4.855),
            (1.475,3.633),(0,2.654)]],.257,t[3],sides=7)
        b.bend([(.771+s*u,-.047,h) for u,h in [
            (6.685,9.474),(5.292,9.089),(4.379,8.282),(3.446,6.939),(3.123,5.59),
            (3.318,4.573),(4.317,3.935),(5.354,4.147),(5.723,5.034),(5.333,5.489)]],
            .168,t[4],sides=6)
    b.hoop((.75,0,6.175),2.09,.232,a[3],axis=Y,n=12,sides=6)
    compass(b,(.75,-.177,6.175),2.134,a)
    b.finish()


def machine(b,x):
    b.eased((x,.013,.518),(3.896,28.416,1.018),1.632,i[2])
    b.eased((x,.013,1.239),(3.62,27.611,.573),1.422,a[4])
    for y in (-9.462,9.462):
        b.eased((x,y,6.722),(2.94,7.312,10.693),1.286,t[3],.238,n=5)
        for s in (-1,1):
            b.box(x+s*1.461,y,6.328,.132,2.51,8.912,t[1])
            b.box(x+s*1.549,y,6.452,.127,.61,6.73,a[3])
    b.eased((x,0,11.917),(3.76,27.487,2.428),1.667,t[2])
    b.eased((x,0,13.302),(3.942,27.917,.617),1.703,a[5])
    b.eased((x,0,13.821),(3.611,27.551,.622),1.754,t[4])
    for s in (-1,1):
        y=s*9.716
        b.eased((x,y,14.197),(2.579,4.816,.436),.689,i[1])
        b.eased((x,y,14.443),(1.759,1.971,.122),.294,c.glaze)
        b.box(x,y-s*1.559,14.411,1.911,.391,.147,i[4])
        b.box(x,y-s*1.591,14.514,1.589,.218,.142,i[0])
    b.front((x,-13.051,7.156),(2.141,.41,6.845),.89,a[4])
    b.front((x,-13.255,7.156),(1.944,.155,6.291),.804,t[2])
    compass(b,(x,-13.353,8.469),1.018,a)
    b.front((x,-13.372,5.718),(1.149,.128,1.094),.491,c.cool)


def gate():
    b=Joinery("Scanner",c)
    for s in (-1,1):
        x=s*5.896
        machine(b,x)
        b.bore((x,0,7.263),(s*3.121,0,7.263),1.92,i[2],11,1.676)
        b.bore((s*3.139,0,7.263),(s*2.736,0,7.263),1.32,a[4],11)
        # Folding arms point down the length of the post. Neither
        # touches the open square immediately east of the fixture.
        for j in range(3):
            q=j*tau/3+pi*.127
            start=Vector((s*3.563,0,7.263))
            end=start+Vector((-s*2.96,cos(q)*6.342,sin(q)*6.342))
            b.bore(start,end,.392,i[5],8)
            b.bore(start.lerp(end,.808),end.lerp(start,-.009),.414,c.claret[4],8)
    b.finish()


def seats():
    b=Joinery("Seat",c)
    for s in (-1,1):
        x=s*5.719
        b.eased((x,-.277,.42),(1.964,11.552,.833),.682,i[2])
        b.bend([(x,-4.063,.774),(x,-3.163,2.913),(x,-2.711,5.468),(x,2.753,5.468),
                (x,3.448,2.576),(x,4.033,.774)],.736,t[2],sides=8)
        b.bend([(x,-4.301,5.702),(x,2.684,5.702),(x,4.456,7.157),(x,6.617,14.631)],
               .668,t[2],sides=8)
        for y in (-4.629,4.448):
            b.bore((x,y,.774),(x,y,1.221),.373,a[4])
    b.bore((-5.721,0,5.257),(5.721,0,5.257),.579,t[2])
    b.eased((0,-.894,6.439),(15.81,10.911,1.112),.799,c.walnut[2])
    for j in range(5):
        y=-5.203+2.13*j
        b.eased((0,y,7.032),(15.729,1.973,.456),.374,c.oak[4+(j%2)])
    slope=Matrix.Rotation(-.267,3,"X")
    def slat(j,ink):
        y=3.466+j*.588
        z=8.38+j*2.11
        b.eased((0,y,z),(15.819,1.947,.962),.512,ink,
                turn=slope@Matrix.Rotation(pi/2,3,"X"))
        for x in (-5.724,5.724):
            b.bore((x,y-.45,z),(x,y-.627,z+.046),.196,a[5],8,.165)
    for j in range(4):
        slat(j,c.oak[4+j%2] if j<3 else c.walnut[4])
    b.bore((-7.715,5.523,15.721),(7.715,5.523,15.721),.477,a[4])
    # The right-hand rest doubles as the next seat's left.
    b.bend([(7.172,-3.918,6.673),(7.172,-4.063,8.673),(7.172,-3.866,10.103),
            (7.172,-2.987,10.906),(7.172,4.432,10.906)],.471,t[3],sides=9)
    b.eased((7.172,.218,11.246),(1.588,7.711,.827),.733,c.walnut[4])
    b.finish()


railing()
gate()
seats()
export(MODELS/"northstar_rail"/"boarding.glb")
pose=[("Seat",x,-14,0) for x in (-41,-25,-9)]
pose.extend(("Rail",x,13,0) for x in (-53,-37,-21,-5,11,59))
pose.append(("Scanner",27,21,0))
studio_view(scene,source,studio,c,"boarding",pose,(68,-163,93),(2,0,7.1),lens=62,
            width=1440,height=816,ground=False)
