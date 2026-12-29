"""Split Rock. Golden brick, an oil store and a dark bronze lantern above the shore."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Split Rock ledge")
c=HousePaint()

from northstar_art import ramp
from northstar_navigation import entry, exhibit, lantern, panes, rings, rotate


stone=ramp("Saw cut gabbro","202022 353038 484449 605758 756968 8b807e a9968a",.86)
ochre=ramp("Sun fired brick","61412f 82533c a37852 c89360 dfac70 efc180 ffd69c ffe7bd",.89)
b=Joinery("Tower",c)
snow=Joinery("Winter",c)
h=70.5


def masonry():
    # Eight battered planes. Joints alternate between half and whole bricks
    # at each corner and remain level as the cross section narrows.
    rings(b,[(0,14.3,stone[1]),(1.08,14.52,stone[3]),(1.41,14.21,stone[4]),
        (5.34,13.49,stone[2]),(5.55,13.71,ochre[1]),(6.62,13.72,ochre[3]),
        (6.97,13.04,ochre[6]),(63.55,9.472,ochre[2]),(64.3,9.54,ochre[4])])
    def brick(x,x2,y,y2,z,z2,ink):
        lo=b.verts([(x,-y-.284,z),(x2,-y-.284,z),(x2,-y+.375,z),(x,-y+.375,z)])
        hi=b.verts([(x,-y2-.284,z2),(x2,-y2-.284,z2),(x2,-y2+.375,z2),(x,-y2+.375,z2)])
        b.connect(lo,hi,ink)
        b.face(hi,ink)
        b.face(lo[::-1],ink)
    for face in range(8):
        rotate(b,face*pi/4)
        for j in range(32):
            low=6.96+j*1.768
            radius=13.04-j*.1115
            width=radius*.41416
            edges=[-width]+[width*f for f in ([-.52,.5] if j%2 else [0])]+[width]
            for i,(x,x2) in enumerate(zip(edges,edges[1:])):
                t=(i*23+j*17+face*5)%13
                k=3 if t==3 else 5 if t in (1,5,7) else 4
                brick(x+.013,x2-.013,radius,radius-.112,low,low+1.697,ochre[k])
        if face%2==0:
            for i,z in enumerate((26.51,49.02)):
                r=13.04-(z-6.96)*.063
                panes(b,0,-r+.244,z,4.85,7.76,c.ivory,(i+face//2)%3!=2)
        if face in (1,3,5,7):
            panes(b,0,-10.564,37.72,4.33,6.92,c.ivory,face in (3,7))
        for i in (-1,1):
            x=i*2.403
            b.eased((x,-9.884,62.942),(1.876,1.449,1.971),.213,ochre[6],n=2)
            b.bore((x,-9.79,61.83),(x,-10.31,63.9),.242,c.ivory[4],7,.49)
    rotate(b)
    for z,r in [(22.91,12.401),(45.82,10.96)]:
        rings(b,[(z-.54,r-.364,ochre[1]),(z-.27,r+.31,ochre[3]),
            (z+.381,r+.27,ochre[6]),(z+.74,r-.46,ochre[5])])
    rings(b,[(63.773,10.467,ochre[2]),(64.55,10.774,ochre[5]),(64.982,10.976,ochre[7]),
        (65.593,10.976,ochre[5]),(65.929,10.48,ochre[6]),(66.36,10.034,c.iron[1]),
        (68.421,10.071,c.iron[3]),(69.14,10.57,c.iron[1])])
    entry(b,-12.758,False)
    for s in (-1,1):
        rotate(b,s*pi/4)
        b.bore((0,-12.98,14.481),(0,-15.124,14.481),.212,c.iron[1],8)
        b.lathe((0,-15.061,11.29),[(0,.33,c.iron[2]),(.487,.724,c.gold[2]),
             (2.479,.91,c.lit),(2.533,1.24,c.iron[1]),(3.01,.382,c.juniper[3]),
             (3.482,.217,c.iron[1])],8)
        for k in range(4):
            v=ray(k*pi/2)*.814-Y*15.061
            b.bore(v+Z*11.683,v+Z*13.787,.096,c.iron[1],6)
    rotate(b)


def oil_store():
    # Intersect only the buried half of the gallery connection.
    b.eased((24.083,1.244,1.59),(29.279,24.638,3.144),.546,stone[3])
    b.eased((24.083,1.244,2.986),(29.867,24.986,.922),.374,stone[5])
    b.box(24.368,1.244,10.094,27.164,23.27,14.071,ochre[2])
    for z in range(8):
        for j in range(6):
            x0=max(11.,10.95+j*5.9-(z%2)*2.929)
            x1=min(37.927,16.8+j*5.9-(z%2)*2.929)
            if x1<=x0:continue
            b.box((x0+x1)/2,-10.412,4.37+z*1.698,x1-x0,.617,1.637,
                  ochre[3+(j+z*2)%3])
        for j in range(4):
            b.box(37.937,-7.39+j*5.774,4.37+z*1.698,.492,5.715,1.634,
                  ochre[3+(j+z)%3])
    for x in (20.68,31.53):
        panes(b,x,-10.719,6.36,5.64,6.16,c.ivory,x<28,False)
        for s in (-1,1):
            b.box(x+s*4.24,-11.062,9.38,1.244,.661,6.593,c.juniper[3])
            for z in (7.12,11.87):
                b.box(x+s*4.24,-11.491,z,1.374,.274,.544,c.juniper[1])
    rotate(b,pi/2,(37.93,1.244,0))
    b.relief([(-11.611,16.154),(0,26.34),(11.611,16.154)],1.082,1.44,ochre[5])
    panes(b,0,-.343,6.623,5.656,7.61,c.ivory,False,False)
    for j in range(4):
        b.box(0,-.452,18.361+j*.79,6.51-j*.609,.761,.527,c.juniper[2+j%2])
    rotate(b)
    for s in (-1,1):
        corner=Vector((0,1.244,27.014))
        down=Y*s*13.766-Z*10.685
        normal=Vector((0,s*10.685,13.766)).normalized()
        for offset,thick,ink,hd in [(-1.076,1.251,c.ivory[5],b),(0,.647,c.red[2],b),
                                     (.622,1.128,c.ivory[5],snow)]:
            p=corner+normal*offset
            loop=[p+X*x+down*t for x,t in [(10.4,0),(39.32,0),(39.32,1),(10.4,1)]]
            hd.prism(loop if s>0 else loop[::-1],normal*thick,ink)
        for j in range(10):
            p=corner+X*(10.686+3.162*j)+normal*.683
            b.bore(p,p+down,.219,c.red[4],6)
        b.bore((10.716,1.244+s*13.862,16.467),(38.954,1.244+s*13.862,16.467),.554,c.iron[2])
    b.bore((10.402,1.244,27.34),(39.418,1.244,27.34),.784,c.red[3])
    snow.bore((10.389,1.244,28.226),(39.453,1.244,28.226),.849,c.ivory[5])
    for j in range(9):
        b.eased((31.441,6.244,22.969+j*1.126),(4.46,3.57,1.119),.21,ochre[2+j%3],n=1)
    b.eased((31.441,6.244,32.726),(5.247,4.181,1.673),.34,c.iron[3])
    b.box(31.44,6.244,33.567,3.252,2.268,.124,c.iron[0])
    for j in range(3):
        b.eased((-18.762,-2.47,1.41+j*2.81),(9.384,18.7,2.796),1.449,stone[2+j])
    for x,y in [(-19.66,4.31),(-18.68,-7.083)]:
        b.lathe((x,y,8.311),[(0,2.292,stone[5]),(1.04,2.34,c.iron[2]),
            (1.239,1.319,c.gold[3]),(4.195,1.249,c.iron[1]),(4.632,2.191,c.iron[3]),
            (5.124,2.233,c.iron[2]),(5.472,1.679,c.iron[4])],14)
    for j in range(3):
        b.hoop((-18.68,-7.083,10.117+j*.809),1.865,.437,c.oak[4],n=16,sides=6)
    snow.eased((-18.75,-2.47,8.658),(9.13,18.35,.683),1.311,c.ivory[5])


masonry()
oil_store()
lantern(b,snow,h,False)
b.finish()
snow.finish()
export(MODELS/"northstar_furnishings"/"headland.glb")
exhibit(scene,source,studio,c,"headland",h,False,camera=(81,-189,94),focus=(7,0,49))
