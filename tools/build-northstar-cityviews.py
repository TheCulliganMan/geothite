"""High rises, a capitol dome and the footlights of a velvet stage."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_windows import openings


def skyline(b):
    c=b.c
    r=b.r
    for i in range(3*b.n):
        x=-r+2.69+i*5.332
        h=8.698+1.448*sin(2.751*i+1.986*b.v)+2.662*cos(i+4.123*b.v)
        b.box(x,4.323,9.713+h*.5,5.34,.461,h,c.far[2+i%3])
        if i%2:
            b.box(x,4.434,9.713+h,2.984,.441,1.972,c.far[2+i%3])
    for i in range(2*b.n):
        x=-r+4+8*i+1.019*cos(i*3.416)
        t=15.624+1.491*sin(i*17.31+b.v)
        h=t-9.573
        w=6.193-sin(2.314*i+b.v)
        y=3.763-.456*(i%2)
        pal=[c.iris,c.sky,c.ash,c.juniper][(i+b.v)%4]
        b.box(x,y,9.59+h*.5,w,.577,h,pal[2])
        b.box(x,y-.16,t-.241,w+.334,.627,.617,pal[3])
        b.box(x+.782,y,t+.361,1.282,.449,.823,pal[2])
        for k in range(3):
            for j in range(2):
                lit=(i*17+k*7+3*b.v+j*5)%9
                ink=c.cream if lit<(5 if b.dusk else 2) else c.far[3+lit%2]
                b.box(x+(k-1)*w*.298,y-.373,t-1.721-j*1.578,w*.137,.174,.864,ink)


def tower(b,x,w,h,kind,y=2.617):
    c=b.c
    base=9.552
    t=base+h
    ink=[c.sky,c.iris,c.far,c.teal][kind]
    b.box(x,y,base+.5*h,w,.992,h,ink[1])
    b.box(x-.364*w,y-.452,base+.5*h,w*.272,.681,h,ink[3])
    for j in range(4):
        p=x+(j-1.301)*w*.187
        b.box(p,y-.488,base+.5*h,w*.056,.309,h,ink[3])
        for i in range(int(h/1.793)):
            room=(i*17+j*5+kind*3+i*j+int(x))%13
            if b.dusk:
                win=c.sun_disk if room<5 else c.glint if room<8 else c.far[2]
            else:
                win=c.far[3+i%2] if room<7 else c.glint
            b.box(p+.101*w,y-.512,t-1.042-1.793*i,w*.112,.086,1.039,win)
    if kind==0:
        for j in range(3):
            b.box(x,y,t+.432+j*.741,w*(.84-.217*j),.864,.948,ink[2+j%2])
        b.bore((x,y,t+2.41),(x,y,t+4.845),.172,c.iron[1],6,.068)
        b.disk(x,t+4.764,.211,c.berry,y-.416)
    elif kind==1:
        b.scene([(x-w*.5,t-.084),(x+w*.492,t-.084),(x+.201*w,t+2.358)],y+.43,ink[3],.961)
        b.box(x,y-.491,t-.212,w+.092,.587,.378,c.lit if b.dusk else c.gold[4])
    else:
        b.box(x,y,t+.27,w+.48,1.118,.557,ink[2])
        b.box(x,y,t+.762,w*.66,.582,.719,ink[1])


def capitol(b):
    x=7.4 if b.v==0 else -7.4
    c=b.c
    for s in [-1,1]:
        u=x+13.329*s
        b.box(u,2.248,12.197,13.527,1.191,5.462,c.ivory[2])
        b.box(u,2.114,14.951,13.93,1.431,.641,c.paper[3])
        for j in range(-3,4):
            b.box(u+1.839*j,1.588,12.251,.814,.266,3.612,c.far[1] if j%2 else c.far[2])
        b.scene([(u-7.111,15.251),(u-5.469,16.546),(u+5.474,16.546),
                 (u+7.028,15.251)],2.764,c.teal[3],1.364)
    b.box(x,2.33,13.642,12.856,1.697,8.209,c.ivory[4])
    b.box(x,2.096,18.131,13.71,2.092,1.013,c.paper[4])
    for k in range(-4,5):
        b.box(x+1.271*k,1.398,16.401,.644,.519,2.939,c.far[2])
    for j in range(12):
        u=j*pi/12
        v=(j+1)*pi/12
        b.scene([(x,18.444),(x+6.137*cos(u),18.452+4.373*sin(u)),
                 (x+6.137*cos(v),18.452+4.373*sin(v))],2.851,c.ivory[2+j//3],1.736)
    for s in [-1,1]:
        for k in (1,2):
            b.bend([(x+s*k*2.737*cos(j*pi/14),1.057,18.622+4.197*sin(j*pi/14))
                    for j in range(8)],.084,c.gold[4],5)
    b.box(x,2.122,23.282,1.638,.817,1.521,c.ivory[4])
    b.disk(x,24.178,.841,c.gold[5],2.444)
    b.bore((x,2.527,24.763),(x,2.527,26.183),.16,c.gold[3],6,.067)
    b.box(x,1.428,11.581,13.772,1.277,4.015,c.far[1])
    for k in range(6):
        u=x+(k-2.5)*2.71
        b.bore((u,.612,9.626),(u,.612,13.364),.521,c.ivory[4],8,.45)
        b.box(u,.619,13.328,1.323,1.044,.492,c.ivory[5])
    b.box(x,.861,13.949,15.747,1.443,.912,c.ivory[5])
    b.scene([(x-8.168,14.293),(x,17.438),(x+8.168,14.293)],1.359,c.ivory[3],1.245)
    b.bend([(x-8.206,.178,14.351),(x,.141,17.484),(x+8.206,.178,14.351)],.291,c.gold[4],6)
    b.disk(x,15.614,.819,c.gold[5],.249)


def stage(b):
    c=b.c
    pal=[c.red,c.iris,c.teal][b.v]
    b.box(0,6.232,18.394,b.width,.724,18.371,pal[0])
    for i in range(24):
        x=i*2.666-30.658
        b.bore((x,4.151,9.861),(x,5.138,27.221),1.426,pal[2+(i%3)//2],9,1.272)
        b.box(x,3.681,10.372,2.628,5.443,1.612,c.walnut[3+i%2])
    for i in range(4):
        x=-24+i*16
        pts=[(x-8+2*j,24.013-.958*sin(pi*j/8)) for j in range(9)]
        b.scene(pts+[(x+8,27.224),(x-8,27.224)],3.317,pal[4],.731)
        b.bend([(u,2.462,z) for u,z in pts],.229,c.gold[5],5)
        z=19.324-1.841*(i%2)
        path=[]
        for j in range(8):
            a=tau*j/8
            f=1.014 if j%2 else 2.695
            path.append((x+cos(a)*f, z+sin(a)*f*1.297))
        b.scene(path,2.716,c.gold[4],.682)
        b.scene([(x+.681*(u-x),z+.681*(v-z)) for u,v in path],1.983,c.cream)
        b.bore((x,2.351,z+3.091),(x,2.352,23.147),.103,c.gold[5],6)
    for j in range(16):
        x=4*j-30
        b.front((x,1.192,11.474),(2.041,.997,.919),.423,c.iron[1])
        b.disk(x,11.553,.337,c.sun_disk,.754)
    # A single lectern and an open two-page score.
    x=-8 if b.v==1 else 8
    b.bore((x,.271,10.874),(x,.271,14.776),.253,c.iron[2],8)
    b.box(x,.286,14.601,5.162,.383,2.441,c.walnut[2])
    for s in (-1,1):
        b.box(x+s*1.053,.012,14.839,1.983,.189,2.531,c.paper[4],-.131*s)
    b.box(x,.172,13.563,5.624,.852,.393,c.gold[3])


def draw(b):
    c=b.c
    if b.kind=="stage":
        stage(b)
        return
    b.horizon(None if b.kind=="city" else (9 if b.v else -9))
    skyline(b)
    if b.kind=="city":
        for i in range(b.n):
            x=-b.r+8+16*i
            if i==b.v and b.n>2:
                continue
            which=(i+b.v+1)%4
            h=[11.573,12.532,9.873,8.712][which]
            tower(b,x,6.783+1.324*sin(1.073*i),h,which)
            if which==3:
                tower(b,x+4.419,4.186,11.311,0,3.164)
        for i in range(b.n*2):
            x=8*i+4-b.r
            b.box(x,1.689,10.117,7.923,.891,1.124,c.iron[2])
            b.box(x,1.623,10.813,7.961,1.032,.354,c.iron[4])
            b.bore((x,1.368,10.736),(x,1.368,12.483),.138,c.iron[2],6)
            b.disk(x,12.492,.379,c.lit,1.376)
    else:
        capitol(b)
    for s in (-1,1):
        for j in range(4):
            b.pine((b.r-1.851-2.624*j)*s,1.214-.211*j,9.576,
                   6.492-2.117*sin(j*1.851+s),c.juniper)


openings("The city at showtime",["city","dome","stage"],draw,[
    [("cityView4x2","Heritage"),("domeView4x1","Heritage")],
    [("stageView4x0","Heritage"),("cityView4x0","Heritage")],
],"cityviews")
