"""The wagon-road photograph, school chart, stacks and archive of St. Paul."""

from math import cos, sin, tau
from pathlib import Path
import sys

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_avenue import stacks, upper
from northstar_capitol_art import arch, book_sign, pilaster, reading_room, wagon
from northstar_districts import nameboard, outline, seamed_roof
from northstar_farmstead import star
from northstar_housewares import Y
from northstar_navigation import panes
from northstar_pitched import hip
from northstar_residences import Home
from northstar_streetside import climber, conservatory, disk, gable
from northstar_winona import dormer, flue


def archive():
    m=Home("classphoto","St Paul | School photo archive",width=96.,back=91.47,eave=57.344)
    b,s=m.body,m.s
    m.house(m.brick,m.pale,m.lime,seed=597)
    hip(b,s,m,m.roof,57.61,12.187,16.66,m.sage,m.lime,seed=601,run=19.137)
    flue(b,s,m,14.748,67.333,59.833,76.12,m.brick)
    upper(m,32.148,15.774,m.brick)
    reading_room(m,40.,m.lime,m.sage,left=16.394,right=[67.553])
    for x in (6.031,90.009):
        b.eased((x,10.721,28.197),(5.261,8.518,55.2),.517,m.lime[3])
        for i in range(9):
            b.eased((x,9.158,4.121+i*5.686),(5.718,7.03,5.186),.431,m.pale[4+i%2])
    for x in [17.254,77.746]:
        panes(b,x,10.883,32.716,13.897,15.208,m.brick,False,True)
        dormer(b,s,m,x,57.282,9.155,m.sage,m.brick,width=12.873)
    arch(m,48.,8.584,28.336,35.677,19.724,12.521,m.lime)
    b.eased((48.,10.773,61.948),(34.679,13.142,17.636),.684,m.brick[3])
    b.eased((48.,10.416,71.553),(37.222,14.652,1.835),.377,m.lime[4])
    s.eased((48.,10.512,73.091),(37.317,14.942,1.376),.523,m.snow[6])
    book_sign(m,48.,6.169,63.964,28.052)
    climber(m,85.689,4.411,19.623,7.114,59.914)
    m.save()


def annex():
    m=Home("mapannex","St Paul | Chart of the wagon road",width=128.,back=91.388,eave=54.541)
    b,s=m.body,m.s
    m.house(m.brick,m.brick,m.sage,seed=47,crown=m.c.ash)
    upper(m,31.448,15.881,m.brick)
    hip(b,s,m,m.roof,54.56,24.367,21.823,m.sage,m.c.ash,seed=388)
    flue(b,s,m,13.42,38.631,55.44,80.317,m.brick)
    reading_room(m,40.,m.brick,m.sage,left=16.612,right=[62.39,86.072,110.212])
    for x in (17.122,39.776,62.43,85.084):
        panes(b,x,11.117,32.891,12.412,12.619,m.brick,x==39.776,True)
        b.eased((x,9.471,31.814),(15.622,4.226,1.674),.249,m.pale[4])
    for x in (5.711,28.243,51.082,73.687,96.17):
        b.eased((x,10.87,40.981),(3.885,5.765,21.852),.21,m.brick[4])
        for h in (30.127,50.933):
            b.eased((x,10.113,h),(5.164,5.991,1.763),.346,m.pale[5])
    gable(m,40.,54.333,18.48,19.741,m.tin,m.brick,m.c.ash,back=37.317)
    disk(m,40.,3.536,61.713,9.663,m.sage)
    book_sign(m,40.,2.912,60.914,14.917)
    b.eased((111.263,18.478,46.173),(25.189,24.633,36.911),.415,m.pale[3])
    for z in (30.746,46.419):
        panes(b,111.263,5.098,z,12.582,11.134,m.brick,True,True)
    roof=(96.649,3.113,125.846,33.21)
    outline(b,s,roof,64.438,1.866,m.lime[5])
    hip(b,s,m,roof,65.211,13.464,14.247,m.tin,m.lime,seed=418)
    climber(m,122.468,3.811,22.241,6.237,64.926)
    m.save()


