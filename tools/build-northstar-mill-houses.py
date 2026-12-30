"""Minneapolis cottages facing the lower canal, bridge and nursery walk."""

from pathlib import Path
import sys

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_districts import outline
from northstar_farmstead import star
from northstar_navigation import panes
from northstar_pitched import hip
from northstar_residences import Home
from northstar_streetside import climber, conservatory, disk, gable, gallery, pennants
from northstar_winona import dormer, flue, flowers


def dispatchers():
    m=Home("joslanding","Minneapolis | Jo's landing",eave=41.332,back=43.51)
    b,s=m.body,m.s
    m.house(m.brick,m.ledge,m.blue,crown=m.milk,seed=37,arched=False)
    hip(b,s,m,m.roof,41.391,14.671,15.361,m.blue,m.milk,seed=77)
    flue(b,s,m,52.747,32.178,41.312,58.963,m.brick)
    # Jo can hear the knock from the two rooms above the landing.
    for x in (16.897,47.103):
        m.bay(x,19.771,m.blue,lit=x<30,y=9.552,z=27.133,h=10.882,n=2)
        dormer(b,s,m,x,41.118,8.983,m.blue,m.brick,width=22.537)
    m.entrance(24.,m.sage,m.milk)
    m.bay(46.808,20.372,m.sage,y=9.646,z=7.474,h=13.961,n=3,bow=1.48)
    panes(b,8.742,10.083,7.734,5.823,13.446,m.milk,True,False)
    m.sloping_hood(32.,2.416,12.736,24.139,60.342,2.813,m.blue,m.milk)
    for x in (5.331,58.669):
        m.porch_post(x,5.229,24.18,m.milk,m.ledge)
    m.planter(47.319,4.289,16.294,m.brick)
    m.planter(9.616,3.311,7.791,m.blue)
    m.hanging(37.364,4.593,23.248,6.824)
    m.save()


def bridge():
    m=Home("bridgeashlar","Minneapolis | The bridge family's twin bays",
           eave=44.886,back=43.482)
    b,c,s=m.body,m.c,m.s
    m.house(m.pale,m.lime,m.sage,crown=m.pale,arched=False,seed=318)
    hip(b,s,m,m.roof,m.eave,9.888,11.464,m.sage,m.lime,seed=13,run=12.286)
    flue(b,s,m,12.668,28.277,45.106,59.338,m.lime)
    for x,level in ((16.373,48.641),(47.627,45.751)):
        b.eased((x,9.981,36.272),(26.313,9.261,21.298),.853,m.pale[4])
        b.eased((x,9.215,level),(27.253,10.692,2.034),.327,m.lime[3],n=2)
        s.eased((x,9.217,level+1.042),(27.633,10.892,1.737),.794,m.snow[6])
        for side in (-1.,1.):
            u=x+side*5.642
            panes(b,u,4.922,28.491,8.917,14.918,c.sky,side>0. and x<30.,False)
            b.box(x+side*12.841,5.237,36.842,1.742,2.814,19.833,m.lime[5])
        b.eased((x,4.466,34.481),(25.889,2.717,1.373),.236,m.lime[5])
    m.entrance(24.,m.sage,m.tin)
    m.bay(45.861,19.484,m.blue,lit=False,y=9.824,z=7.811,h=13.374,n=3)
    m.bay(8.488,6.991,m.sage,y=9.964,z=7.416,n=1)
    m.sloping_hood(32.,1.751,12.769,24.406,61.416,3.192,m.sage,m.lime,11)
    m.porch_post(37.427,5.401,24.111,m.sage,m.lime)
    climber(m,53.647,4.151,3.948,12.197,29.562,autumn=True)
    for x in (8.967,54.862):
        m.planter(x,3.321,11.063,m.brick)
    m.save()


