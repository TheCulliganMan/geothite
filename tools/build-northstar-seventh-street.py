"""West Seventh bookshop, freight house, the pea cottage and streetcar museum."""

from pathlib import Path
import sys

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_avenue import freight_case, stacks, sunset, upper
from northstar_districts import lamp, nameboard, outline, seamed_roof, shopdoor
from northstar_farmstead import brace, star
from northstar_housewares import Y
from northstar_millwork import hoist
from northstar_navigation import panes
from northstar_pitched import hip
from northstar_residences import Home
from northstar_streetside import climber, disk, gable, ironwork
from northstar_winona import dormer, flue, flowers


def books():
    m=Home("westbooks","St Paul | Where the guide falls open",width=96.,back=91.584,eave=54.773)
    b,s,c=m.body,m.s,m.c
    m.house(m.brick,m.pale,m.sage,crown=c.ash,seed=523)
    hip(b,s,m,m.roof,54.687,17.659,20.75,m.sage,m.milk,seed=344)
    upper(m,32.672,14.716,m.lime)
    flue(b,s,m,80.646,54.314,55.66,76.627,m.brick)
    for x in (16.881,69.773):
        dormer(b,s,m,x,54.384,10.163,m.sage,m.lime,width=15.192)
    outline(b,s,(3.117,8.771,92.883,91.538),27.18,1.772,m.lime[5])
    for i,x in enumerate((16.424,39.331,62.238,82.433)):
        panes(b,x,10.688,33.481,13.826,13.532,c.ash,i==1,True)
        if i!=1:
            stacks(m,x,8.721,30.491,17.181,7.134,1,seed=i)
    gable(m,40.,54.224,16.825,21.373,m.sage,c.ash,c.ash,back=33.421)
    sunset(m,40.,2.311,61.819,7.635)
    m.entrance(40.,m.sage,m.milk)
    for i,(x,w) in enumerate(((16.586,22.603),(62.587,20.147),(82.443,15.138))):
        stacks(m,x,10.93,4.587,w,18.781,3,seed=2*i)
        b.eased((x,7.211,3.478),(w+1.876,9.731,1.716),.318,c.ash[3])
    m.hood(16.623,12.412,29.213,24.692,10.481,4.166,m.sage,m.sand,5)
    m.hood(71.349,12.412,29.213,41.194,10.481,4.166,m.sage,m.sand,9)
    nameboard(b,m,"BOOKS",40.,4.721,28.302,1.063,m.sage[1],m.milk[6])
    for x in (7.672,88.328):
        m.planter(x,3.331,10.379,c.ash)
    climber(m,89.718,4.927,28.854,8.147,57.021)
    m.save()


def freight():
    m=Home("wagonfreight","St Paul | The Winona shipment",width=128.,back=91.561,eave=57.649)
    b,s,c=m.body,m.s,m.c
    m.house(m.brick,m.lime,m.tin,crown=m.brick,seed=123)
    upper(m,32.62,16.332,m.tin)
    hip(b,s,m,m.roof,57.531,9.527,15.684,m.tin,m.lime,seed=169,run=21.58)
    flue(b,s,m,15.439,63.192,58.476,74.883,m.brick)
    for h in (25.891,42.633,54.647):
        outline(b,s,(2.856,10.351,125.144,91.771),h,1.234,m.lime[4],over=.854)
    # A split loft door on the upper track. Leave the loading balcony empty.
    for i,x in enumerate((16.97,39.614,62.258,113.432)):
        panes(b,x,11.173,29.213,12.084,10.744,m.lime,i==1,True)
        panes(b,x,11.271,44.618,11.756,8.863,m.tin,i==2,False)
    b.eased((88.,10.878,45.621),(35.181,6.432,32.988),.377,m.brick[3])
    b.eased((88.,10.878,61.821),(36.311,7.245,1.328),.27,m.pale[4])
    b.eased((88.,11.835,65.706),(23.741,8.731,8.267),.431,m.brick[4])
    b.eased((88.,11.367,70.166),(24.741,9.447,1.272),.327,m.lime[4])
    s.eased((88.,11.268,70.951),(24.83,9.552,1.698),.772,m.snow[6])
    for i in range(10):
        b.box(74.887+2.914*i,7.526,43.977,2.813,1.311,25.241,c.ash[3+i%2])
    for sign in (-1.,1.):
        x=88.+sign*7.512
        for angle in (-1.,1.):
            brace(b,(x-6.516*angle,6.217,32.671),(x+6.516*angle,6.217,55.421),
                  1.252,1.346,c.oak[4])
        b.box(x+sign*7.561,6.21,44.152,1.546,1.413,26.571,c.walnut[2])
        b.box(x,5.912,56.232,16.111,1.778,1.446,c.ash[2])
        b.box(x,5.992,31.764,16.111,1.817,1.611,c.ash[2])
    b.eased((88.,7.691,65.694),(2.867,13.311,3.382),.347,m.tin[2])
    b.bore((88.,2.673,64.271),(88.,2.673,63.017),.549,c.iron[1],8)
    hoist(b,88.,3.814,60.776,1.061)
    for x in (85.386,90.614):
        b.bore((x,2.862,60.824),(x,2.862,45.389),.349,c.oak[5],7)
    hoist(b,88.,3.457,45.11,.881)
    b.bend([(88.,2.64,43.177),(88.,2.64,40.031),(89.716,2.64,38.663),
            (91.331,2.64,39.234),(91.828,2.64,41.23)],.621,m.tin[1],8)
    ironwork(m,88.,1.791,29.941,39.383,m.tin,levels=5.423)
    m.sloping_hood(64.,2.719,12.714,24.517,123.142,2.184,m.sage,m.lime,21)
    m.entrance(40.,m.blue,m.tin)
    for i,x in enumerate((16.477,62.611,84.764,108.437)):
        m.bay(x,18.978,m.blue,lit=i==1,y=10.528,z=7.632,h=14.413,n=2)
    for x in (5.943,27.698,52.613,122.047):
        m.porch_post(x,6.411,24.687,m.tin,m.lime)
    for i,(x,w,h) in enumerate(((68.481,14.217,11.634),(87.722,19.633,12.314),
                                (108.785,15.141,9.443))):
        freight_case(m,x,6.99,.251,w,h,pitch=.034*(i-1),label=i!=1)
    freight_case(m,87.481,7.267,12.973,12.876,9.682,pitch=-.121)
    m.save()


