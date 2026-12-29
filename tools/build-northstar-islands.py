"""Rounded demonstration islands, scalloped cubbies and brass floor numbers."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Arcade floors • Merchandise islands")
c=HousePaint()


def island():
    b=Joinery("Island",c)
    j,g,w=c.juniper,c.gold,c.walnut
    # A single rounded valance wraps the whole 32 by 32 display.
    b.eased((0,0,.751),(26.875,24.683,1.497),3.478,w[1])
    b.eased((0,0,1.568),(29.676,27.374,1.023),3.512,g[3])
    b.eased((0,0,3.968),(29.114,26.953,4.573),3.082,j[2])
    for s in [-1,1]:
        for i in range(5):
            x=(i-2)*4.378
            b.front((x,s*13.528,4.182),(4.112,.425,3.79),.48,j[4])
            b.front((x,s*13.706,4.169),(3.751,.267,3.279),.515,j[3])
            b.bore((x,s*13.666,4.631),(x,s*14.241,4.631),.39,g[5],10)
            y=(i-2)*3.948
            b.eased((s*14.616,y,4.027),(.604,3.701,3.963),.236,w[3])
            b.eased((s*14.874,y,4.028),(.283,3.184,3.189),.127,w[4])
        for t in [-1,1]:
            b.lathe((12.83*s,11.686*t,1.191),[(0,1.811,g[2]),(.443,2.099,g[4]),
                    (.987,1.996,g[3]),(1.385,1.505,w[4]),(4.096,1.505,w[3]),
                    (4.569,2.034,g[3]),(4.981,2.034,g[5])],12)
    b.eased((0,0,6.206),(31.122,28.944,.684),3.787,w[2])
    b.eased((0,0,6.515),(31.248,29.126,.381),3.814,g[5])
    b.eased((0,0,7.014),(30.94,28.85,.775),3.103,c.oak[4])
    b.eased((0,0,7.401),(29.471,27.396,.247),2.732,c.oak[5])
    b.eased((0,6.732,8.879),(27.943,13.275,2.731),2.556,w[3])
    b.eased((0,6.732,10.211),(28.157,13.222,.44),2.693,g[4])
    b.eased((0,6.732,10.421),(27.887,13.204,.527),2.657,c.oak[4])
    for x in (-6.988,6.988):
        for y,z in [(-6.666,7.524),(6.719,10.681)]:
            b.lathe((x,y,z),[(0,5.877,w[2]),(.286,5.941,g[4]),(.451,5.591,j[2]),
                            (.557,5.285,j[3])],24)
    b.finish()


def number(level,ink):
    b=Joinery(f"Level{level}",c)
    b.eased((0,0,.364),(6.971,3.438,.728),.531,c.walnut[4])
    b.bore((0,.175,.504),(0,.175,9.044),.301,c.gold[3])
    b.front((0,0,9.276),(7.185,1.261,7.626),.936,c.gold[5])
    b.front((0,-.553,9.276),(6.547,.483,7.037),.794,ink[2])
    b.front((0,.498,9.276),(6.453,.512,6.982),.747,ink[3])
    for x in (-2.609,2.609):
        b.knob((x,-.752,9.329),.274)
    path=[[(0,-2.167),(0,2.167),(-1.163,1.453)],
          [(-1.424,1.242),(-.969,2.093),(.691,2.106),(1.323,1.471),(1.184,.401),(-1.41,-2.098),(1.538,-2.098)],
          [(-1.397,2.122),(1.366,2.122),(-.183,.169),(1.132,-.193),(1.394,-1.36),(.637,-2.122),(-.951,-2.122),(-1.471,-1.746)],
          [(1.826,-.576),(-1.616,-.576),(.616,2.123),(.816,2.123),(.816,-2.237)],
          [(1.42,2.149),(-1.251,2.149),(-1.251,.337),(.867,.337),(1.388,-.286),(1.388,-1.544),
           (.764,-2.13),(-1.362,-2.13)]][level-1]
    for s in [-1,1]:
        b.bend([(x*s,-.882*s,9.339+z) for x,z in path],.363,c.cream,8)
    b.finish()


island()
for i,ink in enumerate([c.sky,c.teal,c.iris,c.leaf,c.plum]):
    number(i+1,ink)
export(MODELS/"northstar_furnishings"/"islands.glb")
pos=[]
for i,items in enumerate([("mplsBallPair","storePack","cord","mplsMist"),
                          ("vials","firstAid","medicine","storeFlasks"),
                          ("magnets","mplsCarbon","storeChest","toolbox"),
                          ("Balance","Mortar","Vitamins","storePreserves"),
                          ("discs","mplsCases","storeLetters","mplsCases")]):
    x,y=(i%3-1)*39+(19 if i>=3 else 0),18-42*(i//3)
    pos.extend([("Island",x,y,0),(f"Level{i+1}",x,y+.171,7.558)])
    for j,name in enumerate(items):
        pos.append((name,x+(-6.988 if j%2==0 else 6.988),y+(6.719 if j<2 else -6.666),
                    11.252 if j<2 else 8.097,.126 if j%2 else -.126,.796 if j<2 else .739))
room_studio(scene,source,studio,c,"islands",pos,camera=(27,-152,128),focus=(0,-2,9.182),
            lens=48,depth=112,back=47,wall=65, references={
                "drygoods":["storeFlasks","storeChest","storeLetters","storePack"],
                "portage":["cord","toolbox"],"specials":["magnets","discs"],
                "provisions":["storePreserves"],"chemist":["vials","Vitamins","Mortar","firstAid","medicine"],
                "merchants":["Balance","mplsCases","mplsBallPair","mplsMist","mplsCarbon"]})
