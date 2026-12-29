"""Tile-jointed Mothosaic reliefs in rosewood, ivory and amber."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Sun on the Mothlight gallery")
c=HousePaint()


from northstar_mothlight import compass, crest

# 160 source pixels from one post to the next. The floor and side
# panelling meet their bases at y=0. Scenery behind the wall is cut away.
def screen():
    b=Joinery("Gallery",c)
    b.box(0,15.863,39,159.977,9.327,78,c.walnut[2])
    b.box(0,10.114,40,159.992,3.126,70.619,c.red[2])
    for z in (4.227,74.531):
        b.eased((0,7.31,z),(159.969,11.873,5.066),.816,c.walnut[3])
        for level,w,h,ink in [(2.373,8.971,1.21,c.walnut[4]),(-.431,6.787,.567,c.gold[3]),
                              (-2.472,7.221,.944,c.red[4])]:
            b.eased((0,4.51,z+level),(159.919,w,h),.363,ink)
    b.box(0,7.479,37.684,159.963,3.619,59.383,c.iron[1])
    # Tiered ripples, copper lozenges, turned cedar pegs.
    for z in (11.416,66.737):
        b.box(0,4.713,z,159.867,2.223,7.426,c.juniper[2])
        for step in range(20):
            x=(step-9.5)*7.974
            b.relief([(x-3.461,z),(x,z+2.926),(x+3.461,z),(x,z-2.926)],3.707,.922,c.juniper[5])
            b.relief([(x-1.421,z),(x,z+1.56),(x+1.421,z),(x,z-1.56)],2.928,.687,c.sun[5])
        for dy in (-3.927,3.927):
            b.box(0,4.007,z+dy,159.97,3.436,.811,c.gold[4])
    for s in (-1,1):
        for x in [43.177,73.714]:
            b.eased((s*x,6.694,39.084),(8.822,10.373,47.941),.721,c.walnut[3])
            b.box(s*x,1.197,39.323,7.136,1.018,46.959,c.red[3])
            for i in range(6):
                z=17.187+7.392*i
                b.relief([(s*(x-3.115),z+.38),(s*(x+3.115),z+3.373),
                          (s*(x+3.115),z+6.721),(s*(x-3.115),z+3.77)],
                          1.027,.868,c.sun[3+i%2])
            for side in (-1,1):
                b.box(s*x+3.354*side,.871,39.014,.533,1.451,46.824,c.gold[3])
        # Morning stars are caged pendants, set out from the enamel.
        x=s*58.456
        b.front((x,5.625,39.087),(20.62,2.231,47.16),1.51,c.sky[1])
        for h in (23.186,54.785):
            b.front((x,4.649,h),(20.915,2.435,2.145),.579,c.walnut[3])
            b.front((x,3.471,h-.231),(19.721,.591,.696),.274,c.gold[3])
        for h in (29.973,48.094):
            b.bore((x,2.064,h-5.928),(x,2.064,h+5.927),.751,c.gold[3])
        b.hoop((x,2.089,39.111),8.369,.458,c.gold[4],-Y,n=24)
        compass(b,x,2.003,39.111,7.32,True)
        for z in (19.037,59.055):
            for j in (-1,0,1):
                b.front((x+6.383*j,4.576,z),(5.623,1.862,3.433),.826,c.red[3])
                b.bore((x+6.383*j,3.721,z),(x+6.383*j,3.227,z),.87,c.gold[4],8)
    # A tapered frame around the four stepped wing panels.
    b.front((0,5.628,39.093),(78.128,3.9,47.191),5.262,c.sun[3],n=5)
    b.front((0,3.971,39.093),(75.878,2.933,45.629),4.293,c.red[3],n=5)
    b.front((0,2.683,39.093),(73.471,2.621,43.188),3.798,c.iron[1],n=5)
    for s in (-1,1):
        for i in range(3):
            a=.315+.204*i
            b.relief([(s*r*cos(t),39.093+r*sin(t)) for r,t in [
                (19-i*1.52,a),(33-i*1.72,a-.03),(32-i*1.94,a+.047),(19-i*1.52,a+.112)]],
                1.417,.349,c.red[3+i])
        for j in range(5):
            x=s*(14.423+j*4.474)
            z=21.768+2.342*sin(1.12*j)
            b.relief([(x-2,z),(x,z+1.254),(x+2,z),(x,z-.54)],1.512,.398,c.teal[4+j%2])
    for i in range(4):
        for s in (-1,1):
            z=(20.946 if i<2 else 57.291)+1.471*(i%2)
            x=s*(30.184-6.141*(i%2))
            b.bore((x,1.716,z),(x,.784,z),1.141,c.sun[4+i%2],8)
    b.finish()


def apron(b):
    b.eased((0,0,.144),(31.979,32.001,.288),.039,c.sky[1])
    for s in (-1,1):
        for x,w,col in [(15.537,.712,c.red[2]),(14.524,1.224,c.sun[4]),
                        (13.671,.336,c.ivory[4]),(11.178,.491,c.sky[4])]:
            b.box(x*s,0,.307,w,32,.103,col)
        for j in range(6):
            b.box(s*12.471,(j-2.5)*5.333,.312,1.121,3.551,.109,c.oak[5])


def runner(name,door):
    b=Joinery(name,c)
    apron(b)
    for i in (-1,1):
        for x,r,color in [(0,10.763,c.sky[3]),(0,8.457,c.sky[1]),(0,3.631,c.juniper[3])]:
            b.box(x,8*i,.359+.002*(11-r),r,r,.068,color,pi/4)
    if door:
        b.eased((8,-8,.551),(14.942,14.943,.261),.614,c.sky[1])
        for z in (-10.263,-5.687):
            for s in (-1,1):
                b.box(8+2.652*s,z,.824,6.627,1.871,.381,c.gold[5],.46*s)
    b.finish()


def aisle():
    runner("Runner",False)
    runner("Exit",True)
    b=Joinery("Crest",c)
    apron(b)
    b.box(0,0,.403,17.753,17.753,.134,c.teal[2],pi/4)
    crest(b,(0,0,.467),21.391,flat=True)
    b.finish()
    b=Joinery("Border",c)
    b.box(7.167,0,.155,17.667,31.998,.31,c.sky[1])
    for j in range(4):
        x=-1.387+3.147*j
        h=15.984-2.489*j
        b.prism([(x,0,.299),(15.997,-h,.299),(15.997,h,.299)],
                (0,0,.078+j*.071),[c.gold[4],c.red[2],c.wool[4],c.sun[3]][j])
    b.finish()


screen()
b=Joinery("Inlay",c)
crest(b,(0,1.388,39.065),65.12)
b.finish()
b=Joinery("Door",c)
b.front((0,.498,0),(55.989,1.863,20.833),1.741,c.walnut[2])
b.front((0,-.357,0),(54.617,.875,19.533),1.213,c.gold[3])
b.front((0,-.772,0),(53.318,.642,18.316),1.061,c.sky[1])
crest(b,(0,-1.041,0),32.613,lit=True)
for s in (-1,1):
    compass(b,s*20.716,-1.093,.221,3.753,True)
b.finish()
aisle()
export(MODELS/"northstar_furnishings"/"marquetry.glb")
room_studio(scene,source,studio,c,"marquetry",
    [("Gallery",0,0,0),("Inlay",0,0,0),("Runner",0,-16,0),("Crest",0,-48,0),
     ("Border",-32,-48,0),("Border",32,-48,0,pi),("Runner",0,-80,0)],
    camera=(22,-242,111),focus=(0,-12,29.981),lens=44,back=21,wall=117,depth=168,
    width=1540,height=932,samples=16)
