"""A crackling walnut radio, the Nelson breakfast and Lind's bean bench."""
from math import cos, pi, sin, tau
from pathlib import Path
from random import Random
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Seeds for spring")
c=HousePaint()
rng=Random(8424)


def radio():
    b=Joinery("Radio",c)
    for x in (-5.438,5.438):
        for y in (-3.67,3.864):
            b.bore((x,y,.167),(x,y,11.672),.46,c.ash[3],8,.899)
            b.bore((x,y,0),(x,y,.93),.527,c.gold[4],8)
    b.eased((0,0,3.133),(11.671,8.479,.866),.319,c.ash[4])
    b.folio((0,0,3.579),7.932,6.122,1.628,c.teal,-.156)
    b.eased((0,0,10.769),(14.803,11.936,1.692),.686,c.walnut[3])
    b.eased((0,0,11.781),(15.337,12.151,.84),.462,c.oak[4])
    b.front((0,.446,16.412),(13.525,7.171,8.742),1.326,c.walnut[2])
    b.front((0,.148,16.532),(13.346,7.449,8.514),1.344,c.ash[4])
    b.front((0,-3.592,16.412),(12.426,.336,7.488),1.081,c.gold[4])
    b.front((0,-3.741,16.392),(12.017,.246,7.084),1.013,c.walnut[1])
    b.bore((-2.574,-3.681,16.52),(-2.574,-4.093,16.52),2.956,c.oak[4],22)
    b.bore((-2.574,-4.055,16.52),(-2.574,-4.185,16.52),2.659,c.walnut[1],22)
    for i in range(-4,5):
        w=2*(2.693**2-(i*.588)**2)**.5
        b.box(-2.574,-4.212,16.52+i*.588,w,.188,.235,c.ash[5])
    b.front((3.016,-4.014,18.016),(4.567,.481,2.016),.34,c.juniper[4])
    b.front((3.016,-4.279,18.016),(4.051,.128,1.58),.261,c.cool)
    for i in range(-4,5):
        b.box(3.061+i*.423,-4.363,18.454,.081,.039,.563 if i%2==0 else .275,c.teal[1])
    b.box(3.818,-4.406,17.889,.172,.058,1.206,c.red[4])
    for x in (1.865,4.321):
        b.lathe((x,-3.797,15.175),[(0,.99,c.walnut[4]),(.62,1.003,c.gold[4]),
                (.732,.862,c.gold[5]),(1.249,.76,c.iron[2]),(1.36,.67,c.iron[4])],12,-Y)
        b.box(x,-5.164,15.486,.109,.071,.524,c.ivory[5])
    b.bore((-.04,-3.889,13.893),(-.04,-4.186,13.893),.276,c.lit)
    b.bend([(-4.535,1.084,20.114),(-4.534,1.084,21.994),(-3.947,1.084,22.622),
            (3.947,1.084,22.622),(4.535,1.084,21.994),(4.535,1.084,20.114)],.283,c.gold[4])
    b.bore((-3.413,1.084,22.61),(3.413,1.084,22.61),.484,c.walnut[1])
    b.bore((3.887,2.439,20.297),(6.674,3.741,28.676),.161,c.iron[5],7,.088)
    b.bore((6.578,3.712,28.455),(6.78,3.803,28.98),.235,c.gold[4])
    b.finish()


