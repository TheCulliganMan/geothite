"""Minnesota farm carpentry. Coordinates are source pixels, looking north."""

from math import atan2, cos, pi, sin, tau
from mathutils import Matrix, Vector

from northstar_art import bead, blade, ramp, ray
from northstar_housewares import X, Y, Z
from northstar_navigation import rotate


class Farm:
    def __init__(self,c):
        self.c=c
        self.red=ramp("Oxide barn paint","401821 5f2025 882426 a22d2b bb3530 d74b35 e76942 fa9759",.782)
        self.milk=ramp("Whitewash","5a4545 886b5e ac9281 d2bca0 e8d7b0 faedcc fff9e0 fffdf1",.934)
        self.tin=ramp("Terned steel","121b2a 1b2939 253950 2e4961 415e74 607f8a 849fa1 b1bebb",.44,.32)
        self.zinc=ramp("Galvanized metal","2e333a 4e5355 737473 8d908a a9aeaa bfc6b6 d4d6c0 ebe8ce",.57,.22)
        self.ledge=ramp("Rounded bluestone","39343e 554b4b 73635a 8b7870 a6927c b9ab92 d6c5a9 f2dfc1",.947)
        self.wheat=ramp("Oat straw","5d2f18 7e4019 9e5b20 bf7a26 df9d32 f3b847 ffda6d fff0a1",.902)
        self.snow=ramp("Windblown snow","456887 698fa7 87afc2 a4c6d6 c6e0ea d9ebee e9f5f6 fdfdfa",.814)


def brace(b,a,q,face,thick,ink):
    # A sawn timber in the facade plane, including a proper square end.
    start=Vector(a)
    end=Vector(q)
    v=end-start
    m=Matrix.Rotation(-atan2(v.z,v.x),3,"Y")
    b.eased((start+end)*.5,(v.length,thick,face),min(.128,face*.142),ink,n=1,turn=m)


def star(b,p,r,brass):
    start=Vector(p)
    high=start-Y*(.189*r)
    for i in range(8):
        a=i*pi/4
        v=Vector((cos(a),0,sin(a)))
        t=Vector((-v.z,0,v.x))
        tip=start+v*r*(1. if i%2==0 else .592)
        for s in (-1,1):
            leg=start+v*r*.289+t*(s*r*.154)
            loop=[high,tip,leg] if s==1 else [high,leg,tip]
            b.panel(loop,brass[5 if s==1 else 2])
    b.bore(high,high-Y*.251,r*.162,brass[6],10)


def bale(b,p,scale,angle,farm,number):
    # A pressed rectangular bale. A dark binding sinks into each bundle.
    h=scale*5.142
    w=scale*9.914
    d=scale*5.984
    rotate(b,angle,p)
    wheat=farm.wheat
    b.eased((0,0,h*.479),(w,d,h),.788*scale,wheat[3+number%2],n=2)
    for j in range(7):
        for s in (-1,1):
            z=(.108+.124*j)*h
            f=.3*sin(j*2.96+number)
            b.bore((-w*.428,s*d*.486,z),(w*.431,s*d*.491,z+scale*f),
                   scale*.284,wheat[3+(j+number)%3],5,scale*.222)
        b.bore((-w*.419,(j-3)*d*.121,h*.932),(w*.413,(j-3)*d*.12,h*.981),
               scale*.316,wheat[4+(j+number)%3],5,scale*.171)
    for s in (-1,1):
        x=s*w*.273
        loop=[(-.493,.08),(-.506,.893),(-.432,1.006),(.427,1.006),
              (.5,.921),(.506,.11),(.4,.036),(-.42,.025),(-.493,.08)]
        b.bend([(x,y*d,z*h) for y,z in loop],.142*scale,wheat[1],6)
    for i in range(9):
        x=sin(i*1.99+number)*w*.417
        z=(.472+.372*cos(i*1.716))*h
        b.bore((x,-.461*d,z),(x+scale*cos(i)*1.19,-.573*d,z+scale*.453*sin(i*3.45)),
               scale*.102,wheat[5+i%2],4,scale*.021)
    rotate(b)


def yard_grass(b,p,farm,seed,scale=1.):
    q=Vector(p)
    for i in range(9):
        a=i*2.435+seed
        v=ray(a)
        reach=scale*(1.299+1.282*(.5+.5*cos(i*1.03)))
        delta=v*reach+Z*scale*(.639+(i%5)*.614)
        leaf=farm.c.leaf if (i+seed)%5 else farm.wheat
        blade(b,q+v*scale*.429,delta,Z.cross(v)*scale*.394,Z*.758*scale,
              [leaf[1],leaf[2+i%2],leaf[4+i%2]])


