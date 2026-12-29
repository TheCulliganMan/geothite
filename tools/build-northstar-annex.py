"""Field office survey panels, folding map table and weather-band receiver."""
from math import cos, pi, sin, tau
from pathlib import Path
import sys

from mathutils import Matrix, Vector

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
from northstar_art import MODELS, bead, begin, export, ray, stalk
from northstar_housewares import HousePaint, Joinery, X, Y, Z, cup, jars, room_studio


scene,source,studio=begin("Northstar | Field office")
c=HousePaint()

from northstar_fieldlab import bench, frame, journal, pen


def wall():
    b=Joinery("WallChart",c)
    bench(b,32,32,10,top=c.ash,ink=c.walnut,drawers=2)
    frame(b,32,32,11.2,27.05,4.14,c.ash)
    b.eased((0,12.936,28.724),(31.354,4.619,.986),.839,c.walnut[3])
    for i in (-1,1):
        # Short brass stems support a library light over the map.
        x=9.895*i
        b.bend([(x,13.426,28.59),(x,12.789,29.973),(x,10.64,30.352),
                (x,8.849,30.231),(x,8.39,28.114)],.289,c.gold[4],8)
        b.hoop((x,8.391,28.415),.881,.143,c.gold[4],X,n=16,sides=6)
    b.lathe((-12.596,8.391,28.413),[(0,.636,c.gold[3]),(.299,.883,c.gold[4]),
          (.818,.889,c.gold[4]),(.916,.756,c.walnut[2]),(24.061,.756,c.juniper[3]),
          (24.27,.883,c.walnut[2]),(24.927,.883,c.gold[4]),(25.192,.636,c.gold[3])],14,X)
    b.eased((0,8.391,27.697),(21.417,1.373,.371),.41,c.cream)
    journal(b,-5.116,-2.543,10.071,1.004,-.216,c.juniper)
    pen(b,(2.598,-8.522,10.312),(1.926,11.191,0),c.plum)
    for y in (-3.3,3.3):
        b.bore((9.761,y,10),(9.761,y,11.989),1.557,c.walnut[3],13)
        b.lathe((9.761,y,11.938),[(0,1.701,c.walnut[2]),(.616,1.814,c.gold[4]),
          (2.131,1.794,c.juniper[3]),(2.733,1.762,c.juniper[2]),(2.983,1.556,c.gold[5])],13)
        b.hoop((9.763,y,14.922),1.427,.126,c.iron[4],n=16)
        b.bore((9.763,y,14.91),(9.763,y,14.985),1.25,c.teal[1],14)
    b.front((9.764,0,12.947),(1.869,5.068,.991),.355,c.gold[3])
    b.finish()


def drafting():
    b=Joinery("Drafting",c)
    bench(b,32,32,9.173,ink=c.walnut,top=c.ash,drawers=1)
    # Outer edge depths 5.02..27.78. The chart seated between
    # the turned map rods keeps its native 6.31 unit rise.
    for s in (-1,1):
        x=s*11.027
        b.bend([(x,-10.816,9.07),(x,10.486,9.07),(x,10.5,15.638),
                (x,-8.263,10.044)],.554,c.gold[3])
        b.bore((x-.76,10.358,14.573),(x+.76,10.358,14.573),.986,c.teal[3],12)
    b.origin=Vector((0,-.4,13.655))
    b.rotation=Matrix.Rotation(.27045,3,'X')
    b.eased((0,0,-.702),(30.332,26.409,1.292),.908,c.walnut[3])
    b.eased((0,0,-.098),(28.591,24.04,.118),.397,c.paper[4])
    for s in (-1,1):
        b.bore((-14.719,s*12.331,.04),(14.719,s*12.331,.04),.617,c.oak[3],12)
        for k in (-1,1):
            b.bore((k*13.857,s*12.331,.04),(k*15.627,s*12.331,.04),.811,c.gold[4],10)
            b.bore((k*14.552,-11.897,.05),(k*14.552,11.897,.05),.387,c.gold[4],8)
    b.eased((-9.962,-11.275,.305),(6.219,.791,.514),.292,c.gold[4])
    b.finish()


