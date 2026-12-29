"""Millwork along the boundary of inhabited Minnesota interiors.

Panels are sixteen source pixels wide. The inner face of the wall aligns
with the edge of the active room; all projecting trim faces into the void.
"""
from math import cos, pi, sin
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray
from northstar_housewares import HousePaint, Joinery, X, Y, Z, room_studio


scene,source,studio=begin("Minnesota joinery")
c=HousePaint()


def section(b,z,profile):
    # Continuous horizontal run. Stick the end grain to the mitre plane,
    # including the inner cove; there is no overlap between neighbours.
    for (d,h,ink),(d2,h2,_) in zip(profile,profile[1:]):
        b.panel([(-8,d,z+h),(8,d,z+h),(8,d2,z+h2),(-8,d2,z+h2)],ink)


def board(name,wood,dye,cream,depth=1.68,low=False):
    b=Joinery(name,c)
    h=12.178 if low else 31.196
    b.box(0,depth+1.12,h*.5,16.,2.241,h,wood[3] if low else cream)
    for j in range(4):
        x=(j-1.5)*3.991
        b.box(x,depth-.136,6.441,3.914,.289,11.924,dye[3+j%2])
        b.box(x-1.828,depth-.293,6.441,.131,.069,11.924,dye[5])
        b.box(x+1.846,depth-.301,6.441,.105,.069,11.924,dye[2])
    for x in (-6.881,6.881):
        b.box(x,depth-.414,6.466,1.431,.364,10.439,wood[4])
        b.box(x,depth-.641,6.466,.582,.119,9.914,wood[3])
        for z in (2.654,10.239):
            b.bore((x,.947,z),(x,.721,z),.224,c.gold[4],7)
    for z in (2.061,10.814):
        b.box(0,.988,z,12.523,.513,.677,wood[4])
        b.box(0,.701,z+.252,12.43,.066,.101,wood[5])
    b.box(0,.984,6.415,11.299,.394,7.778,dye[2])
    b.front((0,.738,6.417),(10.911,.252,7.355),.493,dye[3],n=1)
    b.front((0,.534,6.417),(9.864,.178,6.186),.617,dye[4],n=1)
    b.box(0,1.335,.832,16,1.681,1.662,wood[2])
    section(b,1.33,[(.484,-.465,wood[4]),(.488,-.016,wood[5]),(.932,.432,wood[3]),
                    (1.324,.616,wood[3]),(1.793,.746,wood[3])])
    section(b,11.71,[(1.712,-.63,wood[2]),(.938,-.581,wood[3]),(.931,-.343,wood[4]),
                     (.426,-.157,wood[3]),(.378,.184,wood[4]),(.097,.388,wood[5]),
                     (.097,.712,wood[4]),(1.756,.712,wood[4])])
    if low:
        b.eased((0,1.996,12.457),(15.993,3.806,.879),.218,wood[4])
        b.eased((0,1.996,12.965),(15.892,3.692,.199),.247,wood[5])
        for x in (-6.762,6.762):
            b.box(x,1.954,13.087,1.159,1.159,.067,wood[2],pi/4)
            b.bore((x,1.954,13.112),(x,1.954,13.236),.269,c.gold[4],9)
        b.finish()
        return
    b.box(0,1.441,12.972,16,.592,.488,dye[2])
    b.box(0,1.423,13.384,16,.536,.137,dye[4])
    # Join the small crown to the wall. The deep shadow and light edge
    # continue unbroken through every wall length.
    section(b,28.461,[(1.728,-.379,wood[3]),(1.226,-.33,wood[4]),(1.152,.033,wood[3]),
                      (.857,.17,wood[4]),(.721,.443,wood[3]),(.437,.718,wood[4]),
                      (.142,.773,wood[3]),(.118,1.389,wood[3])])
    b.box(0,1.966,30.29,16,3.768,1.811,wood[3])
    b.box(0,1.989,31.261,16,3.901,.605,wood[4])
    b.box(0,.172,30.875,16,.306,.187,c.gold[3] if dye==c.juniper else wood[5])
    if dye==c.juniper:
        for i in range(4):
            b.box((i-1.5)*3.812,1.311,27.723,1.879,.761,1.289,wood[3])
    elif dye==c.ash:
        for j in range(5):
            b.box((j-2)*3.21,1.583,20.483,.141,.297,13.956,c.wool[3])
    else:
        b.box(0,1.564,25.824,16,.353,.271,c.ash[5])
    b.finish()


def stile(name,ink):
    b=Joinery(name,c)
    b.box(0,.679,15.411,1.998,1.117,30.787,ink[2])
    b.eased((0,.101,15.441),(1.77,.824,30.858),.318,ink[3],n=2)
    for z in (.356,11.641,28.162,30.411):
        b.eased((0,.181,z+.276),(2.628,1.434,.991),.218,ink[4],n=2)
        b.box(0,-.581,z+.521,2.366,.126,.177,ink[5])
    for x in (-.517,.517):
        b.bore((x,-.363,12.671),(x,-.363,27.441),.11,ink[5],6)
    for z in (2.637,10.055,26.324):
        b.bore((0,-.331,z),(0,-.518,z),.341,c.gold[4],8)
    b.finish()


def endgrain(name,ink):
    b=Joinery(name,c)
    b.eased((0,0,15.577),(3.861,3.861,31.154),.317,ink[3],n=2)
    for z,h,d in [(.758,1.512,4.172),(11.779,.607,4.028),(28.671,.451,4.226),
                  (30.323,1.596,4.241)]:
        b.eased((0,0,z),(d,d,h),.334,ink[4],n=2)
        b.eased((0,0,z+h*.308),(d+.129,d+.129,.161),.221,ink[5],n=2)
    b.eased((0,0,31.182),(3.456,3.456,.212),.341,ink[5],n=2)
    b.eased((0,0,31.313),(2.763,2.763,.127),.119,ink[3])
    b.finish()


def rail(name,ink):
    b=Joinery(name,c)
    b.box(0,1.027,1.037,16,1.816,2.072,ink[2])
    b.box(0,1.053,2.246,16,1.996,.592,ink[4])
    b.box(0,.045,1.743,16,.121,.167,ink[5])
    b.finish()


for i,(name,wood,dye,cream) in enumerate([
    ("Craft",c.walnut,c.oak,c.wool[4]),
    ("Lake",c.oak,c.juniper,c.ivory[4]),
    ("Pine",c.walnut,c.ash,c.paper[4]),
]):
    board(name,wood,dye,cream)
    board(name+"Return",wood,dye,cream,low=True)
    stile(name+"Post",wood)
    endgrain(name+"Corner",wood)
    rail(name+"Sill",wood)
export(MODELS/"northstar_furnishings"/"panelling.glb")
pieces=[]
for j,name in enumerate(["Craft","Lake","Pine"]):
    x=36*(j-1)
    for d in (-8,8):
        pieces.append((name,x+d,2,0))
        pieces.append((name+"Sill",x+d,-17,0))
    pieces.append((name+"Post",x,2,0))
    pieces.append((name+"Corner",x-18,3.966,0))
pieces.append(("PineCorner",54,3.966,0))
room_studio(scene,source,studio,c,"panelling",pieces,camera=(21,-127,61),
            focus=(0,0,13.83),lens=42,wall=44,back=9,depth=67,width=1352,height=702)
