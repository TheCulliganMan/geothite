"""Etta's court, double-handled birthday mugs and arched brick kiln."""

from math import cos, pi, sin
from pathlib import Path
import sys

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

import bpy

from northstar_art import MODELS, SOURCE, begin, export
from northstar_housewares import HousePaint, Joinery
from northstar_pitched import hip
from northstar_residences import Home
from northstar_shop_trim import boardwall, hutch, wainscot, worktop
from northstar_workshop_windows import view
from northstar_winona import flue


def cup(b,x,y,z,r,glaze,*,crack=False,single=False):
    # A thrown foot, a lip rolled back in and handles large and small.
    # The crack follows the taper of the bowl onto the lip.
    c=b.c
    profile=[
        (0.,.558,glaze[2]),(.129,.596,glaze[4]),(.218,.553,glaze[5]),
        (.281,.746,glaze[2]),(.457,.857,glaze[3]),(1.332,.985,glaze[4]),
        (1.451,.987,c.wool[6]),(1.489,1.017,glaze[3]),(1.589,1.017,glaze[5]),
        (1.617,.882,c.wool[6]),(1.483,.842,glaze[3]),(.58,.741,glaze[2]),
        (.412,.612,glaze[1]),(.382,.169,glaze[2]),
    ]
    b.lathe((x,y,z),[(h*r,w*r,ink) for h,w,ink in profile],24)
    for sign in (-1.,1.):
        if single and sign<0.:
            continue
        h=.383 if sign<0 else .469
        width=.543 if sign<0 else .714
        b.bend([(x+r*sign*(.849+width*sin(pi*j/12.)),y,
                z+r*(.894+h*cos(pi*j/12.))) for j in range(13)],.124*r,glaze[4],8)
    if single:
        return
    b.hoop((x,y,z+r*.544),.873*r,.061*r,c.wool[6],n=24,sides=5)
    for i in range(11):
        u=2.*pi*i/11.
        def at(t,a):
            radius=r*(.79+.167*t)
            return (x+radius*sin(u+a),y-radius*cos(u+a),z+r*t)
        b.prism([at(.732,0.),at(.982,.161),at(1.234,0.),at(.982,-.161)],
                (-.087*r*sin(u),.087*r*cos(u),0.),c.sun[5] if i==0 else c.ivory[5])
    if crack:
        b.bend([(x+r*u,y-r*v,z+r*t) for u,v,t in [
            (.266,.831,1.622),(.311,.976,1.598),(.259,.989,1.249),
            (.43,.875,1.031),(.32,.871,.782),(.391,.836,.583)]],
            r*.046,c.iron[1],6)


def facade():
    m=Home("twocups","Minneapolis | Two handles in the kiln court",back=27.547,eave=29.67)
    b,c,s=m.body,m.c,m.s
    m.house(m.brick,m.ledge,m.blue,crown=m.sage,seed=809)
    hip(b,s,m,m.roof,m.eave-.187,7.016,11.652,m.blue,m.milk,seed=164)
    flue(b,s,m,9.426,19.657,29.279,48.878,m.brick)
    m.entrance(24.,c.ash,m.sand)
    m.bay(8.767,6.777,m.sage,y=10.453,z=7.436,n=1)
    m.bay(47.294,21.583,m.sage,y=10.773,z=7.784,h=13.625,n=3,bow=1.729)
    b.eased((47.618,7.579,7.232),(22.836,8.647,1.479),.409,m.pale[5])
    for i,glaze in enumerate((c.teal,c.red)):
        cup(b,42.114+10.593*i,6.827,7.939,3.071,glaze)
    for x in (37.511,57.482):
        b.eased((x,7.954,3.531),(2.651,5.538,6.722),.26,m.sage[2])
    # A third, full-size example can be seen from the grain exchange.
    b.eased((24.,10.177,30.159),(25.782,15.219,2.253),.519,m.milk[5])
    cup(b,24.,8.814,31.253,7.642,c.teal)
    s.lathe((24.,8.814,43.264),[(0.,6.841,m.snow[5]),(.942,6.913,m.snow[6]),
                                (1.371,4.18,m.snow[6]),(1.731,.175,m.snow[6])],16)
    m.save()


