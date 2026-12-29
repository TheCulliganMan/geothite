"""Field coats, canvas packs and vented specimen lockers."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Northstar | Outpost uniforms")
c=HousePaint()

from northstar_fieldlab import bench, frame, journal, pen


from northstar_outpost import backpack, flask, slicker


def rail(name,ink,patch):
    b=Joinery(name,c)
    bench(b,32,32,11,ink=c.walnut,top=c.ash,drawers=2)
    b.front((0,13.582,20.391),(30.298,2.971,19.226),.991,c.walnut[3])
    for j in range(8):
        b.front(((j-3.5)*3.711,12.134,20.508),(3.588,.761,18.661),.391,c.ash[4-j%2],n=2)
    b.eased((0,11.752,29.869),(31.43,7.696,1.306),.959,c.walnut[4])
    b.box(0,7.95,29.854,29.45,.198,.407,c.gold[4])
    b.bore((-13.797,8.861,28.524),(13.797,8.861,28.524),.557,c.iron[4],12)
    for sign in (-1,1):
        x=sign*13.678
        b.bend([(x,12.123,26.012),(x,9.499,26.392),(x,8.892,26.877),
                (x,8.886,29.976)],.496,c.gold[4],9)
    slicker(b,(6.987,8.84,12.525),ink,patch)
    return b


def boots(b,x,y,z,ink):
    for k in (-1,1):
        b.origin=Vector((x+k*2.317,y+k*.573,z))
        b.rotation=Matrix.Rotation(k*.113,3,'Z')
        b.eased((0,0,.44),(4.04,7.754,.821),1.823,c.iron[1])
        b.eased((0,0,1.341),(3.952,7.663,1.765),1.862,ink[3])
        b.eased((0,1.46,3.146),(3.92,4.62,4.353),1.786,ink[3])
        b.eased((0,1.46,5.144),(3.984,4.75,.91),1.781,ink[4])
        b.eased((0,1.46,5.627),(3.222,4.069,.28),1.496,c.iron[1])
        for i in range(3):
            b.bend([(-1.24,-.48,2.826+i*.748),(0,-1.027,2.707+i*.748),
                    (1.24,-.48,2.826+i*.748)],.132,c.oak[5],6)
    b.origin=Vector((0,0,0))
    b.rotation=Matrix.Identity(3)


b=rail("Coat",c.juniper,c.gold)
backpack(b,(-7.238,5.675,11),c.leaf)
boots(b,7.95,-6.447,11,c.ash)
flask(b,(-10.132,-7.02,11),c.teal)
cup(b,-3.181,-7.941,11,c.ivory,1,1,False)
b.finish()
b=rail("Reserves",c.sun,c.plum)
backpack(b,(-7.238,5.675,11),c.teal)
boots(b,6.638,-7.293,11,c.walnut)
flask(b,(-8.773,-7.13,11),c.plum)
b.finish()

b=Joinery("Stores",c)
b.eased((0,.676,.917),(29.93,28.453,1.833),1.732,c.iron[2])
b.eased((0,.896,13.423),(30.074,28.279,23.386),1.229,c.teal[2])
b.eased((0,.803,25.49),(31.11,29.116,1.367),1.608,c.ivory[4])
b.eased((0,.803,26.046),(30.336,28.311,.536),1.532,c.ivory[5])
for sign in (-1,1):
    x=sign*7.118
    b.front((x,-13.198,13.386),(13.886,1.162,22.378),.901,c.ivory[4])
    b.front((x,-13.744,13.367),(12.595,.456,21.189),.779,c.sky[4])
    b.front((x,-13.994,13.238),(11.774,.348,20.489),.684,c.sky[5])
    for h in (4.981,6.481,7.981,19.722,21.222):
        b.front((x,-14.173,h),(8.959,.215,.739),.365,c.sky[1])
        b.front((x,-14.349,h+.361),(9.346,.638,.432),.184,c.sky[6])
    b.front((x+1.336*sign,-14.211,16.228),(6.26,.35,2.912),.35,c.teal[2])
    b.front((x+1.336*sign,-14.412,16.228),(5.378,.172,2.052),.181,c.paper[5])
    b.box(x+1.336*sign,-14.511,16.253,3.27,.088,.325,c.walnut[2])
    dx=x-4.147*sign
    b.bend([(dx,-14.14,11.491),(dx,-15.276,11.862),(dx,-15.347,12.459),
           (dx,-15.347,15.39),(dx,-15.276,15.921),(dx,-14.114,16.295)],.387,c.gold[4],9)
    for h in (5.71,21.389):
        b.bore((14.388*sign,-13.346,h-1.64),(14.388*sign,-13.346,h+1.64),.493,c.iron[4],10)
    b.eased((x,4.077,28.125),(12.038,16.636,3.654),1.317,c.ash[3] if sign>0 else c.teal[2])
    for side in (-1,1):
        b.eased((x+side*3.542,4.077,28.139),(1.051,16.89,3.881),.501,c.walnut[2])
        b.front((x+side*3.542,-4.537,28.244),(1.536,.313,1.293),.291,c.gold[4])
    b.eased((x,4.077,30.07),(4.618,5.783,.134),.268,c.paper[5])
b.finish()

export(MODELS/"northstar_furnishings"/"gearlockers.glb")
room_studio(scene,source,studio,c,"gearlockers",
            [("Coat",-32,0,0),("Stores",0,0,0),("Reserves",32,0,0)],
            camera=(7,-118,76),focus=(0,-2,15.5),lens=44,depth=81,back=18,wall=58)
