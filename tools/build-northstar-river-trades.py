"""Minneapolis mill district: machine shop, colorist's studio and museum."""

from math import cos, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from northstar_art import ramp
from northstar_districts import awning, lamp, nameboard, outline
from northstar_duluth import Lot
from northstar_housewares import Joinery, X, Y, Z
from northstar_navigation import panes


def wheel(m, center, r, rim, spokes, teeth):
    """Separate casting for the mill drive. Front faces -Y."""
    w = Joinery("WaterWheel", m.c)
    c = Vector(center)
    for d, width, tone in ((0., .099, 2), (.061, .071, 4), (.116, .032, 6)):
        w.hoop(c-Y*(r*d), r*.882, width*r, rim[tone], axis=Y, n=48, sides=7)
    for j in range(spokes):
        t = j*tau/spokes
        a = X*cos(t)+Z*sin(t)
        w.bore(c+a*r*.116, c+a*r*.88, r*.104, m.gold[4+j%2], 7, r*.068)
        q = c+a*r*.879
        w.bore(q-Y*.061*r, q-Y*.177*r, r*.037, m.gold[6], 7)
    for j in range(teeth):
        t = j*tau/teeth
        p = c+(X*cos(t)+Z*sin(t))*r*.981
        w.eased(p, (r*.192,r*.161,r*2.8/teeth), r*.023, rim[4], n=1,
                turn=Matrix.Rotation(-t, 3, 'Y'))
    w.lathe(c+Y*r*.142, [(i*r,k*r,ink) for i,k,ink in (
        (0.,.201,m.jet[1]),(.231,.213,m.jet[2]),(.271,.235,m.gold[4]),
        (.304,.217,m.gold[6]),(.319,.161,m.gold[3]),(.332,.107,m.jet[2]),
        (.392,.107,m.jet[3]),(.421,.078,m.jet[6]))], 12, -Y)
    w.finish()


def plinth(m, x, y, z, width, ink):
    b = m.b
    b.eased((x,y,z/2),(width,3.169,z),.262,ink[3],n=1)
    for h,r,c in ((1.739,3.478,m.ledge[2]),(3.734,1.241,m.ledge[5]),
                  (z-2.426,1.393,ink[5]),(z-.773,1.543,m.lime[5])):
        b.eased((x,y-.372,h),(width+1.578,4.113,r),.243,c,n=1)


def sawtooth(m):
    """The long seams run across each pitch to the upper row of windows."""
    b,s = m.b,m.cap
    for bay in range(5):
        l = 2.5+31*bay
        h = l+31.
        y = 12.217
        a = 124.812
        b.relief([(l,64.277),(h,64.277),(h,67.739),(l,84.472)],a,a-y,m.jet[2])
        for j in range(5):
            x = l+2.366+5.519*j
            z = 82.772-(x-l)*.542
            b.relief([(x,66.308),(x+4.218,66.308),(x+4.218,z-2.287),(x,z)],
                     y+.032,.536,m.warm if (bay*6+j)%7 in (0,3) else m.pane[3+j%2])
            b.box(x+2.103,y-.513,66.921+(z-68.991)*.4,4.509,.684,.444,m.jet[4])
        b.bore((l,y-.185,66.),(l,y-.185,84.569),.835,m.jet[4],7)
        pitch = [(l,y-1.227,84.472),(h,y-1.227,67.739),
                 (h,a+1.327,67.739),(l,a+1.327,84.472)]
        b.prism(pitch,Z*1.246,m.jet[3+bay%2])
        s.prism([Vector(p)+Z*1.253 for p in pitch],Z*1.512,m.snow[5+bay%2])
        for j in range(16):
            u = y-1.179+(a-y+2.367)*j/15
            b.bore((l,u,85.836),(h,u,69.101),.394,m.jet[5],6)
        b.bore((l,y-1.309,85.461),(l,a+1.345,85.461),.714,m.sage[5],7)
        for j in range(11):
            b.box(l-.23,y+5.593+j*10.173,76.632,.733,9.471,12.985,m.pane[3+j%2])