def breakfast():
    b=Joinery("Harvest",c)
    for x in (-13.228,13.228):
        for y in (-13.228,13.228):
            b.lathe((x,y,0),[(0,1.083,c.walnut[2]),(.409,1.23,c.ash[3]),(.94,1.184,c.oak[4]),
                    (1.692,.748,c.walnut[3]),(2.405,.827,c.walnut[4]),(3.513,1.427,c.ash[4]),
                    (4.174,1.432,c.walnut[2]),(5.815,1.273,c.walnut[3])],9)
    for s in (-1,1):
        b.box(s*13.384,0,4.716,1.776,26.996,2.453,c.walnut[3])
        b.box(0,s*13.384,4.716,26.996,1.776,2.453,c.walnut[3])
        b.box(0,s*14.307,4.441,25.967,.189,.211,c.oak[4])
    b.eased((0,0,6.076),(30.674,30.674,1.602),.687,c.walnut[2])
    b.eased((0,0,6.906),(31.181,31.186,1.126),.446,c.oak[4])
    for j in range(6):
        b.eased((0,(j-2.5)*5.149,7.454),(30.911,5.146,.177),.134,c.oak[3+j%2],n=1)
    # Woven gingham runner follows the turned lip of the maple table.
    for i in range(11):
        def band(x):
            return b.verts((x,y,z+.061*sin(1.491*x)) for y,z in
                [(-15.827,3.554),(-15.747,4.084),(-15.821,4.504),(-15.802,7.12),
                 (-15.657,7.653)]+[(j*1.69,7.698) for j in range(-9,10)]+
                [(15.657,7.653),(15.802,7.12),(15.821,4.504),(15.747,4.084),(15.827,3.554)])
        rb=band((i-5)*1.747)
        if i:
            for j in range(len(rb)-1):
                dye=(c.wool[6],c.red[6],c.red[3])[i%2+j%2]
                if j in (1,25) or i in (1,10):
                    dye=c.red[3]
                b.face((last[j],rb[j],rb[j+1],last[j+1]),dye)
        last=rb
    for j in range(33):
        x=(j-16)*.524
        b.bore((x,-15.83,3.66),(x+.13,-15.907,2.859+.231*sin(j)),.122,
               c.red[4] if j%5==1 else c.wool[5],5)

    # A fluted pie on a printed ironstone plate, cut slits in the crust.
    p=Vector((-7.817,6.779,7.75))
    b.lathe(p,[(0,3.88,c.ivory[3]),(.29,4.232,c.ivory[4]),(1.199,6.651,c.ivory[6]),
            (1.32,6.669,c.teal[3]),(1.342,6.237,c.teal[5]),(.778,4.828,c.ivory[6])],24)
    b.lathe(p,[(.741,4.239,c.sun[1]),(2.169,5.197,c.oak[4]),(2.361,5.131,c.oak[3]),
            (2.964,3.688,c.oak[4]),(3.271,1.701,c.sun[5])],24)
    for i in range(22):
        d=ray(i*tau/22)
        v=ray((i+5.5)*tau/22)
        bead(b,p+d*4.919-v*.943+Z*2.478,v*1.786,.49,[c.oak[4],c.sun[5]],7)
    for i in range(6):
        u=ray(i*tau/6+.201)
        bead(b,p+u*.876+Z*3.254,u*2.821-Z*.288,.244,[c.walnut[2],c.red[2]],7)
    for i in range(3):
        u=ray(i*tau/3+.24)
        bead(b,p+Z*3.295,u*1.384+Z*.222,.374,[c.leaf[3],c.leaf[4]],6)

    # Stoneware bowl, fruit and wild rice. Two places and a board for
    # buttered rye; leave the cutlery legible from above.
    for x,y,s,ink in ((-9.336,-6.138,-1,c.teal),(8.992,6.116,1,c.red)):
        p=Vector((x,y,7.726))
        b.lathe(p,[(0,2.408,ink[2]),(.417,2.631,ink[3]),(1.593,3.837,ink[4]),
               (3.264,4.481,ink[4]),(3.559,4.497,c.ivory[5]),(3.667,4.116,c.ivory[6]),
               (2.839,3.919,c.wool[4]),(2.635,3.932,c.oak[5])])
        for j in range(34):
            d=ray(2.4*j)
            a=ray(.524+j*1.622)
            t=p+d*(.567*j**.5)+Z*(2.874+(34-j)*.01)-a*.372
            bead(b,t,a*.747,.162,[c.walnut[1+j%3],c.walnut[2+j%3]],4)
        for j in range(4):
            u=ray(2.4*j+.34)
            bead(b,p+u*(.847+j*.517)+Z*3.092,Z*1.203,.641,[c.sky[1],c.iris[3]],6)
        v=p-X*s*5.164+Y*s*2.951+Z*.317
        b.bore(v,v-Y*s*6.479,.271,c.iron[5])
        bead(b,v-Y*s*6.123+Z*.297,-Y*s*2.595,.814,[c.iron[5],c.iron[6]],8)
        cup(b,s*.693,y*1.847,7.771,ink,1.14,-s if s<0 else 1)
    b.eased((7.551,-7.069,7.955),(11.532,11.174,.82),1.039,c.ash[3],turn=Matrix.Rotation(-.154,3,"Z"))
    b.eased((7.551,-7.069,8.348),(10.953,10.729,.33),.959,c.oak[5],turn=Matrix.Rotation(-.154,3,"Z"))
    for j in range(2):
        x,y,z=6.779+j*1.628,-8.153+j*2.214,8.513+j*1.025
        turn=Matrix.Rotation(.21-j*.419,3,"Z")
        b.eased((x,y,z+.479),(6.736,6.566,1.041),1.962,c.walnut[4],turn=turn)
        b.eased((x,y,z+1.031),(5.767,5.614,.215),1.483,c.oak[5],turn=turn)
        if j:
            b.eased((x-.621,y+.321,z+1.412),(3.363,2.139,.591),.297,c.sun[6],turn=turn)
    jars(b,-.761,-1.216,7.817,4.194,2.172,c.plum)
    b.finish()


