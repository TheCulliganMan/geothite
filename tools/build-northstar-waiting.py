"""Birch seats with woven cane, a rolled bolster and folded linens."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("By the waiting room")
c=HousePaint()


def chair():
    b=Joinery("Frame",c)
    w=c.ash
    for s in (-1,1):
        x=s*5.935
        for t in (-1,1):
            y=t*4.497
            a=Vector((x+s*.613,y+t*.655,.199))
            d=Vector((x,y,4.347))
            b.bore(a,d,.782,w[4],9,1.134)
            b.bore(a-Z*.139,a+(d-a)*.211,.784,c.iron[2],9,.871)
            b.bore(a+(d-a)*.167,a+(d-a)*.293,.851,c.gold[4],9,.897)
        b.bore((x,4.799,4.661),(x,6.325,12.121),.624,w[4],9,.553)
        for z,y in [(8.498,5.724),(12.351,6.367)]:
            b.bore((x,y-.841,z),(x,y+.563,z),.323,c.gold[4],9,.234)
        b.eased((x+s*.725,-.396,4.893),(1.614,11.439,2.533),.639,w[3])
    for z,h,ink in [(3.74,.816,w[2]),(4.513,1.039,w[4]),(5.106,.497,w[6])]:
        b.eased((0,-.013,z),(15.22,13.116,h),1.939,ink,n=4)
    b.front((0,-6.484,4.376),(11.447,.421,.948),.463,c.juniper[2],n=3)
    for x in (-4.346,4.346):
        b.bore((x,-6.637,4.337),(x,-6.896,4.337),.229,c.gold[3],8)
    b.eased((0,5.859,11.718),(14.335,2.282,4.347),1.046,w[4],edge=.534,
            turn=Matrix.Rotation(-.173,3,'X'))
    b.front((0,5.079,11.881),(11.477,.614,3.624),.891,w[3])
    b.finish()


def cushion(name,ink):
    b=Joinery(name,c)
    b.eased((0,-.642,5.917),(13.138,11.325,1.596),1.89,ink[2],n=4)
    b.cushion((0,-.708,6.324),13.698,11.942,2.737,ink[4],ink[6])
    b.cushion((0,4.153,10.909),11.604,6.632,2.656,ink[3],ink[5],
              Matrix.Rotation(1.362,3,'X'))
    for x in (-3.74,0.,3.74):
        b.bore((x,2.897,10.939),(x,2.481,10.939),.326,ink[2],9,.252)
    b.finish()


def cane():
    b=Joinery("Caned",c)
    b.eased((0,-.276,5.761),(13.867,11.963,.99),1.221,c.oak[5])
    b.eased((0,-.271,6.278),(12.407,10.568,.461),.885,c.walnut[1])
    # Flat reed strips actually pass under and over one another.
    for turning in (True,False):
        length,count=(14,12) if turning else (12,14)
        for j in range(count):
            last=None
            for i in range(-1,length*2):
                a=(i*.5-(length-1)*.5)*.823
                d=(j-(count-1)*.5)*.823
                h=6.745+.142*cos(pi*(j+i*.5))*(1 if turning else -1)
                ring=[]
                for v,z in [(-.279,-.046),(.279,-.046),(.279,.046),(-.279,.046)]:
                    x,y=(a,d+v) if turning else (d-v,a)
                    ring.append((x,y-.271,h+z))
                loop=b.verts(ring)
                reed=c.oak[5+(j%2)] if turning else c.oak[4]
                if last:
                    b.connect(last,loop,reed)
                else:
                    b.face(loop[::-1],reed)
                last=loop
            b.face(last,reed)
    for z in (11.038,12.488):
        b.bore((-5.543,4.297,z),(5.576,4.297,z),.571,c.oak[4],10)
    for i in range(10):
        x=(i-4.5)*1.046
        b.bore((x-.184,4.331,9.494),(x+.184,4.332,13.337),.319,c.oak[5+i%2],7)
    b.finish()


def blanket():
    b=Joinery("Blanket",c)
    # Continuous folded bias wraps from the cushion around the lip.
    course=[(1.822,7.921),(.019,7.934),(-3.865,7.859),(-5.613,7.521),(-6.938,6.847),
            (-7.156,5.784),(-7.183,4.283),(-7.191,3.926),(-7.227,3.31),(-7.179,2.929)]
    def p(i,j):
        x=-5.417+i*.817
        y,z=course[j]
        return (x+.587*j/10,y+.129*cos(i*pi*.5),z+.086*sin(i*.911))
    for j in range(len(course)-1):
        for i in range(10):
            k=(i+(j%2))%2
            pigment=c.teal[4-k] if i not in (1,8) and j!=7 else c.wool[5]
            b.panel([p(i,j),p(i,j+1),p(i+1,j+1),p(i+1,j)],pigment)
        for i in (0,10):
            b.bore(p(i,j),p(i,j+1),.117,c.wool[5],6)
    for i in range(11):
        x,y,z=p(i,9)
        b.bore((x,y,z),(x+.114*sin(i),y-.168,z-.655),.129,c.wool[5],6,.061)
    b.finish()


def towels():
    b=Joinery("Towel",c)
    for x,dye in [(-3.318,c.juniper),(2.758,c.plum)]:
        b.eased((x,-.891,8.218),(5.186,6.536,1.347),.756,c.wool[5])
        b.eased((x,-.851,8.787),(5.171,6.588,.573),.566,c.wool[6])
        b.eased((x,-.917,9.577),(4.837,6.393,1.057),.792,c.wool[5])
        for off in (1.257,1.72):
            b.box(x,-.917-off,10.108,4.499,.228,.059,dye[4])
        b.front((x,-4.106,9.521),(3.375,.326,.211),.096,c.wool[3])
    b.finish()


def bolster():
    b=Joinery("Bolster",c)
    b.lathe((-5.112,.127,9.261),[(0,1.457,c.wool[4]),(.355,1.673,c.plum[3]),
             (.688,1.731,c.plum[5]),(1.527,1.751,c.wool[5]),(5.137,1.696,c.plum[4]),
             (8.781,1.738,c.plum[4]),(9.667,1.739,c.wool[5]),(10.079,1.723,c.plum[5]),
             (10.237,1.327,c.plum[3])],18,X)
    for s in (-1,1):
        b.hoop((s*5.119,.127,9.261),1.137,.119,c.wool[4],X)
        b.bore((s*5.093,.127,9.261),(s*5.332,.127,9.261),.631,c.plum[5],9,.49)
    b.finish()


chair()
cushion("Spruce",c.juniper)
cushion("Blue",c.sky)
cushion("Berry",c.plum)
cane()
blanket()
towels()
bolster()
export(MODELS/"northstar_furnishings"/"waiting.glb")
seats=[]
for i,(cloth,detail) in enumerate([("Blue","Towel"),("Blue",None),("Caned",None),
                                  ("Berry","Blanket"),("Spruce","Bolster"),("Spruce","book")]):
    x=(i-2.5)*16.291
    seats.extend([("Frame",x,0,0),(cloth,x,0,0)])
    if detail:
        if detail=="book":
            seats.append((detail,x,-1.593,7.563,-.106,.717))
        else:
            seats.append((detail,x,0,0))
room_studio(scene,source,studio,c,"waiting",seats,camera=(12,-108,73),focus=(0,-.558,6.823),
            lens=44,back=14,depth=49,wall=41,width=1552,height=642,references={"library":["book"]})