def library():
    m=Home("rosewindow","St Paul | Three portraits, different names",
           width=128.,back=155.422,eave=80.667)
    b,s,c=m.body,m.s,m.c
    m.house(m.brick,m.lime,m.blue,seed=110,crown=m.lime)
    for z in (31.391,54.547):
        upper(m,z,14.389,m.brick)
        outline(b,s,(3.112,9.171,124.888,155.267),z-3.766,1.833,m.lime[4])
    hip(b,s,m,m.roof,80.347,24.221,22.465,m.blue,m.lime,seed=404,run=32.667)
    for x in (23.522,104.478):
        flue(b,s,m,x,91.816,80.548,111.264,m.brick)
    reading_room(m,40.,m.lime,m.blue,left=16.632,right=[63.91,87.534,111.291])
    for x in (14.,114.):
        b.eased((x,13.753,57.673),(19.891,16.075,59.688),.275,m.pale[4])
        for z in (32.614,52.814,71.968):
            panes(b,x,5.686,z,11.721,10.613,m.brick,False,True)
        rect=(x-11.776,3.396,x+11.776,24.113)
        outline(b,s,rect,86.46,2.816,m.lime[6])
        hip(b,s,m,rect,87.322,14.47,11.428,m.sage,m.milk,seed=121)
    b.eased((64.,10.113,55.58),(77.51,5.772,54.431),.655,m.brick[1])
    for x in (26.246,101.754):
        pilaster(m,x,82.41,m.pale)
    for i,x in enumerate((42.,64.,86.)):
        arch(m,x,7.553,29.791,18.922,20.19,6.382,m.lime,glass=False)
        stacks(m,x,7.178,30.744,16.641,18.725,3,seed=5+i)
    gable(m,64.,79.912,32.731,23.427,m.sage,m.brick,m.lime,back=43.847)
    disk(m,64.,4.233,75.293,18.633,m.blue)
    for i in range(8):
        a=tau*i/8
        x,z=64.+11.147*cos(a),75.293+11.147*sin(a)
        b.bore((x,4.157,z),(x,3.553,z),4.347,(m.pane[5],m.red[4],m.sand[5],m.blue[5])[i%4],14)
        b.hoop((x,3.481,z),4.336,.626,c.gold[4],axis=Y,n=16,sides=6)
        b.bore((x-2.872,3.417,z),(x+2.872,3.417,z),.391,c.gold[5],6)
        b.bore((x,3.391,z-3.117),(x,3.391,z+3.117),.398,c.gold[5],6)
    star(b,(64.,3.11,75.293),7.875,c.gold)
    nameboard(b,m,"LIBRARY",40.,4.627,25.833,.788,m.blue[1])
    m.save()


def museum():
    m=Home("wagonroad","St Paul | The cut above the bridge",width=128.,back=91.462,eave=33.381)
    b,s=m.body,m.s
    m.house(m.pale,m.lime,m.blue,seed=123,crown=m.blue)
    m.entrance(40.,m.blue,m.milk)
    for i,x in enumerate((16.944,64.977,88.781,112.346)):
        arch(m,x,11.665,5.098,17.364,10.413,7.334,m.lime)
    m.sloping_hood(40.,1.382,11.789,22.353,24.671,3.351,m.blue,m.c.gold,6)
    nameboard(b,m,"MUSEUM",40.,4.114,26.277,.982,m.blue[1])
    conservatory(m,64.,7.674,91.126,33.249,46.347,8)
    for sign in (-1.,1.):
        x=64.+sign*50.182
        seamed_roof(b,s,m,(x-12.104,3.777,x+12.104,93.788),33.181,13.141,m.sage,m.pale)
        for gap,h in [(15.811,42.113),(-15.211,59.751)]:
            t=64.+sign*(42.+gap)
            pilaster(m,t,h,m.pale)
            b.lathe((t,8.725,h),[(0.,2.42,m.blue[1]),(1.53,2.42,m.blue[3]),
                    (2.113,1.16,m.sage[4]),(5.668,.24,m.c.gold[5])],8)
            b.knob((t,8.725,h+5.368),1.667,m.c.gold)
        m.planter(x,4.652,13.321,m.c.ash)
    arch(m,64.,6.533,33.411,59.622,18.919,18.486,m.blue,glass=False)
    wagon(m,64.,4.943,43.163)
    m.save()


archive()
annex()
library()
museum()
