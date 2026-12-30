"""Two studios above Union Hall. Damp paper and fresh wool move in the same breeze."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))


from northstar_art import bead, blade, ray
from northstar_districts import awning, courses, faces, lamp, nameboard, outline, seamed_roof
from northstar_duluth import Lot
from northstar_farmstead import brace, casting, star
from northstar_housewares import Joinery, X, Y, Z
from northstar_navigation import panes, rotate
from northstar_districts import shingled_pitch
from northstar_winona import flowers


def rack(m,work):
    # The two small households share their lumber supplier.
    b = m.b
    for x in (37.431,55.426):
        b.bore((x,11.412,24.263),(x,6.071,24.263),.376,m.jet[3],6)
        b.bore((x,11.78,21.128),(x,6.492,24.263),.291,m.gold[3],6)
    b.bore((35.813,6.094,24.1),(57.082,6.094,24.1),.426,m.sand[3],8)
    for x in (35.617,57.248):
        bead(b,Vector((x,6.093,23.37)),Z*1.46,.784,m.gold[4:6],8)
    cloth=Joinery("Drape",m.c)
    work(cloth)
    cloth.finish()


def weave():
    m=Lot("twill", "The green thread • Weaver Home", 64,64,24)
    b,c,cap=m.b,m.c,m.cap
    wall=(6.114,11.555,58.612,58.994)
    m.shell(wall,32.674,siding=m.glaze,trim=m.milk)
    m.returns(wall,[8.413],m.milk,w=9.421,h=14.123)
    m.door_at(11.519,paint=m.sand,trim=m.milk)
    b.front((46.568,10.663,15.402),(18.231,1.354,17.288),.762,m.sage[1])
    for x in (40.,46.551,53.056):
        b.box(x,9.813,15.594,4.711,.331,15.825,m.warm)
    def twill(a):
        # Measured bobbin runs, one green weft against the current.
        def cloth(i,j):
            u=i/18
            return Vector((38.721+u*15.552,
                5.613+.49*sin(13.124*u+j*.19)+.53*sin(j*.436),
                24.137-j*.976+.842*sin(j*pi/16.)*sin(i*.589+j*.321)))
        for i in range(18):
            for j in range(16):
                band=(j+abs(i%6-3))%6
                ink=c.leaf[5] if j==8 else c.iris[2+i%2] if j in (1,14) else (
                    c.ivory[5] if band==0 else m.pane[2+band])
                p=[cloth(i,j),cloth(i,j+1),cloth(i+1,j+1),cloth(i+1,j)]
                for s in (-1,1):
                    a.panel(p[::s],ink)
            base=cloth(i,16)
            a.bore(base,base-Z*(1.166+.379*(i%2)),.134,m.milk[5],5)
        a.bend([cloth(i,8.)-Y*.126 for i in range(19)],.184,c.leaf[4],6)
        for i in (0,18):
            a.bend([cloth(i,j) for j in range(17)],.23,c.ivory[6],6)
    rack(m,twill)
    m.shed((33.425,3.461,59.722,12.291),30.923,3.856,m.blue,m.milk,count=6)
    lamp(b,m,11.774,11.441,16.317)
    shingled_pitch(b,cap,m,(3.264,7.718,61.092,60.893),33.612,21.838,
                   m.sage,m.blue,m.milk,seed=8)
    panes(b,32.177,10.919,35.191,12.011,9.103,m.milk,True,False)
    flowers(b,cap,m.garden,m,32.177,8.631,34.863,15.132,m.sand,3)
    for x in (18.689,45.766):
        for s in (-1,1):
            brace(b,(x,10.385,34.533),(x+2.432*s,10.385,37.495),.693,.675,m.sand[5])
            brace(b,(x,10.385,40.457),(x+2.432*s,10.385,37.495),.693,.675,m.milk[5])
    m.stack(14.,42.,36.919,54.728,m.brick)
    m.finish()


def press():
    m=Lot("litho","The map edition • Print Flat",64,64,24)
    b,c,cap=m.b,m.c,m.cap
    wall=(5.656,11.529,58.141,57.848)
    m.shell(wall,48.811,m.plum,trim=m.lime)
    m.returns(wall,[8.713,30.132],m.lime,w=8.513,h=11.184,arch=True)
    m.door_at(11.471,paint=m.sage,trim=m.lime)
    lamp(b,m,11.104,11.429,17.428)
    panes(b,46.59,11.192,7.024,16.681,13.861,m.lime,False,True)
    def printmap(a):
        def point(x,z,layer=0):
            return Vector((46.535+x,5.911+.12*sin(1.618*x)+.26*cos(.651*z)-.116*layer,16.071+z))
        for i in range(8):
            for j in range(8):
                x = (i-4)*2.
                z = (j-4)*2.
                panel=[point(x,z),point(x+2,z),point(x+2,z+2),point(x,z+2)]
                a.panel(panel,c.paper[5+i%2])
                a.panel(panel[::-1],c.paper[4])
        for h in (-6.583,6.573):
            a.bore(point(-6.917,h,3),point(6.917,h,3),.172,m.sage[1],5)
        # Woodcut shoreline, docks and a folded corner of the wet sheet.
        path=[(-6.819,2.413),(-3.93,3.16),(-1.732,2.32),(2.444,2.131),(6.572,5.133),
              (6.572,-5.04),(1.336,-4.156),(-2.672,-2.681),(-4.926,.452)]
        a.relief([(46.535+x,16.071+z) for x,z in path],5.382,.084,m.pane[3])
        a.bend([point(x,z,8) for x,z in path[:5]],.253,m.sage[1],6)
        for i in range(3):
            a.bore(point(-1.6+i*1.474,2.434,8),point(-1.6+i*1.474,.023,8),.272,m.jet[2],6)
        for i in range(2):
            a.bore(point(1.3,-1.49-i,9),point(4.706,-1.49-i,9),.141,m.sea,6)
        a.panel([point(5.143,-8,2),point(8,-8,2),point(8,-4.853,2)],m.lime[3])
    rack(m,printmap)
    for x in (41.442,51.26):
        b.front((x,5.435,24.019),(1.037,1.793,2.237),.262,m.sand[2])
    for x in (14.996,31.717,48.556):
        panes(b,x,11.266,30.087,10.943,10.914,m.lime,x!=48.556,True)
    outline(b,cap,wall,27.173,1.273,m.lime[6],1.862)
    outline(b,cap,wall,28.344,.91,m.lime[3],1.447)
    nameboard(b,m,"PRESS",23.977,8.314,26.601,.811,m.sage[1],m.milk[6])
    m.cornice(wall,48.517,m.lime,5.013)
    m.hip((3.432,8.711,60.301,60.358),50.,12.873,m.sage,ridge=(.44,.225),trim=m.lime)
    m.stack(51.,43.,51.437,66.497,m.plum)
    for x in (22.181,41.463):
        b.eased((x,35.037,63.612),(15.596,11.113,1.621),.482,m.jet[2])
        for i in range(4):
            b.box(x-5.362+3.591*i,35.037,64.593,3.13,10.364,.615,m.pane[4+i%2])
        cap.eased((x,35.037,65.227),(15.76,11.294,1.418),.714,m.snow[6])
    m.finish()


{"twill":weave,"litho":press}[sys.argv[sys.argv.index("--")+1]]()
