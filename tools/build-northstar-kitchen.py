"""Winona breakfast. A blue range and a sink share a crockery rack.

The cabinets stand at the back of their occupied dining squares. The island
and checked breakfast cloth wrap existing raised working surfaces.
"""
from math import cos, pi, sin, tau
from pathlib import Path
from random import Random
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Morning on the Mississippi")
c=HousePaint()
rng=Random(2099)




def splash(b,stove):
    for j in range(3):
        for i in range(4):
            b.front((-5.971+i*3.969,7.159,10.672+2.674*j),(3.898,1.1,2.596),.085,
                    c.juniper[4] if j==1 else c.ivory[5-i%2],1)
    b.box(0,5.334,21.216,15.971,5.277,.916,c.walnut[3])
    b.box(0,2.686,21.089,15.969,.327,.242,c.oak[5])
    for x in (-6.486,6.503):
        b.box(x,6.937,18.368,.842,1.388,5.448,c.walnut[4])
        b.bore((x,6.74,16.82),(x,3.335,20.813),.479,c.oak[4],6)
    b.bore((-6.491,4.799,19.971),(6.52,4.799,19.971),.217,c.gold[4],8)
    if stove:
        for j,ink in enumerate((c.teal,c.ivory,c.plum)):
            jars(b,-5.347+j*4.986,5.021,21.676,(5.362,4.211,5.798)[j],2.114,ink)
        for i,x in enumerate((-4.,1.7)):
            b.bore((x+1.68,4.799,19.966),(x+1.68,4.799,17.356),.187,c.gold[4],6)
            cup(b,x,4.799,16.288,c.teal if i==0 else c.sun,.813)
    else:
        b.sprig((-4.733,5.35,21.676),2.024,c.plum)
        jars(b,.646,5.225,21.676,5.222,2.202,c.teal)
        jars(b,5.098,5.214,21.676,3.391,1.823,c.ivory)
        for i in range(3):
            x=-4.684+i*3.393
            b.bore((x,4.802,20.201),(x,4.802,16.649),.237,c.gold[4])
            if i!=2:
                b.lathe((x,4.82,16.493),[(0,1.235,c.iron[4]),(.522,1.212,c.iron[3]),
                        (.871,1.072,c.gold[3]),(.937,.919,c.walnut[1])],12,-Y)
            else:
                b.front((x,4.733,16.385),(1.954,.318,2.839),.268,c.oak[4])


def range_top():
    b=Joinery("Range",c)
    splash(b,True)
    b.box(0,0,.837,13.881,13.997,1.674,c.iron[1])
    b.eased((0,.331,5.022),(15.727,14.698,8.322),.611,c.teal[2])
    b.front((0,-7.098,4.12),(14,.896,5.99),.616,c.teal[4])
    b.front((0,-7.501,4.39),(11.687,.721,3.849),.49,c.iron[1])
    b.front((0,-7.896,4.144),(10.491,.135,2.254),.213,c.sky[2])
    for x in (-5.18,5.18):
        b.bore((x,-7.214,6.029),(x,-8.373,6.029),.338,c.gold[3],8)
    b.bore((-5.559,-8.29,6.066),(5.559,-8.29,6.066),.335,c.gold[5],8)
    b.front((0,-7.016,8.139),(14.662,1.045,1.971),.237,c.ivory[5])
    for i in range(5):
        x=-5.365+i*2.684
        b.knob((x,-7.419,8.176),.681,c.iron)
        b.box(x,-8.592,8.324,.119,.088,.339,c.ivory[6])
    b.eased((0,.054,9.229),(15.941,15.478,.633),.435,c.ivory[4])
    for x in (-3.681,3.661):
        for y in (-3.837,2.894):
            b.lathe((x,y,9.535),[(0,2.984,c.iron[0]),(.24,2.966,c.iron[2]),
                    (.319,2.116,c.iron[1]),(.534,1.774,c.iron[2])],16)
            for a in (0,pi/2):
                b.box(x,y,9.998,5.511,.315,.367,c.iron[3],a)
    # Kettle with a round whistling cap and lifting bail.
    b.lathe((-3.14,-2.619,10.173),[(0,2.376,c.iron[1]),(.372,2.718,c.iron[2]),
            (1.254,3.181,c.plum[3]),(2.761,2.959,c.plum[4]),(3.843,2.177,c.plum[4]),
            (4.022,2.118,c.gold[5]),(4.34,1.798,c.plum[5]),(4.476,.568,c.plum[4]),
            (4.812,.519,c.iron[1]),(5.093,.873,c.iron[2]),(5.416,.681,c.iron[3])],18)
    b.bend([(-3.14+3.077*cos(t*pi/16),-2.616,12.782+4.939*sin(t*pi/16))
            for t in range(17)],.206,c.iron[1])
    b.bend([(-3.14+3.077*cos(t*pi/16),-2.616,12.782+4.939*sin(t*pi/16))
            for t in range(5,12)],.433,c.walnut[4])
    b.bore((-.972,-3.712,11.553),(1.937,-4.056,14.303),1.148,c.plum[4],12,.667)
    b.bore((1.875,-4.063,14.286),(2.31,-4.063,14.604),.894,c.gold[4],12)
    b.finish()


