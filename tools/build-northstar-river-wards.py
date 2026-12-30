"""Civic doors in the river wards, with the murals from their classic fronts."""

from pathlib import Path
import sys

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_avenue import sunset, upper
from northstar_capitol_art import arch, pilaster
from northstar_districts import nameboard, outline
from northstar_farmstead import star
from northstar_navigation import panes
from northstar_pitched import hip
from northstar_residences import Home
from northstar_river_wards import flood_gauge, lamp_tower, levee, trophy
from northstar_streetside import disk, gable, ironwork, pennants


def windows(m, xs, lower=True):
    for x in xs:
        if lower:
            arch(m,x,11.968,5.313,17.583,9.456,6.817,m.pale)
        else:
            arch(m,x,11.962,29.184,12.722,11.692,5.647,m.pale)


def community():
    m=Home("warmhall","St Paul | A peg for Ellis",width=160.,back=91.579,eave=52.991)
    b,s,c=m.body,m.s,m.c
    m.house(m.pale,m.lime,m.milk,seed=297)
    upper(m,30.827,13.551,m.grey)
    hip(b,s,m,m.roof,52.679,18.237,22.192,m.tin,m.pale,seed=484,run=26.392)
    outline(b,s,(2.482,7.668,157.518,92.732),24.491,2.595,m.pale[5])
    windows(m,[15.842,63.917,84.213,104.426,124.739,145.217])
    windows(m,[40.,66.662,93.338,120.],False)
    for x in (15.476,144.524):
        lamp_tower(m,x)
    gable(m,80.,52.414,40.637,20.369,m.tin,m.brick,m.milk,back=41.194)
    disk(m,80.,2.067,59.518,8.748,m.red)
    star(b,(80.,1.514,59.518),7.477,c.gold)
    m.entrance(40.,m.port,c.ash)
    m.sloping_hood(40.,1.376,10.677,23.136,26.367,3.264,m.tin,m.milk)
    nameboard(b,m,"HALL",40.,1.636,26.297,1.031,m.port[2])
    # The children recognize the pair clipped to the bottom hook.
    b.eased((52.682,8.916,13.771),(4.69,7.38,17.717),.325,m.pale[4])
    b.knob((52.682,5.277,17.722),.591)
    for side,paint in [(-1.,c.teal),(1.,c.iron)]:
        x=52.682+side*1.156
        b.bend([(52.682,4.465,18.),(x,4.457,16.311),(x,4.365,15.696)],.14,c.ash[2],5)
        b.front((x,4.177,14.032),(2.047,1.769,3.386),.86,paint[4])
        b.front((x+side*.837,4.,14.561),(1.433,1.612,1.714),.699,paint[5])
        b.eased((x,4.247,15.912),(2.053,1.727,.96),.367,c.wool[5])
    m.save()


def supper():
    m=Home("westmural","St Paul | Supper at the west bridge",width=160.,back=91.445,eave=54.379)
    b,s,c=m.body,m.s,m.c
    m.house(m.sand,m.pale,m.port,seed=437)
    upper(m,30.883,14.473,m.pale)
    hip(b,s,m,m.roof,54.222,17.277,19.687,m.red,m.pale,seed=471,run=31.117)
    windows(m,[12.573])
    windows(m,[12.573,71.784,95.871,119.877,144.288],False)
    m.entrance(40.,m.blue,m.pale)
    b.eased((40.,11.477,42.246),(42.936,9.74,35.644),.492,m.sand[4])
    for i in range(-3,4):
        x=40.+i*5.891
        z=69.961-abs(i)*3.229
        b.box(x,11.473,(z+53.)*.5,5.901,9.666,z-53.,m.sand[4])
        b.eased((x,10.829,z),(6.143,11.842,1.579),.381,m.brick[3])
        s.eased((x,10.781,z+1.517),(6.527,12.257,1.775),.682,m.snow[5])
    for x in (18.734,61.266):
        pilaster(m,x,54.663,m.pale,width=3.424)
    for x in (27.621,40.,52.379):
        arch(m,x,6.616,28.463,10.115,12.287,5.852,m.pale)
    ironwork(m,40.,2.316,26.855,40.633,m.sage)
    sunset(m,40.,5.269,56.914,10.627)
    levee(m)
    pennants(m,64.614,148.431,5.75,27.896,2.514,14)
    nameboard(b,m,"SUPPER",40.,2.277,23.997,.873,m.brick[2])
    m.save()