def museum():
    m = Lot("lineshaft","Mill crew's line shaft",160,128,72,town="Minneapolis")
    b,s = m.b,m.cap
    rect = (4.217,17.231,155.783,122.261)
    m.shell(rect,64.129,m.brick,trim=m.lime,step=8.537,row=3.514)
    m.returns(rect,[7.038,27.899,46.443],m.jet,spacing=21.419,w=11.543,h=11.956)
    for i,z in enumerate((23.731,42.191,62.697)):
        outline(b,s,rect,z,1.333,m.lime[5],over=1.289)
        outline(b,s,rect,z-1.237,.923,m.brick[2],over=.801)
        for j in range(8):
            x = 14.924+18.593*j
            if j == 3 or (i and j == 4):
                continue
            k = (i*9+j)%7
            panes(b,x,16.929,z-17.457,11.489,10.837,m.jet,k in (0,5),True)
            b.eased((x,15.458,z-17.816),(13.562,2.934,1.157),.193,m.lime[4],n=1)
    for x in (5.839,24.17,42.764,61.357,98.543,117.136,135.729,154.161):
        plinth(m,x,16.367,64.811,3.107,m.brick)
    # The casting spans two upper bays. The door sits in the left bay.
    b.front((79.972,15.357,44.615),(34.126,4.144,39.68),.842,m.lime[4],2)
    b.front((79.972,13.127,44.662),(30.573,1.748,37.734),.568,m.brick[2],2)
    for x in (72.925,87.019):
        panes(b,x,11.837,27.395,11.367,23.861,m.jet,False,True)
    m.door_at(13.538,paint=m.glaze,trim=m.lime,double=True,glass=m.warm)
    for x in (59.123,84.877):
        lamp(b,m,x,12.126,16.529,m.jet)
    m.shed((56.229,6.542,87.771,16.859),25.663,1.433,m.sage,m.jet)
    for x in (6.,154.):
        lamp(b,m,x,14.273,22.446,m.jet)
    m.cornice(rect,63.73,m.jet,step=8.451)
    sawtooth(m)
    for x,y in ((18.471,91.328),(142.493,107.124)):
        m.stack(x,y,67.32,102.897,r=5.115)
        for z in (84.371,91.419):
            b.box(x,y,z,10.936,10.935,1.167,m.jet[3])
    b.bore((80.,20.,68.),(80.,8.022,68.),4.723,m.jet[1],12)
    b.bore((80.,11.673,68.),(80.,9.729,68.),23.084,m.brick[1],48)
    b.hoop((80.,9.689,68.),22.693,.692,m.gold[3],axis=Y,n=48,sides=7)
    wheel(m,(80.,6.163,68.),20.323,m.gold,8,28)
    for x in (34.,126.):
        nameboard(b,m,"MILL" if x<80 else "MUSEUM",x,13.371,42.329,1.14,m.jet[2])
    m.finish()

def gable(m, x, width, eave, rise, near, wood):
    """Sawn bargeboards, pigmented field and snow on both rakes."""
    b = m.b
    left,right = x-width*.5, x+width*.5
    b.relief([(left,eave-.368),(right,eave-.368),(x,eave+rise)],
             35.558,35.558-near,wood[2])
    for sign in (-1,1):
        p = Vector((x+width*.5*sign, near-1.428, eave))
        q = Vector((x, p.y, eave+rise))
        roof = [p,q,q+Y*25.761,p+Y*25.761]
        if sign > 0:
            roof.reverse()
        b.prism(roof,Z*1.054,wood[4])
        m.cap.prism([v+Z*1.066 for v in roof], Z*1.016, m.snow[6])
        b.bore(p,q,1.129,wood[5],8)
        b.bore(p-Z*1.188,q-Z*1.188,.453,m.lime[6],7)
        for u in (6.,11.,16.):
            b.bore(p+Y*u+Z*1.217,q+Y*u+Z*1.217,.39,wood[5],6)
    b.eased((x,near-1.317,eave),(width+2.665,2.781,1.189),.276,m.lime[5])
    b.bore((x,near,eave+rise),(x,near,eave+rise+3.773),.413,m.jet[4],8)
    b.lathe((x,near,eave+rise+2.141),[(0.,.562,m.gold[2]),(.479,1.057,m.gold[3]),
            (1.292,1.057,m.gold[5]),(2.476,.119,m.gold[6])],8)


