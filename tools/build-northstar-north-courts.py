"""Four little doors tucked behind the Minneapolis north bank shops."""

from math import sin, cos, tau
from pathlib import Path
import sys

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

from northstar_court_goods import hat, keyboard, loaf, soup, umbrella
from northstar_districts import awning, lamp, outline
from northstar_duluth import Lot
from northstar_housewares import Y
from northstar_navigation import panes
from northstar_workbenches import bell


def rows(m,bays,wall,ink):
    b,s,c,w=m.b,m.cap,m.c,m.w
    rect=(3.669,16.731,w-3.669,60.437)
    m.shell(rect,45.418,wall,trim=m.lime,step=8.698,row=3.433)
    m.returns(rect,[6.438,29.766],ink,spacing=20.15,w=11.438,h=12.377)
    m.cornice(rect,45.281,m.lime)
    outline(b,s,rect,24.677,1.478,m.lime[4],over=1.271)
    for x in (4.893,w-4.893):
        b.eased((x,15.824,22.67),(3.266,3.841,45.143),.31,ink[3])
        for z in (2.218,22.373,42.172):
            b.eased((x,15.726,z),(4.141,4.044,3.527),.248,m.lime[5])
            b.bore((x,13.611,z),(x,13.114,z),.423,c.gold[4],8)
    for n,x in enumerate(bays):
        panes(b,x,16.147,29.262,11.671,12.012,ink,n in (0,3),True)
        panes(b,x,16.311,6.717,13.632,13.812,ink,n%2==0,False)
        for z in (6.207,28.826):
            b.eased((x,14.546,z),(15.584,3.716,1.227),.211,m.lime[5])
            s.eased((x,14.369,z+.757),(15.686,3.968,1.019),.422,m.snow[5])
    m.door_at(14.657,paint=ink,trim=m.milk,double=False,glass=m.warm)
    for x in (m.door-10.311,m.door+10.311):
        lamp(b,m,x,14.611,17.158,ink)
    return rect


def crown(m,trim):
    b,s=m.b,m.cap
    w=m.w
    rect=(3.731,15.426,w-3.731,60.71)
    b.eased((w/2.,37.742,45.997),(w-6.72,45.142,1.183),.422,m.jet[3])
    s.eased((w/2.,37.742,46.842),(w-6.518,45.347,1.46),.662,m.snow[5])
    for k,z in ((1.311,48.711),(6.628,52.145)):
        b.eased((w/2.,15.712,z-1.677),(w-2*k,4.478,4.314),.207,trim[3])
        b.eased((w/2.,15.298,z+.448),(w-2*k+.563,5.193,1.046),.238,m.lime[5])
        s.eased((w/2.,15.272,z+1.174),(w-2*k+.614,5.219,1.321),.487,m.snow[5])
    for j in range(10,int(w)-9,6):
        b.front((j+.552,13.364,50.346),(3.786,.85,2.432),.294,trim[2])
        b.front((j+.552,12.938,50.346),(2.767,.498,1.522),.36,trim[4])
    m.hip((w*.178,28.61,w*.791,51.44),47.138,6.332,trim,ridge=(.795,.058),seams=5.17)


def tagged():
    m=Lot("lostparcel","Return counter",96,64,56,town="Minneapolis")
    b,s,c=m.b,m.cap,m.c
    rows(m,[15.426,34.041,78.76],m.lime,m.sage)
    crown(m,m.sage)
    b.eased((55.982,11.31,25.176),(25.246,9.334,1.528),.331,m.sage[3])
    s.eased((55.98,11.311,26.096),(25.447,9.448,1.37),.514,m.snow[5])
    b.bend([(56.,15.,44.692),(56.,9.2,47.017),(56.,8.867,44.11)],.583,c.iron[2],8)
    umbrella(b,56.,8.912,38.368,8.323,c.sun)
    for i,x in enumerate((12.,20.,32.,78.)):
        shade=[c.red,c.teal,c.oak,c.ash][i]
        w=7.516+i*.55
        b.eased((x,9.416,3.973),(w,8.36,7.86),.669,shade[3])
        b.eased((x,9.416,7.367),(w+.19,8.577,1.232),.281,shade[4])
        b.box(x,9.455,4.217,1.114,8.879,8.085,c.paper[4])
        b.box(x,9.455,4.217,w+.337,8.879,.87,c.paper[4])
        b.front((x+1.934,4.984,5.741),(2.348,.392,1.636),.177,c.paper[6])
        b.box(x+2.095,4.748,5.734,1.228,.138,.258,c.iron[2])
    m.stack(82.,49.,46.349,58.342)
    m.finish()


