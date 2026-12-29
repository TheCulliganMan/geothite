"""Open gallery balustrades, watch lights and stair landing signs."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Around the gallery")
c=HousePaint()

from northstar_fieldlab import bench, frame, journal, pen
from northstar_marine import dial, wheel, lever, light, vent


def section(name,modern):
    # The indoor rail runs through local y=-3.66; the parapet stays low.
    metal=c.iron if modern else c.gold
    base=c.sky if modern else c.walnut
    rail=c.ivory if modern else c.ash
    b=Joinery(name+"Coping",c)
    b.eased((0,0,.374),(15.994,15.771,.759),.44,base[2])
    b.eased((0,0,.835),(15.845,14.531,.338),.641,rail[4])
    b.eased((0,0,1.021),(14.031,12.943,.388),.849,base[3])
    for y in (-5.391,5.391):
        b.eased((0,y,1.163),(10.311,.296,.161),.131,rail[5])
    if modern:
        for j in range(4):
            b.eased((j*2.733-4.098,.319,1.244),(1.606,5.611,.181),.597,c.iron[2],
                    turn=Matrix.Rotation(.527,3,"Z"))
    else:
        for i in (-1,0,1):
            b.eased((i*4.444,0,1.232),(4.017,8.79,.318),.376,c.ash[3+(i!=0)])
    b.finish()

    b=Joinery(name+"Rail",c)
    y=-3.666
    for x in (-6.93,):
        p=Vector((x,y,0))
        b.eased(p+Z*1.366,(1.986,3.896,.664),.357,base[1])
        b.lathe(p,[(1.539,.923,metal[3]),(1.989,.923,metal[4]),
            (2.226,.771,metal[5]),(2.317,.628,metal[2]),(3.977,.528,base[2]),
            (4.173,.663,metal[3]),(4.616,.661,metal[4]),(4.826,.538,metal[3]),
            (6.408,.522,base[3]),(6.633,.735,metal[3]),(7.115,.724,metal[4]),
            (7.721,.593,metal[3])],10)
        b.bore(p+Z*4.371,p+Z*7.669,.466,c.iron[2],10)
        if modern:
            b.bore(p+Z*2.591,p+Z*3.361,.63,c.red[4],10)
    for h,r,ink in [(2.613,.233,metal[3]),(4.384,.228,metal[5]),
                    (7.583,.683,rail[4]),(7.473,.531,rail[3])]:
        b.bore((-8,y,h),(8,y,h),r,ink,10)
    for x in [-5.519,6.301]:
        b.bore((x,y,7.543),(x+.444,y,7.543),.719,metal[4],12)
    if not modern:
        for j in range(3):
            x=-3.057+j*4.054
            b.bend([(x,y,2.691),(x-1.463,y,3.661),(x-1.463,y,5.189),
                    (x,y,6.687),(x+1.461,y,5.189),(x+1.461,y,3.661),
                    (x,y,2.691)],.144,c.gold[3],6)
    b.finish()

    b=Joinery(name+"Post",c)
    p=Vector((0,.195,0))
    b.lathe(p,[(1.131,2.604,base[1]),(1.543,2.773,base[2]),
             (1.837,2.68,metal[4]),(2.474,2.141,metal[3]),(2.667,1.653,base[1]),
             (7.122,1.212,base[3]),(7.432,1.391,metal[3]),(8.08,1.451,metal[4]),
             (8.246,2.282,metal[5]),(8.793,2.448,metal[2]),(9.021,2.299,metal[3]),
             (9.276,1.986,c.ivory[5]),(11.475,1.771,c.cream),(11.722,1.899,metal[3]),
             (11.939,2.216,metal[4]),(12.235,2.311,metal[3]),(13.411,1.276,base[2]),
             (13.514,.778,base[1]),(13.982,.637,metal[4])],16)
    for j in range(6):
        d=ray(tau*j/6)
        b.bore(p+d*2.193+Z*8.983,p+d*1.776+Z*11.796,.146,metal[2],7)
    if modern:
        for z in (4.41,5.671):
            b.lathe(p,[(z-.331,1.68,c.red[3]),(z+.302,1.656,c.red[4])],12)
    b.finish()


def landing(name,modern):
    metal=c.iron if modern else c.gold
    base=c.teal if modern else c.juniper
    b=Joinery(name+"Landing",c)
    b.front((0,.245,15.739),(25.992,1.111,14.81),1.547,metal[2])
    b.front((0,-.374,15.739),(25.566,.675,14.438),1.413,metal[4])
    b.front((0,-.741,15.739),(24.33,.351,13.034),1.157,base[2])
    for x in (-10.906,10.906):
        for z in (10.479,21.099):
            b.bore((x,-.883,z),(x,-1.183,z),.262,metal[5],8)
    # Stair icon. One sign can serve both stair directions.
    b.relief([(-9.169,11.463),(-9.169,13.366),(-6.342,13.366),(-6.342,15.421),
              (-3.546,15.421),(-3.546,17.564),(-.728,17.564),(-.728,19.686),
              (1.922,19.686),(1.922,17.849),(.944,17.849),(.944,15.723),
              (-1.909,15.723),(-1.909,13.644),(-4.755,13.644),(-4.755,11.463)],
             -.926,.263,c.ivory[6])
    light(b,(6.448,-.926,15.437),s=2.461,ink=c.lit if not modern else c.cream)
    b.bore((-13.661,-1.394,23.627),(13.661,-1.394,23.627),.297,metal[4])
    for s in (-1,1):
        b.bore((10.132*s,.274,23.619),(10.132*s,-1.543,23.619),.526,metal[3])
    b.finish()


layout=[]
for n,modern in enumerate((False,True)):
    name="Pier" if modern else "Cliff"
    section(name,modern)
    landing(name,modern)
    x=-34.11+68.22*n
    layout.append((name+"Landing",x,13,0))
    for k in range(4):
        for part in ("Coping","Rail"):
            layout.append((name+part,x+(k-1.5)*16,0,0))
        if k in (0,3):
            layout.append((name+"Post",x+(k-1.5)*16,1.14,0))
export(MODELS/"northstar_furnishings"/"breakwater.glb")
room_studio(scene,source,studio,c,"breakwater",layout,camera=(20,-153,75),
            focus=(0,0,9.597),lens=42,height=665,wall=58,depth=78,back=16)
