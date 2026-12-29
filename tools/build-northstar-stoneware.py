"""Slip-decorated vessels, tea things and potter’s tools."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Duluth · lake glaze")
c=HousePaint()


def wave(b,p,r,depth,base,swing,ink,num=7):
    for j in range(num):
        a=tau*j/num
        pts=[]
        for k in range(7):
            phi=(k/6-.5)*tau/num+a
            pts.append(Vector(p)+ray(phi)*r+Z*(base+swing*cos(k*pi/3)))
        b.bend(pts,depth,ink,5)


def rosettes(b,p,r,z,ink,count=8):
    for i in range(count):
        a=tau*i/count-pi/2
        d=ray(a)
        tang=ray(a+pi/2)
        v=Vector(p)+d*r+Z*z
        h=r*.157
        b.prism([v+Z*h*1.41,v-tang*h,v-Z*h*1.41,v+tang*h],d*.086,ink[5])
        b.bore(v+.071*d,v+.134*d,h*.382,ink[2],7)


def kettle(label,ink,spout):
    b=Joinery(label,c)
    b.lathe((0,0,0),[(0,2.144,ink[1]),(.356,2.29,ink[2]),(.665,2.282,c.gold[4]),
        (1.473,3.266,ink[3]),(2.349,3.603,ink[4]),(3.573,3.601,ink[4]),
        (4.281,3.383,ink[4]),(4.927,2.666,ink[4]),(5.11,2.437,ink[5]),
        (5.307,2.372,c.gold[4]),(5.344,2.101,ink[1]),(5.47,2.157,ink[2]),
        (5.871,2.077,ink[4]),(6.292,.558,ink[5]),(6.427,.475,c.gold[4]),
        (6.737,.737,c.walnut[3]),(7.234,.68,c.walnut[4]),(7.389,.562,c.walnut[5])],20)
    if spout:
        rosettes(b,(0,0,0),3.592,2.965,c.ivory,9)
        b.bend([(3.031,0,1.928),(4.469,0,1.852),(5.051,0,2.192),
                (5.238,0,3.609),(4.934,0,4.712),(4.335,0,5.013),
                (2.752,0,4.458)],.496,ink[3],9)
        stalk(b,list(map(Vector,[(-2.542,0,2.078),(-4.08,0,2.768),(-4.47,0,4.157),
                (-4.968,0,4.901),(-5.848,0,5.341)])),[1.261,1.014,.756,.653,.66],ink[4],10)
        b.lathe((-5.83,0,5.34),[(0,.68,ink[5]),(.258,.851,c.ivory[4]),(.336,.783,c.ivory[5]),
                (.336,.529,c.ivory[5]),(.184,.462,ink[0])],10,Vector((-.812,0,.701)))
    else:
        for z in (2.582,3.416):
            b.lathe((0,0,z),[(0,3.619,c.gold[4]),(.129,3.623,c.gold[3])],20)
        b.bend([(0,3.243*cos(i*pi/14),4.649+5.446*sin(i*pi/14)) for i in range(15)],
               .308,c.iron[1],8)
        b.bend([(0,3.243*cos(i*pi/14),4.649+5.446*sin(i*pi/14)) for i in range(5,10)],
               .494,c.walnut[4],9)
        for s in (-1,1):
            b.bore((0,2.59*s,4.279),(0,3.584*s,4.279),.621,c.gold[4],10)
        b.bore((2.332,0,2.79),(4.872,0,5.262),1.145,ink[4],12,.761)
        b.lathe((4.72,0,5.123),[(0,.774,c.iron[1]),(.17,.927,c.gold[4]),(.542,.955,c.iron[3]),
                (.62,.758,c.iron[5]),(.626,.334,c.iron[0])],12,Vector((1,0,1)))
        b.bore((4.335,0,5.562),(3.959,0,6.478),.211,c.iron[2],6)
    b.finish()


def basin(b,x,y,z,r,ink):
    b.lathe((x,y,z),[(0,.451*r,ink[2]),(.121*r,.484*r,ink[3]),(.157*r,.462*r,ink[4]),
            (.278*r,.671*r,ink[2]),(.468*r,.848*r,ink[3]),(.63*r,.952*r,ink[4]),
            (.793*r,.979*r,ink[4]),(.886*r,r,c.ivory[5]),(.939*r,.985*r,c.gold[4]),
            (.957*r,.914*r,c.gold[5]),(.871*r,.889*r,c.ivory[5]),(.802*r,.871*r,ink[3]),
            (.72*r,.858*r,c.ivory[5]),(.511*r,.763*r,c.ivory[4]),(.372*r,.607*r,c.ivory[4]),
            (.281*r,.437*r,ink[4]),(.268*r,.338*r,c.ivory[4])],22)


def jugs():
    b=Joinery("bowl",c)
    basin(b,0,0,0,4.735,c.teal)
    wave(b,(0,0,0),4.579,.109,3.317,.291,c.sky[7],9)
    for j in range(5):
        d=ray(tau*j/5)
        bead(b,d*.119+Z*1.295,d*1.246+Z*.072,.325,[c.teal[3],c.teal[4]],7)
    b.bore((0,0,1.349),(0,0,1.539),.303,c.gold[4],9)
    b.finish()
    b=Joinery("crock",c)
    b.lathe((0,0,0),[(0,2.99,c.walnut[1]),(.51,3.333,c.walnut[3]),(.822,3.36,c.plum[2]),
            (4.582,3.638,c.plum[3]),(5.124,3.614,c.ivory[5]),(5.534,3.621,c.plum[3]),
            (5.862,3.986,c.plum[5]),(6.386,4.006,c.plum[3]),(6.571,3.417,c.plum[4]),
            (6.638,3.631,c.walnut[3]),(6.919,3.734,c.oak[4]),(7.348,2.429,c.oak[5]),
            (7.433,.724,c.oak[4]),(7.833,.726,c.walnut[3]),(8.041,1.088,c.oak[4]),
            (8.317,.926,c.oak[5])],18)
    for s in (-1,1):
        b.bend([(s*(3.349+1.267*cos(pi*i/10)),.015,4.548+.824*sin(pi*i/10))
                for i in range(-5,6)],.367,c.plum[3],8)
    wave(b,(0,0,0),3.542,.172,3.397,.681,c.ivory[4])
    b.finish()
    b=Joinery("jar",c)
    b.lathe((0,0,0),[(0,2.123,c.teal[1]),(.346,2.274,c.teal[2]),(.613,2.186,c.teal[3]),
            (1.514,3.106,c.teal[3]),(2.606,3.642,c.teal[4]),(3.536,3.831,c.teal[5]),
            (4.046,3.882,c.ivory[5]),(5.775,3.876,c.ivory[5]),(6.107,3.802,c.teal[2]),
            (6.922,3.501,c.teal[3]),(7.918,2.219,c.teal[4]),(8.167,2.103,c.teal[3]),
            (8.396,2.386,c.teal[4]),(8.742,2.406,c.teal[5]),(8.846,2.267,c.gold[5]),
            (8.849,1.971,c.teal[2]),(8.974,2.172,c.ivory[3]),(9.273,2.243,c.ivory[5]),
            (9.658,.608,c.ivory[6]),(10.076,.563,c.teal[3]),(10.292,.837,c.teal[4]),
            (10.634,.783,c.teal[5]),(10.783,.543,c.gold[4])],24)
    rosettes(b,(0,0,0),3.871,4.931,c.teal,12)
    b.finish()

    b=Joinery("pitcher",c)
    b.lathe((0,0,0),[(0,2.114,c.sky[1]),(.324,2.453,c.teal[3]),(.581,2.387,c.sky[3]),
            (1.036,2.961,c.ivory[4]),(2.562,3.465,c.ivory[5]),(4.951,3.377,c.ivory[6]),
            (6.119,2.967,c.ivory[5]),(6.642,2.548,c.teal[3]),(8.253,2.486,c.teal[3]),
            (8.99,2.767,c.teal[4]),(9.111,2.793,c.teal[5]),(9.219,2.461,c.ivory[5]),
            (8.546,2.32,c.ivory[4]),(7.012,2.183,c.ivory[3]),(5.726,2.551,c.ivory[2]),
            (3.771,2.717,c.sky[1])],18)
    b.bend([(2.311,0,7.875),(3.494,0,8.249),(4.515,0,7.918),(4.96,0,6.752),
            (4.71,0,5.04),(4.071,0,3.789),(3.037,0,3.277)],.473,c.teal[3],9)
    for s in (-1,1):
        b.prism([(-3.673,0,9.537),(-2.204,1.203*s,8.953),
                 (-2.308,1.003*s,8.018),(-2.532,0,7.391)],(0,s*.163,.153),c.teal[4])
    wave(b,(0,0,0),3.446,.177,4.141,.628,c.teal[3])
    wave(b,(0,0,0),3.483,.108,3.658,.587,c.teal[4])
    b.finish()
    b=Joinery("bottle",c)
    for x,y,s,ink in [(-1.784,1,.961,c.juniper),(2.031,-1.041,.714,c.plum)]:
        b.lathe((x,y,0),[(0,1.718*s,ink[1]),(.391*s,1.898*s,ink[3]),
                (5.492*s,1.911*s,ink[3]),(6.326*s,1.623*s,ink[4]),(6.927*s,.97*s,ink[5]),
                (7.625*s,.85*s,ink[4]),(9.36*s,.86*s,ink[3]),(9.443*s,1.021*s,ink[4]),
                (9.822*s,1.017*s,ink[3]),(9.94*s,.753*s,ink[4]),
                (10.42*s,.794*s,c.oak[4]),(10.562*s,.673*s,c.oak[5])],14)
        b.front((x,y-1.894*s,3.625*s),(2.518*s,.196,2.771*s),.579,c.paper[4])
        b.front((x,y-1.894*s-.114,3.759*s),(1.683*s,.101,1.588*s),.661,ink[3])
        b.box(x,y-1.894*s-.174,3.86*s,.997*s,.093,.276*s,c.sun[4])
    b.finish()


def brushes():
    b=Joinery("brushes",c)
    b.lathe((0,0,0),[(0,2.091,c.sky[2]),(.374,2.26,c.sky[3]),(.638,2.186,c.ivory[5]),
            (4.658,2.524,c.ivory[4]),(4.948,2.747,c.teal[4]),(5.477,2.683,c.teal[5]),
            (5.548,2.364,c.sky[2]),(3.45,2.161,c.sky[1])],17)
    wave(b,(0,0,0),2.427,.174,3.28,.662,c.plum[3],5)
    for i,(x,y,h,dye) in enumerate([(-3.691,-1.178,10.241,c.teal),(-1.454,1.876,11.749,c.red),
                         (.472,-.443,9.654,c.sun),(2.204,1.316,11.403,c.juniper),
                         (3.289,-1.067,8.956,c.plum)]):
        end=Vector((x,y,h))
        d=end.normalized()
        start=Vector((x*.411,y*.411,3.913))
        b.bore(start,end-d*1.703,.196,c.oak[4+i%2],7,.272)
        b.bore(end-d*1.985,end-d*.866,.272,c.iron[5],8,.419)
        b.bore(end-d*1.32,end-d*1.126,.409,c.gold[4],8)
        bead(b,end-d*1.001,d*1.958,.468,[c.walnut[3],dye[3]],8)
    b.finish()


def paint():
    b=Joinery("paint",c)
    # Oval palette with a real thumb hole and a scoop at the grip.
    loops=[]
    for z in (.016,.548):
        outside=[]
        inside=[]
        for i in range(36):
            a=tau*i/36
            r=1-.184*max(0,cos(a+1.44))**24
            outside.append((5.482*r*cos(a),4.212*r*sin(a),z))
            inside.append((1.872+.873*cos(a),-1.317+.968*sin(a),z))
        loops.append((b.verts(outside),b.verts(inside)))
    (outer,inner),(rim,hole)=loops
    b.connect(outer,rim,c.walnut[2])
    b.connect(hole,inner,c.walnut[3])
    b.connect(inner,outer,c.walnut[3])
    b.connect(rim,hole,c.oak[4])
    for i,ink in enumerate([c.plum,c.sun,c.leaf,c.juniper,c.teal,c.iris,c.ivory]):
        a=i*.667-.206
        p=Vector((3.983*cos(a),2.837*sin(a),.549))
        bead(b,p,Z*.639,.948,[ink[2],ink[4]],9)
        bead(b,p+.225*X+.33*Y+Z*.307,Z*.316,.488,[ink[4],ink[5]],7)
    b.bore((-3.466,-3.918,.437),(1.574,1.621,.839),.177,c.walnut[2],7,.193)
    b.bore((-3.874,-4.338,.413),(-2.487,-2.868,.533),.239,c.gold[4],7)
    bead(b,Vector((-3.852,-4.312,.415)),Vector((-1.189,-1.262,-.126)),.337,[c.walnut[2],c.teal[4]],8)
    b.finish()


jugs()
brushes()
paint()
kettle("kettle",c.red,False)
kettle("teapot",c.juniper,True)
for node,ink in [("mug",c.plum),("cup",c.teal)]:
    b=Joinery(node,c)
    if node=="cup":
        b.lathe((0,0,0),[(0,2.318,c.ivory[3]),(.163,2.662,c.ivory[5]),(.544,4.148,c.teal[4]),
                (.764,4.257,c.teal[5]),(.836,3.793,c.gold[4]),(.411,2.559,c.ivory[4])],20)
        cup(b,0,0,.397,ink,1.359)
        b.bore((-3.433,-2.034,.88),(-2.279,1.742,.927),.123,c.iron[6],8)
        bead(b,Vector((-2.451,1.336,.936)),Vector((.479,1.483,.073)),.428,[c.iron[5],c.iron[7]],8)
    else:
        cup(b,0,0,0,ink,1.712)
        b.front((0,-2.941,2.479),(2.944,.222,1.923),.383,c.ivory[5])
        for i in range(8):
            a=i*pi/4
            b.prism([(0,-3.125,2.49),(.237*cos(a-.548),-3.125,2.49+.237*sin(a-.548)),
                     (.862*cos(a),-3.125,2.49+.789*sin(a)),
                     (.237*cos(a+.548),-3.125,2.49+.237*sin(a+.548))],
                    (0,-.088,0),c.plum[2+i%2])
        b.bore((0,-3.133,2.49),(0,-3.277,2.49),.233,c.gold[4],10)
    b.finish()
export(MODELS/"northstar_furnishings"/"stoneware.glb")
parts=[]
for i,name in enumerate(["crock","teapot","pitcher","kettle"]):
    x=16*i-24
    parts.extend([("Mariner" if i<2 else "Hutch",x,7,0),(name,x,5.781,10.022,-.17+.129*i)])
for label,s,d,name in [
    ("BenchNW",-1,1,"jar"),("BenchNE",1,1,"paint"),("BenchSW",-1,-1,"brushes"),
    ("BenchSE",1,-1,"bowl")]:
    x,y=7.133*s-6,7.137*d-17.6
    parts.extend([(label,8*s-6,8*d-17.6,0),(name,x,y,9.997)])
for x,y,label,prop in [(-30,-10,"Counter","bottle"),(18,-11,"sideboard","cup"),
                       (18,-27,"walnutDrawers","mug")]:
    parts.extend([(label,x,y,0),(prop,x,y,10.022)])
room_studio(scene,source,studio,c,"stoneware",parts,camera=(21,-94,67),
            focus=(-2.825,-8.341,9.437),lens=44,wall=44,back=17,depth=65,
            references={"cabinetry":["Hutch","Mariner","Counter","sideboard","walnutDrawers",
                                    "BenchNW","BenchNE","BenchSW","BenchSE"]},
            width=1440,height=910)
