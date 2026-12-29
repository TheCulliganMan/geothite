"""Bemidji's logging exhibit. A loaded timber sled with forged runners, log dogs and tension chains."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Carrying the winter cut")
c=HousePaint()

from northstar_art import ramp
from northstar_farmstead import Farm
from northstar_navigation import rotate
from northstar_yard import exhibit


f=Farm(c)
wood=c.oak
paint=f.red
tire=f.tin
snow=f.snow
bark=ramp("Jackpine bark","271c20 402725 553029 6d422f 82553c 976648 b98762 d6a76e",.886)
pine=ramp("Cut pine","7d4829 96512d ac6735 c78742 d59959 e6b56d f2cb86 f8da9c",.914)
radius=5.34
pitch=10.641
step=9.163
base=15.576


def ski(b,ice,x):
    rotate(b,0,(x,0,0))
    rotate(ice,0,(x,0,0))
    profile=[(-33.655,10.331),(-32.818,7.258),(-31.616,4.876),(-29.942,3.186),
             (-27.687,2.11),(-24.971,1.516),(-21.081,1.173),(-14.,1.1),
             (18.117,1.1),(24.682,1.147),(27.719,1.421),(29.327,1.972)]
    # Sections are normal to the curve of each steam-bent runner. The shoe
    # and timber share the same tangents, including at the turned nose.
    prev=None
    for j,(y,z) in enumerate(profile):
        q=Vector((0,y,z))
        y0,z0=profile[max(0,j-1)]
        y1,z1=profile[min(len(profile)-1,j+1)]
        normal=Vector((0,z0-z1,y1-y0)).normalized()
        section=b.verts(q+X*dx+normal*dz for dx,dz in
                 [(-1.852,-1.058),(-2.022,-.816),(-2.022,-.316),(-1.774,-.292),(-1.762,2.916),
                  (-1.386,3.206),(1.393,3.206),(1.764,2.916),(1.764,-.292),
                  (2.022,-.316),(2.022,-.816),(1.852,-1.058)])
        if prev:
            b.connect(prev,section,[tire[1],tire[3],tire[4],wood[3],wood[4],wood[5],
                                    wood[4],wood[3],tire[4],tire[3],tire[1],tire[0]])
        else:b.face(section[::-1],wood[2])
        prev=section
    b.face(prev,wood[2])
    for i,y in enumerate([-17.13,-7.44,5.737,17.61]):
        b.eased((0,y,4.966),(4.574,3.899,3.036),.276,c.walnut[3],n=1)
        b.eased((0,y,4.05),(4.913,4.424,.738),.31,tire[3],n=1)
        for s in (-1,1):
            b.bore((0,y+s*.949,3.04),(0,y+s*.949,6.569),.296,tire[2],7)
    for k in (1,3,6,9):
        y,z=profile[k]
        depth=y+(.793 if k<=3 else 0)
        b.bore((-2.115,depth,z+.737),(2.115,depth,z+.737),.352,tire[1],8)
    b.bore((-2.033,-31.637,9.592),(2.033,-31.637,9.592),.931,tire[2],10)
    ice.bore((-1.697,-31.926,10.951),(1.697,-31.926,10.951),.891,snow[5],10)
    rotate(b)
    rotate(ice)


def sledge(b,ice):
    for x in (-20.749,20.749):ski(b,ice,x)
    b.bore((-21.173,-31.923,9.593),(21.173,-31.923,9.593),.734,tire[2],10)
    for i in (-1,0,1):
        x=i*16.283
        b.hoop((x,-32.788,9.038),1.576,.372,tire[4],X,12,6)
    # The cross braces rest on the sleepers, below the bottom course.
    for i,y in enumerate((-17.13,-7.44,5.737,17.61)):
        b.eased((0,y,7.818),(57.581,4.587,3.437),.427,paint[3+i%2],n=2)
        for s in (-1,1):
            b.eased((s*26.416,y,7.8),(1.423,4.941,3.819),.253,tire[2],n=1)
            b.bore((s*26.41,y-2.372,7.788),(s*26.41,y-2.723,7.788),.509,c.gold[2],7)
            b.box(s*27.01,y,7.817,3.895,3.461,2.667,wood[3])
            if i in (0,3):
                b.eased((s*27.543,y,15.669),(1.792,2.27,16.184),.277,paint[2],n=1)
                for z in (11.113,21.551):
                    b.eased((s*27.54,y,z),(2.232,2.752,1.064),.216,tire[2],n=1)
                ice.eased((s*27.542,y,23.906),(2.294,2.766,.978),.487,snow[6],n=2)
    for i in range(12):
        b.eased(((i-5.5)*4.327,.287,9.868),(4.269,43.416,.894),.217,wood[2+(i%3)],n=1)


def endgrain(b,start,direction,n,index):
    # The darker heartwood is offset from the cut's center and the
    # thickness of the pale sapwood changes with the bark.
    shift=X*(.382*cos(index*.614))+Z*(.287*sin(index*3.861))
    last=None
    for k,(r,ink) in enumerate([(4.894,bark[2]),(4.554,pine[6]),(4.129,pine[5]),(3.867,pine[3]),
                          (3.625,pine[5]),(2.694,pine[4]),(2.479,pine[2]),(2.192,pine[4]),
                          (1.379,pine[3]),(1.197,pine[2]),(.898,pine[4]),(.347,pine[2])]):
        def point(i):
            a=tau*i/n
            v=X*cos(a)+Z*sin(a)
            d=r*(1+.027*sin(3*a+index)+.016*cos(5*a-index))
            return start+v*d+direction*(.036+.016*k)+shift*(1-r/6.)
        loop=b.verts(point(i) for i in range(n))
        if last:
            if direction.y<0:b.connect(last,loop,ink)
            else:b.connect(loop,last,ink)
        last=loop
    b.face(last if direction.y<0 else last[::-1],pine[1])
    for i in range(1+(index%2)):
        a=index*1.743+3.741*i
        v=X*cos(a)+Z*sin(a)
        t=-X*sin(a)+Z*cos(a)
        p=start+direction*.241
        loop=[p+v*4.821,p+v*3.151+t*.538,p+v*(1.458+.82*i),p+v*3.199+t*.229]
        b.panel(loop if (loop[1]-loop[0]).cross(loop[2]-loop[0]).dot(direction)>0 else loop[::-1],bark[2])


def log(b,ice,x,z,index,top):
    length=49.245+3.183*sin(index*1.784)
    start=Vector((x,25.123+1.757*cos(3.126*index),z))
    n=18
    def at(i,t):
        a=tau*i/n
        r=radius+.164*sin(5*a+index)+.074*cos(3*a+index*1.813+t)
        return start-Y*(t*length)+(X*cos(a)+Z*sin(a))*r
    last=None
    colors=[bark[2+((i*31+index*29)%13)//4] for i in range(n)]
    for t in (0.,.071,.526,.941,1.):
        loop=b.verts(at(i,t) for i in range(n))
        if last:b.connect(last,loop,colors)
        else:b.face(loop[::-1],bark[1])
        last=loop
    b.face(last,bark[2])
    endgrain(b,start,Y,n,index)
    endgrain(b,start-Y*length,-Y,n,index+10)
    for j in range(19):
        u=j*1.732+index
        t=.127+.667*(.5+.5*cos(j*5.255+index*.576))
        i=j*11%18
        if 8<i<18 and not index%3:continue
        ink=bark[4+j%3] if j%3 else bark[1]
        a=at(i,t)
        v=(a-start+Y*t*length).normalized()
        tangent=v.cross(Y)
        p=a+v*.058
        b.panel([p+Y*3.692,p+tangent*.281+Y*1.437,p-Y*(5.31+.41*sin(u)),
                 p-tangent*.117-Y*1.196],ink)
    for j in range(2):
        a=index*1.436+3.131*j
        v=X*cos(a)+Z*sin(a)
        p=start-Y*(length*(.298+j*.484))+v*5.189
        b.bore(p-v*.377,p+v*.261,.987,bark[1],8,.749)
        b.bore(p+v*.18,p+v*.359,.717,bark[3],8,.573)
        b.bore(p+v*.29,p+v*.418,.475,bark[5],8,.293)
    if top:
        last=None
        for j in range(20):
            t=.006+.996*j/19.
            o=start-Y*t*length
            width=1.063+.198*sin(4.21*j+index)+.086*cos(j*.684)
            def flake(k):
                a=pi/2+width*(k-5)/5
                r=5.144+.94*sin(k*pi/10)+.184*sin(1.176*j+k*.653)
                return o+(X*cos(a)+Z*sin(a))*r
            row=ice.verts(flake(k) for k in range(11))
            if last:
                for k in range(10):
                    ice.face([last[k],last[k+1],row[k+1],row[k]],snow[4+min(2,k,9-k)])
            else:ice.face(row[::-1],snow[4])
            last=row
        ice.face(last,snow[5])


def tie_down(b,y):
    # Tension chain runs tangent to the outside logs, then across the top.
    # The link orientation alternates around that tangent.
    points=[(-27.397,7.954),(-27.391,15.583),(-26.574,18.487),
            (-15.656,37.392),(-13.457,39.013),(-10.595,39.534),(10.595,39.534),
            (13.457,39.013),(15.656,37.392),(26.574,18.487),(27.391,15.583),(27.397,7.954)]
    nodes=[Vector((x,y,z)) for x,z in points]
    lengths=[0.]
    for a,q in zip(nodes,nodes[1:]):
        lengths.append(lengths[-1]+(q-a).length)
    def at(k):
        dist=max(0,min(1,k))*lengths[-1]
        for i,h in enumerate(lengths[1:]):
            if dist<=h:
                return nodes[i].lerp(nodes[i+1],(dist-lengths[i])/(h-lengths[i]))
        return nodes[-1]
    count=47
    for j in range(count):
        t=(j+.5)/count
        center=at(t)
        v=(at(t+.007)-at(t-.007)).normalized()
        side=Y if j%2 else Y.cross(v)
        last=None
        loops=[]
        for k in range(10):
            a=k*tau/10
            p=center+v*(1.294*cos(a))+side*.736*sin(a)
            radial=(v*cos(a)+side*(1.776*sin(a))).normalized()
            loops.append(b.verts(p+radial*(.192*cos(i*tau/5))+
                         v.cross(side)*(.192*sin(i*tau/5)) for i in range(5)))
        for a,d in zip(loops,loops[1:]+loops[:1]):
            b.connect(d,a,tire[3] if j%2 else tire[1])
    for s in (-1,1):
        x=s*27.461
        b.eased((x,y,7.941),(2.013,4.823,2.173),.267,tire[2],n=2)
        b.hoop((x,y,9.126),1.055,.316,tire[4],X,14,6)
        for q in (-1,1):
            b.bore((x,y+q*1.463,7.919),(x+s*1.379,y+q*1.463,7.919),.438,c.gold[3],6)


def load():
    b=Joinery("Sled",c)
    ice=Joinery("SledSnow",c)
    sledge(b,ice)
    index=0
    for row in range(3):
        for i in range(5-row):
            log(b,ice,(i-2+row*.5)*pitch,base+row*step,index,row==2)
            index+=1
    tie_down(b,-11.646)
    tie_down(b,11.649)
    b.finish()
    ice.finish()


load()
export(MODELS/"northstar_furnishings"/"logsled.glb")
exhibit(scene,source,studio,c,"logsled",camera=(81,-140,76),focus=(0,-2.317,17.7),
        lens=52,width=1200,height=930,samples=16,plinth=(66,75))