def sink():
    b=Joinery("Washstand",c)
    splash(b,False)
    b.box(0,.018,1.,13.779,13.586,2.,c.walnut[2])
    b.eased((0,.28,4.413),(15.716,14.631,7.429),.429,c.oak[3])
    for s in (-1,1):
        b.drawer(s*3.697,-7.264,4.512,7.26,6.673,c.oak)
        b.box(5.843*s,0,8.291,3.823,15.697,1.534,c.ivory[5])
    b.eased((0,-6.336,8.298),(8.527,3.167,1.549),.343,c.ivory[5])
    b.eased((0,4.847,8.298),(8.421,6.019,1.55),.343,c.ivory[5])
    b.eased((0,-1.429,8.079),(8.453,6.995,.198),.611,c.iron[4])
    b.bore((1.091,-1.719,8.096),(1.091,-1.719,8.214),.839,c.iron[1])
    for side in (-1,1):
        b.knob((side*2.343,4.517,9.707),.717,c.iron)
    b.bend([(0,4.627,8.812),(0,4.627,12.817),(0,4.37,13.838),
            (0,3.566,14.302),(0,.574,14.313),(0,-.184,13.979),(0,-.47,12.843)],
           .407,c.gold[4],10)
    b.bore((0,-.47,13.114),(0,-.47,12.247),.563,c.iron[3],10)
    b.lathe((5.861,3.613,9.062),[(0,1.02,c.teal[2]),(.383,1.161,c.teal[4]),
            (2.496,1.042,c.teal[4]),(2.931,.535,c.teal[5]),(3.315,.548,c.ivory[4]),
            (3.808,.239,c.ivory[5])])
    b.eased((5.272,3.612,12.973),(2.134,.5,.333),.164,c.ivory[5])
    # Woven dishcloth turned over the porcelain lip.
    for i in range(8):
        x=-7.131+.582*i
        ink=c.teal[3] if i in (1,5,6) else c.wool[6]
        b.box(x,-4.41,9.235+.066*sin(i*1.96),.603,7.715,.233,ink)
        b.box(x,-8.107,6.974+.078*sin(i*2.577),.603,.281,4.621,ink)
        b.box(x,-8.271,5.31,.603,.106,.315,c.teal[5])
    b.finish()


def fridge():
    b=Joinery("Icebox",c)
    b.box(0,0,.692,13.543,12.637,1.384,c.iron[2])
    b.eased((0,.771,11.743),(15.768,13.729,22.389),1.484,c.juniper[2])
    for z,h in ((8.446,13.677),(19.397,7.63)):
        b.front((0,-6.104,z),(15.412,3.144,h),1.257,c.juniper[5])
        for side in (-1,1):
            b.bore((-5.463,-7.545,z+1.569*side),(-5.463,-8.412,z+1.569*side),.41,c.gold[3])
        b.eased((-5.469,-8.417,z),(.623,.834,3.973),.252,c.ivory[5])
        for y in (z-.331*h,z+.331*h):
            b.box(7.249,-6.813,y,1.001,1.276,1.68,c.gold[2])
    b.front((0,-7.711,1.621),(13.47,.231,1.469),.333,c.juniper[1])
    for j in range(11):
        b.front((-5.46+1.07*j,-7.826,1.588),(.555,.172,.724),.194,c.iron[1],1)
    # A fridge note and two souvenir magnets.
    b.front((2.051,-7.741,10.223),(6.4,.185,6.53),.169,c.paper[5])
    for j in range(4):
        b.box(1.564,-7.851,8.194+j*.957,3.348+sin(j),.076,.213,c.iron[3])
    b.lathe((1.668,-7.78,13.161),[(0,1.193,c.iron[2]),(.341,1.222,c.plum[3]),
            (.633,.953,c.red[4]),(.741,.557,c.red[5])],12,-Y)
    b.bore((-2.486,-7.593,18.866),(-2.486,-8.107,18.866),1.21,c.gold[4],6)
    b.bore((-2.486,-8.082,18.866),(-2.486,-8.173,18.866),.759,c.teal[4],6)
    b.front((3.139,-7.776,20.507),(4.848,.237,.815),.322,c.ivory[5])
    b.box(3.118,-7.889,20.515,3.612,.119,.211,c.gold[3])
    b.eased((-1.272,1.053,24.219),(9.453,7.037,2.812),1.163,c.plum[3])
    b.eased((-1.272,1.053,25.392),(9.672,7.252,.674),1.241,c.iron[1])
    b.eased((-1.272,1.053,25.666),(9.614,7.172,.456),1.117,c.plum[5])
    for i in range(5):
        b.bore((-4.604+1.671*i,-2.364,24.052),(-4.604+1.671*i,-2.512,24.052),
               .378,c.paper[5],6)
    b.eased((3.721,.947,26.037),(4.407,7.264,5.773),.313,c.wool[5])
    b.box(3.712,-2.709,26.917,4.284,.198,.614,c.plum[4])
    b.box(3.712,-2.709,25.516,4.284,.184,.273,c.plum[4])
    b.finish()


