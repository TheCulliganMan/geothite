"""Conservatory troughs and the west-facing ticket bank at Union Depot."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Glacier Line • waiting garden")
c=HousePaint()


from northstar_rail import compass, enamel, studio_view


enamel(c)
t=c.tin
a=c.gold
i=c.iron


from northstar_art import blade


def lily(b,point,axis,ink,s):
    up=axis.normalized()
    x=up.orthogonal().normalized()
    y=up.cross(x)
    for j in range(6):
        q=j*pi/3
        petal=x*cos(q)+y*sin(q)
        blade(b,point,(petal*.972+up*.449)*s,up.cross(petal)*s*.467,
              -up*s*.123,[ink[2],ink[4+j%2],ink[6]],True)
    bead(b,point,up*.657*s,.434*s,[c.sun[3],c.sun[5]],6)


def iris(b,p,yaw,scale,ink):
    base=Vector(p)
    for j in range(17):
        a=yaw+2.4*j
        v=ray(a)
        height=(.723+j*.21)*scale
        reach=(4.409-j*.173)*scale
        tip=Z*height+v*reach
        colors=c.leaf if j%3 else c.juniper
        blade(b,base,tip,Z.cross(v)*scale*(.932 if j<7 else .632),
              Z*scale*(.963+.446*cos(a)),[colors[1],colors[3+j%2],colors[5]],j<9)
    for j in range(3):
        d=ray(yaw+j*2.094)
        top=base+Z*(5.776-j*.482)*scale+d*(1.432+.453*j)*scale
        stalk(b,[base,base+Z*2.708*scale+d*.372*scale,top],[.193,.158,.114],c.leaf[3])
        lily(b,top,Z+d*.813,ink if j!=2 else c.pan,(1.32-.183*j)*scale)


def groundcover(b,p,phase):
    base=Vector(p)
    for j in range(9):
        v=ray(j*2.4+phase)
        blade(b,base,v*(2.974-.196*j)+Z*(.2+.274*j),Z.cross(v)*(.784-.043*j),
              Z*(1.032+.582*sin(j+phase)),[c.leaf[1],c.leaf[2+j%3],c.leaf[5-j%2]],True)


def bed(name,n):
    b=Joinery(name,c)
    size=n*8-1.062
    for h,w,d,tall,r,col in [
            (.598,12.872,size-.873,1.151,.93,t[1]),
            (1.281,13.247,size-.582,.442,.732,a[3]),
            (3.429,13.929,size-.261,4.117,.871,c.pan[2]),
            (5.442,14.897,size,.815,.883,t[3]),
            (6.076,15.293,size+.368,.671,.942,a[4]),
            (6.639,14.919,size+.125,.538,.882,c.pan[4]),
            (6.789,13.061,size-1.587,.477,.778,c.walnut[1])]:
        b.eased((0,0,h),(w,d,tall),r,col)
    for s in (-1,1):
        b.front((0,s*(size/2-.167),3.5),(11.812,.592,3.363),.401,c.pan[3])
        for j in range(n):
            y=(j-(n-1)*.5)*7.118
            b.eased((s*6.989,y,3.487),(.466,5.81,3.213),.216,c.pan[3])
            b.box(s*7.286,y,3.543,.263,4.923,2.626,c.pan[4])
            b.bore((s*7.282,y,3.613),(s*7.611,y,3.613),.476,a[4],8,.331)
    for j in range(n):
        y=(j-(n-1)*.5)*6.979
        s=(-1)**j
        for k in range(3):
            groundcover(b,(s*(3.911 if k<2 else -4.892),y+2.669*(k-1),6.984),j+k*.729)
        groundcover(b,(-s*2.7,y-1.353,7.012),j-.742)
        iris(b,(s*1.217,y+.272,6.862),j*1.071+.702,1.172+.197*sin(j*3.57),
             c.iris if j%3!=1 else c.sky)
        if j%2==0:
            iris(b,(-s*3.867,y-.921,6.91),.612*j,.754,c.pan)
    b.finish()


def laurel(plaque):
    b=Joinery("Laurel" if plaque else "BayTree",c)
    # The pot and the adjacent low ashlar pier occupy two separate
    # blocked floor squares of the same source drawing.
    b.eased((0,0,.557),(14.423,29.753,1.112),1.472,t[2])
    for y in (-7.518,7.518):
        b.eased((0,y,1.949),(13.813,14.657,1.977),.921,c.pan[2])
        b.eased((0,y,5.477),(12.997,14.081,5.864),.612,c.pan[3])
        b.eased((0,y,8.182),(13.737,14.73,.682),.729,c.pan[1])
        b.eased((0,y,8.762),(14.73,15.017,.838),.799,c.pan[5])
    b.lathe((0,7.531,9.067),[(0,5.413,t[1]),(1.773,6.284,t[3]),
              (2.033,6.663,a[4]),(2.418,6.348,a[5]),(2.639,5.981,c.walnut[1])],n=14)
    p=Vector((0,7.526,11.212))
    for j in range(7):
        groundcover(b,p+3.271*ray(j*tau/7)+Z*.488,j*1.104)
    b.bore(p,p+Z*6.163,.743,c.walnut[3],8,.467)
    for j in range(9):
        v=ray(j*2.4)
        root=p+Z*(2.334+.516*j)
        q=root+v*(4.073-.429*j)+Z*3.621
        b.bore(root,q,.289,c.oak[2],6,.129)
        for k in range(8):
            f=ray(k*2.4+j)
            blade(b,q,f*2.638+Z*(-.708+k*.436),Z.cross(f)*.978,Z*.677,
                  [c.juniper[1],c.leaf[3+j%2],c.leaf[4+k%3]],True)
    b.eased((0,-7.041,9.241),(11.374,10.156,.432),.829,t[2])
    b.eased((0,-7.041,9.597),(10.473,9.214,.476),.673,a[4])
    if plaque:
        compass(b,(0,-7,9.832),3.977,c.pan,axis=-Z)
    else:
        b.eased((0,-7.041,9.849),(9.362,8.491,.329),1.007,c.walnut[1])
        for j in range(4):
            groundcover(b,Vector((0,-7,9.983))+ray(j*pi/2+.721)*2.793,2.32*j)
        iris(b,(0,-6.908,9.663),.732,1.146,c.claret)
    b.finish()


def wicket():
    b=Joinery("Fares",c)
    b.rotation=Matrix.Rotation(-pi/2,3,"Z")
    for z,w,d,h,m in [(.528,63.546,14.652,1.036,t[1]),(1.561,63.259,14.179,1.426,t[3]),
                      (2.584,63.431,14.282,.728,a[4]),(11.86,63.082,13.962,18.338,t[2]),
                      (20.828,63.617,14.235,.731,a[4]),(21.594,63.819,14.833,.979,t[3])]:
        b.eased((0,.291,z),(w,d,h),.857,m)
    for j in range(4):
        x=(j-1.5)*15.653
        b.front((x,-6.733,11.923),(14.393,.532,16.866),1.808,c.pan[3])
        b.front((x,-6.933,11.924),(13.434,.571,15.919),1.542,c.pan[5])
        b.front((x,-7.253,14.993),(11.827,.383,8.145),1.113,c.pane[2])
        b.front((x,-7.491,14.997),(10.789,.274,7.367),.838,c.pane[3+j%2])
        for k in range(4):
            b.box(x-.683+(k%2)*.507,-7.668,12.79+k*1.469,
                  7.267-.672*(k%3),.209,.597,c.glaze if k==3 else c.sky[6])
        b.front((x,-7.208,8.731),(11.531,.753,2.422),.591,t[2])
        b.front((x,-7.62,8.731),(9.14,.437,1.183),.289,i[0])
        b.box(x-1.229,-7.826,8.536,4.276,.327,.323,c.pan[6])
        for k in range(3):
            b.bore((x-3.52+k*3.472,-7.202,5.738),(x-3.52+k*3.472,-7.79,5.738),
                   .864,[t[4],a[4],c.claret[4]][k],11,.791)
        b.eased((x,0,22.173),(11.429,10.648,.713),1.334,t[1])
        compass(b,(x,0,22.602),4.216,a,axis=-Z)
    b.finish()


for n in range(2,5):
    bed("Iris"+str(n),n)
laurel(True)
laurel(False)
wicket()
export(MODELS/"northstar_rail"/"concourse.glb")
studio_view(scene,source,studio,c,"concourse",
            [("Fares",4,18,0,pi/2),("Iris2",-12,-9,0),("Iris3",6,-11,0),
             ("Iris4",24,-13,0),("Laurel",-32,-8,0),("BayTree",46,-6,0)],
            (66,-146,99),(5,1,10),lens=62,width=1440,height=884,ground=False)
