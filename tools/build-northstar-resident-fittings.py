"""Furnish the four playable homes in the yards behind the Minneapolis flats."""

from math import cos, sin, tau
from pathlib import Path
import sys

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))

import bpy

from northstar_art import MODELS, SOURCE, begin, export
from northstar_court_goods import hat, keyboard, loaf, soup, umbrella
from northstar_housewares import HousePaint, Joinery, Y
from northstar_millwork import bottle, pit_lamp
from northstar_shop_trim import boardwall, hutch, star, wainscot, worktop
from northstar_workshop_exhibits import display
from northstar_workshop_windows import view
from northstar_workbenches import bell


def parcel(b,x,y,z,w,ink):
    c=b.c
    b.eased((x,y,z+.259*w),(w,w*.803,.518*w),.499,ink[3])
    b.box(x,y,z+.266*w,.079*w,.818*w,.528*w,c.wool[5])
    b.box(x,y,z+.271*w,1.02*w,.077*w,.535*w,c.wool[5])
    b.box(x+.212*w,y-w*.407,z+.373*w,.297*w,.18,.193*w,c.paper[6])


def spool(b,x,y,z,r,ink):
    c=b.c
    b.lathe((x,y,z),[(0.,r,c.ash[2]),(.273*r,r,c.ash[4]),
         (.314*r,.852*r,ink[3]),(1.637*r,.861*r,ink[4]),
         (1.684*r,r,c.ash[3]),(1.923*r,r,c.ash[5]),(1.923*r,.241*r,c.ash[5]),
         (1.514*r,.218*r,c.ash[1])],12)
    for i in range(3):
        b.hoop((x,y,z+(.652+.281*i)*r),.84*r,.058*r,ink[5],n=12,sides=4)


def record_book(b,x,y,z,r,cover):
    c=b.c
    b.folio((x,y,z),r*1.427,r,r*.132,cover)
    for i in (-1,1):
        b.eased((x+i*.334*r,y,z+.157*r),(.662*r,r*.958,.059*r),.24,c.paper[4],n=2)
        for j in range(4):
            b.box(x+i*.324*r,y+r*(.281-.146*j),z+.192*r,.458*r,.028*r,.111,c.ash[3])


def shelves(b,kind,tools):
    c=b.c
    if kind=="coatcheck":
        for i in range(3):
            x=7.588+8.33*i
            parcel(b,x,18.58,13.593,7.534,(c.ash,c.sky,c.sun)[i])
            parcel(b,x,19.46,23.62,7.835,(c.teal,c.red,c.wool)[i])
        if tools:
            bell(b,9.48,7.277,12.433,4.532)
            record_book(b,21.64,7.148,12.458,8.342,c.juniper)
        else:
            hat(b,9.73,7.519,12.457,5.927,c.iron,c.red)
            parcel(b,22.24,7.406,12.456,9.941,c.red)
    elif kind=="tomatosoup":
        for i in range(6):
            bottle(b,6.184+i*3.87,18.421,23.64,1.39,i%3!=0,9)
        for i in range(3):
            x=7.53+i*8.319
            if tools:
                loaf(b,x,18.334,13.621,1.226)
            else:
                soup(b,x,19.67,13.621,3.669)
        for i in range(2):
            if tools:
                soup(b,8.881+i*14.184,7.271,12.42,4.864,True)
            else:
                loaf(b,9.126+i*13.875,7.287,12.42,1.628)
    elif kind=="pianoparlor":
        for z in (13.661,23.65):
            for i in range(8):
                b.book((4.178+i*3.09,18.456,z),(2.735,7.061,6.912+i%3),
                       (c.red,c.iris,c.juniper,c.wool,c.sky)[(i+int(z)+tools)%5])
        pit_lamp(b,7.832,7.157,12.473,.687)
        record_book(b,20.417,7.516,12.484,10.784,c.red)
    else:
        colors=(c.plum,c.sky,c.teal,c.red,c.juniper)
        for i in range(5):
            spool(b,6.017+i*4.982,18.715,23.587,2.265,colors[i])
        for i in range(2):
            hat(b,9.681+i*12.578,19.15,13.589,5.952,colors[1+i+tools],c.gold)
        if tools:
            bell(b,7.773,7.793,12.472,4.597)
            hat(b,20.132,7.567,12.475,5.765,c.red,c.iris)
        else:
            for i in range(4):
                spool(b,6.647+i*6.242,7.317,12.478,2.467,colors[3-i])
    b.finish()


