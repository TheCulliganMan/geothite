"""The quilter’s shoreline and the Brainerd coach’s house."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Needleroom")
c=HousePaint()
from northstar_camp import table


def bolts():
    b=Joinery("Fabric",c)
    for s in (-1,1):
        b.eased((s*7.237,.137,7.869),(1.056,13.777,15.611),.277,c.walnut[3])
        b.bore((s*7.242,-6.824,.37),(s*7.242,-6.824,15.373),.483,c.oak[4],9)
    b.box(0,6.886,7.979,13.637,1.062,14.977,c.ash[2])
    for i in range(3):
        h=.952+i*7.235
        b.eased((0,0,h),(15.921,14.511,1.444),.379,c.ash[4])
        b.box(0,-7.183,h,15.072,.335,.461,c.oak[5])
    for i,ink in enumerate((c.iris,c.red,c.sun,c.juniper)):
        p=Vector(((i-1.5)*3.213,-6.125,3.137))
        b.bore(p,p+Y*11.671,1.502,ink[4],13)
        b.bore(p-Y*.226,p+Y*.101,.996,ink[5],13)
        b.bore(p-Y*.249,p-Y*.23,.587,c.wool[4],10)
        b.bore(p-Y*.28,p-Y*.245,.408,c.walnut[1],10)
        b.bore(p+Y*.517,p+Y*1.592,1.534,c.wool[5],14)
    for i,ink in enumerate((c.sky,c.teal,c.iris)):
        b.cushion((.153*sin(i*1.934),-.224,9.796+i*1.646),12.861,11.88,2.135,
                  ink[4],ink[6],Matrix.Rotation(.034*sin(i),3,'Z'))
    b.finish()


def frame():
    b=Joinery("Rail",c)
    for s in (-1,1):
        x=s*12.817
        b.eased((x,0,.913),(3.764,25.113,1.717),.78,c.walnut[3])
        b.eased((x,0,1.881),(3.29,22.042,.611),.29,c.ash[4])
        b.lathe((x,0,2.045),[(0,1.421,c.ash[3]),(.547,1.834,c.walnut[3]),(1.221,1.654,c.oak[4]),
                (2.11,1.095,c.oak[3]),(18.613,1.053,c.ash[4]),(19.616,1.414,c.ash[5]),
                (21.791,1.469,c.walnut[4]),(23.149,1.124,c.oak[5]),(23.573,1.477,c.walnut[3]),
                (24.712,.048,c.ash[4])],12)
        for d in (-1,1):
            b.bore((x,d*9.846,1.995),(x,d*.423,10.543),.724,c.walnut[3],8)
            b.bore((x,d*10.076,.856),(x,d*10.076,2.408),.41,c.gold[4],9)
        b.knob((x,-1.128,23.622),.784)
    b.bore((-14.81,.127,23.616),(14.811,.127,23.616),.596,c.walnut[2],10)
    for x in (-14.885,14.885):
        b.bore((x-.476,.127,23.616),(x+.476,.127,23.616),.779,c.gold[4],10)
    b.finish()


def scissors():
    b=Joinery("Shears",c)
    b.front((0,3.329,20.106),(14.315,1.284,15.68),1.137,c.walnut[3])
    b.front((0,2.659,20.106),(13.447,.328,14.85),.881,c.oak[4])
    b.front((0,2.485,20.106),(12.867,.248,14.271),.766,c.juniper[1])
    for s in (-1,1):
        y=1.553+s*.271
        b.hoop((s*2.916,y,24.083),1.869,.467,c.gold[4],Y)
        b.bend([(s*2.031,y,22.484),(s*.651,y,21.036),(0,y,19.927)],.54,c.gold[3])
        b.relief([(.916*s,20.986),(-.41*s,20.516),(-3.193*s,13.447),(-1.258*s,15.182)],
                 y+.16,.337,c.iron[5 if s>0 else 6])
        b.knob((s*2.881,2.516,25.349),.489)
    b.knob((0,1.382,20.128),.761)
    b.finish()


def machine(b,h):
    first=len(b.points)
    p=Vector((3.634,5.818,0))
    b.eased(p+Z*.386,(21.161,9.372,.771),1.151,c.walnut[2])
    b.eased(p+Z*.798,(20.896,9.042,.573),.937,c.oak[4])
    b.eased(p+Z*1.155,(19.887,7.867,.517),.822,c.juniper[1])
    b.eased(p+Vector((-5.367,-.679,1.421)),(4.976,5.424,.134),.72,c.iron[5])
    # Cast-iron arm, with brass tracery following the inner curve.
    b.relief([(5.839,1.342),(6.298,2.628),(6.743,6.859),(6.227,8.091),(5.039,8.933),
              (-.551,8.803),(-1.17,8.166),(-1.609,7.144),(-3.522,7.224),(-4.107,8.643),
              (-4.173,11.487),(-3.519,12.489),(-1.963,12.846),(6.637,12.067),(9.41,11.836),
              (10.661,11.08),(11.563,9.438),(11.683,5.603),(12.083,2.292),(12.687,1.337)],
             p.y+1.71,3.412,c.juniper[1])
    for x in (-1,1):
        y=p.y+1.724*x
        b.bend([(u,y,v) for u,v in [(11.507,1.813),(10.844,4.594),(10.597,8.811),
                (10.163,9.532),(9.017,9.813),(5.209,9.884),(-1.424,9.971),(-2.35,9.217)]],.121,c.gold[4])
    b.lathe((-1.98,p.y,6.245),[(0,1.156,c.iron[2]),(.324,1.472,c.iron[5]),
                (1.216,1.834,c.iron[4]),(6.161,2.214,c.juniper[2]),
                (6.713,2.178,c.gold[4]),(7.165,1.779,c.juniper[2])],12)
    b.bore((-2.283,p.y,2.37),(-2.283,p.y,6.556),.293,c.iron[6],8)
    b.bore((-2.283,p.y,1.563),(-2.283,p.y,2.652),.106,c.iron[5],6)
    b.bore((-1.176,p.y,1.866),(-1.176,p.y,6.734),.224,c.iron[4],7)
    b.eased((-1.162,p.y-.654,1.883),(1.146,2.367,.266),.329,c.gold[4])
    hub=Vector((12.319,p.y,9.68))
    b.bore(hub-X*1.759,hub+X*.915,.775,c.iron[5],9)
    b.hoop(hub,2.924,.448,c.walnut[2],X,19,8)
    b.hoop(hub+X*.328,2.943,.188,c.gold[4],X)
    for j in range(6):
        v=Vector((0,cos(j*pi/3),sin(j*pi/3)))
        b.bore(hub,hub+v*2.835,.134,c.gold[3],7)
    b.bore(hub+Y*2.908,hub+Y*2.908+X*2.213,.33,c.walnut[3],9)
    b.lathe((7.661,p.y,11.726),[(0,1.642,c.walnut[4]),(.417,1.773,c.ash[5]),
            (.661,1.576,c.ash[4]),(3.242,1.383,c.red[4]),(3.516,1.778,c.ash[3]),
            (3.912,1.685,c.oak[5]),(4.041,.656,c.walnut[2]),(4.47,.318,c.iron[4])],12)
    b.bend([(7.556,p.y-1.441,13.916),(-1.889,p.y-2.128,14.294),
            (-2.281,p.y-2.469,11.472),(-2.292,p.y-1.736,6.171),(-2.3,p.y,2.208)],
           .078,c.red[5],6)
    b.knob((-1.919,p.y-2.091,10.315),.727)
    b.knob((8.596,p.y-1.614,7.333),.964)
    for i in range(first,len(b.points)):
        b.points[i]+=Z*h

def tapduck(b,p):
    # A little patch seen in profile, with a gold crest and a raised foot.
    def patch(x,y,r,level,ink):
        q=p+Vector((x,y,level))
        b.bore(q,q+Z*.116,r,ink,14)
    def cut(shape,level,ink):
        area=sum(a*d-f*c for (a,c),(f,d) in zip(shape,shape[1:]+shape[:1]))
        b.prism([p+Vector((x,y,level)) for x,y in (shape if area>0 else reversed(shape))],Z*.11,ink)
    cut([(-.736,-.556),(-.981,-1.948),(-1.569,-2.127),(-1.468,-2.332),(-.519,-2.461),
         (-.167,-2.282),(-.376,-.67)],.014,c.oak[1])
    cut([(.129,-.62),(1.146,-1.311),(1.956,-1.139),(2.223,-1.361),(1.716,-1.827),
         (.772,-1.961),(-.196,-1.377)],.035,c.oak[1])
    patch(-.231,-.186,1.341,.084,c.sun[3])
    patch(.166,-.291,.896,.21,c.wool[6])
    patch(-1.014,.011,.754,.258,c.sun[4])
    cut([(-.03,2.413),(-.121,3.193),(.19,3.813),(.724,3.022),(.77,2.337)],.226,c.sun[4])
    patch(.382,1.738,1.44,.269,c.sun[5])
    patch(1.204,1.932,.459,.388,c.paper[6])
    patch(1.247,1.926,.324,.502,c.iron[0])
    patch(1.376,2.066,.138,.618,c.ivory[5])
    cut([(1.266,1.19),(1.616,1.697),(2.284,1.534),(2.712,1.144),(2.143,.909),(1.432,.895)],.517,c.oak[2])
    cut([(-1.156,.532),(-2.314,1.132),(-2.769,.972),(-2.456,.535),(-2.947,.154),(-2.128,-.115),
         (-1.462,-.347)],.335,c.sun[5])


def sampler():
    b=Joinery("Pier",c)
    h=9.274
    table(b,31.725,30.79,h,c.juniper,c.oak)
    machine(b,h)
    def shore(i):
        return (-9.658,-8.253,-8.864,-6.942,-6.276,-7.428,-5.895,-6.872,-4.107,-3.518,-4.446,-5.386,-4.5)[i]
    def q(i,y):
        x=-12.892+i*1.992
        # Feed the right corner through the machine under the presser foot.
        depth=min(1.,max(0.,(y+2.988)*.254))
        h0=h+.315+.089*cos(x*1.376+y*.531)+max(0.,(.66-.042*abs(x)))*.19
        return Vector((x,y,h0+depth*(h+1.595-h0)))
    for j,(start,end,ink) in enumerate(((-13.684,0,c.teal),(0,1,c.sun),(1,2,c.juniper),(2,3,c.sky))):
        def row(i,k):
            return q(i,{-13.684:-13.684,0:shore(i)-.91,1:shore(i),2:.57,3:6.086}[k])
        for i in range(12):
            a,d,e,f=row(i,start),row(i+1,start),row(i+1,end),row(i,end)
            b.panel([a,d,e],ink[3+i%2])
            b.panel([a,e,f],ink[4+i%2])
            if j==1:
                for r in (.166,.669):
                    b.bore(f.lerp(e,r)+Z*.108,f.lerp(e,r+.271)+Z*.108,.089,c.wool[6],6)
    for i in (0,12):
        b.bend([q(i,v) for v in (-13.684,-9.421,-5.127,-2.988,.94,6.086)],.174,c.red[4],6)
    for v in (-13.684,6.086):
        b.bend([q(i,v) for i in range(13)],.197,c.red[4],6)
    for x in (-4.763,-.314):
        b.box(x,-9.114,h+.627,.891,7.58,.193,c.walnut[3])
    for j in range(5):
        b.eased((-2.463,-6.138-1.443*j,h+.761),(6.257,1.296,.187),.163,c.ash[4+j%2],n=1)
        for x in (-4.742,-.348):
            b.bore((x,-6.138-1.443*j,h+.839),(x,-6.138-1.443*j,h+.936),.121,c.walnut[2],6)
    tapduck(b,Vector((-2.32,-9.103,h+.911)))
    for j in range(5):
        b.bore((3.881,-8.914-j*.916,h+.638),(7.549+j*.58,-8.913-j*.916,h+.637),.118,c.teal[6],6)
    # Pins in a tomato-colored cushion, against the cut edge.
    b.cushion((-11.216,9.293,h+1.672),6.683,6.117,3.662,c.red[4],c.red[2])
    for i in range(6):
        p=Vector((-11.216,9.293,h+2.157))+ray(i*1.756)*1.351
        axis=Z*(3.125+.424*cos(i))+ray(i*1.756)*1.071
        b.bore(p,p+axis,.104,c.iron[6],6)
        bead(b,p+axis-Z*.31,Z*.851,.496,(c.sky,c.sun,c.iris)[i%3][3:5],8)
    b.finish()


def coach():
    b=Joinery("Prize",c)
    b.eased((0,.226,15.131),(14.84,7.466,1.093),.316,c.walnut[4])
    for x in (-4.951,4.951):
        b.bore((x,3.887,11.263),(x,-2.064,14.85),.641,c.oak[3],8)
    p=Vector((0,-.157,15.67))
    b.eased(p+Z*.819,(8.487,6.391,1.641),.713,c.walnut[2])
    b.front((0,-3.392,16.543),(5.832,.324,1.042),.223,c.gold[4])
    b.lathe(p,[(1.45,2.918,c.gold[2]),(1.917,3.154,c.gold[4]),(2.287,2.114,c.gold[5]),
               (2.64,.726,c.gold[4]),(3.733,.683,c.gold[4]),(4.276,1.172,c.gold[5]),
               (4.918,2.197,c.gold[4]),(6.015,3.24,c.gold[5]),(7.389,3.576,c.gold[4]),
               (8.971,3.779,c.gold[4]),(9.341,4.103,c.gold[5]),(9.721,4.023,c.gold[6]),
               (9.705,3.603,c.gold[5]),(8.787,3.487,c.gold[2]),(5.917,1.944,c.gold[3])],19)
    for sign in (-1,1):
        b.bend([p+Vector((sign*x,0,h)) for x,h in [(3.297,8.798),(5.281,9.116),
                (6.024,8.424),(5.688,7.086),(4.634,6.068),(3.116,5.893)]],.387,c.gold[4])
        b.bend([p+Vector((sign*x,-.421,h)) for x,h in [(4.696,8.955),(5.018,7.125),
                (4.921,5.231),(5.606,3.146)]],.424,c.red[4] if sign>0 else c.sky[4])
    b.finish()
    b=Joinery("Pitch",c)
    table(b,31.24,15.377,7.461,c.walnut,c.ash)
    # Curved fingers and a woven catching pocket.
    palm=Vector((6.524,-.892,8.316))
    b.cushion(palm,10.932,7.217,2.745,c.oak[3],c.walnut[3],Matrix.Rotation(.218,3,'X'))
    b.eased(palm-Y*2.393+Z*.676,(8.691,2.877,1.766),.769,c.walnut[3])
    b.eased(palm-Y*2.687+Z*1.586,(3.751,1.637,.384),.371,c.ash[5])
    for i in range(4):
        p=palm+Vector((i*1.914-1.562,1.283,.303))
        q=p+Vector((.669-i*.42,3.717-.238*i,1.791))
        tip=q+Vector((-i*.245,.593,1.458))
        b.bend([p,p.lerp(q,.475)-Z*.236,q,tip],1.137,c.oak[3+i%2],9)
        bead(b,tip-Z*.512,Z*1.693,1.03,c.oak[3:5],9)
        b.bend([q+Vector((-1.031,-.757,.366)),q-Y*1.089+Z*.526,
                q+Vector((1.031,-.954,.313))],.187,c.walnut[2],6)
    b.bend([palm-X*2.518,palm-X*4.343+Z*1.176,palm+Vector((-5.129,2.716,2.647)),
            palm+Vector((-4.742,3.195,3.495))],1.231,c.oak[4],9)
    for i in range(4):
        p=palm+Vector((-4.951,1.163+i*.577,.944+i*.688))
        b.bore(p,p+Vector((3.792,1.329,.167)),.361,c.walnut[3],7)
    for i in range(6):
        p=palm+X*(i*1.463-3.58)-Y*3.112+Z*1.531
        b.bore(p,p+X*.166+Y*.913,.125,c.wool[4],6)
    b.finish()
    b=Joinery("Stand",c)
    b.eased((0,0,.132),(30.294,29.914,.264),1.536,c.sky[3])
    for i in (-1,1):
        for j in (0,1):
            b.box(0,(12.782+j*.814)*i,.269,28.967,.372,.047,c.wool[5])
        for j in range(35):
            p=Vector(((j-17)*.814,i*14.689,.136))
            b.bore(p,p+Y*.923*i,.101,c.wool[5],5)
    first=len(b.points)
    table(b,13.679,22.929,8.107,c.walnut,c.ash)
    for i in range(first,len(b.points)):
        b.points[i]+=Vector((-8.237,-.326,.26))
    b.sprig((-8.551,4.218,8.368),3.278,c.red)
    # Folded warm-up towels with woven end bands.
    for i,pal in enumerate((c.wool,c.teal)):
        z=1.49+2.19*i
        b.cushion((6.42,-7.691,z),13.033,7.418,2.769,pal[4],pal[6])
        for x in (3.136,3.738):
            b.bend([(x,-11.344,z-.274),(x,-11.348,z+.366),(x,-10.42,z+.916),
                    (x,-9.152,z+1.347),(x,-6.712,z+1.398),(x,-4.115,z+.516)],.168,c.sun[4],6)
    b.finish()


bolts()
frame()
scissors()
sampler()
coach()
export(MODELS/"northstar_furnishings"/"needleroom.glb")
parts=[("Rail",-33.47,12.7,0),("LakeCompass",-33.47,12.826,23.616,0,1.142),
       ("Shears",-14.128,25.973,0),("Prize",1.061,25.973,0),("Fabric",16.264,21.681,0),
       ("spools",16.264,21.805,16.14,-.105,.928),("Fabric",32.264,21.681,0),
       ("canvas",32.264,21.805,16.14,-.105,.928),
       ("Pier",-17.971,-16.909,0),("Pitch",-3.888,8.114,0),
       ("mplsBallPair",-11.182,7.641,7.46,-.12,.93),("Stand",23.786,-11.343,0),
       ("Radio",30.003,-5.955,.263,-.146,1.017),("stack",15.547,-17.063,8.367,.19,.88)]
room_studio(scene,source,studio,c,"needleroom",parts,
            camera=(14,-113,85),focus=(0,-1.25,11.368),lens=47,back=30,depth=82,
            wall=57,width=1544,height=1016,samples=16,references={"sewing":["spools","canvas"],
            "quiltworks":["LakeCompass"],"merchants":["mplsBallPair"],"farmtables":["Radio"],"library":["stack"]})
