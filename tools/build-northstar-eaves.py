"""Painted beams, island casements and staircase returns at Mothlight."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("From the spruce ledge")
c=HousePaint()


from northstar_mothlight import compass, crest
from northstar_windows import View, WindowPaint
c=WindowPaint()


def island(i):
    b=View("isleView2x"+str(i),c)
    # One long ridge, broken only by the headboards and the far post.
    b.dusk=False
    shore=[0,4,8,12,14,18,22][i]*16
    for j in range(8):
        b.box(0,6.724,10.184+j*2.412,32,.483,2.427,c.day[7-j])
    b.cloud=-7.53 if i==2 else 999
    if i==2:
        b.disk(b.cloud,22.24,2.644,c.sun_disk)
    if i in (1,4,5):
        x=(-1)**i*7.549
        for z,w,h in [(23.489,9.534,.836),(22.667,13.638,.423),(24.348,5.852,.886)]:
            b.front((x+.074*w,5.617,z),(w,.412,h),h*.448,c.ivory[6],n=2)
    for j in range(2):
        def hills(x):
            u=x+shore
            return 18.36-1.73*j+1.137*sin(.112*u+j*4.563)+.704*cos(.551*u-j)
        b.band([(x,hills(x)) for x in range(-16,17,2)],5.097-j*.537,c.far[4-j])
    b.waves(15.769)
    s=1 if i%2==0 else -1
    if i!=2:
        lo=-14.611 if i in (1,4,6) else -5.606
        h=12.12 if i in (0,3) else 14.212
        b.band([(s*x,h+.5*sin(x*.434)+.24*cos(.873*x)) for x in range(-16,17,2)
                if x>=lo],2.218,c.juniper[2],h-1.376)
        for j in range(10):
            x=lo+1.567+j*(12.543-lo)/9
            b.pine(s*x,1.95-j*.136,h-.014,2.132+(.5+.5*sin(13.964*j+4.84*i))*
                   (7.406 if i in (0,3) else 4.104),c.juniper if j%3 else c.far)
    if i in (1,2,4):
        x=8.633 if i==1 else -6.226
        b.scene([(x-4.764,11.187),(x+4.131,11.187),(x+2.831,10.548),(x-2.364,10.548)],
                .686,c.walnut[3])
        b.box(x,.546,14.387,.212,.192,6.448,c.walnut[2])
        b.scene([(x-.276,11.751),(x-3.912,12.123),(x-.276,16.631)],.78,c.red[4])
        b.scene([(x+.337,11.751),(x+3.838,11.778),(x+.337,17.622)],.78,c.ivory[6])
    b.finish()


def brace(b):
    # Side wall sections fill one 32px block. The panorama, curtains
    # and sash sit eight source pixels south of the center.
    b.box(0,15.613,15.813,31.96,16.251,31.626,c.walnut[2])
    b.eased((0,8.659,31.631),(31.993,29.721,3.329),.418,c.walnut[3])
    b.eased((0,8.451,33.291),(31.993,30.873,.572),.23,c.red[2])
    for j in range(8):
        x=(j-3.5)*4
        b.box(x,-1.719,33.612,3.207,6.417,.324,c.ash[3+j%2])
    b.box(0,1.714,33.597,31.984,.638,.306,c.gold[3])


def beam(name,star):
    b=Joinery(name,c)
    brace(b)
    b.box(0,4.547,15.413,31.926,13.716,30.826,c.walnut[3])
    for i in range(7):
        b.box((i-3)*4.424,-2.567,15.193,4.349,1.147,30.386,c.ash[3+i%2])
    for s in (-1,1):
        b.eased((s*14.472,-3.814,15.46),(2.781,3.313,30.92),.373,c.walnut[4])
        b.box(s*14.472,-5.653,15.923,.686,.421,26.986,c.gold[3])
    for z in (1.514,28.514):
        b.eased((0,-2.891,z),(31.946,6.891,3.627),.517,c.walnut[4])
        b.box(0,-6.447,z-.282,31.916,.527,.594,c.gold[4])
    b.front((0,-3.112,15.268),(25.486,2.581,21.623),1.561,c.iron[1])
    if star:
        b.hoop((0,-5.122,15.292),9.737,.526,c.red[3],-Y,n=24)
        b.hoop((0,-5.193,15.292),8.927,.306,c.sun[5],-Y,n=24)
        compass(b,0,-5.728,15.292,8.014,True)
    else:
        for s in (-1,1):
            b.front((s*6.319,-4.574,14.991),(11.731,.621,19.876),.589,c.red[2])
            b.relief([(s*1.217,15),(s*6.14,23.912),(s*11.248,15),(s*6.14,6.144)],
                     -4.871,.443,c.sun[4])
            b.relief([(s*3.187,15),(s*6.14,20.913),(s*9.571,15),(s*6.14,9.132)],
                     -5.319,.487,c.juniper[3])
            b.knob((s*6.266,-5.807,15),.856)
    b.finish()


def rail():
    b=Joinery("Sill",c)
    b.box(0,10.418,2.935,31.989,27.118,5.87,c.walnut[2])
    b.eased((0,9.493,5.849),(31.989,28.952,1.173),.383,c.ash[4])
    b.box(0,-3.213,6.448,31.984,.722,.234,c.gold[4])
    for i in range(4):
        x=(i-1.5)*8
        b.box(x,.792,6.512,5.282,5.282,.308,c.juniper[3],pi/4)
        b.box(x,.792,6.679,2.823,2.823,.186,c.sun[5],pi/4)
    b.finish()


def post():
    b=Joinery("Cap",c)
    b.eased((0,0,15.793),(31.994,2.156,31.586),.361,c.walnut[3])
    b.eased((0,0,32.099),(31.997,2.34,2.744),.409,c.oak[4])
    for s in (-1,1):
        b.front((s*11.213,-1.193,14.473),(3.663,.411,28.018),.447,c.walnut[4])
        b.box(11.213*s,-1.433,16.347,.493,.351,20.327,c.gold[3])
    b.front((0,-1.277,16.837),(14.861,.911,16.579),1.127,c.red[3])
    compass(b,0,-1.821,16.837,6.148)
    b.finish()


def mat():
    b=Joinery("Pair",c)
    b.eased((0,0,.192),(125.876,60.773,.384),2.878,c.red[2])
    b.eased((0,0,.362),(123.291,58.261,.277),2.426,c.gold[4])
    b.eased((0,0,.467),(120.971,55.997,.366),1.872,c.iron[1])
    for s in (-1,1):
        for j in range(20):
            b.box((j-9.5)*5.887,s*24.707,.731,3.215,3.215,.224,c.juniper[4+j%2],pi/4)
        for j in range(35):
            b.box(62.816*s,(j-17)*1.664,.219,2.24,1.079,.245,c.wool[4+j%2])
        for j in range(3):
            b.box(s*54.624,(j-1)*14.888,.673,6.711,6.711,.219,c.red[4],pi/4)
            b.box(s*54.624,(j-1)*14.888,.802,4.471,4.471,.183,c.oak[5],pi/4)
        crest(b,(s*25.466,0,.717),44.833,flat=True)
    for i,r in enumerate([12.921,8.721,5.456]):
        b.box(0,0,.694+.125*i,r,r,.187,[c.oak[4],c.red[3],c.sun[5]][i],pi/4)
    b.finish()


def landing(up):
    b=Joinery("Stair" if up else "Landing",c)
    b.eased((0,0,.334),(15.983,15.982,.668),.571,c.walnut[1] if up else c.iron[0])
    for s in (-1,1):
        b.eased((s*7.161,0,.731),(1.661,15.917,1.462),.289,c.walnut[4])
        b.box(s*7.161,0,1.477,.417,15.614,.111,c.oak[5])
    for i in range(5):
        h=.757+(1.429 if up else .137)*i
        y=-5.923+2.845*i
        b.box(0,y,h*.5,12.607,2.794,h,c.ash[3] if up else c.walnut[1])
        b.eased((0,y-.176,h),(12.673,2.883,.589),.181,c.oak[4] if up else c.ash[4-i//2])
        b.box(0,y-.997,h+.295,12.566,.481,.074,c.sun[5] if up else c.ash[5-i//2])
    if up:
        for s in (-1,1):
            x=s*7.214
            for y in (-6.681,6.981):
                h=5.727 if y<0 else 12.872
                b.bore((x,y,.968),(x,y,h),.766,c.walnut[4],8)
                b.bore((x,y,h-.321),(x,y,h+.823),.772,c.gold[4],8)
            b.bore((x,-6.74,5.447),(x,6.981,12.878),.685,c.walnut[3],8)
    else:
        for s in (-1,1):
            b.box(s*2.213,-6.371,1.564,5.126,1.257,.341,c.sun[5],.418*s)
    b.finish()


b=Joinery("Brace",c)
brace(b)
b.finish()
for i in range(7):
    island(i)
beam("Mullion",False)
beam("Star",True)
rail()
post()
mat()
landing(True)
landing(False)
export(MODELS/"northstar_furnishings"/"eaves.glb")
parts=[("Pair",0,-44,0),("Stair",72,-21,0),("Landing",-72,-21,0)]
for i,name in enumerate(["Star","Brace","Brace","Brace","Mullion"]):
    x=32*(i-2)
    parts.append((name,x,0,0))
    if name=="Brace":
        parts.append(("isleView2x"+str(i),x,0,0))
        for s in (-1,1):
            parts.append(("North",x+s*8,0,0))
            parts.append(("NorthWest" if s<0 else "NorthEast",x+s*8,0,0))
room_studio(scene,source,studio,c,"eaves",parts,camera=(9,-177,127),focus=(0,-23.697,10.011),
            lens=36,back=25,depth=156,wall=98,width=1480,height=853,samples=16,
            references={"casements":["North","NorthWest","NorthEast"]})
