"""Brainerd civic water tower. Arched piers, a copper spire and a curved enameled tank band."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Brainerd • waterworks")
c=HousePaint()

from northstar_art import blade, ramp
from northstar_farmstead import Farm, casting, star, yard_grass
from northstar_marine import dial, light, wheel
from northstar_navigation import rotate
from northstar_yard import exhibit


farm=Farm(c)
stone=ramp("Kasota limestone","3b3038 544248 745958 93726a b28e7c d7af8b eac89f f8e1bd",.933)
copper=ramp("Aged sheet copper","102e33 134142 175554 216b66 30847b 4ea295 72c1ac 96dbc9",.38,.517)
snow=farm.snow
steel=farm.tin
gold=c.gold
angle=pi/8
radius=22.539
half=radius*sin(angle)
apothem=radius*cos(angle)


def footings(b,ice):
    b.eased((0,0,.472),(61.138,89.771,1.413),6.761,stone[2])
    b.eased((0,0,1.831),(59.841,88.221,1.631),6.156,stone[4])
    ice.eased((0,0,2.718),(60.438,88.814,.891),6.319,snow[6])
    for i in range(7):
        for s in (-1,1):
            b.eased(((i-3)*7.289,s*38.554,2.648),(7.212,9.176,.354),.318,stone[5+i%2],n=2)
    for j in range(8):
        a=j*pi/4+angle
        p=ray(a)*radius
        rotate(b,a+pi/2,p)
        rotate(ice,a+pi/2,p)
        for z,w,d,h,ink in [(3.316,11.84,11.619,1.728,stone[2]),
                (4.611,10.526,10.931,1.437,stone[3]),(5.999,9.197,9.719,1.393,stone[5]),
                (7.216,8.089,8.748,1.334,stone[2])]:
            b.eased((0,0,z),(w,d,h),.573,ink,n=2)
        for k in range(6):
            z=9.766+3.957*k
            b.eased((0,0,z),(7.373-.106*k,7.947-.142*k,3.942),.428,stone[4+k%2],n=2)
            for s in (-1,1):
                b.eased((s*(2.958-.051*k),-3.711+.062*k,z),
                        (.861,.866,3.881),.171,stone[5+k%2],n=1)
        b.eased((0,0,32.141),(7.786,8.136,1.153),.366,stone[2],n=2)
        b.eased((0,0,33.178),(8.772,9.112,1.016),.314,stone[6],n=2)
        b.eased((0,0,38.313),(7.913,8.861,9.71),.568,stone[4],n=2)
        b.eased((0,0,42.79),(9.443,9.941,1.228),.577,stone[2],n=2)
        ice.eased((0,-3.931,33.954),(8.521,1.958,.981),.474,snow[5])
        ice.eased((0,-4.826,5.537),(10.719,1.437,.662),.437,snow[4])
        if j in (0,3,4,7):
            b.box(0,-4.629,29.413,1.081,1.813,6.494,steel[1])
            b.bend([(0,-5.28,31.851),(0,-7.133,32.79),(0,-8.188,32.491),(0,-8.188,31.723)],
                   .339,steel[3])
            b.lathe((0,-8.173,24.884),[(.22,.596,gold[3]),(.781,1.746,steel[1]),
                    (1.137,1.723,gold[2]),(4.914,1.983,c.cream),(5.201,2.423,steel[2]),
                    (5.848,2.468,copper[4]),(6.981,.939,copper[3]),(7.342,.578,gold[4])],8,smooth=False)
            for s in (-1,1):
                for side in (-1,1):
                    b.bore((s*1.049,-8.173+side*1.048,26.004),(s*1.391,-8.173+side*1.388,29.942),
                           .156,steel[2],5)
    rotate(b)
    rotate(ice)


def arches(b):
    for j in range(8):
        a=j*pi/4
        rotate(b,a+pi/2,ray(a)*apothem)
        # Each key bears on two raised shoulder blocks. Continue the
        # voussoirs through to the inside face of the octagon.
        r=half-3.157
        h=32.948
        curve=[(cos(k*pi/14)*r,h+sin(k*pi/14)*r) for k in range(15)]
        b.relief([(-r-.86,43.527),(r+.86,43.527),(r+.86,h)]+curve+[(-r-.86,h)],
                 3.831,7.62,stone[3])
        for k in range(11):
            a0=pi*(k+.022)/11
            a1=pi*(k+.978)/11
            keystone=k==5
            radius0=r-(.417 if keystone else 0)
            radius1=r+(2.993 if keystone else 1.823)
            path=[(cos(u)*v,h+sin(u)*v) for u,v in ((a0,radius0),(a0,radius1),(a1,radius1),(a1,radius0))]
            b.relief(path,4.021,8.76 if keystone else 8.227,stone[6 if keystone else 4+k%2])
    rotate(b)


def plumbing(b):
    # Service pipe and curb stop, visible through the open piers.
    b.lathe((0,0,2.641),[(0,7.812,stone[1]),(1.717,7.448,stone[3]),(2.398,5.418,steel[3]),
            (8.19,5.414,steel[2]),(9.367,6.12,copper[2]),(11.331,6.193,copper[4]),
            (12.649,4.868,steel[3]),(31.144,4.88,steel[2]),(32.658,6.712,steel[3]),
            (35.433,7.172,steel[3]),(38.62,16.441,copper[2]),(41.406,18.736,copper[3])],24)
    b.bore((0,0,13.11),(0,-8.623,13.11),2.114,copper[3],12)
    wheel(b,(0,-8.371,13.111),4.143,10,spokes=6,ink=c.red)
    dial(b,(0,-5.299,24.811),3.571,.701,c.gold)
    for z in (6.113,19.335,31.322):
        b.hoop((0,0,z),5.183,.462,copper[4],n=18,sides=6)
    for s in (-1,1):
        b.bend([(s*5.193,4.377,2.654),(s*5.193,4.377,20.993),
                (s*4.686,4.377,22.175),(s*2.847,3.472,22.81)],.933,copper[3])
    # Inspection ladder on the north piers.
    for s in (-1,1):
        x=s*2.264
        b.bore((x,25.121,3.439),(x,25.121,40.163),.339,steel[2],7)
    for j in range(13):
        z=4.913+2.788*j
        b.bore((-2.362,25.147,z),(2.362,25.147,z),.221,steel[4],6)
        if j%4==0:
            for s in (-1,1):
                b.bore((2.237*s,25.117,z),(8.613*s,22.413,z),.297,steel[2],6)



def tank(b,ice):
    b.lathe((0,0,0),[(41.461,25.892,stone[1]),(42.172,26.771,stone[2]),
            (43.282,27.537,stone[5]),(44.275,27.572,stone[6]),(44.841,26.846,stone[4]),
            (45.319,26.319,copper[1]),(46.216,26.417,copper[3]),(46.569,25.943,stone[3]),
            (62.571,26.031,stone[2]),(63.221,26.879,copper[1]),(63.756,26.984,copper[5]),
            (69.477,26.984,copper[2]),(70.134,27.219,gold[3]),(70.631,27.417,copper[1])],
            32,smooth=False)
    ice.lathe((0,0,44.261),[(0,27.384,snow[3]),(.569,27.819,snow[4]),
              (.938,27.506,snow[6]),(1.226,26.124,snow[6])],32,smooth=False)
    # Four lifts of cut stone, interlocked on the flat faces of the drum.
    n=24
    for j in range(n):
        a=j*tau/n-pi/2
        rotate(b,a+pi/2,ray(a)*26.018)
        for k in range(4):
            z=48.54+4*k
            b.eased((0,-.038,z),(6.866,.926,3.941),.137,stone[(4,5,5,6)[(k*5+j*3+j//5)%4]],n=1)
        if j%3==0:
            for s in (-1,1):
                b.eased((s*2.911,-.536,54.51),(.721,.577,15.932),.106,stone[5],n=1)
            if j%6:
                b.eased((0,-.578,54.51),(5.482,.673,15.916),.176,stone[4],n=1)
                b.eased((0,-.914,54.51),(4.187,.647,11.747),.176,stone[3],n=1)
                b.eased((0,-1.29,54.51),(2.967,.419,10.461),.176,stone[5],n=1)
                for z in (48.117,60.913):
                    b.bore((0,-.771,z),(0,-1.4,z),.681,copper[3],8)
        if j%6==0:
            b.lathe((0,1.53,54.56),[(0,7.992,steel[1]),(2.31,8.172,stone[1]),
                    (2.631,8.018,copper[3]),(3.084,7.862,gold[3]),(3.231,7.467,gold[5]),
                    (3.28,7.092,copper[1]),(3.293,6.871,copper[2])],32,-Y)
            star(b,(0,-1.851,54.56),6.697,gold)
            light(b,(0,-3.19,54.56),s=.923,ink=c.cream)
            for k in range(4):
                angle=k*pi/2+pi/4
                b.bore((3.831*cos(angle),-1.57,54.56+3.831*sin(angle)),
                       (3.831*cos(angle),-2.088,54.56+3.831*sin(angle)),.484,gold[4],7)
    rotate(b)
    for side in range(4):
        offset=side*pi/2
        def sign(x,y):
            angle=offset+x/27.043
            return Vector((27.043*sin(angle),-27.043*cos(angle),66.594+y))
        casting(b,"BRAINERD",sign,gold[6],r=.354,spacing=4.214)
        a=offset+pi/4
        rotate(b,a,(27.01*sin(a),-27.01*cos(a),66.519))
        star(b,(0,-.067,0),2.396,gold)
        rotate(b)


def crown(b,ice):
    b.lathe((0,0,0),[(70.332,28.234,copper[0]),(71.481,28.427,copper[2]),
            (72.231,29.475,copper[5]),(72.839,29.353,copper[4]),(73.719,26.221,copper[3]),
            (84.262,3.423,copper[3]),(85.334,1.688,copper[4])],32,smooth=False)
    ice.lathe((0,0,0),[(72.669,29.497,snow[3]),(73.317,29.642,snow[5]),
              (73.793,28.684,snow[6]),(73.879,26.164,snow[7])],32,smooth=False)
    for j in range(32):
        a=j*tau/32
        v,w=ray(a),ray(a+tau/32)
        lower,high=v*26.209+Z*73.907,v*3.119+Z*84.738
        b.panel([lower,w*26.209+Z*73.907,w*3.119+Z*84.738,high],copper[(4,3,2,3,4)[j%5]])
        b.bend([v*29.318+Z*72.791,lower,high],.286,copper[5 if j%3 else 2],5)
        # A scalloped melt line lets the copper seams show below the snow.
        def edge(i):
            return ray(tau*i/32)*(22.241+1.593*sin(1.58*i)+.692*cos(2.181*i))
        lo,hi=edge(j),edge((j+1)%32)
        row=[lo+Z*(86.331-lo.length*.467),hi+Z*(86.331-hi.length*.467)]
        cut=[pt+Z*.971 for pt in row]
        top=[v*2.192+Z*86.621,w*2.192+Z*86.621]
        ice.panel([row[0]-Z*.583,row[1]-Z*.583,cut[1],cut[0]],snow[4])
        ice.panel([cut[0],cut[1],top[1],top[0]],snow[(6,6,7,6,5,6,7,7)[j//4]])
    b.lathe((0,0,84.318),[(0,4.137,copper[1]),(.957,4.048,gold[3]),(1.937,3.532,copper[3]),
            (2.578,2.091,gold[3]),(3.064,1.782,gold[5]),(3.493,1.712,steel[2]),
            (5.813,1.627,c.cream),(6.227,2.284,gold[3]),(7.441,.824,gold[5]),
            (9.916,.172,gold[4])],14)
    for j in range(4):
        v=ray(pi*j/2)*1.667
        b.bore(v+Z*87.664,v+Z*90.361,.162,steel[2],5)



def border(b,bloom,ice):
    for s in (-1,1):
        x=s*16.931
        b.eased((x,-36.091,3.692),(22.441,9.411,2.418),2.99,stone[2])
        b.eased((x,-36.091,4.704),(23.337,9.846,.961),3.177,stone[5])
        b.eased((x,-36.091,5.107),(21.413,7.659,.481),2.728,c.walnut[2])
        ice.eased((x,-36.091,5.791),(23.061,9.661,2.33),3.066,snow[6])
        for j in range(8):
            p=Vector((x+(j-3.5)*2.461,-36.083+1.736*sin(j*2.16+s),5.292))
            yard_grass(bloom,p,farm,j+2*s,1.491)
            if j%3!=1:
                pt=p+Z*(3.513+1.61*cos(j))+.71*X*s
                bloom.bore(p,pt,.114,c.leaf[3],5)
                for k in range(6):
                    v=ray(tau*k/6)
                    bead(bloom,pt,v*1.234+Z*.581,.391,[c.gold[4],farm.wheat[6]],6)
                bead(bloom,pt-Z*.217,Z*.948,.487,[c.walnut[3],farm.wheat[1]],7)
            if j%2:
                bead(ice,p,Z*(2.239+.712*sin(j+s)),2.256,[snow[4],snow[6]],8)
        for j in range(5):
            yard_grass(bloom,(s*(26.613+.743*cos(j)),(j-2)*6.784,2.571),farm,j+s,1.219)


body=Joinery("WaterTower",c)
ice=Joinery("WaterTowerSnow",c)
bloom=Joinery("Border",c)
footings(body,ice)
arches(body)
plumbing(body)
tank(body,ice)
crown(body,ice)
border(body,bloom,ice)
for part in (body,ice,bloom):
    part.finish()

export(MODELS/"northstar_furnishings"/"waterworks.glb")
exhibit(scene,source,studio,c,"waterworks",camera=(81,-206,106),snow_camera=(-93,-208,141),
        focus=(0,0,41),lens=56,width=1120,height=1250,samples=16,summer_only=("Border",))
