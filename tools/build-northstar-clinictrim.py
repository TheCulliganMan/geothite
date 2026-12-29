"""Return wall behind the clinic equipment and the high enamel fanlight."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Upper lights")
c=HousePaint()


def upper():
    b=Joinery("Fanlight",c)
    b.box(0,16.393,17.865,31.998,1.084,35.73,c.teal[2])
    for h,d,depth,ink in [(1.739,3.423,1.987,c.iron[3]),(3.689,.79,1.886,c.plum[4]),
                          (12.229,1.053,1.711,c.ash[4]),(27.842,.578,1.791,c.teal[4]),
                          (32.619,.626,2.083,c.ash[4]),(33.214,.716,2.329,c.oak[5]),
                          (36.038,.756,2.388,c.teal[4]),(36.675,.942,3.191,c.ivory[4]),
                          (37.237,.434,3.277,c.ivory[6])]:
        b.box(0,16.934-depth/2,h,31.999,depth,d,ink)
    for j in range(4):
        x=(j-1.5)*8
        b.front((x,15.832,34.657),(7.747,.617,2.173),.384,c.sky[3])
        b.front((x,15.471,34.664),(6.937,.423,1.676),.261,c.teal[5])
        b.front((x,15.23,35.152),(6.76,.159,.366),.145,c.cool)
        for s in (-1,1):
            b.front((x+s*3.919,15.461,34.617),(.248,.541,2.229),.094,c.oak[5])
    b.finish()


upper()
export(MODELS/"northstar_furnishings"/"clinictrim.glb")
room_studio(scene,source,studio,c,"clinictrim",[
    ("Fanlight",-16,0,0),("Fanlight",16,0,0),("Stove",-16,0,0),
    ("Coals",-11.365,5.914,6.831,0,.919),("Satchel",-18.611,-8.812,5.272,-.027,.821),
    ("Supplies",16,0,0)],camera=(-31,-93,62),focus=(0,1,17.926),lens=50,depth=56,
    back=19,wall=3,width=1184,height=752,
    references={"firstaid":["Stove","Satchel"],"hearth":["Coals"],"pharmacy":["Supplies"]})
