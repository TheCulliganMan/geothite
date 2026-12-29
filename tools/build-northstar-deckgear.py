"""North Bell • ore hatch dogs, unloading conveyor, wire stays and working lights."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("North Bell • unloading plant")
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



def hatches(b,snow):
    for j in range(8):
        x=156.+28.*j
        y=CTR
        z=DECK
        # The aft clear strip carries the boom cradle. Covers are rolled
        # steel with an insulated lip, three pressed ribs and four dogs.
        b.eased((x,y,z+1.521),(27.864,68.471,3.232),1.733,blue[1],n=2)
        b.eased((x,y,z+3.178),(26.919,68.998,1.253),.81,m.cold[3],n=2)
        b.eased((x,y,z+4.338),(25.463,67.818,1.667),.779,blue[2],n=2)
        b.eased((x,y,z+5.963),(26.617,69.272,2.884),1.414,cream[4],n=2)
        b.eased((x,y,z+7.142),(25.932,68.943,1.914),1.329,blue[3+j%2],n=2)
        for k in range(3):
            a=x+(k-1)*7.263
            b.eased((a,y,z+8.411),(2.981,63.133,1.262),.686,m.deck[5],n=1)
            b.eased((a,y,z+9.028),(1.687,62.293,.498),.384,m.deck[6],n=1)
        for side in (-1,1):
            for end in (-1,1):
                cx=x+8.406*side
                cy=y+34.886*end
                b.box(cx,cy,z+4.189,3.773,2.368,2.172,blue[1])
                b.bore((cx-2.078,cy+end*.755,z+4.285),(cx+2.078,cy+end*.755,z+4.285),
                       .706,brass[3],7)
                b.bend([(cx,cy-1.836*end,z+7.861),(cx,cy+end*1.073,z+6.447),
                        (cx,cy+1.497*end,z+4.719),(cx+1.213*side,cy+end*1.89,z+2.911)],
                       .57,brass[4],6)
        for k in range(4):
            cx=x+(k-1.5)*6.363
            drift=2.163+3.666*(1.+sin(k*1.137+j*1.093))
            snow.eased((cx,y+drift*.5-1.721,z+8.572),(6.627,62.661-drift,2.106),1.286,
                       ice[5+(k+j)%2],n=2)
        # Stripe on the access lanes just outside the hatch cleats.
        for side in (-1,1):
            b.box(x,y+side*39.38,z+.122,26.036,.947,.197,spar[5])
            for k in range(3):
                b.box(x-8.854+8.829*k,y+side*45.31,z+.123,5.063,3.677,.213,m.deck[4])
    for s in (-1,1):
        for x in [171.,222.,283.,333.]:
            b.eased((x,CTR+s*50.166,DECK+2.798),(5.049,2.829,5.681),.534,blue[2],n=2)
            b.eased((x,CTR+s*50.166,DECK+6.198),(4.517,2.676,1.453),.413,c.cream,n=2)
            b.eased((x,CTR+s*50.166,DECK+7.026),(5.113,2.986,.762),.38,blue[4],n=2)


def gantry(b):
    a=128.793
    for s in (-1,1):
        y=CTR+20.439*s
        for end in (-1,1):
            x=a+end*11.091
            b.eased((x,y,DECK+2.078),(8.587,9.966,4.361),.832,blue[1])
            b.eased((x,y,DECK+4.337),(8.311,8.921,1.724),.852,m.cold[3])
            brace(b,(x,y,DECK+4.13),(a,CTR+20.439*s,98.144),3.439,4.661,spar[4])
        for i in range(7):
            def pos(k):
                return (a+(-1)**k*(9.731-k*1.144),y,DECK+5.174+k*8.268)
            brace(b,pos(i),pos(i+1),1.327,2.414,spar[2])
        for z in [44.671,64.249,82.416]:
            w=(98.-z)*.316
            b.box(a,y,z,w+2.976,4.988,1.687,blue[3])
        b.box(a,y,98.118,7.781,6.787,3.714,spar[5])
        b.box(a,y,46.188,12.641,11.461,2.434,spar[5])
        b.bore((a,y-2.784,97.786),(a,y+2.784,97.786),3.625,blue[1],12)
        b.bore((a,y-3.589,97.786),(a,y+3.589,97.786),1.654,spar[5],10)
        cable(b,(a-1.,y,96.781),(72.371,y,67.218),1.131,.371,blue[1])
    b.eased((a,CTR,100.886),(6.692,50.171,3.566),.669,spar[5])
    b.bore((a,CTR-24.257,46.196),(a,CTR+24.257,46.196),3.614,blue[1],12)
    b.lathe((a,CTR,102.314),[(0,3.12,blue[1]),(2.481,2.91,blue[3]),(3.371,2.837,cream[4]),
            (6.768,2.444,c.berry),(7.649,2.979,blue[1]),(8.322,1.023,blue[3])],8,smooth=False)


def belt(b,snow):
    # Continuous central belt on two triangulated stringers. The receiving
    # chute is hung under the outboard end on a pivot and corner stays.
    first=Vector((128.776,CTR,46.781))
    end=Vector((267.513,CTR,83.087))
    run=end-first
    direction=run.normalized()
    up=direction.cross(Y)
    turn=Matrix((direction,Y,up)).transposed()
    for k in range(2):
        b.eased(first.lerp(end,.5)+up*(.677+k*.874),
                (run.length+1.741,15.616-k*2.481,1.121),.317,blue[2-k],n=1,turn=turn)
    snow.eased(first.lerp(end,.47)+up*2.583,(run.length*.876,10.861,1.621),.742,ice[6],turn=turn)
    for side in (-1,1):
        off=Y*side*8.016
        for k in range(2):
            v=off+up*(k*7.153)
            b.bore(first+v,end+v,1.093,spar[4+k],6)
        for i in range(9):
            l=first+off+run*(i/9)
            r=first+off+run*((i+1)/9)
            peak=(l+r)*.5+up*7.153
            b.bore(l,peak,.769,spar[4],5)
            b.bore(peak,r,.769,spar[4],5)
            b.bore(l-up*.417,l+up*7.652,.521,spar[3],5)
        for i in range(3):
            q=first+off+run*(.338+i*.331)+up*7.193
            cable(b,(128.793,CTR+side*20.393,98.176),q,1.123,.291,blue[2])
    for i in range(19):
        p=first+run*(i/18)
        b.bore(p-Y*8.354,p+Y*8.354,.669,m.cold[3],6)
    b.eased(end+X*2.674,(9.451,17.814,12.341),1.061,spar[4])
    b.lathe(end+Z*.413,[(0,8.794,blue[1]),(5.775,8.964,blue[3]),(12.344,5.772,blue[2]),
              (13.011,6.548,cream[3]),(15.917,6.671,red[4])],8,-Z,smooth=False)
    for s in (-1,1):
        b.bore(end+Y*s*7.917,end+Y*s*9.654,3.816,blue[2],12,3.177)
        b.bore(end+Y*s*9.438,end+Y*s*10.023,1.093,brass[4],8)


def festoon(b):
    wires=cable(b,(128.79,CTR,103.116),(394.812,CTR,112.997),10.135,.235,blue[1],30)
    for i in range(1,30,2):
        p=wires[i]
        b.bore(p,p-Z*1.443,.291,blue[3],6)
        b.lathe(p-Z*3.626,[(0,.641,c.lit),(1.627,1.201,c.cream),(1.884,1.484,blue[2]),
                (2.728,.316,blue[2])],7,smooth=False)
    for s in (-1,1):
        cable(b,(393.861,CTR+1.141*s,108.873),(366.042,CTR+42.691*s,DECK),
              1.493,.333,blue[2])


b=Joinery("Unloader",c)
snow=Joinery("UnloaderSnow",c)
hatches(b,snow)
gantry(b)
belt(b,snow)
festoon(b)
b.finish()
snow.finish()
export(MODELS/"northstar_furnishings"/"deckgear.glb")
exhibit(scene,source,studio,c,"deckgear",camera=(88,-244,193),focus=(180,57,53),width=1440,height=885,
        references={"oreboat":[("Shell",0,0,0)],"deckhouse":[("Houses",0,0,0),("Pennant",0,0,0)]},
        water=(-1.951,m.lake[2]),lens=42,samples=15)
