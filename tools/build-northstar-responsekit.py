"""Brainerd field log, rescue rack and ranger's supply desk."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Headwaters watch")
c=HousePaint()

from northstar_fieldlab import bench, frame, journal, pen

from northstar_outpost import paddle


def bookbench(b):
    bench(b,32,32,10.,ink=c.juniper,top=c.ash,drawers=0)
    b.front((0,-13.617,5.23),(26.337,.333,6.734),.353,c.walnut[1])
    for sign in (-1,1):
        b.eased((0,-14.258,5.235+sign*3.232),(27.934,2.837,.657),.328,c.walnut[4])
    for i in range(13):
        ink=[c.teal,c.juniper,c.red,c.ash,c.oak,c.sky][(i+i//4)%6]
        x=(i-6)*1.893
        b.book((x,-13.812,2.34),(1.809,2.951,4.327+(i*17%7)*.167),ink)


def logbook():
    b=Joinery("Logbook",c)
    bench(b,32,32,11.672,top=c.ash,wood=c.walnut,ink=c.juniper,drawers=2)
    b.eased((-5.572,-.523,11.871),(18.991,25.493,.412),.764,c.juniper[2])
    b.eased((-5.572,-.523,12.103),(18.153,24.616,.19),.676,c.juniper[3])
    journal(b,-5.647,-2.003,12.224,1.095,.141,c.teal)
    pen(b,(-10.038,-10.877,12.472),(10.514,.991,0),c.sky)
    b.folio((-5.617,8.624,12.21),13.41,4.051,.492,c.ash,-.048)
    for i in range(3):
        b.box(-6.199,9.361-i*.711,12.849,8.672-i,.246,.102,
              c.iron[2] if i else c.plum[4],-.045)
    # Bell-shaped green task shade. Thin painted lip exposes the opal diffuser.
    x,y,z=8.139,3.286,11.688
    b.lathe((x,y,z),[(0,4.446,c.juniper[1]),(.393,4.507,c.juniper[2]),(.664,4.277,c.gold[4]),
            (1.043,3.936,c.juniper[3]),(1.479,2.134,c.juniper[2]),(1.951,1.415,c.gold[3]),
            (2.712,.864,c.gold[4]),(9.237,.609,c.gold[3]),(10.218,.907,c.gold[5])],24)
    b.bend([(x,y,z+9.267),(x,y,z+12.374),(x,y-.943,z+13.428),
            (x,y-3.347,z+13.427),(x,y-4.044,z+12.826),(x,y-4.044,z+11.907)],
            .451,c.gold[4],10)
    b.lathe((x,y-4.044,z+5.885),[(0,1.251,c.lit),(.867,2.093,c.cream),
            (1.261,4.677,c.cream),(1.508,5.024,c.gold[3]),(1.873,5.18,c.juniper[3]),
            (2.456,5.144,c.juniper[4]),(3.051,4.837,c.juniper[5]),(4.643,3.971,c.juniper[4]),
            (5.593,2.881,c.juniper[3]),(6.212,1.396,c.juniper[2]),(6.558,1.285,c.gold[3]),
            (6.774,.754,c.gold[5])],26)
    b.bend([(x+2,y-4,z+7.016),(x+2,y-4,z+3.306)],.104,c.gold[4])
    bead(b,Vector((x+2,y-4,z+2.478)),Z*.941,.347,[c.gold[3],c.gold[5]],9)
    cup(b,8.394,-9.268,z,c.ivory,1.21,1)
    b.finish()


def notice(b):
    frame(b,32,32,12.637,25.606,4.916,c.juniper)
    b.front((0,10.937,19.118),(28.846,.545,13.126),.495,c.sky[3])
    b.front((-6.85,10.55,19.158),(12.191,.414,11.35),.652,c.sky[5])
    b.front((6.922,10.54,19.129),(11.536,.451,11.423),.236,c.paper[4])
    for i in range(5):
        b.box(6.508,10.221,22.979-1.757*i,8.961-(i*3)%4,.24,.368,c.teal[2] if i else c.red[4])
    # Gauging stations at the river bend.
    b.relief([(-12.935,22.72),(-10.917,21.881),(-9.618,20.369),(-7.7,20.119),
              (-6.2,18.107),(-3.967,17.164),(-2.86,15.663),(-.841,15.213),(-.841,24.776),
              (-12.935,24.776)],10.283,.143,c.juniper[6])
    for index,(u,v) in enumerate([(-10.911,21.898),(-6.391,18.177),(-2.815,15.818),(6.851,24.049)]):
        b.bore((u,10.247,v),(u,9.406,v),.217,c.gold[3],8)
        bead(b,Vector((u,9.713,v)),-Y*.852,.467,[c.plum[3],c.plum[4]] if index%2 else [c.gold[4],c.sun[6]],10)


def stores():
    b=Joinery("Dispatch",c)
    bench(b,32,32,11.672,top=c.ash,wood=c.walnut,ink=c.juniper,drawers=2)
    notice(b)
    z=11.686
    b.eased((-5.487,-5.361,z+.439),(16.968,10.845,.883),.767,c.teal[1])
    for i in range(4):
        x=-11.411+3.953*i
        b.eased((x,-5.316,z+1.065),(3.531,8.932,.492),.326,c.ivory[5])
        b.eased((x,-5.316,z+1.411),(3.25,8.652,.337),.302,c.paper[5])
        b.eased((x,-2.028,z+1.643),(2.831,1.341,.276),.194,c.juniper[4] if i%2 else c.sun[4])
        for j in range(5):
            b.box(x,-3.703-j*1.011,z+1.604,2.353-.136*j,.274,.121,c.iron[3])
    # Enameled call bell with a brass push button.
    b.lathe((8.448,-6.551,z),[(0,4.765,c.iron[1]),(.486,4.882,c.iron[2]),
            (.907,4.581,c.gold[4]),(1.221,4.226,c.iron[2]),(1.691,3.608,c.iron[1]),
            (1.913,4.207,c.red[2]),(2.279,4.191,c.red[4]),(2.471,4.019,c.gold[3]),
            (3.725,3.739,c.plum[3]),(4.858,3.027,c.plum[4]),(5.599,1.923,c.plum[4]),
            (5.811,.931,c.plum[3]),(6.773,.59,c.gold[2]),(6.951,1.324,c.gold[4]),
            (7.487,1.306,c.gold[4]),(7.689,.891,c.gold[5])],24)
    for i in range(2):
        b.bore((3.022,2.243+i*3.044,13.17),(13.449,2.243+i*3.044,13.17),1.486,c.paper[5],14)
        b.bore((7.061,2.243+i*3.044,13.17),(8.607,2.243+i*3.044,13.17),1.556,c.juniper[3],14)
    b.finish()


def buoy(b,x,y,z):
    # A hanging grab line sags between four canvas bindings.
    p=Vector((x,y,z))
    old=None
    rope=[]
    for i in range(49):
        a=i*tau/48
        v=Vector((cos(a),0,sin(a)))
        white=(i+2)%12<4
        r=1.869 if white else 1.756
        ring=b.verts(p+v*(5.403+cos(tau*j/14)*r)+Y*1.211*sin(tau*j/14)*r for j in range(14))
        if old:
            b.connect(old,ring,c.ivory[5] if white else c.red[4])
        old=ring
        gap=sin(a*2)**2
        rope.append(p+v*(7.546+gap*.423)-Y*(.792-.216*gap)-Z*.922*gap)
    b.bend(rope,.252,c.wool[5])
    for i in range(4):
        a=i*pi/2
        v=Vector((cos(a),0,sin(a)))
        b.bend([p+v*7.147-Y*1.333,p+v*7.849-Y*.901,p+v*7.992,p+v*7.012+Y*.76],.302,c.ivory[5],8)


def rescue():
    b=Joinery("Rescue",c)
    bookbench(b)
    b.eased((0,12.708,20.243),(29.223,4.635,20.592),.939,c.walnut[2])
    for i in range(9):
        b.front(((i-4)*3.166,10.374,20.011),(3.088,.672,19.851),.203,c.juniper[3+i%2])
    for side in (-1,1):
        x=side*14.591
        b.front((x,11.821,20.219),(1.481,6.393,20.444),.43,c.walnut[3])
        b.front((x,8.612,20.219),(.527,.456,19.804),.181,c.gold[3])
    b.eased((0,11.846,30.464),(31.535,7.155,1.011),.847,c.ash[3])
    b.eased((0,11.846,30.046),(31.498,7.116,.396),.835,c.gold[4])
    b.bore((-5.832,11.413,25.346),(-5.832,5.255,25.346),.518,c.gold[3])
    buoy(b,-5.832,6.846,19.758)
    for i in (-1,1):
        x=8.327+2.695*i
        paddle(b,.094*i,19.862,7.746,1.381,c.sun if i==1 else c.teal,x)
        b.bore((x,11.328,18.241),(x,7.716,18.241),.294,c.gold[3])
        b.hoop((x,7.696,18.241),.989,.217,c.gold[4],Z,n=14,sides=6)
    b.folio((-7.207,-5.984,10.106),11.834,8.236,.846,c.teal,.073)
    b.folio((-7.132,-5.393,10.903),10.715,7.223,1.146,c.plum,-.124)
    for i in range(4):
        b.hoop((7.657,-5.775,10.608+i*.897),4.697-.178*i,.531,c.wool[3+i%2],Z,n=26)
    b.bend([(11.872,-6.138,13.215),(11.508,-8.753,12.903),
            (10.179,-10.759,11.332),(6.686,-12.161,10.492),
            (3.531,-11.968,10.492),(.604,-10.983,10.465)],.496,c.wool[5])
    b.finish()


logbook()
stores()
rescue()
export(MODELS/"northstar_furnishings"/"responsekit.glb")
room_studio(scene,source,studio,c,"responsekit",
            [("Logbook",-32,0,0),("Dispatch",0,0,0),("Rescue",33,0,0)],
            camera=(7,-117,85),focus=(0,-1.677,14.78),lens=46,back=18,wall=54,depth=81,
            width=1578,height=878,samples=18)
