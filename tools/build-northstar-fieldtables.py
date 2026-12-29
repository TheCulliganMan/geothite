"""Winona starter console and woven choice runner. The live items come from the game."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Northstar | Partner selection")
c=HousePaint()

from northstar_fieldlab import bench, frame, journal, pen


emblems=[
    # Leaf with a bent stem.
    [(-.98,-1.06),(-.97,-.49),(-.78,.31),(-.26,.776),(.29,.98),(1.39,1.361),
      (1.19,.26),(.89,-.25),(.46,-.644),(-.304,-.781),(-.66,-.68)],
    # Split flame with a tall center tongue.
    [(-.129,-1.38),(-.72,-1.122),(-1.077,-.6),(-1.047,.127),(-.868,.91),
     (-.446,.213),(-.147,1.577),(.483,.947),(.638,.163),(1.009,.624),(1.107,-.239),
     (.968,-.789),(.574,-1.215)],
    # Lake crest.
    [(-1.517,-.546),(-1.349,-.411),(-1.097,-.19),(-.884,.194),(-.76,.596),
     (-.497,.994),(-.08,1.261),(.374,1.307),(.813,1.198),(1.105,.884),
     (1.202,.459),(1.092,.147),(.864,.416),(.609,.52),(.319,.486),(.124,.273),
     (.086,-.02),(.22,-.244),(.514,-.369),(.76,-.353),(1.112,-.186),(1.487,.039),
     (1.348,-.581),(.998,-.953),(.627,-1.124),(.134,-1.094),(-.289,-.952),
     (-.614,-.862),(-1.179,-.987),(-1.573,-.911)]
]
stitch=[
    [(-1.27,-1.281),(-.713,-.68),(-.167,-.14),(.26,.189),(.58,.502)],
    [(-.169,-.792),(-.437,-.461),(-.207,.222),(.034,-.32),(.378,-.121),(.271,-.625),(.057,-.792)],
    [(-1.115,-.714),(-.69,-.497),(-.376,.039),(-.229,.513),(.067,.825),(.386,.913)]
]


def badge(b,i,p,size,angle,ink,outline):
    origin,orientation=b.origin,b.rotation
    b.origin=Vector(p)
    b.rotation=Matrix.Rotation(angle,3,'X')@Matrix.Scale(size,3)
    b.relief(emblems[i],0,.047,ink)
    b.bend([(x,-.055,h) for x,h in stitch[i]],.087,outline,6)
    b.origin,b.rotation=origin,orientation


b=Joinery("Selection",c)
bench(b,64,16,6.4,ink=c.walnut,top=c.oak,wood=c.ash,drawers=0)
for i,k in enumerate([c.juniper,c.plum,c.teal]):
    x=-24+16*i
    b.front((x,-6.16,3.484),(14.633,.621,4.743),.856,c.gold[3])
    b.front((x,-6.523,3.484),(14.031,.379,4.153),.671,k[3])
    badge(b,i,(x,-6.742,3.484),1.13,0,c.gold[6],k[1])
    for s in (-1,1):
        b.front((x+4.676*s,-6.825,3.495),(3.587,.117,.434),.178,k[5],2)
        b.lathe((x+5.765*s,-6.91,3.516),[(0,.384,c.gold[2]),(.2,.349,c.gold[4]),
                (.286,.268,c.gold[5])],9,-Y)
    b.eased((x,0,6.528),(15.213,14.961,.795),2.453,c.gold[4])
    b.eased((x,0,6.903),(14.589,14.337,.627),2.187,k[3])
    b.eased((x,0,7.171),(13.85,13.61,.354),1.941,k[5])
    # Keep the precise 7.5-unit support under each removable item.
    b.lathe((x,0,7.196),[(0,5.99,k[2]),(.104,6.126,k[2]),(.474,6.144,k[3]),
                    (.794,5.731,k[4]),(.977,5.411,c.gold[5]),(.922,5.067,c.gold[4]),
                    (.306,4.316,k[1]),(.304,4.29,k[0])],32)
    b.hoop((x,0,7.54),3.839,.089,k[5],n=28,sides=5)
    for turn in (.02,pi):
        b.bend([(x+cos(turn+j*.13)*5.498,sin(turn+j*.13)*5.498,8.22)
                for j in range(6,19)],.104,c.cream,6)
    for s in (-1,1):
        for t in (-1,1):
            b.bore((x+5.827*s,5.366*t,7.3),(x+5.827*s,5.366*t,7.481),.358,c.gold[5],9)
# Display and three keys on the right end of the counter.
b.eased((23.637,0,6.805),(14.276,14.172,1.596),1.966,c.iron[3])
b.eased((23.637,0,7.619),(13.788,13.816,.607),1.773,c.ivory[4])
b.rotation=Matrix.Rotation(.247,3,'X')
b.origin=Vector((23.637,1.621,9.146))
b.eased((0,0,0),(12.725,9.43,2.113),1.276,c.iron[2])
b.eased((0,0,1.076),(11.034,7.867,.353),1.015,c.juniper[0])
for j,letter in enumerate([(7,5,5,5,7),(7,4,7,1,7)]):
    for i,row in enumerate(letter):
        for col in range(3):
            if row&(4>>col):
                b.eased(((j*4+col-3)*1.096,(2-i)*1.065,1.29),(.948,.945,.102),.117,
                        c.cool,n=2)
b.rotation=Matrix.Identity(3)
b.origin=Vector((0,0,0))
for i,k in enumerate((c.juniper,c.plum,c.teal)):
    x=19.778+i*3.861
    b.eased((x,-4.986,8.09),(3.451,2.536,.72),.518,k[3])
    b.eased((x,-4.986,8.428),(3.211,2.195,.27),.447,k[5])
    b.box(x,-5.187,8.586,1.934,.299,.071,c.cream)
b.front((23.569,-6.381,3.464),(14.741,.869,4.621),.871,c.walnut[3])
for j in range(6):
    b.front((18.936+j*1.94,-6.874,3.45),(1.026,.26,2.626),.427,c.walnut[0])
b.finish()


b=Joinery("Runner",c)
b.eased((0,0,.064),(47.823,15.977,.102),.419,c.walnut[1])
for i,k in enumerate((c.juniper,c.plum,c.teal)):
    x=-16+16*i
    b.eased((x,0,.123),(15.797,15.557,.086),.31,k[2])
    b.eased((x,0,.161),(15.192,13.871,.074),.246,k[4])
    b.eased((x,0,.207),(14.382,11.516,.04),.366,c.wool[5])
    for side in (-1,1):
        for j in range(12):
            b.box(x+(j-5.5)*1.204,side*6.421,.21,.603,.499,.102,c.wool[6],.787)
    badge(b,i,(x,0,.238),3.025,-pi/2,k[3],k[5])
    for j in range(13):
        b.box(x+(j-6)*1.16,-7.649,.162,.528,.619,.119,c.wool[4])
for p in b.points:
    p.z*=.31
b.finish()

export(MODELS/"northstar_furnishings"/"fieldtables.glb")
room_studio(scene,source,studio,c,"fieldtables",[("Selection",0,0,0),("Runner",-8,-16,0)],
            camera=(4,-79,63),focus=(0,-6,5),lens=44,back=14,depth=61)
