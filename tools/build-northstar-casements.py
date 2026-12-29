"""Modular stained-ash sashes and gathered linen for the private rooms."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Sash and sill")
c=HousePaint()


from northstar_art import ramp

linen_red=ramp("Cranberry linen","301825 501d2e 812a37 9d3142 b4404a da6860 f99f77",.94)
linen_blue=ramp("Twilight linen","16213b 203650 245065 2c697d 448496 63a3ac a7ced1",.94)


def casing(label,frame,trim):
    b=Joinery(label,c)
    b.box(0,2.164,4.497,15.98,11.337,8.961,frame[2])
    b.box(0,-3.561,4.471,15.938,.241,8.929,frame[4])
    for s in (-1,1):
        x=3.913*s
        b.box(x,-3.813,4.268,6.896,.313,6.548,trim[2])
        b.front((x,-4.014,4.285),(6.081,.287,5.761),.532,trim[3],n=2)
        b.front((x,-4.236,4.295),(5.374,.233,4.911),.453,trim[4],n=2)
        b.box(x,-4.411,5.918,4.451,.183,.158,trim[5])
        b.box(x,-4.405,2.625,4.451,.177,.24,trim[3])
        # There is one half stile on each end so a joined bay has a
        # consistent rhythm and the two extreme ends can carry a drape.
        b.box(7.629*s,1.494,19.193,.733,5.333,20.166,frame[3])
        b.box(7.784*s,-1.258,19.234,.421,.464,19.581,frame[5])
        b.box(7.452*s,-.466,23.675,.891,.497,1.669,c.gold[4])
        b.bore((s*7.427,-.621,23.654),(s*7.427,-1.333,23.654),.319,c.gold[5],8)
    for z,d,h,ink in [(.461,5.127,.92,frame[2]),(1.017,5.512,.279,frame[4]),
                          (7.748,5.291,.728,frame[3]),(8.217,5.996,.372,frame[5]),
                          (8.841,6.541,1.136,frame[4])]:
        b.box(0,-d*.5,z,15.995,d,h,ink)
    b.box(0,3.837,8.993,15.996,7.913,.79,frame[4])
    b.box(0,-.137,9.794,15.996,2.164,1.314,frame[3])
    b.box(0,-1.313,10.171,15.994,.741,.396,frame[5])
    for z,d,h,ink in [(27.797,1.223,.681,frame[4]),(28.621,1.987,1.173,frame[3]),
                      (29.314,2.363,.341,c.gold[3]),(30.068,3.317,1.51,frame[4]),
                      (30.986,3.699,.563,frame[5])]:
        b.box(0,3.78-d*.5,z,15.998,7.521+d,h,ink)
    b.box(0,-.681,23.614,15.989,.561,.626,frame[4])
    b.box(0,-.983,23.388,15.981,.133,.14,frame[2])
    b.bore((-8,-4.313,28.379),(8,-4.313,28.379),.364,c.gold[4],9)
    for x in (-6.91,6.91):
        b.bore((x,-1.951,29.844),(x,-4.357,28.415),.18,c.gold[3],7)
    b.finish()


def drape(name,s,ink):
    b=Joinery(name,c)
    for j in range(4):
        x=s*(3.381+j*1.236)
        b.arch(x,-4.13,28.476,.659,.234,.391,c.gold[4],0,tau,12)
    # Several rings form the return around the jamb and the folds pulled
    # together just below the midrail. Both sides have a sewn lower hem.
    last=None
    for z,width,shade in [(10.121,3.551,2),(10.447,3.465,5),(10.749,3.411,6),(11.146,3.233,2),
                          (12.219,2.817,4),(13.481,2.108,4),(15.227,1.527,3),
                          (16.314,1.763,3),(20.01,2.741,4),(23.947,4.281,4),
                          (26.113,4.928,4),(27.969,5.359,4)]:
        section=[]
        for j in range(19):
            t=j/18
            phase=t*3*tau+.142*z
            x=s*(7.927-width*t)
            y=-4.384-.579*t-.041*width-(.268+.043*width)*cos(phase)
            zz=z+(sin(t*tau-.71)*.239-.211*t if z<11.35 else .053*cos(phase))
            section.append(Vector((x,y,zz)))
        if s>0:
            section.reverse()
        loop=b.verts(section+[v+Y*.153 for v in section[::-1]])
        if last:
            off=len(b.polys)
            b.connect(last,loop,ink[shade])
            b.polished.extend(range(off,len(b.polys)))
        else:
            b.face(loop[::-1],ink[2])
        last=loop
    b.face(last,ink[4])
    for z in (14.873,15.231):
        b.bend([(s*(6.997+1.071*cos(i*tau/14)),-4.586+sin(i*tau/14)*1.232,
                 z+.331*cos(i*tau/14)) for i in range(15)],.159,c.gold[4],7)
    b.bend([(s*6.119,-4.972,14.864),(s*5.876,-5.79,14.046),
            (s*5.627,-5.649,12.842)],.166,c.gold[3])
    b.lathe((5.633*s,-5.634,10.637),[(0,.512,c.gold[2]),(.421,.679,c.gold[3]),
            (1.589,.383,c.gold[4]),(1.751,.495,c.gold[2]),(2.21,.394,c.gold[5])],10)
    b.finish()


layout=[]
for j,(label,frame,trim,linen) in enumerate([
        ("Heritage",c.walnut,c.oak,linen_red),("North",c.oak,c.juniper,linen_blue),
        ("Prairie",c.ash,c.ash,c.wool)]):
    casing(label,frame,trim)
    for s,side in [(-1,"West"),(1,"East")]:
        drape(label+side,s,linen)
        x=32*(j-1)+s*8
        layout.extend([(label,x,0,0),(label+side,x,0,0)])
export(MODELS/"northstar_furnishings"/"casements.glb")
room_studio(scene,source,studio,c,"casements",layout,camera=(16,-133,58),
            focus=(0,-2.641,15.513),lens=47,wall=43,back=11,depth=72,width=1360,height=684)