def casting(b,text,at,ink,r=.331,spacing=4.321):
    # Locally drawn capitals fit either a curved tank or a tilted plaque.
    letters={
        " ":[],
        "1":[[(.286,1.196),(1.378,2.),(1.378,-2.)],[(.152,-2.),(2.592,-2.)]],
        "9":[[(2.582,.148),(1.898,-.435),(.653,-.435),(.058,.136),(.058,1.358),
              (.657,2.),(1.897,2.),(2.582,1.296),(2.582,-1.131),(1.784,-2.),(.553,-2.)]],
        "-":[[(.15,0),(2.42,0)]],
        "C":[[(2.643,1.271),(1.967,2),(.651,2),(0,1.156),(0,-1.166),(.651,-2),
              (1.967,-2),(2.643,-1.276)]],
        "F":[[(0,-2),(0,2),(2.645,2)],[(0,.14),(2.057,.14)]],
        "G":[[(2.63,1.274),(1.956,2),(.654,2),(0,1.153),(0,-1.164),(.654,-2),(1.971,-2),
              (2.643,-1.281),(2.643,-.076),(1.289,-.076)]],
        "K":[[(0,2),(0,-2)],[(2.581,2),(0,-.34)],[(.976,.538),(2.671,-2)]],
        "P":[[(0,-2),(0,2),(1.765,2),(2.48,1.441),(2.48,.669),(1.89,0),(.071,0)]],
        "Q":[[(.666,-2),(0,-1.228),(0,1.193),(.686,2),(1.939,2),(2.66,1.171),
              (2.66,-1.222),(1.955,-2),(.666,-2)],[(1.687,-.876),(2.971,-2.327)]],
        "S":[[(2.553,1.33),(1.991,2),(.72,2),(.024,1.346),(.024,.703),(.72,.095),
              (1.91,-.053),(2.601,-.596),(2.601,-1.337),(1.91,-2),(.609,-2),(0,-1.375)]],
        "U":[[(0,2),(0,-1.26),(.737,-2),(1.874,-2),(2.62,-1.26),(2.62,2)]],
        "V":[[(-.134,2),(1.29,-2),(2.758,2)]],
        "W":[[(-.233,2),(.289,-2),(1.333,.367),(2.294,-2),(2.857,2)]],
        "X":[[(0,2),(2.59,-2)],[(0,-2),(2.59,2)]],
        "Y":[[(-.164,2),(1.32,.096),(2.768,2)],[(1.32,.096),(1.32,-2)]],
        "Z":[[(0,2),(2.628,2),(-.034,-2),(2.698,-2)]],
        "O":[[(.666,-2),(0,-1.228),(0,1.193),(.686,2),(1.939,2),(2.66,1.171),
              (2.66,-1.222),(1.955,-2),(.666,-2)]],
        "T":[[(-.135,2),(2.775,2)],[(1.311,2),(1.311,-2)]],
        "H":[[(0,2),(0,-2)],[(2.586,2),(2.586,-2)],[(0,.074),(2.586,.074)]],
        "L":[[(0,2),(0,-2),(2.672,-2)]],
        "B":[[(0,-2),(0,2),(1.776,2),(2.47,1.568),(2.47,.696),(1.865,0),(.189,0)],
             [(1.853,0),(2.609,-.465),(2.609,-1.478),(1.885,-2),(.019,-2)]],
        "E":[[(2.592,2),(0,2),(0,-2),(2.599,-2)],[(0,0),(2.127,0)]],
        "M":[[(0,-2),(0,2),(1.471,-.152),(2.923,2),(2.923,-2)]],
        "I":[[(0,2),(2.534,2)],[(1.267,2),(1.267,-2)],[(0,-2),(2.534,-2)]],
        "D":[[(0,-2),(0,2),(1.458,2),(2.592,.921),(2.592,-.99),(1.457,-2),(0,-2)]],
        "J":[[(.475,2),(2.641,2)],[(2.093,2),(2.093,-1.1),(1.626,-2),(.57,-2),(0,-.948)]],
        "A":[[(0,-2),(1.097,2),(1.683,2),(2.786,-2)],[(.426,-.58),(2.326,-.58)]],
        "N":[[(0,-2),(0,2),(2.586,-2),(2.586,2)]],
        "R":[[(0,-2),(0,2),(1.765,2),(2.48,1.441),(2.48,.669),(1.89,0),(.071,0)],
             [(1.067,0),(2.589,-2)]]}
    for i,char in enumerate(text):
        center=(i-(len(text)-1)*.5)*spacing
        for line in letters[char]:
            b.bend([at(x+center-1.248,y) for x,y in line],r,ink,7)
