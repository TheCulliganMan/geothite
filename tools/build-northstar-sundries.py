"""Local drinks and grocer's counter • tea, soda, tart citrus and tinned coffee."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("The Mercantile • Drinks")
c=HousePaint()


def soda():
    b=Joinery("soda",c)
    for i,(x,y,j) in enumerate([(-2.619,.711,c.red),(2.772,-.561,c.juniper)]):
        b.lathe((x,y,0),[(0,1.879,j[2]),(.218,2.315,j[3]),(.714,2.447,j[4]),
              (1.884,2.479,j[3]),(2.035,2.39,c.gold[4]),(2.473,2.273,c.paper[6]),
              (5.389,2.197,c.paper[4]),(5.648,2.243,c.gold[4]),(6.079,2.206,j[3]),
              (6.694,1.922,j[4]),(7.595,1.142,j[3]),(9.538,.973,j[3]),
              (9.977,1.287,j[5]),(10.121,1.211,j[3]),(10.583,1.266,c.sun[4])],18)
        b.hoop((x,y,10.141),1.189,.139,c.sun[5])
        b.lathe((x,y-2.08,3.858),[(0,1.731,j[2]),(.32,1.622,j[4])],17,-Y)
        b.relief([(x+cos(a)*(.617 if k%2 else 1.374),3.875+sin(a)*(.617 if k%2 else 1.374))
                  for k in range(10) for a in [(k+.5)*pi/5]],y-2.396,.157,c.wool[6])
        b.box(x,y-1.053,8.885,1.021,.258,1.176,c.ivory[4])
    b.finish()


def fizz():
    b=Joinery("sparkling",c)
    for x,y,ink in [(-2.997,.393,c.sun),(2.831,-.492,c.plum)]:
        b.lathe((x,y,0),[(0,1.822,c.ivory[3]),(.413,2.148,c.ivory[4]),
                 (.792,1.939,ink[2]),(2.63,2.194,ink[3]),(5.819,2.732,ink[4]),
                 (6.211,2.79,ink[5]),(6.591,2.877,c.ivory[6]),
                 (6.709,2.721,c.ivory[5]),(6.47,2.457,ink[4])],16)
        for j in range(5):
            t=j*2.41
            p=Vector((x,y,6.728))+ray(t)*1.339
            b.eased(p,(1.174,1.34,.837),.269,c.wool[6],turn=Matrix.Rotation(t,3,"Z"))
            a=-pi/2+sin(j*3.84)*.896
            p=Vector((x,y,1.482+j*.86))+ray(a)*(2.092+j*.166)
            b.bore(p-ray(a)*.21,p+ray(a)*.145,.243+j%2*.111,c.wool[6],9)
        b.bend([(x-.712,y-.317,6.421),(x-1.294,y+.582,10.589),(x+.462,y+.741,11.261)],
               .274,c.teal[4],8)
        for j in range(4):
            p=Vector((x-.771-.139*j,y-.189+.21*j,6.989+j*.941))
            b.bore(p,p+Vector((-.042,.062,.307)),.294,c.paper[5],9)
        p=Vector((x+1.883,y+.431,7.389))
        b.lathe(p,[(0,1.732,c.leaf[4]),(.449,1.757,c.leaf[5]),(.514,1.476,c.wool[6]),
                  (.549,1.316,c.sun[5])],16,-Y)
        for j in range(4):
            d=Vector((cos(j*pi/4),0,sin(j*pi/4)))*1.316
            b.bore(p-.571*Y-d,p-.571*Y+d,.063,c.wool[5],5)
    b.finish()


def tea():
    b=Joinery("tea",c)
    b.eased((0,0,.302),(13.333,8.3,.604),.957,c.walnut[3])
    b.eased((0,0,.635),(12.849,7.848,.184),.886,c.oak[4])
    for x,y,s in [(-2.838,-1.218,-1),(2.448,-1.536,1)]:
        cup(b,x,y,.748,c.ivory,1.292,s)
        b.hoop((x,y,3.654),2.281,.123,c.teal[4],n=14)
        b.hoop((x,y,2.991),2.244,.088,c.teal[4],n=14)
    for i,ink in enumerate([c.sky,c.juniper,c.red]):
        x=(i-1)*3.993
        b.eased((x,2.162,3.979),(3.813,3.41,6.5),.523,ink[2])
        b.eased((x,2.162,7.284),(3.917,3.521,.774),.456,c.gold[4])
        b.eased((x,2.162,7.695),(3.11,2.746,.182),.566,ink[4])
        b.front((x,.405,5.146),(2.871,.156,2.547),.412,c.ivory[5])
        for s in [-1,1]:
            bead(b,Vector((x,.293,4.47)),Vector((.903*s,0,1.365)),.427,[ink[4],ink[5]])
    b.finish()


def tins():
    b=Joinery("tins",c)
    for i in range(6):
        x=(i%3-1)*4.409
        z=i//3*4.36
        j=[c.red,c.juniper,c.sun,c.sky,c.iris,c.teal][i]
        b.lathe((x,0,z),[(0,1.863,c.iron[3]),(.294,2.083,c.ivory[5]),(.791,2.013,j[2]),
              (3.681,2.101,j[4]),(4.047,2.188,c.ivory[5]),(4.338,2.133,c.ivory[3]),
              (4.364,1.898,c.ivory[4])],16)
        b.hoop((x,0,z+.892),2.038,.094,c.gold[5])
        b.hoop((x,0,z+3.582),2.107,.102,c.gold[4])
        b.bore((x,-2.024,z+2.192),(x,-2.18,z+2.192),1.091,c.paper[6],12)
        b.box(x,-2.21,z+2.172,1.321,.123,.364,j[2])
    b.finish()


soda()
fizz()
tea()
tins()
export(MODELS/"northstar_furnishings"/"sundries.glb")
pieces=[]
for i,name in enumerate(["soda","tea","tins","sparkling"]):
    x=16*(i-1.5)
    pieces.extend([("Dresser",x,0,0),(name,x,0,7.673)])
room_studio(scene,source,studio,c,"sundries",pieces,camera=(12,-74,49),focus=(0,0,8.792),lens=43,
            depth=59,back=16,references={"shopfloor":["Dresser"]})