def streetcar():
    m=Home("streetcar","St Paul | Transit Heritage",eave=36.737)
    b,c,s=m.body,m.c,m.s
    m.house(m.pale,m.ledge,m.sage,crown=m.sage,seed=424)
    hip(b,s,m,m.roof,m.eave,17.227,14.922,m.sage,m.milk,seed=415)
    flue(b,s,m,12.413,39.708,37.116,57.431,m.brick)
    m.entrance(24.,c.ash,m.sage)
    m.bay(8.938,7.851,m.sage,lit=True,n=1)
    m.bay(48.838,21.774,m.sage,lit=False,y=9.923,h=15.288,n=3,bow=3.741)
    m.bay(48.834,21.731,m.sage,y=9.819,z=25.49,h=12.537,n=3,bow=3.746)
    b.eased((48.824,9.823,24.363),(24.331,11.684,2.276),.572,m.sage[4])
    hip(b,s,m,(35.343,2.511,62.258,28.647),39.364,14.974,12.258,m.sage,m.milk,seed=109)
    disk(m,24.,4.273,37.396,10.891,m.sage)
    b.hoop((24.,3.611,37.396),7.177,.738,c.gold[4],axis=Y,n=24)
    star(b,(24.,3.572,37.396),8.799,c.gold)
    m.planter(8.718,4.674,10.433,m.sage)
    # The little electric streetcar is displayed in the return window.
    b.front((48.852,4.246,12.386),(16.932,3.822,7.393),1.127,m.red[3])
    for j in range(4):
        x=42.968+j*3.909
        b.front((x,2.493,13.741),(3.319,.961,2.966),.526,c.iron[2])
        b.box(x,1.938,13.742,2.619,.391,2.496,m.warm)
    b.eased((48.852,4.314,16.507),(18.347,4.731,1.448),.569,m.lime[5])
    b.bend([(46.174,4.906,17.201),(52.833,4.906,21.284),(50.293,4.906,22.826)],
           .348,m.tin[2],6)
    for x in (44.125,53.583):
        b.bore((x,4.786,8.661),(x,2.071,8.661),1.554,m.tin[1],10)
        b.bore((x,2.378,8.661),(x,1.886,8.661),.684,c.gold[4],10)
    b.eased((48.882,4.395,6.32),(21.873,5.773,1.516),.332,c.ash[4])
    m.save()


def peas():
    m=Home("peafence","St Paul | From the other side of the fence",
           width=32.,back=27.533,eave=26.863)
    b,c,s=m.body,m.c,m.s
    m.house(c.ash,m.ledge,m.sage,mode="wood",seed=822,crown=c.ash,arched=False)
    seamed_roof(b,s,m,m.roof,26.816,10.775,m.sage,m.milk,bays=5)
    b.front((23.218,10.675,12.829),(15.683,5.972,23.699),.697,c.ash[3])
    before=len(b.points)
    shopdoor(b,m,24.,8.196,m.red,c.ash,z=1.817,glass=m.sea)
    for p in b.points[before:]:
        p.x=24.+(p.x-24.)*.798
    b.eased((23.776,4.068,.931),(15.919,6.887,1.851),.463,m.lime[4])
    m.sloping_hood(22.383,3.94,12.426,24.271,17.971,1.863,m.sage,m.pale,4)
    lamp(b,m,13.832,5.627,16.784,m.tin)
    panes(b,8.665,11.266,9.312,8.234,12.333,m.sage,False,False)
    for j in range(4):
        x=3.447+j*3.25
        b.front((x,2.593,6.048),(2.467,1.144,12.072),.741,m.milk[4])
        b.bore((x,2.599,11.773),(x,2.599,13.558),1.273,m.milk[5],5,.214)
    b.box(8.223,3.431,8.832,13.942,1.365,1.561,c.ash[3])
    climber(m,7.643,4.485,2.372,10.773,25.573)
    flowers(b,s,m.v,m,7.942,6.471,5.381,10.545,c.ash,617)
    for j in range(3):
        x=5.238+2.873*j
        m.v.bend([(x+.543,2.111,17.153),(x,1.627,14.773),(x-.413,1.481,12.673),
                  (x+.672,1.591,11.563)],.684,c.leaf[5],7)
    m.save()


books()
freight()
streetcar()
peas()
