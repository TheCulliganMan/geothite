"""Saturday market • oat batards, field preserves, fruit and prairie stems."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Co-op • Corner bakeshop")
c=HousePaint()


from northstar_art import ramp
from northstar_housewares import willow

bread=ramp("Honey oat bread","742813 a14413 c3631f d87825 eb9340 f8b765 ffd68a ffedb5",.79)
blackberry=ramp("Berry cordial","17122c 291539 37214b 59335b 78437c 996297 c586bb f09edf",.23)




def baguettes():
    b=Joinery("storeBread",c)
    willow(b,5.986,3.632,3.304)
    for i,(x,y,h,s) in enumerate([(-3.036,.23,9.895,-.238),(.201,1.733,11.402,.06),
                                   (2.958,-.152,10.792,.205),(-.208,-1.838,8.015,-.064)]):
        u=(Z+s*X+Y*(.14-i*.046)).normalized()
        p=Vector((x,y,.374))
        b.lathe(p,[(0,.965,bread[2]),(.817,1.412,bread[3]),(.247*h,1.748,bread[4]),
                   (.735*h,1.82,bread[4]),(.855*h,1.656,bread[4]),(.913*h,1.455,bread[5]),
                   (.978*h,.949,bread[5]),(h,.282,bread[6])],12,u)
        side=u.cross(-Y).normalized()
        front=side.cross(u)
        for j in range(3):
            mid=p+u*(h*(.431+j*.207))
            pts=[]
            for a in [.897,.571,.261,0,-.24,-.54,-.874]:
                r=1.808 if j<2 else 1.672+.134*a
                pts.append(mid+(front*cos(a)-side*sin(a))*r-u*(a*.556))
            stalk(b,pts,[.021,.135,.241,.289,.222,.118,.02],bread[2],7)
            stalk(b,[p+.066*u+front*.119 for p in pts],
                  [.011,.077,.163,.207,.144,.09,.011],bread[7],7)
    b.finish()


def preserves():
    b=Joinery("storePreserves",c)
    for i,(x,y,h,r,jam,cloth) in enumerate([(-3.027,-.448,7.382,2.756,c.plum,c.red),
                                              (3.024,.782,8.913,2.784,blackberry,c.sky)]):
        b.lathe((x,y,0),[(0,r*.845,jam[2]),(.262,r,c.ivory[4]),(.831,r,jam[1]),
                (h*.256,r*.96,jam[2]),(h*.276,r*.984,c.gold[4]),(h*.59,r*.984,c.paper[5]),
                (h*.616,r*.977,c.gold[3]),(h*.714,r*.941,jam[3]),(h*.822,r*.773,jam[4]),
                (h*.972,r*.736,jam[2]),(h,r*.863,c.gold[5])],20)
        b.front((x,y-r*.987,h*.427),(2.742,.248,1.883),.552,c.paper[4])
        for k,(u,z) in enumerate([(-.601,-.112),(.452,-.286),(.142,.302)]):
            b.bore((x+u,y-r,h*.436+z),(x+u,y-r-.257-.056*k,h*.436+z),.525,jam[3+k%2],10)
        bead(b,Vector((x-.102,y-r-.31,h*.456+.534)),Vector((-.955,.054,.452)),.329,
             [c.leaf[2],c.leaf[4]],6)
        # Plaid disk on the lid with a gathered hem of alternating hue.
        b.lathe((x,y,h-.752),[(0,r*.872,cloth[3]),(.788,r*.912,cloth[4]),
                              (.977,r*.831,cloth[5])],20)
        rings=[]
        for row in [0,1]:
            path=[]
            for j in range(32):
                a=j*tau/32
                rad=r*(.864 if row else 1.065+.077*sin(8*a))
                path.append((x+rad*cos(a),y+rad*sin(a),h-.516 if row else h-1.789-.234*cos(4*a)))
            rings.append(b.verts(path))
        for j in range(32):
            k=(j+1)%32
            b.face([rings[0][j],rings[0][k],rings[1][k],rings[1][j]],cloth[3+j%3])
        b.hoop((x,y,h-.561),r*.899,.187,c.oak[6],n=20)
        for t in [-1.296,0,1.296]:
            extent=((r*.811)**2-t*t)**.5
            for a in [0,pi/2]:
                b.box(x+t*cos(a),y+t*sin(a),h+.233+.017*a,.328,2*extent,.045,c.paper[4],a)
    b.finish()


def fruit():
    b=Joinery("storeHarvest",c)
    willow(b,6.245,4.671,3.449)
    for i,(x,y,z) in enumerate([(-3.372,1.437,2.537),(0,2.042,2.412),(3.326,1.617,2.622),
                                 (-3.551,-1.744,2.603),(.303,-1.891,2.662),(3.789,-1.564,2.541),
                                 (-1.693,-.184,5.302),(2.009,.324,5.647)]):
        ink=[c.plum,c.leaf,c.red,c.sun][i%4]
        pear=(i%4 in (1,3))
        neck=1.148 if pear else 0
        a=i*2.84
        p=Vector((x,y,z))
        axis=(Z+ray(a)*.418).normalized()
        b.lathe(p,[(-1.679,.454,ink[1]),(-1.316,1.123,ink[2]),(-.526,1.713,ink[3]),
                   (.407,1.887,ink[3]),(1.113,1.442,ink[4]),(1.606+neck,.778,ink[4]),
                   (1.342+neck,.321,ink[3])],12,axis)
        q=p+axis*(1.244+neck)
        b.bore(q,q+axis*1.209+X*.147,.139,c.walnut[3],7)
        bead(b,q+axis*.89,ray(a)*1.701+Z*.372,.536,[c.leaf[2],c.leaf[5]])
    b.finish()


def stems():
    b=Joinery("storeFlowers",c)
    j=c.teal
    b.lathe((0,0,0),[(0,2.618,j[1]),(.348,2.923,j[3]),(.631,2.921,j[4]),
                (3.566,3.542,j[3]),(3.841,3.589,c.ivory[6]),(4.829,3.787,j[4]),
                (5.108,3.93,c.gold[3]),(5.251,3.481,c.gold[5]),(4.684,3.123,c.iron[1])],16)
    for i in range(8):
        t=i*2.39
        u=ray(t)
        v=Z.cross(u)
        foot=Z*4.443+u*.791
        p=u*(5.504-i*.507)+Z*(6.585+i*.649)
        b.bore(foot,p,.129,c.leaf[2],6)
        bead(b,foot+u*1.853,u*2.91+v*.953+Z*1.961,.819,[c.leaf[3],c.leaf[5]])
        q=(u*.488+Z*.875-Y*.227).normalized()
        v=q.cross(u).normalized()
        w=v.cross(q)
        ink=[c.sun,c.plum,c.wool,c.iris][i%4]
        for j in range(8):
            a=j*pi/4
            bead(b,p,(w*cos(a)+v*sin(a))*1.837+q*.54,.594,[ink[4],ink[6]],6)
        b.lathe(p,[(0,.765,c.sun[1]),(.367,.831,c.sun[3]),(.623,.54,c.sun[5])],9,q)
    b.finish()


baguettes()
preserves()
fruit()
stems()
export(MODELS/"northstar_furnishings"/"provisions.glb")
pieces=[(name,16*(i-1.5),0,0) for i,name in enumerate(
        ("storeFlowers","storeHarvest","storeBread","storePreserves"))]
room_studio(scene,source,studio,c,"provisions",pieces,camera=(9,-76,44),focus=(0,0,4.882),
            lens=44,depth=50,back=19)
