"""Low relief of Loobit's web and Velvawn's two hoof tips, with powder blown in over the rim."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Trail traces")
c=HousePaint()

from northstar_art import ramp
from northstar_yard import field_study


earth=ramp("Ochre gravel","543825 74513d 8c674f 9e7759 b99268 d9b381 ecc895 f4d6a6",.97)
snow=ramp("Blue ice","42667a 578395 769daa 86b2c4 a8c8db c0deeb def0ee f7f9f2",.91)


def track(b,p,shape,a,pal):
    x,y=p
    v=ray(a)
    t=Z.cross(v)
    prev=None
    for k,(r,z) in enumerate(((1.048,.012),(.991,.194),(.899,.312),(.763,.128),(.625,.08))):
        ring=b.verts(Vector((x,y,z))+v*dx*r+t*dy*r for dx,dy in shape)
        if prev:
            color=[[pal[2],pal[3],pal[5],pal[6]],[pal[3],pal[6],pal[7],pal[7]],
                   [pal[2],pal[3],pal[2],pal[1]],[pal[1],pal[2],pal[2],pal[2]]][k-1]
            inks=[color[int((i+.5)*4/len(shape))] for i in range(len(shape))]
            b.connect(prev,ring,inks)
        prev=ring
    b.face(prev,pal[2])


def traces(winter):
    tag="Snow" if winter else "Dirt"
    pal=snow if winter else earth
    b=Joinery("Loobit"+tag,c)
    # Three ridges reach the leading tips of the paddle and blend toward
    # the back, leaving a single small impressed heel at each step.
    toe=[(.413,-2.802),(1.521,-1.269),(2.339,.607),(2.982,2.201),
         (1.178,1.47),(.281,2.98),(-.196,3.244),(-.757,1.616),(-2.96,2.231),
         (-2.316,.284),(-1.453,-1.777),(-.462,-2.909)]
    for j,(x,y,a) in enumerate([(2.86,11.671,-.169),(-3.198,4.014,.154),
                                (2.973,-3.746,-.226),(-3.396,-11.549,.187)]):
        track(b,(x,y),toe,a,pal)
        v=ray(a+pi*.5)
        for ang in [-.631,0.,.631]:
            t=ray(a+pi*.5+ang)
            p=Vector((x,y,.124))
            b.bore(p-v*1.292,p+t*1.49,.101,pal[1],5,.173)
        for k in (-1,1):
            q=Vector((x+k*1.528,y-2.55+.584*k,.045))
            bead(b,q,Z*.249,.237,pal[4:6],5)
    b.finish()
    b=Joinery("Velvawn"+tag,c)
    for x,y,a in ((-9.739,-3.54,-.943),(-2.631,-1.715,-.777),(5.569,2.713,-1.14),(11.5,3.744,-.81)):
        for s in (-1,1):
            p=ray(a)*(1.058*s)+Vector((x,y,0))
            shape=[(.789,-1.796),(.928,-.467),(.723,1.367),(.21,2.831),
                  (-.324,2.72),(-.789,1.157),(-.967,-1.331),(-.694,-2.267),(.178,-2.55)]
            track(b,(p.x,p.y),shape,a+.128*s,pal)
        p=Vector((x,y,.082))-ray(a+pi*.5)*2.818
        for k in (-1,1):
            bead(b,p+ray(a)*(1.324*k),Z*.276,.319,pal[2:4],5)
    b.finish()


def drift():
    b=Joinery("Drift",c)
    for j,(x,y,l,w) in enumerate([(-3.123,3.393,11.152,2.491),(2.119,-.866,11.682,2.489),
                                 (-3.651,-4.846,8.117,.893)]):
        last=None
        for i in range(11):
            u=i/10
            radius=max(.087,sin(pi*u)**.71)
            t=x+l*(2*u-1)
            center=y+1.461*sin(u*3.56+j*1.44)
            row=b.verts((t,center+w*v*radius,h*radius+.076) for v,h in
                        [(-1.083,0.),(-.593,.169),(-.531,.526),(-.332,.837),(.412,.293),(1.07,.029)])
            if last:
                for k in range(len(row)-1):
                    b.face([last[k],row[k],row[k+1],last[k+1]],snow[[3,4,6,7,6][k]])
            last=row
    b.finish()
    b=Joinery("Frost",c)
    for j in range(6):
        v=ray(j*pi/3+.178)
        t=Z.cross(v)
        z=.114+.167*(j%2)
        l=5.106+j%3*.716
        b.bore(Z*z,Z*z+v*l,.253,snow[6],5,.142)
        for s in (-1,1):
            for k in range(2):
                start=Z*z+v*(1.21+k*2.017)
                b.bore(start,start+(v+t*s)*(1.846-k*.523),.179,snow[7-k],6,.087)
            bead(b,v*.719+Z*.104,(v+t*s*.881)*1.155,.32,snow[3:5],6)
    bead(b,Z*.074,Z*.591,.928,snow[4:6],6)
    b.finish()


traces(False)
traces(True)
drift()
export(MODELS/"northstar_furnishings"/"frostprint.glb")
field_study(scene,source,studio,c,"frostprint",[("LoobitDirt",-30,1),("LoobitSnow",29.21,0),
        ("VelvawnDirt",0,13.821),("VelvawnSnow",-3,-13.728),("Drift",-5,-.7),("Frost",15.682,-.5)],
    camera=(0,-54,119),focus=(0,0,0),area=(78,47),earth=c.wool[3],width=1344,height=842)
