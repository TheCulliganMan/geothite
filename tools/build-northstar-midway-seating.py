"""Park castings and drinking fountains sized to the Fair's walkable half-blocks."""

from math import cos, pi, sin, tau
from pathlib import Path
import sys

import bpy
from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_art import MODELS, SOURCE, begin, export
from northstar_districts import District
from northstar_farmstead import star
from northstar_housewares import HousePaint, Joinery, Y, Z


def park_bench(m):
    b=Joinery("Bench",m.c)
    # Rolled cast iron frames with a pair of curled feet and bolted arm rests.
    for x in (3.017,28.983):
        for y,sign in ((3.286,-1),(12.714,1)):
            b.eased((x,y,0.42),(2.537,2.443,.84),.29,m.tin[2],n=1)
            b.bend([(x,y,.53),(x,y-sign*.743,1.84),(x,8.+sign*2.42,4.84),
                    (x,8.+sign*2.24,6.01)],.674,m.sage[2],sides=6)
        b.eased((x,8.,5.619),(1.35,12.531,1.137),.32,m.tin[2],n=1)
        b.bore((x,11.47,4.114),(x,14.064,13.99),.599,m.sage[2],7)
        b.bore((x,13.183,10.283),(x,13.524,11.53),.779,m.gold[4],7)
        b.bend([(x,12.964,10.42),(x,8.443,10.774),(x,4.746,10.673),
                (x,3.242,9.863),(x,3.014,8.727),(x,3.911,7.891),
                (x,5.216,8.261),(x,5.362,8.991)],.424,m.sage[3],sides=6)
        b.bore((x,5.779,6.524),(x,4.583,10.493),.347,m.gold[3],6)
        b.eased((x,8.21,10.853),(1.592,7.985,.747),.264,m.sand[5],n=1)
    for j in range(5):
        y=3.058+j*2.072
        b.eased((16.,y,6.481),(29.941,1.874,.886),.207,m.sand[3+j%2],n=1)
        for x in (3.017,28.983):
            b.bore((x,y,6.87),(x,y,7.012),.218,m.gold[4],6)
    for j in range(3):
        z=8.197+j*2.258
        y=11.57+j*.623
        b.front((16.,y,z),(30.462,1.157,2.037),.437,m.sage[3+j%2],n=2)
    b.eased((16.,13.141,13.961),(30.793,1.372,.884),.299,m.sand[5],n=1)
    # Diamond medallion and inlaid gold line on the central back slat.
    b.box(16.,11.551,10.464,29.154,.199,.214,m.gold[4])
    b.lathe((16.,12.415,10.587),[(.21,3.007,m.sage[2]),(1.041,3.075,m.sage[2]),
             (1.342,2.816,m.gold[3]),(1.591,2.553,m.sage[1])],n=8,axis=-Y)
    star(b,(16.,10.744,10.587),2.243,m.gold)
    b.finish()


