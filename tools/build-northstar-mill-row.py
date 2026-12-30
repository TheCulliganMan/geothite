"""The two shop doors either side of the Mill District clinic."""

from math import cos, sin, tau
from pathlib import Path
import sys

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_districts import awning, lamp, nameboard, outline
from northstar_duluth import Lot
from northstar_housewares import Y, Z
from northstar_millwork import bottle, pit_lamp
from northstar_navigation import panes


def storefront(m, paint):
    b,s,c=m.b,m.cap,m.c
    rect=(3.661,13.367,60.339,59.591)
    m.shell(rect,46.416,m.brick,trim=m.lime,step=6.958,row=2.721)
    m.returns(rect,[7.518,30.721],paint,spacing=13.976,w=8.673,h=11.981)
    outline(b,s,rect,25.733,1.186,m.lime[5],over=1.074)
    for x in (4.875,28.938,58.845):
        b.eased((x,12.391,23.074),(2.858,3.358,45.921),.193,m.brick[2])
        b.eased((x,11.776,3.021),(3.841,4.616,5.932),.363,m.ledge[4])
        b.box(x,10.531,24.463,1.482,.742,34.748,m.brick[5])
        for z in (24.729,43.182):
            b.eased((x,11.62,z),(3.484,3.912,2.17),.235,m.lime[4])
            b.bore((x,9.73,z),(x,9.323,z),.476,c.gold[4],8)
    for i,x in enumerate((11.647,22.345,36.128,50.029)):
        panes(b,x,12.847,30.176,7.738 if i<2 else 9.434,10.783,paint,i in (0,3),False)
        b.eased((x,11.451,29.831),(10.062 if i<2 else 12.313,3.147,1.026),.213,m.lime[5])
        s.eased((x,11.441,30.384),(10.111 if i<2 else 12.38,3.203,1.126),.41,m.snow[6])
    m.door_at(11.64,paint=paint,trim=m.lime,double=False,glass=m.warm)
    lamp(b,m,52.812,11.861,16.44,paint)
    panes(b,17.046,12.581,7.842,18.251,13.417,paint,False,False)
    b.eased((17.146,8.417,6.073),(19.933,7.975,2.521),.313,paint[3])
    b.eased((17.146,8.417,7.561),(20.317,8.706,.629),.196,c.oak[4])
    for x in (8.792,25.394):
        b.eased((x,6.142,2.633),(1.571,1.521,5.231),.227,paint[2])
        b.eased((x,6.142,.636),(2.172,2.417,1.267),.277,m.ledge[3])
    b.box(32.,35.064,46.092,56.113,47.556,1.102,m.jet[2])
    return rect


def soda():
    m=Lot("sodaworks","The bottle return",64,64,40,town="Minneapolis")
    b,s,c=m.b,m.cap,m.c
    rect=storefront(m,m.sage)
    m.cornice(rect,46.183,m.sage)
    b.eased((32.,35.353,47.04),(55.667,43.924,1.433),.323,m.jet[3])
    s.eased((32.,35.353,47.961),(55.773,44.145,1.139),.56,m.snow[5])
    for w,z in ((58.217,50.511),(42.513,53.723),(26.603,57.143)):
        b.eased((32.,13.452,(46.+z)*.5),(w,5.534,z-46.),.447,m.brick[3])
        b.eased((32.,13.385,z),(w+.782,6.425,1.714),.391,m.lime[5])
        s.eased((32.,13.371,z+.93),(w+.819,6.597,1.423),.523,m.snow[6])
    m.hip((13.716,27.432,42.973,47.783),48.873,6.052,m.glaze,
          trim=m.sage,ridge=(.59,.097),seams=4.645)
    m.stack(52.,48.72,46.642,60.33)
    for i in range(3):
        for j in range(6):
            bottle(b,9.822+2.936*j,5.982+2.256*i,7.886,1.+i*.163,(i+j)%3!=0)
    awning(b,s,m,31.76,11.769,26.681,53.975,9.361,4.474,15,m.sage,m.milk)
    nameboard(b,m,"SODA",44.832,4.717,30.184,1.052,c.plum[1])
    for x in (35.232,54.432):
        b.bore((x,5.076,29.768),(x,11.534,29.768),.641,m.jet[2],8)
    # Stamped brass bottle cap with an outsized green bottle on its face.
    b.bore((28.943,12.952,42.104),(28.943,9.781,42.104),9.213,m.sage[2],30)
    b.hoop((28.943,9.873,42.104),8.922,.652,c.gold[4],axis=Y,n=32)
    for j in range(24):
        a=j*tau/24
        x,z=28.943+9.424*cos(a),42.104+9.424*sin(a)
        b.bore((x,11.434,z),(x,9.835,z),.721,c.gold[4+j%2],7)
    bottle(b,28.943,7.539,34.792,2.817,True,16)
    for dx,z,r in [(-3.4,46.348,.634),(-4.923,43.848,.981),
                   (4.591,45.278,.582),(3.834,49.241,.897),(1.12,52.829,1.381)]:
        b.bore((28.943+dx,10.825,z),(28.943+dx,7.332,z),r,c.cream,10)
    m.finish()


def lamps():
    m=Lot("pitlamp","The pinhole bench",64,64,40,town="Minneapolis")
    b,s,c=m.b,m.cap,m.c
    storefront(m,m.jet)
    for x in (4.,22.666,41.332):
        right=x+18.71
        b.relief([(x,46.),(x,58.679),(right,46.)],59.76,47.694,m.brick[3])
        b.panel([(x,11.71,59.214),(right,11.71,46.673),
                 (right,60.298,46.673),(x,60.298,59.214)],m.sage[3])
        s.prism([(x,11.71,59.427),(right,11.71,46.886),
                 (right,60.298,46.886),(x,60.298,59.427)],Z*1.327,m.snow[5])
        for j in range(9):
            y=11.168+j*6.172
            b.bore((x-.38,y,59.467),(right+.33,y,46.872),.417,m.sage[5],6)
        b.box(x-.075,35.881,53.141,.691,46.867,10.527,m.pane[4])
        for y in (12.7,21.,29.2,37.4,45.6,53.8,59.664):
            b.box(x-.584,y,53.116,.721,.821,11.747,m.milk[4])
        b.bore((x,10.932,59.137),(x,61.064,59.137),.773,m.sage[5],10)
        for j in range(4):
            h=9.125-2.061*j
            b.front((x+2.761+3.289*j,11.936,47.334+h*.5),(2.517,1.06,h),.283,
                    (m.warm if j%3==0 else m.pane[4]),2)
    b.eased((32.,8.017,25.356),(57.762,8.771,1.322),.291,m.jet[4])
    s.eased((32.,8.037,26.051),(57.943,8.986,1.299),.483,m.snow[5])
    for x in (7.,26.,53.74):
        b.bore((x,12.,19.216),(x,5.372,24.716),.527,m.gold[3],8)
    for i,x in enumerate((10.912,17.046,23.068)):
        pit_lamp(b,x,7.707,7.886,.939 if i==1 else .757,lit=i!=1)
    nameboard(b,m,"LAMP",46.231,6.881,30.974,1.041,m.jet[1])
    for x in (37.615,54.847):
        b.bore((x,7.195,31.124),(x,11.611,31.124),.554,m.gold[3],7)
    b.bend([(29.038,12.763,47.918),(29.038,5.93,47.918),
            (29.038,5.93,45.328)],.562,m.jet[2],8)
    pit_lamp(b,29.036,6.383,27.571,1.432)
    m.finish()


soda()
lamps()