def arena():
    m=Home("brotherscup","St Paul | The brothers' match",width=128.,back=91.526,eave=51.293)
    b,s,c=m.body,m.s,m.c
    m.house(m.pale,m.lime,m.sage,seed=685)
    upper(m,30.791,12.648,m.sage)
    hip(b,s,m,m.roof,51.147,17.224,19.463,m.sage,m.pale,seed=713,run=27.443)
    outline(b,s,(2.514,6.424,125.492,91.671),24.829,2.584,m.pale[5])
    windows(m,[15.638,64.,88.162,112.372])
    m.entrance(40.,m.sage,c.gold)
    for i,x in enumerate((13.395,115.145)):
        b.bore((x-9.282,7.478,58.348),(x+9.282,7.478,58.348),.885,c.gold[4],8)
        b.relief([(x-7.193,57.817),(x+7.193,57.817),(x+7.193,34.942),
                  (x,28.48),(x-7.193,34.942)],7.419,.931,c.juniper[2+i])
        for z in (37.4,45.82):
            b.bend([(x-5.372,5.882,z+4.372),(x,5.882,z),(x+5.372,5.882,z+4.372)],
                   .961,c.gold[5],6)
    for x in (30.628,64.,97.372):
        arch(m,x,11.596,29.417,16.917,11.241,6.783,m.pale)
    for x in (19.294,45.275,82.725,108.706):
        pilaster(m,x,51.491,m.pale,y=6.559,width=4.937)
    gable(m,64.,51.247,44.995,23.792,m.sage,m.sage,m.pale,back=44.422)
    b.eased((64.,6.938,51.218),(77.452,8.234,4.391),.488,c.juniper[2])
    for side in (-1.,1.):
        for z in (54.221,57.233):
            b.eased((64.+side*21.176,3.314,z),(18.678,1.285,1.397),.371,c.gold[4])
    trophy(m,64.,4.11,52.772)
    nameboard(b,m,"ARENA",64.,6.413,25.445,1.261,c.juniper[2])
    m.save()


def survey():
    m=Home("sandbar","St Paul | Two readings at the bend",width=128.,back=91.537,eave=50.789)
    b,s,c=m.body,m.s,m.c
    m.house(m.pale,m.lime,m.sage,seed=783)
    upper(m,29.347,12.257,m.sage)
    hip(b,s,m,m.roof,50.438,13.74,16.229,m.sage,m.pale,seed=619,run=25.816)
    windows(m,[15.418,64.,88.169,112.415])
    windows(m,[17.626,40.,62.374],False)
    outline(b,s,(2.773,7.461,125.226,91.873),24.186,2.42,m.pale[6])
    m.entrance(40.,m.sage,m.milk)
    gable(m,40.,50.614,24.662,22.637,m.sage,m.grey,m.pale,back=42.842)
    disk(m,40.,2.154,57.756,8.877,c.juniper)
    star(b,(40.,1.68,57.756),7.628,c.gold)
    m.sloping_hood(40.,1.347,11.618,22.944,27.229,3.192,m.sage,m.pale)
    nameboard(b,m,"SURVEY",40.,1.644,25.428,.902,m.sage[1])
    flood_gauge(m,95.442,29.834,61.341)
    for x in (76.372,86.064,95.756,105.448,115.14):
        arch(m,x,5.171,30.28,8.012,14.953,4.449,m.pale)
    ironwork(m,95.756,2.815,28.921,51.429,m.sage,levels=4.067)
    m.save()


community()
supper()
arena()
survey()
