"""Prairie furrows, tree lines and a gentle woodland stream."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_windows import openings


def meadow(b):
    r=b.r
    c=b.c
    for j in range(3):
        pts=[]
        for i in range(4*b.n+1):
            x=i*4-r
            z=16.683-j*1.916+(.691+.245*j)*cos(x*.131+3*j+.727*b.v)
            pts.append((x,z))
        ink=[c.leaf[3],c.sun[5],c.leaf[4]] if b.kind=="field" else [c.juniper[3],c.leaf[2],c.leaf[3]]
        b.band(pts,3.934-j*.352,ink[j])


def barn(b,x):
    c=b.c
    b.box(x,2.713,16.831,8.437,1.684,5.276,c.plum[3])
    b.box(x-5.641,2.709,18.273,2.317,1.262,8.318,c.ivory[4])
    b.scene([(x-7.057,22.227),(x-5.729,23.778),(x-4.127,22.227)],3.291,c.iron[2],1.292)
    b.scene([(x-4.777,18.519),(x-3.348,21.112),(x,23.138),
             (x+3.357,21.219),(x+4.782,18.519)],2.238,c.red[4],.682)
    b.bend([(x-4.866,1.518,18.413),(x-3.439,1.512,21.213),(x,1.51,23.27),
            (x+3.474,1.513,21.21),(x+4.792,1.519,18.481)],.347,c.iron[2],6)
    b.front((x,1.719,16.386),(3.718,.534,4.293),.134,c.ash[2])
    for s in (-1,1):
        b.bore((x-1.84*s,1.372,14.48),(x+1.84*s,1.37,18.364),.151,c.ivory[5],6)
        b.box(x+1.793*s,1.346,16.345,.214,.243,4.332,c.ivory[5])
        b.box(x+3.172*s,1.747,17.578,1.262,.491,1.291,c.sky[1])
    b.box(x,1.389,20.412,1.814,.414,1.872,c.ivory[5])
    b.box(x,1.148,20.446,1.308,.297,1.071,c.iron[1])


def mill(b,x):
    c=b.c
    for s in [-1,1]:
        b.bore((x+s*1.941,2.901,14.819),(x+s*.393,2.915,21.704),.193,c.iron[2],6)
        b.bore((x+s*1.628,2.773,16.318),(x-s*.778,2.771,19.387),.136,c.iron[3],5)
    b.front((x,2.517,19.941),(2.673,.472,.549),.139,c.iron[2])
    for j in range(9):
        u=tau*j/9+.423*b.v
        vane=[(x+cos(u+a)*r,21.773+sin(u+a)*r) for r,a in
              [(1.161,-.093),(3.217,-.298),(3.439,.061),(1.183,.117)]]
        b.scene(vane,2.315,c.ivory[5-j%2],.287)
        b.bore((x,2.481,21.773),(vane[1][0],2.432,vane[1][1]),.132,c.iron[2],5)
    b.disk(x,21.773,.671,c.red[4],1.984)


def field(b):
    c=b.c
    x=b.mid if b.v else b.mid-16
    if b.n==3:
        x=b.mid
    barn(b,x)
    mill(b,x+16 if x+16<b.r else x-16)
    for j in range(b.n*2):
        v=j*8-b.r+3.764
        u=x+(v-x)*.346
        b.scene([(v-2.413,9.621),(u-.203,13.916),(u+.224,13.938),(v+3.776,9.621)],
                1.154-.004*j,c.sun[4] if b.v==1 else c.leaf[3])
    for s in (-1,1):
        for k in range(3):
            b.pine((b.r-2.349-2.762*k)*s,1.676-.291*k,12.33+k*.617,
                   4.161+sin(k*5.261+s)*1.812,c.juniper)
        for k in range(4):
            u=s*(b.r-1.332-k*3.166)
            b.box(u,.681,11.371,.386,.251,2.416,c.walnut[2])
        for k in range(2):
            b.box(s*(b.r-6.174),.48,11.273+.864*k,11.196,.217,.331,c.oak[4])


def wood(b):
    c=b.c
    x=b.mid if b.v or b.n%2 else b.mid-16
    for j in range(3*b.n):
        u=-b.r+2.587+j*5.317
        b.pine(u,4.302-j%3*.082,16.248+.55*sin(1.254*u),3.148+.816*cos(1.888*u),c.far)
    banks=[(16.352,-.031,.512),(15.141,1.552,1.277),(14.673,-.236,1.715),
           (13.694,-2.681,2.614),(12.172,-1.816,3.392),(11.817,.848,5.285),
           (10.729,1.686,6.043),(9.586,1.348,6.58)]
    for j in range(len(banks)-1):
        path=[]
        for k,s in [(j,-1),(j,1),(j+1,1),(j+1,-1)]:
            z,u,d=banks[k]
            path.append((x+u+d*s,z))
        b.scene(path,2.942-j*.094,c.water[6-j%3])
        z,u,d=banks[j]
        b.front((x+u,2.149,z-.171),(d*.824,.253,.122),.05,c.glint,n=2)
    for j in range(b.n*5):
        u=-b.r+1.852+j*3.147
        if abs(u-x)<3.793:
            continue
        h=(6.511+4.163*cos(1.832*j+b.v)+2.137*(j%2))
        h=min(h,(b.r-abs(u))*5.469)
        z=12.382+.613*(j%3)
        b.pine(u,2.317-.511*(j%3),z,h,c.leaf if j%4==2 else c.juniper)
    if b.n>1:
        b.front((x-.632,1.813,14.391),(10.478,.656,.652),.163,c.oak[4])
        for k in range(5):
            t=x-5.181+2.29*k
            b.box(t,1.344,15.029,.336,.481,2.173,c.walnut[2])
        b.front((x-.632,1.157,15.841),(10.198,.314,.326),.121,c.oak[5])
        for t in (x-4.695,x+3.36):
            b.box(t,1.56,13.713,.773,.61,1.288,c.walnut[1])
    for s in [-1,1]:
        for j in range(3):
            b.pine((b.r-1.662-1.73*j)*s,1.098-j*.234,9.732,
                   (3.184-j*.57)*(1.126 if b.n==1 else 2.776),c.juniper)


def draw(b):
    b.horizon()
    b.hills(17.689)
    meadow(b)
    if b.kind=="field":
        field(b)
    else:
        wood(b)


openings("Meadow and woodland",["field","wood"],draw,[
    [("fieldView4x1","Prairie"),("woodView3x0","Prairie")],
    [("woodView4x1","Prairie"),("fieldView3x0","Prairie")],
],"landviews")