range_top()
sink()
fridge()


def cabinet():
    b=Joinery("Crockery",c)
    for x in (-6.512,6.512):
        for y in (-5.219,5.212):
            b.box(x,y,1.74,1.816,1.407,3.48,c.walnut[2])
    b.eased((0,0,5.176),(15.328,12.603,7.87),.363,c.walnut[3])
    b.eased((0,0,9.141),(15.742,13.251,.954),.316,c.oak[4])
    for z in (3.471,6.876):
        b.drawer(0,-6.348,z,14.,3.168,c.walnut,2)
    b.box(0,5.722,16.971,14.944,.846,15.148,c.walnut[2])
    for x in (-7.066,7.066):
        b.box(x,2.141,16.984,.957,8.216,14.932,c.walnut[3])
        b.box(x,-2.011,17.118,.549,.25,15.1,c.oak[4])
    for z in (16.894,24.187):
        b.eased((0,2.24,z),(15.766,9.015,.824),.306,c.oak[4])
        b.box(0,-2.315,z,15.571,.191,.311,c.gold[4])
    for i,ink in enumerate((c.plum,c.teal,c.ivory)):
        jars(b,-4.402+i*4.478,1.339,17.309,4.737-i*.51,1.931,ink)
    for i in range(4):
        b.book((-5.658+i*1.399,1.816,9.615),(1.268,6.583,5.973-i*.213),
               (c.juniper,c.red,c.sun,c.teal)[i])
    for j in range(4):
        b.lathe((3.071,.864,9.614+j*.927),[(0,1.561,c.walnut[2]),(.311,1.863,c.ivory[2]),
                   (1.49,3.199,c.ivory[5]),(1.821,3.295,c.teal[3]),(1.827,3.014,c.teal[5]),
                   (.611,1.693,c.ivory[5])])
    for j in range(3):
        b.folio((-2.47,1.68,24.607+j*1.157),7.513,6.056,1.157,(c.teal,c.sun,c.red)[j],.093*j)
    # Warm ribbed glass pendant over the work ledge.
    b.bend([(3.381,4.78,24.368),(3.381,4.78,28.573),(3.381,4.264,29.021),
            (3.381,-3.787,29.021),(3.381,-4.337,28.488),(3.381,-4.337,26.874)],.198,c.gold[4])
    b.lathe((3.381,-4.337,26.978),[(0,.969,c.iron[1]),(.582,1.046,c.iron[3]),
            (1.93,2.559,c.teal[3]),(2.047,2.713,c.gold[4]),(2.194,2.701,c.gold[5]),
            (2.13,2.471,c.lit),(2.863,1.354,c.cream),(3.237,.775,c.cream)],16,-Z)
    b.finish()


