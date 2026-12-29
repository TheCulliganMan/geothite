"""Felt, brass, reels and chips for Starlight and Aurora."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_arcade import body, edge
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("North star and lake light")
c=HousePaint()





def coin(b,p,ink):
    x,y,z=p
    b.bore((x,y,z),(x,y,z+.33),1.249,ink[4],12)
    b.bore((x,y,z+.314),(x,y,z+.384),.858,c.ivory[4],10)
    b.bore((x,y,z+.362),(x,y,z+.411),.611,ink[3],9)


def card(b,x,y,z,angle,red,back=False,royal=False):
    m=Matrix.Rotation(angle,3,"Z")
    p=Vector((x,y,z))
    def v(u,t,h):
        return p+m@Vector((u,t,h))
    mat=c.red[3] if red else c.iron[2]
    b.eased(v(0,0,.159),(4.639,6.731,.318),.399,c.ivory[5],n=2,turn=m)
    if back:
        b.eased(v(0,0,.344),(4.039,6.13,.123),.244,c.teal[3],n=2,turn=m)
        for j in range(3):
            b.box(*v(0,(j-1)*1.823,.418),1.426,1.426,.089,c.teal[6],angle+pi/4)
        return
    if royal:
        b.eased(v(0,0,.35),(3.684,3.948,.103),.23,c.teal[2],turn=m)
        crown=[(-1.021,-.486),(1.021,-.486),(1.48,1.162),(.599,.393),(0,1.596),
               (-.599,.393),(-1.48,1.162)]
        b.prism([v(u,t,.383) for u,t in crown],(0,0,.166),c.gold[5])
        b.box(*v(0,-1.028,.495),2.249,.494,.188,c.gold[5],angle)
    elif red:
        b.prism([v(0,-1.881,.31),v(1.238,0,.31),v(0,1.881,.31),v(-1.238,0,.31)],(0,0,.131),mat)
    else:
        for i in range(3):
            a=i*tau/3+pi/2
            b.bore(v(.772*cos(a),.817*sin(a),.306),v(.772*cos(a),.817*sin(a),.446),.718,mat,10)
        b.box(*v(0,-.771,.357),.589,1.797,.142,mat,angle)
    for s in (-1,1):
        b.box(*v(s*1.597,-s*2.516,.358),.643,.738,.136,mat,angle)


def cards(label):
    b=Joinery(label,c)
    old=label=="Blackjack"
    ink=c.red if old else c.teal
    edge(b,ink,c.cream if old else c.cool)
    b.eased((0,1.651,.231),(14.332,10.991,.496),.697,c.walnut[4] if old else c.sky[3],n=2)
    b.eased((0,1.651,.51),(13.749,10.393,.223),.536,c.juniper[3] if old else c.teal[2],n=2)
    if label=="Blackjack":
        card(b,-1.065,.892,.624,.184,False,royal=True)
        card(b,2.913,1.698,.827,-.204,True)
        for i in range(2):
            for t in range(4-i):
                coin(b,(-5.198,5.07-i*2.699,.633+.409*t),[c.plum,c.iron][i])
    elif label=="Poker":
        for j in range(5):
            card(b,(j-2)*1.69,2.431-.621*abs(2-j),.628+.413*j,.219*(2-j),j%2==0)
    elif label=="Baccarat":
        for s in (-1,1):
            b.eased((3.364*s,1.644,.641),(6.311,9.882,.171),.532,c.red[3] if s<0 else c.teal[4],n=2)
            card(b,3.354*s,2.011,.73,-s*.113,s<0)
            coin(b,(3.997*s,-1.751,1.071),c.sun)
    elif label=="CardFlip":
        card(b,-2.831,1.031,.618,.098,False,True)
        card(b,2.353,2.142,.663,-.255,True)
        for i in range(3):
            b.bore((i*1.586-1.587,-2.532,.619),(i*1.586-1.587,-2.532,1.047),.513,c.gold[4],8)
    else:
        for i in range(4):
            card(b,0,1.464,.613+.36*i,i*.031,i==3,i!=3)
        for s in (-1,1):
            x=s*4.631
            b.prism([(x-1.746,1.178-s*.863,.619),(x+1.746,1.178-s*.863,.619),
                     (x,1.178+s*1.836,.619)][::s],(0,0,.456),c.cool if s>0 else c.red[4])
    b.finish()



def wheel():
    b=Joinery("Roulette",c)
    edge(b,c.red,c.cream)
    mid=Vector((0,1.286,.013))
    b.lathe(mid,[(0,5.618,c.walnut[2]),(.516,5.879,c.walnut[4]),(1.47,5.526,c.walnut[5]),
                 (1.756,5.286,c.gold[4]),(1.754,4.939,c.gold[3]),(1.286,4.273,c.iron[2]),
                 (.881,3.081,c.iron[2]),(1.413,2.203,c.walnut[4]),(1.827,.859,c.gold[4]),
                 (2.513,.743,c.gold[3]),(2.691,.971,c.gold[5])],24)
    for j in range(18):
        a=tau*j/18
        points=[mid+ray(a+side*.149)*r+Z*h for side,r,h in
                ((-1,2.962,.992),(-1,4.714,1.728),(1,4.714,1.728),(1,2.962,.992))]
        b.face(b.verts(points),c.juniper[4] if not j else c.red[4] if j%2 else c.iron[1])
    for j in range(4):
        d=ray(pi/2*j+.377)
        b.bore(mid+Z*2.372,mid+Z*2.372+d*1.713,.196,c.gold[4],7)
    bead(b,mid+ray(.741)*4.544+Z*1.667,Z*.737,.457,[c.ivory[5],c.ivory[6]],9)
    b.finish()


def dice():
    b=Joinery("Dice",c)
    edge(b,c.red,c.cream)
    b.eased((0,1.228,.443),(14.32,10.923,.892),1.272,c.walnut[4])
    b.eased((0,1.228,.907),(13.295,9.971,.246),1.059,c.juniper[3])
    for s in (-1,1):
        p=Vector((s*3.018,1.295+s*1.303,1.014))
        m=Matrix.Rotation(s*.273,3,"Z")
        b.eased(p+Z*2.119,(4.247,4.247,4.247),.616,c.plum[3] if s>0 else c.red[4],turn=m)
        for x in (-1.,0.,1.):
            for y in (-1.,0.,1.):
                if x==y or (s==1 and x==-y):
                    at=p+m@Vector((1.064*x,1.064*y,4.189))
                    b.bore(at,at+Z*.113,.394,c.ivory[5],9)
        for y in (-1,1):
            for x in (-1,1):
                at=p+m@Vector((1.084*x,-2.079,2.107+1.084*y))
                b.bore(at,at-m@Y*.147,.394,c.ivory[5],9)
        for x in (-1,1):
            at=p+m@Vector((2.092*x,0,2.101))
            b.bore(at,at+m@X*(.155*x),.459,c.ivory[5],10)
    b.finish()


def reels():
    b=Joinery("Slots",c)
    edge(b,c.red,c.cream)
    b.eased((0,1.566,.714),(14.491,10.771,1.428),.851,c.plum[2])
    for s in (-1,1):
        b.eased((s*6.529,1.441,2.431),(1.318,10.326,4.826),.542,c.red[3])
        b.eased((s*6.509,1.624,4.768),(1.511,10.341,.716),.331,c.gold[4])
    for j in (-1,0,1):
        x=j*3.884
        b.bore((x-1.849,1.307,.991),(x+1.849,1.307,.991),3.983,c.ivory[4],20)
        for s in (-1,1):
            b.bore((x+1.691*s,1.307,.991),(x+1.921*s,1.307,.991),4.038,c.gold[3],20)
        if j<0:
            b.bend([(x-1.178,2.732,4.871),(x+.998,2.732,4.871),(x,1.282,5.088),
                    (x-.352,-.466,4.714)],.424,c.red[3],6)
        elif not j:
            b.prism([(0,-.39,4.911),(1.297,1.307,4.909),(0,3.004,4.911),(-1.297,1.307,4.909)],
                    (0,0,.298),c.teal[3])
        else:
            b.bore((x,1.311,4.797),(x,1.311,5.19),1.371,c.red[3],12)
            b.bore((x,1.311,5.121),(x,1.311,5.314),.746,c.sun[4],10)
    b.front((0,5.542,3.181),(13.325,1.934,5.944),.729,c.plum[2])
    b.front((0,5.163,5.755),(12.188,1.772,2.912),.669,c.red[4])
    for i in (-2,-1,0,1,2):
        b.bore((i*2.198,4.391,5.912),(i*2.198,3.947,5.912),.659,c.cream,9)
    b.finish()


def return_case():
    # Against the eastern wall the second half of each block has no
    # aisle. Close the cabinet with a matching card motif and vent.
    b=Joinery("Return",c)
    b.box(0,.426,.842,15.998,14.788,1.684,c.iron[1])
    b.box(0,.426,6.243,15.998,13.886,9.241,c.teal[2])
    b.box(0,5.852,12.862,15.998,4.194,7.816,c.teal[1])
    for z,h,ink in [(1.671,.499,c.gold[4]),(10.718,.528,c.teal[5]),(16.821,.471,c.gold[4])]:
        d=5.244 if z>12 else 14.719
        b.box(0,7.994-d*.5,z,15.997,d,h,ink)
    b.eased((0,-.773,11.292),(14.876,8.341,.824),.361,c.teal[3])
    for i in range(7):
        b.eased((1.874*(i-3),-.812,11.704),(.931,5.874,.129),.277,c.teal[0],n=2)
    b.front((0,3.347,13.738),(13.741,1.241,4.787),.841,c.gold[3])
    b.front((0,2.817,13.738),(13.212,.552,4.122),.689,c.sky[1])
    for i in (-1,0,1):
        x=i*3.719
        b.relief([(x-1.278,13.723),(x,12.048),(x+1.278,13.723),(x,15.398)],2.659,.446,
                 c.cool if i==0 else c.teal[5])
    b.finish()


return_case()
body(c,"Starlight",c.red,c.plum,c.cream)
body(c,"Aurora",c.teal,c.juniper,c.cool)
for name in ("Blackjack","CardFlip","Poker","Baccarat","HighLow"):
    cards(name)
reels()
wheel()
dice()
export(MODELS/"northstar_furnishings"/"cardroom.glb")
items=[]
for i,label in enumerate(["Slots","Blackjack","Roulette","Dice","CardFlip","Poker","Baccarat","HighLow"]):
    x=(i%4-1.5)*16
    y=8-16*(i//4)
    items.extend([("Starlight" if i<4 else "Aurora",x,y,0),(label,x,y,8.519)])
items.extend([("Return",40,8,0,-pi/2),("Return",40,-8,0,-pi/2)])
room_studio(scene,source,studio,c,"cardroom",items,camera=(-23,-86,108),focus=(7.469,-.947,6.726),
            lens=51,wall=44,depth=57,back=19,width=1536,height=904)
