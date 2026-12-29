"""Mill City post, sealed correspondence and southbound sorting trays."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, channels, room_studio
from northstar_mailroom import folders, mail, parcel
from northstar_rail import clock_face, compass, enamel


scene,source,studio=begin("The last collection")
c=HousePaint()
enamel(c)
a,t,m,i,o,g=c.gold,c.tin,c.claret,c.iron,c.oak,c.juniper


def stand(name,n):
    b=Joinery(name,c)
    h=8.217*n
    b.eased((0,9.016,h*.5),(28.981,1.633,h),.511,c.walnut[2])
    for x in (-13.891,0,13.891):
        b.eased((x,-.411,h*.5),(.962,20.046,h),.296,c.walnut[3])
        for k in range(n):
            y=k*8.217
            b.front((x,-10.636,y+4.357),(.693,.504,6.979),.316,o[4])
            b.bore((x,-10.746,y+6.593),(x,-11.09,y+6.593),.251,a[3],7)
    for j in range(n+1):
        z=.443+j*8.217
        b.eased((0,-.349,z),(29.723,21.488,.887),.312,o[3])
        b.box(0,-11.121,z+.094,28.716,.174,.337,a[4])
        if j==n:
            break
        for s in (-1,1):
            x=6.927*s
            count=4 if (j+s)%3 else 3
            for k in range(count):
                y=-4.671+2.421*k
                ink=(c.plum,c.red,g)[(k+j)%3]
                mail(b,(x,y,z+2.126+.186*k),.999,.341,.068*sin(k*3-j),ink)
            for dx in (-4.186,4.186):
                b.bore((x+dx,-8.624,z+.741),(x+dx,4.11,z+2.633),.264,t[3],6)
    b.finish()


def drop():
    b=Joinery("Collection",c)
    b.eased((0,1.181,.648),(28.227,17.873,1.296),.754,m[1])
    b.front((0,1.238,11.515),(27.354,16.269,21.772),3.119,m[3])
    b.front((0,1.311,19.993),(29.421,18.31,11.107),4.234,m[4])
    b.front((0,-7.712,19.542),(27.152,1.336,9.713),3.331,m[2])
    channels(b,"POST",5.213,19.641,5.531,[(-8.417,.668,m[1]),(-8.884,.519,c.pan[6])])
    b.eased((0,.941,13.264),(29.48,17.838,.798),.653,a[4])
    b.front((0,-7.141,8.751),(23.115,.816,5.672),1.218,t[1])
    b.front((0,-7.587,9.771),(21.132,1.021,1.367),.416,a[3])
    b.box(0,-8.2,9.709,19.512,.327,.334,a[5])
    b.front((0,-7.442,4.151),(14.133,.791,4.107),.418,m[2])
    b.front((0,-7.817,4.131),(12.874,.393,3.618),.493,c.paper[4])
    for j in range(2):
        b.box(0,-8.081,4.694-j*1.084,10.436-j*3.192,.167,.413,t[2])
    for s in (-1,1):
        x=s*10.413
        b.bore((x,-7.016,4.193),(x,-7.642,4.193),1.047,a[4],10)
        b.bore((x,-7.656,4.392),(x,-7.807,4.392),.369,t[1],7)
        b.box(x,-7.771,3.813,.259,.139,.656,t[1])
    mail(b,(-3.461,-8.554,7.586),.911,.353,-.166,c.teal)
    b.finish()


def sorting():
    b=Joinery("Sorting",c)
    b.eased((0,0,.318),(27.021,19.421,.636),1.078,g[2])
    b.eased((0,0,.644),(26.364,18.921,.118),1.072,g[3])
    for j in range(6):
        x=-6.863+.248*sin(j*1.894)
        mail(b,(x,.433+.542*sin(j),.712+j*.53),.941,0,.149*cos(5.712*j),c.red)
    for j in range(4):
        b.folio((6.421,.353-.492*j,.718+1.132*j),10.877,12.246,1.129,
                (c.sky,c.juniper,c.sky,c.teal)[j],.077*sin(j*4.27))
    mail(b,(5.522,-.513,5.249),.704,0,.244,t)
    b.bore((-12.371,-6.883,.921),(.131,-6.137,.947),.28,o[4],8)
    b.bore((.131,-6.137,.947),(1.346,-6.06,.952),.282,i[5],7,.089)
    b.finish()


stand("ByRail",2)
stand("ByHand",1)
drop()
sorting()
export(MODELS/"northstar_furnishings"/"lettersort.glb")
work=[]
for j,name in enumerate(("ByRail","Collection","ByHand","Sorting")):
    x=(j-1.5)*32
    work.extend([("PressTable",x,0,0),(name,x,0,10.255)])
work.extend([("stamp",36,9.291,10.255,-.32,.796),("permit",16,2,19.373,.136)])
room_studio(scene,source,studio,c,"lettersort",work,camera=(21,-157,86),
            focus=(0,0,14.792),lens=43,back=17,depth=78,wall=57,width=1742,height=823,
            references={"pressroom":["PressTable"],"stationery":["stamp","permit"]})