def packet(b,x,y,z,a,ink):
    m=Matrix.Rotation(a,3,"Z")
    p=Vector((x,y,z))
    for dx,dy,dz,w,d,h,color in [(0,0,.196,4.642,6.627,.409,c.paper[4]),
            (0,.195,.413,3.739,4.954,.077,ink[4]),(0,2.684,.46,4.307,.928,.192,c.paper[3]),
            (0,-2.727,.419,3.527,.276,.122,c.walnut[2])]:
        v=p+m@Vector((dx,dy,dz))
        b.box(*v,w,d,h,color,a)
    s=p+Z*.488-m@Y*.644
    b.bore(s-m@Y*.844,s+m@Y*1.805,.094,c.wool[5],5)
    for sign in (-1,1):
        bead(b,s+m@Y*(.633*(1+sign)),m@Vector((sign*1.576,.836,.013)),.363,
             [c.leaf[5],c.wool[5]],6)


def bench():
    b=Joinery("SeedBench",c)
    for x in (-13.19,13.19):
        for y in (-2.166,12.167):
            b.eased((x,y,5.119),(2.348,2.348,10.238),.286,c.ash[3],n=2)
            b.eased((x,y,.582),(2.489,2.489,1.164),.272,c.juniper[4],n=2)
        b.box(x,5,3.997,2.165,15.904,1.427,c.ash[4])
    b.box(0,11.918,3.911,27.681,1.712,1.343,c.walnut[3])
    b.box(0,5,7.565,28.482,16.846,4.47,c.walnut[2])
    for i in (-1,1):
        b.drawer(i*6.126,-3.768,7.588,11.51,3.918,c.juniper,2)
    for j in range(5):
        b.eased((0,-2.961+j*3.904,10.047),(30.821,3.897,1.755),.309,c.oak[3+j%2],n=2)
    for x in (-13.087,13.087):
        for y in (-2.842,12.272):
            b.bore((x,y,10.89),(x,y,11.014),.329,c.ash[2],7)
    # Painted three-legged milking stool, tucked into the lower recess.
    for i in range(3):
        u=ray(.5236+i*tau/3)
        p=Vector((-4.733,-9.561,0))
        b.bore(p+u*4.848,p+u*2.713+Z*5.626,.709,c.ash[3],8,.894)
    b.lathe(p,[(4.799,4.617,c.walnut[3]),(5.13,5.18,c.juniper[2]),
            (6.143,5.184,c.juniper[4]),(6.409,4.902,c.juniper[5]),
            (6.443,4.392,c.sun[5]),(6.405,4.253,c.juniper[4]),(6.228,2.229,c.juniper[3])])
    b.eased((7.938,6.548,11.896),(11.996,12.115,1.953),.831,c.walnut[3])
    b.eased((7.938,6.548,12.873),(11.133,11.191,.198),.74,c.walnut[1])
    for i in range(3):
        for j in range(3):
            x=4.132+3.759*i
            y=2.797+3.723*j
            p=Vector((x,y,12.97))
            b.lathe(p,[(0,1.173,c.walnut[3]),(1.611,1.583,c.ash[4]),(1.71,1.711,c.oak[5]),
                    (2.141,1.693,c.oak[4]),(2.187,1.469,c.ash[5]),(1.965,1.382,c.walnut[1])],9)
            if i==j==0:
                continue
            d=ray(i*3.271+j*4.316)
            head=p+Z*(3.3+j*1.463+rng.random()*1.524)+d*.422
            b.bore(p+Z*1.839,head,.112,c.leaf[3],6)
            for s in (-1,1):
                bead(b,head-Z*(.431*(s+1)),Z*.853+d*1.926*s,.672,[c.leaf[2+i%2],c.leaf[4+j%2]],6)
            if i+j>1:
                bead(b,head,Z*1.519+ray(1.02+i*j)*.668,.512,[c.leaf[4],c.leaf[5]],6)
    for i in range(3):
        packet(b,-10.916+i*2.39,1.514+.525*i,10.959+i*.635,.323-.279*i,
               (c.teal,c.sun,c.juniper)[i])
    for i in range(3):
        p=Vector((-11.649+4.673*i,9.89,10.911))
        b.lathe(p,[(0,1.334,c.ash[2]),(.473,1.554,c.oak[3]),(1.321,2.211,c.oak[5]),
                (1.537,2.179,c.ash[4]),(1.552,1.909,c.oak[4]),(.992,1.517,c.ash[2])],12)
        ink=(c.walnut,c.plum,c.wool)[i]
        for j in range(14):
            bead(b,p+ray(j*2.397)*(.411*j**.5)+Z*(1.43-.019*j),ray(1.283*j)*.694+Z*.335,
                 .342,[ink[2],ink[4]],6)
    # Seed dibber, and a hollow spool of jute for tying up the rows.
    b.lathe((-.342,3.991,10.916),[(0,1.516,c.ash[3]),(.457,1.577,c.oak[4]),
            (.617,1.323,c.wool[4]),(3.757,1.327,c.wool[3]),(3.919,1.58,c.oak[4]),
            (4.318,1.541,c.oak[5]),(4.322,.541,c.oak[3]),(3.54,.547,c.walnut[1])],12)
    for j in range(8):
        b.bend([(-.342+1.365*cos(i*tau/12),3.991+1.365*sin(i*tau/12),11.697+j*.36+i*.027)
                for i in range(13)],.106,c.wool[5],5)
    b.bend([(.946,3.919,11.919),(1.283,2.688,11.132),(.496,1.025,11.045),(-1.618,.681,11.045),
            (-1.823,-1.373,11.048),(-.316,-2.148,11.023)],.127,c.wool[4])
    b.lathe((13.467,-2.031,11.594),[(0,.046,c.walnut[3]),(2.279,.615,c.oak[4]),
            (5.781,.533,c.ash[4]),(6.2,.641,c.gold[3]),(6.471,.691,c.gold[5]),
            (7.318,.946,c.walnut[4]),(9.743,.595,c.ash[4]),(9.968,.284,c.oak[5])],9,-X)
    b.finish()


breakfast()
radio()
bench()
export(MODELS/"northstar_furnishings"/"farmtables.glb")
room_studio(scene,source,studio,c,"farmtables",
            [("Harvest",-18,0,0,.047),("Radio",0,23,0,.07),("SeedBench",18,.082,0,-.034)],
            camera=(23,-82,71),focus=(0,4.5,9.2),lens=44,depth=85,wall=57,back=32,
            width=1400,height=906)