def island():
    b=Joinery("ButcherBlock",c)
    b.eased((0,0,7.355),(16.626,32.526,1.014),.438,c.walnut[2])
    b.eased((0,0,7.899),(16.611,32.61,.622),.39,c.oak[5])
    for i in range(7):
        b.box(-6.671+i*2.213,0,8.199,2.183,31.917,.084,c.oak[4+i%2])
    for x in (-7.911,7.911):
        for y in (-14.991,0,14.991):
            b.box(x,y,3.461,.851,2.176,6.921,c.juniper[2])
        for y in (-7.334,7.334):
            b.box(x,y,3.959,.786,12.198,5.83,c.juniper[3])
            b.box(x*1.051,y,3.842,.499,10.428,4.475,c.juniper[4])
            b.box(x*1.088,y,5.11,.738,4.217,.68,c.gold[4])
    b.drawer(0,-16.129,3.928,14.556,5.667,c.juniper,2)
    b.eased((-.643,-6.732,8.526),(12.304,10.253,.591),1.689,c.walnut[3],
            turn=Matrix.Rotation(-.109,3,"Z"))
    b.lathe((-.757,-5.967,8.797),[(0,3.097,c.walnut[2]),(.393,3.853,c.ivory[3]),
            (.922,4.371,c.teal[4]),(1.148,4.392,c.teal[5]),(1.141,4.039,c.ivory[5]),
            (.382,3.143,c.ivory[5])],18)
    for i in range(3):
        a=i*tau/3+.15
        p=Vector((-.757+1.733*cos(a),-5.967+1.733*sin(a),9.28))
        shade=(c.sun,c.red,c.leaf)[i]
        b.lathe(p,[(0,.818,shade[1]),(.488,1.287,shade[2]),
                (1.73,1.569,shade[4]),(2.494,1.16,shade[5]),(2.746,.744,shade[5]),
                (2.5,.249,shade[3])],12)
        b.bore(p+Z*2.388,p+Z*3.285+X*.178,.159,c.walnut[3],6)
        bead(b,p+Z*2.93,ray(a)*1.77+Z*.389,.419,[c.leaf[1],c.leaf[4]])
    b.finish()
    b=Joinery("CornPot",c)
    b.lathe((0,0,0),[(0,4.1,c.iron[1]),(.59,4.963,c.teal[2]),(1.23,5.374,c.teal[3]),
            (4.69,5.602,c.teal[4]),(4.887,5.809,c.iron[1]),(5.251,5.819,c.iron[2]),
            (5.42,5.471,c.ivory[4]),(6.719,3.653,c.ivory[5]),(6.93,1.318,c.ivory[6]),
            (7.324,.747,c.walnut[2]),(7.773,1.264,c.walnut[3]),(8.196,1.292,c.walnut[4]),
            (8.42,.884,c.oak[5])],22)
    for side in (-1,1):
        b.bend([(side*(5.167+2.113*cos(a*pi/12)),2.05*sin(a*pi/12),4.024)
                for a in range(-6,7)],.437,c.iron[1])
    b.front((0,-5.503,2.97),(3.012,.347,1.914),.49,c.ivory[4])
    b.bore((0,-5.683,2.941),(0,-5.777,2.941),.671,c.teal[3],6)
    b.finish()


def plate(b,x,y,z,ink):
    b.lathe((x,y,z),[(0,3.11,c.ivory[2]),(.45,3.581,c.ivory[3]),(1.068,5.101,c.ivory[4]),
            (1.234,5.132,ink[4]),(1.261,4.68,ink[5]),(.72,3.872,c.ivory[6]),
            (.623,3.353,c.ivory[5])],22)


def cake(b,x,y,z,h):
    for i in range(h):
        b.lathe((x+.121*sin(i*2.1),y-.178*cos(i*2.78),z+.743*i),
                [(0,2.686,c.walnut[4]),(.242,3.224,c.oak[4]),(.576,3.113,c.sun[5]),
                 (.816,2.864,c.oak[3]),(.849,2.73,c.oak[4])],17)
    t=z+.743*h+.129
    b.bore((x+.372,y-.254,t-.044),(x+.372,y-.254,t+.096),1.889,c.walnut[4],14)
    b.eased((x+.376,y-.271,t+.287),(2.326,1.777,.488),.215,c.sun[6],
            turn=Matrix.Rotation(.316,3,"Z"))
    for i in range(4):
        a=i*1.724
        p=Vector((x+cos(a)*2.478,y+sin(a)*2.46,t-.231))
        bead(b,p,.99*Z,.534,[c.iris[0],c.sky[2]],7)