def paint_sign(m, violet):
    b,c = m.b,m.c
    # A tiny gap below the palette, the thumb hole and the brush ferrule
    # remain legible at the default camera's steep viewing angle.
    for sign in (-1,1):
        a = Vector((56.+sign*11.971,7.412,35.376))
        q = Vector((56.-sign*10.247,7.412,52.863))
        d = (q-a).normalized()
        b.bore(a,q,1.156,c.oak[4],8,.823)
        b.bore(q,q+d*3.668,1.247,m.gold[4],8)
        b.bore(q+d*3.668,q+d*7.115,1.293,m.red[4] if sign==1 else c.teal[5],8,.232)
    def path(x,z,s):
        return [(x+s*(10.926*cos(a)+1.692*sin(a*2.)),
                 z+s*(7.947*sin(a)+.773*cos(a*3.))) for a in (j*tau/32 for j in range(32))]
    b.relief(path(56.,44.,1.047),7.651,1.326,c.oak[2])
    b.relief(path(56.,44.,1.),6.402,.511,c.ivory[6])
    for x,z,r,ink in ((51.742,40.692,1.991,violet[1]),(48.497,44.769,1.733,c.teal[4]),
                      (52.953,48.022,1.669,c.red[4]),(58.724,49.162,1.648,c.sun[4]),
                      (62.758,45.924,1.749,c.juniper[5]),(61.421,41.099,1.687,violet[4])):
        b.bore((x,6.041,z),(x,5.354,z),r,ink,12,r*.864)


def pencils(m):
    b,c = m.b,m.c
    for i,(paint,k) in enumerate(((c.teal,1.214),(c.red,1.),(c.sun,.925),(c.iris,1.08))):
        p = Vector((12.424+i*5.317,9.872,31.741))
        t = p+Vector(((i-1.5)*1.148,0.,14.717*k))
        u = (t-p).normalized()
        b.bore(p,t,2.29,paint[4],6)
        b.bore(t,t+u*4.087,2.29,c.oak[7],6,.579)
        b.bore(t+u*4.087,t+u*5.676,.593,paint[3],6,.097)
    b.front((20.382,9.919,33.035),(24.261,5.222,5.445),1.186,m.jet[3])
    for z in (31.367,34.697):
        b.box(20.382,7.126,z,23.969,.684,.614,c.gold[5])


