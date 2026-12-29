"""Duluth manor • octagonal brownstone towers and a broken bell-cast spire."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Duluth • the spires")
c=HousePaint()

from northstar_farmstead import brace, star
from northstar_gothic import Stone, arch_points, lancet, leaves, stonework
from northstar_navigation import rotate
from northstar_yard import exhibit


m=Stone(c)
stone=m.mauve
trim=m.trim
green=m.green
slate=m.slate
snow=m.snow

from math import tan
from northstar_navigation import rings


def cut_roof(b,cap,cx,cy,eaves,broken):
    origin=Vector((cx,cy,eaves))
    course=[(23.84,0.),(22.77,2.451),(18.964,6.418),(16.69,10.166),(14.213,14.532),
            (12.413,19.164),(10.875,23.834),(9.187,28.393),(7.617,32.81),(6.382,37.45),
            (5.054,41.703),(3.468,46.181),(1.671,50.371)]
    def point(i,j,extra=0.,rise=0.):
        r,h=course[j]
        v=ray((i-.5)*pi/4-pi/2)
        return origin+v*((r+extra)/cos(pi/8))+Z*(h+rise)
    top=8 if broken else len(course)-1
    for i in range(8):
        for j in range(top):
            # A broken front quarter reveals rafters and copper lining.
            broken_edge=broken and i in (0,1,7) and j>=6+(i%2)
            color=slate[(3,2,3,4,3,2,4,3)[(i+3*j)%8]]
            if broken_edge:
                if i%2:
                    b.panel([point(i,j),point(i+1,j),point(i+(i==7),j+1,-.267,-1.13)],slate[1])
                continue
            a,q=point(i,j,.441),point(i+1,j,.441)
            r,p=point(i,j+1),point(i+1,j+1)
            b.panel([a,q,p,r],color)
            b.panel([point(i,j,-.166,-.414),point(i+1,j,-.166,-.414),q,a],slate[1])
            count=1 if j>6 else 2 if j>2 else 3
            for t in range(count):
                u=(t+.32+.171*(j%2))/count
                v=ray(i*pi/4-pi/2)
                b.panel([a.lerp(q,u-.006)+v*.043,a.lerp(q,u+.009)+v*.043,
                         r.lerp(p,u+.009)+v*.043,r.lerp(p,u-.006)+v*.043],slate[2])
            # Wind pushes connected strips up the leeward slope, leaving
            # the lifted shingles and the open cavity in the east roof clear.
            first=(1,3,2,1,0,1,2,0)[i]
            if j<first or broken and j>=top-1:continue
            low,high=point(i,j,.953,.274),point(i+1,j,.953,.274)
            cap.panel([low,high,point(i+1,j+1,.953,.274),point(i,j+1,.953,.274)],
                      snow[(6,5,6,7,6,6,7,6)[i]])
            if j==first:
                cap.panel([point(i,j,-.163),point(i+1,j,-.163),high,low],snow[4])
        path=[point(i,j,.394,.267) for j in range(top+1)]
        b.bend(path,.499,green[4 if i%3 else 3],6)
        if i<2 or i>5:
            b.bend([point(i,0,.511,.108),point(i,0,.851,1.12),point(i,0,1.181,2.514),
                    point(i,0,1.691,2.614)],.562,green[4])
    if broken:
        b.lathe(origin,[(24.,8.62,slate[0]),(28.383,8.631,slate[0])],8,smooth=False)
        for i in range(8):
            a=point(i,top-1,-.756,-.299)
            q=point(i,top,-.316,2.021+sin(i*1.96)*3.254)
            p=q+Vector((2.631*sin(i),.731,1.753))
            b.bend([a-Z*3.731,q,p],.676,c.walnut[2],5)
            if 2<=i<=5:
                b.panel([point(i,top),point(i+1,top),q+Z*1.716],slate[3])
        # The snapped finial leans across the missing ridge.
        b.bore(origin+Z*26.231,origin+Vector((8.744,-3.271,38.116)),1.527,green[2],9,.854)
        bead(b,origin+Vector((7.919,-3.19,37.013)),Vector((3.387,-.174,4.413)),2.036,
             [c.gold[3],c.gold[5]],8)
        b.bore(origin+Vector((11.799,-3.414,41.401)),origin+Vector((12.817,-3.614,44.261)),
               .733,green[4],7,.129)
    else:
        b.lathe(origin+Z*49.488,[(0,2.383,green[1]),(1.506,2.528,green[4]),
                (2.491,1.141,c.gold[5]),(3.418,1.598,green[2]),(4.699,2.173,c.gold[4]),
                (5.689,1.827,c.gold[5]),(6.447,.831,green[4]),(12.431,.126,green[3])],10)
    for part in (b,cap):
        rotate(part,0,origin)
    rings(b,[(-4.082,20.789,trim[3]),(-3.19,21.513,trim[5]),(-1.484,23.314,trim[3]),
             (-.931,23.411,green[2]),(.091,24.388,green[4]),(.747,23.511,green[3])])
    rings(cap,[(.018,24.137,snow[4]),(.519,24.245,snow[5]),(1.403,24.079,snow[6]),
               (1.591,23.261,snow[7])])
    rotate(b)
    rotate(cap)


def tower(b,cap,x,y,h,broken):
    r=19.628
    width=2*r*tan(pi/8)
    rotate(b,0,(x,y,0))
    rings(b,[(-.143,21.849,trim[1]),(2.953,21.555,trim[2]),(4.517,21.49,trim[4]),
             (6.314,19.761,trim[5]),(h-2.49,19.147,stone[2])])
    rings(b,[(33.219,20.134,trim[2]),(34.894,21.116,trim[3]),(36.111,21.14,trim[5]),
             (37.239,19.783,trim[3])])
    rotate(b)
    for j in range(8):
        angle=j*pi/4
        v=ray(angle-pi/2)
        base=Vector((x,y,0))+v*r
        rotate(b,angle,base+Z*5.718)
        rotate(cap,angle,base)
        stonework(b,m,width+.269,h-9.313,2*j+int(broken),8.001)
        rotate(b,angle,base)
        # Tall mouldings cover the seams of adjacent facets.
        u=width*.5
        for hi,lo,jut in [(8.481,3.184,2.793),(33.716,8.32,1.239),(37.832,33.461,2.612),
                          (h-7.523,37.74,1.114),(h-3.289,h-7.61,2.399)]:
            b.eased((u,-.536,(hi+lo)*.5),(jut+1.789,jut+1.133,hi-lo),
                    .487,trim[5 if jut>2. else 3],n=1)
        if j in (0,1,7,2 if broken else 6):
            for k,(z,height) in enumerate([(11.734,17.834),(41.317,h-50.144)]):
                glow=2 if j==7 and not broken and k else 1 if (j+2*k+int(broken))%4==1 else 0
                lancet(b,m,0,z,7.911,height,glow,simple=False)
                cap.eased((-.38,-2.412,z-.058),(8.136,3.051,.959),.862,snow[6])
            if (j+int(broken))%3==0:
                leaves(b,m,(-6.184,-2.011,h-4.836),12,j)
                leaves(b,m,(6.691,-2.361,34.891),8,j+4)
        for i in range(3):
            xx=(i-1)*4.174
            b.eased((xx,-.81,h-5.449),(2.287,3.218,3.573),.326,trim[4],n=1)
    rotate(b)
    rotate(cap)
    cut_roof(b,cap,x,y,h,broken)


b=Joinery("Spires",c)
cap=Joinery("SpiresSnow",c)
tower(b,cap,30.698,36.581,79.818,False)
tower(b,cap,193.386,38.334,69.367,True)
b.finish()
cap.finish()
export(MODELS/"northstar_furnishings"/"turret.glb")
exhibit(scene,source,studio,c,"turret",camera=(327,-132,133),focus=(193,35,55),
        width=971,height=1105,lens=49,samples=13)