def table():
    m=Lot("souphouse","Tomato supper",96,64,56,town="Minneapolis")
    b,s,c=m.b,m.cap,m.c
    rows(m,[15.554,33.721,78.576],m.brick,m.jet)
    m.hip((1.743,13.898,94.257,62.517),46.33,12.487,c.red,
          ridge=(.669,.065),trim=m.lime,seams=4.851)
    m.stack(13.482,37.653,50.462,66.272)
    awning(b,s,m,47.908,15.483,27.868,88.767,12.169,4.682,19,m.red,m.milk)
    b.eased((56.,10.065,30.269),(24.778,12.031,1.374),.264,m.jet[2])
    soup(b,56.,10.066,30.958,9.529,True)
    for x in (14.82,34.236,78.671):
        b.eased((x,9.527,3.15),(14.212,8.456,6.159),.376,c.ash[3])
        b.eased((x,9.527,6.387),(14.985,9.179,.687),.223,c.ash[4])
        for j in range(3):
            loaf(b,x,6.553+2.772*j,6.776,.793)
    m.finish()


def music():
    m=Lot("upright","Above the practice rooms",160,64,24,town="Minneapolis")
    b,s,c=m.b,m.cap,m.c
    rows(m,[50.167,73.812,97.531,121.067,143.451],m.lime,m.jet)
    crown(m,m.jet)
    m.stack(142.762,35.945,45.884,60.38)
    # A real keyboard forms the rain hood, with an octave pattern of raised sharps.
    b.eased((80.,11.173,24.241),(151.362,10.535,2.014),.298,m.jet[1])
    keyboard(b,80.,10.452,25.37,49,147.368,8.973)
    for x in (11.,37.,61.,85.,109.,133.,150.):
        b.bore((x,16.127,18.667),(x,6.803,23.981),.582,m.jet[3],7)
    for x in (18.454,28.127):
        z=33.978 if x>23. else 31.06
        b.bore((x,15.783,z),(x,12.486,z),3.359,c.gold[4],17)
        b.bore((x+2.419,13.394,z),(x+2.419,13.394,z+10.962),.886,c.gold[5],9)
    b.bore((20.873,13.394,42.022),(30.546,13.394,44.94),1.193,c.gold[4],8)
    for x in (50.,97.4,143.):
        b.eased((x,8.91,2.26),(16.621,7.782,4.511),.317,c.ash[3])
        b.eased((x,8.91,4.576),(16.983,8.349,.746),.223,c.ash[4])
        for j in range(3):
            m.garden.sprig((x+5.228*(j-1),8.78,4.919),2.116,[c.plum,c.teal,c.sun][j])
        s.eased((x,8.91,5.622),(16.879,8.261,1.921),1.228,m.snow[5])
    m.finish()


def milliner():
    m=Lot("feltbrim","The old brass bell",128,64,88,town="Minneapolis")
    b,s,c=m.b,m.cap,m.c
    windows=[14.739,32.183,49.831,67.873,111.38]
    rows(m,windows,m.sand,c.iris)
    m.hip((1.577,13.683,126.423,62.367),46.332,11.727,c.iris,
          ridge=(.735,.061),trim=m.lime,seams=5.732)
    m.stack(115.040,39.143,48.841,63.228)
    for j,x in enumerate(windows):
        b.lathe((x,8.162,.062),[(0,4.751,c.iris[1]),(.817,4.916,c.iris[3]),
               (1.342,2.146,c.iris[3]),(5.272,1.844,c.iris[2]),
               (5.684,6.513,c.gold[3]),(6.152,6.582,c.gold[4])],16)
        hat(b,x,8.162,6.273,6.281,[c.sky,c.red,c.iris,c.juniper,c.oak][j],c.ivory)
    b.eased((88.,11.478,24.527),(26.542,9.129,1.227),.314,c.iris[2])
    b.bend([(76.,15.417,24.043),(76.,10.374,24.043),(76.,10.374,22.223)],
           .336,c.iron[3],7)
    bell(b,76.,10.374,17.614,2.572)
    b.bore((76.,10.374,16.72),(76.,10.374,17.603),.62,c.gold[3],9)
    b.eased((88.,12.724,34.744),(30.036,4.479,16.936),.532,c.iris[1])
    b.eased((88.,7.974,27.515),(24.137,13.872,1.27),.314,c.iris[2])
    hat(b,88.,10.896,28.27,10.603,c.sun,c.plum)
    m.finish()


tagged()
table()
music()
milliner()