def gardens():
    m=Home("pottingporch","Minneapolis | A glasshouse above the gardener's kitchen",
           eave=31.661,back=43.51)
    b,s=m.body,m.s
    m.house(m.brick,m.lime,m.sage,crown=m.sage,seed=41)
    hip(b,s,m,m.roof,31.414,6.871,9.171,m.sage,m.lime,seed=217,run=9.263)
    flue(b,s,m,51.671,33.349,32.555,48.289,m.brick)
    m.entrance(24.,m.sand,m.milk)
    panes(b,8.879,11.139,8.332,5.622,12.753,m.lime,False,True)
    m.bay(45.471,17.231,m.milk,lit=False,y=9.851,z=7.176,h=14.037,n=3,bow=2.411)
    m.porch_post(37.821,5.876,28.518,m.sage,m.lime)
    m.porch_post(58.727,5.876,28.518,m.sage,m.lime)
    outline(b,s,(3.633,2.786,60.367,13.417),27.117,2.132,m.sage[3],over=.673)
    climber(m,54.091,4.331,3.34,13.962,37.97)
    conservatory(m,24.,6.914,39.761,31.291,19.441,7)
    for i,x in enumerate((8.352,52.091)):
        w=10.777+4.742*i
        m.planter(x,3.582,w,m.sage)
        flowers(b,s,m.v,m,x,3.967,31.649,w,m.sage,35+i)
    for i in range(3):
        x=42.042+i*2.516
        b.bore((x,3.889,.063),(x,3.889,3.446),.747,m.brick[3],9,1.251)
        b.bore((x,3.889,3.348),(x,3.889,3.998),1.318,m.brick[5],9)
    m.save()


def tool_flat():
    m=Home("toolwalk","Minneapolis | Bunting over the Tool Flat",eave=56.026,back=43.663)
    b,s,c=m.body,m.s,m.c
    m.house(m.brick,m.lime,m.tin,crown=m.brick,seed=319,arched=False)
    hip(b,s,m,m.roof,55.919,7.943,9.833,m.tin,m.brick,seed=153,run=11.162)
    flue(b,s,m,14.628,30.977,56.552,70.894,m.brick)
    m.entrance(24.,m.sand,m.brick)
    m.bay(46.757,20.722,m.sage,lit=True,y=9.67,z=8.256,h=12.647,n=3)
    m.bay(8.681,6.841,m.tin,lit=True,y=10.167,z=7.377,n=1)
    for i,x in enumerate((17.426,46.574)):
        gallery(m,x,26.743,25.927,m.tin,m.pale,base=4.249,levels=2,light=i)
        b.eased((x,7.288,56.933),(21.337,7.944,6.111),.448,m.brick[4])
        for j in range(-2,3):
            b.box(x+3.54*j,3.266,56.847,1.961,.679,4.347,m.brick[2])
        b.eased((x,7.124,60.343),(22.811,8.479,1.171),.298,m.brick[5])
        s.eased((x,7.129,61.026),(22.714,8.116,1.439),.691,m.snow[5])
    m.hood(45.696,10.144,23.811,21.333,7.711,2.832,m.red,m.sand,5)
    m.planter(48.776,5.445,19.245,m.brick)
    pennants(m,4.686,59.314,2.988,28.34,4.238,12)
    # A claw hammer hangs by the shop window. The handle is worn bright.
    b.bore((55.356,2.698,9.061),(57.083,2.791,17.236),.769,c.oak[4],9)
    b.bore((53.819,2.666,17.426),(59.771,2.827,16.719),1.277,m.tin[3],8,.692)
    b.bore((53.848,2.666,17.427),(53.074,2.649,17.543),1.382,m.tin[4],9)
    m.save()


def family():
    m=Home("riversteps","Minneapolis | The family's blue river balconies",eave=53.667,back=43.576)
    b,s=m.body,m.s
    m.house(m.brick,m.lime,m.blue,seed=611,crown=m.brick)
    hip(b,s,m,m.roof,53.553,10.186,13.511,m.blue,m.brick,seed=419)
    flue(b,s,m,48.794,30.326,54.271,69.864,m.brick)
    for i,x in enumerate((16.927,47.073)):
        gallery(m,x,25.669,25.621,m.blue,m.blue,levels=2,base=5.812,light=2-i)
        flowers(b,s,m.v,m,x,4.091,30.047+i*13.747,15.68,m.blue,i+9)
    m.entrance(24.,m.blue,m.milk)
    m.bay(44.421,16.332,m.blue,y=8.867,z=7.437,h=13.886,n=2)
    panes(b,8.471,10.437,7.947,5.861,12.837,m.brick,True,False)
    m.sloping_hood(32.,2.541,11.651,23.516,60.305,2.312,m.blue,m.milk)
    m.planter(8.937,4.139,10.874,m.blue)
    m.planter(53.271,4.394,13.787,m.blue)
    climber(m,54.673,4.651,3.671,11.734,23.376)
    m.save()


