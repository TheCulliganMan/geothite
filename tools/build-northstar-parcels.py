"""Twin Cities. Incoming, outgoing and parcels held for pickup."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, channels, room_studio
from northstar_mailroom import folders, mail, parcel
from northstar_rail import clock_face, compass, enamel


scene,source,studio=begin("Parcel shelves")
c=HousePaint()
enamel(c)
a,t,m,i,o,g=c.gold,c.tin,c.claret,c.iron,c.oak,c.juniper


def depot(name,kind):
    b=Joinery(name,c)
    for s in (-1,1):
        b.eased((14.237*s,.719,10.792),(1.479,22.017,21.538),.382,t[3])
        b.eased((14.237*s,-10.527,10.693),(.783,.717,20.361),.252,o[5])
        for z in (3.267,18.529):
            b.bore((14.237*s,-10.833,z),(14.237*s,-11.361,z),.341,a[4],8)
    b.eased((0,11.391,10.742),(28.31,1.319,21.394),.423,t[1])
    for z in (.467,10.797,21.512):
        b.eased((0,.499,z),(30.364,23.613,.936),.532,c.ash[4])
        b.box(0,-11.317,z-.078,28.188,.317,.426,a[3])
    if kind:
        for j in range(2):
            for s in (-1,1):
                z=.756+j*10.528
                ink=(c.plum,t,c.walnut,m)[j*2+int(s>0)]
                folders(b,s*6.86,1.334,z,ink,1+j+int(s>0),s)
    else:
        for x,y,z,w,d,h,r,ink,thread in [
            (-5.651,-.876,.738,15.226,15.915,8.063,.763,c.pan,t),
            (7.879,0,.738,10.871,16.239,6.211,.743,c.ash,c.paper),
            (-6.531,.873,11.269,13.107,15.438,5.661,.731,c.oak,c.ash),
            (6.761,-.811,11.269,12.553,15.746,7.516,.891,c.pan,c.juniper),
            (2.613,.941,21.981,17.244,13.031,6.365,.883,c.oak,c.red)
        ]:
            parcel(b,(x,y,z),(w,d,h),ink,thread,r)
    b.finish()


def shelf():
    b=Joinery("Dispatch",c)
    for s in (-1,1):
        folders(b,6.961*s,1.237,0,t if s<0 else c.walnut,2+s,s)
    parcel(b,(-1.622,1.217,9.138),(19.121,15.717,7.158),c.pan,g,.913)
    b.finish()
    b=Joinery("Parcel",c)
    parcel(b,(0,0,0),(21.521,17.197,10.342),c.oak,c.paper,1.337)
    b.finish()


def sack(b,x,y,h,r,ink,n):
    # Seams are part of the folded canvas, including on the underside of
    # the drawstring. A narrow leather tag hangs below the wrapped cord.
    rings=[]
    for f,sz,fold in ((0,.671,.03),(.113,.936,.034),(.491,1.,.037),(.688,.764,.113),
                      (.813,.43,.087),(.897,.287,.069),(.994,.565,.117),
                      (1.,.492,.116),(.879,.226,.082)):
        pts=[]
        for j in range(24):
            q=j*tau/24.
            u=r*(sz+fold*sin(7*q+n)+.027*sin(3*q+f*4.18))
            v=fold*.632*sin(6*q+1.) if f>.975 else 0
            pts.append((x+u*sin(q)+r*f*f*.271,y-u*cos(q)*.791,h*(f+v)))
        idx=b.verts(pts)
        if rings:
            b.connect(rings[-1][0],idx,ink[3] if f<.879 else ink[2])
        else:
            b.face(idx[::-1],ink[2])
        rings.append((idx,pts))
    b.face(idx,ink[1])
    for j in (0,6,18):
        b.bend([p[j] for _,p in rings[:7]],.146,ink[5],sides=5)
    for k in range(3):
        b.hoop((x+r*.205,y,h*.855+k*.431),r*(.401-k*.038),.283,o[5],n=14,sides=6)
    b.bend([(x+r*.414,y-1.123,h*.893),(x+r*.471,y-3.81,h*.815),
            (x+r*.357,y-r*.691,h*.629)],.237,c.ash[4])
    b.front((x+r*.342,y-r*.775,h*.567),(3.716,.433,4.957),.551,c.paper[3])
    b.bore((x+r*.342,y-r*.766,h*.629),(x+r*.342,y-r*.826,h*.629),.566,a[2],7)
    b.box(x+r*.342,y-r*.818,h*.539,2.421,.264,.529,m[3])


def canvas():
    b=Joinery("Sacks",c)
    sack(b,-6.946,1.842,19.354,7.36,c.ash,17.39)
    sack(b,6.828,-.879,16.759,6.561,g,24.097)
    b.finish()


depot("Cubbies",0)
depot("FileBoxes",1)
shelf()
canvas()
export(MODELS/"northstar_furnishings"/"parcels.glb")
parts=[("Sacks",-46.214,0,0)]
for j,name in enumerate(("Cubbies","FileBoxes","Dispatch")):
    x=-16+j*32
    parts.extend([("PressTable",x,0,0),(name,x,0,10.255)])
parts.append(("Parcel",-32,-22.776,0,-.18))
room_studio(scene,source,studio,c,"parcels",parts,camera=(39,-156,87),
            focus=(0,-2.691,16.73),lens=45,back=18,wall=55,depth=78,width=1584,height=843,
            references={"pressroom":["PressTable"]})
