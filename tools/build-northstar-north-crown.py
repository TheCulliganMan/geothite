"""Ely League Hall. A deep porch joins both routes through the paired doors."""

from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_art import ray
from northstar_districts import lamp, nameboard, outline
from northstar_duluth import Lot
from northstar_farmstead import brace, star
from northstar_housewares import X, Y, Z
from northstar_navigation import panes


def buttress(m,x,y,top):
    b, cap = m.b, m.cap
    b.lathe((x,y,0.),[(0.,5.472,m.ledge[2]),(4.239,5.472,m.ledge[4]),
            (5.419,5.712,m.lime[5]),(6.472,4.918,m.jet[2]),
            (top-4.628,3.742,m.jet[3]),(top-3.635,4.268,m.glaze[3]),
            (top-2.546,5.171,m.gold[4]),(top,5.447,m.lime[4])],n=8,smooth=False)
    for i in range(8):
        side = ray(tau*i/8)
        p = Vector((x,y,0.))
        b.bore(p+side*4.925+Z*6.371,p+side*3.913+Z*(top-4.237),.434,m.lime[4],6)
    cap.lathe((x,y,top-.063),[(0.,5.512,m.snow[3]),(1.661,5.684,m.snow[5]),
              (2.24,4.627,m.snow[6])],n=8,smooth=False)


def gallery(m):
    b, cap = m.b, m.cap
    lot = (4.431,19.649,123.569,91.313)
    m.shell(lot,53.167,m.ledge,trim=m.lime,step=9.12,row=3.681)
    m.returns(lot,[8.324,30.678],m.jet,spacing=14.5,w=9.616,h=14.746,arch=True)
    m.cornice(lot,52.738,m.lime)
    for z in (26.835,53.491):
        outline(b,cap,lot,z,1.128,m.sage[2],over=1.873,snow=m.snow[5])
        outline(b,cap,lot,z-.83,1.06,m.gold[3],over=1.163)
    for s in (-1,1):
        for i in range(2):
            x = 64.+s*(29.674+15.572*i)
            panes(b,x,19.313,8.648,10.679,14.472,m.lime,i==0,True)
            panes(b,x,19.284,31.563,10.679,15.248,m.jet,i==1,True)
        x = 64.+s*53.27
        buttress(m,x,14.872,60.253)
        for z in (14.732,36.943):
            lamp(b,m,x,10.872,z,m.jet)
    m.hip((2.333,16.755,125.667,93.26),56.351,18.172,m.sage,
          ridge=(.655,.322),trim=m.lime,seams=6.544)
    # Both tile centers, 56 and 72, are entryways.
    for x in (56.,72.):
        m.door_at(19.451,door=x,paint=m.jet,trim=m.gold,glass=m.warm)
    for x in (43.413,84.587):
        buttress(m,x,9.672,40.)
        b.bore((x,9.661,40.),(x,9.661,49.26),.812,m.gold[4],8)
        star(b,(x,9.287,46.781),3.438,m.gold)
        lamp(b,m,x,5.327,18.719,m.gold)
    for x in (30.291,97.709):
        b.eased((x,15.637,2.711),(18.217,7.433,5.422),.668,m.ledge[3])
        b.eased((x,15.571,5.587),(18.879,7.884,1.248),.537,m.lime[5])
        cap.eased((x,15.571,6.661),(18.935,7.997,1.231),.628,m.snow[6])
    m.shed((37.329,3.129,90.671,19.656),29.617,3.342,m.glaze,m.gold,count=10)
    nameboard(b,m,"LEAGUE",64.,4.191,29.242,1.594,m.jet[1],m.milk[6])
    for x in (47.113,80.887):
        brace(b,(x,6.,25.12),(x+(6.11 if x<64. else -6.11),6.,32.837),
              2.,2.932,m.gold[3])


def fanlight(m):
    b = m.b
    p = Vector((64.,17.216,36.786))
    b.lathe(p,[(-1.826,15.917,m.lime[3]),(.271,16.581,m.gold[4]),
             (1.276,16.373,m.gold[5]),(1.794,14.916,m.jet[3]),
             (1.935,14.658,m.pane[4])],axis=-Y,n=40)
    for i in range(16):
        a = tau*i/16.
        v = X*cos(a)+Z*sin(a)
        q = p-Y*2.17
        b.bore(q,q+v*15.34,.419,m.glaze[2],6)
    b.hoop(p-Y*2.277,11.067,.571,m.glaze[2],axis=Y,n=32)
    b.hoop(p-Y*2.431,9.583,.616,m.gold[3],axis=Y,n=32)
    star(b,p-Y*3.355,10.991,m.gold)


def banners(m):
    b = m.b
    colors = [m.red,m.sand,m.sage,m.c.plum,m.blue,m.glaze,m.tin,m.plum]
    for i,ink in enumerate(colors):
        x = 64.+(i-3.5)*11.746
        b.bore((x,14.913,56.163),(x,14.913,72.267),.342,m.gold[3],7)
        b.bore((x-4.744,14.831,70.68),(x+4.744,14.831,70.68),.433,m.gold[5],7)
        b.relief([(x-3.727,70.746),(x+3.727,70.746),(x+3.727,59.171),
                  (x,56.934),(x-3.727,59.171)],14.982,.585,ink[3])
        b.relief([(x,67.876),(x+1.847,64.663),(x,61.071),(x-1.847,64.663)],
                 14.173,.421,m.gold[5])
        b.bore((x,14.978,57.339),(x,22.71,57.339),.373,m.jet[2],6)

def chalice(m):
    """Faceted brass bowl with two curled handles and a deep blue foot."""
    b,cap = m.b,m.cap
    p = Vector((64.,49.78,76.481))
    b.lathe(p,[(-3.773,10.233,m.jet[2]),(1.529,10.282,m.jet[3]),
            (2.582,10.836,m.gold[3]),(4.382,8.416,m.lime[4]),
            (6.583,7.718,m.jet[1]),(7.176,7.886,m.gold[4]),
            (9.364,3.318,m.gold[3]),(12.931,2.664,m.gold[5]),
            (14.345,5.781,m.gold[3]),(16.268,8.662,m.gold[5]),
            (22.634,12.437,m.gold[4]),(26.747,13.128,m.gold[3]),
            (27.164,13.956,m.gold[5]),(28.256,13.956,m.gold[4]),
            (28.277,12.734,m.gold[6]),(25.974,12.043,m.gold[2]),
            (23.681,10.35,m.gold[1])],n=20,smooth=False)
    for s in (-1,1):
        b.bend([p+Vector((s*x,0.,z)) for x,z in
                ((11.862,24.238),(17.226,26.158),(20.473,25.411),
                 (20.911,21.224),(18.84,17.861),(13.155,15.299),(7.739,15.36))],
               1.475,m.gold[4],8)
        cap.bore(p+Vector((s*15.772,0.,27.74)),p+Vector((s*19.116,0.,27.432)),
                 .744,m.snow[5],7)
    cap.lathe(p,[(25.41,12.31,m.snow[4]),(28.853,13.04,m.snow[5]),
              (29.669,10.218,m.snow[6])],n=18)
    star(b,p-Y*12.573+Z*21.517,4.727,m.milk)


def hall():
    m = Lot("northcrown","League Hall",128,96,door=64,town="Ely")
    gallery(m)
    fanlight(m)
    banners(m)
    chalice(m)
    m.finish()


hall()
