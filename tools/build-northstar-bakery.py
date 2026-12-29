"""Day-old toast rack, waxed wedges and vintage fruit punnets."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Cooperative • Breakfast case")
c=HousePaint()


from northstar_housewares import willow


def wedge():
    b=Joinery("cheese",c)
    s=c.sun
    b.eased((0,0,.384),(12.614,10.221,.768),1.902,c.oak[3])
    b.eased((0,0,.783),(11.852,9.714,.267),1.516,c.oak[5])
    for i,(x,y,h) in enumerate([(-5.561,-2.679,3.737),(-4.885,-2.023,2.986)]):
        z=.904+i*3.737
        arc=[(x+9.612*cos(t),y+9.612*sin(t),z) for t in (j*.089 for j in range(9))]
        b.prism([(x,y,z)]+arc,(0,0,h),s[5])
        for a,d in zip(arc,arc[1:]):
            def bump(p):
                u,v,_=p
                return (u+(u-x)*.048,v+(v-y)*.048,z)
            b.prism([a,bump(a),bump(d),d],(0,0,h+.031),c.red[3+i])
        for k,(u,v,r) in enumerate([(1.647,.632,.475),(3.944,.352,.521),
                                     (5.273,.735,.808),(7.35,.328,.594),(8.363,.74,.341)]):
            p=(x+u,y+.064,z+v*h)
            b.bore(p,Vector(p)-.132*Y,r,s[2],11)
            b.bore(Vector(p)-.13*Y,Vector(p)-.176*Y,r*.786,s[3],10)
            if i:
                q=(x+u,y+v*u*.67,z+h)
                b.bore(q,Vector(q)+Z*.066,r*.861,s[3],10)
    b.finish()


def rack():
    b=Joinery("toast",c)
    o=c.oak
    b.eased((0,0,.447),(10.752,10.295,.894),1.023,c.ivory[4])
    b.eased((0,0,.958),(10.303,9.847,.321),.741,c.ivory[6])
    for i in range(5):
        y=(i-2)*2.037
        if i<4:
            yb=y+1.02
            b.front((0,yb,4.847),(7.797,1.489,7.298),1.374,o[3])
            b.front((0,yb,8.234),(9.014,1.569,3.384),1.684,o[3])
            b.front((0,yb+.035,8.198),(8.328,1.598,2.737),1.251,o[5])
            b.front((0,yb,4.982),(7.232,1.651,6.784),1.117,o[5])
            if i==0:
                for k in range(15):
                    p=Vector((2.988*sin(k*2.34),yb-.853,2.696+.401*k))
                    b.bore(p,p-.045*Y,.083+.067*(k%3),o[4],6)
        pts=[(4.392*cos(a),y,1.079+4.212*sin(a)) for a in (k*pi/12 for k in range(13))]
        b.bend(pts,.203,c.gold[5])
    b.finish()


def rolls():
    b=Joinery("breadRoll",c)
    willow(b,6.177,4.813,3.633)
    for i,(x,y,z) in enumerate([(-2.688,-1.37,.545),(2.572,-1.39,.54),(-2.178,1.933,1.483),
                                  (2.145,1.844,1.477),(.143,.312,4.325)]):
        b.lathe((x,y,z),[(0,1.524,c.sun[0]),(.685,2.103,c.sun[1]),(1.091,2.367,c.sun[2]),
                         (2.373,2.391,c.oak[5]),(3.096,2.019,c.oak[4]),
                         (3.742,1.244,c.oak[5]),(3.971,.539,c.oak[5])],14)
        for j in range(7):
            a=2.337*j+i
            d=.613+.49*(j%3)
            q=Vector((x,y,z))+d*ray(a)+Z*(4.026-.227*d*d)
            bead(b,q-ray(a)*.218,ray(a)*.531,.112,[c.wool[4],c.wool[6]],6)
    b.finish()


def dairy():
    b=Joinery("butter",c)
    b.eased((0,0,.378),(12.532,8.311,.756),1.898,c.teal[4])
    b.eased((0,0,.795),(11.988,7.668,.356),1.563,c.ivory[6])
    for i,(x,y,a) in enumerate([(-2.911,1.778,.031),(2.728,1.891,-.025),
                                  (.022,1.571,.168),(-2.912,-1.621,.055),(2.818,-1.934,-.096)]):
        z=.963+(i==2)*2.846
        turn=Matrix.Rotation(a,3,"Z")
        b.eased((x,y,z+1.392),(5.617,3.207,2.843),.494,c.sun[6],turn=turn)
        if i==4:
            continue
        b.eased((x,y,z+1.441),(4.407,3.344,2.983),.286,c.paper[5],turn=turn)
        b.eased((x,y,z+1.458),(2.362,3.471,3.061),.206,c.teal[4],turn=turn)
        b.bore((x,y,z+2.979),(x,y,z+3.099),.835,c.sun[5],10)
    b.finish()


def berries():
    b=Joinery("berries",c)
    for i,(x,y,ink) in enumerate([(-3.055,1.521,c.iris),(3.063,1.721,c.red),(.412,-2.599,c.plum)]):
        w=5.624
        b.eased((x,y,1.748),(w,4.161,3.496),.571,c.teal[3])
        for k in [-1,0,1]:
            b.front((x+k*1.517,y-2.035,1.443),(.428,.304,1.715),.211,c.teal[1],2)
        b.eased((x,y,3.267),(5.974,4.479,.637),.483,c.teal[5])
        for j in range(9):
            q=Vector((x+(j%3-1)*1.715,y+(j//3-1)*1.269,3.846+sin(j*1.441)*.229))
            b.lathe(q,[(-.719,.451,ink[1]),(-.231,.844,ink[3]),(.512,.821,ink[4]),
                       (.871,.491,ink[4]),(.744,.316,ink[2])],8)
            u=ray(i+j*2.43)
            bead(b,q+Z*.794,u*.872+Z*.341,.311,[c.leaf[3],c.leaf[5]],5)
    b.finish()


def herbs():
    b=Joinery("nest",c)
    willow(b,5.826,4.106,3.528)
    for x,y in [(-2.791,-.998),(.752,1.627),(3.051,-1.063)]:
        b.sprig((x,y,1.784),2.024,c.oak)
    b.bend([(5.741*cos(t),1.439*sin(t),3.253+7.138*sin(t))
             for t in (i*pi/16 for i in range(17))],.431,c.oak[4],7)
    b.finish()


wedge()
rack()
rolls()
dairy()
berries()
herbs()
export(MODELS/"northstar_furnishings"/"bakery.glb")
pos=[]
for i,name in enumerate(["nest","toast","breadRoll","cheese","butter","berries"]):
    x,y=(i%3-1)*16,9-22*(i//3)
    pos.extend([("Commode" if i<3 else "Table",x,y,0),(name,x,y,7.677 if i<3 else 4.36)])
room_studio(scene,source,studio,c,"bakery",pos,camera=(14,-73,52),focus=(0,-2,8.982),lens=46,
            depth=61,back=22,references={"shopfloor":["Commode","Table"]})