def coatcheck(b):
    c=b.c
    # Stand the knitted thumb proud of the front of the claim tray.
    parcel(b,9.841,20.969,12.843,12.243,c.ash)
    record_book(b,22.837,21.617,12.848,8.843,c.juniper)
    b.eased((16.,9.624,13.294),(23.681,11.848,.888),.794,c.oak[2])
    b.front((14.548,10.178,20.282),(10.534,5.116,11.971),4.644,c.red[4],n=6)
    b.front((14.55,10.052,15.311),(10.862,5.655,3.332),1.377,c.wool[5])
    for i in range(8):
        b.front((10.493+i*1.162,7.249,15.385),(.782,.334,2.733),.273,c.wool[4])
    b.bore((17.882,10.098,18.262),(21.278,9.544,20.346),2.691,c.red[4],12)
    b.front((21.255,9.337,20.541),(5.462,4.934,5.661),2.608,c.red[4],n=6)
    star(b,21.417,6.923,20.786,2.495,c.sun[6])
    for x in (8.635,23.175):
        b.bore((x,9.058,13.631),(x,9.058,14.113),.616,c.gold[4],7)
    b.finish()
    b=worktop(c,"coatcheck",name="Umbrellas")
    for i,(x,y,r) in enumerate(((9.59,21.719,7.651),(22.814,19.097,6.297))):
        b.bore((x,y,12.843),(x,y,14.342),3.761,c.iron[2],12)
        b.bore((x,y,14.342),(x,y,18.576),1.644,c.gold[4],8)
        umbrella(b,x,y,14.227+r*1.313,r,(c.red,c.iris)[i])
    for x in (11.565,20.435):
        b.eased((x,8.011,14.242),(7.186,9.463,2.739),2.129,c.red[3])
        b.lathe((x,9.852,14.121),[(0.,3.318,c.red[3]),(5.186,3.522,c.red[4]),
             (6.345,3.666,c.sun[5]),(6.355,2.864,c.iron[2]),(3.753,2.679,c.iron[1])],12)
    b.finish()


def millinery(b):
    c=b.c
    for i in range(3):
        hat(b,11.834,19.311,12.846+2.501*i,9.768-i*1.794,
            (c.teal,c.sun,c.iris)[i],(c.red,c.iron,c.sun)[i])
    for i in range(2):
        spool(b,24.397,14.872+i*8.891,12.851,3.539,(c.sky,c.red)[i])
    pink=c.iris
    for sign in (-1,1):
        b.bore((15.788,7.129,15.592),(15.788+sign*7.03,7.679,15.761),
               .934,pink[5],10,3.472)
        b.bore((15.788+sign*7.143,7.676,15.762),(15.788+sign*6.612,7.671,15.762),
               2.71,pink[3],10,1.237)
    b.front((15.778,7.148,15.716),(3.71,4.036,4.265),1.395,pink[5])
    b.finish()


def backboards(b,kind):
    boardwall(b,kind,32.)
    first=len(b.points)
    boardwall(b,kind,32.)
    for p in b.points[first:]:
        p.x+=32.