def arrival():
    m=Home("compassaisle","Minneapolis | The relief map under the brass star",
           eave=31.615,back=43.498)
    b,s=m.body,m.s
    m.house(m.lime,m.ledge,m.sage,mode="wood",seed=101,crown=m.sand)
    hip(b,s,m,m.roof,31.501,17.364,13.632,m.sage,m.milk,seed=711)
    flue(b,s,m,51.464,30.791,31.786,51.698,m.brick)
    m.entrance(24.,m.sand,m.sage)
    m.bay(46.722,20.955,m.sage,lit=False,y=9.672,h=14.166,n=3,bow=2.166)
    panes(b,8.317,11.028,7.886,5.883,13.913,m.sage,False,False)
    m.sloping_hood(32.,2.262,12.683,24.382,60.262,3.319,m.sage,m.lime,10)
    for x in (6.029,57.971):
        m.porch_post(x,5.271,24.383,m.sand,m.lime)
    gable(m,24.,30.414,20.273,24.834,m.sage,m.sand,m.milk)
    disk(m,24.,2.172,39.383,9.012,m.sage)
    star(b,(24.,1.839,39.383),7.294,m.c.gold)
    m.planter(9.273,3.661,9.412,m.sage)
    m.planter(50.892,3.941,15.831,m.sage)
    m.save()


def angler():
    m=Home("dawnsail","Minneapolis | Dawn on the fishing bridge",eave=32.531,back=43.645)
    b,s,c=m.body,m.s,m.c
    m.house(m.sand,m.ledge,m.blue,mode="wood",seed=391,crown=m.blue)
    hip(b,s,m,m.roof,m.eave,14.386,11.332,m.blue,m.milk,seed=488)
    flue(b,s,m,11.381,26.459,33.856,52.646,m.brick)
    m.entrance(24.,m.blue,m.milk)
    m.bay(46.834,21.741,m.blue,lit=False,n=3,bow=2.973)
    m.bay(8.768,6.141,m.sage,lit=True,n=1)
    dormer(b,s,m,51.171,32.192,9.418,m.blue,m.milk,12.478)
    m.sloping_hood(22.926,3.168,12.57,42.079,37.926,4.168,m.blue,m.milk)
    b.front((22.926,7.443,36.049),(35.322,6.966,11.416),.843,c.sky[1])
    b.relief([(12.,34.881),(34.,34.881),(30.994,32.734),(15.713,32.734)],4.138,1.226,m.milk[5])
    b.bore((22.616,3.397,34.841),(22.616,3.397,40.362),.411,c.gold[5],8)
    for side in (-1.,1.):
        x=22.617+side*1.041
        b.relief([(x,35.572),(x,40.473),(x+side*7.771,35.572)],4.124,.957,
                 m.milk[6] if side<0 else m.sage[5])
    m.planter(8.361,4.426,9.849,m.blue)
    # A rod, line guides and cork float lean against the mail chest.
    b.eased((48.337,4.762,4.515),(23.281,6.214,6.683),.473,m.red[3])
    for i in range(4):
        b.box(48.332,1.629,2.298+1.455*i,22.24,.373,.491,m.brick[2])
    b.bore((38.123,1.434,1.726),(59.886,3.012,22.626),.457,c.ash[4],8,.141)
    for i in range(4):
        t=.137+i*.249
        b.hoop((38.123+21.763*t,1.434+1.578*t,2.113+20.9*t),.658,.141,m.tin[2],axis=(.6,0,.7),n=10)
    b.bend([(59.891,3.012,22.624),(57.34,2.826,17.196),(55.874,2.715,11.693)],.114,c.ash[2])
    b.bore((55.865,2.717,10.326),(55.879,2.721,12.472),1.099,m.milk[6],10,.496)
    b.bore((55.87,2.721,10.782),(55.859,2.704,9.518),1.099,m.red[4],10,.461)
    m.save()


dispatchers()
bridge()
gardens()
tool_flat()
family()
arrival()
angler()
