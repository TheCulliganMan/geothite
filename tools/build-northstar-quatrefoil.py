"""Duluth manor • pipe organ, leaded rose, carved doors and stone balcony."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, blade, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Duluth • organ loft")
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

from northstar_gothic import gable
from northstar_carving import oval, curl


def doors(b,cap):
    # Center on x=88. A low broad sill admits light between the leaves.
    x=88.
    for i in range(4):
        w=42.216-2.822*i
        y=11.987+1.719*i
        z=.431+.999*i
        d=22.897-3.296*i
        b.eased((x,y,z),(w,d,1.336),.467,trim[3+i%2],n=2)
        b.eased((x,y-d*.5+.288,z+.314),(w+.716,1.267,.693),.344,trim[5],n=2)
        for s in (-1,1):
            cap.eased((x+s*(w*.5-3.177),y-d*.5+1.527,z+.872),
                      (6.319,2.537,.814),.646,snow[6])
    for rad,y,ink in [(5.811,19.038,trim[1]),(5.316,17.379,trim[4]),(4.724,15.366,trim[5]),
                      (3.071,15.101,trim[2]),(2.28,14.441,trim[4]),
                      (1.338,14.263,stone[1]),(.452,14.133,c.walnut[1])]:
        # A broader and slightly shallower transom than the lancets above.
        outline=arch_points(x,4.098,21.36+rad*2,27.076+rad)
        b.relief(outline,22.917,22.917-y,ink)
    b.relief(arch_points(x,4.033,20.267,26.343),14.151,.379,c.plum[1])
    for s in (-1,1):
        cx=x+5.074*s
        b.front((cx,13.791,13.442),(9.783,.551,18.832),.414,c.plum[2],n=1)
        for j in (-1,1):
            b.front((cx+j*1.979,13.436,8.533),(3.637,.303,6.711),.517,c.walnut[1],n=2)
            b.front((cx+j*1.979,13.233,8.383),(2.819,.377,5.692),.311,c.plum[2],n=1)
        b.relief(arch_points(cx,14.279,7.432,9.333),13.658,.568,c.walnut[1])
        b.relief(arch_points(cx,14.696,6.329,8.523),13.203,.313,m.faint)
        b.box(cx,12.684,18.514,.658,.683,8.074,green[1])
        for h in (16.816,19.589):
            b.box(cx,12.681,h,6.314,.719,.511,green[1])
        b.box(cx,12.684,12.741,9.041,.726,.576,c.walnut[1])
        for z in (5.886,12.771,21.586):
            b.bore((x+s*8.876,13.581,z),(x+s*8.876,12.162,z),.449,c.gold[4],7)
        plate=(x+1.294*s,12.976,12.419)
        b.front(plate,(1.867,.932,3.936),.482,c.gold[2])
        b.knob((plate[0],12.269,12.987),.619,c.gold)
        b.bore((plate[0],12.631,11.347),(plate[0],12.366,11.347),.271,c.iron[1],6)
    b.box(x,13.613,16.911,.681,1.581,25.791,c.walnut[1])
    b.bore((x,14.038,26.342),(x,12.377,26.342),3.236,green[1],10)
    star(b,(x,12.144,26.342),2.722,c.gold)
    for s in (-1,1):
        for i in range(6):
            a=i*pi/12
            u=s*15.17*cos(a)
            z=22.033+12.68*sin(a)
            b.eased((x+u,14.584,z),(3.412,3.866,3.101),.294,trim[5-i%2],n=1,
                    turn=Matrix.Rotation(s*a,3,"Y"))
    b.front((x,13.917,34.343),(5.919,5.223,5.103),.767,trim[6],n=2)
    star(b,(x,11.114,34.152),2.334,c.gold)


def portico(b,cap):
    x=88.
    for s in (-1,1):
        cx=x+s*21.637
        for y in (11.339,25.237):
            b.lathe((cx,y,0),[(.137,5.383,trim[1]),(2.491,5.38,trim[4]),(5.237,4.931,trim[3]),
                    (6.392,5.117,trim[5]),(7.738,3.442,trim[3]),(9.416,3.319,trim[5]),
                    (29.027,3.027,trim[4]),(30.189,4.011,trim[3]),(32.117,4.221,trim[4]),
                    (33.378,5.467,trim[6]),(36.114,5.389,trim[3])],8,smooth=False)
            for i in range(6):
                v=Vector((cos(i*tau/6),sin(i*tau/6),0))
                b.bore(Vector((cx,y,8.821))+v*2.981,Vector((cx,y,29.821))+v*2.736,.587,trim[5],6)
        b.eased((cx,11.201,24.038),(2.156,7.826,8.574),.482,green[1])
        b.bend([(cx,7.776,26.68),(cx,5.319,28.039),(cx,3.811,28.012),(cx,3.074,27.146),
                (cx,3.041,26.115)],.434,green[4],6)
        b.lathe((cx,3.091,16.434),[(0,.217,c.gold[3]),(1.716,1.223,green[2]),
                (3.012,2.131,green[3]),(3.398,2.273,c.gold[4]),(7.476,2.721,m.mist),
                (7.987,2.887,green[2]),(9.691,.831,green[4]),(10.813,.318,c.gold[4])],8,smooth=False)
        for i in range(4):
            v=Vector((cos(i*pi*.5),sin(i*pi*.5),0))
            b.bore(Vector((cx,3.091,19.481))+v*2.137,Vector((cx,3.091,24.137))+v*2.716,.217,green[1],6)
        # The curved brackets sit above the player's head.
        curl(b,[(cx,11.388,26.816,1.849),(cx,10.734,30.531,1.117),
                (x+s*18.313,10.811,33.307,1.121),(x+s*12.711,10.916,35.816,1.281)],trim[5],8)
    for z,h,w,ink in [(35.861,1.536,50.187,trim[2]),(37.629,2.111,59.133,trim[4]),
                      (38.997,1.496,63.73,trim[5]),(40.341,1.383,64.193,green[3])]:
        b.eased((x,17.147,z),(w,28.243,h),.844,ink)
    for j in range(-7,8):
        cx=x+j*4.216
        for w,z,r in [(2.337,41.718,1.611),(5.621,44.791,.568),(1.096,47.571,.861)]:
            b.bore((cx,4.123,z-w*.5),(cx,4.123,z+w*.5),r,trim[5] if r>1. else green[2],7)
        b.bore((cx,4.123,48.327),(cx,4.123,50.036),.358,c.gold[3],7)
        oval(b,(cx,4.123,50.091),(.733,.733,.746),c.gold[4],n=7,rows=4)
    for z,r,ink in [(41.511,.679,green[2]),(48.191,.788,trim[4]),(49.044,.519,green[3])]:
        b.bend([(57.611,17.141,z),(57.611,4.123,z),(118.338,4.123,z),
                (118.338,17.141,z)],r,ink,6)
    for s in (-1,1):
        for i in range(4):
            y=4.124+3.711*i
            b.bore((x+s*30.374,y,40.917),(x+s*30.374,y,49.841),.389,green[2],7)
        cap.eased((x+s*13.644,9.084,41.362),(33.332,11.226,1.417),2.441,snow[6])
        cap.eased((x+s*20.496,4.124,49.812),(18.914,2.119,.987),.977,snow[6])



def rose(b):
    center=Vector((88.,13.117,94.334))
    b.lathe(center,[(0,13.411,trim[1]),(1.945,13.427,trim[3]),(2.628,12.834,trim[6]),
            (3.088,12.141,trim[4]),(3.176,11.584,trim[1]),(3.427,11.116,green[3]),
            (3.812,10.638,green[4]),(3.626,10.117,slate[0])],32,-Y,smooth=False)
    for j in range(4):
        a=j*pi/2
        v=Vector((cos(a),0,sin(a)))
        w=Vector((-v.z,0,v.x))
        p=center+v*5.619-Y*3.911
        # Four heart-shaped panes meet around a separate raised boss.
        path=[]
        for i in range(16):
            q=-pi*.739+pi*1.478*i/15.
            path.append(p+4.272*cos(q)*v+3.981*sin(q)*w)
        path.append(p-4.681*v)
        b.panel(path,m.faint)
        b.panel([p,p+v*1.617+w*1.206,p+v*3.811,p+v*1.617-w*1.206][::-1],
                m.mist)
        b.bend(path+[path[0]],.541,green[4],6)
        b.bend([p-4.671*v-Y*.233,p-Y*.481,p+4.414*v-Y*.248],.238,green[2],5)
        for s in (-1,1):
            b.bend([p+v*.391-Y*.317,p+v*1.416+w*s*1.431-Y*.131,
                    p+v*.981+w*s*2.914-Y*.32],.192,green[2],6)
        p=center+(v+w)*5.584-Y*3.927
        b.hoop(p,1.512,.396,green[4],-Y,n=12,sides=6)
        b.bore(p+Y*.476,p-Y*.147,1.342,m.violet,10)
    b.bore(center-Y*3.537,center-Y*4.497,2.649,green[3],12)
    star(b,center-Y*4.661,2.447,c.gold)
    b.bore(center-Y*4.741,center-Y*5.367,.617,c.cream,8)


def organ(b,cap):
    for z,h,w,y,d,ink in [(2.329,4.815,73.539,29.776,25.318,trim[2]),
            (5.954,3.117,71.148,29.773,25.276,trim[4]),
            (22.473,32.091,68.656,32.377,24.936,stone[2]),
            (42.248,7.782,71.796,28.117,27.978,trim[3]),
            (59.611,34.932,69.042,32.641,35.817,stone[2]),
            (76.351,3.438,71.472,29.414,33.117,trim[4]),
            (78.461,1.451,73.183,28.876,34.413,trim[5])]:
        b.eased((88.,y,z),(w,d,h),.937,ink)
    rotate(b,0,(88,15.248,43.017))
    stonework(b,m,68.931,31.954,5,12.234)
    rotate(b,0,(88,14.784,0))
    for j in (-1,0,1):
        x=16.277*j
        h=27.718 if j==0 else 22.473
        lancet(b,m,x,46.716,9.381,h,2 if j==0 else 0)
    # Stopped brass pipes show between the lancets at the same spacing
    # as the organ in the hall. Black mouths sit under the polished lip.
    for side in (-1,1):
        for i in range(4):
            x=side*(22.636+i*2.249)
            h=25.617-i*2.939
            z=46.282
            b.lathe((x,-1.681,z),[(0,.527,green[2]),(3.567,.961,c.gold[3]),
                    (h-.704,.982,c.gold[3+i%2]),(h+.091,1.078,c.gold[5]),
                    (h+.191,.823,green[1])],9)
            b.box(x,-2.632,z+5.452,1.376,.317,1.636,green[1])
            b.box(x,-2.831,z+6.416,1.611,.349,.311,c.gold[5])
        for y in (50.314,57.774):
            b.box(26.1*side,-1.621,y,9.683,1.259,.968,green[3])
    rotate(b)
    for s in (-1,1):
        cx=88.+s*28.668
        rotate(b,0,(cx,19.987,6.478))
        stonework(b,m,12.534,29.617,4)
        rotate(b,0,(cx,19.982,0))
        lancet(b,m,0,11.423,6.761,20.477,0,simple=True)
        for i in range(3):
            b.eased((s*3.566,-3.841,12.581+9.788*i),(3.113,7.18,9.624),.473,trim[3+i%2],n=1)
        rotate(b)
        b.eased((88.+s*33.744,15.191,58.368),(3.527,5.799,37.188),.389,trim[4],n=2)
        leaves(b,m,(88.+s*32.709,12.351,78.141),17 if s>0 else 11,3+s)
        leaves(b,m,(88.+s*30.591,10.784,72.151),8,7-s)
    gable(b,cap,m,88.,13.531,70.471,67.167,79.361,40.239,9)
    for j in (-1,1):
        x=88.+j*33.41
        y=8.124 if j<0 else 13.137
        if j<0:
            b.eased((x,12.391,76.096),(7.369,12.318,2.846),.63,trim[4])
            b.bore((x,15.621,66.721),(x,8.433,75.631),1.312,green[3],7)
        b.lathe((x,y,75.477),[(0,3.882,trim[3]),(3.357,4.151,trim[4]),
                (5.832,3.181,trim[5]),(6.671,4.037,green[3]),(7.333,5.682,trim[6])],8)
    b.lathe((88.,10.079,120.721),[(0,2.183,green[2]),(2.973,2.477,green[4]),
            (4.781,1.724,c.gold[4]),(6.181,2.096,c.gold[5]),(7.336,1.073,green[3]),
            (12.079,.117,green[4])],8)
    rose(b)


def garden(b,cap):
    # Low plinth at the garden wall for the third Owletch.
    p=(200.614,8.166)
    b.lathe((*p,-.239),[(0,7.161,trim[1]),(1.487,7.181,trim[3]),(2.113,5.493,trim[5]),
                  (7.172,5.228,trim[4]),(7.966,6.134,trim[3]),(8.994,6.372,trim[6])],8,smooth=False)
    for j,x in enumerate([8.931,46.614,122.773,157.241,182.003,215.633]):
        y=[13.841,11.315,9.436,9.776,11.697,17.104][j]
        b.eased((x,y,1.729),(13.966,8.462,3.871),2.266,trim[3])
        b.eased((x,y,3.851),(14.916,8.937,1.244),2.451,trim[5])
        b.eased((x,y,4.473),(13.347,7.156,.523),1.983,stone[1])
        for i in range(4):
            p=Vector((x+(i-1.5)*2.711,y+1.362*sin(i),4.411))
            for t in range(5):
                a=t*tau/5
                v=Vector((cos(a),sin(a),0))
                blade(b,p,v*(2.186+.526*cos(a+j))+Z*(2.477+1.118*sin(i+j)),
                      Z.cross(v)*1.197,Z*1.559,[m.ivy[1],m.ivy[3],m.ivy[5]],True)
            if i%2==j%2:
                q=p+Vector((.971*cos(i),-.391,3.571+.664*i))
                b.bore(p,q,.149,m.ivy[2],6)
                for k in range(5):
                    v=Vector((1.181*cos(tau*k/5),.871*sin(tau*k/5),.631))
                    bead(b,q,v,.638,[c.plum[5],c.plum[6]],6)
        cap.eased((x,y,5.726),(14.619,8.627,2.883),2.198,snow[6])
        for k in range(3):
            oval(cap,(x+(k-1)*3.611,y,7.368),(3.191,2.679,1.582+sin(k+j)),snow[6],n=8,rows=4)


b=Joinery("Organ",c)
cap=Joinery("OrganSnow",c)
organ(b,cap)
doors(b,cap)
portico(b,cap)
garden(b,cap)
b.finish()
cap.finish()
export(MODELS/"northstar_furnishings"/"quatrefoil.glb")
exhibit(scene,source,studio,c,"quatrefoil",camera=(115,-207,109),focus=(89,19,62),width=1053,height=1356,
        lens=53,samples=15,references={"gables":[("Gallery",0,0,0)],"turret":[("Spires",0,0,0)],
                                     "finials":[("OwletchFinial",54.59,8.124,82.81)]})
