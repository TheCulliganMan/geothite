"""Inlaid signs for trail supplies, tackle, groceries and city stores."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Along the store arcade")
c=HousePaint()

from northstar_housewares import channels


def shingle(name,ink,wood):
    b=Joinery(name,c)
    g=c.gold
    for s in (-1,1):
        for h in (16.566,25.589):
            b.bore((s*20.,-1.,h),(s*20.,-2.865,h),1.017,g[2],10)
    b.front((0,-3.157,20.824),(62.578,1.411,14.577),2.936,wood[2],4)
    b.front((0,-3.904,20.824),(61.925,.416,13.959),2.786,wood[4],4)
    b.front((0,-4.267,20.824),(60.824,.451,12.927),2.395,g[4],4)
    b.front((0,-4.579,20.824),(59.936,.519,12.056),2.136,ink[1],4)
    b.front((0,-4.852,20.824),(59.218,.154,11.316),2.041,ink[3],4)
    for s in (-1,1):
        x=26.386*s
        b.bore((x,-4.802,20.827),(x,-5.131,20.827),2.896,ink[2],18,2.714)
        star=[]
        for j in range(8):
            a=tau*j/8
            r=1 if not j%2 else .326
            star.append((x+2.196*cos(a)*r,20.819+2.753*sin(a)*r))
        b.relief(star,-5.109,.366,c.gold[5])
        b.bore((x,-5.43,20.827),(x,-5.649,20.827),.508,c.cream,8)
        for z in (15.996,25.645):
            for dx in (21.599,9.815):
                b.bore((dx*s,-4.721,z),(dx*s,-5.122,z),.244,g[4],8,.181)
        for z in (16.243,25.418):
            b.box(s*15.816,-4.941,z,10.595,.116,.118,g[3])
    w=min(8.626,46.445/len(name))
    thick=min(.668,w*.088)
    channels(b,name,w,20.819,6.479,
             [(-4.88,thick+.134,wood[1]),(-5.211,thick,c.wool[6])])
    b.finish()


signs=[("TRAIL KIT",c.juniper,c.walnut),("SUPPLIES",c.red,c.walnut),
       ("TACKLE",c.sky,c.oak),("ITEMS",c.iris,c.ash)]
for name,ink,wood in signs:
    shingle(name,ink,wood)

export(MODELS/"northstar_furnishings"/"directory.glb")
parts=[]
for i,(name,_,_) in enumerate(signs):
    x=67*(i%2-.5)
    z=23*(1-i//2)
    parts.append((name,x,-.012*(i//2),z))
for x in range(-4,5):
    parts.append(("Wainscot",x*16,0,0))
    parts.append(("Wainscot",x*16,0,31.242))

room_studio(scene,source,studio,c,"directory",parts,camera=(11,-183,63),focus=(0,-3,32.822),
            lens=46,back=9,depth=56,wall=45,width=1472,height=586,
            references={"retailwall":["Wainscot"]})
