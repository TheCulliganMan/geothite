"""Eight midnight-blue tables and the raspberry trail in the lodge dining hall."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("The missing slice")
c=HousePaint()


from northstar_art import ramp
cloth=ramp("Midnight linen","0c162c 172d59 1c4086 2853a2 3665b9 5482ce 7cb2db",.97)


def chair():
    b=Joinery("Bentwood",c)
    for x in (-4.846,4.846):
        for y in (-4.274,4.274):
            b.bore((x*1.211,y*1.177,.11),(x,y,7.825),.623,c.walnut[3],8,.831)
            b.bore((x*1.211,y*1.177,0),(x*1.187,y*1.163,.864),.689,c.gold[3],8)
        b.bore((x*1.116,-4.542,3.327),(x*1.116,4.542,3.327),.456,c.walnut[4],7)
    b.bore((-5.626,0,3.284),(5.626,0,3.284),.543,c.ash[3],7)
    b.eased((0,-.139,7.626),(13.71,12.647,1.576),3.024,c.walnut[3])
    b.eased((0,-.167,8.264),(13.433,12.339,.54),2.875,c.oak[4])
    b.cushion((0,-.591,9.028),12.738,11.324,1.942,c.juniper[4],c.juniper[5])
    # Two lengths of steamed birch. The inner one fans out at the seat.
    for k in range(2):
        r=5.412-2.613*k
        z=14.386-1.237*k
        path=[(r+.625*k,4.637,7.197),(r,5.25,11.154)]
        path.extend((cos(j*pi/14)*r,5.997+.394*sin(j*pi/14),
                     z+(5.166-3.418*k)*sin(j*pi/14)) for j in range(15))
        path+= [(-r,5.25,11.154),(-r-.625*k,4.637,7.197)]
        b.bend(path,.847-.339*k,c.ash[3+k],7)
    for s in (-1,1):
        b.bore((5.424*s,5.747,13.203),(5.424*s,5.981,14.215),.967,c.gold[4],10)
    b.bend([(5.438*cos(pi*j/12),6.011+.398*sin(pi*j/12),
             11.226+5.177*sin(pi*j/12)) for j in range(1,12)],.585,c.walnut[4],6)
    b.front((0,6.057,17.773),(2.702,1.363,3.215),1.259,c.walnut[3])
    for s in (-1,1):
        b.box(0,6.115+s*.638,17.872,1.429,.492,1.429,c.gold[5],0)
    b.finish()


def supper():
    b=Joinery("Linen",c)
    b.lathe((0,0,0),[(0,7.754,c.walnut[1]),(.318,8.174,c.walnut[2]),
        (.893,8.186,c.walnut[4]),(1.314,7.987,c.ash[3]),(1.696,6.229,c.walnut[3]),
        (1.926,6.07,c.gold[4]),(2.627,3.088,c.ash[4]),(3.041,2.739,c.walnut[3]),
        (4.687,3.667,c.walnut[4]),(5.961,2.643,c.walnut[3]),(6.359,2.657,c.gold[3]),
        (9.678,2.278,c.walnut[4]),(10.052,3.211,c.gold[3]),(10.899,3.211,c.walnut[4]),
        (11.916,6.587,c.walnut[3]),(12.943,13.057,c.walnut[2]),(14.231,15.518,c.walnut[4])],20)
    # A heavy cloth gathers in short folds below an embroidered double hem.
    last=None
    for r,h,wave,ink in [(14.763,9.84,1.,cloth[1]),(15.471,9.803,1.,cloth[2]),
        (15.423,10.523,.94,cloth[2]),(15.44,10.847,.937,c.gold[4]),
        (15.463,11.105,.902,cloth[2]),(15.467,11.317,.878,cloth[5]),
        (15.57,13.933,.258,cloth[3]),(15.615,14.417,0,cloth[3]),
        (15.269,14.74,0,cloth[4]),(14.441,14.78,0,cloth[3]),
        (14.207,14.781,0,c.sun[5]),(13.889,14.781,0,cloth[4]),
        (13.661,14.781,0,c.sky[6]),(3.957,14.781,0,cloth[3]),
        (3.654,14.781,0,c.gold[4]),(3.136,14.781,0,cloth[4])]:
        def point(a):
            rad=r+wave*(.446*sin(12*a)+.168*sin(20*a))
            return ray(a)*rad+Z*(h+wave*(.406*cos(8*a)-.289*sin(12*a)))
        loop=b.verts(point(j*tau/72) for j in range(72))
        if last:
            b.connect(last,loop,ink)
        else:
            b.face(loop[::-1],cloth[1])
        last=loop
    b.face(last,cloth[2])
    for j in range(4):
        a=(j+.5)*pi/2
        p=ray(a)*10.267+Z*14.781
        # Ivory with a gilt well and lake-blue line around the lip.
        b.lathe(p,[(0,2.376,c.ivory[1]),(.214,2.521,c.ivory[3]),(.552,3.706,c.ivory[4]),
                     (.739,3.637,c.ivory[5]),(.758,3.273,c.teal[4]),(.703,3.148,c.ivory[5]),
                     (.447,2.334,c.ivory[4]),(.432,2.151,c.gold[4]),(.432,1.918,c.ivory[5])],16)
        q=p+ray(a+.5*pi)*4.157
        v=ray(a)
        u=ray(a+pi/2)
        b.bore(q+v*2.37+Z*.217,q-v*1.295+Z*.217,.167,c.iron[6],6)
        bead(b,q-v*1.053+Z*.281,-v*1.498,.473,[c.iron[5],c.iron[7]],7)
        for i in range(3):
            b.bore(q-u*8.613+u*(i-1)*.329+Z*.201-v*.92,
                   q-u*8.613+u*(i-1)*.329+Z*.201-v*2.078,.124,c.ivory[4],5)
        b.box(*(q-u*8.613+Z*.229+v*.845),3.644,.414,.264,c.iron[6],a)
        b.box(*(q-u*8.613+Z*.229-v*.917),.38,.827,.252,c.ivory[4],a)
        q=ray(j*pi/2)*10.549+Z*14.784
        cup(b,q.x,q.y,q.z,c.ivory,.841,angle=j*pi/2)
    b.finish()


def service():
    b=Joinery("Lamp",c)
    b.lathe((0,0,0),[(0,2.961,c.iron[1]),(.279,3.111,c.gold[2]),(.517,2.863,c.gold[4]),
        (.675,2.287,c.gold[3]),(1.347,1.153,c.gold[2]),(1.634,1.443,c.gold[4]),
        (2.439,1.467,c.teal[3]),(3.061,.742,c.teal[4]),(3.437,.744,c.gold[4]),
        (3.648,1.577,c.gold[3]),(3.891,1.649,c.gold[5]),(4.17,1.31,c.gold[3]),
        (4.718,1.677,c.cream),(5.891,1.814,c.cream),(7.699,1.365,c.lit),
        (8.631,1.259,c.lit),(8.739,1.669,c.gold[5]),(9.093,1.736,c.gold[4]),
        (9.572,1.086,c.gold[3]),(9.874,1.066,c.gold[4]),(10.161,.387,c.gold[4])],14)
    for s in (-1,1):
        b.bend([(s*1.263,0,3.647),(s*2.086,0,4.278),(s*2.024,0,6.079),
                (s*1.612,0,8.491),(s*1.293,0,8.976)],.139,c.gold[3],6)
    b.finish()
    b=Joinery("Napkins",c)
    for i in range(4):
        a=(.5+i)*pi/2
        p=ray(a)*10.267+Z*.557
        b.box(*p,4.166,2.457,.296,c.plum[3],a-.141)
        b.box(*(p+Z*.181),4.133,2.147,.163,c.red[4],a-.141)
        for k in (-1,1):
            b.box(*(p+Z*.284+ray(a-.141)*1.711*k),.214,2.108,.143,c.wool[5],a-.141)
        b.box(*(p+Z*.289),.872,2.342,.186,c.gold[4],a-.141)
    b.finish()
    b=Joinery("Raspberry",c)
    for k in range(7):
        a=pi*(1.13+k*.119)
        u=ray(a)*1.571
        b.bore(u+Z*(.421+.004*k),u+Z*(.512+.013*k),.214+.046*k,c.plum[3+k%2],7)
    for j,(x,y,r) in enumerate([(-.72,.397,.691),(.631,.883,.451),(.352,-.398,.549),
                                 (-1.469,.269,.313),(.923,-.473,.316),(1.719,.681,.236)]):
        p=Vector((x,y,.413))
        b.bore(p,p+Z*r,.931*r,c.plum[3+j%2],7,.76*r)
        bead(b,p+Z*.612*r,Z*.67*r,.644*r,[c.plum[4],c.red[5]],6)
    for x,y in [(1.891,-.812),(-.861,1.418),(.256,.347),(-1.201,-.373)]:
        b.box(x,y,.564,.443,.429,.264,c.oak[5],x)
    b.finish()


chair()
supper()
service()
export(MODELS/"northstar_furnishings"/"supper.glb")
items=[("Linen",0,0,0),("Lamp",0,0,14.781),("Raspberry",-7.26,7.26,14.781)]
for i,(x,y) in enumerate([(-8,24),(24,8),(8,-24),(-24,-8)]):
    items.append(("Bentwood",x,y,0,-i*pi/2))
room_studio(scene,source,studio,c,"supper",items,camera=(-28,-71,88),focus=(0,-1.351,9.613),
            lens=46,depth=101,wall=56,back=39,width=1420,height=1060,samples=16)