def tomatosoup(b):
    c=b.c
    for i in range(2):
        x=9.058+i*13.913
        y=20.898-i*10.433
        b.eased((x,y,12.937),(13.183,11.867,.193),1.309,c.iris[5])
        soup(b,x,y,13.026,5.396)
        b.bore((x+3.664,y-3.987,13.042),(x+5.322,y+.428,14.326),.28,c.iron[6],7)
    loaf(b,9.736,7.067,12.863,1.624)
    record_book(b,22.683,23.669,12.853,8.345,c.red)
    b.finish()
    b=Joinery("Kitchen",c)
    backboards(b,"tomatosoup")
    b.eased((15.437,15.276,7.228),(28.388,22.823,14.464),1.366,c.juniper[2])
    for x in (8.68,22.194):
        b.front((x,3.778,7.836),(12.747,1.121,12.781),.918,c.juniper[4])
        b.front((x,3.167,7.733),(10.773,.394,10.166),.911,c.juniper[3])
        b.knob((x+(3.879 if x<16. else -3.879),2.708,10.157),.812)
    # Ceramic apron sink with rolled lip, a plug and a curved brass tap.
    b.eased((15.264,14.013,13.68),(29.496,25.854,3.681),1.551,c.ivory[6])
    b.eased((15.264,12.317,15.546),(22.163,15.134,.791),.774,c.sky[5])
    for x in (3.172,27.356):
        b.eased((x,12.783,15.861),(4.183,22.252,2.099),1.893,c.ivory[5])
    for y in (3.475,21.556):
        b.eased((15.237,y,15.856),(24.576,4.112,2.019),1.138,c.ivory[5])
    b.bore((15.264,11.691,15.698),(15.264,11.691,16.041),1.007,c.iron[2],9)
    b.bore((15.264,22.731,16.56),(15.264,22.731,22.348),.752,c.gold[3],10)
    b.bend([(15.264,18.498+4.233*cos(i*tau/28),22.346+4.221*sin(i*tau/28))
            for i in range(15)],.665,c.gold[5],8)
    for x in (10.54,19.99):
        b.bore((x,22.534,16.601),(x,22.534,18.271),1.353,c.iron[4],9)
        b.eased((x,22.549,18.412),(4.192,1.593,1.245),.684,c.gold[4])
    b.eased((15.126,21.686,28.12),(26.573,9.251,1.138),.315,c.ash[3])
    for i in range(5):
        bottle(b,5.483+4.891*i,20.648,28.651,1.494,i%2==0,9)
    b.eased((46.711,15.211,7.436),(30.448,22.617,14.797),1.994,c.iron[2])
    b.eased((46.711,14.613,14.713),(31.784,23.283,2.217),.934,c.iron[4])
    b.front((46.611,3.671,7.423),(24.759,1.42,9.38),1.672,c.iron[1])
    b.front((46.611,2.908,6.424),(19.637,.291,5.065),1.222,c.plum[1])
    b.bore((36.721,2.386,11.347),(56.528,2.386,11.347),.593,c.gold[4],9)
    for x in (39.377,54.138):
        b.hoop((x,14.465,15.977),6.182,.751,c.iron[1],n=16,sides=7)
    soup(b,39.369,14.437,16.367,7.791,True)
    b.bore((54.157,14.397,16.4),(54.157,14.397,17.445),6.623,c.iron[3],13)
    b.bore((54.157,14.397,17.37),(54.157,14.397,17.791),5.958,c.red[2],13)
    b.bore((54.157,14.397,17.679),(54.157,14.397,19.882),1.739,c.iron[1],9)
    b.bore((35.337,23.713,31.631),(59.759,23.713,31.631),.594,c.gold[4],10)
    for i in range(3):
        x=43.671+i*6.858
        b.bore((x,23.637,31.878),(x,23.546,25.149),.483,c.ash[3],7)
        b.bore((x,23.821,25.151),(x,22.358,25.151),2.53,c.iron[6],9)
    b.finish()


