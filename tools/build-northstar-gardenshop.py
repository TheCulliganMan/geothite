"""Minneapolis • Garden Co-op."""
from pathlib import Path
import sys
from math import cos, pi, sin
from mathutils import Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_arcades import gallery, lantern, lantern_stoop
from northstar_art import MODELS, begin, export
from northstar_districts import nameboard
from northstar_housewares import HousePaint, Y
from northstar_market import Market
from northstar_navigation import panes
from northstar_flower_mail import hanging_bowl, petals, sprig
from northstar_yard import exhibit


scene,source,studio=begin("Minneapolis • Garden Co-op")
c=HousePaint()
m=Market(c)
b,s=m.body,m.s


m.rect=(3.69,15.872,92.31,59.711)
m.enamel=m.sage
m.eave=31.349
m.house(m.lime,m.grey,m.sage,seed=618,cornice=False)
gallery(m,22.836,30.658,5.192,17.113,n=5,bow=1.114)
lantern_stoop(m,56.,15.236,m.sage,c.oak)
m.bay(81.487,16.369,m.sage,n=3,z=6.462,h=16.207,y=13.87,bow=3.341)
for y,z,w,d,ink in ((9.336,23.61,89.579,12.298,m.sage[1]),
                     (9.222,24.578,89.629,13.217,c.gold[4]),
                     (9.466,25.493,90.394,13.468,m.sage[3])):
    b.eased((48.,y,z),(w,d,1.127),.712,ink)
b.eased((48.,33.632,30.186),(91.937,56.993,2.292),.697,m.sage[2])
for j in range(16):
    x=6.243+j*5.566
    b.front((x,11.6,27.642),(5.652,10.527,4.791),.492,c.ash[2])
    b.front((x,6.284,27.821),(5.263,.62,3.85),.335,m.hot if j%4 else m.cold)
    b.box(x,5.978,27.779,.492,.577,4.188,m.sage[1])
for x in (3.883,40.984,71.016,92.117):
    b.lathe((x,6.131,0.),[(0.,1.597,m.sage[1]),(3.757,1.762,m.sage[3]),(4.313,2.171,m.sage[4]),
                    (5.271,1.983,c.gold[3]),(5.443,1.028,m.sage[3]),(20.716,.926,m.sage[4]),
                    (22.318,1.632,c.gold[4]),(24.219,1.659,m.sage[4])],10)
    for h in (8.,17.,21.616):
        b.hoop((x,6.132,h),1.118,.141,c.gold[4],n=12,sides=6)
m.planter(81.632,5.087,16.342,c.ash,level=3.447)
b.bore((81.621,7.573,24.673),(81.621,7.573,21.566),.374,m.sage[3],8)
hanging_bowl(m,81.621,7.545,13.794,c.iris)
# Two airy side houses flank the high cast-iron winter garden.
for x,span in ((17.614,29.681),(86.429,12.175)):
    lantern(m,x,7.211,31.467,span,52.778,span*.343,bays=8)
    for j in range(3):
        v=9.188+24.217*j
        b.lathe((x,v,32.548+span*.343),[(0.,1.133,m.sage[1]),(.881,1.123,m.sage[3]),
            (1.224,.712,c.gold[3]),(2.149,.851,c.gold[4]),(3.881,.139,c.gold[5])],10)
# A barrel of faceted panes. Join the ribs along a shared arc, raised off
# the face of the glass, and leave the brass lantern accessible in winter.
def section(u,y,d=0.):
    a=pi*u
    return Vector((56.-(24.352+d)*cos(a),y,31.394+(23.185+d)*sin(a)))
for i in range(16):
    u=i/16.
    v=(i+1)/16.
    for j in range(8):
        front=6.762+j*6.837
        back=front+6.901
        pts=[section(u,front),section(v,front),section(v,back),section(u,back)]
        offset=section((u+v)/2.,0.,1.)-section((u+v)/2.,0.)
        b.prism([p-offset*.947 for p in pts],offset*.967,m.pane[3+(j+i//4)%2])
        if 1<=i<=14:
            s.prism([p+offset*.065 for p in pts],offset*.817,m.snow[6])
        if i%2==0:b.bore(section(u,front,.119),section(u,back,.119),.513,m.sage[2],8)
    for j in range(9):
        y=6.752+6.837*j
        b.bore(section(u,y,.173),section(v,y,.173),.706,m.sage[3+j%2],10)
for y in (6.527,61.216):
    a,bottom=section(0.,y),section(1.,y)
    b.relief([(q.x,q.z-.198) for q in (section(i/16.,y) for i in range(17))],y+.621,1.313,m.pane[2])
    for j in range(17):
        b.bore((56.,y,31.261),section(j/16.,y),.442,m.sage[3],8)
    for i in range(16):
        b.bore(section(i/16.,y,.315),section((i+1)/16.,y,.315),.938,m.sage[4],10)
        b.bore(section(i/16.,y-.832,.303),section((i+1)/16.,y-.832,.303),.347,c.gold[4],7)
    b.eased(((a.x+bottom.x)*.5,y,31.112),(50.289,2.571,2.028),.477,m.sage[4])
b.bore((56.,6.357,55.498),(56.,61.371,55.498),1.168,m.sage[3],10)
for j in range(9):
    y=6.721+6.848*j
    b.lathe((56.,y,56.024),[(0.,.947,m.sage[3]),(1.081,.973,m.sage[5]),
             (1.784,.491,c.gold[4]),(2.447,.833,c.gold[4]),(3.814,.113,c.gold[5])],10)
for k in range(2):
    x=41.817+28.366*k
    sprig(b,m,Vector((x,5.944,36.733)),2*k-1,5.681)
    petals(b,m,Vector((x,4.764,39.515)),4.719,c.iris,phase=.52,count=6)
for j in range(3):
    p=Vector((56.,5.556,43.634))
    b.bore(p-Y*(.55*j),p-Y*(.55*j+.717),10.15-.645*j,
           (m.sage[1],c.gold[4],m.sage[2])[j],24)
petals(b,m,p-Y*1.734,8.187,c.ivory,phase=.143,count=10)
for k in range(2):
    u=29.474+53.056*k
    b.bore((u,3.768,32.464),(u,8.811,33.738),.49,m.sage[1],8)
nameboard(b,m,"GARDEN CO-OP",56.,2.621,31.216,.996,m.sage[1],m.milk[6])
m.finish()
export(MODELS/"northstar_furnishings"/"gardenshop.glb")
exhibit(scene,source,studio,c,"gardenshop",camera=(116.,-147.,90.),focus=(48.,26.,28.7),
        lens=52,snow_camera=(-44.,-147.,88.),width=1096,height=841,samples=14,
        summer_only=("Garden",),references={"provisions":[("storeFlowers",16.882,8.523,5.431,-.073,.882)],
                    "merchants":[("mplsMist",29.226,8.664,5.431,.141,.886)]})
