"""Sewn sails, the harbor light and a frozen bay."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_windows import openings


def sloop(b,x,h,s,color):
    c=b.c
    def p(a,z):
        return x+s*a,h+s*z
    b.scene([p(-6,.836),p(5.731,.941),p(3.748,-.617),p(-4.333,-.62)],1.267,c.iron[1],.434)
    b.scene([p(-5.792,.531),p(5.487,.593),p(4.894,.111),p(-5.309,.104)],.792,color[4])
    b.box(x,1.119,h+s*5.729,.231*s,.261,9.733*s,c.walnut[2])
    b.scene([p(.416,1.428),p(.416,9.768),p(5.124,1.994)],1.297,c.ivory[6])
    b.scene([p(.416,2.117),p(.416,9.768),p(1.495,5.361),p(1.936,2.043)],1.11,c.wool[4])
    b.scene([p(-.392,1.718),p(-.392,8.171),p(-4.746,2.119)],1.187,color[4])
    b.scene([p(-.392,3.698),p(-.392,4.471),p(-3.019,4.452),p(-3.621,3.667)],.965,color[6])
    b.scene([p(.161,10.392),p(.161,9.79),p(2.371,10.099)],1.271,c.plum[3])
    b.front((x,.581,h-1.076*s),(8.131*s,.278,.371),.162,c.water[2])
    b.front((x-1.963*s,.401,h-1.531*s),(5.163*s,.167,.246),.116,c.glint)


def beacon(b,x,base):
    c=b.c
    b.scene([(x-1.553,base),(x-.939,base+6.961),(x+.903,base+6.961),(x+1.552,base)],
            2.438,c.ivory[5],.62)
    b.box(x,1.74,base+3.903,2.464,.433,1.368,c.plum[3])
    b.box(x,1.546,base+6.585,3.116,1.073,.457,c.iron[2])
    b.box(x,1.789,base+7.439,1.946,.854,1.311,c.sun_disk)
    b.scene([(x-1.477,base+8.034),(x+.179,base+9.214),(x+1.477,base+8.034)],
            2.476,c.plum[3],1.246)


def draw(b):
    sun=(8-b.r if b.v else b.r-8) if b.n>2 else (8 if b.v else -8)
    if b.n==4:
        sun=8 if b.v else -8
    b.horizon(sun)
    b.hills()
    ice=b.kind=="ice"
    b.waves(15.612,ice)
    c=b.c
    s=-1 if b.v==0 else 1
    x=b.r
    if b.n>2:
        coast=[(x,10.148),(x-11.731,13.357),(x-10.119,14.694),
               (x-7.342,14.556),(x-3.824,15.725),(x,15.625)]
        b.scene([(s*a,z) for a,z in coast],2.277,c.sky[2] if ice else c.juniper[2],.35)
        if not ice:
            beacon(b,s*(x-7.614),14.426)
        for j in range(3):
            b.pine(s*(x-1.75-j*1.33),1.463-j*.137,13.792,6.023-.785*j,c.juniper)
    if ice:
        for i,ink in enumerate((c.red,c.teal)):
            u=-1.411+i*13.781
            b.box(u,1.815,15.126,7.478,1.434,4.616,ink[3])
            b.scene([(u-4.211,16.972),(u-.464,19.826),(u+4.184,16.972)],1.614,c.ivory[5],.891)
            b.box(u+.33,.894,14.359,2.245,.263,3.311,c.walnut[2])
            b.box(u-2.464,.878,15.819,1.484,.326,1.337,c.cream)
            b.box(u+2.346,1.661,18.941,1.129,.865,2.954,c.iron[3])
            b.front((u-1.427,.517,12.732),(11.515,.263,.562),.246,c.ivory[5])
        for j in range(4):
            b.pine(-21.7+j*3.014,2.156-j*.25,12.43,7.111+1.951*cos(3.55*j),c.far)
        return
    center=b.r-8-16*((b.n-1)//2+b.v*(b.n%2==0))
    sloop(b,center,13.582,.981,c.plum if b.v else c.teal)
    if b.n>3:
        other= -s*(b.r-8)
        sloop(b,other,15.240,.591,c.sun)
    # Low reeds and an angled bit of pier at the shore.
    start=-s*(x-1.284)
    b.box(start+s*2.816,.551,10.581,7.612,.583,.981,c.oak[3])
    for j in range(3):
        a=start+s*2.501*j
        b.box(a,.226,11.249,1.018,.654,3.671,c.walnut[3])
        b.box(a,.213,12.911,1.058,.754,.447,c.oak[5])


openings("Lake and ice",["lake","ice"],draw,
         [[("lakeView4x0","North"),("lakeView2x1","Heritage")],
          [("lakeView3x1","Prairie"),("iceView3x0","North")]],"lakeviews")
