"""Turned cedar and the three star quilts from the Mothlight loft."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Ruby, spruce and midnight")
c=HousePaint()


import json
from northstar_art import ROOT
from northstar_mothlight import compass

def frame():
    b=Joinery("Cedar",c)
    for sign in (-1,1):
        x=14.263*sign
        b.eased((x,0,6.855),(2.642,57.931,4.571),.313,c.walnut[4])
        b.eased((x,0,8.894),(2.986,57.987,.795),.268,c.oak[4])
        for y,h in [(29.715,23.14),(-29.655,12.383)]:
            b.lathe((x,y,0),[(0,1.477,c.ash[3]),(.321,1.67,c.ash[4]),
                (.853,1.651,c.walnut[4]),(1.148,1.38,c.gold[3]),
                (3.287,1.201,c.walnut[3]),(4.026,1.594,c.walnut[4]),
                (h-2.326,1.574,c.walnut[4]),(h-2.101,1.701,c.gold[3]),
                (h-1.641,1.673,c.oak[4]),(h-1.474,1.214,c.walnut[3]),
                (h,1.236,c.walnut[4]),(h+.212,1.691,c.walnut[2]),
                (h+.749,1.691,c.gold[4]),(h+.981,1.166,c.gold[5]),
                (h+1.711,.496,c.walnut[3]),(h+2.476,1.093,c.walnut[4]),
                (h+3.126,.947,c.walnut[4]),(h+3.533,.396,c.oak[4])],12)
    b.eased((0,0,6.607),(28.213,57.916,2.311),.482,c.ash[3])
    b.eased((0,.271,9.649),(27.518,56.891,4.163),2.168,c.wool[4])
    b.front((0,-29.438,7.765),(28.785,2.541,6.661),.788,c.ash[3])
    b.front((0,-30.638,7.613),(25.066,.712,4.211),.513,c.walnut[3])
    for j in range(-3,4):
        x=j*3.434
        b.relief([(x-1.533,7.671),(x,9.317),(x+1.533,7.671),(x,6.044)],
                 -30.981,.472,c.oak[4+j%2])
    b.eased((0,-29.491,11.612),(28.614,3.756,1.314),.427,c.oak[4])
    b.front((0,30.079,13.521),(28.161,3.12,15.977),1.334,c.walnut[3])
    for x in range(-11,12,2):
        b.front((x,28.681,14.877),(1.977,1.141,10.422),.231,c.ash[4+(x//2)%2])
    for z in (14.421,20.346):
        b.front((0,27.749,z),(27.289,1.147,.781),.334,c.oak[4])
    def top(x):
        return 20.631+3.419*cos(pi*x/26.532)**2
    b.relief([(-13.243,19.96),(13.243,19.96)]
             +[(x,top(x)) for x in range(13,-14,-1)],31.362,3.623,c.walnut[4])
    b.bend([(x,28.222,top(x)) for x in range(-13,14)],.486,c.oak[5])
    compass(b,0,27.623,19.936,3.79)
    for s in (-1,1):
        b.knob((10.731*s,27.991,17.686),.717)
    b.cushion((.228,21.224,13.558),21.621,12.653,5.741,c.wool[5],c.oak[5],
              Matrix.Rotation(.204,3,"X")@Matrix.Rotation(-.047,3,"Z"))
    # White linen turned down over the head of the patchwork.
    b.eased((0,12.574,12.723),(28.404,5.778,2.799),1.181,c.wool[5])
    b.eased((0,10.471,14.226),(27.971,1.278,.728),.412,c.wool[4])
    b.box(0,10.635,14.619,27.738,.311,.077,c.oak[4])
    b.finish()


def quilt(label,head,palette):
    # Preview the same 16 x 24 region of the two live metatiles used in
    # lodge::quilt. Only the wood and linen are exported as model geometry.
    b=Joinery(label,c)
    def stitch(i,j):
        x=(i-8)/8
        v=j/24
        top=13.284+.817*(1-x*x)-2.471*x**10-2.786*v**14
        height=top+.167*sin(i*1.341+j*.436)+.15*cos(j*1.397)
        return (13.307*x,10.565-38.186*v,height)
    for row in range(24):
        line=stamps[head+(row+24)//32]["rows"][(24+row)%32]
        for col in range(16):
            tone=palette[int(line[col+8])]
            b.panel([stitch(col,row),stitch(col,row+1),stitch(col+1,row+1),stitch(col+1,row)],tone)
    b.finish()


frame()
export(MODELS/"northstar_furnishings"/"loftbeds.glb")
stamps=json.loads((ROOT/"planning/minnesota/landmarks/mothlight-lodge/art.json")
                  .read_text(encoding="utf-8"))[2]["stamps"]
items=[]
for i,(label,head,ink) in enumerate([("Ruby",3,c.red),("Spruce",6,c.juniper),("Midnight",8,c.sky)]):
    quilt(label,head,[c.wool[5],ink[4],ink[1],c.iron[0]])
    items.extend([("Cedar",(i-1)*40,0,0),(label,(i-1)*40,0,0)])
room_studio(scene,source,studio,c,"loftbeds",items,camera=(19,-113,124),
            focus=(0,-1.295,9.589),lens=42,wall=73,depth=107,back=34,width=1500,height=937,samples=14)