def kiln(c):
    b=Joinery("Kiln",c)
    for x in (0.,32.):
        before=len(b.points)
        boardwall(b,"kilnroom",32.)
        for p in b.points[before:]:
            p.x+=x
    b.eased((32.,16.233,1.497),(61.518,28.997,2.914),.64,c.iron[2])
    for i in range(6):
        z=3.037+i*4.676
        for j in range(7):
            x=3.48+j*8.157
            b.eased((x+4.072,15.763,z+2.249),(8.069,22.652,4.547),
                    .198,c.ash[3+(i+j*5)%3],n=1)
    for h in (5.221,21.236,31.488):
        b.eased((32.,15.811,h),(58.118,23.689,1.344),.244,c.iron[2])
    b.eased((32.,15.814,33.083),(60.884,25.669,2.368),.346,c.ash[5])
    for i in range(4):
        u=10.729+i*14.179
        cup(b,u,14.831,34.271,3.592,(c.teal,c.juniper,c.ivory,c.red)[i],single=True)
    for i in range(13):
        def edge(t,r):
            a=pi*(i+t)/13
            return 32.+r*cos(a),13.657+r*sin(a)
        b.relief([edge(.024,11.474),edge(.024,16.777),edge(.977,16.777),edge(.977,11.474)],
                 5.314,3.731,c.ash[4+i%2])
    b.front((32.,3.521,14.061),(23.562,2.522,19.482),6.587,c.iron[1])
    b.front((32.,2.779,13.862),(20.527,2.363,16.489),5.591,c.iron[3])
    b.front((32.,1.817,15.466),(13.472,1.338,8.367),3.287,c.iron[1])
    b.front((32.,1.137,15.356),(11.138,.632,6.489),2.738,c.sun[3])
    for x in (28.858,32.,35.142):
        b.bore((x,.777,12.432),(x,.773,18.571),.432,c.iron[2],7)
    for x in (13.31,50.69):
        b.bore((x,3.933,24.511),(x,1.978,24.511),3.812,c.gold[3],14)
        b.bore((x,2.143,24.511),(x,1.721,24.511),3.264,c.ivory[6],14)
        b.bore((x,1.533,24.511),(x+1.797,1.528,26.271),.311,c.iron[1],6)
        for i in range(3):
            b.front((x,3.737,10.771+i*2.466),(7.111,2.434,1.128),.317,c.iron[2])
    b.finish()


def room():
    begin("Etta and Oto | One of the rims rings")
    c=HousePaint()
    kind="kilnroom"
    view(c,kind)
    wainscot(c,kind)
    kiln(c)
    for tools in (False,True):
        b=hutch(c,kind,tools)
        for row in range(2):
            for j in range(3):
                ink=(c.juniper,c.wool,c.sun,c.red,c.sky)[(j+2*row+int(tools))%5]
                cup(b,7.791+j*7.867,19.783,13.704+row*9.881,2.741,ink,single=True)
        for i in range(2):
            cup(b,9.076+i*12.964,7.633,12.47,4.179,c.sun if tools else c.teal,single=True)
        b.finish()
    for broken in (False,True):
        b=worktop(c,kind,name="Crack" if broken else "Bench")
        b.lathe((15.972,16.062,12.889),[(0.,11.218,c.ash[2]),(.945,11.795,c.ash[4]),
                     (1.734,11.621,c.ash[5]),(1.864,10.34,c.ash[4])],24)
        cup(b,15.751,16.778,14.752,7.932,c.red if broken else c.teal,crack=broken)
        b.bore((9.412,2.191,13.193),(21.214,2.673,13.218),.482,c.iron[5],7)
        b.eased((23.425,2.698,13.266),(5.771,3.933,.981),.958,c.iron[5])
        b.eased((23.433,2.684,13.536),(4.741,2.983,.534),.628,c.iron[3])
        b.finish()
    export(MODELS/"northstar_furnishings"/(kind+".glb"))
    bpy.context.preferences.filepaths.save_version=0
    bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE/(kind+".blend")),compress=True)


facade()
room()
