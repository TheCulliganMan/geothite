"""Sonar, Leech Lake sample desk and pressure controls from a common instrument shop."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Northstar | Water laboratory")
c=HousePaint()


def plinth(b,w,h):
    b.eased((0,0,1.21),(w-2.9,28.96,2.42),1.76,c.iron[1])
    b.eased((0,0,2.556),(w-1.86,30,.98),1.74,c.teal[4])
    b.eased((0,0,(h+2.8)*.5),(w-2.31,29.56,h-2.8),1.36,c.teal[2])
    b.eased((0,0,h-.46),(w-1.66,30,.87),1.68,c.gold[3])
    for k in (-1,1):
        b.eased((k*(w*.5-2.16),-13.18,(h+3)*.5),(1.93,3,h-2.87),.85,c.teal[5])


def knob(b,x,y,r,h,ink):
    b.lathe((x,y,0),[(0,r,c.iron[0]),(.42,r,c.iron[3]),(.63,r*.846,c.iron[5]),
                      (h-.19,r*.81,ink[3]),(h,r*.706,ink[5])],16)
    b.box(x,y+r*.34,h,.19,r*.61,.13,c.ivory[6])


def fins(b,x,y,z,width,n):
    for j in range(n):
        b.front((x,y,z+j*.91),(width,.226,.65),.23,c.iron[1],n=2)
        b.front((x,y-.16,z+.279+j*.91),(width+.25,.479,.28),.12,c.teal[4],n=2)


def lettering(b,rows,x,y,z,ink,px):
    for k,letter in enumerate(rows):
        for j,line in enumerate(letter):
            for i in range(3):
                if line&(4>>i):
                    b.box(x+px*(i+k*4),y-j*px,z,px*.98,px*.98,.08,ink)


def panel(b):
    b.origin=Vector((0,0,13.22))
    b.rotation=Matrix.Rotation(.313,3,'X')


b=Joinery("Sonar",c)
plinth(b,64,7.86)
for x in (-21,-7,7,21):
    fins(b,x,-14.78,4.14,9.8,3)
# Solid wedge with a rolled ivory ceramic face.
for x,s in [(-31.126,-1),(31.126,1)]:
    for j in range(4):
        b.bore((x-.977*s,4+j*2.4,9.88),(x+.41*s,4+j*2.4,9.88),.644,c.iron[0],8)
low=b.verts([(x,y,7.3) for x,y in [(-31,-14.65),(31,-14.65),(31,14.65),(-31,14.65)]])
top=b.verts([(x,y,12.85+y*.323) for x,y in [(-31,-14.65),(31,-14.65),(31,14.65),(-31,14.65)]])
b.connect(low,top,c.teal[2])
b.face(top,c.teal[3])
b.face(low[::-1],c.teal[2])
panel(b)
b.eased((0,0,0),(63.41,32.211,1.69),2.21,c.ivory[4])
b.eased((0,2.33,1.336),(60.65,24.963,1.305),1.985,c.iron[3])
b.eased((0,2.33,2.02),(59.12,23.783,.53),1.544,c.iron[0])
b.eased((-6.4,2.33,2.32),(44.586,22.61,.22),1.24,c.juniper[0])
for i in range(7):
    b.box(-6.38,10.12-2.98*i,2.449,42.306,.106,.04,c.juniper[2])
for i in range(11):
    b.box(-26.83+i*4.106,1.269,2.463,.11,18.596,.041,c.juniper[2])
lettering(b,[(7,4,7,1,7),(7,5,5,5,7),(5,7,7,7,5),(2,5,7,5,5),(6,5,6,5,5)],-27.31,12.776,2.59,c.cool,.476)
for i in range(6):
    x=17.16
    y=10.79-3.35*i
    b.eased((22.26,y,2.37),(9.45,1.67,.18),.47,c.teal[1])
    for k in range([4,6,5,7,3,2][i]):
        b.box(x+1.31+k*1.206,y,2.531,.877,1.11,.18,c.cool if i<4 else c.lit)
for x in (-25,-19.3,-13.6,-7.9,-2.2,3.5):
    b.eased((x,-12.858,1.03),(5.37,3.96,.46),.625,c.iron[2])
    b.eased((x,-12.775,1.504),(4.59,3.179,.792),.52,c.plum[4] if x==-25 else c.teal[4])
    b.box(x,-12.362,1.928,2.24,.39,.081,c.cream)
b.origin+=b.rotation@Z*.77
for x,r,k in [(10.6,2.004,c.teal),(17.54,1.59,c.teal),(25,2.059,c.gold)]:
    knob(b,x,-12.49,r,2,k)
b.finish()

b=Joinery("Sounding",c)
panel(b)
for pts,r,ink in [
    ([(-27,-2),(-21,2),(-15,-3),(-8,4.5),(-2,2.5),(4,9),(9,1),(15,-3)],.303,c.cool),
    ([(-27,-5),(-19,-4),(-12,-6),(-4,-3),(3,-5),(10,-2),(15,-6)],.165,c.lit)]:
    b.bend([(x,y,2.73) for x,y in pts],r,ink,7)
    for x,y in pts[1:-1]:
        b.lathe((x,y,2.63),[(0,.39,c.teal[3]),(.27,.42,ink),(.405,.27,ink)],9)
b.finish()


def dial(b,x,y,z,r,t):
    b.lathe((x,y,z),[(0,r,c.iron[2]),(.46,r,c.iron[1]),(.582,r*.89,c.gold[3]),
                    (.641,r*.816,c.ivory[6])],24,-Y)
    b.hoop((x,y-.65,z),r*.85,.179,c.gold[5],-Y,22,6)
    for i in range(11):
        a=pi*(.1+i*.08)
        v=Vector((cos(a),0,sin(a)))
        p=Vector((x,y-.691,z))
        b.bore(p+v*(.683*r),p+v*(.779*r),.071,c.iron[2] if i>2 else c.plum[4],5)
    b.bore(p,p+Vector((cos(t),0,sin(t)))*r*.71,.109,c.plum[4],7)
    b.bore(p,p-Y*.18,.281,c.iron[1],12)


b=Joinery("Control",c)
plinth(b,32,22.73)
b.eased((0,0,23.38),(31.725,31.066,1.57),1.862,c.ivory[5])
for s in (-1,1):
    x=s*7.13
    b.front((x,-14.695,12.67),(13.37,.468,18.24),.82,c.teal[1])
    b.front((x,-14.934,12.738),(12.696,.34,17.47),.743,c.teal[3])
    dial(b,x,-15.069,16.224,4.202,1.52+.63*s)
    fins(b,x,-15.07,5.52,8.83,4)
    for i in range(4):
        x0=x-3.12+2.05*i
        b.bore((x0,-15.12,10.17),(x0,-15.55,10.17),.645,c.iron[2],12)
        b.bore((x0,-15.48,10.17),(x0,-15.785,10.17),.46,c.cool if i<3 else c.lit,12)
    b.lathe((x,2.31,24),[(0,5.9,c.iron[3]),(.55,5.9,c.teal[2]),(1.381,5.281,c.teal[4]),
                          (1.63,4.955,c.iron[1])],22)
    for i in range(4):
        b.hoop((x,2.31,25.641),1.083+i*1.122,.151,c.iron[5],n=19,sides=5)
    b.bore((x,2.31,25.59),(x,2.31,25.92),1.25,c.gold[4],14)
    for i in range(3):
        v=ray(tau*i/6)*4.83
        p=Vector((x,2.31,25.861))
        b.bore(p-v,p+v,.185,c.iron[4],7)
    for k in range(2):
        x0=x-1.31+k*2.62
        b.bend([(x0,5,24.29),(x0,8,24.983),(x0,11,24.98),(x0,12,23.81)],.55,
               c.teal[4] if k else c.plum[3])
    b.bend([(x-4.23,-9.91,24.02),(x-4,-9.91,25.56),(x-3,-9.91,26.07),
           (x+3,-9.91,26.07),(x+4,-9.91,25.56),(x+4.23,-9.91,24.02)],.471,c.iron[4],9)
b.finish()

b=Joinery("Samples",c)
plinth(b,32,10.4)
b.eased((0,0,11.21),(31.854,31.77,1.713),1.52,c.ash[4])
b.eased((0,0,12.053),(30.09,29.914,.277),1.216,c.oak[5])
for k in range(2):
    b.drawer(0,-14.82,4.637+3.6*k,25.782,3.35,c.ash,2)
# A small order terminal, receipt slot and a sealed sample carrier.
b.eased((-6.171,7.63,12.79),(14.991,12.53,1.528),.92,c.teal[2])
b.front((-6.171,11.21,16.21),(14.51,4.92,7.9),1.28,c.ivory[4])
b.front((-6.171,8.778,16.61),(12.83,.655,5.6),.975,c.iron[3])
b.front((-6.171,8.459,16.61),(11.88,.37,4.72),.84,c.juniper[0])
for j in range(3):
    b.box(-10.8+2.07+j*.481,8.247,17.91-1.29*j,4.158+.962*j,.086,.43,c.cool)
    b.box(-2.59,8.24,17.91-1.29*j,1.611,.109,.43,c.lit if j==2 else c.cool)
for j in range(3):
    for i in range(6):
        b.eased((-11.836+i*2.213,6.98-j*2.07,13.71),(1.89,1.726,.526),.23,
                c.ivory[5] if i!=5 else (c.plum[4] if j else c.teal[5]),n=2)
b.eased((8.441,7.68,12.836),(11.403,11.876,1.346),.863,c.iron[2])
for j in range(2):
    for i in range(2):
        jars(b,5.98+i*4.91,5.12+5.02*j,13.318,4.72+j,2.28,[c.teal,c.juniper,c.plum,c.sky][i+2*j])
b.folio((5.89,-6.936,12.18),12.9,11.814,.85,c.teal,-.068)
for i in range(5):
    b.box(5.28-.144*i,-3.75-1.627*i,13.091,8.1-i%2, .43,.088,c.ash[3],-.068)
b.bore((9.67,-11.38,13.273),(12.189,-3.034,13.273),.286,c.red[3],8)
b.bore((9.67,-11.38,13.273),(9.487,-12.274,13.273),.318,c.oak[6],8,.08)
b.lathe((-7.76,-6.991,12.119),[(0,4.42,c.teal[2]),(.348,4.491,c.teal[3]),
       (.669,4.285,c.teal[4]),(.817,3.741,c.teal[5])],18)
for i in range(5):
    p=Vector((-7.76,-6.991,13.11))+ray(tau*i/5)*2.226
    bead(b,p-Vector((.51,.62,.12)),Vector((1.27,1.12,.83)),.971,[c.ash[2],c.ash[4]],7)
b.finish()

export(MODELS/"northstar_furnishings"/"limnology.glb")
room_studio(scene,source,studio,c,"limnology",
            [("Sonar",-15,0,0),("Sounding",-15,0,0),("Control",34,0,0)],
            camera=(17,-126,86),focus=(1,-3,11),lens=47,depth=74,back=19)