def studio():
    m = Lot("palettehouse","Copper river in afternoon light",96,64,56,town="Minneapolis")
    b,c = m.b,m.c
    violet = ramp("Madder lake","201837 382046 522b57 793b71 9e507e c27aa4 d89eba ebc6e0",.51)
    rect = (4.247,14.396,91.753,59.481)
    m.shell(rect,30.703,m.brick,trim=m.lime)
    m.returns(rect,[7.021],violet,spacing=17.913,w=10.437,h=12.632,arch=True)
    for x in (15.91,33.613,79.766):
        panes(b,x,13.743,5.962,13.671,12.774,m.glaze,False,True)
        b.eased((x,12.833,5.527),(16.276,3.271,1.866),.188,m.lime[5])
    m.door_at(11.823,paint=violet,trim=m.lime,double=True,glass=m.sea)
    for x in (43.476,68.524):
        lamp(b,m,x,11.668,17.862,violet)
    for x in (5.862,90.138):
        plinth(m,x,13.743,30.796,3.231,m.brick)
    awning(b,m.cap,m,56.,13.145,28.014,28.171,9.687,3.124,7,violet,m.milk)
    m.cornice(rect,30.217,m.lime)
    m.hip((1.974,11.451,94.026,62.459),32.168,15.637,violet,ridge=(.627,.087),trim=m.jet)
    # The long run of north windows of the painting loft.
    b.eased((48.,42.791,46.054),(62.471,13.571,10.661),.531,m.jet[2],n=1)
    for j in range(9):
        x = 21.128+6.718*j
        b.box(x,49.726,45.662,5.829,.684,7.661,m.pane[3+j%2])
        b.box(x,35.618,49.367,5.827,.763,2.918,m.sea if j%4==2 else m.pane[2])
    m.shed((15.331,33.769,80.669,51.813),53.213,1.724,m.sage,m.glaze,10)
    gable(m,56.,46.113,31.427,27.156,9.719,violet)
    paint_sign(m,violet)
    pencils(m)
    m.finish()


def machine_shop():
    m = Lot("pencilgear","Mark both ends of the board",96,64,40,town="Minneapolis")
    b,c = m.b,m.c
    rect = (4.385,16.027,91.615,59.716)
    m.shell(rect,32.626,m.brick,trim=m.ledge)
    m.returns(rect,[7.024],m.sage,spacing=18.724,w=12.371,h=14.654)
    plinth(m,6.153,15.216,32.744,3.447,m.jet)
    plinth(m,89.847,15.216,32.744,3.447,m.jet)
    for x in (17.821,62.911,79.547):
        panes(b,x,15.211,6.241,13.792,15.703,m.sage,False,False)
        b.eased((x,14.581,5.786),(15.816,3.139,1.411),.213,m.ledge[5])
    m.door_at(12.294,paint=c.oak,trim=m.jet,double=True,glass=m.warm)
    for x in (27.182,52.818):
        lamp(b,m,x,13.286,18.403,m.jet)
    # The ends of the boards are marked in blue pencil.
    for k in range(3):
        y = 7.33+1.773*k
        for i in range(3-k):
            z = 1.09+i*1.968
            b.eased((70.811,y,z),(26.+k*2.148,1.676,1.941),.138,c.oak[4+(i+k)%3],n=1)
            for sign in (-1,1):
                b.box(70.811+sign*(10.399+k),y-.854,z,.438,.079,1.952,m.blue[1])
    for x in (60.372,81.249):
        b.eased((x,8.482,3.338),(1.161,5.442,6.614),.183,m.jet[3])
    awning(b,m.cap,m,48.,15.014,29.788,78.765,10.471,4.216,15,c.sun,m.milk)
    m.cornice(rect,32.237,m.jet)
    m.hip((1.945,12.387,94.055,62.431),34.098,14.663,m.sage,ridge=(.786,.057),trim=m.jet)
    for x in (16.412,69.731):
        b.eased((x,35.316,48.951),(11.212,10.678,6.189),.317,m.jet[2])
        for i in range(4):
            b.box(x,29.731,47.834+1.097*i,9.127,1.283,.638,m.jet[5])
        m.hip((x-7.224,28.117,x+7.224,42.519),52.223,3.338,m.sage,ridge=(.069,.093))
    m.stack(84.287,46.491,35.971,59.744,r=3.561)
    b.front((40.,13.311,41.781),(24.881,6.273,24.342),2.167,m.gold[4])
    b.front((40.,9.989,41.781),(23.542,1.763,22.925),1.711,m.jet[1])
    b.bore((40.,10.911,42.),(40.,6.949,42.),2.138,m.jet[3],8)
    wheel(m,(40.,6.977,42.),9.736,m.gold,6,12)
    nameboard(b,m,"TOOLS",66.161,12.154,33.619,.878,m.jet[2])
    m.finish()


museum()
studio()
machine_shop()
