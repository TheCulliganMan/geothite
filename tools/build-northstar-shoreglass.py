"""Windows at the cliff edge and the harbor breakwater, in ascending order."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Wind off Superior")
from northstar_windows import View, WindowPaint

c=WindowPaint()


def freighter(b,x,z,s):
    point=lambda u,h:(x+u*s,z+h*s)
    b.scene([point(-13,1.985),point(-12.076,.048),point(9.648,0),
             point(12.615,2.244),point(8.791,2.164),point(8.463,1.61),
             point(-8.336,1.653),point(-8.981,1.998)],1.455,c.iron[2])
    b.scene([point(-12.483,.772),point(10.632,.708),point(9.65,-.32),
             point(-11.533,-.223)],1.216,c.plum[3])
    for j in range(7):
        b.box(x+(j-3)*2.056*s,1.761,z+1.642*s,1.743*s,.494,.733*s,c.ash[3])
    for j in (-1,1):
        a=x+j*9.207*s
        h=2.47 if j<0 else 2.02
        b.box(a,1.764,z+(h+.514)*s,4.099*s,.474,(h+.451)*s,c.ivory[5])
        b.box(a,1.447,z+(h+1.245)*s,4.356*s,.388,.655*s,c.sky[2])
        b.box(a,1.124,z+(h+1.747)*s,4.635*s,.37,.38*s,c.red[4])
        b.box(a+s,1.047,z+(h+2.429)*s,.187*s,.313,1.972*s,c.iron[2])
    b.box(x-6.151*s,1.673,z+3.189*s,1.552*s,.511,2.482*s,c.plum[3])
    b.box(x-6.151*s,1.676,z+4.502*s,1.622*s,.557,.71*s,c.iron[2])
    for i in range(4):
        b.front((x-7.291*s+4.977*i*s,.917,z-.448-.291*(i%2)),
                (7.134*s,.132,.273),.12,c.glint)


def cliff(b):
    r=b.r
    b.horizon(r-9 if b.n<8 else 40,elevation=22.201,radius=1.886)
    b.hills(18.294,14.263)
    b.waves(16.774)
    # Three headlands at different depths, then a freighter clears the point.
    for j in (0,1,2):
        w=r*(.828-.217*j)
        x=-r
        y=2.467-j*.46
        low=14.146-j*1.438
        contour=[(x,low-1.5),(x,22.778-1.356*j),(x+w*.458,22.622-1.664*j),
            (x+w*.679,20.691-1.282*j),(x+w*.91,19.957-1.672*j),(x+w*.942,low+.856),
            (x+w,low+.329),(x+w*.761,low-.581),(x+w*.602,low+.147)]
        b.scene(contour,y,c.far[2-j])
        b.scene(contour[1:5]+[(x+w*.899,contour[4][1]-.63),(x,contour[1][1]-1.56)],
                y-.204,c.juniper[3-j])
        for i in range(4):
            xx=x+w*(.323+.171*i)
            top=contour[4][1]+.661+i%2*.34
            b.scene([(xx,top),(xx+.848,top-.06),(xx+1.664,low+.861),
                     (xx+.727,low+.243)],y-.298,c.far[3-j])
        for i in range(int(w/2.915)):
            xx=-r+1.816+i*2.185
            for (x0,h0),(x1,h1) in zip(contour[1:4],contour[2:5]):
                if x0<=xx<=x1:
                    height=h0+(h1-h0)*(xx-x0)/(x1-x0)
                    b.pine(xx,y-.361-(i%2)*.053,height-.815,
                           2.856+.924*cos(3.561*i+j),c.juniper if j else c.far)
                    break
        b.front((-r+w*.454,y-.378,low-1.022),(w*.623,.236,.217),.103,c.glint)
    freighter(b,8 if b.n==8 else 10,13.462,1.162 if b.n==8 else .883)
    for i in range(3):
        x=r-12.716-i*3.455
        b.scene([(x,10.61),(x+1.157,11.419),(x+3.953,11.782),(x+4.743,10.452)],
                1.516-i*.287,c.sky[2])
        b.front((x+2.389,.618,10.461),(5.298,.09,.376),.156,c.glint)


def cabin(b,x,z,s,i):
    p=lambda u,v:(x+s*u,z+s*v)
    y=2.345-.083*(i%3)
    b.box(x,y,z+1.689*s,5.361*s,.548,3.406*s,c.ivory[4] if i%2==0 else c.red[3])
    b.scene([p(-3.287,3.058),p(-.931,5.038),p(2.901,5.038),p(3.221,3.058)],
            y-.447,c.iron[3] if i%3 else c.red[4])
    b.scene([p(-3.139,3.052),p(-.948,5.056),p(.982,3.052)],y-.672,c.ash[3])
    b.box(x-1.196*s,y-.431,z+1.359*s,1.188*s,.283,2.74*s,c.juniper[1])
    b.box(x+1.31*s,y-.425,z+1.942*s,1.023*s,.279,.94*s,c.sun_disk)


def harbor(b):
    r=b.r
    b.horizon(-8,elevation=22.201,radius=1.886)
    b.hills(19.164,14.109)
    b.waves(15.895)
    w=r*1.093
    b.scene([(-r,13.875),(-r,16.666),(-r+w*.344,17.471),(-r+w,15.417),
             (-r+w*.954,14.84),(-r+w*.738,14.917)],2.88,c.far[2])
    for i in range(b.n+1):
        x=-r+4.858+i*5.613
        b.pine(x,2.739,15.907,5.631+sin(2.363*i),c.juniper)
        cabin(b,x+1.728,14.528+.236*cos(i*2.672),1.+.109*sin(i*2.451),i)
    b.box(-r*.551,1.622,14.364,r*.896,.286,.643,c.walnut[3])
    b.box(-r*.56,1.455,13.822,r*.871,.084,.283,c.glint)
    # Timber posts in the harbor, a lateen sail inside the breakwater.
    for i in range(b.n+3):
        x=-r+1.516+i*5.327
        b.box(x,1.369,14.125,.663,.358,1.563,c.ash[2])
        b.box(x,1.359,14.961,.711,.398,.325,c.ivory[5])
    x=8 if b.n==8 else 9.714
    z=12.016
    b.scene([(x-6.39,z+1.132),(x-5.063,z-.37),(x+4.785,z-.321),
             (x+6.509,z+1.41),(x+.516,z+.915)],1.367,c.red[3])
    b.box(x,1.496,z+5.881,.316,.413,9.849,c.ash[3])
    b.scene([(x-.461,z+1.673),(x-.436,z+10.486),(x-5.649,z+1.577)],1.163,c.ivory[6])
    b.scene([(x+.451,z+1.677),(x+.431,z+8.891),(x+4.866,z+2.894)],1.112,c.sun[4])
    b.scene([(x-.391,z+4.716),(x-.391,z+6.023),(x-3.216,z+6.023),
             (x-3.896,z+4.716)],.853,c.teal[4])
    b.front((x+.416,.743,z-.653),(12.138,.287,.361),.126,c.glint)
    x=r-3.098
    for i in range(4):
        b.front((x-i*1.966,1.787-i*.174,13.469-i*.517),(6.181,.346,.947),
                .39,c.iron[2+i%2])
    b.bore((x,1.753,13.167),(x,1.753,18.416),.354,c.iron[2])
    b.front((x,1.679,18.089),(1.494,.555,1.315),.427,c.red[4])


def glazing(b,modern):
    rail=c.ivory if modern else c.ash
    metal=c.iron if modern else c.gold
    wainscot=c.teal if modern else c.walnut
    b.box(0,3.818,4.789,15.997,7.548,9.556,wainscot[2])
    b.front((0,-.086,4.56),(14.056,.427,6.003),.281,wainscot[4])
    b.front((0,-.32,4.56),(13.279,.21,5.257),.267,wainscot[3])
    b.box(0,3.746,27.467,15.999,7.531,4.962,wainscot[3])
    for h in (1.021,8.131,26.679,29.369):
        b.eased((0,.487,h),(15.994,2.149,1.226),.151,rail[4])
        b.box(0,-.619,h+.247,15.988,.121,.314,metal[4])
    for z in (9.686,24.841):
        b.eased((0,2.818,z),(15.989,8.468,1.188),.253,rail[4])
        b.box(0,-1.439,z+.134,15.994,.186,.593,rail[5])
    for s in (-1,1):
        x=s*7.611
        b.box(x,-.021,17.433,.776,1.316,16.409,metal[2])
        b.box(x,-.691,17.49,.564,.212,16.348,rail[5])
        for z in (10.417,24.031):
            b.box(x,-.827,z,.749,.42,1.238,metal[3])
            b.bore((x,-1.018,z),(x,-1.186,z),.211,metal[5],7)
    b.box(0,-.171,19.468,15.999,.878,.522,metal[2])
    b.box(0,-.602,19.553,15.99,.199,.28,rail[5])
    if modern:
        for x in (-5.96,5.96):
            for h in (2.73,6.401):
                b.bore((x,-.359,h),(x,-.621,h),.259,c.iron[4],8)
    else:
        for i in range(5):b.box((i-2)*2.726,-.453,4.497,.246,.171,5.711,c.walnut[4])
    b.finish()


for name,draw,spans in (("Pier",harbor,(4,6,8)),("Cliff",cliff,(4,8))):
    glazing(Joinery(name+"Sash",c),name=="Pier")
    for n in spans:
        b=View(name.lower()+"View"+str(n)+"x0",c)
        draw(b)
        b.finish()
export(MODELS/"northstar_furnishings"/"shoreglass.glb")
layout=[]
for i,key in enumerate(("Pier","Cliff")):
    z=30.1*i
    layout.append((key.lower()+"View8x0",0,0,z))
    for j in range(8):
        layout.append((key+"Sash",-56+j*16,0,z))
    layout.append(("Clockwork" if i else "Readout",56 if i else 24,-1.121,16.927+z))
room_studio(scene,source,studio,c,"shoreglass",layout,camera=(12,-192,56),
    focus=(0,.621,29.992),lens=50,width=1610,height=855,samples=16,
    depth=68,back=8.699,wall=74,references={"binnacle":["Clockwork","Readout"]})