def pianoparlor(b):
    c=b.c
    for x in (4.445,27.552):
        for y in (11.149,24.852):
            b.lathe((x,y,0.),[(0.,1.548,c.walnut[2]),(.851,1.696,c.walnut[4]),
                 (5.316,1.095,c.walnut[3]),(6.224,1.762,c.walnut[4]),
                 (8.811,1.532,c.walnut[2])],9)
    b.eased((16.,17.795,8.062),(27.995,18.314,2.899),1.483,c.walnut[2])
    b.cushion((16.,17.864,10.763),27.544,17.917,3.638,c.iris[4],c.sun[5])
    for x in (7.418,16.,24.582):
        b.bore((x,18.271,11.832),(x,18.271,12.623),.533,c.gold[4],9)
    record_book(b,21.117,18.641,12.418,9.515,c.sky)
    b.eased((15.871,4.847,1.582),(17.562,6.42,3.127),.824,c.walnut[3])
    b.eased((15.871,4.848,3.195),(18.837,7.492,1.155),.364,c.ash[4])
    b.finish()
    b=Joinery("Piano",c)
    backboards(b,"pianoparlor")
    b.eased((32.,19.624,15.057),(58.741,11.827,30.071),1.561,c.walnut[2])
    b.eased((32.,19.936,30.174),(60.831,13.465,2.416),.752,c.walnut[4])
    b.box(32.,13.333,29.341,57.227,.861,.536,c.gold[3])
    for x in (5.294,58.706):
        b.lathe((x,8.537,.112),[(0.,1.997,c.walnut[2]),(2.445,2.266,c.walnut[4]),
            (4.141,1.543,c.walnut[3]),(7.412,1.839,c.walnut[4]),
            (9.662,1.216,c.walnut[2]),(13.989,2.256,c.walnut[3])],10)
        b.eased((x,10.448,14.734),(4.621,14.363,5.678),1.274,c.walnut[3])
        b.bore((x,10.537,17.08),(x,10.537,17.986),1.024,c.gold[5],8)
    for x in (13.821,32.,50.179):
        b.front((x,13.651,22.938),(17.527,1.593,10.636),1.44,c.walnut[4])
        b.front((x,12.811,22.938),(15.563,.513,8.847),1.64,c.walnut[2])
        b.front((x,12.599,22.937),(14.774,.483,8.128),1.21,c.walnut[3])
    keyboard(b,32.,9.127,14.53,52,48.47,8.878)
    b.box(28.179,11.927,16.484,40.694,1.047,.492,c.red[5])
    for x in (28.386,32.,35.614):
        b.eased((x,10.376,2.218),(2.168,9.406,1.329),.907,c.gold[5])
    b.eased((32.,10.095,18.281),(21.837,4.87,1.093),.678,c.walnut[4])
    for x in (26.842,37.158):
        b.front((x,10.449,23.682),(10.248,1.266,10.329),.571,c.paper[5])
        for k in range(5):
            b.box(x,9.767,22.14+k*.806,8.522,.19,.174,c.ash[2])
        for k in range(4):
            u=x+1.927*(k-1.5)
            v=22.134+.596*((int(x)+k*3)%6)
            b.bore((u,9.807,v),(u,9.408,v),.418,c.iron[1],8)
            b.box(u+.316,9.444,v+.659,.226,.321,1.585,c.iron[2])
    for x in (10.25,53.75):
        b.lathe((x,19.611,31.31),[(0.,2.443,c.gold[3]),(.61,2.331,c.gold[4]),
             (1.281,.731,c.gold[3]),(2.619,1.055,c.gold[4]),
             (3.264,1.179,c.gold[5]),(3.416,.885,c.wool[6]),(5.676,.851,c.wool[5])],9)
    b.finish()


def build(kind,title,craft):
    begin(title)
    c=HousePaint()
    display(c,kind)
    view(c,kind)
    wainscot(c,kind)
    for tools in (False,True):
        shelves(hutch(c,kind,tools),kind,tools)
    craft(Joinery("Bench",c) if kind=="pianoparlor" else worktop(c,kind))
    export(MODELS/"northstar_furnishings"/(kind+".glb"))
    bpy.context.preferences.filepaths.save_version=0
    bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE/(kind+".blend")),compress=True)


build("coatcheck","Rae and Dee | The star on the thumb",coatcheck)
build("tomatosoup","Joan and Orr | The soup printer",tomatosoup)
build("pianoparlor","Dot and Jan | The early downbeat",pianoparlor)
build("millinery","Ida and Nel | A bell from the old shop",millinery)
