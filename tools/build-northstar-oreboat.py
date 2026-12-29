"""North Bell • riveted ore carrier hull and recessed boarding gate."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Duluth • North Bell hull")
c=HousePaint()

from northstar_farmstead import brace, star
from northstar_navigation import rotate
from northstar_shipyard import (CTR, DECK, STATIONS, Laker, bollard, cable, deck, half, letter_band,
                                life_ring, plate_frame, plate_point, porthole, rail)
from northstar_yard import exhibit


m=Laker(c)
red=m.paint
cream=m.enamel
blue=m.iron
ice=m.snow
brass=c.gold
spar=m.spar



def hull(b,snow):
    # Bow flare and a little more freeboard aft. Split the shell at the
    # boarding gate so the stair is recessed into an actual opening.
    spans=list(zip(STATIONS,STATIONS[1:]))
    for i,((x0,_),(x1,_)) in enumerate(spans):
        for s in (-1,1):
            a,q=(x0,x1) if s==-1 else (x1,x0)
            def point(x,v,extra=0.):
                return plate_point(x,s,deck(x)+v if v<0 and v>=-3.5 else v,extra)
            for j,(bottom,top,p0,p1,color) in enumerate([
                    (-6.731,1.294,-.341,.076,blue[1]),
                    (1.294,2.453,.076,.176,blue[3]),
                    (2.453,3.119,.176,.016,blue[2]),
                    (3.119,5.281,.016,0.,red[1]),
                    (5.281,11.,0.,0.,red[2]),
                    (11.,19.142,0.,0.,red[3+(i+1)%2]),
                    (19.142,25.583,0.,0.,red[4+i%2]),
                    (25.583,-3.223,0.,.083,red[4]),
                    (-3.223,-2.391,.083,.196,red[0]),
                    (-2.391,-1.183,.196,.241,cream[5]),
                    (-1.183,-.551,.241,.318,cream[3]),
                    (-.551,-.006,.318,.129,blue[2])]):
                if s==-1 and x0==44.5 and top<=19.142 and j<6:
                    continue
                b.panel([point(a,bottom,p0),point(q,bottom,p0),point(q,top,p1),
                         point(a,top,p1)],color)
            rail(b,m,[point(a,-.01,-min(half(a),2.37)),point(q,-.01,-min(half(q),2.37))],
                 h=6.353,pitch=10.486)
        def strip(x):
            return [plate_point(x,s,deck(x)-.006,.129) for s in (-1,1)]
        lo,hi=strip(x0),strip(x1)
        b.panel([lo[0],hi[0],hi[1],lo[1]],m.deck[3])
        for s in (-1,1):
            for offset,span,z,color in ((.219,4.357,.017,m.deck[2]),(4.484,1.104,.034,cream[4])):
                loop=[plate_point(x,s,deck(x)+z,-min(edge,half(x)*.98)) for x,edge in (
                      (x0,offset),(x1,offset),(x1,offset+span),(x0,offset+span))]
                b.panel(loop[::-s],color)
            # A roll of powder gathers on the windward side of the rail.
            if 9.8<x0 and x1<467.:
                drift=[]
                for x in (x0,x1):
                    margin=5.31+.923*cos(.27*x)
                    drift.append([plate_point(x,s,deck(x)+z,-depth)
                                  for depth,z in ((.206,.023),(1.212,.988),(margin,.651),(margin+1.431,.046))])
                for k in range(3):
                    snow.panel([drift[0][k],drift[1][k],drift[1][k+1],drift[0][k+1]][::-s],ice[5+k%2])
    rail(b,m,[(3.479,CTR-15.64,deck(3.1)),(3.479,CTR+15.64,deck(3.1))],h=6.353)
    for i in (0,-1):
        x=STATIONS[i][0]
        for lo,hi,color in [(-6.731,3.119,blue[1]),(3.119,11.,red[2]),
                              (11.,deck(x)-2.391,red[3]),(deck(x)-2.391,deck(x),cream[4])]:
            p=[plate_point(x,s,z,.162 if z==deck(x) else .024)
               for s,z in ((-1,lo),(1,lo),(1,hi),(-1,hi))]
            b.panel(p if i==-1 else p[::-1],color)
    for s in (-1,1):
        rotate(b)
        # Raised weld beads and a thin angular return below each steel plate.
        for z in [5.321,11.201,19.274]:
            line=[plate_point(x,s,z,.051) for x,_ in STATIONS if not (44.5<x<67.5)]
            if z<19 and s==-1:
                b.bend(line[:7],.136,red[1],5)
                b.bend(line[7:],.136,red[1],5)
            else:b.bend(line,.136,red[1],5)
        for j in range(12):
            for k,z in enumerate([5.238,11.19,19.22]):
                x=78.116+j*29.546+k*9.879
                if 178.<x<311. and k==1:
                    continue
                end=(11.26,19.3,deck(x)-3.141)[k]
                b.bore(plate_point(x,s,z,.039),plate_point(x,s,end,.039),.164,red[2],5)
                for t in range(3):
                    p=plate_point(x+.827,s,z+.797+t*1.969,.049)
                    b.bore(p,p+Y*s*.213,.192,red[5],6)
        for i in range(21):
            x=78.641+17.127*i
            plate_frame(b,x,s,deck(x)-5.907,.092)
            b.front((0,-.083,0),(5.734,.642,2.153),.467,red[5],n=1)
            b.front((0,-.446,.163),(5.333,.289,1.407),.347,blue[0],n=1)
            if 174.<x<319.:continue
            length=3.491+5.193*cos(i*.93)**2
            b.panel([(-1.54,-.106,-.636),(-1.213,-.108,-length),(-.236,-.103,-3.472),
                     (.814,-.102,-.699)],m.rust[2])
        for j,x in enumerate([12.827,36.122,81.321,95.447,109.773,376.223,390.114,404.673,419.215]):
            plate_frame(b,x,s,15.236,.061)
            porthole(b,m,0,0,0,2.979,lit=j%4==1)
        for x in [27.116,431.618]:
            for j in range(6):
                z=3.109+1.431*j
                plate_frame(b,x,s,z,.313)
                b.box(0,0,0,2.079+(j%2)*2.075,.234,.561,cream[5])
        plate_frame(b,248.217,s,14.771,.412)
        letter_band(b,m,0,0,0,2.006)
        for x in (-52.318,52.318):
            star(b,(x,-.176,0),4.307,brass)
    rotate(b)



def hawse(b,s):
    plate_frame(b,447.812,s,deck(447.)-8.445,1.063)
    b.front((0,0,0),(16.411,2.773,7.129),2.767,red[2])
    b.front((0,-1.387,.023),(13.491,1.281,5.173),2.453,blue[0])
    b.hoop((0,-2.413,-.7),2.569,.734,blue[4],-Y,14)
    b.bore((0,-3.1,-1.076),(0,-5.188,-12.626),1.677,blue[2],8,1.308)
    b.bore((0,-5.188,-12.513),(0,-3.641,-12.513),2.197,blue[1],10)
    for j in (-1,1):
        p=(j*7.086,-4.251,-9.133)
        b.bend([(0,-4.781,-12.63),(j*4.327,-4.592,-11.936),p],1.388,blue[2],7)
        b.relief([(j*5.067,-9.17),(j*7.181,-5.939),(j*8.476,-8.719),
                  (j*7.736,-11.),(j*5.969,-10.818)][::-j],-2.242,3.712,blue[3])
        b.bore((j*6.942,-5.097,-9.214),(j*7.181,-5.492,-5.961),.481,blue[5],6,.111)
    rotate(b)


def gangway(b):
    # The opening runs from x=44.5 to 67.5 around the native x=56
    # boarding square. Both lamps, jambs and bollards clear that square.
    x=56.
    b.box(x,24.183,7.489,23.606,2.549,23.531,blue[0])
    b.box(x,16.38,19.143,22.916,14.334,1.531,blue[2])
    b.eased((x,9.206,19.439),(28.726,6.969,2.812),.727,cream[5])
    b.front((x,5.991,19.593),(27.875,.961,1.679),.362,spar[5])
    b.eased((x,9.274,17.811),(14.587,4.112,1.689),.643,blue[1])
    b.eased((x,8.817,16.977),(12.961,3.287,.999),.487,c.cream)
    for s in (-1,1):
        side=x+11.711*s
        b.box(side,17.978,6.221,2.637,14.793,26.5,blue[1])
        b.eased((side,10.218,8.578),(3.027,4.913,19.973),.513,cream[5],n=2)
        b.eased((side,11.247,2.188),(3.549,5.336,7.898),.614,blue[3],n=2)
        b.box(side,7.66,6.431,3.596,.324,1.731,red[5])
        b.bend([(x+14.384*s,11.72,17.297),(x+14.384*s,5.468,17.297),
                (x+14.384*s,4.567,16.93),(x+14.384*s,4.44,15.967)],.394,blue[2])
        b.lathe((x+14.384*s,4.454,10.126),[(0,.474,spar[3]),(1.045,1.681,blue[2]),
                (1.562,1.714,brass[4]),(4.951,2.05,c.lit),(5.521,2.263,cream[4]),
                (6.36,1.433,blue[2]),(6.982,.584,brass[3])],8,smooth=False)
        b.bore((x+9.21*s,12.906,3.619),(x+9.21*s,22.53,12.051),.511,brass[3],6)
    for j in range(6):
        b.eased((x,13.157+j*1.691,.631+j*1.323),(18.076,2.116,1.469),
                .246,blue[3],n=1)
        b.box(x,12.241+j*1.691,1.249+j*1.323,18.077,.577,.291,brass[5])
    b.box(x,7.14,-1.531,23.836,13.613,2.327,blue[2])
    for i in range(6):
        b.eased((x,1.176+2.057*i,-.312),(19.848,2.033,.737),.178,c.ash[4+i%2],n=1)
        for s in (-1,1):
            b.bore((x+8.767*s,1.176+2.057*i,-.391),(x+8.767*s,1.176+2.057*i,.102),
                   .183,blue[2],6)
    for s in (-1,1):
        for y in (1.713,10.753):
            b.lathe((x+10.781*s,y,-2.09),[(0,1.211,blue[1]),(4.291,1.176,blue[2]),
                    (4.691,1.396,cream[4]),(6.284,1.338,cream[6]),(7.963,1.327,red[5]),
                    (8.662,1.585,brass[3]),(9.241,1.268,brass[5])],8)
        b.bore((x+10.781*s,1.738,5.16),(x+10.781*s,11.003,5.16),.417,cream[5],8)


def fittings(b):
    for s in (-1,1):
        for x in [37.813,84.147,122.653,356.734,391.702,462.134]:
            y=CTR+s*(half(x)-8.781)
            bollard(b,m,(x,y,deck(x)-.173),.821)
        for x in [128.113,163.779,329.663,360.106]:
            # A coiled black fender hung below the white rub strake.
            plate_frame(b,x,s,deck(x)-4.118,1.072)
            b.bend([(-2.536,4.829,4.366),(-2.69,-1.956,.474),
                    (-.966,-2.303,-5.961),(.91,-2.309,-5.916),(2.69,-1.956,.526),
                    (2.536,4.829,4.41)],.324,c.wool[3])
            b.hoop((0,-2.273,-10.83),4.636,1.851,blue[1],-Y,16,7)
            b.hoop((0,-3.424,-10.83),4.647,.924,blue[2],-Y,16,5)
            rotate(b)
        hawse(b,s)
    # Two heavy lines exit the transom fairlead to the dock cleat.
    for j in range(2):
        b.bend([(37.866+j*1.78,20.487,32.849),(30.117+j*1.56,14.816,31.542),
                (24.596+j*1.61,13.884,29.886),(17.026+j*1.511,13.441,18.861),
                (10.338+j*1.455,.017,4.056)],.659,c.wool[3+j],7)


body=Joinery("Shell",c)
snow=Joinery("ShellSnow",c)
hull(body,snow)
gangway(body)
fittings(body)
body.finish()
snow.finish()
export(MODELS/"northstar_furnishings"/"oreboat.glb")
exhibit(scene,source,studio,c,"oreboat",camera=(-91,-294,105),focus=(74,16,16),
        width=1358,height=751,water=(-1.972,m.lake[2]),lens=62,samples=14)
