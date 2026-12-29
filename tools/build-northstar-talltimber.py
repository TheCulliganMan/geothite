"""A giant logger's felling axe and the treads at Tall Tale."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Tale of the logger")
c=HousePaint()

from northstar_gates import case, compass, miniature


b=Joinery("Logger",c)
case(b,c.walnut[3])
for i in range(10):
    x=(i-4.5)*8.956
    b.eased((x,0,5.028),(8.904,27.485,.34),.35,c.ash[4+(i*7%4==2)])
    for k in range(3):
        y=-10.055+cos(i*2.259+k)*1.169
        u=x+2.536*(k-1)
        ink=c.ash[3] if (i+k)%2 else c.oak[4]
        b.bend([(u+.286*sin(t*.816+k),y+t*2.193,5.184) for t in range(5+(i*5+k*3)%6)],
               .081,ink,5)


def handle():
    # The grain twists gradually from the poll to the grip stop.
    rings=[(-2.561,.074,1.493,1.131,c.oak[5]),(-1.746,.18,1.771,1.326,c.ash[4]),
           (2.917,.186,1.779,1.316,c.oak[4]),(4.55,.112,1.677,1.143,c.gold[3]),
           (5.66,.075,1.566,1.107,c.walnut[3]),(8.23,-.124,1.434,1.031,c.oak[3]),
           (16.151,-.817,1.366,.997,c.oak[4]),(24.72,-.981,1.395,1.061,c.oak[4]),
           (29.649,-.308,1.496,1.102,c.oak[5]),(32.628,.303,1.542,1.167,c.oak[4]),
           (33.334,.494,1.829,1.366,c.gold[3]),(34.1,.606,1.863,1.386,c.walnut[2])]
    for i in range(9):
        rings.append((35.241+i*1.179,.675+.166*sin(i*.751),1.883,1.414,c.walnut[3+i%2]))
    rings+=[(45.51,.571,1.967,1.556,c.gold[4]),(46.091,.295,2.245,1.674,c.ash[4]),
            (47.262,-.427,2.86,1.743,c.oak[3]),(47.915,-.522,2.488,1.467,c.ash[4])]
    previous=None
    for u,v,r,h,ink in rings:
        ring=b.verts([(u,v+r*cos(tau*i/14),sin(tau*i/14)*h) for i in range(14)])
        if previous:
            b.connect(previous,ring,ink)
        else:
            b.face(ring[::-1],ink)
        previous=ring
    b.face(previous,ink)
    b.bore((47.371,-1.236,1.333),(47.371,-1.236,1.956),.651,c.gold[4],13,.589)
    b.bore((47.371,-1.236,1.897),(47.371,-1.236,2.036),.383,c.walnut[1],12)


def blade():
    # Forged socket, thin convex bit and a dark folded bevel.
    edge=[(-7.217,-9.414),(-6.846,-10.063),(-4.529,-11.254),(-1.142,-12.263),
          (3.852,-12.659),(7.946,-12.247),(10.096,-11.64)]
    cheek=[(6.136,-7.966),(4.383,-4.341),(3.902,-1.056),(3.054,4.117),
           (-3.194,4.117),(-3.639,-2.233)]
    inner=[(x*.925,y*.837) for x,y in edge]
    b.prism([(x,y,-1.363) for x,y in inner+cheek],Z*2.726,c.iron[3])
    for side in (-1,1):
        for p,q,r,s in zip(edge,edge[1:],inner,inner[1:]):
            face=[(*p,side*.079),(*q,side*.079),(*s,side*1.365),(*r,side*1.365)]
            b.panel(face[::side],c.iron[6])
            if side==1:
                b.panel([(*p,-.079),(*q,-.079),(*q,.079),(*p,.079)],c.iron[5])
    b.bend([(x,y,1.389) for x,y in inner],.143,c.gold[4],7)
    b.eased((-.111,1.233,0),(6.871,6.691,3.815),.726,c.iron[2])
    b.eased((-.111,1.233,1.929),(5.993,5.918,.224),.438,c.iron[4])
    for x in (-2.43,2.12):
        b.bore((x,3.32,2.031),(x,3.32,2.261),.318,c.gold[4],9)
    # Stamped four-point trail blaze.
    for i in range(4):
        a=tau*i/4
        u=ray(a)*2.464
        v=ray(a+pi/2)*.536
        p=Vector((-.146,.81,2.068))
        b.panel([p-v,p+u,p+v],c.gold[4 if i%2 else 5])
    b.hoop((-.146,.81,2.072),1.631,.135,c.gold[4],n=20,sides=6)
    for i in range(3):
        p=(-2.181+i*2.52,-7.139,1.365)
        b.bore(p,(p[0],p[1],1.524),.442,c.iron[1],9)


b.origin=Vector((-33.481,7.055,7.44))
b.rotation=Matrix.Rotation(-.369,3,'Z')
handle()
blade()
b.origin=Vector((0,0,0))
b.rotation=Matrix.Identity(3)


def boot(x,y,a,side,size):
    b.origin=Vector((x,y,5.209))
    b.rotation=Matrix.Rotation(a,3,"Z")@Matrix.Scale(size,3)
    # Split heel and lugged sole, a logger's print with a different arch
    # on the left and right. The break between them is left open.
    half=[(2.064,-1.289),(2.199,.139),(2.78,1.526),(2.871,3.497),
          (2.432,4.826),(1.377,5.526),(.39,5.748)]
    loop=[]
    for s in (1,-1):
        for u,v in half[::s]:
            arch=max(0,1-v*.278) if s==side else 0
            loop.append((u*s-.431*arch*s,v,0))
    b.prism(loop,Z*.367,c.walnut[1])
    b.eased((0,-3.921,.224),(4.317,3.726,.448),1.045,c.walnut[1])
    for i in range(3):
        b.eased((0,-2.734-i*1.083,.481),(3.591,.437,.173),.111,c.walnut[3])
    for i in range(4):
        width=1.647 if i in (0,3) else 2.248
        b.bend([(-width,.452+i*1.303,.416),(0,-.221+i*1.303,.416),
                (width,.452+i*1.303,.416)],.217,c.walnut[3],6)
    b.origin=Vector()
    b.rotation=Matrix.Identity(3)


boot(7.117,4.814,-1.181,1,1.064)
boot(21.762,-3.634,-1.438,-1,1.144)
boot(34.459,5.931,-1.003,1,1.142)
compass(b,37.714,-7.413,5.159,4.461)
for u,v in ((-17.5,9.803),(-4.231,10.315),(15.953,10.265),(-38.136,-9.637)):
    miniature(b,(u,v,5.182),3.226+cos(u)*1.134,0)
    miniature(b,(u+2.129,v-1.016,5.182),2.826+sin(u),1)
b.finish()
export(MODELS/"northstar_furnishings"/"talltimber.glb")
room_studio(scene,source,studio,c,"talltimber",[("Logger",0,0,0)],
            camera=(12,-68,103),focus=(0,0,6),lens=41,back=32,wall=48,depth=81,
            width=1536,height=756,samples=17)
