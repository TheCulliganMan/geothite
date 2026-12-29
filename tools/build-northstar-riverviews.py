"""Riveted lift spans, bridge houses and river arches at window scale."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_windows import openings


def lift(b):
    c=b.c
    r=b.r
    n=b.n
    blue=c.iron
    z=14.672
    height=8.476+.226*b.v
    reach=[0,4.719,8.743,14.429,21.86,18.467][n]
    y=1.819
    rail=.183 if n>1 else .131
    # Four crossed legs per tower, each with an outboard weight and cap.
    for s in (-1,1):
        x=s*reach
        b.box(x,2.042,12.672,3.083,1.625,3.121,c.ash[3])
        b.box(x,1.962,13.866,3.691,1.717,.648,c.iron[4])
        b.box(x,1.648,13.374,2.921,.832,.286,c.walnut[3])
        for d in (-1,1):
            a=x+d*1.212
            b.bore((a,y,13.817),(x+d*.943,y,z+height),rail*1.64,blue[2],6)
            b.box(a,1.723,z+height-.377,.819,.77,.41,blue[5])
        for i in range(3):
            m=x-1.166+.089*i
            d=x+1.166-.089*i
            low=z-.556+height*i/3
            high=low+height/3
            b.bore((m,y,low),(d-.081,y,high),rail,blue[3],5)
            b.bore((m+.081,y,high),(d,y,low),rail,blue[4],5)
        b.box(x,1.699,z+height,3.367,1.278,.751,c.sky[1])
        b.box(x-s*.222,1.533,z+height+.884,1.724,1.268,1.282,c.iron[4])
        b.box(x-s*.222,1.446,z+height+1.592,2.081,1.414,.334,c.gold[3])
        b.bore((x,1.624,z+height-.131),(x,.96,z+height-.131),.563,c.iron[1],9)
        b.bore((x,1.112,z+height-.131),(x,.782,z+height-.131),.331,c.gold[4],9)
        if n>=2:
            b.bend([(x+1.683*s,1.771,z+.548),(x+1.632*s,1.771,z+height*.911),
                    (x,1.431,z+height)],.104,c.iron[3],6)
            b.box(x+1.727*s,1.721,z+3.368,.657,.684,2.891,c.sky[2])
    deck=z+(.771 if b.v==1 else .164)
    b.box(0,1.524,deck,2*reach+.227,.656,.721,blue[1])
    b.box(0,1.123,deck+.16,2*reach+.272,.331,.158,c.ivory[4])
    above=z+height-1.716
    b.box(0,1.549,above,2*reach,.533,.681,c.iron[2])
    b.box(0,1.531,above+1.442,2*reach,.618,.368,c.iron[4])
    count=max(3,round(reach/2.131))
    for j in range(count):
        start=-reach+j*2*reach/count
        mid=start+reach/count
        end=start+reach*2/count
        b.bend([(start,1.627,above+.243),(mid,1.632,above+1.453),
                (end,1.627,above+.241)],.151,c.iron[3],5)
        b.bore((mid,1.786,deck+.254),(mid,1.786,deck+.784),.133,c.iron[1],5)
    if n>=2:
        for s in (-1,1):
            b.bend([(s*(reach-1.14),1.442,z+height-.294),(s*(reach-1.849),1.311,above-.313),
                    (s*(reach-2.061),1.318,deck+.63)],.116,c.iron[3],5)
            b.box((reach-2.061)*s,1.201,deck+.681,.656,.504,.583,c.gold[4])
            b.front((s*reach,1.024,11.441),(6.553,.216,.253),.109,c.water[6])
        b.box(0,1.639,deck+.766,reach*1.921,.235,.112,c.iron[1])
        b.box(-reach*.61,1.271,deck+1.163,3.161,.993,1.528,c.iron[3])
        b.box(-reach*.61,.791,deck+1.241,1.973,.369,.913,c.cream)
        b.box(-reach*.61,1.062,deck+2.099,3.428,1.539,.441,c.plum[3])
    for d in (-1,1):
        left=(reach+r)*.5
        b.box(left*d,1.379,z,r-reach,.949,.91,blue[2])
        b.box(left*d,1.367,z+.442,r-reach,1.063,.197,c.ivory[4])
        if n>1:
            b.pine((r-1.912)*d,.954,10.794,6.073,c.juniper)
            b.pine((r-3.873)*d,.521,10.312,4.49,c.juniper)


def arches(b):
    c=b.c
    r=b.r
    # Keep the opening over the painted current. The top bricks are
    # extruded separately to leave a true dark reveal inside each vault.
    n=b.n
    ink=[c.ash,c.walnut,c.sky][b.v]
    for i in range(n):
        x=-r+8+16*i
        for j in range(13):
            t=j*pi/13
            u=(j+1)*pi/13
            b.scene([(x+8*cos(t),18.526),(x+8*cos(u),18.526),
                     (x+8*cos(u),11.701+5.824*sin(u)),(x+8*cos(t),11.701+5.824*sin(t))],
                    2.284,ink[2],.916)
            t+=.005
            u-=.005
            b.scene([(x+a*cos(k),11.701+h*sin(k)) for a,h,k in
                    [(7.979,5.713,t),(7.979,5.713,u),(6.713,4.728,u),(6.713,4.728,t)]],
                    2.311,ink[4+j%2],1.146)
        b.box(x,1.751,18.741,15.996,1.307,.618,c.oak[4])
        b.box(x,1.749,19.843,15.999,.437,.238,c.iron[2])
        for j in range(5):
            b.box(x-6.411+j*3.216,1.606,19.354,.192,.363,1.248,c.iron[3])
        for s in (-1,1):
            b.box(x+s*7.354,1.719,11.062,1.291,1.786,1.917,ink[3])
            b.box(x+s*7.197,1.481,11.681,1.596,1.793,.571,ink[5])
    for j in range(4):
        b.pine((r-2.211-j*2.021)*(-1 if b.v else 1),1.134-.138*j,
               9.571,10.418-1.581*j,c.juniper)
    if b.v:
        x=-7.59 if b.n%2==0 else -1.632
        b.front((x,1.071,20.129),(7.206,.673,2.061),.371,c.plum[3])
        b.front((x,1.164,21.209),(7.398,.733,.429),.188,c.iron[3])
        for j in range(4):
            b.box(x+(j-1.5)*1.507,.711,20.322,1.161,.176,.899,c.cream if j%3 else c.sky[2])
        for d in (-1,1):
            b.bore((x+2.041*d,.651,19.073),(x+2.041*d,.343,19.073),.379,c.iron[1],8)


def draw(b):
    if b.kind=="lift":
        sun=0 if b.n%2 else -4.329
    else:
        sun=0 if b.n%2 else 8.63
    b.horizon(sun)
    b.hills()
    b.waves(15.603)
    if b.kind=="lift":
        lift(b)
    else:
        arches(b)


openings("Bridge windows",["lift","river"],draw,
         [[("liftView5x1","North"),("liftView2x2","North")],
          [("riverView3x0","Heritage"),("riverView4x2","Prairie")]],"riverviews")
