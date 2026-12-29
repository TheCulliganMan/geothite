"""A Lake Compass quilt with a diving Loobit sewn into the center."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Winona • the blue square")
c=HousePaint()

from northstar_art import ramp

b=Joinery("LakeCompass",c)
cloth=ramp("Dyed linen","232036 46263e 9f2c3d d14749 0f546f 167f95 54c0c5 ead194 fff0c8",.94)
size=19.36
half=size*.5
step=(size-1.54)/5.
corner=step*2.5
n=6
def sheet(x,z,depth=0.):
    f=max(0.,min(1.,-z/size))
    y=(.213*sin(1.119*x+.22*z)+.136*cos(.791*x-.182*z))*(.377+.623*f)
    hem=f*f*(.151*sin(x*.68)+.093*sin(.97*x-.16*z))
    return Vector((x+.189*f*f,y-depth,z+hem))


def point(i,j,u,v,layer=.0):
    relief=.082*sin(pi*u)*sin(pi*v)
    x=(i-2.5+u)*step
    z=(2.5-j-v)*step-half
    return sheet(x,z,layer+relief)


def hue(i,j,x,y):
    # Four short points formed by pairs of half-square triangles. The long
    # points meet along folded seams which run the full length of the star.
    dx=i-2
    dy=j-2
    if dx==0 and dy==0:return cloth[5]
    a,b=abs(dx),abs(dy)
    u=x if dx>0 else 1.-x
    v=y if dy>0 else 1.-y
    if a==b==1:
        return cloth[2+(v<u)]
    if a==b==2:return cloth[7]
    if a==2 or b==2:return cloth[8]
    if dx==0:return cloth[4+(x>.5)]
    return cloth[4+(y>.5)]


for i in range(5):
    for j in range(5):
        q=[[b.verts([point(i,j,u/n,v/n)])[0] for v in range(n+1)] for u in range(n+1)]
        for u in range(n):
            for v in range(n):
                a,e,f,g=q[u][v],q[u+1][v],q[u+1][v+1],q[u][v+1]
                # Across a diagonal, color the two actual sewn pieces independently.
                if (i-2)*(j-2)>=0:
                    b.face([a,f,e],hue(i,j,(u+.667)/n,(v+.333)/n))
                    b.face([a,g,f],hue(i,j,(u+.333)/n,(v+.667)/n))
                else:
                    b.face([a,g,e],hue(i,j,(u+.333)/n,(v+.333)/n))
                    b.face([e,g,f],hue(i,j,(u+.667)/n,(v+.667)/n))

# Broad binding turned over an ochre back. A running stitch sinks at each turn.
for axis in (0,1):
    for sign in (-1,1):
        def coord(a,d,high=0.):
            x,z=(a,sign*d) if axis==0 else (sign*d,a)
            return sheet(x,z-half,high)
        for radius,wide,ink in ((corner,.24,cloth[0]),(corner+.225,.476,cloth[2]),
                                (corner+.694,.077,cloth[1])):
            for i in range(34):
                u=i/17.-1.
                v=u+1./17
                pts=[coord(k*d,d,.065) for k,d in
                     ((u,radius),(v,radius),(v,radius+wide),(u,radius+wide))]
                if sign*(1-2*axis)<0:pts.reverse()
                b.prism(pts,Y*-.166,ink)
        edge=[coord(half*(j/21.-1.),half,.103) for j in range(43)]
        b.bend(edge,.14,cloth[1],6)
        for i in range(36):
            u=half*((i+.291)/18.-1.)
            b.bore(coord(u,half-.317,.264),coord(u+.294,half-.317,.264),.043,cloth[7],5)
for k in range(6):
    u=(k-2.5)*step
    for along in (0,1):
        bars=[]
        for i in range(31):
            a=(i/6.-2.5)*step
            x,z=(a,u) if along else (u,a)
            bars.append(sheet(x,z-half,.048))
        b.bend(bars,.047,cloth[7] if k in (1,4) else cloth[1],5)
for i in range(29):
    u=half*(i/14.5-1.)
    for j in range(25):
        z=-size*j/25.
        pts=[sheet(u+du*size/29,z-dv*size/25,-.147)
             for du,dv in ((0,0),(1,0),(1,1),(0,1))]
        b.panel(pts,cloth[7])

# White throat stripe and spotted coverts from the Loobit field sculpt.
def patch(path,ink,layer):
    area=sum(x*w-z*v for (x,z),(v,w) in zip(path,path[1:]+path[:1]))
    if area<0:path=path[::-1]
    if len(path)>4:
        b.panel([sheet(x,z-half,layer) for x,z in path],ink)
        return
    # Bias-cut pieces drape along the same folds as the batting. A single
    # plane crosses the fabric as it bends forward at the free lower edge.
    for i in range(2,len(path)):
        p,q,r=map(Vector,(path[0],path[i-1],path[i]))
        rows=[]
        for j in range(n+1):
            pts=[]
            for k in range(n+1-j):
                x,z=p+(q-p)*(j/n)+(r-p)*(k/n)
                pts.append(sheet(x,z-half,layer))
            rows.append(b.verts(pts))
        for j in range(n):
            for k in range(n-j):
                b.face([rows[j][k],rows[j+1][k],rows[j][k+1]],ink)
                if k+1<n-j:
                    b.face([rows[j+1][k],rows[j+1][k+1],rows[j][k+1]],ink)


def dot(x,z,w,d,ink,layer):
    patch([(x+w*cos(i*pi/6),z+d*sin(i*pi/6)) for i in range(12)],ink,layer)


# Cut the four points and corner diamonds on the bias.
for sign in (-1,1):
    for j in (-1,1):
        u=2*sign*step
        v=2*j*step
        radius=step*.331
        patch([(u,v+radius),(u+radius,v),(u,v-radius),(u-radius,v)],cloth[3],.182)
        dot(u,v,.115,.115,cloth[7],.261)
        patch([(.021*j,1.512*sign*step),(.492*j*step,1.512*sign*step),
               (.012*j,2.481*sign*step)],cloth[4+(j>0)],.164)
        patch([(1.512*sign*step,.021*j),(1.512*sign*step,.492*j*step),
               (2.481*sign*step,.012*j)],cloth[4+(j<0)],.164)
        for k in range(11):
            v0=(.528+.085*k)*step
            v1=v0+.153
            b.bore(sheet(v0*sign,v0*j-half,.132),sheet(v1*sign,v1*j-half,.132),
                   .028,cloth[7],5)
patch([(-1.45,.954),(-.432,1.104),(.188,.736),(.391,.311),(.52,-.568),
       (-.44,-.214),(-.781,.246)],c.sky[0],.221)
patch([(-1.346,.713),(-.566,.647),(.088,.217),(.223,-.067),(-.744,.101)],c.sky[2],.277)
for i in range(3):dot(-.854+i*.333,.825-i*.184,.112,.086,cloth[8],.365)
patch([(.112,.345),(.631,.478),(.91,.123),(.613,-.413),(.273,-.17)],c.ivory[5],.322)
dot(.806,-.312,.528,.504,c.sky[0],.393)
patch([(1.09,-.52),(1.386,-1.361),(.688,-.75)],cloth[1],.429)
dot(.978,-.387,.139,.134,c.ivory[6],.476)
dot(.997,-.414,.084,.084,c.iron[0],.497)
dot(-.54,-.661,.177,.172,cloth[6],.273)
dot(-.97,-1.138,.106,.093,cloth[8],.27)

for x in (-8.794,-4.4,0.,4.4,8.794):
    for d in (-.27,.27):
        b.hoop((x+d,0.,.343),.617,.18,cloth[2],X,n=12,sides=5)
for i in range(21):
    p=sheet((i-10)*.904,-size,.083)
    for j in (-1,1):
        b.bore(p,p+Vector((j*.122,-.131,-.642-.078*cos(i))),.098,cloth[7],5,.131)
b.finish()
export(MODELS/"northstar_furnishings"/"quiltworks.glb")
room_studio(scene,source,studio,c,"quiltworks",[("LakeCompass",0.,0.,24.)],
            camera=(5.869,-43.,20.),focus=(0.,0.,14.36),lens=61,
            width=1040,height=1032,back=1.743,wall=31.,samples=16)
