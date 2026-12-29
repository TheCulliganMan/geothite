"""Lake Superior • cedar launch, compass raft and signal raft. Walking plane at z = 0."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Duluth • floating docks")
c=HousePaint()

from northstar_art import ramp
from northstar_farmstead import Farm
from northstar_navigation import rotate
from northstar_yard import exhibit


farm=Farm(c)
steel=farm.tin
ice=farm.snow
cedar=ramp("Cedar battens","392328 53362c 77523c 97653f b78055 c99563 ddaf7c f3cc9d",.792)
tar=ramp("Pitch and rubber","0e1827 192634 273743 364651 495761 647681 7c9096 a9bac3",.635)
orange=ramp("Rescue orange","6c1b16 892a1c ad361d c74522 e65321 f47627 ff9a44 ffb969",.431)
reflections=ramp("Inner harbor","133842 145664 1f6978 297c89 4c8e96 77b9bc a0ddda",.26)


def drum(b,x,y,d):
    b.lathe((x,y-d*.5,-3.222),[(.183,1.774,tar[1]),(1.342,2.61,tar[2]),
            (2.151,2.685,tar[4]),(d-2.158,2.689,tar[3]),(d-1.341,2.61,tar[4]),
            (d-.183,1.774,tar[2])],12,Y)
    for s in (-1,1):
        for i in range(2):
            b.hoop((x,y+d*s*(.358-i*.207),-3.222),2.649,.263,steel[4],Y,n=12,sides=5)


def grain(b,p,width,seed):
    # Split pine knots and short arcs disappearing into the next board.
    for j in range(3):
        pos=Vector(p)+X*width*.285*cos(seed*1.623+j*2.816)+Y*(j-1)*.739
        taper=(.044+.046*cos(j*.724+seed))
        w=width*(.1033+.0721*sin(1.731*seed-j))
        b.panel([pos-X*w,pos-Y*taper+X*.732,pos+X*w+Y*.159,pos+Y*taper-X*.584],cedar[3+j*2])
    if seed%3==0:
        x,y,z=Vector(p)+X*width*.248*sin(seed*2.693)+Y*.312
        for j in range(2):
            b.panel([Vector((x+(1.119-j*.494)*cos(k*tau/8),y+(.441-j*.22)*sin(k*tau/8),z+j*.017))
                     for k in range(8)],cedar[3-j])


def shoe(b,x,y,a):
    # Cast swivel shackle folded down into a socket.
    rotate(b,a,(x,y,0))
    b.eased((0,0,-.138),(5.216,2.993,.474),.842,tar[1])
    b.eased((0,0,.151),(4.727,2.689,.314),.64,steel[4])
    b.eased((0,0,.32),(3.257,1.992,.119),.601,steel[1])
    b.bend([(-1.181,.418,.519),(-1.172,-.376,.572),(-.643,-.85,.623),
            (.628,-.85,.623),(1.183,-.456,.572),(1.183,.398,.519)],.261,farm.zinc[5],7)
    b.bore((-1.738,.482,.516),(1.742,.482,.516),.261,steel[5],7)
    for s in (-1,1):
        b.bore((s*1.874,-.211,.269),(s*1.874,-.211,.431),.251,c.gold[4],6)
    rotate(b)


def rail(b,snow,w,seed,a,p,access=False):
    rotate(b,a,p)
    rotate(snow,a,p)
    # All hardware is offset inward. No part of the deck reaches across
    # a Surf cell or interrupts the approach to the launch.
    b.eased((0,1.688,-1.71),(w-.164,3.148,3.196),.467,tar[2])
    b.eased((0,1.821,-.712),(w-.712,2.836,1.572),.373,cedar[3])
    b.eased((0,2.756,.059),(w-2.49,.49,.281),.197,cedar[6])
    for j in range(int(w/8)):
        x=(j-(int(w/8)-1)*.5)*8.
        ink=(farm.milk[5] if j%2 else orange[4]) if not access else farm.zinc[3]
        b.eased((x,1.169,.074),(7.863,1.624,.251),.197,ink,n=2)
        if access:
            for i in range(4):
                b.box(x+(i-1.5)*1.732,1.194,.231,.482,1.673,.174,tar[1])
        else:
            b.bore((x,2.371,.061),(x,2.371,.291),.281,steel[3],6)
        if j%3==seed%3:
            b.eased((x,1.376,-1.169),(4.538,2.537,2.589),.523,tar[2],n=2)
            for s in (-1,1):
                b.eased((x+s*1.461,.592,-1.351),(.619,1.124,2.944),.273,tar[4],n=2)
        if not access and j%3==0 and 8.4<abs(x)<w*.5-14.5:
            snow.eased((x,2.729,.236),(7.524,1.795,.623),.882,ice[6])
    rotate(snow)
    rotate(b)



def plank(b,snow,x,y,w,d,j,k):
    ink=cedar[(5,4,5,6,5,3,5,4,6,5,5,4)[k%12]]
    b.eased((x,y,-.459),(w-.143,d-.129,.918),.156,ink,n=1)
    grain(b,(x,y,.011),w,k+3)
    for s in (-1,1):
        for t in (-1,1):
            b.bore((x+s*(w*.5-1.043),y+t*.773,-.171),
                   (x+s*(w*.5-1.043),y+t*.773,.046),.161,steel[2],6)
    # Leave the joints dark and allow worn, irregular streaks of cedar
    # to show through the wind-combed center of each board.
    taper=.81+.621*sin(k*2.169)
    w0=w-taper
    worn=max(0.,cos(.81*j+1.921+x*.014))
    reach=w0*.412*worn
    s=1 if x>0 else -1 if x<0 else (1 if j<10 else -1)
    snow.eased((x+s*reach*.5,y,.115),(w0-reach,d-.28,.371),.618,ice[5+k%2],n=2)
    if reach>2.1:
        snow.eased((x-s*(w0*.5-reach*1.21),y+.747,.079),
                   (reach*1.771,1.582,.391),.542,ice[5+k%2],n=2)
    if j%5==0 and w0>13.:
        snow.eased((x+s*(w0*.5-3.731),y,.239),(6.612,d+.773,.361),.738,ice[6])


def corner(b,x,y,s,t):
    # Threaded plugs in the floating dock, surrounded by visible fasteners.
    b.lathe((x,y,-.19),[(0,2.387,tar[0]),(.328,2.317,tar[1]),(.553,2.033,farm.zinc[3]),
            (.564,1.582,steel[2]),(.591,1.194,tar[1]),(.799,.954,steel[4])],14)
    b.box(x,y,.638,1.469,.319,.141,steel[1],s*t*pi/4)
    for i in range(6):
        v=ray(i*tau/6)*1.692
        b.bore((x+v.x,y+v.y,.351),(x+v.x,y+v.y,.506),.175,c.gold[4],6)


def deck(b,snow,w,d,index):
    # Individual drums are lashed to two crossbeams. The upper cleats
    # remain below the planking and the original walking surface.
    for i in range(w//8):
        x=(i-(w//8-1)*.5)*8
        drum(b,x,0,d-2.31)
    for s in (-1,1):
        b.eased((0,d*.328*s,-1.933),(w-.451,2.613,1.853),.344,steel[2])
    b.eased((0,0,-1.126),(w-.738,d-.746,.961),.662,tar[1])
    n=d//4
    dy=(d-6.007)/n
    for j in range(n):
        y=(j-(n-1)*.5)*dy
        seed=2*index+7*j
        if w>32:
            cut=8.*((j+index)%3-1)
            for i,(left,right) in enumerate([(-w*.5+3.,cut),(cut,w*.5-3.)]):
                plank(b,snow,(left+right)*.5,y,right-left,dy,j,seed+i*3)
        else:
            plank(b,snow,0,y,w-6.,dy,j,seed)
    for s in (-1,1):
        rail(b,snow,w,index,0. if s<0 else pi,(0,s*d*.5,0),index==0 and s>0)
        rail(b,snow,d-6,index+1,pi*.5*s,(s*w*.5,0,0))
        for t in (-1,1):
            corner(b,(w*.5-3.423)*s,(d*.5-3.498)*t,s,t)
            shoe(b,(w*.5-2.147)*s,(d*.5-11.387)*t,s*pi*.5)
    # Twin hinges of the gangway are flush with the belting.
    if index==0:
        for s in (-1,1):
            x=s*8.861
            y=d*.5-1.741
            b.eased((x,y,-.019),(7.741,3.127,.672),.237,steel[2])
            for h in range(3):
                a=x+(h-1)*2.19
                b.bore((a-1.067,y,.116),(a+1.067,y,.116),.661,farm.zinc[3+h],9)
            for t in (-1,1):
                b.eased((s*13.482,t*18.536,.223),(3.921,4.946,.636),.397,steel[2],n=2)
                for i in range(3):
                    b.box(s*13.427,t*18.536+(i-1)*1.283,.621,3.242,.44,.181,orange[5])



def seal(b,compass):
    # A compass rose and the horizontal stripes of the channel buoy
    # also identify each raft from above.
    b.lathe((0,0,-.161),[(0,8.638,steel[0]),(.515,8.492,steel[2]),(.62,8.067,c.gold[4]),
            (.633,7.693,c.gold[5]),(.641,7.621,tar[1]),(.669,7.513,c.teal[1])],32)
    for k in range(16):
        a=k*pi/8
        b.bore(ray(a)*7.982+Z*.436,ray(a)*7.982+Z*.559,.174,steel[2],7)
    if compass:
        b.hoop((0,0,.503),4.513,.267,c.gold[4],Z,n=24,sides=5)
        for i in range(8):
            v=ray(i*pi/4)
            w=Z.cross(v)
            tip=v*(7.213 if i%2==0 else 4.897)+Z*.571
            start=Z*(.716-.031*(i%2))
            for s in (-1,1):
                leg=v*1.292+s*w*1.369+Z*.536
                ink=orange if i==2 else farm.milk if i%2 else c.gold
                b.panel([start,tip,leg][::s],ink[5 if s>0 else 2])
        b.lathe((0,0,.43),[(.17,1.311,steel[3]),(.366,1.236,c.gold[5]),(.493,.791,orange[4])],12)
    else:
        for i in range(32):
            a=i*tau/32
            q=ray(a)
            t=ray(a+tau/32)
            ink=orange if (i+2)%8<4 else farm.milk
            b.panel([q*4.757+Z*.556,q*6.983+Z*.556,t*6.983+Z*.556,t*4.757+Z*.556],ink[5])
        for j in range(3):
            b.bend([(i*.943,(j-1)*1.971+.517*sin(i*1.572),.566)
                    for i in range(-3,4)],.291,reflections[5+j%2],6)


for idx,(name,w,d) in enumerate([("Launch",32,80),("Sounding",64,64),("Rescue",64,64)]):
    b=Joinery(name,c)
    snow=Joinery(name+"Snow",c)
    deck(b,snow,w,d,idx)
    if idx:
        seal(b,idx==1)
    b.finish()
    snow.finish()

export(MODELS/"northstar_furnishings"/"pontoon.glb")
for obj in source.objects:
    obj.location.x= -70 if obj.name.startswith("Launch") else 61 if obj.name.startswith("Rescue") else -15
    obj.location.y= -9 if obj.name.startswith("Launch") else 6 if obj.name.startswith("Rescue") else 0
exhibit(scene,source,studio,c,"pontoon",camera=(74,-141,241),focus=(4,-1,-1),water=(-2.,reflections[3]),
        lens=46,width=1480,height=919,samples=15,snow_camera=(-51,-159,259))