def radio():
    b=Joinery("Wireless",c)
    bench(b,32,32,10.367,top=c.ash,ink=c.walnut,drawers=2)
    for x in (-9.051,9.051):
        b.eased((x,2.708,10.971),(4.081,13.497,1.209),.528,c.iron[1])
    b.front((0,2.776,17.863),(28.833,15.239,13.435),2.217,c.ash[3])
    b.front((0,-4.51,17.716),(27.479,2.741,12.508),2.044,c.gold[3])
    b.front((0,-5.46,17.716),(26.914,1.455,11.849),1.956,c.juniper[2])
    b.front((-5.326,-6.215,19.226),(13.687,.48,6.246),.726,c.gold[5])
    b.front((-5.326,-6.482,19.226),(13.163,.237,5.662),.6,c.iron[0])
    b.front((-5.326,-6.623,19.226),(12.437,.11,5.127),.49,c.cream)
    for i in range(19):
        h=1.522 if i%3==0 else .663
        b.box(-10.91+i*.622,-6.728,20.966-h*.5,.172,.097,h,c.iron[4])
    b.box(-5.23,-6.772,18.501,11.626,.086,.179,c.gold[3])
    b.bore((-9.24,-6.842,17.306),(-2.349,-6.842,20.791),.161,c.plum[3],7)
    for i in range(3):
        x=-10.414+i*4.56
        b.lathe((x,-6.111,14.29),[(0,1.29,c.gold[3]),(.454,1.451,c.gold[3]),
                (.637,1.363,c.iron[1]),(1.598,1.253,c.iron[3]),(1.827,1.029,c.iron[4])],15,-Y)
        b.box(x,-7.989,14.635,.242,.122,.958,c.ivory[6])
    b.front((7.563,-6.196,17.733),(9.698,.434,9.283),1,c.iron[1])
    for i in range(8):
        b.front((7.563,-6.583,13.963+1.08*i),(9.325,.491,.594),.262,c.juniper[5],n=2)
    b.front((8.118,-6.847,21.634),(4.144,.295,.996),.333,c.gold[3])
    b.bore((-1.033,-6.27,14.112),(-1.033,-6.892,14.112),.446,c.lit,12)
    b.bend([(-6.672,3.761,24.214),(-6.672,3.761,26.24),(-5.715,3.761,27.165),
            (5.715,3.761,27.165),(6.672,3.761,26.24),(6.672,3.761,24.214)],.611,c.walnut[2],9)
    b.lathe((10.625,7.164,24.15),[(0,1.543,c.iron[3]),(.834,1.639,c.iron[3]),
             (1.363,1.13,c.iron[4]),(1.638,.847,c.gold[4])],14)
    b.bore((10.625,7.164,25.364),(-3.436,8.768,34.127),.326,c.iron[6],8,.186)
    bead(b,Vector((-3.139,8.765,33.922)),Vector((-.738,0,.495)),.446,[c.gold[3],c.gold[4]],8)
    b.eased((0,-11.976,10.865),(24.347,5.433,1.184),.983,c.teal[1])
    for i in range(7):
        b.eased(((i-3)*3.191,-12.002,11.619),(2.711,3.729,.917),.494,
                c.ivory[5] if i not in (0,5) else c.plum[4] if i==0 else c.teal[4],n=2)
    b.finish()


wall()
drafting()
radio()
export(MODELS/"northstar_furnishings"/"annex.glb")
from northstar_fieldlab import study
study(source,studio,c,"WallChart",-33,0,0)
study(source,studio,c,"Drafting",33,0,0)
room_studio(scene,source,studio,c,"annex",[("WallChart",-33,0,0),("Wireless",0,0,0),("Drafting",33,0,0)],
            camera=(18,-118,85),focus=(0,-1,13),lens=46,back=18,wall=51,depth=77,width=1500,height=832)