def table():
    b=Joinery("Pancakes",c)
    for x in (-14.783,14.783):
        for y in (-14.796,14.796):
            b.box(x,y,2.465,2.756,2.756,4.93,c.walnut[3])
            b.box(x,y,1.342,2.832,2.832,.483,c.oak[4])
    b.eased((0,0,5.28),(32.613,32.696,1.952),.67,c.walnut[2])
    b.eased((0,0,6.331),(32.422,32.421,.55),.491,c.oak[4])
    # A soft cloth hangs over just the centre; warp and weft follow the fold.
    strands=[]
    for j in range(15):
        y=(j-7)*1.176
        strands.append(b.verts((x,y,z-.103*cos(i*1.41+y*1.668))
                               for i,(x,z) in enumerate([(-16.693,3.716),(-16.492,5.99),
                               (-16.24,6.727)]+[((i-8)*1.827,6.897) for i in range(17)]+
                               [(16.224,6.764),(16.452,5.87),(16.482,3.712)])))
    for j in range(14):
        for i in range(len(strands[j])-1):
            tone=(c.wool[6],c.red[6],c.red[3])[i//2%2+j//2%2]
            if j in (0,13):
                tone=c.red[2]
            b.face([strands[j][i],strands[j][i+1],strands[j+1][i+1],strands[j+1][i]],tone)
    for side in (-1,1):
        x=side*9.641
        y=side*1.628
        plate(b,x,y,7.004,c.teal)
        cake(b,x,y,7.659,3 if side==1 else 2)
        cup(b,x*.825,y+side*9.35,6.609,c.plum if side==1 else c.teal,1.174,side)
        b.eased((x,y-side*12.07,6.763),(10.017,4.637,.304),.479,c.wool[5])
        b.box(x,y-side*12.733,6.932,9.697,.255,.117,c.teal[4])
        for k in range(2):
            b.bore((x-3.81,y-side*11.33-k,7.14),(x+2.17,y-side*11.33-k,7.14),.266,c.iron[5],7)
            if k:
                b.eased((x+2.683,y-side*11.33-k,7.174),(2.618,1.13,.307),.537,c.ivory[3])
            else:
                for off in (-.371,0,.371):
                    b.bore((x+1.737,y-side*11.33,7.111),(x+3.861,y-side*11.33+off,7.111),.126,c.iron[6],6)
    # Maple pitcher, berry bowl and a small jug of stems.
    b.lathe((0,.339,6.979),[(0,1.384,c.walnut[2]),(.633,1.862,c.walnut[3]),
             (3.093,1.885,c.walnut[4]),(4.67,1.101,c.gold[3]),(5.747,1.144,c.walnut[3]),
             (5.966,1.303,c.gold[4]),(6.29,1.146,c.gold[5])])
    b.bend([(1.392,.339,1.953+7.),(2.956,.339,2.35+7.),(3.019,.339,3.823+7.),
            (1.266,.339,4.831+7.)],.341,c.gold[4])
    b.front((0,-1.548,9.17),(2.217,.208,1.914),.39,c.paper[4])
    b.bore((0,-1.659,9.171),(0,-1.742,9.171),.617,c.red[4],6)
    b.lathe((.972,-5.461,6.973),[(0,1.537,c.juniper[2]),(1.491,2.151,c.juniper[4]),
            (1.789,2.22,c.ivory[6]),(1.784,1.954,c.ivory[5]),(.724,1.609,c.ivory[3])])
    for i in range(16):
        d=ray(i*2.3999)*(.394*i**.5)
        p=Vector((.974,-5.461,8.19))+d+Z*((15-i)*.043)
        bead(b,p,Z*.985,.567,[c.sky[0],c.sky[i%3+1]],6)
    b.lathe((-.52,6.129,6.958),[(0,1.249,c.teal[2]),(.518,1.604,c.teal[3]),
            (2.376,1.227,c.teal[4]),(3.179,.708,c.teal[4]),(3.854,.834,c.teal[5]),
            (4.02,.919,c.gold[4])])
    for j in range(5):
        d=ray(j*2.4)
        root=Vector((-.52,6.129,10.877))
        tip=root+d*(1.37+.38*sin(j*4.66))+Z*(2.234+.721*cos(j*1.74))
        b.bore(root-d*.259,tip,.094,c.leaf[2],5)
        bead(b,(tip+root)*.5,d*1.671+Z*.61,.463,[c.leaf[2],c.leaf[4]])
        for i in range(6):
            bead(b,tip,ray(i*tau/6)*1.135+Z*.416,.335,[c.wool[4],c.ivory[6]],5)
        bead(b,tip-Z*.173,Z*.719,.382,[c.sun[1],c.sun[4]],6)
    b.finish()


cabinet()
island()
table()
export(MODELS/"northstar_furnishings"/"kitchen.glb")
room_studio(scene,source,studio,c,"kitchen",[
    ("Range",-25,0,0),("Washstand",-9,0,0),("Icebox",7,0,0),("Crockery",24.58,.04,0),
    ("ButcherBlock",-18.,-27.,0),("CornPot",-18.,-19.,8.219),
    ("Pancakes",12.746,-31.697,0)
],camera=(29.13,-137.26,82.65),focus=(-.59,-13.51,9.547),lens=52,
            back=8.213,wall=65,depth=119,width=1488,height=1020,samples=17)
