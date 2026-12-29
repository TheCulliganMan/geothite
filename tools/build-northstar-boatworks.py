"""North Bell • timber landing, double cleat and recessed dock lanterns."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Duluth • the boarding pier")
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



def footing(b,x,y):
    b.lathe((x,y,-12.481),[(0,2.239,c.walnut[1]),(6.489,2.441,c.walnut[2]),
            (8.729,2.511,blue[1]),(9.221,2.51,blue[3]),(11.881,2.163,c.ash[3]),
            (12.501,2.428,blue[1]),(12.957,2.427,blue[3]),(13.031,1.919,c.ash[4])],12)
    b.hoop((x,y,.527),1.244,.093,c.ash[2],Z,11,5)
    b.bore((x,y,.383),(x,y,.698),.531,m.cold[3],6)


def cleat(b):
    b.eased((43.264,13.911,.277),(10.869,4.147,.917),.782,blue[1])
    b.eased((43.264,13.921,.744),(9.893,3.871,.937),.742,blue[3])
    for x in (40.693,45.826):
        b.bore((x,13.916,.371),(x,13.916,4.391),1.116,blue[2],10,.91)
    b.eased((43.264,13.911,4.179),(12.474,2.263,2.066),.729,blue[3])
    for k in range(3):
        z=1.319+k*.897
        b.bend([(40.495,15.371,z),(39.275,14.59,z),(39.346,13.326,z),
                (40.143,12.534,z),(45.997,12.534,z),(47.127,13.326,z),
                (47.182,14.673,z),(46.149,15.461,z),(40.495,15.371,z)],.497,c.wool[3+k%2])
    for i in range(2):
        b.bend([(42.338+i*1.455,15.274,3.911),(42.101+i*1.395,14.109,3.696),
                (40.259+1.898*i,12.641,3.196)],.651,c.wool[3+i],7)


def guides(b,snow):
    for side in (-1,1):
        y=13.288*side
        for x in (-83.571,-36.093,11.721,59.682):
            b.eased((x,y,.321),(8.164,3.484,.864),.641,blue[2])
            b.eased((x,y,.747),(7.413,2.973,.441),.412,blue[4])
            b.eased((x,y,.966),(5.318,2.24,.418),.357,c.lit)
            for j in (-1,1):
                b.box(x+j*1.111,y,1.154,.321,2.523,.419,blue[2])
        for j in range(8):
            x=-95.534+j*24
            for i in range(2):
                end=x+6.563+i*11.514
                if side>0 and end>73:continue
                b.eased((end,side*15.192,.137),(11.232,1.272,.403),.186,
                        m.paint[5] if i==1 else cream[5],n=1)
                if (j*2+i)%3==1:
                    snow.eased((end,side*14.578,.247),(7.296,1.921,.539),.834,ice[6],n=2)
    cleat(b)
    for j in range(3):
        # The dock bends north into the final boarding square.
        for s in (-1,1):
            a=(87.991+s*4.118,-2.986+3.412*j,.149)
            p=(87.991,-.131+3.412*j,.149)
            b.bore(a,p,.606 if j==2 else .504,spar[5] if j==2 else cream[4],4)


def planks(b,snow):
    for y in (-13.373,-4.813,4.813,13.373):
        b.eased((0,y,-3.311),(191.787,4.953,4.726),.429,c.walnut[2])
        b.eased((0,y*1.163,-1.817),(191.873,.588,.887),.207,c.ash[4])
    for i in range(9):
        x=(i-4)*23.24
        b.eased((x,0,-4.263),(4.373,31.561,4.144),.412,c.walnut[2])
        for y in (-13.294,13.294):
            if i!=6 or y<0:
                footing(b,x,y)
    b.box(0,0,-1.613,191.617,31.837,1.094,c.walnut[1])
    for i in range(40):
        x=(i-19.5)*4.8
        b.eased((x,0,-.787),(4.635,31.731,1.621),.217,
                c.ash[(5,4,5,5,6,4,5,6,5,4,4)[i%11]],n=1)
        for s in (-1,1):
            for t in (-1,1):
                b.bore((x+s*1.131,t*10.587,-.329),(x+s*1.131,t*10.587,.113),.239,blue[2],6)
        for j in range(3):
            cx=x+(j-1)*1.244
            y=7.446*sin(i*3.644+j*4.463)
            b.panel([(cx-.27,y-5.18,.051),(cx+.133,y-3.24,.051),(cx-.088,y+4.021,.051),
                     (cx-.203,y+1.917,.051)],c.ash[3+j*2])
        for t in (-1,1):
            swept=i>=36 and t==1
            reach=3.41+5.396*(.5+.5*cos(i*1.441+t*1.151))
            if not swept:
                snow.eased((x,t*(12.686-reach*.5),.254),(4.582,reach,.559),.626,
                           ice[5+i%2],n=2)
    guides(b,snow)


b=Joinery("Pier",c)
snow=Joinery("PierSnow",c)
planks(b,snow)
b.finish()
snow.finish()
export(MODELS/"northstar_furnishings"/"boatworks.glb")
exhibit(scene,source,studio,c,"boatworks",camera=(34,-194,107),focus=(41,12,9),
        references={"oreboat":[("Shell",32,16,0)]},width=1382,height=805,
        water=(-1.962,m.lake[2]),lens=46,samples=16)