def picnic(m):
    b=Joinery("Picnic",m.c)
    for x in (4.17,27.83):
        for sign in (-1,1):
            b.bore((x,8.+sign*4.381,.417),(x,8.-sign*1.74,10.11),.688,m.sage[2],7)
            b.bore((x,8.+sign*5.26,.682),(x,8.+sign*5.26,5.277),.529,m.sage[2],7)
            b.eased((x,8.+sign*4.381,.431),(1.841,3.277,.862),.241,m.tin[2],n=1)
        b.eased((x,8.,4.676),(1.179,14.124,1.056),.17,m.sage[3],n=1)
        b.eased((x,8.,10.046),(1.622,7.654,1.07),.223,m.sage[3],n=1)
    for y in (1.881,14.119):
        b.eased((16.,y,5.441),(30.138,2.582,.932),.261,m.sand[4],n=1)
    for j in range(4):
        b.eased((16.,5.023+1.982*j,10.951),(30.429,1.814,1.012),.224,m.sand[5-j%2],n=1)
    # A half-width parasol shades the lunch basket. The canonically empty
    # south walking area remains clear, even at the scalloped valance.
    p=Vector((10.062,8.,27.438))
    b.bore(p-Z*17.322,p+Z*1.023,.379,m.tin[4],7)
    for j in range(12):
        a,q=j*tau/12,(j+1)*tau/12
        u,v=[p+Vector((cos(t)*7.511,sin(t)*7.511,-3.864)) for t in (a,q)]
        ink=(m.red if j%2 else m.milk)[4+j%3]
        b.prism([p,u,v],Z*.318,ink)
        b.panel([u,(u+v)*.5-Z*1.479,v],ink)
        b.bore(p-Z*1.58,(u+v)*.5,.116,m.gold[3],5)
    b.bore(p,p+Z*1.115,.512,m.gold[4],7)
    for j in range(4):
        b.eased((22.162,8.,11.913+j*.838),(6.433+.26*j,4.386,.856),
                .38,m.sand[2+j%2],n=1)
    for x in (20.251,24.073):
        b.bend([(x,8.+2.226*cos(i*pi/8),14.54+2.724*sin(i*pi/8))
                for i in range(9)],.211,m.tin[2],sides=5)
    b.finish()


def bubbler(m):
    b=Joinery("Pedestal",m.c)
    c=Vector((8.,8.,0.))
    b.lathe(c,[(0.,7.26,m.ledge[1]),(.51,7.287,m.ledge[3]),(.887,6.834,m.ledge[4]),
               (1.052,5.12,m.ledge[5]),(1.952,4.993,m.sage[1]),(2.67,3.673,m.sage[3]),
               (3.15,3.74,m.gold[3]),(3.477,3.138,m.sage[2]),(7.424,2.471,m.sage[3]),
               (8.272,3.216,m.gold[3]),(9.038,3.146,m.sage[2]),(9.641,5.344,m.sage[4]),
               (11.113,6.787,m.sage[2]),(11.896,6.857,m.gold[4]),(11.932,5.84,m.gold[5]),
               (10.946,5.214,m.tin[3]),(10.121,2.52,m.tin[4])],n=20)
    for j in range(10):
        a=tau*j/10.
        v=Vector((cos(a),sin(a),0.))
        b.bore(c+v*3.077+Z*3.091,c+v*2.416+Z*7.667,.292,m.sage[5],sides=5)
        b.bore(c+v*6.178+Z*.741,c+v*6.178+Z*1.016,.257,m.gold[3],sides=6)
    b.hoop(c+Z*11.812,6.448,.499,m.gold[5],n=20,sides=6)
    b.front((8.,4.878,5.627),(4.129,.965,4.594),.896,m.sage[2],n=2)
    star(b,(8.,4.302,5.64),2.11,m.gold)
    b.bend([(8.,13.416,10.783),(8.,13.416,13.221),(8.,12.869,13.844),
            (8.,12.133,13.951),(8.,11.381,13.587)],.692,m.tin[4],sides=9)
    b.bore((8.,12.11,13.929),(8.,11.293,13.576),.837,m.gold[4],9)
    b.finish()
    bowl=Joinery("Bowl",m.c)
    bowl.lathe(c,[(10.677,4.96,m.pane[2]),(11.431,5.417,m.pane[4])],n=20)
    bowl.finish()
    jet=Joinery("Thread",m.c)
    jet.bend([(8.,11.293-6.36*i/14,13.576+5.691*i/14-7.979*(i/14)**2)
              for i in range(15)],.276,m.sea,sides=6)
    jet.hoop((8.,4.933,11.48),1.274,.139,m.sea,n=12,sides=5)
    jet.finish()


def build():
    begin("On the Midway | State Fairgrounds")
    m=District(HousePaint())
    m.gold=m.c.gold
    park_bench(m)
    picnic(m)
    bubbler(m)
    export(MODELS / "northstar_furnishings" / "midwayseats.glb")
    bpy.context.preferences.filepaths.save_version=0
    bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE / "midwayseats.blend"),compress=True)


if __name__=="__main__":
    build()
