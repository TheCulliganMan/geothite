"""Rail tunnel cheeks, leaded concourse returns and bronze entrance lamps."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Glacier Line • rail ends and entrance")
c=HousePaint()


from northstar_rail import compass, enamel, studio_view


enamel(c)
t=c.tin
a=c.gold
i=c.iron


o=c.oak
w=c.walnut


def lift(b,x,y,wid,d,h,z,r,ink):
    b.eased((x,y,z),(wid,d,h),r,ink,n=3)


def sill(b,wid=31.997):
    for z,h,d,m in [(.319,1.11,4.059,t[1]),(1.387,1.16,3.848,t[2]),
                    (2.331,.934,4.244,o[3]),(2.896,.364,4.042,a[4])]:
        b.box(0,d/2+.013,z,wid,d,h,m)


def portico():
    b=Joinery("Return",c)
    sill(b)
    b.finish()
    b=Joinery("Porch",c)
    sill(b)
    for dx in (-12.431,12.431):
        b.bore((dx,2.027,2.921),(dx,2.027,3.827),1.178,a[4],10,.656)
    for z,h,d,m in [(5.482,4.957,3.118,t[2]),(8.137,.511,3.668,a[4]),
                    (8.63,.491,3.393,t[3])]:
        b.box(0,d*.5+.21,z,31.999,d,h,m)
    for j in range(6):
        x=(j-2.5)*5.126
        b.front((x,.23,5.537),(4.763,.412,3.927),.343,t[1])
        b.front((x,.116,5.548),(4.362,.216,3.591),.231,t[3])
    b.finish()


def fixture():
    b=Joinery("Sidelight",c)
    for z,d,h,m in [(.857,6.331,1.703,t[1]),(2.958,5.891,3.11,t[2]),
                    (4.792,6.231,.711,a[4]),(8.323,5.411,6.664,t[3]),
                    (11.622,5.868,.739,a[3]),(12.426,6.348,1.011,t[2])]:
        lift(b,0,0,d,d,h,z,.677,m)
    for s in (-1,1):
        for dx,dy,axis in [(0,s*2.761,Y),(s*2.761,0,X)]:
            compass(b,(dx,dy,8.302),2.048,a,axis=-s*axis)
    b.lathe((0,0,12.748),[(0,2.441,a[3]),(.772,2.641,a[4]),(1.056,2.451,t[2]),
              (1.771,1.587,t[3]),(2.346,1.948,t[1]),(2.641,2.511,a[4]),
              (3.073,2.649,t[3]),(3.613,2.366,c.lit),(7.894,2.721,c.glaze),
              (8.232,3.222,a[5]),(8.846,3.17,t[3]),(10.611,1.477,t[2]),
              (10.969,.687,a[4]),(11.517,.679,a[5]),(12.012,.152,a[4])],n=8)
    for j in range(4):
        v=ray(j*pi/2+pi/4)
        b.bore(Z*15.64+v*2.422,Z*20.941+v*2.753,.318,t[2],7)
    b.finish()


def side():
    b=Joinery("Glass",c)
    b.box(0,2.413,13.89,31.983,2.487,27.821,t[1])
    # The opposite face is visible past the forecourt from a high camera.
    for j in range(4):
        x=(j-1.5)*7.73
        b.front((x,3.739,18.054),(7.171,.337,13.336),.784,t[3])
        b.front((x,3.953,18.029),(6.534,.367,12.569),.696,c.pane[2])
        b.front((x,4.112,21.917),(6.064,.293,4.269),.51,c.pane[4])
        b.front((x,3.917,5.193),(7.288,.299,8.637),.416,t[2])
    for z in (10.363,25.146):
        b.box(0,4.092,z,31.915,.644,.535,a[3])
    for z,h,d,m in [(.859,1.744,3.414,t[2]),(1.923,.492,3.639,a[3]),
                    (2.444,.523,3.301,w[2]),(10.357,1.882,3.441,w[3]),
                    (11.433,.427,3.644,a[4]),(25.137,.743,3.32,a[3]),
                    (26.25,1.521,3.578,t[3]),(27.532,1.066,3.681,t[1])]:
        b.box(0,3.716-d*.5,z,31.997,d,h,m)
    for j in range(5):
        x=5.833*(j-2)
        b.front((x,.917,6.043),(5.664,.969,6.948),.39,w[2])
        b.front((x,.711,6.061),(5.287,.752,6.442),.413,w[4])
        b.front((x,.438,6.076),(4.623,.426,5.689),.415,w[3])
        b.front((x,1.159,18.006),(5.579,.706,12.632),.687,t[2])
        b.front((x,.898,18.289),(5.268,.437,11.873),.513,c.pane[4])
        b.front((x,.661,20.691),(4.996,.209,6.864),.328,c.pane[5])
        b.front((x,.536,21.477),(4.921,.154,3.917),.297,c.pane[6])
        b.box(x,.437,19.477,5.646,.518,.618,t[2])
        b.box(x,.526,16.972,5.652,.427,.471,t[2])
        b.box(x,.546,14.983,.317,.481,3.936,t[2])
        compass(b,(x,.324,21.956),1.824,a)
    for x in (-15.143,15.143):
        lift(b,x,1.886,1.627,3.746,28.672,14.33,.334,t[2])
        b.front((x,.157,14.17),(.527,.246,22.984),.217,a[3])
        for z in (2.969,25.211):
            lift(b,x,1.884,1.696,3.812,2.716,z,.319,t[3])
    b.finish()


def throat():
    b=Joinery("Tunnel",c)
    b.box(0,12.442,20.931,31.967,1.377,41.944,c.pane[0])
    b.box(0,7.121,-.453,31.88,13.633,.809,i[1])
    for s in (-1,1):
        b.box(8*s,6.029,.723,1.033,12.046,.778,i[3])
        b.box(14.627*s,6.076,15.391,2.721,11.941,30.764,t[1])
        for k in range(8):
            b.front((s*14.613,.866,1.961+3.872*k),(2.702,1.54,3.768),.206,
                    c.iron[3+k%2],n=1)
        for z in (1.835,22.613,29.813):
            lift(b,14.272*s,1.886,3.362,3.686,1.394,z,.32,t[2])
    for j in range(14):
        q=pi*j/14+.003
        u=pi*(j+1)/14-.003
        # A low elliptical key course caps the masonry cheek. The
        # lining continues right back to the black of the track recess.
        def arch(v,r):
            return (cos(v)*r,30.641+sin(v)*r*.471)
        b.relief([arch(q,13.218),arch(q,15.979),arch(u,15.979),arch(u,13.218)],
                 12.208,12.007,i[4+j%2])
        x0,z0=arch(q,15.676)
        x1,z1=arch(u,15.676)
        b.relief([(x1,z1),(x0,z0),(x0,41.62),(x1,41.62)],11.992,10.99,t[2])
    b.box(0,5.862,42.023,31.984,11.536,1.112,t[3])
    b.box(0,1.116,42.769,31.986,1.81,.577,a[4])
    for v in (12.829,13.547):
        b.bend([(v*cos(q*pi/16),.367,30.661+v*.477*sin(q*pi/16)) for q in range(17)],
               .383,a[4] if v>13 else t[2])
    b.front((0,.381,38.879),(6.403,1.237,5.644),1.145,t[1])
    compass(b,(0,-.319,39.373),2.441,a)
    for s in (-1,1):
        b.front((14.269*s,.152,18.141),(3.347,1.413,6.741),1.44,i[0])
        for z in (16.746,19.573):
            b.bore((14.269*s,-.413,z),(14.269*s,-1.284,z),1.136,t[3],11)
            b.bore((14.269*s,-1.151,z),(14.269*s,-1.635,z),.813,c.berry if z>18 else t[1],11)
    b.finish()


portico()
fixture()
side()
throat()
export(MODELS/"northstar_rail"/"headhouse.glb")
studio_view(scene,source,studio,c,"headhouse",
            [("Tunnel",-27,0,0),("Glass",5,0,0),("Porch",37,0,0),
             ("Return",5,-22,0),("Sidelight",19,-19,0)],
            (47,-144,74),(3,-5,17.196),lens=48,width=1416,height=857,ground=False)
